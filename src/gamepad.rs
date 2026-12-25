//! Driving the store with a game controller.
//!
//! The TV layout is made for arrows, OK and Back, which is what a remote sends as
//! key presses. A game controller sends none: on a console-like device (a Steam
//! Deck or a Steam Machine in its game mode, a living-room computer with a pad and
//! no keyboard) the store could be seen and not used. So the controller is read
//! here, and what it does is handed to the window as the same key presses a remote
//! would have made: the D-pad and the left stick are the arrows, the lower button
//! (A on most pads, the cross on a PlayStation's) is OK, the right one (B, circle)
//! is Back. Start is the Menu key: an app's TV layout can take it for "go" while something
//! is being typed, as a console does.
//!
//! Only while the store's window is the one in front. A controller is read wherever
//! the pointer or the keyboard is, and the person playing a game the store started
//! must not be moving about in the store behind it. A window that cannot be asked
//! whether it is in front is taken not to be: hidden in the system tray on Wayland
//! there is no window to ask, and "yes" there would be the store pressed blind.
//!
//! Something else may be turning the controller into key presses already (Steam
//! does, outside a game, and also shows one controller as two): the same press from
//! a second controller in the same moment is counted once, and Settings can switch
//! the reading off altogether.
//!
//! [Tried on Arch on 2026-12-05 with a made-up controller (a device the kernel
//! presents as an Xbox pad, played by a script): in the TV layout right, down and
//! the lower button opened an app's page and the right button went back; with the
//! window not in front, nothing moved. How the thread sleeps was tried on Linux on
//! 2026-12-24 with a made-up controller too, one that only the library was shown: not
//! woken once with it at rest, a held direction repeated and stopped, nothing moved
//! behind another window or on coming back. Not tried with a controller in a hand, nor
//! on Windows or macOS.]

use slint::platform::Key;
use slint::ComponentHandle;
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// What a controller can say to the store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Press {
    Up,
    Down,
    Left,
    Right,
    Ok,
    Back,
    Start,
}

impl Press {
    /// The key a remote would have sent for it.
    fn key(self) -> slint::SharedString {
        match self {
            Press::Up => Key::UpArrow.into(),
            Press::Down => Key::DownArrow.into(),
            Press::Left => Key::LeftArrow.into(),
            Press::Right => Key::RightArrow.into(),
            Press::Ok => Key::Return.into(),
            Press::Back => Key::Escape.into(),
            Press::Start => Key::Menu.into(),
        }
    }

    /// The key it stands for in a layout: the TV moves by the arrows, as a remote's;
    /// the desk and phone layouts move between controls by Tab, which arrows do not,
    /// so there a direction is Tab or Shift+Tab. (On Bazzite's desk layout the D-pad
    /// and stick did nothing, though Settings said they move around.)
    fn key_in(self, tv: bool) -> slint::SharedString {
        match (self, tv) {
            (Press::Up | Press::Left, false) => Key::Backtab.into(),
            (Press::Down | Press::Right, false) => Key::Tab.into(),
            _ => self.key(),
        }
    }

    fn is_a_direction(self) -> bool {
        !matches!(self, Press::Ok | Press::Back | Press::Start)
    }
}

/// What a controller did, as far as the store cares.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Did {
    /// A button went down or came up.
    Button(Press, bool),
    /// The stick (or a D-pad that reports itself as one) moved: across, and up.
    /// Each from -1 to 1; `None` for the one that did not change.
    Stick(Option<f32>, Option<f32>),
}

/// How far a stick must be pushed to count as a direction, and how far it must come
/// back before it counts as let go: apart, so that a stick held near the edge of
/// either does not flutter between the two.
const PUSHED: f32 = 0.6;
const LET_GO: f32 = 0.35;

/// Held, a direction repeats as a held key does: after a pause, then steadily.
const BEFORE_REPEATING: Duration = Duration::from_millis(420);
const BETWEEN_REPEATS: Duration = Duration::from_millis(110);

