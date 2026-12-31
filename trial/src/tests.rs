use crate::{
    on_air, Cards, FromTheSofa, Given, GivenTv, Listening, Pictures, Reach, SigningIn, Sounds, Streams, SystemKeyboard,
    Theme, Trial, Videos,
};
use crumpet_kit::around::{step, Place, Told, Way};
use crumpet_kit::ui::{Gifts, Giveaway};
use i_slint_backend_testing::{ElementHandle, ElementRoot};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Key, Platform, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, Image, PhysicalSize, PlatformError, Rgb8Pixel, SharedPixelBuffer};
use std::cell::RefCell;
use std::rc::Rc;

/// The app's Rust side reaches what is shared, and what is shared reaches the app: its
/// presses, its sounds, and its colours.
#[test]
fn an_app_and_the_shared_parts_reach_each_other() {
    i_slint_backend_testing::init_no_event_loop();
    let trial = Trial::new().unwrap();
    trial.set_facts(crate::facts());
    let heard = Rc::new(RefCell::new(Vec::new()));
    let hears = heard.clone();
    trial.global::<Sounds>().on_play(move |sound| hears.borrow_mut().push(sound));
    let press = |label: &str| {
        let button = ElementHandle::find_by_accessible_label(&trial, label).next();
        button.unwrap_or_else(|| panic!("no {label:?} in the window")).invoke_accessible_default_action()
    };
    press("Install");
    assert_eq!(trial.get_pressed(), 1);
    press("Sign in to GitHub");
    assert_eq!(trial.get_signed_in(), 1);
    assert!(ElementHandle::find_by_accessible_label(&trial, "Plex HTPC Downloading").next().is_some());
    let theme = trial.global::<Theme>();
    theme.set_mode(1);
    let light = theme.get_bg();
    theme.set_mode(2);
    assert_ne!(theme.get_bg(), light);
    // [Which of the parts make a sound when a screen reader presses them is theirs to
    // say; that a sound asked for reaches the app is what is looked at here.]
    trial.global::<Sounds>().invoke_play(3);
    assert_eq!(heard.borrow().last(), Some(&3));
}

/// High contrast takes the place of the app's own colours and of a chosen theme's, light or
/// dark, and gives them back; seen from afar, only a dark page's quiet text is lighter.
#[test]
fn high_contrast_comes_before_any_other_colours() {
    use slint::Color;
    i_slint_backend_testing::init_no_event_loop();
    let trial = Trial::new().unwrap();
    let theme = trial.global::<Theme>();
    let drawn = || [theme.get_bg(), theme.get_surface_2(), theme.get_stroke(), theme.get_text(), theme.get_text_dim()];
    let (white, black) = (Color::from_rgb_u8(255, 255, 255), Color::from_rgb_u8(0, 0, 0));
    for (mode, page, words, quiet) in [(1, white, black, 0x33), (2, black, white, 0xd0)] {
        let quiet = Color::from_rgb_u8(quiet, quiet, quiet);
        theme.set_mode(mode);
        for themed in [false, true] {
            theme.set_themed_light(themed);
            theme.set_themed_dark(themed);
            let before = drawn();
            theme.set_high_contrast(true);
            assert_eq!([theme.get_bg(), theme.get_text(), theme.get_text_dim()], [page, words, quiet]);
            theme.set_high_contrast(false);
            assert_eq!(drawn(), before);
        }
        theme.set_themed_light(false);
        theme.set_themed_dark(false);
        for jam in [false, true] {
            theme.set_jam(jam);
            let near = drawn();
            theme.set_far(true);
            let far = drawn();
            theme.set_far(false);
            assert_eq!(far[..4], near[..4]);
            assert_eq!(far[4] != near[4], mode == 2);
        }
        theme.set_jam(false);
    }
}

/// Every colour of a theme lands where it belongs, on its own side, whichever flavour the
/// app has; and what carries a meaning stays as it is.
#[test]
fn a_theme_gives_each_colour_its_place() {
    use slint::Color;
    i_slint_backend_testing::init_no_event_loop();
    let trial = Trial::new().unwrap();
    let theme = trial.global::<Theme>();
    let of = |side: u8| -> [Color; 9] { std::array::from_fn(|at| Color::from_rgb_u8(side, at as u8 * 20, 9)) };
    let given = |side: u8| {
        let [page, card, raised, line, outline, text, quiet_text, accent, on_accent] = of(side);
        crumpet_kit::ui::ThemeColours { page, card, raised, line, outline, text, quiet_text, accent, on_accent }
    };
    let drawn = || {
        [
            theme.get_bg(),
            theme.get_surface(),
            theme.get_surface_2(),
            theme.get_stroke(),
            theme.get_edge(),
            theme.get_text(),
            theme.get_text_dim(),
            theme.get_accent(),
            theme.get_on_accent(),
        ]
    };
    let tv = || [theme.get_tv_sky_top(), theme.get_tv_sky_bottom(), theme.get_tv_fade()];
    let meant = || [theme.get_ok(), theme.get_warn(), theme.get_bad(), theme.get_focus()];
    const LIGHT: u8 = 200;
    const DARK: u8 = 10;
    for jam in [false, true] {
        theme.set_jam(jam);
        let own = [1, 2].map(|mode| {
            theme.set_mode(mode);
            (drawn(), tv(), meant(), theme.get_pressed())
        });
        theme.set_light_colours(given(LIGHT));
        theme.set_dark_colours(given(DARK));
        for (light, dark) in [(false, false), (true, false), (false, true), (true, true)] {
            theme.set_themed_light(light);
            theme.set_themed_dark(dark);
            for (mode, themed, side) in [(1, light, LIGHT), (2, dark, DARK)] {
                theme.set_mode(mode);
                let (before, before_tv, before_meant, before_pressed) = own[mode as usize - 1];
                assert_eq!(theme.get_themed(), themed);
                assert_eq!(drawn(), if themed { of(side) } else { before }, "mode {mode}, jam {jam}");
                assert_eq!(meant(), before_meant);
                // Words are on it: never the lines, which a theme may draw as strong as those.
                assert_eq!(theme.get_pressed(), if themed { of(side)[0] } else { before_pressed });
                if mode == 2 {
                    let [top, bottom, fade] = tv();
                    assert_eq!(
                        [top, bottom],
                        if themed { [of(side)[1], of(side)[0]] } else { [before_tv[0], before_tv[1]] }
                    );
                    assert_eq!(fade == before_tv[2], !themed);
                    assert_eq!(theme.get_tv_paused() == of(side)[0], themed);
                    theme.set_plain(true);
                    assert_eq!(theme.get_tv_fade() == bottom, themed, "on a flat ground it is that ground's colour");
                    theme.set_plain(false);
                }
            }
        }
        theme.set_themed_light(false);
        theme.set_themed_dark(false);
    }
}

fn told(trial: &Trial) -> Told {
    said(trial.global::<Reach>())
}

fn said(reach: Reach) -> Told {
    Told {
        tick: reach.get_tick(),
        place: Place { x: reach.get_x(), y: reach.get_y(), width: reach.get_width(), height: reach.get_height() },
        field: Place {
            x: reach.get_field_x(),
            y: reach.get_field_y(),
            width: reach.get_field_width(),
            height: reach.get_field_height(),
        },
    }
}

fn settle() {
    for _ in 0..5 {
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(100));
    }
}

fn arrow(trial: &Trial, way: Way, fresh: bool) {
    trial.global::<Reach>().set_going_round(true);
    step(trial, way, fresh, true, told, |trial| trial.global::<Reach>().set_going_round(false));
    settle();
}

