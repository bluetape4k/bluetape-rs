use std::fs;
use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

use fory_evaluation::{
    ArtifactPaths, BudgetObservation, CrossLanguageMatrix, EvaluationMode, EvaluationSummary,
    FORY_IDL_DEFERRED_REASON, FixtureCatalog, FixtureDirection, MatrixArtifactPaths, MatrixRow,
    MeasurementSample, ProbeStatus, ResourceBudget, RunMetadata, decode_budget_status, native_fory,
    nearest_rank, probe_status, render_blocked_csv, render_blocked_manifest, render_blocked_raw,
    render_blocked_report, render_evaluation_manifest, render_evaluation_raw,
    render_evaluation_report, render_matrix_csv, validate_canonical_shape, xlang_fory,
};

const WARMUP_ITERATIONS: u32 = 10;
const MEASURED_SAMPLES: u32 = 30;

fn main() {
    let result = match std::env::args().nth(1).as_deref() {
        Some("run") => run_evaluation_artifact(std::env::args().skip(2)),
        _ => {
            println!("fory-evaluation {}", fory_evaluation::FORY_VERSION);
            Ok(())
        }
    };
    if let Err(error) = result {
        eprintln!("fory-evaluation: {error}");
        std::process::exit(2);
    }
}

fn run_evaluation_artifact(mut args: impl Iterator<Item = String>) -> Result<(), String> {
    let mut output_root = None;
    let mut version = fory_evaluation::FORY_VERSION.to_owned();
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--output" => {
                output_root = Some(PathBuf::from(
                    args.next().ok_or("--output requires a path")?,
                ));
            }
            "--version" => {
                version = args.next().ok_or("--version requires a value")?;
            }
            _ => return Err(format!("unknown argument: {argument}")),
        }
    }
    let output_root = output_root.ok_or("run requires --output <directory>")?;
    let catalog = FixtureCatalog::load().map_err(|error| error.to_string())?;
    validate_canonical_shape(&catalog).map_err(|error| error.to_string())?;
    let metadata = RunMetadata::from_catalog(&catalog).map_err(|error| error.to_string())?;
    let paths =
        ArtifactPaths::for_version(&output_root, &version).map_err(|error| error.to_string())?;
    let matrix_paths = MatrixArtifactPaths::for_version(&output_root, &version)
        .map_err(|error| error.to_string())?;
    let matrix = CrossLanguageMatrix::blocked_with_metadata(&catalog, &metadata)
        .map_err(|error| error.to_string())?;
    write_matrix_artifacts(&matrix_paths, &matrix).map_err(|error| error.to_string())?;
    let generated = (|| -> Result<_, String> {
        let native_probe_status = probe_status(EvaluationMode::NativeRust);
        let xlang_probe_status = probe_status(EvaluationMode::XlangObject);
        let idl_status = probe_status(EvaluationMode::ForyIdl);
        if idl_status != ProbeStatus::Deferred {
            return Err("Fory IDL probe did not remain deferred".to_owned());
        }
        if native_probe_status != ProbeStatus::Pass || xlang_probe_status != ProbeStatus::Pass {
            return Err("native/xlang probe did not pass".to_owned());
        }
        let budget_status = decode_budget_status();
        let native_status = if budget_status == ProbeStatus::Pass {
            native_probe_status
        } else {
            budget_status
        };
        let xlang_status = if budget_status == ProbeStatus::Pass {
            xlang_probe_status
        } else {
            budget_status
        };

        let budget = ResourceBudget::default();
        let generation_started = Instant::now();
        let mut rows = Vec::with_capacity(catalog.fixtures().len() * 4);
        let mut samples =
            Vec::with_capacity(MEASURED_SAMPLES as usize * catalog.fixtures().len() * 4);
        for mode in [EvaluationMode::NativeRust, EvaluationMode::XlangObject] {
            let setup_started = Instant::now();
            let probe = match mode {
                EvaluationMode::NativeRust => native_fory().map_err(|error| error.to_string())?,
                EvaluationMode::XlangObject => xlang_fory().map_err(|error| error.to_string())?,
                EvaluationMode::ForyIdl => unreachable!("IDL is intentionally deferred"),
            };
            let setup_ns = setup_started.elapsed().as_nanos();
            probe.roundtrip().map_err(|error| error.to_string())?;
            for fixture in catalog.fixtures() {
                let payload = probe
                    .encode_fixture(&fixture.id)
                    .map_err(|error| error.to_string())?;
                let encoded_bytes = payload.len() as u64;
                for direction in [FixtureDirection::Encode, FixtureDirection::Decode] {
                    if direction == FixtureDirection::Decode {
                        budget
                            .validate_input_bytes(encoded_bytes)
                            .map_err(|error| error.to_string())?;
                    }
                    for _ in 0..WARMUP_ITERATIONS {
                        measure_direction(
                            &probe,
                            &fixture.id,
                            direction,
                            &payload,
                            fixture.iterations,
                            &budget,
                        )?;
                    }
                    for sample_index in 0..MEASURED_SAMPLES {
                        let total_ns = measure_direction(
                            &probe,
                            &fixture.id,
                            direction,
                            &payload,
                            fixture.iterations,
                            &budget,
                        )?;
                        budget
                            .validate_observed(BudgetObservation {
                                input_bytes: if direction == FixtureDirection::Decode {
                                    encoded_bytes
                                } else {
                                    0
                                },
                                runner_output_bytes: encoded_bytes,
                                wall_time: std::time::Duration::from_nanos(
                                    total_ns.min(u64::MAX as u128) as u64,
                                ),
                                generation_wall_time: generation_started.elapsed(),
                                runner_parallelism: 1,
                                ..BudgetObservation::default()
                            })
                            .map_err(|error| error.to_string())?;
                        samples.push(MeasurementSample {
                            mode,
                            fixture_id: fixture.id.clone(),
                            direction,
                            encoded_bytes,
                            iterations: fixture.iterations,
                            sample_index,
                            total_ns,
                            setup_ns,
                        });
                    }
                    let row_samples = samples
                        .iter()
                        .filter(|sample| {
                            sample.mode == mode
                                && sample.fixture_id == fixture.id
                                && sample.direction == direction
                        })
                        .collect::<Vec<_>>();
                    let total_ns =
                        nearest_rank(row_samples.iter().map(|sample| sample.total_ns), 50)
                            .ok_or("measured sample set is empty")?;
                    let mut row = MatrixRow::new(fixture, mode, direction);
                    row.encoded_bytes = Some(encoded_bytes);
                    row.total_ns = Some(total_ns);
                    row.setup_ns = Some(setup_ns);
                    row.timing_provenance = format!(
                        "rust-instant-loop;warmup={WARMUP_ITERATIONS};samples={MEASURED_SAMPLES}"
                    );
                    rows.push(row);
                }
            }
        }

        let summary = EvaluationSummary {
            native_status,
            xlang_status,
            idl_status,
            budget_status,
            warmup_iterations: WARMUP_ITERATIONS,
            measured_samples: MEASURED_SAMPLES,
            generation_ns: generation_started.elapsed().as_nanos(),
            reason: FORY_IDL_DEFERRED_REASON,
        };
        let csv = render_matrix_csv(&rows);
        let report = render_evaluation_report(&metadata, &summary);
        let raw = render_evaluation_raw(&metadata, &samples, FORY_IDL_DEFERRED_REASON);
        let manifest = render_evaluation_manifest(&metadata, &summary);
        let artifact_bytes = [csv.len(), report.len(), raw.len(), manifest.len()]
            .into_iter()
            .map(|size| size as u64)
            .sum::<u64>();
        budget
            .validate_observed(BudgetObservation {
                runner_output_bytes: csv
                    .len()
                    .max(report.len())
                    .max(raw.len())
                    .max(manifest.len()) as u64,
                temp_bytes: artifact_bytes,
                generation_wall_time: generation_started.elapsed(),
                runner_parallelism: 1,
                ..BudgetObservation::default()
            })
            .map_err(|error| error.to_string())?;
        Ok((
            csv,
            report,
            raw,
            manifest,
            native_status,
            xlang_status,
            idl_status,
            budget_status,
        ))
    })();
    let (csv, report, raw, manifest, native_status, xlang_status, idl_status, budget_status) =
        match generated {
            Ok(artifacts) => artifacts,
            Err(error) => {
                write_blocked_artifacts(&paths, &metadata, &error)
                    .map_err(|artifact_error| format!("{error}; {artifact_error}"))?;
                return Err(error);
            }
        };

    fs::create_dir_all(&paths.generation_root).map_err(|_| "cannot create generation root")?;
    if let Some(raw_root) = paths.raw.parent() {
        fs::create_dir_all(raw_root).map_err(|_| "cannot create raw artifact root")?;
    }
    fs::write(&paths.csv, csv).map_err(|_| "cannot write matrix csv")?;
    fs::write(&paths.report, report).map_err(|_| "cannot write evaluation report")?;
    fs::write(&paths.raw, raw).map_err(|_| "cannot write evaluation raw artifact")?;
    fs::write(&paths.manifest, manifest).map_err(|_| "cannot write evaluation manifest")?;
    println!(
        "status=BLOCKED native={native_status} xlang={xlang_status} idl={idl_status} budget={budget_status} report={} matrix_report={}",
        paths.report.display(),
        matrix_paths.report.display()
    );
    Ok(())
}