/// One controller's state: where its stick is, and what is being held.
#[derive(Debug, Default)]
pub(crate) struct Pad {
    stick: (f32, f32),
    /// The direction the stick is in now, if it is pushed far enough to be one.
    leaning: Option<Press>,
    /// The direction held (by button or stick), since when, and when it last counted.
    held: Option<(Press, Instant, Instant)>,
}

impl Pad {
    /// Take in what the controller did. What comes back is a press to act on now.
    pub(crate) fn take(&mut self, did: Did, now: Instant) -> Option<Press> {
        match did {
            Did::Button(press, true) => {
                if press.is_a_direction() {
                    self.held = Some((press, now, now));
                }
                Some(press)
            }
            Did::Button(press, false) => {
                if self.held.is_some_and(|(held, _, _)| held == press) {
                    self.held = None;
                }
                None
            }
            Did::Stick(across, up) => {
                // (A value that is no number is no movement.)
                let number = |value: Option<f32>, was: f32| value.filter(|v| v.is_finite()).unwrap_or(was);
                self.stick = (number(across, self.stick.0), number(up, self.stick.1));
                let (x, y) = self.stick;
                // The stronger of the two ways it leans is the direction: a stick is
                // never pushed exactly up.
                let (far, way) = match x.abs() >= y.abs() {
                    true => (x.abs(), if x > 0.0 { Press::Right } else { Press::Left }),
                    false => (y.abs(), if y > 0.0 { Press::Up } else { Press::Down }),
                };
                let was = self.leaning;
                self.leaning = match was {
                    // Still leaning, unless it came most of the way back (or swung
                    // right over to another side).
                    Some(_) if far < LET_GO => None,
                    Some(before) if far >= PUSHED && way != before => Some(way),
                    Some(before) => Some(before),
                    None if far >= PUSHED => Some(way),
                    None => None,
                };
                match (was, self.leaning) {
                    (before, Some(way)) if before != Some(way) => {
                        self.held = Some((way, now, now));
                        Some(way)
                    }
                    (Some(before), None) => {
                        if self.held.is_some_and(|(held, _, _)| held == before) {
                            self.held = None;
                        }
                        None
                    }
                    _ => None,
                }
            }
        }
    }

    /// Time has passed with nothing new from the controller: a direction still held
    /// counts again, as a held key does.
    pub(crate) fn tick(&mut self, now: Instant) -> Option<Press> {
        let (press, since, last) = self.held?;
        let due = now.duration_since(since) >= BEFORE_REPEATING && now.duration_since(last) >= BETWEEN_REPEATS;
        if due {
            self.held = Some((press, since, now));
        }
        due.then_some(press)
    }

    /// The window is no longer in front: nothing goes on being held. (Where the stick
    /// is, is kept: one still pushed over when the window comes back is not a new
    /// push.)
    pub(crate) fn let_go(&mut self) {
        self.held = None;
    }
}

/// One controller shown as two (Steam shows the real one and one of its own
/// making) presses everything twice in the same moment: a press that another
/// controller made this short a time ago is that press again, and dropped.
const SAME_MOMENT: Duration = Duration::from_millis(40);

/// Is this press, from this controller, one that another controller has just made?
/// Remembers it if not. (`from` is any number that tells controllers apart.)
pub(crate) fn said_twice(last: &mut Option<(Press, usize, Instant)>, press: Press, from: usize, now: Instant) -> bool {
    let twice = last.is_some_and(|(was, by, at)| was == press && by != from && now.duration_since(at) <= SAME_MOMENT);
    if !twice {
        *last = Some((press, from, now));
    }
    twice
}

/// Which press a button is, if the store has a use for it.
fn read_button(button: &gilrs::Button) -> Option<Press> {
    use gilrs::Button;
    Some(match button {
        Button::DPadUp => Press::Up,
        Button::DPadDown => Press::Down,
        Button::DPadLeft => Press::Left,
        Button::DPadRight => Press::Right,
        Button::South => Press::Ok,
        Button::East => Press::Back,
        Button::Start => Press::Start,
        _ => return None,
    })
}

