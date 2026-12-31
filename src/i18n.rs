//! The Crumpet apps in other languages.
//!
//! The interface's own text (`@tr(...)` in the `.slint` files) is translated by Slint
//! from `.po` files the app keeps. Everything the Rust side puts on screen (notices,
//! errors, what an install did, the lists an app carries) goes through [`tr`] on its
//! way there. Both read the same translations: a file for each language, English text
//! to translated text. The words of what is shared are in this crate's `i18n/`, an
//! app's own are in the app's, given with [`speak`].
//!
//! Text is written once, in English, where it is used. A message with something
//! filled in ("Plex is in your library") is recognised by its pattern
//! ("{} is in your library"), so the code that makes messages does not change. A
//! count ("3 days ago", "1 rating") is recognised the same way, by its number, and
//! put in the form the language uses for that number.

use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

/// The languages the apps come in: code (also the folder of its `.po` file), its own
/// name for itself, and the translations of what is shared.
const LANGUAGES: &[(&str, &str, &str)] = &[
    ("en", "English", ""),
    ("es", "Español", include_str!("../i18n/es.json")),
    ("fr", "Français", include_str!("../i18n/fr.json")),
    ("de", "Deutsch", include_str!("../i18n/de.json")),
    ("pt", "Português (Brasil)", include_str!("../i18n/pt.json")),
    ("it", "Italiano", include_str!("../i18n/it.json")),
    ("ru", "Русский", include_str!("../i18n/ru.json")),
    ("zh", "简体中文", include_str!("../i18n/zh.json")),
    ("ja", "日本語", include_str!("../i18n/ja.json")),
    ("ko", "한국어", include_str!("../i18n/ko.json")),
    ("hi", "हिन्दी", include_str!("../i18n/hi.json")),
    ("ar", "العربية", include_str!("../i18n/ar.json")),
];

/// The English messages of what is shared that have something filled in, as patterns.
const MESSAGES: &str = include_str!("../i18n/en.json");

/// An app's own words.
pub struct Words {
    /// Each language's code and its translations: a JSON object, English text to
    /// translated text (or to its forms, for text that counts).
    pub languages: &'static [(&'static str, &'static str)],
    /// The English text itself, as `scripts/words.py` gathers it.
    pub english: &'static str,
}

static APP: OnceLock<&'static Words> = OnceLock::new();

/// The app's own words, to be known beside the shared ones: said once, before a
/// language is chosen.
pub fn speak(words: &'static Words) {
    let _ = APP.set(words);
}

/// Code and own name of every language, English first.
pub fn languages() -> Vec<(&'static str, &'static str)> {
    LANGUAGES.iter().map(|(code, name, _)| (*code, *name)).collect()
}

/// The language of ours that suits a locale as systems name them ("pt_BR.UTF-8",
/// "zh-Hans-CN", "fr"), or English.
pub fn for_locale(locale: &str) -> &'static str {
    let base = locale.split(['-', '_', '.', '@']).next().unwrap_or("").to_ascii_lowercase();
    LANGUAGES.iter().map(|(code, _, _)| *code).find(|code| *code == base).unwrap_or("en")
}

struct Catalog {
    code: &'static str,
    exact: HashMap<String, String>,
    plurals: HashMap<String, Vec<String>>,
    /// Counted messages as patterns: the singular's parts, the plural's, which of the
    /// gaps the number is in, and the singular that finds the forms in `plurals`.
    counted: Vec<(Vec<String>, Vec<String>, usize, String)>,
    /// Patterns, longest fixed text first.
    patterns: Vec<Pattern>,
}

/// A message with something filled in.
struct Pattern {
    /// The fixed parts around the gaps.
    parts: Vec<String>,
    /// The translation the gaps go into.
    translated: String,
    /// The words of our own that a gap of this message takes ("today"). Any other single
    /// word in a gap is a name, and an app may well be called "Files" or "Today".
    words: Vec<String>,
}

fn current() -> &'static RwLock<Catalog> {
    static CURRENT: OnceLock<RwLock<Catalog>> = OnceLock::new();
    CURRENT.get_or_init(|| RwLock::new(load("en")))
}

