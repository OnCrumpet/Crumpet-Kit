//! `cargo run -p crumpet-kit-trial`: the shared parts, to look at. With `listening` the ones
//! for sound, with `phone` as well as a phone has them, and with
//! `sofa` as a TV does.

use crumpet_kit_trial::{on_air, FromTheSofa, Listening, Theme, Trial};
use slint::ComponentHandle;

fn main() -> Result<(), slint::PlatformError> {
    let asked = |word: &str| std::env::args().any(|arg| arg == word);
    if asked("sofa") {
        let sofa = FromTheSofa::new()?;
        sofa.global::<Theme>().set_mode(if asked("light") { 1 } else { 2 });
        sofa.set_on(on_air(asked("live")));
        return sofa.run();
    }
    if asked("listening") {
        let listening = Listening::new()?;
        listening.global::<Theme>().set_mode(if asked("light") { 1 } else { 2 });
        listening.set_on(on_air(asked("live")));
        listening.set_compact(asked("phone"));
        listening.set_open(asked("open"));
        return listening.run();
    }
    let trial = Trial::new()?;
    trial.set_facts(crumpet_kit_trial::facts());
    trial.run()
}
