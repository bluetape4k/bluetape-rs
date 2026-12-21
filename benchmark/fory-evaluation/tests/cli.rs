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
    let xlang = root.join("fory-0.5.4-xlang.csv");
    let idl = root.join("fory-0.5.4-idl.csv");
    let matrix_report = root.join("fory-0.5.4-xlang-idl.md");
    let matrix_manifest = root.join("fory-0.5.4-xlang-idl.manifest.json");
    let matrix_raw = root.join("raw/fory-0.5.4-xlang-idl.txt");
    let evidence = root.join("benchmark/evidence.json");
    for path in [
        &report,
        &csv,
        &raw,
        &manifest,
        &xlang,
        &idl,
        &matrix_report,
        &matrix_manifest,
        &matrix_raw,
        &evidence,
    ] {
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
    assert_eq!(fs::read_to_string(&xlang).unwrap().lines().count(), 301);
    assert_eq!(fs::read_to_string(&idl).unwrap().lines().count(), 301);
    assert!(
        fs::read_to_string(&matrix_report)
            .unwrap()
            .contains("status: BLOCKED")
    );
    assert!(
        fs::read_to_string(&matrix_manifest)
            .unwrap()
            .contains("\"observed_rows\": 600")
    );
    assert!(
        fs::read_to_string(&matrix_manifest)
            .unwrap()
            .contains("\"evidence_inventory_sha256\"")
    );
    let matrix_manifest_json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&matrix_manifest).unwrap())
            .expect("matrix manifest JSON");
    assert_eq!(
        matrix_manifest_json["expected_evidence_keys"]
            .as_array()
            .unwrap()
            .len(),
        973
    );
    assert_eq!(
        matrix_manifest_json["evidence_rows"]
            .as_array()
            .unwrap()
            .len(),
        373
    );
    let evidence_contents = fs::read_to_string(&evidence).unwrap();
    let evidence_json: serde_json::Value =
        serde_json::from_str(&evidence_contents).expect("evidence JSON");
    assert_eq!(evidence_json["rows"].as_object().unwrap().len(), 973);
    assert!(
        fs::read_to_string(&matrix_raw)
            .unwrap()
            .contains("xlang_rows=300")
    );
    assert!(
        fs::read_to_string(&matrix_raw)
            .unwrap()
            .contains("repository_commit=")
    );
    fs::remove_dir_all(root).expect("temporary artifacts should be cleaned");
}
