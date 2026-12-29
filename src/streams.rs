//! What is said of somebody streaming a game, or of a video, under its card
//! (`ui/streams.slint`).

use crate::i18n::{language, languages, trn_shown};

/// "Twitch  ·  1.2k viewers  ·  Deutsch": where it is, how many watch, the number written as `shown`, and the
/// stream's language by its own name, where it is not the person's and this knows it.
/// `spoken` is two letters, or "" where nobody says.
pub fn said(service: &str, viewers: u64, shown: &str, spoken: &str) -> String {
    let mut said = format!("{service}  ·  {}", self::viewers(viewers, shown));
    if spoken != language() {
        if let Some((_, name)) = languages().into_iter().find(|(code, _)| *code == spoken) {
            said = format!("{said}  ·  {name}");
        }
    }
    said
}

/// "1.2k viewers", the number written as `shown`.
pub fn viewers(viewers: u64, shown: &str) -> String {
    trn_shown("{n} viewer", "{n} viewers", usize::try_from(viewers).unwrap_or(usize::MAX), shown)
}

/// "3 days ago  ·  12:34": when a video came out, as the app says days, and how long it is.
/// Either may be missing.
pub fn said_of_video(when: &str, seconds: Option<u64>) -> String {
    let long = seconds.filter(|seconds| *seconds > 0).map(|all| {
        let (hours, minutes, seconds) = (all / 3600, all / 60 % 60, all % 60);
        match hours {
            0 => format!("{minutes}:{seconds:02}"),
            _ => format!("{hours}:{minutes:02}:{seconds:02}"),
        }
    });
    match long {
        Some(long) if when.is_empty() => long,
        Some(long) => format!("{when}  ·  {long}"),
        None => when.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewers_are_counted_and_only_another_language_is_named() {
        assert_eq!(said("Kick", 1, "1", "en"), "Kick  ·  1 viewer");
        assert_eq!(said("Twitch", 1204, "1.2k", "de"), "Twitch  ·  1.2k viewers  ·  Deutsch");
        assert_eq!(said("Twitch", 0, "0", ""), "Twitch  ·  0 viewers");
        assert_eq!(said("Twitch", 7, "7", "xx"), "Twitch  ·  7 viewers");
    }

    #[test]
    fn a_video_says_how_old_and_how_long_it_is() {
        assert_eq!(said_of_video("3 days ago", Some(754)), "3 days ago  ·  12:34");
        assert_eq!(said_of_video("today", Some(3_605)), "today  ·  1:00:05");
        assert_eq!(said_of_video("", Some(8)), "0:08");
        assert_eq!(said_of_video("today", Some(0)), "today");
        assert_eq!(said_of_video("", None), "");
    }
}
