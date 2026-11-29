use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    process::Command,
};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("cube-legacy-{}-{name}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn cli_runs_every_legacy_fixture_with_exact_named_outputs() {
    let cases: Value =
        serde_json::from_str(include_str!("../../cube-core/src/legacy/fixtures.json")).unwrap();
    let temp = Scratch::new("matrix");
    let request = temp.path().join("request.json");
    for profile in cube_core::legacy::profiles::OPERATIONS {
        let fixture = &cases[profile.id];
        let name = profile.command.strip_prefix("legacy profile ").unwrap();
        std::fs::write(
            &request,
            serde_json::to_vec(
                &json!({"inputs":fixture["inputs"],"parameters":fixture["parameters"]}),
            )
            .unwrap(),
        )
        .unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_cube"))
            .args(["legacy", "profile", name, "--input"])
            .arg(&request)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}: {}",
            profile.id,
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&output.stdout).unwrap(),
            fixture["outputs"],
            "{}",
            profile.id
        );
    }
}

#[test]
fn cli_retains_named_bytes_without_overwriting_an_existing_file() {
    let temp = Scratch::new("export");
    let bytes = temp.path().join("payload.bin");
    let invoke = || {
        Command::new(env!("CARGO_BIN_EXE_cube"))
            .args([
                "legacy",
                "profile",
                "load-segments",
                "--text",
                r#"{"inputs":{"input":{"base64":"AQhB"}},"parameters":{"profile":"c64_prg","retain_payload":true}}"#,
                "--output-port",
                "payload",
                "--output",
            ])
            .arg(&bytes)
            .output()
            .unwrap()
    };
    assert!(invoke().status.success());
    assert_eq!(std::fs::read(&bytes).unwrap(), b"A");
    assert!(!invoke().status.success());
    assert_eq!(std::fs::read(&bytes).unwrap(), b"A");
}
