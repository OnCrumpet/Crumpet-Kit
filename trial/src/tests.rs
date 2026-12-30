use crate::{Cards, Covers, Pictures, Places, Reach, Records, SigningIn, Sounds, SystemKeyboard, Theme, Trial};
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
    // Where no other device can be used, no code is shown that would lead nowhere.
    window.set_handheld(true);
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

fn colour(red: u8, green: u8, blue: u8, width: u32, height: u32) -> Image {
    let mut art = SharedPixelBuffer::<Rgb8Pixel>::new(width, height);
    art.make_mut_slice().fill(Rgb8Pixel::new(red, green, blue));
    Image::from_rgb8(art)
}

/// A cover is pressed with the mouse, a key or a screen reader, once for each press, and
/// says what it is.
#[test]
fn a_cover_is_pressed_once_and_says_what_it_is() {
    i_slint_backend_testing::init_no_event_loop();
    let covers = Covers::new().unwrap();
    covers.show().unwrap();
    settle();
    let card = ElementHandle::find_by_accessible_label(&covers, "Middlemarch").next().unwrap();
    assert_eq!(card.accessible_description().unwrap(), "George Eliot");
    card.invoke_accessible_default_action();
    assert_eq!(covers.get_pressed(), 0);

    // Tab comes to the first, says so, and Return held down is one press.
    let tab: slint::SharedString = Key::Tab.into();
    covers.window().dispatch_event(WindowEvent::KeyPressed { text: tab.clone() });
    covers.window().dispatch_event(WindowEvent::KeyReleased { text: tab.clone() });
    covers.window().dispatch_event(WindowEvent::KeyPressed { text: tab.clone() });
    covers.window().dispatch_event(WindowEvent::KeyReleased { text: tab });
    settle();
    assert_eq!(covers.get_reached(), 1);
    let enter: slint::SharedString = Key::Return.into();
    covers.window().dispatch_event(WindowEvent::KeyPressed { text: enter.clone() });
    assert_eq!(covers.get_pressed(), 1);
    covers.set_names(covers.get_names());
    covers.window().dispatch_event(WindowEvent::KeyPressRepeated { text: enter.clone() });
    covers.window().dispatch_event(WindowEvent::KeyReleased { text: enter });
}

/// On a TV the page has the keyboard: a card never takes it.
#[test]
fn a_cover_on_a_tv_leaves_the_keyboard_to_the_page() {
    i_slint_backend_testing::init_no_event_loop();
    let covers = Covers::new().unwrap();
    covers.set_tv(true);
    covers.show().unwrap();
    settle();
    for text in [Key::Tab, Key::Return] {
        let text: slint::SharedString = text.into();
        covers.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
        covers.window().dispatch_event(WindowEvent::KeyReleased { text });
    }
    settle();
    assert_eq!([covers.get_reached(), covers.get_pressed()], [-1, -1]);
}

/// A picture is asked for once its card is in view, and not before.
#[test]
fn a_cover_says_when_it_is_seen() {
    i_slint_backend_testing::init_no_event_loop();
    let covers = Covers::new().unwrap();
    covers.set_in_view(false);
    covers.show().unwrap();
    settle();
    let before = covers.get_seen();
    covers.set_in_view(true);
    settle();
    assert_eq!(covers.get_seen(), before + 5);
}

