use std::fs;

#[test]
fn run_command_writes_explicit_blocked_artifacts() {
    let root = std::env::temp_dir().join(format!("fory-evaluation-cli-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_fory-evaluation"))
        .args(["run", "--output"])
        .arg(&root)
        .args(["--version", "0.5.4"])
        .output()
        .expect("evaluation binary should run");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = root.join("fory-0.5.4-rust.md");
    let csv = root.join("fory-0.5.4-rust.csv");
    let raw = root.join("raw/fory-0.5.4-rust.txt");
    let manifest = root.join("fory-0.5.4-rust.manifest.json");
    for path in [&report, &csv, &raw, &manifest] {
        assert!(path.is_file(), "missing artifact: {}", path.display());
    }
    assert!(
        fs::read_to_string(&report)
            .unwrap()
            .contains("status: BLOCKED")
    );
    assert!(
        fs::read_to_string(&csv)
            .unwrap()
            .starts_with("ecosystem,format,adapter,mode,fixture_id")
    );
    assert!(fs::read_to_string(&raw).unwrap().contains("status=BLOCKED"));
    assert!(
        fs::read_to_string(&manifest)
            .unwrap()
            .contains("\"status\": \"BLOCKED\"")
    );
    let report_contents = fs::read_to_string(&report).unwrap();
    assert!(report_contents.contains("native_rust_status: BLOCKED_DECODE_BUDGET_UNENFORCED"));
    assert!(report_contents.contains("budget_status: BLOCKED_DECODE_BUDGET_UNENFORCED"));
    assert!(report_contents.contains("total_ns,ns_op,throughput_mib_s,setup_ns"));
    assert!(
        fs::read_to_string(&manifest)
            .unwrap()
            .contains("\"fory_idl_status\": \"DEFERRED_NOT_PROBED\"")
    );
    fs::remove_dir_all(root).expect("temporary artifacts should be cleaned");
}
