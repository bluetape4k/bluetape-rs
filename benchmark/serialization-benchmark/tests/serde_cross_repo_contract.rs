use std::process::Command;

#[test]
fn contract_smoke_command_is_an_additive_path() {
    let output_dir = tempfile_output_dir();
    let output = Command::new(env!("CARGO_BIN_EXE_serialization-benchmark"))
        .args([
            "--contract-smoke",
            "--output-dir",
            output_dir.to_str().expect("temporary path is UTF-8"),
        ])
        .output()
        .expect("benchmark binary should start");

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("not implemented"));
}

fn tempfile_output_dir() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("issue-121-contract-test-{}", std::process::id()))
}
