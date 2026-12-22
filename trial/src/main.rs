//! `cargo run -p crumpet-kit-trial`: the shared parts, to look at.

use crumpet_kit_trial::Trial;
use slint::ComponentHandle;

fn main() -> Result<(), slint::PlatformError> {
    let trial = Trial::new()?;
    trial.set_facts(crumpet_kit_trial::facts());
    trial.run()
}
