//! `cargo run -p crumpet-kit-trial`: the shared parts, to look at. With `sign-in` after
//! it, a sign-in under way, and `tv` or `phone` after that, as those show it; with
//! `streams`, the cards of who streams a game; with `videos`, those of its videos.

use crumpet_kit_trial::{SigningIn, Streams, Trial, Videos};
use slint::ComponentHandle;

fn main() -> Result<(), slint::PlatformError> {
    let mut said = std::env::args().skip(1);
    match said.next().as_deref() {
        Some("sign-in") => {
            let window = SigningIn::new()?;
            let on = said.next().unwrap_or_default();
            window.set_tv(on == "tv");
            window.set_by_keys(on == "tv");
            window.set_narrow(on == "phone");
            window.set_code(crumpet_kit_trial::code());
            window.set_letters("KFRW-7TQ2-9MZH-X4CD".into());
            window.set_lines("KFRW-7TQ2-\n9MZH-X4CD".into());
            window.run()
        }
        Some("videos") => {
            let videos = Videos::new()?;
            videos.set_videos(crumpet_kit_trial::videos());
            videos.set_to_read(crumpet_kit_trial::to_read());
            videos.run()
        }
        Some("streams") => {
            let streams = Streams::new()?;
            streams.set_streams(crumpet_kit_trial::streams());
            streams.set_focused(1);
            streams.run()
        }
        _ => {
            let trial = Trial::new()?;
            trial.set_facts(crumpet_kit_trial::facts());
            trial.run()
        }
    }
}