fn enter(trial: &Trial) {
    let text: slint::SharedString = Key::Return.into();
    trial.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    trial.window().dispatch_event(WindowEvent::KeyReleased { text });
    settle();
}

/// A row of chips wider than the window slides to the one the keyboard is on, and an arrow
/// goes from each to the next all the same, there and back.
#[test]
fn arrows_go_along_a_row_of_chips_that_slides() {
    i_slint_backend_testing::init_no_event_loop();
    let trial = Trial::new().unwrap();
    trial.window().set_size(slint::LogicalSize::new(390.0, 720.0));
    trial.show().unwrap();
    settle();
    arrow(&trial, Way::Down, true);
    arrow(&trial, Way::Down, false);
    let mut came = Vec::new();
    for way in [Way::Right, Way::Left] {
        for _ in 0..11 {
            enter(&trial);
            let kind = trial.get_kind().to_string();
            if came.last() != Some(&kind) {
                came.push(kind);
            }
            arrow(&trial, way, false);
        }
    }
    let there = [
        "Action",
        "Adventure",
        "Arcade and platform",
        "Puzzle and word",
        "Board and card",
        "Role-playing",
        "Shooter",
        "Strategy",
        "Simulation",
        "Racing",
        "Sports",
    ];
    let back = there.iter().rev().skip(1);
    assert_eq!(came, there.iter().chain(back).copied().collect::<Vec<_>>());
}

/// Where the app says that a text field has to ask for the system's keyboard, a field asks
/// as it is come to and goes on asking, until the person puts the keyboard away. Elsewhere
/// it says nothing.
#[test]
fn a_field_asks_for_the_systems_keyboard_where_it_has_to() {
    i_slint_backend_testing::init_no_event_loop();
    let trial = Trial::new().unwrap();
    trial.show().unwrap();
    settle();
    let heard = Rc::new(RefCell::new(Vec::new()));
    let there = Rc::new(std::cell::Cell::new(true));
    let keyboard = trial.global::<SystemKeyboard>();
    keyboard.on_typing({
        let (heard, there) = (heard.clone(), there.clone());
        move |first, secret, lines| {
            heard.borrow_mut().push((first, secret, lines));
            there.get()
        }
    });
    let come_to_it = || {
        let field = ElementHandle::find_by_accessible_label(&trial, "Search").next().expect("a search field");
        let (at, size) = (field.absolute_position(), field.size());
        let position = slint::LogicalPosition::new(at.x + size.width / 2.0, at.y + size.height / 2.0);
        let button = slint::platform::PointerEventButton::Left;
        trial.window().dispatch_event(WindowEvent::PointerPressed { position, button });
        trial.window().dispatch_event(WindowEvent::PointerReleased { position, button });
        settle();
    };
    come_to_it();
    settle();
    assert!(trial.get_searching() && heard.borrow().is_empty(), "nobody asked it to");
    keyboard.set_asked_for(true);
    settle();
    assert!(heard.borrow().contains(&(false, false, false)), "one that already has the focus says so");
    there.set(false);
    settle();
    assert!(!trial.get_searching(), "the keyboard was put away");
    heard.borrow_mut().clear();
    settle();
    assert!(heard.borrow().is_empty());
    there.set(true);
    come_to_it();
    settle();
    assert_eq!(heard.borrow()[..2], [(true, false, false), (false, false, false)]);
    assert!(trial.get_searching());
}

/// A screen reader presses a control by its action, not by the place it is drawn at: one
/// that only a finger or a pointer could press would be named and then do nothing.
#[test]
fn a_screen_reader_can_clear_the_search() {
    i_slint_backend_testing::init_no_event_loop();
    let trial = Trial::new().unwrap();
    let clear = || ElementHandle::find_by_accessible_label(&trial, "Clear search").next();
    assert!(clear().is_none(), "nothing to clear yet");
    trial.set_words("chess".into());
    clear().expect("a way to clear it").invoke_accessible_default_action();
    assert_eq!(trial.get_words(), "");
    assert_eq!(trial.get_asked(), "", "the app hears of it");
    assert!(clear().is_none());
}

/// The question a button asks before it takes something away is there to be read: a double
/// click, or a key held down, is one press.
#[test]
fn a_double_click_or_a_held_key_does_not_answer_the_question_it_brought_up() {
    i_slint_backend_testing::init_no_event_loop();
    let trial = Trial::new().unwrap();
    trial.show().unwrap();
    settle();
    let there = |label: &str| ElementHandle::find_by_accessible_label(&trial, label).next();
    let press = |label: &str| there(label).unwrap().invoke_accessible_default_action();
    press("Remove");
    press("Press again to remove");
    assert_eq!(trial.get_removed(), 0, "a double click");
    settle();
    press("Press again to remove");
    assert_eq!(trial.get_removed(), 1);

    // By key: to it, and held down for a while.
    let reach = trial.global::<Reach>();
    let at = there("Remove").unwrap().absolute_position();
    let mut stops = 0;
    while (reach.get_x() - at.x).abs() > 1.0 || (reach.get_y() - at.y).abs() > 1.0 {
        assert!(stops < 20, "Tab never came to it");
        let text: slint::SharedString = Key::Tab.into();
        trial.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
        trial.window().dispatch_event(WindowEvent::KeyReleased { text });
        stops += 1;
    }
    let text: slint::SharedString = Key::Return.into();
    trial.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    settle();
    for _ in 0..20 {
        trial.window().dispatch_event(WindowEvent::KeyPressRepeated { text: text.clone() });
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(50));
    }
    trial.window().dispatch_event(WindowEvent::KeyReleased { text });
    assert_eq!(trial.get_removed(), 1, "held down");
    assert!(there("Press again to remove").is_some(), "it still asks");
    enter(&trial);
    assert_eq!(trial.get_removed(), 2, "pressed again");
}

/// On a TV where nothing is installed, the first OK presses the one button there is; with a
/// pointer or a finger the keyboard stays where it was.
#[test]
fn the_button_of_an_empty_page_has_the_keyboard_when_got_about_by_keys() {
    i_slint_backend_testing::init_no_event_loop();
    for by_keys in [true, false] {
        let trial = Trial::new().unwrap();
        trial.set_by_keys(by_keys);
        trial.set_away(true);
        trial.show().unwrap();
        settle();
        enter(&trial);
        assert_eq!(trial.get_found(), 0);
        trial.set_away(false);
        settle();
        // (A window makes what is behind an `if` when it is next looked through.)
        assert!(ElementHandle::find_by_accessible_label(&trial, "Find something").next().is_some());
        enter(&trial);
        assert_eq!(trial.get_found(), i32::from(by_keys), "by keys: {by_keys}");
    }
}

