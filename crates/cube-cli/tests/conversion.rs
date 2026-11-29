use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Output, Stdio},
};

fn run(args: &[&str], stdin: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cube"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(stdin).unwrap();
    child.wait_with_output().unwrap()
}

struct Scratch(PathBuf);
impl Scratch {
    fn new(label: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("cube-conversion-{}-{label}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn exact_raw_stdin_and_no_overwrite() {
    let raw = [0, 0xff, b'\n', 0, b'\r'];
    let out = run(&["convert", "--from", "raw", "--to", "raw"], &raw);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.stdout, raw);
    let dir = Scratch::new("raw");
    let original = dir.0.join("original.bin");
    fs::write(&original, raw).unwrap();
    let new = dir.0.join("new.bin");
    let args = [
        "convert",
        "--from",
        "raw",
        "--to",
        "raw",
        "--input",
        original.to_str().unwrap(),
        "--output",
        new.to_str().unwrap(),
    ];
    let out = run(&args, &[]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(fs::read(&new).unwrap(), raw);
    assert!(!run(&args, &[]).status.success());
    assert_eq!(fs::read(&new).unwrap(), raw);
}

#[test]
fn cli_distinguishes_representations_loss_and_presentation() {
    assert_eq!(
        run(
            &["convert", "--from", "ascii", "--to", "hex", "--text", "41"],
            &[]
        )
        .stdout,
        b"3431\n"
    );
    assert_eq!(
        run(
            &["convert", "--from", "hex", "--to", "ascii", "--text", "41"],
            &[]
        )
        .stdout,
        b"A\n"
    );
    let out = run(
        &[
            "text",
            "transcode",
            "--from",
            "utf8",
            "--to",
            "iso8859_1",
            "--text",
            "é",
        ],
        &[],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.stdout, [0xe9]);
    let out = run(
        &[
            "text",
            "transcode",
            "--from",
            "utf8",
            "--to",
            "ascii",
            "--encode-errors",
            "replace",
            "--text",
            "é",
            "--json",
        ],
        &[],
    );
    let data: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(data["output"]["base64"], "Pw==");
    assert_eq!(data["report"]["encode_losses"], 1);
    let scratch = Scratch::new("strict");
    let destination = scratch.0.join("absent.bin");
    let out = run(
        &[
            "text",
            "transcode",
            "--from",
            "utf8",
            "--to",
            "ascii",
            "--text",
            "é",
            "--output",
            destination.to_str().unwrap(),
        ],
        &[],
    );
    assert!(!out.status.success());
    assert!(out.stdout.is_empty() && !destination.exists());
    assert!(String::from_utf8_lossy(&out.stderr).contains("offset 0"));
}