fn write_matrix_artifacts(
    paths: &MatrixArtifactPaths,
    matrix: &CrossLanguageMatrix,
) -> Result<(), &'static str> {
    fs::create_dir_all(&paths.generation_root)
        .map_err(|_| "cannot create matrix generation root")?;
    if let Some(raw_root) = paths.raw.parent() {
        fs::create_dir_all(raw_root).map_err(|_| "cannot create matrix raw root")?;
    }
    if let Some(evidence_root) = paths.evidence.parent() {
        fs::create_dir_all(evidence_root).map_err(|_| "cannot create evidence root")?;
    }
    let xlang_csv = matrix.render_mode_csv(fory_evaluation::MatrixMode::XlangObject);
    let idl_csv = matrix.render_mode_csv(fory_evaluation::MatrixMode::ForyIdl);
    fs::write(&paths.xlang_csv, xlang_csv).map_err(|_| "cannot write xlang matrix")?;
    fs::write(&paths.idl_csv, idl_csv).map_err(|_| "cannot write IDL matrix")?;
    fs::write(&paths.report, matrix.render_report()).map_err(|_| "cannot write matrix report")?;
    fs::write(
        &paths.manifest,
        matrix
            .render_manifest()
            .map_err(|_| "cannot render matrix manifest")?,
    )
    .map_err(|_| "cannot write matrix manifest")?;
    fs::write(
        &paths.evidence,
        matrix
            .render_evidence_json()
            .map_err(|_| "cannot render evidence document")?,
    )
    .map_err(|_| "cannot write evidence document")?;
    let raw = format!(
        "status=BLOCKED\nrepository_commit={}\nfixture_manifest_version={}\nfixture_manifest_digest={}\nrustc={}\ncargo={}\nplatform={}\ncpu_model={}\ntimestamp_unix={}\ncommand={}\ninventory_sha256={}\nrunner_manifest_sha256={}\ngenerated_output_manifest_sha256={}\ngenerated_output_sha256={}\nexpected_rows={}\nobserved_rows={}\nxlang_rows={}\nidl_rows={}\nidl_compiler={}\n",
        matrix.provenance.repository_commit,
        matrix.provenance.fixture_manifest_version,
        matrix.provenance.fixture_manifest_digest,
        matrix.provenance.rustc.replace('\n', " | "),
        matrix.provenance.cargo,
        matrix.provenance.platform,
        matrix.provenance.cpu_model,
        matrix.provenance.timestamp_unix,
        matrix.provenance.command,
        matrix.provenance.inventory_sha256,
        matrix.provenance.runner_manifest_sha256,
        matrix.provenance.generated_output_manifest_sha256,
        matrix.provenance.generated_output_sha256,
        matrix.rows.len(),
        matrix.rows.len(),
        matrix
            .rows
            .iter()
            .filter(|row| row.mode == fory_evaluation::MatrixMode::XlangObject)
            .count(),
        matrix
            .rows
            .iter()
            .filter(|row| row.mode == fory_evaluation::MatrixMode::ForyIdl)
            .count(),
        matrix.idl_compiler.blocker_code
    );
    fs::write(&paths.raw, raw).map_err(|_| "cannot write matrix raw artifact")?;
    Ok(())
}