/// A sign-in on another device: the code, the letters and what is waited for are all in
/// sight, on a TV beside the buttons, and each button does what it says.
#[test]
fn a_sign_in_under_way_is_all_in_sight() {
    i_slint_backend_testing::init_no_event_loop();
    let window = SigningIn::new().unwrap();
    window.show().unwrap();
    let there = |label: &str| ElementHandle::find_by_accessible_label(&window, label).next();
    let place = |label: &str| {
        let one = there(label).unwrap_or_else(|| panic!("no {label:?} in the window"));
        (one.absolute_position(), one.size())
    };
    const CODE: &str = "QR code to scan with your phone's camera";
    const LETTERS: &str = "Sign-in code KFRW-7TQ2-9MZH-X4CD";
    // Before there is a code, there are no letters to enter either.
    settle();
    assert!(there("One moment…").is_some() && there(LETTERS).is_none());
    window.set_code(crate::code());
    window.set_letters("KFRW-7TQ2-9MZH-X4CD".into());
    window.set_lines("KFRW-7TQ2-\n9MZH-X4CD".into());
    let waits = "Waiting for you. This page updates by itself.";
    let how = "Scan this with your phone, or open example.com/signin and enter this code:";
    for (tv, narrow, width, height) in
        [(true, false, 960.0, 540.0), (false, false, 760.0, 720.0), (false, true, 360.0, 780.0)]
    {
        window.set_tv(tv);
        window.set_narrow(narrow);
        window.window().set_size(slint::LogicalSize::new(width, height));
        settle();
        let sign_in = if tv { "Sign in on this TV" } else { "Sign in on this device" };
        let here = [sign_in, "Stop waiting for the shop", CODE, LETTERS, waits, how];
        for label in here {
            let (at, size) = place(label);
            assert!(at.x >= 0.0 && at.x + size.width <= width, "{label:?} at {width} wide");
            assert!(at.y >= 0.0 && at.y + size.height <= height, "{label:?} at {height} high");
        }
        let (code, letters, stop) = (place(CODE), place(LETTERS), place("Stop waiting for the shop"));
        assert_eq!(letters.0.x > code.0.x + code.1.width, !narrow, "beside the code, or under it");
        assert_eq!(letters.0.y > code.0.y + code.1.height, narrow);
        assert_eq!(stop.0.x + stop.1.width < code.0.x, tv, "on a TV what is pressed is on the left");
        assert_eq!(stop.0.y > code.0.y + code.1.height, !tv);
        if tv {
            let sign_in = place(sign_in);
            assert!(stop.0.y >= sign_in.0.y + sign_in.1.height);
        }
    }
    // Both buttons beside each other are wider than a phone in many languages: then the
    // second goes under the first. (How wide the words are depends on the font there is.)
    let buttons = || (place("Sign in on this device"), place("Stop waiting for the shop"));
    window.set_narrow(false);
    window.window().set_size(slint::LogicalSize::new(760.0, 780.0));
    settle();
    let (sign_in, stop) = buttons();
    let both = 24.0 + sign_in.1.width + 10.0 + stop.1.width + 24.0;
    window.set_narrow(true);
    for (width, under) in [(both + 1.0, false), (both - 1.0, true)] {
        window.window().set_size(slint::LogicalSize::new(width, 780.0));
        settle();
        let (sign_in, stop) = buttons();
        assert_eq!(stop.0.y >= sign_in.0.y + sign_in.1.height, under, "at {width} wide");
        assert!(stop.0.x + stop.1.width <= width, "at {width} wide");
    }
    let press = |label: &str| there(label).unwrap().invoke_accessible_default_action();
    press("Sign in on this device");
    assert_eq!((window.get_here(), window.get_stopped()), (1, 0));
    press("Stop waiting for the shop");
    assert_eq!((window.get_here(), window.get_stopped()), (1, 1));
    // What is sent is sealed with this device's own code, and it says which device that is.
    let sealed = |on: &str| {
        format!("What your phone sends is sealed with a key made from this code, which only this {on} has: enter it nowhere else. Both must be on the same home network.")
    };
    let said = || ["TV", "handheld", "device"].map(|on| there(&sealed(on)).is_some());
    assert_eq!(said(), [false, false, true]);
    window.set_tv(true);
    settle();
    assert_eq!(said(), [true, false, false]);
    window.set_handheld(true);
    settle();
    assert_eq!(said(), [false, true, false]);
    // The answer is there: nothing is waited for any more, whatever is still shown.
    // And no other sign-in is begun beside it.
    let begun = window.get_here();
    window.set_answered(true);
    for (tv, narrow, answered) in
        [(true, false, true), (false, false, true), (false, true, true), (true, false, false), (false, false, false)]
    {
        window.set_tv(tv);
        window.set_narrow(narrow);
        window.set_answered(answered);
        window.set_here_ready(answered);
        settle();
        assert_eq!([there("One moment…").is_some(), there(waits).is_some()], [answered, !answered]);
        press("Sign in on this handheld");
        assert_eq!(window.get_here(), begun, "tv {tv}, narrow {narrow}, answered {answered}");
    }
    window.set_here_ready(true);
    window.set_answered(true);
    window.set_narrow(true);
    // Where no other device can be used, no code is shown that would lead nowhere.
    window.set_alone(true);
    for (tv, narrow) in [(true, false), (false, false), (false, true)] {
        window.set_tv(tv);
        window.set_narrow(narrow);
        settle();
        assert!(there(CODE).is_none() && there(LETTERS).is_none(), "tv {tv}, narrow {narrow}");
    }
    assert!(there("No other device can reach this one.").is_some() && there("Sign in on this handheld").is_some());
}

/// Got about by a remote, the first button of a sign-in has the keyboard as it comes: the
/// one that signs in here, or where there is none the one that stops it.
#[test]
fn a_sign_in_takes_the_keyboard_as_it_comes_when_got_about_by_keys() {
    i_slint_backend_testing::init_no_event_loop();
    for (by_keys, can_here, came) in [(true, true, (1, 0)), (true, false, (0, 1)), (false, true, (0, 0))] {
        let window = SigningIn::new().unwrap();
        window.set_tv(true);
        window.set_by_keys(by_keys);
        window.set_can_here(can_here);
        window.set_away(true);
        window.show().unwrap();
        settle();
        window.set_away(false);
        settle();
        // (A window makes what is behind an `if` when it is next looked through.)
        assert!(ElementHandle::find_by_accessible_label(&window, "Stop waiting for the shop").next().is_some());
        let text: slint::SharedString = Key::Return.into();
        window.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
        window.window().dispatch_event(WindowEvent::KeyReleased { text });
        settle();
        assert_eq!((window.get_here(), window.get_stopped()), came, "by keys: {by_keys}, here: {can_here}");
        // The answer comes from the phone while the keyboard is on that button: OK does no
        // more than it says.
        window.set_answered(true);
        settle();
        let text: slint::SharedString = Key::Return.into();
        window.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
        window.window().dispatch_event(WindowEvent::KeyReleased { text });
        settle();
        assert_eq!(window.get_here(), came.0, "once it is answered");
    }
}

