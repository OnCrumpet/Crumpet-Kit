//! What is said of somebody streaming a game, under its card (`ui/streams.slint`).

use crate::i18n::{language, languages, trn_shown};

/// "1.2k viewers  ·  Deutsch": how many watch, the number written as `shown`, and the
/// stream's language by its own name, where it is not the person's and this knows it.
/// `spoken` is two letters, or "" where nobody says.
pub fn said(viewers: u64, shown: &str, spoken: &str) -> String {
    let viewers = usize::try_from(viewers).unwrap_or(usize::MAX);
    let mut said = trn_shown("{n} viewer", "{n} viewers", viewers, shown);
    if spoken != language() {
        if let Some((_, name)) = languages().into_iter().find(|(code, _)| *code == spoken) {
            said = format!("{said}  ·  {name}");
        }
    }
    said
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewers_are_counted_and_only_another_language_is_named() {
        assert_eq!(said(1, "1", "en"), "1 viewer");
        assert_eq!(said(1204, "1.2k", "de"), "1.2k viewers  ·  Deutsch");
        assert_eq!(said(0, "0", ""), "0 viewers");
        assert_eq!(said(7, "7", "xx"), "7 viewers");
    }
}
