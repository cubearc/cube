use std::{
    io::{BufReader, Cursor, Read, Write},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

struct Input {
    bytes: Cursor<Vec<u8>>,
    entered: Arc<AtomicBool>,
}
impl Read for Input {
    fn read(&mut self, bytes: &mut [u8]) -> std::io::Result<usize> {
        assert!(
            self.entered.load(Ordering::Acquire),
            "input before host policy"
        );
        self.bytes.read(bytes)
    }
}

#[test]
fn hosted_cli_fixture() {
    let Ok(mode) = std::env::var("CUBE_SESSION_IO_FIXTURE") else {
        return;
    };
    let entered = Arc::new(AtomicBool::new(false));
    let input = Input {
        bytes: Cursor::new(b"discard\x03size\rhelp\rexit\r".to_vec()),
        entered: entered.clone(),
    };
    let result = cube_cli::play::run_session_with_io(
        BufReader::new(std::io::stdin()),
        std::io::stdout(),
        input,
        std::io::stderr(),
        || Ok((112, 28)),
        || {
            entered.store(true, Ordering::Release);
            if mode == "refuse" {
                Err(cube_core::errors::OperationError::new(
                    cube_core::errors::ErrorCode::Io,
                    "probe_policy_refused",
                ))
            } else {
                Ok(())
            }
        },
    );
    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(1);
    }
    std::process::exit(0);
}

#[test]
fn hosted_cli_uses_private_control_and_applies_policy_before_input() {
    for mode in ["ok", "refuse", "invalid"] {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "hosted_cli_fixture", "--nocapture"])
            .env("CUBE_SESSION_IO_FIXTURE", mode)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let id = "00000000-0000-0000-0000-000000000001";
        let bootstrap = serde_json::json!({"type":"context","protocol":if mode=="invalid"{99}else{1},"cli":cube_cli::play::CLI_VERSION,"nonce":"a".repeat(32),"context":{"workspace_id":id,"exploration_id":id,"stage_id":id,"generation":2},"run":null});
        // Keep the owner channel open until the dedicated CLI process exits.
        let mut owner = child.stdin.take().unwrap();
        writeln!(owner, "{bootstrap}").unwrap();
        let start = Instant::now();
        while child.try_wait().unwrap().is_none() && start.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(5));
        }
        if child.try_wait().unwrap().is_none() {
            child.kill().unwrap();
        }
        let output = child.wait_with_output().unwrap();
        let text = String::from_utf8(output.stderr).unwrap();
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "hosted CLI stalled"
        );
        if mode == "ok" {
            assert!(output.status.success(), "{text}");
            assert!(text.contains("^C"), "{text}");
            assert!(!text.contains(&"a".repeat(32)), "private nonce leaked");
            assert!(text.contains("112 columns, 28 rows"), "{text}");
            assert!(text.contains("asset show ID --revision N"), "{text}");
        } else {
            assert!(!output.status.success());
            assert!(!text.contains("Cube contextual terminal"), "{text}");
            assert!(
                text.contains(if mode == "refuse" {
                    "probe_policy_refused"
                } else {
                    "protocol_mismatch"
                }),
                "{text}"
            );
        }
    }
}
