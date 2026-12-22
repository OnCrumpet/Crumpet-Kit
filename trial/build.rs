fn main() {
    // (Lets the tests find elements in the window.)
    let config = slint_build::CompilerConfiguration::new().with_debug_info(true);
    slint_build::compile_with_config("ui/trial.slint", config).expect("the trial window failed to compile");
}
