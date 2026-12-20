//! #121 benchmark-only cross-repository SerDe runner boundary.

pub mod adapter;
pub mod artifact;
pub mod contract;
pub mod fixtures;
pub mod measurement;
pub mod output;
#[cfg(feature = "protobuf")]
mod protobuf;

use crate::cross_repo::adapter::ConcreteAdapter;
use crate::cross_repo::artifact::{
    ArtifactSummary, cleanup_quarantine, validate_repo_relative, write_batch, write_rejected_batch,
};
use crate::cross_repo::contract::load_contract;
use crate::cross_repo::measurement::{
    MAPPING_ROWS_PER_REPETITION, REPETITION_COUNT, ResultRow, measure_repetition,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::Write as _;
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
    let batch_dir = batch_staging_dir(output_dir, &comparison_batch_id);
    let worker_dir = worker_staging_dir(output_dir, &comparison_batch_id);
    let result: Result<ArtifactSummary, Box<dyn Error>> = (|| {
        if let Some(parent) = batch_dir.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::create_dir(&batch_dir)?;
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
            &batch_dir,
            output_dir,
            &contract,
            &adapter,
            &comparison_batch_id,
            &rows_by_repetition,
            &quarantine_events,
        )
        .map_err(|error| -> Box<dyn Error> { Box::new(error) })?;
        promote_batch_staging(&batch_dir, output_dir)?;
        Ok(summary)
    })();
    let summary = match result {
        Ok(summary) => summary,
        Err(error) => {
            if worker_dir.exists() {
                let _ = fs::remove_dir_all(&worker_dir);
            }
            if batch_dir.exists() {
                let _ = fs::remove_dir_all(&batch_dir);
            }
            let rejection = write_rejected_batch(
                output_dir,
                &contract,
                &adapter,
                &comparison_batch_id,
                &error.to_string(),
            );
            return match rejection {
                Ok(path) => {
                    Err(format!("{error}; rejected artifact written to {}", path.display()).into())
                }
                Err(rejection_error) => Err(format!(
                    "{error}; rejected artifact write failed: {rejection_error}"
                )
                .into()),
            };
        }
    };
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
    validate_repo_relative(output_dir)?;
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
    let mut hash = String::with_capacity(digest.len() * 2);
    for byte in digest.iter() {
        write!(&mut hash, "{byte:02x}").expect("writing to String cannot fail");
    }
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

fn batch_staging_dir(output_dir: &Path, comparison_batch_id: &str) -> std::path::PathBuf {
    let parent = output_dir.parent().unwrap_or_else(|| Path::new("."));
    let name = output_dir
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("contract-smoke");
    parent.join(format!(".{name}.staging-{comparison_batch_id}"))
}

fn promote_batch_staging(staging_dir: &Path, output_dir: &Path) -> Result<(), Box<dyn Error>> {
    validate_repo_relative(staging_dir)?;
    validate_repo_relative(output_dir)?;
    if output_dir.exists() {
        if output_dir.read_dir()?.next().is_some() {
            return Err(format!(
                "output directory changed while batch was running: {}",
                output_dir.display()
            )
            .into());
        }
        fs::remove_dir(output_dir)?;
    }
    fs::rename(staging_dir, output_dir)?;
    Ok(())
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
    if selection.contains("PostcardSerializer") {
        "PostcardSerializer"
    } else if selection.contains("JsonSerializer") {
        "JsonSerializer"
    } else if selection.contains("ProtobufSerializer") {
        "ProtobufSerializer+prost::Message"
    } else if selection.contains("AvroSerializer") {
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
    let mut value = String::with_capacity(digest.len() * 2);
    for byte in digest.iter() {
        write!(&mut value, "{byte:02x}").expect("writing to String cannot fail");
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_promotion_replaces_only_an_empty_target() {
        let root = Path::new("target").join(format!(
            "issue-121-batch-promotion-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system clock")
                .as_nanos()
        ));
        let output_dir = root.join("output");
        let staging_dir = batch_staging_dir(&output_dir, "test-batch");
        fs::create_dir_all(&output_dir).expect("empty output target");
        fs::create_dir_all(&staging_dir).expect("batch staging directory");
        fs::write(staging_dir.join("COMPLETED.json"), b"accepted").expect("staging marker");

        promote_batch_staging(&staging_dir, &output_dir).expect("promote complete staging");

        assert_eq!(
            fs::read(output_dir.join("COMPLETED.json")).expect("promoted marker"),
            b"accepted"
        );
        assert!(!staging_dir.exists(), "staging directory must be consumed");
        fs::remove_dir_all(root).expect("promotion test cleanup");
    }
}
