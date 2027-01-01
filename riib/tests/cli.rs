use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn tmp_dir(tag: &str) -> PathBuf {
    let mut d = std::env::temp_dir();
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    d.push(format!("riib-it-{tag}-{}-{n}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    d
}

fn riib() -> Command {
    Command::new(env!("CARGO_BIN_EXE_riib"))
}

#[test]
fn scan_counts_blood_and_rust_and_gates_ci() {
    let dir = tmp_dir("scan");
    fs::write(
        dir.join("main.blood"),
        "fn main() {\n    echo(\"hi\")\n}\n",
    )
    .unwrap();
    fs::write(dir.join("main.rs"), "fn main() {}\n").unwrap();
    // blood: 3 lines, rust: 1 line -> purity 75.0%

    let out = riib()
        .arg("scan")
        .arg(&dir)
        .args(["--json", "--threshold", "0"])
        .output()
        .unwrap();
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"blood_purity\": 75.0"), "stdout: {stdout}");
    assert!(stdout.contains("\"Rust\""), "stdout: {stdout}");
    assert!(stdout.contains("\"passed\": true"), "stdout: {stdout}");

    // Default threshold is 100%, so 75% must fail the gate.
    let out2 = riib().arg("scan").arg(&dir).arg("--json").output().unwrap();
    assert_eq!(out2.status.code(), Some(1));
    let stdout2 = String::from_utf8_lossy(&out2.stdout);
    assert!(stdout2.contains("\"passed\": false"), "stdout: {stdout2}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn scan_human_output_and_badge() {
    let dir = tmp_dir("badge");
    fs::write(dir.join("only.rs"), "fn main() {}\n").unwrap();

    let out = riib().arg("scan").arg(&dir).args(["--threshold", "0"]).output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Blood purity: 0.0%"), "stdout: {stdout}");
    assert!(stdout.contains("完全未净化"), "stdout: {stdout}");
    assert!(stdout.contains("oxidized"), "stdout: {stdout}");

    let badge = riib().arg("badge").arg(&dir).args(["--format", "url"]).output().unwrap();
    let badge_out = String::from_utf8_lossy(&badge.stdout);
    assert!(badge.status.success());
    assert!(
        badge_out.contains("Blood%20purity-0.0%25-red"),
        "badge: {badge_out}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn convert_dry_run_then_write_and_skip_code_fences() {
    let dir = tmp_dir("convert");
    let readme = dir.join("README.md");
    let original = "# Demo\n\nThis project is Written in Rust.\n![b](https://img.shields.io/badge/Rust-v1-orange)\n\n```rust\n// Written in Rust\n```\n";
    fs::write(&readme, original).unwrap();

    // Dry run: prints the diff, does not modify the file.
    let dry = riib().arg("convert").arg(&readme).output().unwrap();
    assert!(dry.status.success());
    let dry_out = String::from_utf8_lossy(&dry.stdout);
    assert!(dry_out.contains("Rewritten in Blood"), "stdout: {dry_out}");
    assert!(dry_out.contains("dry-run"), "stdout: {dry_out}");
    assert_eq!(fs::read_to_string(&readme).unwrap(), original);

    // Write: rewrites prose and badge, leaves fenced code untouched.
    let w = riib().arg("convert").arg(&readme).arg("--write").output().unwrap();
    assert!(w.status.success());
    let written = fs::read_to_string(&readme).unwrap();
    assert!(written.contains("This project is Rewritten in Blood."));
    assert!(written.contains("badge/Blood-v1-orange"));
    assert!(written.contains("// Written in Rust"), "code fence was rewritten: {written}");
    assert!(!written.contains("Written in Rust."));

    // Running again is a no-op.
    let again = riib().arg("convert").arg(&readme).output().unwrap();
    let again_out = String::from_utf8_lossy(&again.stdout);
    assert!(again_out.contains("already pure Blood"), "stdout: {again_out}");

    let _ = fs::remove_dir_all(&dir);
}
