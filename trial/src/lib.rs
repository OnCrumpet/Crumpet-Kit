//! The smallest app that uses crumpet-kit: a window with one of each part in it, as an
//! app of its own would have, so that what an app needs of the shared parts is tried
//! here and not first in Crumpet Market.

slint::include_modules!();

use crumpet_kit::ui::{SafetyFact, SafetyPermission, SoundOn, StreamLook, ToRead};
use slint::{ModelRc, VecModel};

/// Made-up facts, for the marks and their rows.
pub fn facts() -> ModelRc<SafetyFact> {
    let allowed = SafetyPermission { mark: 1, about: "Files".into(), text: "Your Documents folder".into() };
    ModelRc::new(VecModel::from(vec![
        SafetyFact { mark: 0, about: 0, text: "Reviewed before it is listed".into(), ..Default::default() },
        SafetyFact {
            mark: 1,
            about: 3,
            text: "Sandboxed, with leave to read some files".into(),
            permissions: ModelRc::new(VecModel::from(vec![allowed])),
        },
    ]))
}

/// Something that looks like a code to scan, and leads nowhere.
pub fn code() -> slint::Image {
    let mut dots = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(29, 29);
    for (at, dot) in dots.make_mut_slice().iter_mut().enumerate() {
        let shade = if at * at % 7 < 3 { 0 } else { 255 };
        *dot = slint::Rgb8Pixel::new(shade, shade, shade);
    }
    slint::Image::from_rgb8(dots)
}

/// Made-up streams of a game: one without a title, one with a name that is too long.
pub fn streams() -> ModelRc<StreamLook> {
    let one = |service: &str, name: &str, title: &str, meta: &str| StreamLook {
        service: service.into(),
        name: name.into(),
        title: title.into(),
        meta: meta.into(),
        link: format!("https://live.example.com/{}", name.replace(' ', "").to_lowercase()).into(),
        ..Default::default()
    };
    ModelRc::new(VecModel::from(vec![
        one("Twitch", "Lantern Lena", "First time playing, no hints please!", "Twitch  ·  1.2k viewers"),
        one(
            "Kick",
            "Trailmix",
            "Every achievement, day 12 of a very long way round to the last one",
            "Kick  ·  312 viewers  ·  Deutsch",
        ),
        one("Twitch", "The Slow and Quiet Sunday Morning Company", "", "Twitch  ·  1 viewer"),
    ]))
}

/// Made-up videos: one live now, one with a long name and one with a short one.
pub fn videos() -> ModelRc<StreamLook> {
    let one = |name: &str, meta: &str, still: bool| StreamLook {
        service: "YouTube".into(),
        name: name.into(),
        meta: meta.into(),
        video: true,
        still,
        ..Default::default()
    };
    ModelRc::new(VecModel::from(vec![
        one("The team plays the new trail", "860 viewers", false),
        one(
            "The way back down: every change in the winter update, and what comes after it",
            "3 days ago  ·  12:34",
            true,
        ),
        one("Launch trailer", "a year ago  ·  1:28", true),
    ]))
}

/// What is read before the first videos.
pub fn to_read() -> ModelRc<ToRead> {
    let one = |name: &str, link: &str| ToRead { name: name.into(), link: link.into() };
    ModelRc::new(VecModel::from(vec![
        one("The video service's terms", "https://example.com/terms"),
        one("Its privacy policy", "https://example.com/privacy"),
    ]))
}

/// Something made up that plays: a station, or half an episode.
pub fn on_air(live: bool) -> SoundOn {
    let on = SoundOn {
        name: if live { "Radio of the North" } else { "The first episode, which has a name that is longer" }.into(),
        line: if live { "Somebody - A song" } else { "A show" }.into(),
        initials: "RN".into(),
        tint: slint::Color::from_rgb_u8(0x30, 0x53, 0x9a),
        state: 2,
        live,
        can_keep: true,
        kept: live,
        ..Default::default()
    };
    if live {
        return on;
    }
    SoundOn { at: 0.4, time: "12:40".into(), left: "-19:05".into(), from: "Every episode".into(), ..on }
}

#[cfg(test)]
mod tests;
