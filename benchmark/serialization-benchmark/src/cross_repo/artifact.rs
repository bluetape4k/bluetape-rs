//! Atomic artifact lifecycle, provenance, and sensitive-value boundary.

use super::adapter::{ConcreteAdapter, conformance_document};
use super::contract::Contract;
use super::measurement::{
    ALL_PRODUCERS_ROWS_PER_REPETITION, EXPANDED_ROWS_ALL_PRODUCERS_THREE_REPETITIONS,
    MAPPING_ROWS_PER_REPETITION, PRODUCER_ROWS_PER_REPETITION, RAW_RESULT_ROWS, REPETITION_COUNT,
    ResultRow,
};
use super::output::{render_csv, render_json, render_raw_body, render_report, timestamp_utc};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::error::Error;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::Write;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

#[derive(Debug, Clone)]
pub(crate) struct ArtifactError(String);

impl fmt::Display for ArtifactError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for ArtifactError {}

#[derive(Debug, Clone)]
pub(crate) struct ArtifactSummary {
    pub result_rows: usize,
    pub manifest_sha256: String,
    pub fixture_source_sha256: String,
}

/// Write one accepted batch and its three accepted repetition envelopes.
pub(crate) fn write_batch(
    output_dir: &Path,
    contract: &Contract,
    adapter: &ConcreteAdapter,
    comparison_batch_id: &str,
    rows_by_repetition: &[Vec<ResultRow>],
    quarantine_events: &[Value],
) -> Result<ArtifactSummary, ArtifactError> {
    validate_repo_relative(output_dir)?;
    if rows_by_repetition.len() != REPETITION_COUNT
        || rows_by_repetition
            .iter()
            .any(|rows| rows.len() != MAPPING_ROWS_PER_REPETITION)
    {
        return Err(ArtifactError(
            "accepted artifact requires three repetitions of 58 rows".to_owned(),
        ));
    }
    if output_dir.exists() {
        if output_dir
            .read_dir()
            .map_err(io_error("read output directory"))?
            .next()
            .is_some()
        {
            return Err(ArtifactError(format!(
                "output directory is not an empty create-new target: {}",
                output_dir.display()
            )));
        }
    } else {
        fs::create_dir_all(output_dir).map_err(io_error("create output directory"))?;
    }
    let raw_dir = output_dir.join("raw");
    let repetitions_dir = output_dir.join("repetitions");
    fs::create_dir(&raw_dir).map_err(io_error("create raw directory"))?;
    fs::create_dir(&repetitions_dir).map_err(io_error("create repetitions directory"))?;

    let git = git_identity();
    let host_fingerprint = sha256_hex(
        format!(
            "{}|{}|{}|{}",
            std::env::consts::OS,
            std::env::consts::ARCH,
            git.commit_sha,
            adapter.info().adapter_selection
        )
        .as_bytes(),
    );
    let now = timestamp_utc();
    let mut repetition_objects = Vec::with_capacity(REPETITION_COUNT);
    let mut materialized_rows = Vec::with_capacity(RAW_RESULT_ROWS);

    for (index, rows) in rows_by_repetition.iter().enumerate() {
        let repetition_index = index + 1;
        let run_id = format!("{comparison_batch_id}-r{repetition_index}");
        let raw_file = format!("raw/repetition-{repetition_index}.jsonl");
        let raw_path = output_dir.join(&raw_file);
        let raw_relative = output_dir.join(&raw_file).to_string_lossy().into_owned();
        let raw_body = render_raw_body(rows);
        if let Some(reason) = rows
            .iter()
            .flat_map(|row| row.fields().values())
            .find_map(|value| sensitive_reason(value))
        {
            let quarantine = quarantine_raw_body(raw_body.as_bytes(), reason, comparison_batch_id)?;
            return Err(ArtifactError(format!(
                "redaction rejected artifact; quarantined raw body at {} with reason {reason}",
                quarantine.display()
            )));
        }
        let raw_sha256 = sha256_hex(raw_body.as_bytes());
        write_create_new(&raw_path, raw_body.as_bytes())?;

        let repetition_dir = repetitions_dir.join(repetition_index.to_string());
        fs::create_dir(&repetition_dir).map_err(io_error("create repetition directory"))?;
        let repetition_metadata = metadata_envelope(MetadataInput {
            contract,
            adapter,
            git: &git,
            host_fingerprint: &host_fingerprint,
            comparison_batch_id,
            run_id: &run_id,
            repetition_index,
            timestamp: &now,
            raw_output_path: &raw_relative,
            raw_sha256: &raw_sha256,
            result_rows: MAPPING_ROWS_PER_REPETITION,
            raw_result_rows: RAW_RESULT_ROWS,
            repetitions: None,
            quarantine_events,
        });
        write_create_new(
            &repetition_dir.join("metadata.json"),
            render_json(&repetition_metadata).as_bytes(),
        )?;
        let repetition_marker = repetition_dir.join("COMPLETED.json");
        let mut completed = repetition_metadata.clone();
        completed["completed_at_utc"] = Value::String(timestamp_utc());
        write_atomic_json(&repetition_marker, &completed)?;

        for row in rows {
            materialized_rows.push(row.with_raw_provenance(&raw_relative, &raw_sha256));
        }
        repetition_objects.push(json!({
            "run_id": run_id,
            "repetition_index": repetition_index,
            "raw_output_path": raw_relative,
            "raw_sha256": raw_sha256,
            "result_rows": MAPPING_ROWS_PER_REPETITION,
            "adapter_selection": adapter.info().adapter_selection,
            "window_start_utc": now,
            "window_end_utc": now,
        }));
    }

    if materialized_rows.len() != RAW_RESULT_ROWS {
        return Err(ArtifactError(format!(
            "raw result row count mismatch: {}",
            materialized_rows.len()
        )));
    }
    verify_row_provenance(&materialized_rows, &repetition_objects)?;
    write_create_new(
        &output_dir.join("result.csv"),
        render_csv(&materialized_rows).as_bytes(),
    )?;
    let conformance = conformance_document(contract, adapter, comparison_batch_id)
        .map_err(|error| ArtifactError(error.to_string()))?;
    write_create_new(
        &output_dir.join("conformance.json"),
        render_json(&conformance).as_bytes(),
    )?;
    write_create_new(
        &output_dir.join("report.md"),
        render_report(
            adapter.info().adapter_selection,
            &contract.manifest_sha256,
            &contract.fixture_source_sha256,
            comparison_batch_id,
        )
        .as_bytes(),
    )?;
    write_create_new(
        &output_dir.join("blockers.json"),
        render_json(&sibling_blockers()).as_bytes(),
    )?;
    let batch_metadata = metadata_envelope(MetadataInput {
        contract,
        adapter,
        git: &git,
        host_fingerprint: &host_fingerprint,
        comparison_batch_id,
        run_id: comparison_batch_id,
        repetition_index: 0,
        timestamp: &now,
        raw_output_path: "",
        raw_sha256: "",
        result_rows: MAPPING_ROWS_PER_REPETITION,
        raw_result_rows: RAW_RESULT_ROWS,
        repetitions: Some(repetition_objects),
        quarantine_events,
    });
    write_create_new(
        &output_dir.join("metadata.json"),
        render_json(&batch_metadata).as_bytes(),
    )?;
    let mut batch_marker = batch_metadata;
    batch_marker["completed_at_utc"] = Value::String(timestamp_utc());
    write_atomic_json(&output_dir.join("COMPLETED.json"), &batch_marker)?;

    Ok(ArtifactSummary {
        result_rows: MAPPING_ROWS_PER_REPETITION,
        manifest_sha256: contract.manifest_sha256.clone(),
        fixture_source_sha256: contract.fixture_source_sha256.clone(),
    })
}

