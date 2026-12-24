//! The quiet sounds that go with moving about.
//!
//! A tick as the highlight moves, a soft pop on a press, a lower note on the way back:
//! enough to make a remote or a tap feel answered, in the manner of a phone's own
//! interface sounds, and never more than that. They are made here, in code, from sine
//! waves that die away within a few hundredths of a second; nothing is recorded or
//! copied from anywhere. They are quiet by construction (the loudest is a twentieth
//! of full volume) and one switch in Settings turns them off.

#[cfg(not(target_os = "android"))]
use std::sync::mpsc::Receiver;
#[cfg(not(target_os = "android"))]
use std::time::{Duration, Instant};

/// What happened, for the ear.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sound {
    /// The highlight moved.
    Move,
    /// Something was pressed or opened.
    Select,
    /// Stepped back.
    Back,
    /// A setting was switched.
    Toggle,
}

impl Sound {
    pub fn from_number(n: i32) -> Option<Sound> {
        match n {
            0 => Some(Sound::Move),
            1 => Some(Sound::Select),
            2 => Some(Sound::Back),
            3 => Some(Sound::Toggle),
            _ => None,
        }
    }
}

/// Samples per second the sounds are made at.
pub const RATE: u32 = 44_100;

/// The sound as samples, one channel, between -1 and 1.
pub fn samples(sound: Sound) -> Vec<f32> {
    // How long it lasts, where its pitch starts and ends, a quieter note an octave or
    // a fifth above to round it, how fast it dies away, and how loud it starts.
    let (milliseconds, from_hz, to_hz, upper, decay_ms, level) = match sound {
        Sound::Move => (16.0, 2100.0, 1700.0, 0.0, 3.5, 0.040),
        Sound::Select => (60.0, 1050.0, 1050.0, 0.35, 14.0, 0.050),
        Sound::Back => (64.0, 720.0, 540.0, 0.2, 16.0, 0.045),
        Sound::Toggle => (30.0, 1480.0, 1560.0, 0.0, 7.0, 0.042),
    };
    let count = (RATE as f32 * milliseconds / 1000.0) as usize;
    let mut phase = 0.0f32;
    (0..count)
        .map(|n| {
            let t = n as f32 / RATE as f32;
            let along = n as f32 / count as f32;
            let hz = from_hz + (to_hz - from_hz) * along;
            phase += std::f32::consts::TAU * hz / RATE as f32;
            let tone = phase.sin() + upper * (phase * 1.5).sin();
            // A millisecond to come in, so it does not click; then it dies away, and
            // the last two milliseconds are brought to nothing for the same reason.
            let attack = (t / 0.001).min(1.0);
            let decay = (-t * 1000.0 / decay_ms).exp();
            let tail = ((count - n) as f32 / (RATE as f32 * 0.002)).min(1.0);
            tone * attack * decay * tail * level
        })
        .collect()
}

/// How long the sound device is kept after the last sound. Held open, it is filled with
/// silence many times a second for as long as the app runs; but some speakers take a
/// moment to wake, so it is not let go of between one press and the next.
#[cfg(not(target_os = "android"))]
const KEPT_OPEN: Duration = Duration::from_secs(20);
/// How long after a device could not be had it is tried again: not for every press on a
/// computer that has none.
#[cfg(not(target_os = "android"))]
const TRIED_AGAIN: Duration = Duration::from_secs(30);

/// The silence before the first sound on a device just opened, which may lose its first
/// hundredth of a second: through PulseAudio on Linux, two in five were cut short
/// without it and none of forty with it.
#[cfg(not(target_os = "android"))]
const WAKING: Duration = Duration::from_millis(20);

