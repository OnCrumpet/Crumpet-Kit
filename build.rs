fn main() {
    // Built as a library of Slint's: an app's own .slint files import what is here
    // from "@CrumpetKit", and the Rust side of it is `crumpet_kit::ui`.
    let config = slint_build::CompilerConfiguration::new().as_library("CrumpetKit").rust_module("ui");
    slint_build::compile_with_config("ui/kit.slint", config).expect("the shared interface parts failed to compile");
}
