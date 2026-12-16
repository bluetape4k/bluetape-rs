use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use fory_evaluation::{
    ArtifactPaths, BudgetObservation, EvaluationMode, EvaluationSummary, FORY_IDL_DEFERRED_REASON,
    FixtureCatalog, FixtureDirection, MatrixRow, ProbeStatus, ResourceBudget, RunMetadata,
    native_fory, probe_status, render_evaluation_manifest, render_evaluation_raw,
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
    let metadata = RunMetadata::from_catalog(&catalog);
    let paths =
        ArtifactPaths::for_version(&output_root, &version).map_err(|error| error.to_string())?;
    let native_status = probe_status(EvaluationMode::NativeRust);
    let xlang_status = probe_status(EvaluationMode::XlangObject);
    let idl_status = probe_status(EvaluationMode::ForyIdl);
    if idl_status != ProbeStatus::Deferred {
        return Err("Fory IDL probe did not remain deferred".to_owned());
    }
    if native_status != ProbeStatus::Pass || xlang_status != ProbeStatus::Pass {
        return Err("native/xlang probe did not pass".to_owned());
    }

    let budget = ResourceBudget::default();
    let generation_started = Instant::now();
    let mut rows = Vec::with_capacity(catalog.fixtures().len() * 4);
    let mut samples = Vec::with_capacity(MEASURED_SAMPLES as usize * 2);
    let source_bytes = catalog
        .fixtures()
        .iter()
        .map(|fixture| fixture.canonical_payload.len() as u64)
        .sum::<u64>();
    for mode in [EvaluationMode::NativeRust, EvaluationMode::XlangObject] {
        let probe = match mode {
            EvaluationMode::NativeRust => native_fory().map_err(|error| error.to_string())?,
            EvaluationMode::XlangObject => xlang_fory().map_err(|error| error.to_string())?,
            EvaluationMode::ForyIdl => unreachable!("IDL is intentionally deferred"),
        };
        for _ in 0..WARMUP_ITERATIONS {
            probe
                .encoded_payload_sizes()
                .map_err(|error| error.to_string())?;
        }
        let mut last_sizes = None;
        for _ in 0..MEASURED_SAMPLES {
            let sample_started = Instant::now();
            let sizes = probe
                .encoded_payload_sizes()
                .map_err(|error| error.to_string())?;
            probe.roundtrip().map_err(|error| error.to_string())?;
            let elapsed = sample_started.elapsed();
            budget
                .validate(BudgetObservation {
                    input_bytes: source_bytes,
                    decoded_bytes: source_bytes,
                    runner_output_bytes: sizes.iter().sum(),
                    wall_time: elapsed,
                    generation_wall_time: generation_started.elapsed(),
                    runner_parallelism: 1,
                    ..BudgetObservation::default()
                })
                .map_err(|error| error.to_string())?;
            samples.push((mode, elapsed.as_nanos()));
            last_sizes = Some(sizes);
        }
        let sizes = last_sizes.ok_or("measured sample set is empty")?;
        for (fixture, size) in catalog.fixtures().iter().zip(sizes) {
            for direction in [FixtureDirection::Encode, FixtureDirection::Decode] {
                let mut row = MatrixRow::new(fixture, mode, direction);
                row.encoded_bytes = Some(size);
                rows.push(row);
            }
        }
    }

    fs::create_dir_all(&paths.generation_root).map_err(|_| "cannot create generation root")?;
    if let Some(raw_root) = paths.raw.parent() {
        fs::create_dir_all(raw_root).map_err(|_| "cannot create raw artifact root")?;
    }
    fs::write(&paths.csv, render_matrix_csv(&rows)).map_err(|_| "cannot write matrix csv")?;
    let summary = EvaluationSummary {
        native_status,
        xlang_status,
        idl_status,
        warmup_iterations: WARMUP_ITERATIONS,
        measured_samples: MEASURED_SAMPLES,
        generation_ns: generation_started.elapsed().as_nanos(),
        reason: FORY_IDL_DEFERRED_REASON,
    };
    fs::write(&paths.report, render_evaluation_report(&metadata, &summary))
        .map_err(|_| "cannot write evaluation report")?;
    fs::write(
        &paths.raw,
        render_evaluation_raw(&metadata, &samples, FORY_IDL_DEFERRED_REASON),
    )
    .map_err(|_| "cannot write evaluation raw artifact")?;
    fs::write(
        &paths.manifest,
        render_evaluation_manifest(
            &metadata,
            native_status,
            xlang_status,
            idl_status,
            FORY_IDL_DEFERRED_REASON,
        ),
    )
    .map_err(|_| "cannot write evaluation manifest")?;
    println!(
        "status=BLOCKED native={native_status} xlang={xlang_status} idl={idl_status} report={}",
        paths.report.display()
    );
    Ok(())
}