fn write_blocked_artifacts(
    paths: &ArtifactPaths,
    metadata: &RunMetadata,
    reason: &str,
) -> Result<(), String> {
    fs::create_dir_all(&paths.generation_root).map_err(|_| "cannot create generation root")?;
    if let Some(raw_root) = paths.raw.parent() {
        fs::create_dir_all(raw_root).map_err(|_| "cannot create raw artifact root")?;
    }
    fs::write(&paths.csv, render_blocked_csv(reason))
        .map_err(|_| "cannot write blocked matrix csv")?;
    fs::write(&paths.report, render_blocked_report(metadata, reason))
        .map_err(|_| "cannot write blocked evaluation report")?;
    fs::write(&paths.raw, render_blocked_raw(metadata, reason))
        .map_err(|_| "cannot write blocked evaluation raw artifact")?;
    fs::write(&paths.manifest, render_blocked_manifest(metadata, reason))
        .map_err(|_| "cannot write blocked evaluation manifest")?;
    Ok(())
}

fn measure_direction(
    probe: &fory_evaluation::ForyProbe,
    fixture_id: &str,
    direction: FixtureDirection,
    payload: &[u8],
    iterations: u32,
    budget: &ResourceBudget,
) -> Result<u128, String> {
    let started = Instant::now();
    let mut sink = 0usize;
    for _ in 0..iterations {
        match direction {
            FixtureDirection::Encode => {
                let encoded = probe
                    .encode_fixture(fixture_id)
                    .map_err(|error| error.to_string())?;
                sink = sink.wrapping_add(black_box(encoded).len());
            }
            FixtureDirection::Decode => {
                probe
                    .decode_fixture_payload_with_budget(fixture_id, payload, budget)
                    .map_err(|error| error.to_string())?;
                sink = sink.wrapping_add(black_box(payload.len()));
            }
        }
    }
    black_box(sink);
    Ok(started.elapsed().as_nanos())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runner_failure_materializes_all_blocked_artifacts() {
        let root = std::env::temp_dir().join(format!(
            "fory-evaluation-blocked-writer-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let catalog = FixtureCatalog::load().expect("checked-in catalog should load");
        let metadata = RunMetadata::from_catalog(&catalog).expect("provenance should be available");
        let paths = ArtifactPaths::for_version(&root, "0.5.4").expect("version is valid");

        write_blocked_artifacts(&paths, &metadata, "synthetic probe failure")
            .expect("runner failure should materialize blocked artifacts");

        for path in [&paths.csv, &paths.report, &paths.raw, &paths.manifest] {
            assert!(
                path.is_file(),
                "missing blocked artifact: {}",
                path.display()
            );
        }
        assert!(
            fs::read_to_string(&paths.csv)
                .expect("blocked csv should be readable")
                .contains("BLOCKED,synthetic probe failure")
        );
        assert!(
            fs::read_to_string(&paths.report)
                .expect("blocked report should be readable")
                .contains("status: BLOCKED")
        );
        assert!(
            fs::read_to_string(&paths.raw)
                .expect("blocked raw should be readable")
                .contains("status=BLOCKED")
        );
        assert!(
            fs::read_to_string(&paths.manifest)
                .expect("blocked manifest should be readable")
                .contains("\"status\": \"BLOCKED\"")
        );

        fs::remove_dir_all(root).expect("temporary blocked artifacts should be cleaned");
    }
}
