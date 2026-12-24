//! The script that gathers an app's texts for translating is tested in its own language
//! (`words.py` beside this); this has it run wherever the tests are. On Linux only: that
//! is where the script runs in CI, and where `python3` is sure to be called that.

#[test]
#[cfg(target_os = "linux")]
fn the_gathering_script_tells_text_from_code() {
    let tests = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/words.py");
    let ran = std::process::Command::new("python3").arg(tests).output().expect("python3 runs");
    assert!(ran.status.success(), "{}", String::from_utf8_lossy(&ran.stderr));
}
