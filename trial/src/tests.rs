use crate::{on_air, FromTheSofa, Listening, Pictures, Reach, Sounds, SystemKeyboard, Theme, Trial};
use crumpet_kit::around::{step, Place, Told, Way};
use i_slint_backend_testing::ElementHandle;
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
    let reach = trial.global::<Reach>();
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
    assert!(words > none + 20.0 && words < none + 55.0, "{words} beside {none}");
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
