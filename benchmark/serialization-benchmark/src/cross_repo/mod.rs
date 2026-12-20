//! #121 benchmark-only cross-repository SerDe runner boundary.

pub mod adapter;
pub mod artifact;
pub mod contract;
pub mod fixtures;
pub mod measurement;
pub mod output;

use crate::cross_repo::adapter::ConcreteAdapter;
use crate::cross_repo::artifact::{cleanup_quarantine, validate_repo_relative, write_batch};
use crate::cross_repo::contract::load_contract;
use crate::cross_repo::measurement::{
    MAPPING_ROWS_PER_REPETITION, REPETITION_COUNT, ResultRow, measure_repetition,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) fn run(output_dir: &Path) -> Result<(), Box<dyn Error>> {
    let quarantine_events = cleanup_quarantine()?;
    validate_repo_relative(output_dir)?;
    if output_dir.exists() && output_dir.read_dir()?.next().is_some() {
        return Err(format!(
            "output directory is not an empty create-new target: {}",
            output_dir.display()
        )
        .into());
    }
    let contract = load_contract()?;
    let adapter = ConcreteAdapter::selected()?;
    let comparison_batch_id = format!(
        "rust-{}-{}",
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos(),
        std::process::id()
    );
    let worker_dir = worker_staging_dir(output_dir, &comparison_batch_id);
    let mut rows_by_repetition = Vec::with_capacity(REPETITION_COUNT);
    for repetition_index in 1..=REPETITION_COUNT {
        run_worker_process(
            adapter.info().mapping_id,
            repetition_index,
            &worker_dir,
            &comparison_batch_id,
        )?;
        rows_by_repetition.push(read_worker_rows(
            &worker_dir,
            adapter.info().adapter_selection,
            &comparison_batch_id,
            repetition_index,
            &contract.manifest_sha256,
        )?);
    }
    fs::remove_dir_all(&worker_dir)?;
    let summary = write_batch(
        output_dir,
        &contract,
        &adapter,
        &comparison_batch_id,
        &rows_by_repetition,
        &quarantine_events,
    )?;
    println!("contract_smoke=pass");
    println!("manifest_sha256={}", summary.manifest_sha256);
    println!("fixture_source_sha256={}", summary.fixture_source_sha256);
    println!("matrix_rows={}", contract.matrix.len());
    println!("mapping_rows_per_repetition={}", summary.result_rows);
    println!("conformance=pass");
    println!("fixtures=9");
    println!("typed_mappings=9");
    println!("logical_equality=pass");
    Ok(())
}

pub(crate) fn run_worker(
    mapping: &str,
    repetition_index: usize,
    output_dir: &Path,
    comparison_batch_id: &str,
) -> Result<(), Box<dyn Error>> {
    let contract = load_contract()?;
    let adapter = ConcreteAdapter::selected()?;
    if adapter.info().mapping_id != mapping {
        return Err(format!(
            "worker mapping {mapping} does not match selected adapter {}",
            adapter.info().mapping_id
        )
        .into());
    }
    if output_dir.is_absolute()
        || output_dir
            .components()
            .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return Err("worker output path must be repository-relative".into());
    }
    fs::create_dir_all(output_dir)?;
    let rows = measure_repetition(
        &contract,
        &adapter,
        comparison_batch_id,
        &format!("{comparison_batch_id}-r{repetition_index}"),
        repetition_index,
        &git_commit(),
        git_dirty(),
    )?;
    let raw = output::render_raw_body(&rows);
    let digest = Sha256::digest(raw.as_bytes());
    let hash = digest
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let path = output_dir.join(format!("worker-repetition-{repetition_index}.jsonl"));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(raw.as_bytes())?;
    file.sync_all()?;
    let summary = serde_json::json!({
        "mapping": mapping,
        "adapter_selection": adapter.info().adapter_selection,
        "comparison_batch_id": comparison_batch_id,
        "repetition_index": repetition_index,
        "result_rows": rows.len(),
        "raw_sha256": hash,
        "manifest_sha256": contract.manifest_sha256,
        "fixture_source_sha256": contract.fixture_source_sha256,
    });
    let summary_path = output_dir.join(format!("worker-summary-{repetition_index}.json"));
    let mut summary_file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(summary_path)?;
    summary_file.write_all(output::render_json(&summary).as_bytes())?;
    summary_file.sync_all()?;
    println!("contract_worker=pass");
    println!("mapping={mapping}");
    println!("repetition_index={repetition_index}");
    Ok(())
}

fn worker_staging_dir(output_dir: &Path, comparison_batch_id: &str) -> std::path::PathBuf {
    let parent = output_dir.parent().unwrap_or_else(|| Path::new("."));
    let name = output_dir
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("contract-smoke");
    parent.join(format!(".{name}.workers-{comparison_batch_id}"))
}

