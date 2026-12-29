use crate::{Pictures, Reach, SigningIn, Sounds, SystemKeyboard, Theme, Trial};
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
        let here = ["Sign in on this TV", "Stop waiting for the shop", CODE, LETTERS, waits, how];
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
    }
    let press = |label: &str| there(label).unwrap().invoke_accessible_default_action();
    press("Sign in on this TV");
    assert_eq!((window.get_here(), window.get_stopped()), (1, 0));
    press("Stop waiting for the shop");
    assert_eq!((window.get_here(), window.get_stopped()), (1, 1));
    // What is sent is sealed with this device's own code, and it says which device that is.
    let sealed = |on: &str| format!("What your phone sends is sealed with a key made from this code, which only this {on} has: enter it nowhere else. Both must be on the same home network.");
    assert!(there(&sealed("TV")).is_some() && there(&sealed("handheld")).is_none());
    window.set_handheld(true);
    settle();
    assert!(there(&sealed("TV")).is_none() && there(&sealed("handheld")).is_some());
    // The answer is there: nothing is waited for any more, whatever is still shown.
    window.set_answered(true);
    settle();
    assert!(there("One moment…").is_some() && there(waits).is_none());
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
