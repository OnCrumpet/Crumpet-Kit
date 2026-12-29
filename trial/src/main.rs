//! `cargo run -p crumpet-kit-trial`: the shared parts, to look at. With `streams` after
//! it, the cards of who streams a game.

use crumpet_kit_trial::{Streams, Trial};
use slint::ComponentHandle;

fn main() -> Result<(), slint::PlatformError> {
    if std::env::args().nth(1).as_deref() == Some("streams") {
        let streams = Streams::new()?;
        streams.set_streams(crumpet_kit_trial::streams());
        streams.set_focused(1);
        return streams.run();
    }
    let trial = Trial::new()?;
    trial.set_facts(crumpet_kit_trial::facts());
    trial.run()
}