/// "{} is in your library" as the text around its gaps: ["", " is in your library"].
fn parts(pattern: &str) -> Vec<String> {
    let mut parts = vec![String::new()];
    let mut rest = pattern;
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}') else { break };
        parts.last_mut().unwrap().push_str(&rest[..open]);
        parts.push(String::new());
        rest = &rest[open + close + 1..];
    }
    parts.last_mut().unwrap().push_str(rest);
    parts
}

/// A language's translations: the shared ones, then the app's own, which win. (What the
/// shared code itself says has no other in an app: `scripts/words.py` sees to that.)
fn load(code: &str) -> Catalog {
    let (code, _, shared) = LANGUAGES.iter().find(|(known, _, _)| *known == code).copied().unwrap_or(LANGUAGES[0]);
    let app = APP.get();
    let own = app.and_then(|words| words.languages.iter().find(|(known, _)| *known == code)).map_or("", |(_, own)| own);
    made_of(code, &[(shared, MESSAGES), (own, app.map_or("", |words| words.english))])
}

/// The catalogue of a language made of several files of translations, each with the
/// English it was gathered from.
fn made_of(code: &'static str, files: &[(&str, &str)]) -> Catalog {
    let mut catalog =
        Catalog { code, exact: HashMap::new(), plurals: HashMap::new(), counted: Vec::new(), patterns: Vec::new() };
    if code == "en" {
        return catalog;
    }
    for (json, _) in files {
        let Ok(serde_json::Value::Object(entries)) = serde_json::from_str(json) else { continue };
        for (english, translated) in entries {
            match translated {
                serde_json::Value::String(text) if !text.is_empty() => {
                    catalog.exact.insert(english, text);
                }
                serde_json::Value::Array(forms) => {
                    let forms: Vec<String> = forms.iter().filter_map(|f| f.as_str().map(str::to_string)).collect();
                    if !forms.is_empty() {
                        catalog.plurals.insert(english, forms);
                    }
                }
                _ => {}
            }
        }
    }
    // Only what the code fills in is matched by pattern, not the interface's text.
    for (_, english) in files {
        let english = serde_json::from_str::<serde_json::Value>(english).unwrap_or_default();
        for pair in english["counted"].as_array().into_iter().flatten() {
            if let (Some(one), Some(many)) = (pair[0].as_str(), pair[1].as_str()) {
                if catalog.plurals.contains_key(one) {
                    // "A torrent of {n} files, {} in all" has something else filled in too.
                    let number = one.split("{n}").next().unwrap_or("").matches('{').count();
                    catalog.counted.push((parts(one), parts(many), number, one.to_string()));
                }
            }
        }
        let filled = &english["filled"];
        for english in english["messages"].as_array().into_iter().flatten().filter_map(|message| message.as_str()) {
            if !english.contains('{') {
                continue;
            }
            let fixed: usize = parts(english).iter().map(|p| p.trim().chars().count()).sum();
            if let (true, Some(translated)) = (fixed >= 4, catalog.exact.get(english).cloned()) {
                let parts = parts(english);
                let words: Vec<String> = filled[english]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|w| w.as_str().map(str::to_string))
                    .collect();
                // "{}Installed to {}" begins with something that is often nothing at all
                // ("Checksum verified. ", or no checksum): known without it too.
                if let (true, Some(rest)) = (parts[0].is_empty() && parts.len() > 2, translated.strip_prefix("{}")) {
                    let (parts, translated) = (parts[1..].to_vec(), rest.to_string());
                    catalog.patterns.push(Pattern { parts, translated, words: words.clone() });
                }
                // So does "{}Installed.", which without its beginning has no gap left. (Only
                // where the gap brings its own space: " is in your library" is no message.)
                if let ([start, rest], Some(translated)) = (parts.as_slice(), translated.strip_prefix("{}")) {
                    if start.is_empty() && rest.starts_with(char::is_alphabetic) {
                        catalog.exact.entry(rest.clone()).or_insert_with(|| translated.to_string());
                    }
                }
                catalog.patterns.push(Pattern { parts, translated, words });
            }
        }
    }
    catalog.patterns.sort_by_key(|pattern| std::cmp::Reverse(pattern.parts.iter().map(String::len).sum::<usize>()));
    catalog
}

/// The shared words of a language as they are kept, for an app that checks whether a
/// font has every letter it shows. "" for English and for a language there is none of.
pub fn shared_words(code: &str) -> &'static str {
    LANGUAGES.iter().find(|(known, _, _)| *known == code).map_or("", |(_, _, words)| words)
}

