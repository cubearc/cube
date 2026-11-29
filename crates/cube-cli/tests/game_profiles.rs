use serde_json::{Value, json};
use std::process::Command;

#[test]
fn cli_runs_every_game_fixture_with_exact_named_outputs() {
    let cases: Value =
        serde_json::from_str(include_str!("../../cube-core/src/games/fixtures.json")).unwrap();
    for profile in cube_core::games::profiles::OPERATIONS {
        let fixture = &cases[profile.id];
        let name = profile.command.strip_prefix("game profile ").unwrap();
        let request = json!({"inputs": fixture["inputs"], "parameters": fixture["parameters"]});
        let output = Command::new(env!("CARGO_BIN_EXE_cube"))
            .args(["game", "profile", name, "--text", &request.to_string()])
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
