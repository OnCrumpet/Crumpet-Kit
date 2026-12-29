//! What Crumpet Market and Crumpet Games have in common.
//!
//! The look (`ui/`: colours, buttons, chips, fields and marks, imported by an app's own
//! `.slint` files from `"@CrumpetKit"`), the languages, the on-screen keyboard's keys, a
//! game controller read as a remote, the quiet sounds, changing a list on screen
//! without making it again, and starting an app once. Nothing here knows which app it is in: what differs is given
//! by the app.

/// The Rust side of the shared `.slint` files.
pub mod ui {
    slint::include_modules!();
}

pub mod around;
// Android turns a controller into key presses itself.
#[cfg(not(target_os = "android"))]
pub mod gamepad;
pub mod i18n;
// (Android itself starts an app once.)
#[cfg(not(target_os = "android"))]
pub mod instance;
pub mod models;
pub mod osk;
pub mod sound;
pub mod streams;