struct MetadataInput<'a> {
    contract: &'a Contract,
    adapter: &'a ConcreteAdapter,
    git: &'a GitIdentity,
    host_fingerprint: &'a str,
    comparison_batch_id: &'a str,
    run_id: &'a str,
    repetition_index: usize,
    timestamp: &'a str,
    raw_output_path: &'a str,
    raw_sha256: &'a str,
    result_rows: usize,
    raw_result_rows: usize,
    repetitions: Option<Vec<Value>>,
    quarantine_events: &'a [Value],
}

fn metadata_envelope(input: MetadataInput<'_>) -> Value {
    let info = input.adapter.info();
    let mut value = json!({
        "result_schema_version": "serialization-benchmark-0.5.5-v1",
        "repository": info.repository(),
        "commit_sha": input.git.commit_sha,
        "dirty_tree": input.git.dirty_tree,
        "comparison_batch_id": input.comparison_batch_id,
        "run_id": input.run_id,
        "repetition_count": REPETITION_COUNT,
        "run_order": input.repetition_index,
        "repetition_index": input.repetition_index,
        "window_start_utc": input.timestamp,
        "window_end_utc": input.timestamp,
        "timestamp_utc": input.timestamp,
        "host_fingerprint": input.host_fingerprint,
        "runtime_fingerprint": sha256_hex(b"rust"),
        "runtime": "rust",
        "toolchain": option_env!("RUSTC_VERSION").unwrap_or("rustc").to_owned(),
        "dependency_lock": "Cargo.lock",
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "cpu_model": "unreported",
        "command": "cargo run -p serialization-benchmark --locked -- --contract-smoke --output-dir <repo-relative>",
        "feature_set": info.format,
        "implementation": info.matrix_adapter,
        "scenario": "all-contract-scenarios",
        "environment_names": Vec::<String>::new(),
        "serializer_set": [info.matrix_adapter],
        "adapter_selection": info.adapter_selection,
        "comparison_class": info.comparison_class(),
        "verification_state": "verified",
        "status": "accepted",
        "gap_reason": "",
        "manifest_schema_version": "1.0",
        "fixture_set_version": "serialization-cross-repo-0.5.5-v1",
        "manifest_sha256": input.contract.manifest_sha256,
        "fixture_source_sha256": input.contract.fixture_source_sha256,
        "warmup_iterations": "fixture-defined",
        "iterations": "fixture-defined",
        "max_input_bytes": 16_777_216,
        "max_decompressed_bytes": 16_777_216,
        "report_path": "report.md",
        "sibling_blockers_path": "blockers.json",
        "redaction_status": "clean",
        "artifact_state": "accepted",
        "expected_row_scope": "logical-rows-per-repetition",
        "raw_expected_row_scope": "three-repetition-bodies",
        "result_rows": input.result_rows,
        "raw_result_rows": input.raw_result_rows,
        "mapping_rows_per_repetition": MAPPING_ROWS_PER_REPETITION,
        "producer_rows_per_repetition": PRODUCER_ROWS_PER_REPETITION,
        "all_producers_rows_per_repetition": ALL_PRODUCERS_ROWS_PER_REPETITION,
        "expanded_rows_all_producers_three_repetitions": EXPANDED_ROWS_ALL_PRODUCERS_THREE_REPETITIONS,
        "retention_state": "local-only",
        "copied": false,
        "immutable_locator": input.raw_output_path,
        "allocation_note": "not-instrumented",
        "allocation_source": "not-instrumented",
        "gc_note": "not-instrumented",
        "gc_source": "not-instrumented",
        "compressor": "zstd",
        "compressor_version": "0.13.3",
        "compression_level": 3,
    });
    if !input.raw_output_path.is_empty() {
        value["raw_output_path"] = Value::String(input.raw_output_path.to_owned());
        value["raw_sha256"] = Value::String(input.raw_sha256.to_owned());
    }
    if let Some(repetitions) = input.repetitions {
        value["repetitions"] = Value::Array(repetitions);
    }
    if !input.quarantine_events.is_empty() {
        value["quarantine_cleanup"] = Value::Array(input.quarantine_events.to_vec());
    }
    value
}

