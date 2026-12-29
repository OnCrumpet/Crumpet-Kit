//! The theme's colours can be read: every colour text is drawn in stands far enough
//! from every background it is drawn on, in the light theme and the dark one.
//!
//! Measured the way the Web Content Accessibility Guidelines do (relative
//! luminance, 4.5 to 1 for ordinary text). The colours are read from
//! `ui/theme.slint` itself, so changing one there is what this checks.

/// The flavours: each app's own colours.
const FLAVOURS: [&str; 2] = ["blueberry", "jam"];

/// The light and the dark value of a colour of the theme in one flavour, as `(r, g, b)`.
/// A colour that is jam's own as well is written with jam's two before the others.
fn colour(theme: &str, flavour: &str, name: &str) -> [(u8, u8, u8); 2] {
    let line = theme
        .lines()
        .find(|line| line.contains(&format!("<color> {name}:")))
        .unwrap_or_else(|| panic!("the theme has no colour called {name}"));
    let others = if flavour != "jam" && line.contains("jam ?") { 2 } else { 0 };
    let mut found = line.split('#').skip(1 + others).map(|rest| {
        let hex = &rest[..6];
        let part = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).unwrap();
        (part(0), part(2), part(4))
    });
    let dark = found.next().unwrap();
    let light = found.next().unwrap();
    [light, dark]
}