/// Change language. Unknown codes mean English.
pub fn set_language(code: &str) {
    *current().write().unwrap() = load(code);
}

/// The language in use, as its code.
pub fn language() -> &'static str {
    current().read().unwrap().code
}

/// What was filled into `parts`' gaps to make `text`, if it was made that way.
fn gaps<'a>(parts: &[String], text: &'a str) -> Option<Vec<&'a str>> {
    let (first, last) = (parts.first()?, parts.last()?);
    let mut rest = text.strip_prefix(first.as_str())?;
    rest = rest.strip_suffix(last.as_str())?;
    let mut found = Vec::new();
    let middle = &parts[1..parts.len() - 1];
    for part in middle {
        let at = rest.find(part.as_str())?;
        found.push(&rest[..at]);
        rest = &rest[at + part.len()..];
    }
    found.push(rest);
    found.iter().all(|gap| !gap.is_empty()).then_some(found)
}

/// The number a count was written as: "12", "1.2k", "3.4M" (as `human_count` writes
/// them). Not a number, nothing.
fn number_in(shown: &str) -> Option<usize> {
    let (digits, times) = match (shown.strip_suffix('k'), shown.strip_suffix('M')) {
        (Some(digits), _) => (digits, 1_000.0),
        (_, Some(digits)) => (digits, 1_000_000.0),
        _ => (shown, 1.0),
    };
    let plain = !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit() || c == '.');
    plain.then(|| digits.parse::<f64>().ok()).flatten().map(|n| (n * times).round() as usize)
}

/// Put `args` into a translation's gaps: `{}` takes the next one, `{1}` the second.
fn fill(translated: &str, args: &[String]) -> String {
    let mut out = String::new();
    let mut next = 0;
    let mut rest = translated;
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}') else { break };
        out.push_str(&rest[..open]);
        let name = &rest[open + 1..open + close];
        let index = name.parse::<usize>().unwrap_or(next);
        next = if name.is_empty() { next + 1 } else { next };
        out.push_str(args.get(index).map(String::as_str).unwrap_or(""));
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    out
}

/// What goes in a gap of a translation: what was filled in may be a message itself
/// ("Download failed: …"). A single word is a name, and names stay as they are, but for
/// `words`, those the message is known to take.
fn filling(catalog: &Catalog, gap: &str, words: &[String], depth: u8) -> String {
    match gap.contains(' ') || words.iter().any(|word| word == gap) {
        true => translate(catalog, gap, depth - 1).unwrap_or_else(|| gap.to_string()),
        false => gap.to_string(),
    }
}

fn translate(catalog: &Catalog, text: &str, depth: u8) -> Option<String> {
    if let Some(known) = catalog.exact.get(text) {
        return Some(known.clone());
    }
    if depth == 0 {
        return None;
    }
    // A message can end in a line break or a space the pattern does not have.
    let trimmed = text.trim();
    if trimmed != text {
        return translate(catalog, trimmed, depth).map(|t| text.replacen(trimmed, &t, 1));
    }
    // A count: in the form the language uses for that number.
    for (one, many, number, singular) in &catalog.counted {
        let Some(mut found) = gaps(one, text).or_else(|| gaps(many, text)) else { continue };
        if let Some(n) = found.get(*number).and_then(|shown| number_in(shown)) {
            let shown = found.remove(*number);
            let forms = &catalog.plurals[singular];
            let chosen = forms.get(form(catalog.code, n)).or(forms.last())?;
            let rest: Vec<String> = found.iter().map(|gap| filling(catalog, gap, &[], depth)).collect();
            return Some(fill(&chosen.replace("{n}", shown), &rest));
        }
    }
    for Pattern { parts, translated, words } in &catalog.patterns {
        if let Some(found) = gaps(parts, text) {
            let args: Vec<String> = found.iter().map(|gap| filling(catalog, gap, words, depth)).collect();
            return Some(fill(translated, &args));
        }
    }
    None
}