fn verify_row_provenance(rows: &[ResultRow], repetitions: &[Value]) -> Result<(), ArtifactError> {
    for row in rows {
        let path = row.field("raw_output_path");
        let hash = row.field("raw_sha256");
        let matched = repetitions.iter().any(|repetition| {
            repetition["raw_output_path"] == path && repetition["raw_sha256"] == hash
        });
        if !matched || path.is_empty() || hash.len() != 64 {
            return Err(ArtifactError(
                "result row raw provenance mismatch".to_owned(),
            ));
        }
    }
    Ok(())
}

fn write_create_new(path: &Path, bytes: &[u8]) -> Result<(), ArtifactError> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(io_error("create artifact"))?;
    file.write_all(bytes).map_err(io_error("write artifact"))?;
    file.sync_all().map_err(io_error("sync artifact"))?;
    Ok(())
}

fn write_atomic_json(path: &Path, value: &Value) -> Result<(), ArtifactError> {
    let temporary = path.with_extension("json.tmp");
    write_create_new(&temporary, render_json(value).as_bytes())?;
    fs::rename(&temporary, path).map_err(io_error("atomically rename completion marker"))?;
    Ok(())
}

pub(crate) fn validate_repo_relative(path: &Path) -> Result<(), ArtifactError> {
    if path.as_os_str().is_empty() || path.is_absolute() {
        return Err(ArtifactError(
            "output path must be repository-relative".to_owned(),
        ));
    }
    if path.components().any(|component| {
        matches!(
            component,
            Component::ParentDir | Component::RootDir | Component::Prefix(_)
        )
    }) {
        return Err(ArtifactError(
            "output path contains an unsafe component".to_owned(),
        ));
    }
    if sensitive_reason(&path.to_string_lossy()).is_some() {
        return Err(ArtifactError(
            "output path contains a sensitive value".to_owned(),
        ));
    }
    Ok(())
}