/// What one of the library's events means here. Buttons the store has no use for
/// (the triggers, the other two of the four) mean nothing.
fn read(event: &gilrs::EventType) -> Option<Did> {
    use gilrs::{Axis, EventType};
    match event {
        EventType::ButtonPressed(which, _) => Some(Did::Button(read_button(which)?, true)),
        EventType::ButtonReleased(which, _) => Some(Did::Button(read_button(which)?, false)),
        EventType::AxisChanged(Axis::LeftStickX | Axis::DPadX, value, _) => Some(Did::Stick(Some(*value), None)),
        EventType::AxisChanged(Axis::LeftStickY | Axis::DPadY, value, _) => Some(Did::Stick(None, Some(*value))),
        _ => None,
    }
}

/// How often a direction being held is looked at, to repeat it.
const REPEATING: Duration = Duration::from_millis(40);
/// How long the controllers are left alone after one was used behind another window:
/// everything a game's player does would wake the store otherwise.
const BEHIND: Duration = Duration::from_millis(250);

/// How long a controller that says much and means nothing is left alone: about as long as
/// a picture is on screen, so that a press right after is not felt to be late.
const TREMBLING: Duration = Duration::from_millis(15);

/// All the controllers there are, by the library's number for each.
#[derive(Debug, Default)]
struct Pads {
    each: HashMap<usize, Pad>,
    /// The last press that counted, and whose it was (`said_twice`).
    last: Option<(Press, usize, Instant)>,
    /// The window was behind another, or the controller was not wanted, when last asked.
    behind: bool,
}

impl Pads {
    /// How long to wait for a controller to do something: only something held needs
    /// looking at by the clock, and without it there is no end to the wait.
    fn wait(&self) -> Option<Duration> {
        self.each.values().any(|pad| pad.held.is_some()).then_some(REPEATING)
    }

    /// Take in what a controller did. What comes back is a press to act on now.
    fn take(&mut self, from: usize, did: Did, now: Instant) -> Option<Press> {
        let press = self.each.entry(from).or_default().take(did, now)?;
        (!said_twice(&mut self.last, press, from, now)).then_some(press)
    }

    /// The same, of the library's event.
    fn hear(&mut self, event: &gilrs::Event, now: Instant) -> Option<Press> {
        if event.event == gilrs::EventType::Disconnected {
            self.each.remove(&event.id.into());
        }
        self.take(event.id.into(), read(&event.event)?, now)
    }

    /// (Of several controllers holding a direction, one repeat a turn is enough.)
    fn repeat(&mut self, now: Instant) -> Option<Press> {
        let repeats: Vec<Press> = self.each.values_mut().filter_map(|pad| pad.tick(now)).collect();
        repeats.first().copied()
    }

    /// Is the window to be told? Of a press; and once it was behind another, of anything
    /// at all, to find out whether it still is.
    fn tells(&self, pressed: &[Press]) -> bool {
        self.behind || !pressed.is_empty()
    }

    /// Behind another window, whatever is held is let go of: a direction held while a
    /// game was started must not run on when the store comes back.
    fn answered(&mut self, in_front: bool) {
        self.behind = !in_front;
        if self.behind {
            self.each.values_mut().for_each(Pad::let_go);
        }
    }
}

/// What the thread that reads controllers is called, for whoever looks at threads.
const THREAD: &str = "gamepad"; // (not shown)

