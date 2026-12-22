//! The smallest app that uses crumpet-kit: a window with one of each part in it, as an
//! app of its own would have, so that what an app needs of the shared parts is tried
//! here and not first in Crumpet Market.

slint::include_modules!();

use crumpet_kit::ui::{SafetyFact, SafetyPermission};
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

#[cfg(test)]
mod tests;
