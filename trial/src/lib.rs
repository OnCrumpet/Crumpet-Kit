//! The smallest app that uses crumpet-kit: a window with one of each part in it, as an
//! app of its own would have, so that what an app needs of the shared parts is tried
//! here and not first in Crumpet Market.

slint::include_modules!();

use crumpet_kit::ui::{SafetyFact, SafetyPermission, StreamLook};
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

/// Made-up streams of a game: one without a title, one with a name that is too long.
pub fn streams() -> ModelRc<StreamLook> {
    let one = |name: &str, title: &str, meta: &str| StreamLook {
        name: name.into(),
        title: title.into(),
        meta: meta.into(),
        link: format!("https://live.example.com/{}", name.replace(' ', "").to_lowercase()).into(),
        ..Default::default()
    };
    ModelRc::new(VecModel::from(vec![
        one("Lantern Lena", "First time playing, no hints please!", "1.2k viewers"),
        one(
            "Trailmix",
            "Every achievement, day 12 of a very long way round to the last one",
            "312 viewers  ·  Deutsch",
        ),
        one("The Slow and Quiet Sunday Morning Company", "", "1 viewer"),
    ]))
}

#[cfg(test)]
mod tests;
