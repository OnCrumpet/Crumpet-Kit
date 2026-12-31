//! `cargo run -p crumpet-kit-trial`: the shared parts, to look at. With `sign-in` after
//! it, a sign-in under way, and `tv` or `phone` after that, as those show it; with `streams`,
//! the cards of who streams a game; with `videos`, those of its videos. With `listening`
//! the ones for sound, with `phone` as well as a phone has them, and with `sofa` as a TV does.

use crumpet_kit_trial::{on_air, FromTheSofa, Listening, SigningIn, Streams, Theme, Trial, Videos};
use slint::ComponentHandle;

fn main() -> Result<(), slint::PlatformError> {
    let asked = |word: &str| std::env::args().any(|arg| arg == word);
    if asked("sign-in") {
        let window = SigningIn::new()?;
        window.set_tv(asked("tv"));
        window.set_by_keys(asked("tv"));
        window.set_narrow(asked("phone"));
        window.set_code(crumpet_kit_trial::code());
        window.set_letters("KFRW-7TQ2-9MZH-X4CD".into());
        window.set_lines("KFRW-7TQ2-\n9MZH-X4CD".into());
        return window.run();
    }
    if asked("videos") {
        let videos = Videos::new()?;
        videos.set_videos(crumpet_kit_trial::videos());
        videos.set_to_read(crumpet_kit_trial::to_read());
        return videos.run();
    }
    if asked("streams") {
        let streams = Streams::new()?;
        streams.set_streams(crumpet_kit_trial::streams());
        streams.set_focused(1);
        return streams.run();
    }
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