/// A global that an app may import is Kit's own compiled one, which knows no language of the
/// app's: words in it would stay English on every screen. They belong in a component.
#[test]
fn nothing_an_app_reads_from_a_global_is_in_words() {
    let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui");
    let mut globals = 0;
    for file in std::fs::read_dir(ui).unwrap() {
        let path = file.unwrap().path();
        if path.extension() != Some("slint".as_ref()) {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        for global in text.split("\nexport global ").skip(1) {
            globals += 1;
            let body = global.split("\n}").next().unwrap();
            assert!(!body.contains("@tr("), "{}: {}", path.display(), body.lines().next().unwrap());
        }
    }
    assert!(globals >= 4, "found only {globals}: are they written another way now?");
}

/// Who streams a game: each card says who, what and how many, opens its own stream, and
/// on a TV the one the remote is on is the one a screen reader is told of.
#[test]
fn a_streams_card_opens_that_stream() {
    i_slint_backend_testing::init_no_event_loop();
    let window = Streams::new().unwrap();
    window.window().set_size(slint::LogicalSize::new(760.0, 720.0));
    window.set_streams(crate::streams());
    let cards = |name: &str| -> Vec<ElementHandle> {
        let service = if name == "Trailmix" { "Kick" } else { "Twitch" };
        ElementHandle::find_by_accessible_label(&window, &format!("Watch {name} on {service}")).collect()
    };
    // The desk's first, then the TV's.
    let [desk, tv] = &cards("Trailmix")[..] else { panic!("not one of each") };
    assert!(desk.accessible_description().unwrap().starts_with("Kick  ·  312 viewers  ·  Deutsch. Every achievement"));
    desk.invoke_accessible_default_action();
    assert_eq!(window.get_pressed(), 1);
    tv.invoke_accessible_default_action();
    assert_eq!(window.get_pressed(), 101);
    let quiet = &cards("The Slow and Quiet Sunday Morning Company")[0];
    assert_eq!(quiet.accessible_description().unwrap(), "Twitch  ·  1 viewer", "no title, nothing said of one");

    // On a TV the one the remote is on is the one a screen reader is told of, and only it.
    let told = |name: &str| cards(name).iter().map(|card| card.accessible_item_index()).collect::<Vec<_>>();
    assert_eq!([told("Lantern Lena"), told("Trailmix")], [[None, None], [None, None]]);
    window.set_focused(1);
    assert_eq!([told("Lantern Lena"), told("Trailmix")], [[None, None], [None, Some(7)]]);
    window.set_focused(0);
    assert_eq!([told("Lantern Lena"), told("Trailmix")], [[None, Some(7)], [None, None]]);

    // Three beside each other in a wide window, one below the other on a phone, and all
    // of them inside what holds them.
    let desk = |name: &str| (cards(name)[0].absolute_position(), cards(name)[0].size());
    let (first, last) = (desk("Lantern Lena"), desk("The Slow and Quiet Sunday Morning Company"));
    assert!(first.0.y == last.0.y && last.0.x > first.0.x);
    window.window().set_size(slint::LogicalSize::new(380.0, 1600.0));
    let (first, last) = (desk("Lantern Lena"), desk("The Slow and Quiet Sunday Morning Company"));
    assert!(first.0.x == last.0.x && last.0.y > first.0.y + first.1.height);
    let end = last.0.y + last.1.height - first.0.y;
    assert!((end - window.get_cards_tall()).abs() < 1.0, "{end} of {}", window.get_cards_tall());
}

/// A video's card opens that video, its long name has two lines and a card no higher for
/// it, and before the first each thing to agree to can be read.
#[test]
fn a_videos_card_opens_it_and_what_is_agreed_to_can_be_read_first() {
    i_slint_backend_testing::init_no_event_loop();
    let window = Videos::new().unwrap();
    window.window().set_size(slint::LogicalSize::new(760.0, 860.0));
    window.set_videos(crate::videos());
    window.set_to_read(crate::to_read());
    let found = |label: &str| ElementHandle::find_by_accessible_label(&window, label).collect::<Vec<_>>();
    let cards = |name: &str| found(&format!("Watch {name} on YouTube"));
    let long = "The way back down: every change in the winter update, and what comes after it";
    assert_eq!(cards(long).len(), 2, "a desk's and a TV's");
    cards(long)[0].invoke_accessible_default_action();
    assert_eq!(window.get_pressed(), 1);
    assert_eq!(cards("Launch trailer")[0].size(), cards(long)[0].size());

    found("Its privacy policy")[0].invoke_accessible_default_action();
    assert_eq!((window.get_opened().as_str(), window.get_agreed()), ("https://example.com/privacy", false));
    found("Agree and show videos")[0].invoke_accessible_default_action();
    assert!(window.get_agreed());
}

/// What draws a window into memory, to look at its pixels.
struct Drawn(Rc<MinimalSoftwareWindow>);

impl Platform for Drawn {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.0.clone())
    }
}

/// Wide art is shown to both its ends, on a page, in a square and in an icon that may be
/// wider than it is high.
#[test]
fn no_picture_loses_its_sides() {
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Drawn(window.clone()))).unwrap();
    let pictures = Pictures::new().unwrap();
    // Twice as wide as it is high: green, with a red left end and a blue right one.
    let (red, green, blue) = (Rgb8Pixel::new(255, 0, 0), Rgb8Pixel::new(0, 255, 0), Rgb8Pixel::new(0, 0, 255));
    let mut art = SharedPixelBuffer::<Rgb8Pixel>::new(400, 200);
    for (at, pixel) in art.make_mut_slice().iter_mut().enumerate() {
        *pixel = match at % 400 {
            0..80 => red,
            320..400 => blue,
            _ => green,
        };
    }
    pictures.set_picture(Image::from_rgb8(art));
    pictures.show().unwrap();
    window.set_size(PhysicalSize::new(400, 100));
    let mut seen = vec![Rgb8Pixel::default(); 400 * 100];
    assert!(window.draw_if_needed(|renderer| {
        renderer.render(&mut seen, 400);
    }));
    let at = |x: usize, y: usize| seen[y * 400 + x];
    // In a square, whole across its middle and nothing of it above.
    for from in [0, 100] {
        assert_eq!([at(from + 5, 50), at(from + 50, 50), at(from + 94, 50)], [red, green, blue], "from {from}");
        assert_ne!(at(from + 50, 10), green, "from {from}");
    }
    // Where there is room beside it: as wide as the art, and as high as the icon.
    assert_eq!([at(205, 40), at(280, 5), at(280, 74), at(354, 40)], [red, green, green, blue]);
    assert_eq!(at(365, 40), Rgb8Pixel::default());
}

fn cards(width: f32) -> Cards {
    i_slint_backend_testing::init_no_event_loop();
    let cards = Cards::new().unwrap();
    cards.window().set_size(slint::LogicalSize::new(width, 520.0));
    cards.show().unwrap();
    settle();
    cards
}

fn labelled(cards: &Cards, label: &str) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(cards, label).next()
}

/// Where this card begins and ends, or nothing where it is out of the window altogether.
fn card(cards: &Cards, name: &str) -> Option<(f32, f32)> {
    let card = labelled(cards, &format!("Open {name}"))?;
    let from = card.absolute_position().x;
    Some((from.round(), (from + card.size().width).round()))
}

/// Whether it is in the row from edge to edge. (The row is 24 from the window's.)
fn in_view(cards: &Cards, name: &str) -> bool {
    card(cards, name).is_some_and(|(from, to)| from >= 24.0 && to <= 736.0)
}

fn middle(cards: &Cards, label: &str) -> slint::LogicalPosition {
    let one = labelled(cards, label).expect(label);
    let (at, size) = (one.absolute_position(), one.size());
    slint::LogicalPosition::new(at.x + size.width / 2.0, at.y + size.height / 2.0)
}

/// As the mouse presses.
fn press_at(cards: &Cards, position: slint::LogicalPosition) {
    let button = slint::platform::PointerEventButton::Left;
    cards.window().dispatch_event(WindowEvent::PointerMoved { position });
    cards.window().dispatch_event(WindowEvent::PointerPressed { position, button });
    cards.window().dispatch_event(WindowEvent::PointerReleased { position, button });
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(40));
}

fn key(cards: &Cards, key: Key) {
    cards.window().dispatch_event(WindowEvent::KeyPressed { text: key.into() });
    cards.window().dispatch_event(WindowEvent::KeyReleased { text: key.into() });
}

/// What a card says is there: the word of caution, and all three of a sale.
#[test]
fn a_large_card_says_what_it_is_told() {
    let cards = cards(760.0);
    for words in ["No longer maintained", "Usually $19.99", "−50%", "$9.99"] {
        assert!(labelled(&cards, words).is_some(), "{words}");
    }
}