/// Read controllers for as long as the store runs, on a thread of its own, and hand
/// what they do to the window as key presses. Where controllers cannot be read at
/// all (no such thing on this system, or it is not allowed), nothing happens.
///
/// The thread sleeps until a controller does something, or one is plugged in. (On
/// Windows the library has a thread of its own that looks a hundred times a second,
/// controller or not, and nothing here can ask it not to.)
///
/// `wanted` is asked, in the window's own thread, each time something was pressed:
/// `None` where the person switched the controller off, else whether the layout is
/// one that moves by arrows (the TV's) or by Tab.
pub fn listen<W: ComponentHandle + 'static>(ui: &W, wanted: fn(&W) -> Option<bool>) {
    let weak = ui.as_weak();
    let started = std::thread::Builder::new().name(THREAD.into()).spawn(move || {
        // (Rumble is not used, and would keep a thread waking twenty times a second.)
        let Ok(mut library) = gilrs::GilrsBuilder::new().with_force_feedback(false).build() else { return };
        let mut pads = Pads::default();
        let mut for_nothing = 0;
        loop {
            let wait = pads.wait();
            let event = library.next_event_blocking(wait);
            if event.is_none() && wait.is_none() && !pads.behind {
                // Woken for nothing. Once is usual: the end of what a controller had to
                // say. Again and again is a stick that trembles at rest, hundreds of
                // times a second on some, or a library that can no longer wait.
                for_nothing += 1;
                if for_nothing > 3 {
                    for_nothing = 0;
                    std::thread::sleep(TREMBLING);
                }
                continue;
            }
            for_nothing = 0;
            let now = Instant::now();
            let mut pressed: Vec<Press> = Vec::new();
            pressed.extend(event.and_then(|event| pads.hear(&event, now)));
            pressed.extend(pads.repeat(now));
            if !pads.tells(&pressed) {
                continue;
            }
            let (tell, sent) = std::sync::mpsc::channel::<bool>();
            let handed = weak.upgrade_in_event_loop(move |ui| {
                use slint::platform::WindowEvent;
                use slint::winit_030::WinitWindowAccessor;
                // Only while this window is the one in front, and the person has not
                // switched the controller off. Where the window cannot be asked (in
                // the tray on Wayland it is gone), it is not in front.
                let wanted = wanted(&ui);
                let in_front = wanted.is_some()
                    && ui.window().is_visible()
                    && ui.window().with_winit_window(|window| window.has_focus()).unwrap_or(false);
                if in_front {
                    let tv = wanted == Some(true);
                    for press in pressed {
                        ui.window().dispatch_event(WindowEvent::KeyPressed { text: press.key_in(tv) });
                        ui.window().dispatch_event(WindowEvent::KeyReleased { text: press.key_in(tv) });
                    }
                }
                let _ = tell.send(in_front);
            });
            // The window is gone: so is the reason to listen.
            if handed.is_err() {
                return;
            }
            let Ok(in_front) = sent.recv_timeout(Duration::from_secs(2)) else { continue };
            if !in_front {
                // What is done meanwhile is for whatever is in front, and is not acted
                // on; but where the sticks are has to be known afterwards.
                std::thread::sleep(BEHIND);
                while let Some(event) = library.next_event() {
                    pads.hear(&event, Instant::now());
                }
            }
            pads.answered(in_front);
        }
    });
    // (No thread to be had: the store works as it did without a controller.)
    let _ = started;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_are_arrows_ok_and_back() {
        let mut pad = Pad::default();
        let now = Instant::now();
        assert_eq!(pad.take(Did::Button(Press::Ok, true), now), Some(Press::Ok));
        assert_eq!(pad.take(Did::Button(Press::Ok, false), now), None);
        assert_eq!(pad.take(Did::Button(Press::Back, true), now), Some(Press::Back));
        // OK and Back do not repeat, however long they are held.
        assert_eq!(pad.tick(now + Duration::from_secs(5)), None);
        // A direction does: after a pause, then steadily, until it is let go.
        assert_eq!(pad.take(Did::Button(Press::Down, true), now), Some(Press::Down));
        assert_eq!(pad.tick(now + Duration::from_millis(200)), None);
        assert_eq!(pad.tick(now + Duration::from_millis(430)), Some(Press::Down));
        assert_eq!(pad.tick(now + Duration::from_millis(470)), None);
        assert_eq!(pad.tick(now + Duration::from_millis(545)), Some(Press::Down));
        assert_eq!(pad.take(Did::Button(Press::Down, false), now + Duration::from_millis(600)), None);
        assert_eq!(pad.tick(now + Duration::from_secs(2)), None);
        // What a remote would have sent for each.
        assert_eq!(Press::Up.key(), slint::SharedString::from(Key::UpArrow));
        assert_eq!(Press::Ok.key(), slint::SharedString::from(Key::Return));
        assert_eq!(Press::Back.key(), slint::SharedString::from(Key::Escape));
        // Outside the TV layout, a direction moves between controls as Tab does.
        assert_eq!(Press::Down.key_in(false), slint::SharedString::from(Key::Tab));
        assert_eq!(Press::Left.key_in(false), slint::SharedString::from(Key::Backtab));
        assert_eq!(Press::Ok.key_in(false), slint::SharedString::from(Key::Return));
        assert_eq!(Press::Down.key_in(true), slint::SharedString::from(Key::DownArrow));
        // Start is one press too, and the Menu key.
        assert_eq!(read_button(&gilrs::Button::Start), Some(Press::Start));
        assert_eq!(pad.take(Did::Button(Press::Start, true), now), Some(Press::Start));
        assert_eq!(pad.tick(now + Duration::from_secs(5)), None);
        assert_eq!(Press::Start.key_in(true), slint::SharedString::from(Key::Menu));
    }

    #[test]
    fn a_stick_is_a_direction_once_pushed_and_until_it_comes_back() {
        let mut pad = Pad::default();
        let now = Instant::now();
        // A nudge is nothing; a push is one press, not one for every step of the way.
        assert_eq!(pad.take(Did::Stick(Some(0.3), None), now), None);
        assert_eq!(pad.take(Did::Stick(Some(0.7), None), now), Some(Press::Right));
        assert_eq!(pad.take(Did::Stick(Some(0.9), None), now), None);
        assert_eq!(pad.take(Did::Stick(Some(1.0), None), now), None);
        // Wavering near where it began to count does not make it count again.
        assert_eq!(pad.take(Did::Stick(Some(0.5), None), now), None);
        assert_eq!(pad.take(Did::Stick(Some(0.65), None), now), None);
        // Held there it repeats; let go, it stops, and the next push counts anew.
        assert_eq!(pad.tick(now + Duration::from_millis(500)), Some(Press::Right));
        assert_eq!(pad.take(Did::Stick(Some(0.1), None), now + Duration::from_millis(520)), None);
        assert_eq!(pad.tick(now + Duration::from_secs(3)), None);
        assert_eq!(pad.take(Did::Stick(Some(-0.8), None), now), Some(Press::Left));
        assert_eq!(pad.take(Did::Stick(Some(0.0), None), now), None);
        // Up is up (the library's "up" is the positive way), and the stronger lean wins.
        assert_eq!(pad.take(Did::Stick(None, Some(0.9)), now), Some(Press::Up));
        assert_eq!(pad.take(Did::Stick(Some(0.4), None), now), None, "a little sideways is still up");
        // Swung right over to another side without coming back: that side, at once.
        assert_eq!(pad.take(Did::Stick(Some(1.0), Some(0.2)), now), Some(Press::Right));
        assert_eq!(pad.take(Did::Stick(Some(0.0), Some(-1.0)), now), Some(Press::Down));
        // Behind another window, nothing goes on being held; and the stick, still
        // pushed over when the window comes back, is not a new push.
        pad.let_go();
        assert_eq!(pad.tick(now + Duration::from_secs(3)), None);
        assert_eq!(pad.take(Did::Stick(Some(0.05), Some(-0.95)), now), None);
        // A value that is no number moves nothing.
        assert_eq!(pad.take(Did::Stick(Some(f32::NAN), Some(f32::NAN)), now), None);
        assert_eq!(pad.take(Did::Stick(Some(0.0), Some(0.0)), now), None);
        assert_eq!(pad.take(Did::Stick(Some(f32::NAN), None), now), None);
        assert_eq!(pad.take(Did::Stick(Some(-1.0), None), now), Some(Press::Left));
    }

    #[test]
    fn one_controller_shown_as_two_presses_once() {
        let now = Instant::now();
        let mut last = None;
        assert!(!said_twice(&mut last, Press::Ok, 0, now));
        // The same press from the other one, in the same moment: that press again.
        assert!(said_twice(&mut last, Press::Ok, 1, now + Duration::from_millis(5)));
        // The same controller pressing again quickly is a second press.
        assert!(!said_twice(&mut last, Press::Ok, 0, now + Duration::from_millis(20)));
        // Another press, or the same one later, from the other controller is its own.
        assert!(!said_twice(&mut last, Press::Down, 1, now + Duration::from_millis(25)));
        assert!(!said_twice(&mut last, Press::Down, 0, now + Duration::from_millis(400)));
    }

    #[test]
    fn the_clock_wakes_it_only_while_a_direction_is_held() {
        let mut pads = Pads::default();
        let now = Instant::now();
        assert_eq!(pads.wait(), None, "asleep until a controller does something");
        // OK does not repeat, so there is nothing to look at while it is held.
        assert_eq!(pads.take(0, Did::Button(Press::Ok, true), now), Some(Press::Ok));
        assert_eq!(pads.wait(), None);
        assert_eq!(pads.take(0, Did::Button(Press::Down, true), now), Some(Press::Down));
        assert_eq!(pads.wait(), Some(REPEATING));
        assert_eq!(pads.repeat(now + BEFORE_REPEATING), Some(Press::Down));
        // Another controller at rest changes nothing about that.
        assert_eq!(pads.take(1, Did::Stick(Some(0.1), None), now), None);
        assert_eq!(pads.wait(), Some(REPEATING));
        assert_eq!(pads.take(0, Did::Button(Press::Down, false), now), None);
        assert_eq!(pads.wait(), None);
        // A stick is the same.
        assert_eq!(pads.take(1, Did::Stick(Some(1.0), None), now), Some(Press::Right));
        assert_eq!(pads.wait(), Some(REPEATING));
        assert_eq!(pads.take(1, Did::Stick(Some(0.0), None), now), None);
        assert_eq!(pads.wait(), None);
    }

    #[test]
    fn behind_a_game_nothing_is_held_and_coming_back_is_noticed() {
        let mut pads = Pads::default();
        let now = Instant::now();
        assert!(!pads.tells(&[]), "a stick that wavers is nobody's business");
        let press = pads.take(0, Did::Stick(Some(1.0), None), now);
        assert!(pads.tells(press.as_slice()));
        pads.answered(true);
        assert_eq!(pads.wait(), Some(REPEATING));
        assert!(!pads.tells(&[]));
        // The game comes in front with the stick still pushed over: no repeat, no clock.
        pads.answered(false);
        assert_eq!(pads.wait(), None);
        assert_eq!(pads.repeat(now + Duration::from_secs(9)), None);
        // From here anything at all is a reason to ask whether the store is back.
        assert!(pads.tells(&[]));
        // The stick came back while the game was played, which was taken in and not acted
        // on: pushed the same way again, in front, it is a new push.
        assert_eq!(pads.take(0, Did::Stick(Some(0.0), None), now), None);
        pads.answered(true);
        assert!(!pads.tells(&[]));
        assert_eq!(pads.take(0, Did::Stick(Some(1.0), None), now), Some(Press::Right));
    }

    /// (An event of a button or a stick carries the device's own number for it, which
    /// the library gives no way to make up: those are read by `read` and tried
    /// through `Pad` above. What needs no such number is tried here.)
    #[test]
    fn events_that_are_not_a_press_mean_nothing() {
        use gilrs::EventType;
        for event in [EventType::Connected, EventType::Disconnected, EventType::Dropped] {
            assert_eq!(read(&event), None, "{event:?}");
        }
    }
}