/// The picture is drawn where there is one, whole where it is of another shape, and never
/// for what is for adults.
#[test]
fn a_cover_shows_its_picture_and_hides_what_is_for_adults() {
    const WIDE: usize = 1040;
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Drawn(window.clone()))).unwrap();
    let covers = Covers::new().unwrap();
    covers.show().unwrap();
    window.set_size(PhysicalSize::new(WIDE as u32, 320));
    let draw = |picture: Image| {
        covers.set_picture(picture);
        let mut seen = vec![Rgb8Pixel::default(); WIDE * 320];
        assert!(window.draw_if_needed(|renderer| {
            renderer.render(&mut seen, WIDE);
        }));
        seen
    };
    // The third and the fifth have the picture; the fifth is for adults. Cards of 148 px, 20
    // apart, from 24 on; the cover is 222 px high.
    let at = |seen: &[Rgb8Pixel], card: usize, down: usize| seen[(24 + down) * WIDE + 24 + card * 168 + 74];
    let green = Rgb8Pixel::new(0, 255, 0);
    let seen = draw(colour(0, 255, 0, 200, 300));
    assert_eq!([at(&seen, 2, 20), at(&seen, 2, 110)], [green, green]);
    assert!((0..222).all(|down| at(&seen, 4, down) != green));
    // A square one stands in the middle, with ground above it.
    let seen = draw(colour(0, 255, 0, 300, 300));
    assert_eq!(at(&seen, 2, 110), green);
    assert_ne!(at(&seen, 2, 20), green);
    if let Ok(file) = std::env::var("COVERS_PPM") {
        let pixels: Vec<u8> = seen.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        std::fs::write(file, [format!("P6 {WIDE} 320 255\n").as_bytes(), &pixels].concat()).unwrap();
    }
}

/// Without a picture of a cover's shape, one of another shape fills it, with the name on it
/// where white words can be read whatever the picture is; and never for what is for adults.
#[test]
fn a_wide_picture_stands_in_for_a_cover_with_the_name_on_it() {
    const WIDE: usize = 1040;
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Drawn(window.clone()))).unwrap();
    let covers = Covers::new().unwrap();
    covers.set_picture(colour(0, 255, 0, 200, 300));
    covers.set_wide(colour(255, 255, 255, 320, 180));
    covers.set_mark(colour(255, 0, 0, 32, 32));
    covers.show().unwrap();
    window.set_size(PhysicalSize::new(WIDE as u32, 320));
    let mut seen = vec![Rgb8Pixel::default(); WIDE * 320];
    assert!(window.draw_if_needed(|renderer| {
        renderer.render(&mut seen, WIDE);
    }));
    let at = |card: usize, across: usize, down: usize| seen[(24 + down) * WIDE + 24 + card * 168 + across];
    let (white, red) = (Rgb8Pixel::new(255, 255, 255), Rgb8Pixel::new(255, 0, 0));
    // The first and the second have no picture of their own; the third has.
    assert_eq!([at(0, 74, 20), at(0, 4, 20), at(1, 4, 20)], [white; 3]);
    assert_eq!(at(2, 74, 20), Rgb8Pixel::new(0, 255, 0));
    assert!((0..222).all(|down| at(4, 4, down) != white), "for adults");
    // The sign is on the second alone, in its upper corner.
    let corner = |card: usize| (110..148).any(|across| (0..40).any(|down| at(card, across, down) == red));
    assert_eq!([corner(0), corner(1), corner(2)], [false, true, false]);
    // From where the long name of the second begins, the ground beside it is dark enough.
    let words = |down: &usize| (12..136).any(|across| at(1, across, *down) == white);
    let dark = |down: usize| {
        let part = |value: u8| {
            let value = f64::from(value) / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        let ground = at(1, 4, down);
        let light = 0.2126 * part(ground.r) + 0.7152 * part(ground.g) + 0.0722 * part(ground.b);
        1.05 / (light + 0.05) >= 4.5
    };
    let named: Vec<usize> = (112..222).filter(words).filter(|down| at(1, 4, *down) != white).collect();
    assert!(named.len() > 20, "the name is on it: {named:?}");
    assert!(named.iter().all(|down| dark(*down)), "{named:?}");
    if let Ok(file) = std::env::var("WIDE_PPM") {
        let pixels: Vec<u8> = seen.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        std::fs::write(file, [format!("P6 {WIDE} 320 255\n").as_bytes(), &pixels].concat()).unwrap();
    }
}

fn press(window: &slint::Window, text: Key) {
    let text: slint::SharedString = text.into();
    window.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window.dispatch_event(WindowEvent::KeyReleased { text });
}