/// `text` in the language in use; itself where there is no translation.
pub fn tr(text: &str) -> String {
    let catalog = current().read().unwrap();
    if catalog.code == "en" || text.is_empty() {
        return text.to_string();
    }
    // Several sentences, each known by itself: one after another.
    translate(&catalog, text, 3).unwrap_or_else(|| {
        if text.chars().filter(|c| c.is_alphabetic()).count() > 1 {
            MISSED.lock().unwrap_or_else(|e| e.into_inner()).insert(text.to_string());
        }
        text.to_string()
    })
}

/// `text` in the language in use, where it may be several sentences put together (a
/// store's notices about a game): as a whole where it is known so, else a sentence at a
/// time, as each is known by itself.
pub fn tr_sentences(text: &str) -> String {
    let catalog = current().read().unwrap();
    sentences_in(&catalog, text)
}

fn sentences_in(catalog: &Catalog, text: &str) -> String {
    if catalog.code == "en" || text.is_empty() {
        return text.to_string();
    }
    if let Some(whole) = translate(catalog, text, 3) {
        return whole;
    }
    let mut sentences = Vec::new();
    let mut start = 0;
    for (at, c) in text.char_indices() {
        let next = text[at + c.len_utf8()..].chars().next();
        if matches!(c, '.' | '?' | '!') && next == Some(' ') {
            sentences.push(&text[start..=at]);
            start = at + c.len_utf8() + 1;
        }
    }
    sentences.push(&text[start..]);
    sentences
        .into_iter()
        .filter(|s| !s.trim().is_empty())
        .map(|s| {
            translate(catalog, s, 3).unwrap_or_else(|| {
                // Noted, as `tr` notes what it has no translation of.
                MISSED.lock().unwrap_or_else(|e| e.into_inner()).insert(s.to_string());
                s.to_string()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// What `tr` was asked for and had no translation of, in this run: for tests that
/// look for text left in English.
static MISSED: std::sync::Mutex<std::collections::BTreeSet<String>> =
    std::sync::Mutex::new(std::collections::BTreeSet::new());

/// What was left untranslated so far (see `MISSED`).
pub fn missed() -> Vec<String> {
    MISSED.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().collect()
}

/// The same, for text that the app did not write unless it is word for word one of its
/// own (a summary: ours for what an app lists itself, the store's otherwise).
/// Never matched by pattern: somebody else's sentence may only look like one of ours.
pub fn exact(text: &str) -> String {
    let catalog = current().read().unwrap();
    catalog.exact.get(text).cloned().unwrap_or_else(|| text.to_string())
}

/// Which of a language's forms goes with `n` things (gettext's rules).
fn form(code: &str, n: usize) -> usize {
    match code {
        "zh" | "ja" | "ko" => 0,
        "fr" | "pt" => usize::from(n > 1),
        "ru" => match (n % 10, n % 100) {
            (1, h) if h != 11 => 0,
            (2..=4, h) if !(12..=14).contains(&h) => 1,
            _ => 2,
        },
        "ar" => match (n, n % 100) {
            (0, _) => 0,
            (1, _) => 1,
            (2, _) => 2,
            (_, 3..=10) => 3,
            (_, 11..=99) => 4,
            _ => 5,
        },
        _ => usize::from(n != 1),
    }
}

/// "1 update" or "3 updates", in the language in use. `singular` and `plural` hold
/// `{n}` where the number goes.
pub fn trn(singular: &str, plural: &str, n: usize) -> String {
    trn_shown(singular, plural, n, &n.to_string())
}

/// The same, with the number written as `shown` ("12k"): the form still follows `n`.
pub fn trn_shown(singular: &str, plural: &str, n: usize, shown: &str) -> String {
    let catalog = current().read().unwrap();
    let english = if n == 1 { singular } else { plural };
    let text = match catalog.plurals.get(singular) {
        Some(forms) if catalog.code != "en" => forms.get(form(catalog.code, n)).or(forms.last()).map(String::as_str),
        _ => None,
    };
    text.unwrap_or(english).replace("{n}", shown)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A few words such as an app has, in the languages the tests count in.
    const ENGLISH: &str = r#"{"interface": [], "counted": [["{n} day ago", "{n} days ago"], ["{n} star", "{n} stars"], ["A torrent of {n} file, {} in all.", "A torrent of {n} files, {} in all."]],
        "messages": ["{} min played", "{} h {} min played", "Last played {}", "today", "Maintained: new version {}.",
            "Not released yet.", "Steam is not installed on this device.", "{} was removed.", "{}Installed.", "Checksum verified. "],
        "filled": {"Maintained: new version {}.": ["today"]}}"#;
    const GERMAN: &str = r#"{"{} min played": "{} Min. gespielt", "{} h {} min played": "{} Std. {} Min. gespielt",
        "Last played {}": "Zuletzt gespielt {}", "today": "heute", "{n} day ago": ["vor {n} Tag", "vor {n} Tagen"],
        "Maintained: new version {}.": "Gepflegt: neue Version {}.", "Not released yet.": "Noch nicht erschienen.",
        "Steam is not installed on this device.": "Steam ist auf diesem Gerät nicht installiert.",
        "{} was removed.": "{} wurde entfernt.", "{}Installed.": "{}Installiert.", "Checksum verified. ": "Prüfsumme bestätigt. "}"#;
    const RUSSIAN: &str = r#"{"{n} day ago": ["{n} день назад", "{n} дня назад", "{n} дней назад"],
        "{n} star": ["{n} звезда", "{n} звезды", "{n} звёзд"],
        "A torrent of {n} file, {} in all.": ["Торрент: {n} файл, всего {}.", "Торрент: {n} файла, всего {}.", "Торрент: {n} файлов, всего {}."]}"#;
    const ARABIC: &str = r#"{"{n} day ago": ["قبل {n} يوم", "قبل {n} يوم", "قبل {n} يومين", "قبل {n} أيام", "قبل {n} يومًا", "قبل {n} يوم"]}"#;

    #[test]
    fn a_filled_in_message_is_recognised_by_its_pattern() {
        let parts = parts("{} could not be installed: {}");
        assert_eq!(gaps(&parts, "Plex HTPC could not be installed: no room"), Some(vec!["Plex HTPC", "no room"]));
        assert_eq!(gaps(&parts, "Something else entirely"), None);
        assert_eq!(gaps(&super::parts("Version {}"), "Version "), None, "a gap is never empty");
        assert_eq!(fill("{1} ← {0}", &["a".to_string(), "b".to_string()]), "b ← a");
        assert_eq!(fill("{} et {}", &["a".to_string(), "b".to_string()]), "a et b");
    }

    #[test]
    fn how_long_something_was_played_is_said_in_the_persons_language() {
        let de = made_of("de", &[(GERMAN, ENGLISH)]);
        assert_eq!(translate(&de, "25 min played", 3).as_deref(), Some("25 Min. gespielt"));
        assert_eq!(translate(&de, "1 h 20 min played", 3).as_deref(), Some("1 Std. 20 Min. gespielt"));
        // When it was last played is filled in already in the language.
        assert_eq!(translate(&de, "Last played heute", 3).as_deref(), Some("Zuletzt gespielt heute"));
        assert_eq!(translate(&de, "today", 3).as_deref(), Some("heute"));
        assert_eq!(translate(&de, "3 days ago", 3).as_deref(), Some("vor 3 Tagen"));
    }

    #[test]
    fn a_word_of_ours_is_translated_in_a_sentence_and_a_name_is_not() {
        let de = made_of("de", &[(GERMAN, ENGLISH)]);
        let said = |text| translate(&de, text, 3);
        assert_eq!(said("Maintained: new version today.").as_deref(), Some("Gepflegt: neue Version heute."));
        // An app of that name, and a version of any.
        assert_eq!(said("today was removed.").as_deref(), Some("today wurde entfernt."));
        assert_eq!(said("Maintained: new version Files.").as_deref(), Some("Gepflegt: neue Version Files."));
    }

    #[test]
    fn a_message_is_known_without_the_beginning_it_often_has_not() {
        let de = made_of("de", &[(GERMAN, ENGLISH)]);
        assert_eq!(translate(&de, "Installed.", 3).as_deref(), Some("Installiert."));
        assert_eq!(
            translate(&de, "Checksum verified. Installed.", 3).as_deref(),
            Some("Prüfsumme bestätigt. Installiert.")
        );
        assert!(!de.exact.contains_key(" was removed."), "only where the beginning brings its own space");
    }

    #[test]
    fn locales_lead_to_a_language_of_ours_or_english() {
        assert_eq!(for_locale("pt_BR.UTF-8"), "pt");
        assert_eq!(for_locale("zh-Hans-CN"), "zh");
        assert_eq!(for_locale("fr"), "fr");
        assert_eq!(for_locale("nl_NL"), "en");
        assert_eq!(for_locale(""), "en");
    }

    #[test]
    fn a_count_takes_the_form_its_number_needs() {
        let ru = made_of("ru", &[(RUSSIAN, ENGLISH)]);
        assert_eq!(translate(&ru, "21 days ago", 3).as_deref(), Some("21 день назад"));
        assert_eq!(translate(&ru, "3 days ago", 3).as_deref(), Some("3 дня назад"));
        assert_eq!(translate(&ru, "12 days ago", 3).as_deref(), Some("12 дней назад"));
        // Written short, counted by the number it stands for.
        assert_eq!(translate(&ru, "1.2k stars", 3).as_deref(), Some("1.2k звёзд"));
        // With something else filled in beside the number.
        assert_eq!(
            translate(&ru, "A torrent of 23 files, 1.5 GB in all.", 3).as_deref(),
            Some("Торрент: 23 файла, всего 1.5 GB.")
        );
        let ar = made_of("ar", &[(ARABIC, ENGLISH)]);
        assert_eq!(translate(&ar, "34 days ago", 3).as_deref(), Some("قبل 34 يومًا"));
        assert_eq!(translate(&ar, "2 days ago", 3).as_deref(), Some("قبل 2 يومين"));
        // Inside a sentence the core made.
        let de = made_of("de", &[(GERMAN, ENGLISH)]);
        let said = translate(&de, "Maintained: new version 1 day ago.", 3).unwrap();
        assert!(said.contains("vor 1 Tag") && !said.contains("Tagen"), "{said}");
    }

    #[test]
    fn notices_put_together_are_translated_a_sentence_at_a_time() {
        let de = made_of("de", &[(GERMAN, ENGLISH)]);
        let said = sentences_in(&de, "Not released yet. Steam is not installed on this device.");
        assert!(!said.contains("Not released") && !said.contains("Steam is not installed"), "{said}");
    }

    #[test]
    fn a_count_is_read_as_human_count_writes_it() {
        assert_eq!(number_in("12"), Some(12));
        assert_eq!(number_in("1.2k"), Some(1200));
        assert_eq!(number_in("31k"), Some(31_000));
        assert_eq!(number_in("1.7M"), Some(1_700_000));
        assert_eq!([number_in("k"), number_in("Plex"), number_in("")], [None, None, None]);
    }

    #[test]
    fn each_language_counts_in_its_own_way() {
        assert_eq!([form("ru", 1), form("ru", 3), form("ru", 5), form("ru", 11), form("ru", 21)], [0, 1, 2, 2, 0]);
        assert_eq!([form("fr", 0), form("fr", 1), form("fr", 2)], [0, 0, 1]);
        assert_eq!([form("ar", 0), form("ar", 2), form("ar", 7), form("ar", 50), form("ar", 100)], [0, 2, 3, 4, 5]);
        assert_eq!(form("ja", 9), 0);
    }

    #[test]
    fn an_apps_own_words_are_known_beside_the_shared_ones_and_win() {
        let both = made_of("de", &[(r#"{"today": "am heutigen Tag", "Search": "Suchen"}"#, "{}"), (GERMAN, ENGLISH)]);
        assert_eq!(translate(&both, "Search", 3).as_deref(), Some("Suchen"));
        assert_eq!(translate(&both, "today", 3).as_deref(), Some("heute"));
        assert_eq!(translate(&both, "25 min played", 3).as_deref(), Some("25 Min. gespielt"));
    }

    #[test]
    fn every_language_has_every_shared_word() {
        let english: serde_json::Value = serde_json::from_str(MESSAGES).unwrap();
        for (code, _, _) in LANGUAGES.iter().filter(|(code, _, _)| *code != "en") {
            let catalog = load(code);
            for word in ["interface", "messages"].iter().flat_map(|kind| english[kind].as_array().unwrap()) {
                assert!(catalog.exact.contains_key(word.as_str().unwrap()), "{code}: {word}");
            }
            for pair in english["counted"].as_array().unwrap() {
                assert!(catalog.plurals.contains_key(pair[0].as_str().unwrap()), "{code}: {pair}");
            }
        }
    }
}