fn run_worker_process(
    mapping: &str,
    repetition_index: usize,
    output_dir: &Path,
    comparison_batch_id: &str,
) -> Result<(), Box<dyn Error>> {
    let executable = std::env::current_exe()?;
    let output = Command::new(executable)
        .args([
            "--contract-worker",
            "--mapping",
            mapping,
            "--repetition-index",
            &repetition_index.to_string(),
            "--output-dir",
        ])
        .arg(output_dir)
        .args(["--comparison-batch-id", comparison_batch_id])
        .output()?;
    if !output.status.success() {
        return Err(format!(
            "contract worker repetition {repetition_index} failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )
        .into());
    }
    if !String::from_utf8_lossy(&output.stdout).contains("contract_worker=pass") {
        return Err(format!(
            "contract worker repetition {repetition_index} omitted its pass marker"
        )
        .into());
    }
    Ok(())
}

fn read_worker_rows(
    worker_dir: &Path,
    adapter_selection: &str,
    comparison_batch_id: &str,
    repetition_index: usize,
    manifest_sha256: &str,
) -> Result<Vec<ResultRow>, Box<dyn Error>> {
    let raw_path = worker_dir.join(format!("worker-repetition-{repetition_index}.jsonl"));
    let raw = fs::read_to_string(&raw_path)?;
    let raw_sha256 = sha256_hex(raw.as_bytes());
    let summary_path = worker_dir.join(format!("worker-summary-{repetition_index}.json"));
    let summary: Value = serde_json::from_str(&fs::read_to_string(summary_path)?)?;
    if summary["comparison_batch_id"] != comparison_batch_id
        || summary["repetition_index"] != repetition_index
        || summary["result_rows"] != MAPPING_ROWS_PER_REPETITION
        || summary["adapter_selection"] != adapter_selection
        || summary["raw_sha256"] != raw_sha256
    {
        return Err(format!(
            "worker repetition {repetition_index} summary does not match the parent contract"
        )
        .into());
    }

    let expected_run_id = format!("{comparison_batch_id}-r{repetition_index}");
    let expected_adapter = adapter_selection_to_matrix_label(adapter_selection);
    let mut rows = Vec::with_capacity(MAPPING_ROWS_PER_REPETITION);
    for (line_number, line) in raw.lines().enumerate() {
        let value: Value = serde_json::from_str(line).map_err(|error| {
            format!(
                "worker raw row {} is invalid JSON: {error}",
                line_number + 1
            )
        })?;
        let object = value
            .as_object()
            .ok_or_else(|| format!("worker raw row {} is not a JSON object", line_number + 1))?;
        let fields = object
            .iter()
            .map(|(key, value)| {
                value
                    .as_str()
                    .map(|value| (key.clone(), value.to_owned()))
                    .ok_or_else(|| format!("worker raw field {key} is not a JSON string"))
            })
            .collect::<Result<BTreeMap<_, _>, _>>()?;
        let row = ResultRow::from_raw_fields(fields)?;
        if row.field("comparison_batch_id") != comparison_batch_id
            || row.field("run_id") != expected_run_id
            || row.field("repetition_index") != repetition_index.to_string()
            || row.field("manifest_sha256") != manifest_sha256
            || row.field("adapter") != expected_adapter
        {
            return Err(format!(
                "worker repetition {repetition_index} row {} violates the batch identity",
                line_number + 1
            )
            .into());
        }
        rows.push(row);
    }
    if rows.len() != MAPPING_ROWS_PER_REPETITION {
        return Err(format!(
            "worker repetition {repetition_index} returned {}, expected {MAPPING_ROWS_PER_REPETITION}",
            rows.len()
        )
        .into());
    }
    Ok(rows)
}

fn adapter_selection_to_matrix_label(selection: &str) -> &str {
    if selection.ends_with("PostcardSerializer") {
        "PostcardSerializer"
    } else if selection.ends_with("JsonSerializer") {
        "JsonSerializer"
    } else if selection.ends_with("ProtobufSerializer<prost>") {
        "ProtobufSerializer"
    } else if selection.ends_with("AvroSerializer<apache_avro>") {
        "AvroSerializer"
    } else {
        "unavailable"
    }
}

fn git_commit() -> String {
    Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|value| value.trim().to_owned())
        .filter(|value| value.len() == 40)
        .unwrap_or_else(|| "unknown".to_owned())
}

fn git_dirty() -> bool {
    Command::new("git")
        .args(["status", "--porcelain=v1"])
        .output()
        .map(|output| !output.stdout.is_empty())
        .unwrap_or(true)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}