/// Play what is heard, for as long as there is anyone to say it. `open` gives the device
/// where there is one, which is let go of after a quiet while; `play` is told how much
/// silence comes first.
#[cfg(not(target_os = "android"))]
fn play_all<Device>(
    heard: &Receiver<Sound>,
    open: impl Fn() -> Option<Device>,
    play: impl Fn(&Device, Sound, Duration),
    kept_open: Duration,
    tried_again: Duration,
) {
    let mut failed: Option<Instant> = None;
    // Opened on the first sound, not before: most sessions on a server or in a test
    // never make one.
    while let Ok(first) = heard.recv() {
        if failed.is_some_and(|at| at.elapsed() < tried_again) {
            continue;
        }
        let Some(device) = open() else {
            failed = Some(Instant::now());
            continue;
        };
        failed = None;
        // (Of several presses while it opened, the newest: together they would be one
        // loud click.)
        play(&device, heard.try_iter().last().unwrap_or(first), WAKING);
        while let Ok(sound) = heard.recv_timeout(kept_open) {
            play(&device, sound, Duration::ZERO);
        }
    }
}

/// Plays the sounds on the device's speakers, from a thread of its own so that a
/// press never waits on the sound system. With no sound device, or one that will not
/// open, it does nothing at all.
#[cfg(not(target_os = "android"))]
pub struct Player {
    send: std::sync::mpsc::Sender<Sound>,
}

#[cfg(not(target_os = "android"))]
impl Player {
    pub fn start() -> Player {
        let (send, heard) = std::sync::mpsc::channel::<Sound>();
        let _ = std::thread::Builder::new().name("sounds".into()).spawn(move || {
            let (Some(one), Some(rate)) = (std::num::NonZero::new(1u16), std::num::NonZero::new(RATE)) else { return };
            let play = |stream: &rodio::MixerDeviceSink, sound: Sound, silence: Duration| {
                let mut wave = vec![0.0; (RATE as f32 * silence.as_secs_f32()) as usize];
                wave.extend(samples(sound));
                stream.mixer().add(rodio::buffer::SamplesBuffer::new(one, rate, wave));
            };
            play_all(&heard, device, play, KEPT_OPEN, TRIED_AGAIN);
        });
        Player { send }
    }

    pub fn play(&self, sound: Sound) {
        let _ = self.send.send(sound);
    }
}

/// Plays the sounds through Android's own player, from a thread of its own so that a press
/// never waits on it. Whether they are on is the app's to say: in Crumpet Market they are
/// from the start on a TV, and on a phone they wait to be switched on.
#[cfg(target_os = "android")]
pub struct Player {
    send: std::sync::mpsc::Sender<Sound>,
}

#[cfg(target_os = "android")]
impl Player {
    /// `vm` is the Java machine the app runs in, from the `AndroidApp` it was started with:
    /// `unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }`.
    pub fn start(vm: jni::JavaVM) -> Player {
        let (send, heard) = std::sync::mpsc::channel::<Sound>();
        let _ = std::thread::Builder::new().name("sounds".into()).spawn(move || {
            let mut tracks = android::Tracks::default();
            while let Ok(sound) = heard.recv() {
                // No sound device, or one that is busy: no sound, and nothing else changes.
                let _ = vm.attach_current_thread(|env| tracks.play(env, sound));
            }
        });
        Player { send }
    }

    pub fn play(&self, sound: Sound) {
        let _ = self.send.send(sound);
    }
}

/// Each sound is a few hundredths of a second, made once and kept in a track of its own
/// that is played again from the start each time. This is Android's player for short
/// sounds on every version the apps run on (the native one, AAudio, begins only at
/// Android 8). Played as interface sounds: they follow the device's volume and its mute,
/// and stop for nothing else.
///
/// [Crumpet Market plays them in the same way through a Java class of its own, which was
/// run on Google TV and Android TV images. This does it without one, so that an app need
/// not carry any Java. It was run on an emulated Android 10, which says it played them to
/// their end; nobody has heard them yet.]
#[cfg(target_os = "android")]
mod android {
    use super::{samples, Sound, RATE};
    use jni::objects::{JObject, JValue};
    use jni::refs::Global;
    use jni::{jni_sig, jni_str, Env};

