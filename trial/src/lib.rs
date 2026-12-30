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

/// Something that looks like a code to scan, and leads nowhere.
pub fn code() -> slint::Image {
    let mut dots = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(29, 29);
    for (at, dot) in dots.make_mut_slice().iter_mut().enumerate() {
        let shade = if at * at % 7 < 3 { 0 } else { 255 };
        *dot = slint::Rgb8Pixel::new(shade, shade, shade);
    }
    slint::Image::from_rgb8(dots)
}

#[cfg(test)]
mod tests;