/// Return a sanitized reason for a credential-like or absolute-home value.
pub(crate) fn sensitive_reason(value: &str) -> Option<&'static str> {
    let lower = value.to_ascii_lowercase();
    if ["token=", "password=", "secret=", "credential="]
        .iter()
        .any(|needle| lower.contains(needle))
    {
        return Some("credential-like value");
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.is_empty() && value.contains(&home) {
            return Some("absolute home path");
        }
    }
    None
}

fn quarantine_raw_body(
    raw_body: &[u8],
    reason: &str,
    replacement_run_id: &str,
) -> Result<PathBuf, ArtifactError> {
    let root = std::env::temp_dir();
    let suffix = SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    let directory = root.join(format!(
        "issue-120-secret-quarantine.{}-{suffix}",
        std::process::id()
    ));
    fs::create_dir(&directory).map_err(io_error("create secret quarantine"))?;
    #[cfg(unix)]
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o700))
        .map_err(io_error("set quarantine permissions"))?;
    write_create_new(&directory.join("raw-body.bin"), raw_body)?;
    let expires = timestamp_at(SystemTime::now() + Duration::from_secs(24 * 60 * 60));
    let metadata = json!({
        "reason": reason,
        "replacement_run_id": replacement_run_id,
        "quarantine_expires_at_utc": expires,
        "artifact_state": "rejected",
        "retention_state": "local-only",
    });
    write_create_new(
        &directory.join("metadata.json"),
        render_json(&metadata).as_bytes(),
    )?;
    Ok(directory)
}

fn sibling_blockers() -> Value {
    json!([
        {
            "ecosystem": "Go",
            "repository_path": "../bluetape-go",
            "exact_head": Value::Null,
            "dirty_tree": Value::Null,
            "command": "go test ./serialization -run '^TestCrossRepoSerdeContract$' -count=1",
            "outcome": "blocked",
            "fixture_manifest_hash_status": "not-run-target-absent",
            "blocker_path": "../bluetape-go",
            "follow_up_issue": "#121"
        },
        {
            "ecosystem": "JVM",
            "repository_path": "../bluetape4k-projects",
            "exact_head": Value::Null,
            "dirty_tree": Value::Null,
            "command": "./gradlew :serializer-benchmark:test --tests io.bluetape4k.benchmark.serializer.CrossRepoSerdeContractTest",
            "outcome": "blocked",
            "fixture_manifest_hash_status": "not-run-target-absent",
            "blocker_path": "../bluetape4k-projects",
            "follow_up_issue": "#121"
        },
        {
            "ecosystem": "Rust-Fory",
            "repository_path": "bluetape-rs production adapter",
            "exact_head": "current issue-121 worktree",
            "dirty_tree": true,
            "command": "not-applicable",
            "outcome": "blocked",
            "fixture_manifest_hash_status": "not-run",
            "blocker_path": "production adapter intentionally out of 0.5.5",
            "follow_up_issue": "0.5.6 Fory adapter issue"
        }
    ])
}