    // What Android calls these, in AudioAttributes, AudioFormat and AudioTrack.
    const USAGE_ASSISTANCE_SONIFICATION: i32 = 13;
    const CONTENT_TYPE_SONIFICATION: i32 = 4;
    const ENCODING_PCM_16BIT: i32 = 2;
    const CHANNEL_OUT_MONO: i32 = 4;
    const MODE_STATIC: i32 = 0;
    const SESSION_OF_ITS_OWN: i32 = 0;

    /// The tracks made so far, by the number of the sound.
    #[derive(Default)]
    pub struct Tracks([Option<Global<JObject<'static>>>; 4]);

    impl Tracks {
        pub fn play(&mut self, env: &mut Env, sound: Sound) -> jni::errors::Result<()> {
            let kept = &mut self.0[sound as usize];
            let track = match kept {
                Some(track) => {
                    // From the start again, cutting off the last one if it is still going.
                    env.call_method(&*track, jni_str!("stop"), jni_sig!("()V"), &[])?;
                    env.call_method(&*track, jni_str!("reloadStaticData"), jni_sig!("()I"), &[])?;
                    track
                }
                None => match made(env, sound)? {
                    Some(track) => kept.insert(track),
                    None => return Ok(()),
                },
            };
            env.call_method(&*track, jni_str!("play"), jni_sig!("()V"), &[])?;
            Ok(())
        }
    }

    /// A track with the sound in it, or none where Android would not take it.
    fn made(env: &mut Env, sound: Sound) -> jni::errors::Result<Option<Global<JObject<'static>>>> {
        let pcm: Vec<i16> = samples(sound).iter().map(|s| (s * i16::MAX as f32) as i16).collect();

        let builder = env.new_object(jni_str!("android/media/AudioAttributes$Builder"), jni_sig!("()V"), &[])?;
        let returns = jni_sig!("(I)Landroid/media/AudioAttributes$Builder;");
        env.call_method(&builder, jni_str!("setUsage"), &returns, &[JValue::Int(USAGE_ASSISTANCE_SONIFICATION)])?;
        env.call_method(&builder, jni_str!("setContentType"), &returns, &[JValue::Int(CONTENT_TYPE_SONIFICATION)])?;
        let attributes =
            env.call_method(&builder, jni_str!("build"), jni_sig!("()Landroid/media/AudioAttributes;"), &[])?.l()?;

        let builder = env.new_object(jni_str!("android/media/AudioFormat$Builder"), jni_sig!("()V"), &[])?;
        let returns = jni_sig!("(I)Landroid/media/AudioFormat$Builder;");
        env.call_method(&builder, jni_str!("setEncoding"), &returns, &[JValue::Int(ENCODING_PCM_16BIT)])?;
        env.call_method(&builder, jni_str!("setSampleRate"), &returns, &[JValue::Int(RATE as i32)])?;
        env.call_method(&builder, jni_str!("setChannelMask"), &returns, &[JValue::Int(CHANNEL_OUT_MONO)])?;
        let format =
            env.call_method(&builder, jni_str!("build"), jni_sig!("()Landroid/media/AudioFormat;"), &[])?.l()?;

        let track = env.new_object(
            jni_str!("android/media/AudioTrack"),
            jni_sig!("(Landroid/media/AudioAttributes;Landroid/media/AudioFormat;III)V"),
            &[
                JValue::Object(&attributes),
                JValue::Object(&format),
                JValue::Int(pcm.len() as i32 * 2),
                JValue::Int(MODE_STATIC),
                JValue::Int(SESSION_OF_ITS_OWN),
            ],
        )?;
        let array = env.new_short_array(pcm.len())?;
        array.set_region(env, 0, &pcm)?;
        let whole = [JValue::Object(&array), JValue::Int(0), JValue::Int(pcm.len() as i32)];
        let written = env.call_method(&track, jni_str!("write"), jni_sig!("([SII)I"), &whole)?.i()?;
        if written != pcm.len() as i32 {
            env.call_method(&track, jni_str!("release"), jni_sig!("()V"), &[])?;
            return Ok(None);
        }
        Ok(Some(env.new_global_ref(track)?))
    }
}

/// The device sounds are played through, opened the way the system likes it. The
/// library would ask for a buffer of a twentieth of a second of its own choosing,
/// which is later than a click wants to be, shifts a trailer's sound against its
/// pictures, and is refused by some devices; only if the system's own way fails is the
/// library's tried, with its other devices.
#[cfg(not(target_os = "android"))]
pub fn device() -> Option<rodio::MixerDeviceSink> {
    let mut stream = rodio::DeviceSinkBuilder::from_default_device()
        .and_then(|device| device.with_buffer_size(rodio::cpal::BufferSize::Default).open_stream())
        .or_else(|_| rodio::DeviceSinkBuilder::open_default_sink())
        .ok()?;
    stream.log_on_drop(false);
    Some(stream)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
    use std::sync::Mutex;

    #[test]
    fn the_sounds_are_short_quiet_and_start_and_end_in_silence() {
        for sound in [Sound::Move, Sound::Select, Sound::Back, Sound::Toggle] {
            let wave = samples(sound);
            let seconds = wave.len() as f32 / RATE as f32;
            assert!((0.01..=0.08).contains(&seconds), "{sound:?} lasts {seconds}s");
            let peak = wave.iter().fold(0.0f32, |peak, s| peak.max(s.abs()));
            assert!((0.01..=0.07).contains(&peak), "{sound:?} peaks at {peak}: quiet, but there");
            // No click at either end.
            assert!(wave[0].abs() < 0.002 && wave[wave.len() - 1].abs() < 0.002, "{sound:?}");
            // Most of it is over in the first half: a tick, not a tone.
            let energy = |part: &[f32]| part.iter().map(|s| s * s).sum::<f32>();
            let half = wave.len() / 2;
            assert!(energy(&wave[..half]) > 4.0 * energy(&wave[half..]), "{sound:?} dies away");
            assert!(wave.iter().all(|s| s.is_finite()));
        }
        // The tick for moving is the shortest; stepping back is the lowest note.
        assert!(samples(Sound::Move).len() < samples(Sound::Toggle).len());
        assert!(samples(Sound::Toggle).len() < samples(Sound::Select).len());
        assert_eq!(Sound::from_number(2), Some(Sound::Back));
        assert_eq!(Sound::from_number(9), None);
    }

    /// What was done with a made-up device, in order, while `press` ran.
    fn done(
        there: impl Fn() -> bool + Sync,
        kept: Duration,
        again: Duration,
        press: impl FnOnce(&dyn Fn(Sound)),
    ) -> Vec<String> {
        struct Device<'a>(&'a Mutex<Vec<String>>);
        impl Drop for Device<'_> {
            fn drop(&mut self) {
                self.0.lock().unwrap().push("closed".into());
            }
        }
        let done = Mutex::new(Vec::new());
        let say = |what: &str| done.lock().unwrap().push(what.to_string());
        let (send, heard) = std::sync::mpsc::channel();
        std::thread::scope(|scope| {
            let open = || {
                say(if there() { "opened" } else { "none" });
                there().then(|| Device(&done))
            };
            let play = |_: &Device, sound: Sound, silence: Duration| {
                say(&format!("{}{sound:?}", if silence.is_zero() { "" } else { "silence, " }))
            };
            scope.spawn(move || play_all(&heard, open, play, kept, again));
            press(&|sound| send.send(sound).unwrap());
            drop(send);
        });
        done.into_inner().unwrap()
    }

    const LONG: Duration = Duration::from_secs(60);
    /// Enough for the other thread to have done what it does at once.
    fn a_moment() {
        std::thread::sleep(Duration::from_millis(200));
    }

    #[test]
    fn the_device_is_closed_after_a_quiet_while_and_opened_for_the_next_sound() {
        let steps = done(
            || true,
            Duration::from_millis(20),
            LONG,
            |press| {
                press(Sound::Move);
                a_moment();
                press(Sound::Back);
                a_moment();
            },
        );
        assert_eq!(steps, ["opened", "silence, Move", "closed", "opened", "silence, Back", "closed"]);
        // One sound soon after another goes through the same device.
        let steps = done(
            || true,
            LONG,
            LONG,
            |press| {
                press(Sound::Move);
                a_moment();
                press(Sound::Back);
                a_moment();
            },
        );
        assert_eq!(steps, ["opened", "silence, Move", "Back", "closed"]);
        assert_eq!(done(|| true, LONG, LONG, |_| {}), Vec::<String>::new(), "never opened for nothing");
    }

    #[test]
    fn a_device_that_was_missing_is_tried_again_but_not_for_every_press() {
        let there = AtomicBool::new(false);
        let steps = done(
            || there.load(Relaxed),
            LONG,
            LONG,
            |press| {
                (0..5).for_each(|_| press(Sound::Move));
            },
        );
        assert_eq!(steps, ["none"]);
        let steps = done(
            || there.load(Relaxed),
            LONG,
            Duration::from_millis(100),
            |press| {
                press(Sound::Move);
                a_moment();
                there.store(true, Relaxed);
                press(Sound::Select);
                a_moment();
            },
        );
        assert_eq!(steps, ["none", "opened", "silence, Select", "closed"]);
    }

    #[test]
    fn presses_made_while_the_device_opened_are_not_played_on_top_of_each_other() {
        let slow = || {
            std::thread::sleep(Duration::from_millis(200));
            true
        };
        let steps = done(slow, LONG, LONG, |press| {
            [Sound::Move, Sound::Move, Sound::Select].into_iter().for_each(press);
        });
        assert_eq!(steps, ["opened", "silence, Select", "closed"]);
    }
}

