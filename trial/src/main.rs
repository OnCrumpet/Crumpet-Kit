//! `cargo run -p crumpet-kit-trial`: the shared parts, to look at. With `sign-in` after
//! it, a sign-in under way; and `tv` or `phone` after that, as those show it.

use crumpet_kit_trial::{SigningIn, Trial};
use slint::ComponentHandle;

fn main() -> Result<(), slint::PlatformError> {
    let mut said = std::env::args().skip(1);
    if said.next().as_deref() == Some("sign-in") {
        let window = SigningIn::new()?;
        let on = said.next().unwrap_or_default();
        window.set_tv(on == "tv");
        window.set_by_keys(on == "tv");
        window.set_narrow(on == "phone");
        window.set_code(crumpet_kit_trial::code());
        window.set_letters("KFRW-7TQ2-9MZH-X4CD".into());
        window.set_lines("KFRW-7TQ2-\n9MZH-X4CD".into());
        return window.run();
    }
    let trial = Trial::new()?;
    trial.set_facts(crumpet_kit_trial::facts());
    trial.run()
}