/// A place says to a screen reader all that is drawn on it, is pressed with the keyboard, and
/// is no button where pressing it would do nothing.
#[test]
fn a_place_says_how_and_is_pressed_only_where_it_leads_somewhere() {
    i_slint_backend_testing::init_no_event_loop();
    let places = Places::new().unwrap();
    places.show().unwrap();
    settle();
    let called = |name: &str| ElementHandle::find_by_accessible_label(&places, name).next().unwrap();
    let apple = called("Apple TV");
    assert_eq!(
        apple.accessible_description().unwrap(),
        "Rent from €3.99. Search there. It may not be there in your country."
    );
    apple.invoke_accessible_default_action();
    assert_eq!((places.get_pressed(), places.get_presses()), (2, 1));
    let cinema = called("A cinema");
    assert_eq!(cinema.accessible_enabled(), Some(false));
    cinema.invoke_accessible_default_action();
    assert_eq!(places.get_presses(), 1);

    for on in 0..3 {
        press(places.window(), Key::Tab);
        press(places.window(), Key::Return);
        assert_eq!((places.get_pressed(), places.get_presses()), (on, 2 + on));
    }
    // (The one that leads nowhere is passed over: after the last comes the first again.)
    press(places.window(), Key::Tab);
    press(places.window(), Key::Return);
    assert_eq!((places.get_pressed(), places.get_presses()), (0, 5));
}

/// Pressed by a pointer once for each click, and by a key that is held down only once.
#[test]
fn a_place_is_pressed_by_a_pointer_and_once_by_a_held_key() {
    i_slint_backend_testing::init_no_event_loop();
    let places = Places::new().unwrap();
    places.show().unwrap();
    settle();
    let click = |name: &str| {
        let place = ElementHandle::find_by_accessible_label(&places, name).next().unwrap();
        let (at, size) = (place.absolute_position(), place.size());
        let position = slint::LogicalPosition::new(at.x + size.width / 2.0, at.y + size.height / 2.0);
        let button = slint::platform::PointerEventButton::Left;
        places.window().dispatch_event(WindowEvent::PointerMoved { position });
        places.window().dispatch_event(WindowEvent::PointerPressed { position, button });
        places.window().dispatch_event(WindowEvent::PointerReleased { position, button });
        settle();
    };
    click("Netflix");
    assert_eq!((places.get_pressed(), places.get_presses()), (1, 1));
    click("A cinema");
    assert_eq!(places.get_presses(), 1, "it leads nowhere");

    press(places.window(), Key::Tab);
    let text: slint::SharedString = Key::Return.into();
    places.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    for _ in 0..5 {
        places.window().dispatch_event(WindowEvent::KeyPressRepeated { text: text.clone() });
    }
    places.window().dispatch_event(WindowEvent::KeyReleased { text });
    assert_eq!(places.get_presses(), 2, "held down");
}

/// A page has a screen reader say the place the remote is on by the number it gave that place.
#[test]
fn only_the_place_the_remote_is_on_has_the_pages_number() {
    i_slint_backend_testing::init_no_event_loop();
    let places = Places::new().unwrap();
    places.set_tv(true);
    places.set_told(7);
    places.show().unwrap();
    settle();
    let number = || {
        let place = ElementHandle::find_by_accessible_label(&places, "Apple TV").next().unwrap();
        place.accessible_item_index()
    };
    let away = number();
    places.set_on(2);
    assert_eq!(number(), Some(7));
    places.set_on(1);
    assert_eq!(number(), away);
    assert_ne!(away, Some(7));
}

/// On a TV the page has the keyboard: a place never takes it.
#[test]
fn a_place_on_a_tv_leaves_the_keyboard_to_the_page() {
    i_slint_backend_testing::init_no_event_loop();
    let places = Places::new().unwrap();
    places.set_tv(true);
    places.show().unwrap();
    settle();
    press(places.window(), Key::Tab);
    press(places.window(), Key::Return);
    assert_eq!(places.get_presses(), 0);
}