fn luminance((r, g, b): (u8, u8, u8)) -> f64 {
    let linear = |c: u8| {
        let c = c as f64 / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

fn contrast(a: (u8, u8, u8), b: (u8, u8, u8)) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// One colour laid over another at so much of its strength, as a chip's tint is.
fn over(top: (u8, u8, u8), under: (u8, u8, u8), strength: f64) -> (u8, u8, u8) {
    let mix = |t: u8, u: u8| (t as f64 * strength + u as f64 * (1.0 - strength)).round() as u8;
    (mix(top.0, under.0), mix(top.1, under.1), mix(top.2, under.2))
}

#[test]
fn every_text_colour_can_be_read_on_every_background_in_both_themes() {
    let theme = include_str!("../ui/theme.slint");
    let themes = FLAVOURS.iter().flat_map(|flavour| [(flavour, 0, "light"), (flavour, 1, "dark")]);
    for (flavour, at, shade) in themes {
        let which = format!("{flavour}, {shade}");
        let of = |name: &str| colour(theme, flavour, name)[at];
        for text in ["text", "text-dim", "accent", "ok", "warn", "bad"] {
            for background in ["bg", "surface", "surface-2"] {
                let ratio = contrast(of(text), of(background));
                assert!(ratio >= 4.5, "{which}: {text} on {background} is {ratio:.2} to 1");
            }
            // A chip is its own colour over the page, faintly: its words on that.
            for background in ["bg", "surface"] {
                let tint = over(of(text), of(background), 0.14);
                let ratio = contrast(of(text), tint);
                assert!(ratio >= 4.5, "{which}: a {text} chip on {background} is {ratio:.2} to 1");
            }
        }
        let button = contrast(of("on-accent"), of("accent"));
        assert!(button >= 4.5, "{which}: the main button's words are {button:.2} to 1");
        // What shows where the keyboard or the remote is stands out from the page.
        assert!(contrast(of("focus"), of("bg")) >= 3.0, "{which}: the focus ring");
        // The outline of a field, a chip or a switch can be found against whatever it
        // lies on (WCAG 1.4.11 asks 3 to 1 of what makes a control out).
        for background in ["bg", "surface", "surface-2"] {
            let ratio = contrast(of("edge"), of(background));
            assert!(ratio >= 3.0, "{which}: edge on {background} is {ratio:.2} to 1");
        }
    }
}

/// The colours of high contrast, by their names in `ThemeColours`.
fn strong(theme: &str, shade: &str) -> impl Fn(&str) -> (u8, u8, u8) {
    let start = format!("<ThemeColours> strong-{shade}: {{");
    let from = theme.find(&start).unwrap_or_else(|| panic!("no {start}")) + start.len();
    let list = theme[from..].split('}').next().unwrap().to_string();
    move |name| {
        let given = list.split(',').find_map(|one| one.trim().strip_prefix(&format!("{name}: #")));
        let hex = given.unwrap_or_else(|| panic!("no {name}"));
        let part = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).unwrap();
        (part(0), part(2), part(4))
    }
}

/// With high contrast every word stands 7 to 1 from what it lies on (what WCAG asks at its
/// strictest, 1.4.6), and every line 4.5 to 1.
#[test]
fn high_contrast_is_high() {
    let theme = include_str!("../ui/theme.slint");
    for (shade, at) in [("light", 0), ("dark", 1)] {
        let of = strong(theme, shade);
        for ground in ["page", "card", "raised"] {
            for words in ["text", "quiet-text", "accent"] {
                let ratio = contrast(of(words), of(ground));
                assert!(ratio >= 7.0, "{shade}: {words} on {ground} is {ratio:.2} to 1");
            }
            for line in ["line", "outline"] {
                let ratio = contrast(of(line), of(ground));
                assert!(ratio >= 4.5, "{shade}: {line} on {ground} is {ratio:.2} to 1");
            }
            // (What carries a meaning keeps its colour, and is read there as well.)
            for meaning in ["ok", "warn", "bad"] {
                let ratio = contrast(colour(theme, "blueberry", meaning)[at], of(ground));
                assert!(ratio >= 4.5, "{shade}: {meaning} on {ground} is {ratio:.2} to 1");
            }
        }
        // Where the keyboard or the remote is shows by an outline turning into the ring.
        let ring = contrast(colour(theme, "blueberry", "focus")[at], of("outline"));
        assert!(ring >= 3.0, "{shade}: the ring of focus on an outline is {ring:.2} to 1");
        assert_ne!(of("text"), of("quiet-text"), "{shade}: a hint is not something typed");
        assert!(contrast(of("on-accent"), of("accent")) >= 7.0, "{shade}: the main button's words");
    }
}

/// Whatever is filled with the accent shows the keyboard by a second ring in high contrast:
/// the first is lost against it.
#[test]
fn what_is_filled_with_the_accent_shows_the_keyboard_in_high_contrast() {
    let widgets = include_str!("../ui/widgets.slint");
    let part = |name: &str| {
        let from = widgets.split(&format!("export component {name} inherits")).nth(1);
        from.unwrap_or_else(|| panic!("no {name}")).split("export component").next().unwrap()
    };
    assert!(part("SecondRing").contains("border-color: Theme.on-accent;"));
    assert!(part("Button").contains("if fs.has-focus && primary : SecondRing"));
    assert!(part("ChoiceChip").contains("if fs.has-focus && selected : SecondRing"));
    assert!(part("Toggle").contains("if fs.has-focus && checked && Theme.high-contrast : Rectangle"));
}

/// The quiet text of a TV is read from across a room: 7 to 1 at least, on every ground, and
/// still quieter than the text beside it.
#[test]
fn quiet_text_on_a_tv_is_brighter() {
    let theme = include_str!("../ui/theme.slint");
    let [jam, blueberry] = {
        let line = theme.lines().find(|line| line.contains("<color> far-quiet:")).expect("no far-quiet");
        let mut found = line.split('#').skip(1).map(|hex| {
            let part = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).unwrap();
            (part(0), part(2), part(4))
        });
        [found.next().unwrap(), found.next().unwrap()]
    };
    for (flavour, quiet) in [("jam", jam), ("blueberry", blueberry)] {
        let of = |name: &str| colour(theme, flavour, name)[1];
        for ground in ["bg", "surface", "surface-2"] {
            let ratio = contrast(quiet, of(ground));
            assert!(ratio >= 7.0, "{flavour}: on {ground} it is {ratio:.2} to 1");
            assert!(ratio > contrast(of("text-dim"), of(ground)) && ratio < contrast(of("text"), of(ground)));
        }
    }
}

/// The dark words on the filled part of a TV's download bar, over any ground a theme of the
/// person's own can have there: a black one is the worst.
#[test]
fn the_words_on_a_running_download_can_be_read_on_a_black_theme() {
    let theme = include_str!("../ui/theme.slint");
    let after = |start: &str| &theme[theme.find(start).unwrap_or_else(|| panic!("no {start}")) + start.len()..];
    let fill = after("<color> tv-progress: themed ? #ffffff");
    let strength = u8::from_str_radix(&fill[..2], 16).unwrap() as f64 / 255.0;
    let words = after("<color> tv-on-light: #");
    let part = |at: usize| u8::from_str_radix(&words[at..at + 2], 16).unwrap();
    let ratio = contrast((part(0), part(2), part(4)), over((255, 255, 255), (0, 0, 0), strength));
    assert!(ratio >= 4.5, "{ratio:.2} to 1");
}

