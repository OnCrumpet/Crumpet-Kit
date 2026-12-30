//! `cargo run -p crumpet-kit-trial`: the shared parts, to look at. With `streams` after
//! it, the cards of who streams a game; with `videos`, those of its videos.

use crumpet_kit_trial::{Streams, Trial, Videos};
use slint::ComponentHandle;

fn main() -> Result<(), slint::PlatformError> {
    if std::env::args().nth(1).as_deref() == Some("videos") {
        let videos = Videos::new()?;
        videos.set_videos(crumpet_kit_trial::videos());
        videos.set_to_read(crumpet_kit_trial::to_read());
        return videos.run();
    }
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
