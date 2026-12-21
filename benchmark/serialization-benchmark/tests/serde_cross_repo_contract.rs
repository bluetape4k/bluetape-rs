#[cfg(any(
    all(
        feature = "postcard",
        not(any(feature = "json", feature = "protobuf", feature = "avro"))
    ),
    all(
        feature = "json",
        not(any(feature = "postcard", feature = "protobuf", feature = "avro"))
    ),
    all(
        feature = "protobuf",
        not(any(feature = "postcard", feature = "json", feature = "avro"))
    ),
    all(
        feature = "avro",
        not(any(feature = "postcard", feature = "json", feature = "protobuf"))
    )
))]
use sha2::Digest;
#[cfg(any(
    all(
        feature = "postcard",
        not(any(feature = "json", feature = "protobuf", feature = "avro"))
    ),
    all(
        feature = "json",
        not(any(feature = "postcard", feature = "protobuf", feature = "avro"))
    ),
    all(
        feature = "protobuf",
        not(any(feature = "postcard", feature = "json", feature = "avro"))
    ),
    all(
        feature = "avro",
        not(any(feature = "postcard", feature = "json", feature = "protobuf"))
    )
))]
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

#[cfg(any(
    all(
        feature = "postcard",
        not(any(feature = "json", feature = "protobuf", feature = "avro"))
    ),
    all(
        feature = "json",
        not(any(feature = "postcard", feature = "protobuf", feature = "avro"))
    ),
    all(
        feature = "protobuf",
        not(any(feature = "postcard", feature = "json", feature = "avro"))
    ),
    all(
        feature = "avro",
        not(any(feature = "postcard", feature = "json", feature = "protobuf"))
    )
))]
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

    assert!(
        output.status.success(),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("contract_smoke=pass"));
    assert!(stdout.contains("mapping_rows_per_repetition=58"));
    let completed = std::fs::read_to_string(output_dir.join("COMPLETED.json"))
        .expect("smoke must create the batch completion marker");
    assert!(completed.contains("\"artifact_state\": \"accepted\""));
    let result = std::fs::read_to_string(output_dir.join("result.csv"))
        .expect("smoke must create result.csv");
    assert_eq!(result.lines().count(), 175);
    let header = result.lines().next().expect("result header");
    let columns = header.split(',').collect::<Vec<_>>();
    let index = |name: &str| columns.iter().position(|column| *column == name).unwrap();
    let scenario_index = index("scenario");
    let total_index = index("total_ns");
    let encode_index = index("encode_total_ns");
    let decode_index = index("decode_total_ns");
    let compression_index = index("compression_total_ns");
    let decompression_index = index("decompression_total_ns");
    let timing_index = index("timing_provenance");
    let batch_index = index("comparison_batch_id");
    let run_index = index("run_id");
    let repetition_index = index("repetition_index");
    let adapter_index = index("adapter");
    let cell_id_index = index("matrix_cell_id");
    let fixture_index = index("fixture_id");
    let variant_index = index("variant");
    let format_index = index("format");
    let mut batch_ids = std::collections::BTreeSet::new();
    let mut repetition_counts = std::collections::BTreeMap::<String, usize>::new();
    let mut run_ids = std::collections::BTreeSet::new();
    let mut adapters = std::collections::BTreeSet::new();
    for line in result.lines().skip(1) {
        let fields = line.split(',').collect::<Vec<_>>();
        let scenario = fields[scenario_index];
        let expected_cell_id = serialization_benchmark::cross_repo::contract::matrix_cell_id(
            "Rust",
            fields[format_index],
            fields[adapter_index],
            fields[fixture_index],
            fields[variant_index],
            scenario,
        );
        assert_eq!(
            fields[cell_id_index], expected_cell_id,
            "matrix cell identity must use the canonical adapter label"
        );
        batch_ids.insert(fields[batch_index]);
        run_ids.insert(fields[run_index]);
        adapters.insert(fields[adapter_index]);
        *repetition_counts
            .entry(fields[repetition_index].to_owned())
            .or_default() += 1;
        if matches!(
            scenario,
            "invalid_truncated_input" | "unknown_field_or_version"
        ) {
            assert!(fields[total_index].is_empty());
            assert!(fields[timing_index].is_empty());
        } else {
            let total = fields[total_index].parse::<u128>().expect("timed total");
            let encode = fields[encode_index].parse::<u128>().unwrap_or_default();
            let decode = fields[decode_index].parse::<u128>().unwrap_or_default();
            let compression = fields[compression_index]
                .parse::<u128>()
                .unwrap_or_default();
            let decompression = fields[decompression_index]
                .parse::<u128>()
                .unwrap_or_default();
            assert_eq!(total, encode + decode + compression + decompression);
            assert_eq!(fields[timing_index], "rust-instant-loop");
        }
    }
    assert_eq!(batch_ids.len(), 1, "all repetitions share one batch");
    assert_eq!(run_ids.len(), 3, "each repetition has one run id");
    assert_eq!(adapters.len(), 1, "worker adapter selection is stable");
    assert_eq!(repetition_counts.get("1"), Some(&58));
    assert_eq!(repetition_counts.get("2"), Some(&58));
    assert_eq!(repetition_counts.get("3"), Some(&58));
    let metadata: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(output_dir.join("metadata.json")).expect("batch metadata"),
    )
    .expect("batch metadata is JSON");
    assert_eq!(metadata["repetitions"].as_array().map(Vec::len), Some(3));
    assert!(
        metadata["repetitions"]
            .as_array()
            .expect("repetition metadata")
            .iter()
            .all(|value| value["adapter_selection"].is_string())
    );
    for repetition in 1..=3 {
        let repetition_dir = output_dir.join("repetitions").join(repetition.to_string());
        let repetition_metadata: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(repetition_dir.join("metadata.json"))
                .expect("repetition metadata"),
        )
        .expect("repetition metadata is JSON");
        let repetition_marker = std::fs::read(repetition_dir.join("COMPLETED.json"))
            .expect("repetition completion marker");
        assert_eq!(
            repetition_metadata["raw_output_path"],
            metadata["repetitions"][repetition - 1]["raw_output_path"]
        );
        assert_eq!(
            repetition_metadata["raw_sha256"],
            metadata["repetitions"][repetition - 1]["raw_sha256"]
        );
        let raw_path = std::path::Path::new(
            repetition_metadata["raw_output_path"]
                .as_str()
                .expect("raw output locator"),
        );
        assert!(raw_path.is_file(), "promoted raw locator must exist");
        let raw_sha256 = sha2::Sha256::digest(std::fs::read(raw_path).expect("promoted raw body"))
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        assert_eq!(
            repetition_metadata["raw_sha256"], raw_sha256,
            "promoted raw locator must retain its recorded hash"
        );
        assert!(repetition_marker.starts_with(b"{"));
    }
    let marker_before_retry =
        std::fs::read(output_dir.join("COMPLETED.json")).expect("batch completion marker");
    let retry = Command::new(env!("CARGO_BIN_EXE_serialization-benchmark"))
        .args([
            "--contract-smoke",
            "--output-dir",
            output_dir.to_str().expect("temporary path is UTF-8"),
        ])
        .output()
        .expect("duplicate smoke command should start");
    assert!(!retry.status.success());
    assert_eq!(
        std::fs::read(output_dir.join("COMPLETED.json")).expect("marker after retry"),
        marker_before_retry,
        "duplicate run must not mutate the accepted marker"
    );

    let partial_dir = output_dir.with_file_name(format!(
        "{}-partial",
        output_dir
            .file_name()
            .expect("output directory name")
            .to_string_lossy()
    ));
    std::fs::create_dir_all(&partial_dir).expect("partial output directory");
    let sentinel = partial_dir.join("sentinel");
    std::fs::write(&sentinel, b"preserve").expect("partial sentinel");
    let partial = Command::new(env!("CARGO_BIN_EXE_serialization-benchmark"))
        .args([
            "--contract-smoke",
            "--output-dir",
            partial_dir.to_str().expect("temporary path is UTF-8"),
        ])
        .output()
        .expect("partial smoke command should start");
    assert!(!partial.status.success());
    assert_eq!(
        std::fs::read(&sentinel).expect("partial sentinel after failure"),
        b"preserve"
    );
    assert!(output_dir.join("blockers.json").is_file());
}

#[cfg(any(
    all(
        feature = "postcard",
        not(any(feature = "json", feature = "protobuf", feature = "avro"))
    ),
    all(
        feature = "json",
        not(any(feature = "postcard", feature = "protobuf", feature = "avro"))
    ),
    all(
        feature = "protobuf",
        not(any(feature = "postcard", feature = "json", feature = "avro"))
    ),
    all(
        feature = "avro",
        not(any(feature = "postcard", feature = "json", feature = "protobuf"))
    )
))]
fn tempfile_output_dir() -> std::path::PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock must be after epoch")
        .as_nanos();
    std::path::PathBuf::from(format!(
        "target/issue-121-contract-test-{}-{nonce}",
        std::process::id()
    ))
}