/// The arrows at the edges, with the mouse and as a screen reader presses them.
#[test]
fn a_row_of_large_cards_goes_on_and_back() {
    let cards = cards(760.0);
    assert!(in_view(&cards, "Alpha") && !in_view(&cards, "Zeta") && labelled(&cards, "Scroll left").is_none());
    // The one that was cut off comes in whole, as the first.
    let right = middle(&cards, "Scroll right");
    press_at(&cards, right);
    settle();
    assert_eq!(card(&cards, "Gamma"), Some((24.0, 304.0)));
    // On to the end and past it: nothing under the arrow opens.
    for _ in 0..5 {
        press_at(&cards, right);
        settle();
    }
    assert!(in_view(&cards, "Zeta") && labelled(&cards, "Scroll right").is_none());
    assert_eq!(cards.get_opened(), "");
    press_at(&cards, middle(&cards, "Open Zeta"));
    assert_eq!(cards.get_opened(), "Zeta");
    for _ in 0..6 {
        if let Some(arrow) = labelled(&cards, "Scroll left") {
            arrow.invoke_accessible_default_action();
            settle();
        }
    }
    assert!(in_view(&cards, "Alpha") && labelled(&cards, "Scroll left").is_none());
    // Two quick presses are two.
    press_at(&cards, right);
    press_at(&cards, right);
    settle();
    assert!(in_view(&cards, "Zeta"));
}

/// Where the cards fill the row to the pixel, none is taken for one that is cut off.
#[test]
fn a_row_that_its_cards_fill_goes_on_by_all_of_them() {
    let cards = cards(760.0);
    cards.set_card(350.0);
    settle();
    for first in ["Gamma", "Epsilon"] {
        press_at(&cards, middle(&cards, "Scroll right"));
        settle();
        assert_eq!(card(&cards, first), Some((24.0, 374.0)), "{first}");
    }
    assert!(labelled(&cards, "Scroll right").is_none());
    for first in ["Gamma", "Alpha"] {
        press_at(&cards, middle(&cards, "Scroll left"));
        settle();
        assert_eq!(card(&cards, first), Some((24.0, 374.0)), "{first}");
    }
}

/// With the keyboard: Tab comes to the first, and Right and Left go on from it, also when
/// they are pressed faster than the row slides.
#[test]
fn the_arrow_keys_go_along_a_row_of_large_cards() {
    let cards = cards(760.0);
    key(&cards, Key::Tab);
    key(&cards, Key::Tab);
    for name in ["Beta", "Gamma", "Delta"] {
        key(&cards, Key::RightArrow);
        settle();
        assert!(in_view(&cards, name), "{name}");
        // (With a part of the next one beside it: Slint by itself stops at the edge.)
        assert!(card(&cards, name).unwrap().1 <= 688.0, "{name}");
    }
    key(&cards, Key::Return);
    assert_eq!(cards.get_opened(), "Delta");
    // Alt and Left is the app's.
    let alt: slint::SharedString = Key::Alt.into();
    cards.window().dispatch_event(WindowEvent::KeyPressed { text: alt.clone() });
    key(&cards, Key::LeftArrow);
    cards.window().dispatch_event(WindowEvent::KeyReleased { text: alt });
    settle();
    key(&cards, Key::Return);
    assert_eq!((cards.get_back(), cards.get_opened().as_str()), (1, "Delta"));
    for way in [Key::LeftArrow, Key::LeftArrow, Key::LeftArrow, Key::RightArrow, Key::RightArrow] {
        key(&cards, way);
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(40));
    }
    settle();
    key(&cards, Key::Return);
    assert_eq!(cards.get_opened(), "Gamma");
    assert!(in_view(&cards, "Gamma"));
}

/// With a remote or a controller: into the row, along it, and out of it again, and the row
/// is where it was after an arrow that only looked round.
#[test]
fn a_remote_goes_through_a_row_of_large_cards() {
    let cards = cards(760.0);
    let arrow = |way: Way, fresh: bool| {
        arrow_in(&cards, way, fresh, 1);
        settle();
    };
    let opened = || {
        key(&cards, Key::Return);
        settle();
        cards.get_opened().to_string()
    };
    arrow(Way::Down, true);
    arrow(Way::Down, false);
    assert_eq!(opened(), "Alpha");
    assert_eq!(card(&cards, "Alpha"), Some((24.0, 304.0)));
    arrow(Way::Down, false);
    key(&cards, Key::Return);
    settle();
    assert_eq!((cards.get_pressed(), card(&cards, "Alpha")), (1, Some((24.0, 304.0))), "the button below");
    arrow(Way::Up, false);
    for name in ["Beta", "Gamma", "Delta", "Epsilon", "Zeta"] {
        arrow(Way::Right, false);
        assert_eq!(opened(), name);
        assert!(in_view(&cards, name), "{name}");
    }
    // Out of it from the far end, which stays in view.
    arrow(Way::Down, false);
    key(&cards, Key::Return);
    settle();
    assert_eq!(cards.get_pressed(), 2);
    assert!(in_view(&cards, "Zeta"));
}

/// An arrow of a remote, looked round for `late` after the key was pressed.
fn arrow_in(cards: &Cards, way: Way, fresh: bool, late: u64) {
    cards.global::<Reach>().set_going_round(true);
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(late));
    step(
        cards,
        way,
        fresh,
        true,
        |cards| said(cards.global::<Reach>()),
        |cards| cards.global::<Reach>().set_going_round(false),
    );
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(1));
}

/// Arrows quicker than the row slides, on a computer that is slow to hear them, still end
/// with the card whole and a part of the next one beside it.
#[test]
fn a_held_arrow_of_a_remote_ends_with_the_card_in_view() {
    let cards = cards(760.0);
    arrow_in(&cards, Way::Down, true, 1);
    arrow_in(&cards, Way::Down, false, 1);
    settle();
    for name in ["Beta", "Gamma", "Delta"] {
        arrow_in(&cards, Way::Right, false, 33);
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(7));
        key(&cards, Key::Return);
        assert_eq!(cards.get_opened(), name);
    }
    settle();
    assert_eq!(card(&cards, "Delta"), Some((408.0, 688.0)));
}

/// The page scrolls to the row at once as the arrow comes to it, and the row still comes to
/// the card.
#[test]
fn a_row_on_a_page_that_scrolls_comes_to_its_card() {
    let cards = cards(760.0);
    arrow_in(&cards, Way::Down, true, 1);
    settle();
    arrow_in(&cards, Way::Down, false, 1);
    settle();
    arrow_in(&cards, Way::Right, false, 1);
    settle();
    cards.set_scrolls(-60.0);
    arrow_in(&cards, Way::Right, false, 1);
    settle();
    key(&cards, Key::Return);
    assert_eq!(cards.get_opened(), "Gamma");
    assert_eq!(card(&cards, "Gamma"), Some((408.0, 688.0)));
}

/// A finger moves it on a phone, and opens nothing by that.
#[test]
fn a_finger_moves_a_row_of_large_cards() {
    let cards = cards(760.0);
    cards.set_phone(true);
    settle();
    assert!(labelled(&cards, "Scroll right").is_none() && labelled(&cards, "Scroll left").is_none());
    let button = slint::platform::PointerEventButton::Left;
    let y = middle(&cards, "Open Alpha").y;
    let at = |x: f32| slint::LogicalPosition::new(x, y);
    cards.window().dispatch_event(WindowEvent::PointerPressed { position: at(600.0), button });
    for x in (100..600).rev().step_by(50) {
        cards.window().dispatch_event(WindowEvent::PointerMoved { position: at(x as f32) });
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(16));
    }
    cards.window().dispatch_event(WindowEvent::PointerReleased { position: at(100.0), button });
    settle();
    assert_eq!(cards.get_opened(), "");
    assert!(card(&cards, "Alpha").is_none_or(|(from, _)| from < -100.0));
}

