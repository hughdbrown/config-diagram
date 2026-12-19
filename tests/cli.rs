use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(args: &[&str], stdin: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_netdiagram"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn renders_standard_input_to_a_file() {
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("stdin.png");
    let output = run(
        &["-", "-o", path.to_str().unwrap(), "--theme", "dark"],
        r#"{"connections": [{"from": "a", "to": "b"}]}"#,
    );
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("warning: <stdin>: node `a` is not"));
    assert!(std::fs::read(path).unwrap().starts_with(b"\x89PNG"));
}

#[test]
fn check_reports_errors_through_the_exit_code() {
    assert!(run(&["--check", "-"], "{}").status.success());
    let bad = run(&["--check", "-"], "{\n  oops }");
    assert_eq!(bad.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&bad.stderr).contains("line 2 column 3"));
}
