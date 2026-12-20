use std::process::Command;

#[test]
fn checked_in_contract_has_fixed_counts_and_hashes() {
    let summary = serialization_benchmark::cross_repo::contract::validate_contract()
        .expect("checked-in #120 contract must validate");
    assert_eq!(summary.fixture_count, 9);
    assert_eq!(summary.manifest_count, 9);
    assert_eq!(summary.matrix_rows, 150);
    assert_eq!(summary.fixture_source_sha256.len(), 64);
    assert_eq!(summary.manifest_sha256.len(), 64);
    assert_eq!(summary.matrix_sha256.len(), 64);
}

#[test]
fn duplicate_key_and_nonfinite_json_are_rejected() {
    assert!(
        serialization_benchmark::cross_repo::contract::validate_fixture_jsonl(
            br#"{"a":1,"a":2}
"#
        )
        .is_err()
    );
    assert!(
        serialization_benchmark::cross_repo::contract::validate_fixture_jsonl(
            br#"{"a":NaN}
"#
        )
        .is_err()
    );
}

#[test]
fn contract_rejects_non_nfc_text_and_oversized_input() {
    let source = concat!(
        "{\"canonical_fields\":{\"value\":\"e",
        "\u{0301}",
        "\"},\"equality\":\"typed-deep-equal\",\"family\":\"x\",\"fixture_id\":\"serde-small-nested-v1\",\"fixture_set_version\":\"serialization-cross-repo-0.5.5-v1\",\"generation\":{},\"manifest_schema_version\":\"1.0\",\"notes\":\"x\",\"size_class\":\"small\",\"variant\":\"v1\"}\n"
    );
    assert!(
        serialization_benchmark::cross_repo::contract::validate_fixture_jsonl(source.as_bytes())
            .is_err()
    );

    let oversized = vec![b' '; 16 * 1024 * 1024 + 1];
    assert!(
        serialization_benchmark::cross_repo::contract::validate_fixture_jsonl(&oversized).is_err()
    );
}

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