/// So many things given away, the first with an hour left and all with long names and prices.
fn given_away(count: usize) -> slint::ModelRc<Giveaway> {
    let one = |at: usize| Giveaway {
        id: format!("id{at}").into(),
        name: format!("Lantern Keepers of the Northern Shore, Part {at}").into(),
        line: "Light the way home along a river that is longer every night, one lantern at a time.".into(),
        store: "A Store With A Name".into(),
        hue: 1,
        was: "CDN$ 79.98".into(),
        left_in: [2, 1, 1, 3][at.min(3)],
        left: if at == 0 { 1 } else { 12 },
        ..Default::default()
    };
    slint::ModelRc::new(slint::VecModel::from((0..count).map(one).collect::<Vec<_>>()))
}

type Box4 = (f32, f32, f32, f32);

fn place(one: &ElementHandle) -> Box4 {
    let (at, size) = (one.absolute_position(), one.size());
    (at.x, at.y, at.x + size.width, at.y + size.height)
}

fn within(inner: Box4, outer: Box4) -> bool {
    inner.0 >= outer.0 - 0.5 && inner.1 >= outer.1 - 0.5 && inner.2 <= outer.2 + 0.5 && inner.3 <= outer.3 + 0.5
}

/// Each says that it is free, what it usually costs and how long is left, and is chosen by
/// its id; and all of them can be asked for where only some are shown.
#[test]
fn what_is_given_away_says_what_it_saves_and_until_when() {
    i_slint_backend_testing::init_no_event_loop();
    let page = Given::new().unwrap();
    page.show().unwrap();
    assert_eq!(page.get_needs(), 0.0, "no room is taken where nothing is given away");
    page.set_games(given_away(8));
    settle();
    let named = |label: &str| ElementHandle::find_by_accessible_label(&page, label).next();
    let first = named("Lantern Keepers of the Northern Shore, Part 0").unwrap();
    let said = first.accessible_description().unwrap();
    assert_eq!(said, "Free. Usually CDN$ 79.98. Ends in 1 hour. A Store With A Name");
    let third = named("Lantern Keepers of the Northern Shore, Part 2").unwrap();
    assert!(third.accessible_description().unwrap().contains("Ends in 12 days"));
    third.invoke_accessible_default_action();
    assert_eq!(page.get_chosen(), "id2");
    first.invoke_accessible_default_action();
    assert_eq!(page.get_chosen(), "id0");
    named("See all 8").unwrap().invoke_accessible_default_action();
    assert_eq!(page.get_all_asked(), 1);
    // All of them are there: nothing more to see.
    page.set_games(given_away(4));
    settle();
    assert!(named("Lantern Keepers of the Northern Shore, Part 3").is_some());
    assert!(ElementHandle::find_by_element_type_name(&page, "ChoiceChip").next().is_none());
}

/// Back from the page of one of them, Return opens the same one again. And where a page has
/// little room below, the others go beside the first from a smaller width on.
#[test]
fn the_keyboard_comes_back_to_the_one_that_was_opened() {
    i_slint_backend_testing::init_no_event_loop();
    for at in ["id0", "id1", "id2"] {
        // (Two are both large, on a wide page.)
        for count in [2, 4] {
            let page = Given::new().unwrap();
            page.show().unwrap();
            page.window().set_size(slint::LogicalSize::new(1000.0, 600.0));
            page.set_keyboard_at(at.into());
            page.set_games(given_away(count));
            settle();
            let text: slint::SharedString = slint::platform::Key::Return.into();
            page.window().dispatch_event(slint::platform::WindowEvent::KeyPressed { text: text.clone() });
            page.window().dispatch_event(slint::platform::WindowEvent::KeyReleased { text });
            settle();
            let there = at != "id2" || count > 2;
            assert_eq!(
                (page.get_chosen().as_str(), page.get_by_keyboard()),
                (if there { at } else { "" }, there),
                "{count}"
            );
        }
    }
    // Once: made anew as the page changes its shape, it does not take the keyboard from where
    // it is by then. It has it again when the person comes back again.
    let page = Given::new().unwrap();
    page.show().unwrap();
    page.window().set_size(slint::LogicalSize::new(1000.0, 600.0));
    let presses = |games: usize| {
        page.set_games(given_away(games));
        settle();
        page.set_chosen("".into());
        let text: slint::SharedString = slint::platform::Key::Return.into();
        page.window().dispatch_event(slint::platform::WindowEvent::KeyPressed { text: text.clone() });
        page.window().dispatch_event(slint::platform::WindowEvent::KeyReleased { text });
        settle();
        page.get_chosen().to_string()
    };
    page.set_keyboard_at("id1".into());
    assert_eq!(presses(4), "id1");
    assert_eq!(presses(2), "", "made anew, as one of the two large ones");
    page.set_keyboard_at("".into());
    settle();
    page.set_keyboard_at("id1".into());
    assert_eq!(presses(4), "id1");
    let page = Given::new().unwrap();
    page.show().unwrap();
    page.window().set_size(slint::LogicalSize::new(850.0, 540.0));
    page.set_games(given_away(3));
    settle();
    let below = page.get_needs();
    page.set_beside_from(780.0);
    settle();
    assert!(page.get_needs() < below * 0.75, "{} of {below}", page.get_needs());
}

/// However little room a card has: beside the price, or on the picture.
#[test]
fn every_one_of_them_says_how_much_is_off() {
    i_slint_backend_testing::init_no_event_loop();
    let page = Given::new().unwrap();
    page.show().unwrap();
    page.set_beside_from(780.0);
    for width in [340.0, 390.0, 700.0, 800.0, 852.0, 1000.0, 1300.0] {
        page.window().set_size(slint::LogicalSize::new(width, 1400.0));
        page.set_compact(width < 600.0);
        page.set_games(given_away(3));
        settle();
        let off: Vec<Box4> = ElementHandle::find_by_accessible_label(&page, "−100%").map(|one| place(&one)).collect();
        for at in 0..3 {
            let name = format!("Lantern Keepers of the Northern Shore, Part {at}");
            let card = place(&ElementHandle::find_by_accessible_label(&page, &name).next().unwrap());
            assert!(off.iter().any(|one| within(*one, card)), "{at} at {width}: {off:?} in {card:?}");
        }
    }
}

/// "Ends within the hour" as long as a language makes it.
const LONG_TIME: &str = "Noch unter 1 Stunde";

/// Has it room for the longest words, drawn no smaller than 0.72 of this size? (Each letter is
/// half as wide as it is high here, and the clock before them takes 1.4 of the height.)
fn is_whole(time: &ElementHandle, size: f32) -> bool {
    let words = LONG_TIME.chars().count() as f32 * 0.5 + 1.4;
    time.size().width + 0.5 >= words * size * 0.72
}

/// Is all that is said of one of them inside it, and the time not cut short?
fn words_are_within(one: &ElementHandle, what: &str) {
    let mine = place(one);
    let parts = |of: &ElementHandle, kind: &str| of.query_descendants().match_inherits(kind).find_all();
    for part in ["Price", "TimeLeft", "FromStore", "Marquee"].iter().flat_map(|kind| parts(one, kind)) {
        assert!(within(place(&part), mine), "{what}: {:?} in {mine:?}", place(&part));
    }
    // In each of these the last is drawn, and those before it measure.
    for price in parts(one, "Price") {
        for words in parts(parts(&price, "Cost").last().unwrap(), "Text") {
            let label = words.accessible_label().unwrap_or_default();
            assert!(within(place(&words), place(&price)), "{what}: {label:?} {:?} in {mine:?}", place(&words));
        }
    }
    let times = parts(one, "TimeLeft");
    assert_eq!(times.len(), 1, "{what}: how long is left");
    assert!(is_whole(&times[0], 12.0), "{what}: {:?}", times[0].size());
}

