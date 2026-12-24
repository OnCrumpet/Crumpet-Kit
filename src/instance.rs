//! One window of an app at a time.
//!
//! Started again from the menu while it is running, an app brings back the window there
//! is instead of opening a second: two would write over each other's settings. The first
//! to start listens on a port of this machine's own (127.0.0.1, which nothing outside the
//! machine can reach) and writes the port's number in the cache folder; a later start
//! finds the number, says what it was asked to do, and leaves.
//!
//! Only a start by the same person can say it: the note also holds a secret word, in a file
//! only they can read, which the running app must hear before it listens. What is said is
//! the app's to make sense of, and should be small and harmless: a page to open.
//!
//! (Crumpet Market has had this from its beginnings, in a file of its own.)

use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

/// The longest message that is passed on.
const LONGEST: usize = 900;

/// Whether this start is the one that stays.
pub enum Claim {
    /// Nothing was running: this one listens for the next. (`None` where this system lets
    /// nobody listen: the app starts all the same, and a second would too.)
    First(Option<Listening>),
    /// Another is running and has been told; this one has nothing left to do.
    Second,
}

/// Where the running app listens, and the word a later start must say.
pub struct Listening {
    listener: TcpListener,
    app: String,
    word: String,
}

fn hello(app: &str, word: &str) -> String {
    format!("{app} 1 {word} ")
}

fn heard_it(app: &str) -> String {
    format!("{app} ok")
}

/// A word nobody can guess: two random numbers of the standard library's.
fn secret_word() -> String {
    use std::hash::{BuildHasher, Hasher};
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let number = || {
        let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
        hasher.write_u128(since);
        format!("{:016x}", hasher.finish())
    };
    number() + &number()
}

/// Write the note, private to the person from the moment it exists.
fn write_note(note: &Path, text: &str) -> std::io::Result<()> {
    // (Made anew: one that others may read, or a link to somewhere else, is not kept.)
    let _ = std::fs::remove_file(note);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(note)?.write_all(text.as_bytes())
}

/// The file that says where the running app of this name listens.
pub fn note(cache: &Path, app: &str) -> PathBuf {
    cache.join(format!("{app}.instance"))
}

/// One start's turn at the note: a lock on a file beside it, until this is dropped or the
/// program ends. Where no lock can be had, it goes on as if it were alone.
fn turn(note: &Path) -> Option<File> {
    let beside = note.with_extension("instance.lock");
    let file = OpenOptions::new().create(true).truncate(false).write(true).open(beside).ok()?;
    file.lock().ok().map(|()| file)
}

/// Tell the running `app` ("crumpet-games") this message, or become the running one.
/// `cache` is a folder of the person's own. Whoever is first calls [`listen`] straight
/// away.
pub fn claim(cache: &Path, app: &str, message: &str) -> Claim {
    let note = note(cache, app);
    let _ = std::fs::create_dir_all(cache);
    // (Two started in the same moment would both find no note, and both stay.)
    let _turn = turn(&note);
    // "port word"
    let said = std::fs::read_to_string(&note).unwrap_or_default();
    let mut parts = said.split_whitespace();
    let port = parts.next().and_then(|port| port.parse::<u16>().ok());
    if let (Some(port), Some(word)) = (port, parts.next()) {
        if tell(port, app, word, message) {
            return Claim::Second;
        }
    }
    // Nobody answered (or something else has that port now): this is the first.
    let Ok(listener) = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)) else { return Claim::First(None) };
    let word = secret_word();
    if let Ok(address) = listener.local_addr() {
        let _ = write_note(&note, &format!("{} {word}", address.port()));
    }
    Claim::First(Some(Listening { listener, app: app.to_string(), word }))
}

fn tell(port: u16, app: &str, word: &str, message: &str) -> bool {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let Ok(mut stream) = TcpStream::connect_timeout(&address, Duration::from_millis(400)) else { return false };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(1500)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(1500)));
    let line: String = message.chars().filter(|c| !c.is_control()).take(LONGEST).collect();
    if stream.write_all(format!("{}{line}\n", hello(app, word)).as_bytes()).is_err() {
        return false;
    }
    let mut answer = String::new();
    let _ = BufReader::new(stream.take(100)).read_line(&mut answer);
    answer.trim_end() == heard_it(app)
}

