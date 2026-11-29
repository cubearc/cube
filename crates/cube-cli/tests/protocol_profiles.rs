use serde_json::{Value, json};
use std::process::Command;

#[test]
fn cli_runs_every_protocol_fixture_with_exact_named_outputs() {
    let cases: Value =
        serde_json::from_str(include_str!("../../cube-core/src/protocol/fixtures.json")).unwrap();
    for profile in cube_core::protocol::profiles::OPERATIONS {
        let fixture = &cases[profile.id];
        let name = profile.command.strip_prefix("protocol profile ").unwrap();
        let request = json!({"inputs": fixture["inputs"], "parameters": fixture["parameters"]});
        let output = Command::new(env!("CARGO_BIN_EXE_cube"))
            .args(["protocol", "profile", name, "--text", &request.to_string()])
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