/// However wide the page is and however many there are, each has a place of its own, inside
/// the banner, and its words are inside that place.
#[test]
fn what_is_given_away_fits_on_every_page() {
    i_slint_backend_testing::init_no_event_loop();
    // How many are shown of so many, at each width.
    let shown = |width: i32, count: usize| match width {
        320 | 412 => count.min(4),
        640 | 760 => [1, 2, 3, 4, 5, 5, 5, 5][count - 1],
        900 | 1180 => count.min(4),
        _ => [1, 2, 3, 4, 5, 5, 7, 7][count - 1],
    };
    for (width, compact) in
        [(320, true), (412, true), (640, false), (760, false), (900, false), (1180, false), (1700, false)]
    {
        for count in 1..=8 {
            let page = Given::new().unwrap();
            page.set_compact(compact);
            page.set_games(given_away(count));
            page.global::<Gifts>().set_long_words(LONG_TIME.into());
            page.window().set_size(slint::LogicalSize::new(width as f32, 1400.0));
            page.show().unwrap();
            settle();
            let what = format!("{count} on {width}");
            let whole = (0.0, 0.0, width as f32, page.get_needs());
            // (Not the one that only measures how high a line is.)
            let all: Vec<ElementHandle> = ["GiftLead", "GiftLine"]
                .iter()
                .flat_map(|kind| page.root_element().query_descendants().match_inherits(*kind).find_all())
                .filter(|one| one.accessible_label().is_some_and(|name| !name.is_empty()))
                .collect();
            assert_eq!(all.len(), shown(width, count), "{what}");
            let more = page.root_element().query_descendants().match_inherits("ChoiceChip").find_all();
            assert_eq!(!more.is_empty(), all.len() < count, "{what}: all of them can be asked for");
            for (at, one) in all.iter().enumerate() {
                let mine = place(one);
                assert!(within(mine, whole), "{what}: {mine:?} in {whole:?}");
                for other in &all[..at] {
                    let other = place(other);
                    let apart = mine.0 >= other.2 || other.0 >= mine.2 || mine.1 >= other.3 || other.1 >= mine.3;
                    assert!(apart, "{what}: {mine:?} lies on {other:?}");
                }
                words_are_within(one, &what);
            }
        }
    }
}

/// On a TV the one the remote is on is in sight whole, whichever it is and however large the
/// text, and it alone is the one a screen reader is told of.
#[test]
fn on_a_tv_the_giveaway_the_remote_is_on_is_in_sight() {
    i_slint_backend_testing::init_no_event_loop();
    for (width, height, text) in [(1920.0, 1080.0, 1.0), (1280.0, 800.0, 1.0), (1920.0, 1080.0, 1.4)] {
        for count in [1, 2, 3, 8] {
            let tv = GivenTv::new().unwrap();
            tv.set_text_size(text);
            tv.set_games(given_away(count));
            tv.global::<Gifts>().set_long_words(LONG_TIME.into());
            tv.window().set_size(slint::LogicalSize::new(width, height));
            tv.show().unwrap();
            for at in (0..count).chain((0..count).rev()) {
                tv.set_at(at as i32);
                settle();
                let banner =
                    tv.root_element().query_descendants().match_inherits("TvGiveawayBanner").find_first().unwrap();
                let name = format!("Lantern Keepers of the Northern Shore, Part {at}");
                let on = banner.query_descendants().match_inherits("TvGift").find_all();
                let on =
                    on.iter().find(|one| one.accessible_label().is_some_and(|label| label == name.as_str())).unwrap();
                assert!(
                    within(place(on), place(&banner)),
                    "{at} of {count} on {width}: {:?} in {:?}",
                    place(on),
                    place(&banner)
                );
                let told = banner.query_descendants().match_inherits("TvGift").find_all();
                let told: Vec<_> = told.iter().filter(|one| one.accessible_item_index() == Some(90)).collect();
                assert_eq!(told.len(), 1, "one is told of");
                assert_eq!(told[0].accessible_label().unwrap(), name.as_str());
                for time in banner.query_descendants().match_inherits("TimeLeft").find_all() {
                    assert!(is_whole(&time, 12.5 * height / 540.0 * text), "{:?} on {width}", time.size());
                }
                on.invoke_accessible_default_action();
                assert_eq!(tv.get_chosen(), at as i32);
            }
        }
    }
}

fn listening(live: bool, compact: bool) -> Listening {
    let window = Listening::new().unwrap();
    window.window().set_size(slint::LogicalSize::new(if compact { 390.0 } else { 900.0 }, 560.0));
    window.set_on(on_air(live));
    window.set_compact(compact);
    window.show().unwrap();
    settle();
    window
}

fn named(window: &Listening, label: &str) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, label).next()
}

/// Every button of the bar reaches the app, from a screen reader as well, and a phone's bar
/// has all of a desk's once it is opened.
#[test]
fn the_bar_has_the_same_buttons_on_a_phone() {
    i_slint_backend_testing::init_no_event_loop();
    for compact in [false, true] {
        let window = listening(false, compact);
        if compact {
            assert!(named(&window, "Back 15 seconds").is_none(), "there is no room for it yet");
            named(&window, "More buttons").unwrap().invoke_accessible_default_action();
            settle();
            assert!(window.get_open());
        }
        for (label, told) in [
            ("Pause", "toggle"),
            ("Back 15 seconds", "skip -15"),
            ("Forward 30 seconds", "skip 30"),
            ("Save it", "keep"),
            ("Open in another player", "elsewhere"),
            // On a wide bar its name leads there.
            (if compact { "Every episode" } else { "What it is" }, "show"),
            ("Stop", "stop"),
        ] {
            let label = if label == "What it is" { window.get_on().name.to_string() } else { label.to_string() };
            let label = label.as_str();
            named(&window, label).unwrap_or_else(|| panic!("no {label:?}")).invoke_accessible_default_action();
            assert_eq!(window.get_told(), told);
        }
    }
}

/// Right on a remote comes to each button of the bar in turn, whether or not there is a field
/// on the page to write in, and not to the line, which a remote could not leave sideways.
#[test]
fn a_remote_goes_along_the_bar() {
    i_slint_backend_testing::init_no_event_loop();
    for searches in [false, true] {
        for live in [false, true] {
            let window = listening(live, false);
            window.set_searches(searches);
            settle();
            let (first, others): (_, &[&str]) = match live {
                false => ("show", &["skip -15", "toggle", "skip 30", "keep", "elsewhere", "stop"]),
                true => ("show", &["toggle", "keep", "elsewhere", "stop"]),
            };
            let arrow = |way: Way| {
                window.global::<Reach>().set_going_round(true);
                i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(1));
                step(
                    &window,
                    way,
                    false,
                    true,
                    |window| said(window.global::<Reach>()),
                    |window| window.global::<Reach>().set_going_round(false),
                );
                settle();
                window.window().dispatch_event(WindowEvent::KeyPressed { text: Key::Return.into() });
                window.window().dispatch_event(WindowEvent::KeyReleased { text: Key::Return.into() });
                settle();
                window.get_told().to_string()
            };
            let what = format!("a field: {searches}, live: {live}");
            // (Down to the bar, which it comes to somewhere, and to the beginning of it.)
            for _ in 0..8 {
                arrow(Way::Down);
            }
            let back: Vec<String> = (0..8).map(|_| arrow(Way::Left)).collect();
            assert_eq!(back.last().map(String::as_str), Some(first), "{what}: {back:?}");
            let along: Vec<String> = others.iter().map(|_| arrow(Way::Right)).collect();
            assert_eq!(along, others, "{what}");
        }
    }
}

