use crate::{Pictures, Reach, Sounds, SystemKeyboard, Theme, Trial};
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
    // A theme of the person's own, for dark pages alone: light ones stay as they are, and
    // so does what a warning is drawn in.
    let (night, warn) = (slint::Color::from_rgb_u8(1, 2, 3), theme.get_warn());
    theme.set_dark_colours(crumpet_kit::ui::ThemeColours { page: night, ..Default::default() });
    assert_ne!(theme.get_bg(), night);
    theme.set_themed_dark(true);
    assert_eq!((theme.get_bg(), theme.get_tv_sky_bottom(), theme.get_warn()), (night, night, warn));
    theme.set_mode(1);
    assert_eq!(theme.get_bg(), light);
    // [Which of the parts make a sound when a screen reader presses them is theirs to
    // say; that a sound asked for reaches the app is what is looked at here.]
    trial.global::<Sounds>().invoke_play(3);
    assert_eq!(heard.borrow().last(), Some(&3));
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