/// Drawn wide, narrow and on a TV: a service's wide logo is shown whole, the one the remote
/// is on stands out from the others and from itself, and what is not certain is written on it.
#[test]
fn a_place_is_drawn_with_its_logo_whole() {
    const HIGH: usize = 460;
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Drawn(window.clone()))).unwrap();
    let places = Places::new().unwrap();
    places.set_logo(colour(229, 9, 20, 300, 80));
    places.show().unwrap();
    let red = Rgb8Pixel::new(229, 9, 20);
    let draw = |wide: usize| {
        window.set_size(PhysicalSize::new(wide as u32, HIGH as u32));
        window.request_redraw();
        // (Its colours change over a moment.)
        std::thread::sleep(std::time::Duration::from_millis(400));
        slint::platform::update_timers_and_animations();
        let mut seen = vec![Rgb8Pixel::default(); wide * HIGH];
        assert!(window.draw_if_needed(|renderer| {
            renderer.render(&mut seen, wide);
        }));
        seen
    };
    // Which lines of the picture two drawings differ in.
    let differ = |one: &[Rgb8Pixel], other: &[Rgb8Pixel], wide: usize| -> Vec<usize> {
        (0..HIGH).filter(|line| one[line * wide..][..wide] != other[line * wide..][..wide]).collect()
    };
    for (name, wide, tv) in [("wide", 520, false), ("narrow", 330, false), ("tv", 520, true)] {
        places.set_tv(tv);
        places.set_on(if tv { 1 } else { -1 });
        let seen = draw(wide);
        let of_logo: Vec<usize> = (0..seen.len()).filter(|at| seen[*at] == red).collect();
        let across = |of: usize| of % wide;
        let (left, right) =
            (of_logo.iter().map(|at| across(*at)).min().unwrap(), of_logo.iter().map(|at| across(*at)).max().unwrap());
        let (top, bottom) = (of_logo[0] / wide, of_logo.last().unwrap() / wide);
        let shape = (right - left + 1) as f32 / (bottom - top + 1) as f32;
        assert!((shape - 300.0 / 80.0).abs() < 0.3, "{name}: {shape}");
        if let Ok(folder) = std::env::var("PLACES_PPM") {
            let pixels: Vec<u8> = seen.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
            let ppm = [format!("P6 {wide} {HIGH} 255\n").as_bytes(), &pixels].concat();
            std::fs::write(format!("{folder}/{name}.ppm"), ppm).unwrap();
        }
        if tv {
            // Only that one is drawn otherwise once the remote has gone, and all round.
            places.set_on(-1);
            let lines = differ(&seen, &draw(wide), wide);
            assert!(lines.first().is_some_and(|first| *first < top), "above the logo: {lines:?}");
            assert!(lines.last().is_some_and(|last| *last > bottom), "and below it: {lines:?}");
            assert!(lines.len() < 100, "one of them: {lines:?}");
        }
        if name == "wide" {
            // The keyboard is seen to be on one, by a ring all round it.
            window.dispatch_event(WindowEvent::WindowActiveChanged(true));
            press(&window, Key::Tab);
            let lines = differ(&seen, &draw(wide), wide);
            assert!((40..90).contains(&lines.len()), "one of them has the keyboard: {lines:?}");
        }
        for (what, of) in [("doubt", places.get_of_doubt()), ("action", places.get_of_action())] {
            let of = of.to_argb_u8();
            assert!(seen.contains(&Rgb8Pixel::new(of.red, of.green, of.blue)), "{name}: the {what} is written on it");
        }
    }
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
    cards.set_scrolls(300.0);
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

/// Every pixel of the records' window, drawn without a graphics card.
fn drawn(records: &Records, window: &MinimalSoftwareWindow, wide: usize, high: usize) -> Vec<Rgb8Pixel> {
    records.show().unwrap();
    window.set_size(PhysicalSize::new(wide as u32, high as u32));
    window.request_redraw();
    let mut seen = vec![Rgb8Pixel::default(); wide * high];
    assert!(window.draw_if_needed(|renderer| {
        renderer.render(&mut seen, wide);
    }));
    seen
}

