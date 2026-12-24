//! Getting about a page with arrows alone, as a remote and a controller do: an arrow goes
//! to the nearest control that way, wherever the page has put it.
//!
//! The page says nothing about its order. Every control of the kit says where it is when
//! the keyboard comes to it (`Reach` in `ui/widgets.slint`), so the keyboard is taken round
//! all of them once, as Tab takes it, and then to the one chosen. That happens between two
//! frames and is not seen. [Not tried with a screen reader, which may begin to say more
//! than the last of them.]

use slint::platform::{Key, WindowEvent};
use slint::ComponentHandle;
use std::time::Duration;

/// Where a control is in the window.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    Up,
    Down,
    Left,
    Right,
}

impl Way {
    /// As the interface numbers them, 0 to 3.
    pub fn from(number: i32) -> Option<Way> {
        [Way::Up, Way::Down, Way::Left, Way::Right].get(usize::try_from(number).ok()?).copied()
    }
}

impl Place {
    /// Where it begins and ends, first along the way gone and then across it. Going up or
    /// left is going down or right in a mirror.
    fn along(&self, way: Way) -> (f32, f32, f32, f32) {
        let (across, down) = ((self.x, self.x + self.width), (self.y, self.y + self.height));
        match way {
            Way::Down => (down.0, down.1, across.0, across.1),
            Way::Up => (-down.1, -down.0, across.0, across.1),
            Way::Right => (across.0, across.1, down.0, down.1),
            Way::Left => (-across.1, -across.0, down.0, down.1),
        }
    }
}

/// The nearest place that way, or none. One straight ahead is before one to the side, and
/// sideways, what is in the same row is before anything else, however far along it is.
/// `out_of_row`: sideways may lead to another row where there is nothing more in this one,
/// as from pages named at the side into the page.
pub fn nearest(from: Place, places: &[Place], way: Way, out_of_row: bool) -> Option<usize> {
    let (_, end, low, high) = from.along(way);
    // (Places that touch, or overlap by a hair, are still one after the other.)
    let slack = 2.0;
    let mut best: Option<(f32, f32, usize)> = None;
    for (at, place) in places.iter().enumerate() {
        let (begin, _, its_low, its_high) = place.along(way);
        if begin < end - slack {
            continue;
        }
        let aside = (its_low - high).max(low - its_high).max(0.0);
        let other_row = aside > 0.0 && matches!(way, Way::Left | Way::Right);
        if other_row && !out_of_row {
            continue;
        }
        let far = begin - end + aside * 3.0 + if other_row { 100_000.0 } else { 0.0 };
        let edge = its_low;
        if best.is_none_or(|(b, e, _)| far < b - 0.5 || (far < b + 0.5 && edge < e)) {
            best = Some((far, edge, at));
        }
    }
    best.map(|(_, _, at)| at)
}

/// What `Reach` says just now.
#[derive(Debug, Clone, Copy)]
pub struct Told {
    /// Goes up by one each time a control says where it is.
    pub tick: i32,
    pub place: Place,
    /// Where the page's field to type in is: a field cannot say when it is come to.
    pub field: Place,
}

/// More stops than any page has.
const MANY: usize = 400;

/// Go to the nearest control that way. `fresh`: the keyboard is on nothing yet, and goes to
/// the first there is. `done` is called once it is there: until then the page must not
/// scroll to what the keyboard comes to, or the places found are no longer true.
/// `out_of_row`: see [`nearest`].
pub fn step<W: ComponentHandle + 'static>(
    ui: &W,
    way: Way,
    fresh: bool,
    out_of_row: bool,
    told: fn(&W) -> Told,
    done: fn(&W),
) {
    let weak = ui.as_weak();
    // After the key at hand is done with: not from inside its own handling.
    slint::Timer::single_shot(Duration::ZERO, move || {
        if let Some(ui) = weak.upgrade() {
            go(&ui, way, fresh, out_of_row, told);
            done(&ui);
        }
    });
}

fn go<W: ComponentHandle>(ui: &W, way: Way, fresh: bool, out_of_row: bool, told: fn(&W) -> Told) {
    let on = || {
        let before = told(ui).tick;
        tab(ui);
        let now = told(ui);
        if now.tick == before {
            now.field
        } else {
            now.place
        }
    };
    let first = on();
    if fresh {
        return;
    }
    let mut places = vec![first];
    loop {
        let place = on();
        if place == first {
            break;
        }
        places.push(place);
        if places.len() > MANY {
            return;
        }
    }
    // Once round and one on: the last is where the keyboard was, and it is on the first.
    let was = places.len() - 1;
    let to = nearest(places[was], &places[..was], way, out_of_row).unwrap_or(was);
    (0..to).for_each(|_| tab(ui));
}

fn tab<W: ComponentHandle>(ui: &W) {
    let text: slint::SharedString = Key::Tab.into();
    ui.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    ui.window().dispatch_event(WindowEvent::KeyReleased { text });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32, y: f32, width: f32, height: f32) -> Place {
        Place { x, y, width, height }
    }

    #[test]
    fn an_arrow_goes_to_the_nearest_control_that_way() {
        // Pages at the side; a field, two chips under it, and a wide list under those.
        let page = [
            at(0.0, 0.0, 200.0, 40.0),
            at(0.0, 50.0, 200.0, 40.0),
            at(300.0, 0.0, 600.0, 40.0),
            at(300.0, 60.0, 80.0, 30.0),
            at(390.0, 60.0, 80.0, 30.0),
            at(300.0, 110.0, 600.0, 90.0),
        ];
        let go = |from: usize, way| nearest(page[from], &page, way, true);
        assert_eq!(go(0, Way::Down), Some(1));
        assert_eq!(go(0, Way::Right), Some(2), "from the side into the page");
        assert_eq!(go(2, Way::Left), Some(0));
        assert_eq!(go(2, Way::Down), Some(3), "of two as near, the first");
        assert_eq!(go(3, Way::Right), Some(4));
        assert_eq!(go(4, Way::Down), Some(5));
        assert_eq!(go(5, Way::Up), Some(3));
        // At an edge there is nowhere to go, and nothing far off is jumped to.
        assert_eq!(go(4, Way::Right), None);
        assert_eq!(go(5, Way::Down), None);
        assert_eq!(go(0, Way::Up), None);
        // From the side there is always a way into the page, with nothing beside it too.
        let below = at(0.0, 300.0, 200.0, 40.0);
        assert_eq!(nearest(below, &page, Way::Right, true), Some(5));
        // Unless the pages are named along the top, where that would lead nowhere sensible.
        assert_eq!(nearest(below, &page, Way::Right, false), None);
        assert_eq!(nearest(page[3], &page, Way::Right, false), Some(4));
    }
}
