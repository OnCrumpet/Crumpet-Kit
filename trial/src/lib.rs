//! The smallest app that uses crumpet-kit: a window with one of each part in it, as an
//! app of its own would have, so that what an app needs of the shared parts is tried
//! here and not first in Crumpet Market.

slint::include_modules!();

use crumpet_kit::ui::{SafetyFact, SafetyPermission, SoundOn};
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