/// A record without a picture has a figure on it: each number another one, the same for the
/// same number, never under its name; and the picture where there is one.
#[test]
fn a_record_without_a_picture_has_a_cover_of_its_own() {
    const WIDE: usize = 1360;
    const HIGH: usize = 620;
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Drawn(window.clone()))).unwrap();
    let records = Records::new().unwrap();
    records.global::<Theme>().set_mode(2);
    records.set_picture(colour(0, 255, 0, 300, 300));
    let seen = drawn(&records, &window, WIDE, HIGH);
    if let Ok(file) = std::env::var("RECORDS_PPM") {
        let pixels: Vec<u8> = seen.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        std::fs::write(file, [format!("P6 {WIDE} {HIGH} 255\n").as_bytes(), &pixels].concat()).unwrap();
    }
    // Covers of 146 px, 18 apart, from 24 on.
    let at = |card: usize, across: usize, down: usize| seen[(24 + down) * WIDE + 24 + card * 164 + across];
    // The figure as its shape alone: where it is not the paper.
    let shape = |card: usize| -> Vec<bool> {
        let paper = at(card, 73, 141);
        (0..80)
            .flat_map(|down| (3..143).map(move |across| (across, down)))
            .map(|(x, y)| at(card, x, y) != paper)
            .collect()
    };
    let shapes: Vec<Vec<bool>> = (0..8).map(shape).collect();
    for (one, figure) in shapes.iter().enumerate() {
        let inked = figure.iter().filter(|there| **there).count();
        assert!(inked > figure.len() / 10, "figure {one} is hardly there: {inked}");
        for (other, beside) in shapes.iter().enumerate().skip(one + 1) {
            let apart = figure.iter().zip(beside).filter(|(a, b)| a != b).count();
            assert!(apart > figure.len() / 20, "{one} and {other} look the same");
        }
        // Beside the words there is the paper alone.
        assert!((124..138).all(|down| at(one, 6, down) == at(one, 73, 141)), "figure {one} is under its name");
    }
    // The one with a picture shows that.
    let row = 24 + 146 + 8 + 20;
    let green =
        |across: usize| (row..HIGH).any(|down| seen[down * WIDE + 24 + 2 * 164 + across] == Rgb8Pixel::new(0, 255, 0));
    assert!(green(4) && green(74));
}

/// A song that opens something is pressed with the keyboard and by a screen reader; one that
/// is only to be read is neither a button nor on the keyboard's way.
#[test]
fn a_song_is_pressed_only_where_it_opens_something() {
    i_slint_backend_testing::init_no_event_loop();
    let records = Records::new().unwrap();
    records.show().unwrap();
    settle();
    let called = |name: &str| ElementHandle::find_by_accessible_label(&records, name).next().unwrap();
    let first = called("1. Low Tide");
    assert_eq!(first.accessible_role(), Some(i_slint_backend_testing::AccessibleRole::Button));
    assert_eq!(first.accessible_description().unwrap(), "3:42");
    first.invoke_accessible_default_action();
    assert_eq!((records.get_pressed(), records.get_presses()), (1, 1));
    let last = called("3. Only to be read");
    assert_eq!(last.accessible_role(), Some(i_slint_backend_testing::AccessibleRole::Text));
    assert_eq!(last.accessible_description().unwrap(), "58 seconds");
    last.invoke_accessible_default_action();
    assert_eq!(records.get_presses(), 1);
    // Eleven covers come before the songs; past the second there is nothing left but the first cover.
    for _ in 0..13 {
        press(records.window(), Key::Tab);
    }
    press(records.window(), Key::Return);
    assert_eq!((records.get_pressed(), records.get_presses()), (2, 2));
    press(records.window(), Key::Tab);
    press(records.window(), Key::Return);
    assert_ne!(records.get_pressed(), 3);
}

/// On a TV the page has the keyboard: a song never takes it, and says when the remote is on it.
#[test]
fn a_song_on_a_tv_leaves_the_keyboard_to_the_page() {
    i_slint_backend_testing::init_no_event_loop();
    let records = Records::new().unwrap();
    records.set_tv(true);
    records.set_on(1);
    records.show().unwrap();
    settle();
    for text in [Key::Tab, Key::Return] {
        press(records.window(), text);
    }
    assert_eq!(records.get_presses(), 0);
}