/// Remove only expired directories created under the exact quarantine prefix.
pub(crate) fn cleanup_quarantine() -> Result<Vec<Value>, ArtifactError> {
    let root = std::env::temp_dir();
    let now = SystemTime::now();
    let mut events = Vec::new();
    for entry in fs::read_dir(&root).map_err(io_error("scan quarantine root"))? {
        let entry = entry.map_err(io_error("read quarantine entry"))?;
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("issue-120-secret-quarantine.") {
            continue;
        }
        let metadata = entry
            .metadata()
            .map_err(io_error("read quarantine metadata"))?;
        if metadata.is_dir()
            && now
                .duration_since(metadata.modified().unwrap_or(now))
                .unwrap_or_default()
                > Duration::from_secs(24 * 60 * 60)
        {
            let quarantine_metadata = entry.path().join("metadata.json");
            let previous: Value = fs::read_to_string(&quarantine_metadata)
                .ok()
                .and_then(|content| serde_json::from_str(&content).ok())
                .unwrap_or_else(|| json!({}));
            events.push(json!({
                "quarantine_deleted_at_utc": timestamp_utc(),
                "reason": previous["reason"].as_str().unwrap_or("unknown"),
                "replacement_run_id": previous["replacement_run_id"].as_str().unwrap_or("unknown"),
            }));
            fs::remove_dir_all(entry.path()).map_err(io_error("delete expired quarantine"))?;
        }
    }
    Ok(events)
}

#[derive(Debug, Clone)]
struct GitIdentity {
    commit_sha: String,
    dirty_tree: bool,
}

fn git_identity() -> GitIdentity {
    let commit_sha = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|value| value.trim().to_owned())
        .filter(|value| value.len() == 40)
        .unwrap_or_else(|| "unknown".to_owned());
    let dirty_tree = Command::new("git")
        .args(["status", "--porcelain=v1"])
        .output()
        .map(|output| !output.stdout.is_empty())
        .unwrap_or(true);
    GitIdentity {
        commit_sha,
        dirty_tree,
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn timestamp_at(time: SystemTime) -> String {
    let seconds = time
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs());
    let days = (seconds / 86_400) as i64;
    let day_seconds = seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        day_seconds / 3_600,
        (day_seconds / 60) % 60,
        day_seconds % 60
    )
}

fn civil_from_days(days_since_epoch: i64) -> (i64, i64, i64) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_part = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_part + 2) / 5 + 1;
    let month = month_part + if month_part < 10 { 3 } else { -9 };
    let year = year + i64::from(month <= 2);
    (year, month, day)
}

fn io_error(action: &'static str) -> impl FnOnce(std::io::Error) -> ArtifactError {
    move |error| ArtifactError(format!("{action}: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensitive_values_fail_closed_without_exposing_the_value() {
        assert_eq!(
            sensitive_reason("token=redacted"),
            Some("credential-like value")
        );
        assert_eq!(
            sensitive_reason("password=redacted"),
            Some("credential-like value")
        );
        assert!(sensitive_reason("ordinary-value").is_none());
    }

    #[test]
    fn repository_relative_validation_rejects_absolute_and_parent_paths() {
        assert!(validate_repo_relative(Path::new("/tmp/result")).is_err());
        assert!(validate_repo_relative(Path::new("../result")).is_err());
        assert!(validate_repo_relative(Path::new("target/result")).is_ok());
    }

    #[test]
    fn quarantine_is_private_and_records_only_sanitized_metadata() {
        let directory = quarantine_raw_body(
            b"token=must-not-be-durable",
            "credential-like value",
            "replacement-run",
        )
        .expect("quarantine should be created");
        let metadata: Value = serde_json::from_str(
            &fs::read_to_string(directory.join("metadata.json")).expect("quarantine metadata"),
        )
        .expect("quarantine metadata is JSON");
        assert_eq!(metadata["artifact_state"], "rejected");
        assert_eq!(metadata["retention_state"], "local-only");
        assert_eq!(metadata["replacement_run_id"], "replacement-run");
        assert_eq!(metadata["reason"], "credential-like value");
        #[cfg(unix)]
        assert_eq!(
            fs::metadata(&directory)
                .expect("quarantine directory metadata")
                .permissions()
                .mode()
                & 0o777,
            0o700
        );
        fs::remove_dir_all(directory).expect("test quarantine cleanup");
    }
}
