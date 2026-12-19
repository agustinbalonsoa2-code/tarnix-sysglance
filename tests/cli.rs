use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "sysglance-test-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));

        fs::create_dir(&path).unwrap();

        Self(path)
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_sysglance"))
            .args(args)
            .env("XDG_CONFIG_HOME", &self.0)
            .env("NO_COLOR", "1")
            .output()
            .unwrap()
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn version_works() {
    let dir = TestDir::new();
    let output = dir.run(&["--version"]);

    assert!(output.status.success());

    let text = String::from_utf8_lossy(&output.stdout);

    assert!(text.contains("SysGlance"));
    assert!(text.contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn help_works() {
    let dir = TestDir::new();
    let output = dir.run(&["--help"]);

    assert!(output.status.success());

    let text = String::from_utf8_lossy(&output.stdout);

    assert!(text.contains("--logo-file"));
    assert!(text.contains("--theme"));
    assert!(text.contains("--benchmark"));
}

#[test]
fn hardware_detection_works() {
    let dir = TestDir::new();
    let output = dir.run(&["--no-logo"]);

    assert!(output.status.success());

    let text = String::from_utf8_lossy(&output.stdout);

    assert!(text.contains("OS"));
    assert!(text.contains("CPU"));
    assert!(text.contains("Memory"));
}

#[test]
fn no_color_works() {
    let dir = TestDir::new();
    let output = dir.run(&["--no-color"]);

    assert!(output.status.success());
    assert!(!output.stdout.contains(&27));
}

#[test]
fn invalid_logo_rejected() {
    let dir = TestDir::new();
    let output = dir.run(&["--logo", "invalid-logo"]);

    assert!(!output.status.success());
}

#[test]
fn custom_logo_works() {
    let dir = TestDir::new();
    let path = dir.0.join("logo.txt");

    fs::write(&path, "MY-CUSTOM-LOGO\n***\n").unwrap();

    let output = dir.run(&["--logo-file", path.to_str().unwrap()]);

    assert!(output.status.success());

    let text = String::from_utf8_lossy(&output.stdout);

    assert!(text.contains("MY-CUSTOM-LOGO"));
}

#[test]
fn unsafe_logo_rejected() {
    let dir = TestDir::new();
    let path = dir.0.join("unsafe.txt");

    fs::write(&path, b"\x1b[31mINVALID\n").unwrap();

    let output = dir.run(&["--logo-file", path.to_str().unwrap()]);

    assert!(!output.status.success());
}

#[test]
fn configuration_works() {
    let dir = TestDir::new();
    let config = dir.0.join("sysglance");

    fs::create_dir(&config).unwrap();

    fs::write(
        config.join("config.conf"),
        "logo=terminal\ntheme=cyan\ncolor=false\n",
    )
    .unwrap();

    let output = dir.run(&[]);

    assert!(output.status.success());

    let text = String::from_utf8_lossy(&output.stdout);

    assert!(text.contains("SYSGLANCE"));
}

#[test]
fn benchmark_works() {
    let dir = TestDir::new();
    let output = dir.run(&["--benchmark"]);

    assert!(output.status.success());

    let text = String::from_utf8_lossy(&output.stderr);

    assert!(text.contains("Execution:"));
}