/// Hear what later starts say, for as long as the program runs. To be called straight after
/// [`claim`], before the window is made: a window can take longer than a later start waits
/// for its answer, and that one would then stay too. What is said meanwhile waits in what
/// this gives back.
pub fn listen(listening: Listening) -> Receiver<String> {
    let Listening { listener, app, word } = listening;
    let (said, heard) = channel();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let _ = stream.set_read_timeout(Some(Duration::from_millis(1500)));
            let _ = stream.set_write_timeout(Some(Duration::from_millis(1500)));
            let mut line = String::new();
            // (A letter may take four bytes.)
            let mut reader = BufReader::new((&stream).take(4 * LONGEST as u64 + 200));
            if reader.read_line(&mut line).is_err() {
                continue;
            }
            // Only the same app, started by the same person, says this; whatever else knocks
            // gets no answer.
            let Some(message) = line.trim_end_matches(['\r', '\n']).strip_prefix(&hello(&app, &word)) else { continue };
            if (&stream).write_all(format!("{}\n", heard_it(&app)).as_bytes()).is_ok() {
                let _ = said.send(message.to_string());
            }
        }
    });
    heard
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As when an icon is pressed twice: they all start before any has a window.
    #[test]
    fn of_several_started_in_the_same_moment_one_stays_and_hears_the_others() {
        const APP: &str = "crumpet-trial";
        const MANY: usize = 6;
        let cache = std::env::temp_dir().join(format!("crumpet-kit-at-once-{}", std::process::id()));
        for _ in 0..5 {
            let _ = std::fs::remove_dir_all(&cache);
            let together = std::sync::Barrier::new(MANY);
            let start = || {
                together.wait();
                match claim(&cache, APP, "library") {
                    Claim::First(listening) => Some(listen(listening.unwrap())),
                    Claim::Second => None,
                }
            };
            let stayed: Vec<_> = std::thread::scope(|scope| {
                let all: Vec<_> = (0..MANY).map(|_| scope.spawn(start)).collect();
                all.into_iter().filter_map(|one| one.join().unwrap()).collect()
            });
            assert_eq!(stayed.len(), 1);
            for _ in 1..MANY {
                assert_eq!(stayed[0].recv_timeout(Duration::from_secs(5)).unwrap(), "library");
            }
        }
        let _ = std::fs::remove_dir_all(&cache);
    }

    #[test]
    fn a_second_start_tells_the_first_and_leaves() {
        const APP: &str = "crumpet-trial";
        let cache = std::env::temp_dir().join(format!("crumpet-kit-instance-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&cache);
        let Claim::First(Some(listening)) = claim(&cache, APP, "") else { panic!("nothing was running") };
        // (Asked for only later, as by an app whose window is still being made.)
        let heard = listen(listening);
        let next = || heard.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(matches!(claim(&cache, APP, "store:schön\u{7}"), Claim::Second));
        assert_eq!(next(), "store:schön");
        assert!(matches!(claim(&cache, APP, ""), Claim::Second));
        assert_eq!(next(), "", "nothing but to be shown");
        // Another app of the same person's is not this one.
        assert!(matches!(claim(&cache, "crumpet-other", ""), Claim::First(_)));

        // The note is the person's alone, and without its word nothing is heard.
        let note = note(&cache, APP);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&note).unwrap().permissions().mode() & 0o777, 0o600);
        }
        let text = std::fs::read_to_string(&note).unwrap();
        let port: u16 = text.split_whitespace().next().unwrap().parse().unwrap();
        assert!(!tell(port, APP, "guessed", "settings"));
        assert!(heard.recv_timeout(Duration::from_millis(300)).is_err(), "nothing heard without the word");

        // A note left by one that is gone, or pointing at something else that listens, does
        // not stop the next one starting.
        let other = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        std::fs::write(&note, format!("{} word", other.local_addr().unwrap().port())).unwrap();
        std::thread::spawn(move || {
            if let Ok((mut stream, _)) = other.accept() {
                let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\n\r\n");
            }
        });
        assert!(matches!(claim(&cache, APP, ""), Claim::First(Some(_))));
        std::fs::write(&note, "not a number").unwrap();
        assert!(matches!(claim(&cache, APP, ""), Claim::First(Some(_))));
        let _ = std::fs::remove_dir_all(&cache);
    }
}