/// A station has no beginning to go back to: neither the line nor the buttons that skip.
#[test]
fn a_station_cannot_be_wound() {
    i_slint_backend_testing::init_no_event_loop();
    for compact in [false, true] {
        let window = listening(true, compact);
        window.set_open(true);
        settle();
        assert!(named(&window, "Saved: press to let go of it").is_some());
        for label in ["Back 15 seconds", "Forward 30 seconds", "How far along it is", "Every episode"] {
            assert!(named(&window, label).is_none(), "{label:?} is there");
        }
    }
}

/// Dragging along the line asks for a place once, where it is let go of: each place asked
/// for is a new download. The arrow keys go a little way.
#[test]
fn the_line_asks_for_the_place_it_is_let_go_at() {
    i_slint_backend_testing::init_no_event_loop();
    let window = listening(false, false);
    let line = named(&window, "How far along it is").unwrap();
    let (at, size) = (line.absolute_position(), line.size());
    let place = |part: f32| slint::LogicalPosition::new(at.x + size.width * part, at.y + size.height / 2.0);
    let button = slint::platform::PointerEventButton::Left;
    window.window().dispatch_event(WindowEvent::PointerPressed { position: place(0.2), button });
    window.window().dispatch_event(WindowEvent::PointerMoved { position: place(0.6) });
    assert_eq!(window.get_told(), "", "it has not been let go of");
    window.window().dispatch_event(WindowEvent::PointerMoved { position: place(0.75) });
    window.window().dispatch_event(WindowEvent::PointerReleased { position: place(0.75), button });
    assert_eq!(window.get_told(), "to 75");
    window.window().dispatch_event(WindowEvent::PointerPressed { position: place(0.9), button });
    window.window().dispatch_event(WindowEvent::PointerMoved { position: place(1.4) });
    window.window().dispatch_event(WindowEvent::PointerReleased { position: place(1.4), button });
    assert_eq!(window.get_told(), "to 100", "past the end is the end");
    line.invoke_accessible_increment_action();
    assert_eq!(window.get_told(), "to 42");
}

/// What cannot be played says why, where the line about it was.
#[test]
fn the_bar_says_why_it_cannot_play() {
    i_slint_backend_testing::init_no_event_loop();
    let window = listening(true, false);
    let says = |text: &str| ElementHandle::find_by_accessible_label(&window, text).next().is_some();
    assert!(!says("The station did not answer."));
    window.set_on(crumpet_kit::ui::SoundOn { state: 4, trouble: "The station did not answer.".into(), ..on_air(true) });
    settle();
    assert!(says("The station did not answer."));
    assert!(named(&window, "Play").is_some(), "it can be tried again");
}

/// The bar has room for two lines: a long name is not shown whole there where nothing may
/// move, and where it moves, it comes to rest.
#[test]
fn a_long_name_stays_within_the_bar() {
    i_slint_backend_testing::init_no_event_loop();
    for (compact, still) in [(false, true), (true, true), (true, false)] {
        let window = listening(true, compact);
        window.global::<Theme>().set_reduce_motion(still);
        let long = "The programme with by far the longest name of all there are on the air tonight".to_string();
        window.set_on(crumpet_kit::ui::SoundOn { name: long.clone().into(), line: long.into(), ..on_air(true) });
        settle();
        let lines = || ElementHandle::find_by_element_type_name(&window, "Marquee").collect::<Vec<_>>();
        let bar = ElementHandle::find_by_element_type_name(&window, "PlayerBar").next().unwrap();
        let bar = (bar.absolute_position().y, bar.absolute_position().y + bar.size().height);
        let inside: Vec<_> = lines().into_iter().filter(|line| line.absolute_position().y >= bar.0 - 30.0).collect();
        assert_eq!(inside.len(), 2, "{compact} {still}");
        for line in inside {
            let (top, high) = (line.absolute_position().y, line.size().height);
            assert!(top >= bar.0 && top + high <= bar.1 && high < 26.0, "{compact} {still}: {top} {high} in {bar:?}");
        }
        // How far to the left its words are: looked at for three seconds.
        let gone = || {
            let labels = || ElementHandle::find_by_element_id(&window, "Marquee::label");
            let words = || labels().map(|at| at.absolute_position()).filter(|at| at.y >= bar.0).map(|at| at.x);
            let first: Vec<f32> = words().collect();
            (0..30).any(|_| {
                i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(100));
                words().zip(&first).any(|(now, first)| (now - first).abs() > 1.0)
            })
        };
        assert_eq!(gone(), !still, "{compact} {still}");
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_secs(120));
        assert!(!gone(), "it goes on and on");
    }
}

/// An episode is played and marked by two buttons of its own, and a tile by a press.
#[test]
fn tiles_and_episodes_are_pressed() {
    i_slint_backend_testing::init_no_event_loop();
    let window = listening(false, false);
    named(&window, "Radio of the North").unwrap().invoke_accessible_default_action();
    assert_eq!(window.get_told(), "tile");
    named(&window, "The first episode").unwrap().invoke_accessible_default_action();
    assert_eq!(window.get_told(), "play");
    named(&window, "Mark as heard").unwrap().invoke_accessible_default_action();
    assert_eq!(window.get_told(), "heard");
    named(&window, "Heard: press if it was not").unwrap().invoke_accessible_default_action();
    assert_eq!(window.get_told(), "not heard");
    // What is seen of them is told as well, and of what is alike, which one it is.
    let of = |label: &str| named(&window, label).unwrap().accessible_description().unwrap_or_default();
    assert_eq!(of("Radio of the North"), "Norway · 128 kbps · Playing");
    assert_eq!(of("A show with quite a long name"), "Somebody · Saved");
    assert_eq!(of("One that was heard"), "5 December · 40 min · Heard");
    assert_eq!((of("Mark as heard"), of("Play")), ("The first episode".into(), "The first episode".into()));
}

/// What makers write about an episode is often long: two lines of it are shown.
#[test]
fn an_episodes_words_take_two_lines() {
    i_slint_backend_testing::init_no_event_loop();
    let window = listening(false, true);
    let row = |label: &str| named(&window, label).unwrap().size().height;
    let (words, none) = (row("The first episode"), row("One that was heard"));
    assert!(words > none + 30.0 && words < none + 55.0, "{words} beside {none}");
}

/// A remote's buttons tell which one was pressed, say in words what the one it is on does,
/// and leave out what a station cannot do.
#[test]
fn a_remote_has_the_bars_buttons() {
    i_slint_backend_testing::init_no_event_loop();
    let has = |window: &FromTheSofa, label: &str| ElementHandle::find_by_accessible_label(window, label).next();
    let buttons = [
        "Back 15 seconds",
        "Pause",
        "Forward 30 seconds",
        "Save it",
        "Open in another player",
        "Stop",
        "Every episode",
    ];
    let window = FromTheSofa::new().unwrap();
    window.set_on(on_air(false));
    window.show().unwrap();
    settle();
    for (key, label) in buttons.iter().enumerate() {
        has(&window, label).unwrap_or_else(|| panic!("no {label:?}")).invoke_accessible_default_action();
        assert_eq!(window.get_pressed(), key as i32, "{label:?}");
    }
    window.set_on(on_air(true));
    settle();
    assert!(has(&window, "Back 15 seconds").is_none() && has(&window, "Forward 30 seconds").is_none());
    assert!(has(&window, "Stop").is_some() && has(&window, "Every episode").is_none());
}