/// The source colours of one theme (or the banners'), in `source_hue`'s order.
fn source_colours(theme: &str, which: &str) -> Vec<(u8, u8, u8)> {
    let start = theme.find(&format!("<[color]> {which}:")).unwrap_or_else(|| panic!("no {which}"));
    let list = &theme[start..];
    let list = &list[..list.find(';').unwrap()];
    list.split('#')
        .skip(1)
        .map(|rest| {
            let part = |at: usize| u8::from_str_radix(&rest[at..at + 2], 16).unwrap();
            (part(0), part(2), part(4))
        })
        .collect()
}

/// How far apart two colours look: Oklab, with lightness counted at half, since a
/// dot the size of a letter is told by its hue far more than by how light it is.
fn apart(a: (u8, u8, u8), b: (u8, u8, u8)) -> f64 {
    let lab = |(r, g, b): (u8, u8, u8)| {
        let linear = |c: u8| {
            let c = c as f64 / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        let (r, g, b) = (linear(r), linear(g), linear(b));
        let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
        let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
        let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
        (
            0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
            1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
            0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
        )
    };
    let (a, b) = (lab(a), lab(b));
    ((a.0 - b.0) * 0.5).hypot(a.1 - b.1).hypot(a.2 - b.2)
}

#[test]
fn each_source_has_a_colour_that_can_be_seen_and_told_apart() {
    let theme = include_str!("../ui/theme.slint");
    // (The list's two halves: the dark theme's after `?`, the light one's after `:`.)
    let start = theme.find("<[color]> source-hues:").unwrap();
    let both = &theme[start..start + theme[start..].find(';').unwrap()];
    let (dark_half, light_half) = both.split_once("\n        :").unwrap();
    let parse = |text: &str| source_colours(&format!("<[color]> x: {text};"), "x");
    let themes: Vec<_> = FLAVOURS
        .iter()
        .flat_map(|flavour| {
            let of = |name: &str, at: usize| colour(theme, flavour, name)[at];
            [("light", 0, light_half), ("dark", 1, dark_half)].map(|(shade, at, half)| {
                (format!("{flavour}, {shade}"), parse(half), of("surface", at), of("bg", at), of("text", at))
            })
        })
        .collect();
    const NAMES: [&str; 24] = [
        "none",
        "GitHub",
        "Flathub",
        "Codeberg",
        "AUR",
        "pacman",
        "apt",
        "dnf",
        "zypper",
        "web apps",
        "GitLab",
        "Homebrew",
        "winget",
        "Snap Store",
        "F-Droid",
        "Steam",
        "Mac App Store",
        "Microsoft Store",
        "GOG",
        "Google Play",
        "own sources",
        "makers' websites",
        "torrents",
        "Android app repositories",
    ];
    for (which, hues, surface, bg, text) in &themes {
        assert_eq!(hues.len(), NAMES.len(), "{which}: one colour for each source");
        for (at, hue) in hues.iter().enumerate().skip(1) {
            // The dot is found against the card and the page (WCAG 1.4.11: 3 to 1).
            for (place, under) in [("card", surface), ("page", bg)] {
                let ratio = contrast(*hue, *under);
                assert!(ratio >= 3.0, "{which}: {}'s dot on the {place} is {ratio:.2} to 1", NAMES[at]);
                // Its name is read over the chip, which is the colour faintly.
                let ratio = contrast(*text, over(*hue, *under, 0.2));
                assert!(ratio >= 4.5, "{which}: {}'s chip is {ratio:.2} to 1", NAMES[at]);
            }
        }
    }
    // White words over a banner of a source's colour, darkened as a banner darkens it
    // (Slint divides the brightness by 1 + the amount).
    for (at, hue) in source_colours(theme, "source-banners").into_iter().enumerate().skip(1) {
        let (r, g, b) = hue;
        let shade = |c: u8| (c as f64 / 1.55).round() as u8;
        let ratio = contrast((255, 255, 255), (shade(r), shade(g), shade(b)));
        assert!(ratio >= 4.5, "white on {}'s banner is {ratio:.2} to 1", NAMES[at]);
    }
    // The sources one device can have together stay apart. The system's own package
    // manager is one of pacman (with the AUR), apt, dnf or zypper; winget's programs
    // run on Linux too, under Wine; F-Droid, Google Play and the repositories in
    // F-Droid's format are only on Android.
    let linux: &[usize] = &[1, 2, 3, 9, 10, 11, 12, 13, 15, 18, 20, 21, 22];
    let devices: [(&str, Vec<usize>); 7] = [
        ("Arch Linux", [linux, &[4, 5]].concat()),
        ("Debian or Ubuntu", [linux, &[6]].concat()),
        ("Fedora", [linux, &[7]].concat()),
        ("openSUSE", [linux, &[8]].concat()),
        ("Windows", vec![1, 3, 9, 10, 12, 15, 17, 18, 20, 21, 22]),
        ("a Mac", vec![1, 3, 9, 10, 11, 15, 16, 18, 20, 21, 22]),
        ("Android", vec![1, 3, 9, 10, 14, 19, 20, 21, 22, 23]),
    ];
    for (which, hues, ..) in &themes {
        for (device, sources) in &devices {
            for (n, &a) in sources.iter().enumerate() {
                for &b in &sources[n + 1..] {
                    let gap = apart(hues[a], hues[b]);
                    assert!(
                        gap >= 0.075,
                        "{which}, on {device}: {} and {} are only {gap:.3} apart",
                        NAMES[a],
                        NAMES[b]
                    );
                }
            }
        }
    }
}

/// The circles that mark where a torrent came from: white initials read on each,
/// and none is near a source's colour in either theme, so that a site is never taken
/// for a store.
#[test]
fn a_torrent_sites_mark_reads_and_is_no_sources_colour() {
    let theme = include_str!("../ui/theme.slint");
    let origins = source_colours(theme, "origin-hues");
    assert_eq!(origins.len(), 8);
    let start = theme.find("<[color]> source-hues:").unwrap();
    let both = &theme[start..start + theme[start..].find(';').unwrap()];
    let (dark_half, light_half) = both.split_once("\n        :").unwrap();
    let parse = |text: &str| source_colours(&format!("<[color]> x: {text};"), "x");
    let sources: Vec<(u8, u8, u8)> =
        [parse(dark_half), parse(light_half)].concat().into_iter().filter(|c| *c != (0, 0, 0)).collect();
    for (at, origin) in origins.iter().enumerate() {
        let ratio = contrast((255, 255, 255), *origin);
        assert!(ratio >= 4.5, "white on origin colour {at} is {ratio:.2} to 1");
        for source in &sources {
            let gap = apart(*origin, *source);
            assert!(gap >= 0.06, "origin colour {at} is only {gap:.3} from a source's {source:?}");
        }
    }
}

/// The words on the dark foot under a game's art on a desk's tile: its name, its
/// rating (laid on at the strength its colour gives) and a sale price, the same in
/// either theme.
#[test]
fn the_words_under_a_games_art_can_be_read() {
    let theme = include_str!("../ui/theme.slint");
    let one = |name: &str| {
        let line = theme.lines().find(|line| line.contains(&format!("<color> {name}:"))).unwrap();
        let hex = &line[line.find('#').unwrap() + 1..];
        let part = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).unwrap();
        let alpha = if hex.len() >= 8 && hex.as_bytes()[6].is_ascii_hexdigit() { part(6) } else { 255 };
        ((part(0), part(2), part(4)), alpha as f64 / 255.0)
    };
    let (foot, _) = one("art-foot");
    for name in ["art-words", "art-dim", "art-sale"] {
        let (words, strength) = one(name);
        let ratio = contrast(over(words, foot, strength), foot);
        assert!(ratio >= 4.5, "{name} on the foot under a game's art is {ratio:.2} to 1");
    }
}

/// The name of what has no picture is read on its cover, whatever colour that is made from.
#[test]
fn a_name_is_read_on_a_cover_of_any_colour() {
    let covers = include_str!("../ui/covers.slint");
    assert!(covers.contains("ground: root.tint.mix(#10131a, 0.4)"), "the ground is made another way: change this too");
    let lightest = over((255, 255, 255), (0x10, 0x13, 0x1a), 0.4);
    let ratio = contrast((255, 255, 255), lightest);
    assert!(ratio >= 4.5, "white words on the lightest cover are {ratio:.2} to 1");
    let music = include_str!("../ui/music.slint");
    assert!(
        music.contains("paper: root.tint.mix(#10131a, 0.4)"),
        "a record's paper is made another way: change this too"
    );
}