#[cfg(test)]
mod by_ear {
    use super::*;

    /// Not a check: writes the sounds as WAV files to listen to, and plays them through
    /// whatever sound device there is. `CRUMPET_SOUNDS_TO=<folder> cargo test by_ear -- --ignored`
    #[test]
    #[ignore]
    fn write_and_play_them() {
        let folder =
            std::env::var("CRUMPET_SOUNDS_TO").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
        for (name, sound) in
            [("move", Sound::Move), ("select", Sound::Select), ("back", Sound::Back), ("toggle", Sound::Toggle)]
        {
            let wave = samples(sound);
            // A second of it: the sound four times with rests, as it would be heard in use.
            let mut data: Vec<i16> = Vec::new();
            for _ in 0..4 {
                data.extend(wave.iter().map(|s| (s * i16::MAX as f32) as i16));
                data.extend(std::iter::repeat_n(0, RATE as usize / 4));
            }
            let bytes = (data.len() * 2) as u32;
            let mut file = Vec::new();
            file.extend(b"RIFF");
            file.extend((36 + bytes).to_le_bytes());
            file.extend(b"WAVEfmt ");
            file.extend(16u32.to_le_bytes());
            file.extend(1u16.to_le_bytes());
            file.extend(1u16.to_le_bytes());
            file.extend(RATE.to_le_bytes());
            file.extend((RATE * 2).to_le_bytes());
            file.extend(2u16.to_le_bytes());
            file.extend(16u16.to_le_bytes());
            file.extend(b"data");
            file.extend(bytes.to_le_bytes());
            file.extend(data.iter().flat_map(|s| s.to_le_bytes()));
            std::fs::write(folder.join(format!("crumpet-{name}.wav")), file).unwrap();
        }
        #[cfg(not(target_os = "android"))]
        {
            let player = Player::start();
            for sound in [Sound::Move, Sound::Move, Sound::Select, Sound::Toggle, Sound::Back] {
                player.play(sound);
                std::thread::sleep(std::time::Duration::from_millis(250));
            }
        }
    }
}
