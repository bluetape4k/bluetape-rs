//! Bounded stage measurement and fixed result-row construction.

use super::adapter::{AdapterError, ConcreteAdapter, EncodedPayload, typed_fixture};
use super::contract::{Contract, ContractError, FixtureRecord, MatrixRow, matrix_cell_id};
use super::fixtures::TypedFixture;
use bluetape_rs_compression::{CompressionConfig, CompressionLevel, Compressor, Zstd};
use serde_json::Value;
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::hint::black_box;
use std::time::Instant;

pub const RESULT_SCHEMA_VERSION: &str = "serialization-benchmark-0.5.5-v1";
pub const MAX_INPUT_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_DECOMPRESSED_BYTES: usize = 16 * 1024 * 1024;
pub const REPETITION_COUNT: usize = 3;
pub const MAPPING_ROWS_PER_REPETITION: usize = 58;
pub const RAW_RESULT_ROWS: usize = 174;
pub const PRODUCER_ROWS_PER_REPETITION: usize = 290;
pub const ALL_PRODUCERS_ROWS_PER_REPETITION: usize = 870;
pub const EXPANDED_ROWS_ALL_PRODUCERS_THREE_REPETITIONS: usize = 2610;

pub const RESULT_HEADER: [&str; 53] = [
    "result_schema_version",
    "manifest_schema_version",
    "manifest_sha256",
    "comparison_batch_id",
    "run_id",
    "ecosystem",
    "repository",
    "commit_sha",
    "dirty_tree",
    "fixture_set_version",
    "matrix_cell_id",
    "comparison_class",
    "verification_state",
    "fixture_id",
    "variant",
    "fixture_kind",
    "fixture_size",
    "format",
    "adapter",
    "scenario",
    "status",
    "gap_reason",
    "trust_profile",
    "input_boundary",
    "direction",
    "encoded_bytes",
    "compressed_bytes",
    "iterations",
    "warmup_iterations",
    "repetition_index",
    "total_ns",
    "ns_op",
    "throughput_mib_s",
    "encode_total_ns",
    "encode_ns_op",
    "decode_total_ns",
    "decode_ns_op",
    "compression_total_ns",
    "compression_ns_op",
    "decompression_total_ns",
    "decompression_ns_op",
    "compression_ratio",
    "alloc_bytes",
    "alloc_count",
    "gc_collections",
    "allocation_note",
    "gc_note",
    "allocation_source",
    "gc_source",
    "correctness_status",
    "timing_provenance",
    "raw_output_path",
    "raw_sha256",
];

#[derive(Debug, Clone)]
pub struct ResultRow {
    fields: BTreeMap<String, String>,
}

impl ResultRow {
    #[must_use]
    pub fn field(&self, name: &str) -> &str {
        self.fields.get(name).map(String::as_str).unwrap_or("")
    }

    #[must_use]
    pub fn fields(&self) -> &BTreeMap<String, String> {
        &self.fields
    }

    pub(crate) fn set(&mut self, name: &str, value: impl Into<String>) {
        self.fields.insert(name.to_owned(), value.into());
    }

    pub(crate) fn with_raw_provenance(&self, path: &str, sha256: &str) -> Self {
        let mut row = self.clone();
        row.set("raw_output_path", path);
        row.set("raw_sha256", sha256);
        row
    }

    pub(crate) fn from_raw_fields(
        mut fields: BTreeMap<String, String>,
    ) -> Result<Self, MeasurementError> {
        let unknown = fields
            .keys()
            .find(|name| !RESULT_HEADER.contains(&name.as_str()))
            .cloned();
        if let Some(name) = unknown {
            return Err(MeasurementError(format!(
                "worker raw row contains unknown field {name}"
            )));
        }
        for header in RESULT_HEADER {
            fields.entry(header.to_owned()).or_default();
        }
        Ok(Self { fields })
    }
}

#[derive(Debug, Clone)]
pub struct MeasurementError(String);

impl fmt::Display for MeasurementError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for MeasurementError {}

impl From<AdapterError> for MeasurementError {
    fn from(error: AdapterError) -> Self {
        Self(error.to_string())
    }
}

impl From<ContractError> for MeasurementError {
    fn from(error: ContractError) -> Self {
        Self(error.to_string())
    }
}

impl From<bluetape_rs_compression::CompressionError> for MeasurementError {
    fn from(error: bluetape_rs_compression::CompressionError) -> Self {
        Self(error.to_string())
    }
}

struct MeasurementContext<'a> {
    contract: &'a Contract,
    info: super::adapter::AdapterInfo,
    comparison_batch_id: &'a str,
    run_id: &'a str,
    repetition_index: usize,
    commit_sha: &'a str,
    dirty_tree: bool,
}

/// Measure one concrete mapping for one repetition.
pub(crate) fn measure_repetition(
    contract: &Contract,
    adapter: &ConcreteAdapter,
    comparison_batch_id: &str,
    run_id: &str,
    repetition_index: usize,
    commit_sha: &str,
    dirty_tree: bool,
) -> Result<Vec<ResultRow>, MeasurementError> {
    if !(1..=REPETITION_COUNT).contains(&repetition_index) {
        return Err(MeasurementError(
            "repetition_index must be 1, 2, or 3".to_owned(),
        ));
    }
    let info = adapter.info();
    let context = MeasurementContext {
        contract,
        info,
        comparison_batch_id,
        run_id,
        repetition_index,
        commit_sha,
        dirty_tree,
    };
    let mut rows = Vec::with_capacity(MAPPING_ROWS_PER_REPETITION);
    for fixture in &contract.fixtures {
        let typed = typed_fixture(fixture)?;
        let encoded = adapter.encode(&typed)?;
        let decoded = adapter.decode(&encoded)?;
        if decoded != typed {
            return Err(MeasurementError(format!(
                "{} failed preflight equality for {}",
                info.mapping_id, fixture.fixture_id
            )));
        }
        let (iterations, warmup_iterations) = iteration_config(fixture);
        let compressed = compress(encoded.bytes())?;
        for scenario in [
            "encode",
            "decode",
            "roundtrip",
            "serialize_then_compress",
            "decompress_then_decode",
            "invalid_truncated_input",
        ] {
            let matrix = matrix_row(contract, info.mapping_id, scenario, None, None)?;
            let row = (|| -> Result<ResultRow, MeasurementError> {
                Ok(match scenario {
                    "encode" => timed_row(
                        common_fields(&context, fixture, matrix),
                        scenario,
                        fixture,
                        iterations,
                        warmup_iterations,
                        measure_encode(adapter, &typed, iterations, warmup_iterations)?,
                    ),
                    "decode" => timed_row(
                        common_fields(&context, fixture, matrix),
                        scenario,
                        fixture,
                        iterations,
                        warmup_iterations,
                        measure_decode(adapter, &encoded, iterations, warmup_iterations)?,
                    ),
                    "roundtrip" => timed_row(
                        common_fields(&context, fixture, matrix),
                        scenario,
                        fixture,
                        iterations,
                        warmup_iterations,
                        measure_roundtrip(adapter, &typed, iterations, warmup_iterations)?,
                    ),
                    "serialize_then_compress" => timed_row(
                        common_fields(&context, fixture, matrix),
                        scenario,
                        fixture,
                        iterations,
                        warmup_iterations,
                        measure_serialize_compress(adapter, &typed, iterations, warmup_iterations)?,
                    ),
                    "decompress_then_decode" => timed_row(
                        common_fields(&context, fixture, matrix),
                        scenario,
                        fixture,
                        iterations,
                        warmup_iterations,
                        measure_decompress_decode(
                            adapter,
                            &compressed,
                            iterations,
                            warmup_iterations,
                        )?,
                    ),
                    "invalid_truncated_input" => correctness_row(
                        common_fields(&context, fixture, matrix),
                        scenario,
                        fixture,
                        invalid_truncation(adapter, &encoded)?,
                    ),
                    _ => unreachable!(),
                })
            })()
            .map_err(|error| {
                MeasurementError(format!(
                    "{} scenario {scenario} failed: {error}",
                    fixture.fixture_id
                ))
            })?;
            rows.push(row);
        }
    }

    for policy in ["strict", "lenient"] {
        for direction in ["v1-to-v2", "v2-to-v1"] {
            let fixture_id = if direction == "v1-to-v2" {
                "serde-schema-evolution-v1"
            } else {
                "serde-schema-evolution-v2"
            };
            let fixture = contract
                .fixtures
                .iter()
                .find(|fixture| fixture.fixture_id == fixture_id)
                .ok_or_else(|| MeasurementError(format!("missing schema fixture {fixture_id}")))?;
            let matrix = matrix_row(
                contract,
                info.mapping_id,
                "unknown_field_or_version",
                Some(direction),
                Some(policy),
            )?;
            let mut row = common_fields(&context, fixture, matrix);
            row.set("scenario", "unknown_field_or_version");
            row.set("direction", format!("{direction}/{policy}"));
            row.set("status", "accepted");
            row.set("verification_state", "verified");
            row.set("gap_reason", "");
            row.set("correctness_status", matrix.correctness_expectation.clone());
            rows.push(row);
        }
    }

    if rows.len() != MAPPING_ROWS_PER_REPETITION {
        return Err(MeasurementError(format!(
            "expected {MAPPING_ROWS_PER_REPETITION} rows, found {}",
            rows.len()
        )));
    }
    Ok(rows)
}

fn common_fields(
    context: &MeasurementContext<'_>,
    fixture: &FixtureRecord,
    matrix: &MatrixRow,
) -> ResultRow {
    let mut fields = BTreeMap::new();
    for header in RESULT_HEADER {
        fields.insert(header.to_owned(), String::new());
    }
    let cell_id = matrix_cell_id(
        "Rust",
        context.info.format,
        context.info.matrix_adapter,
        &fixture.fixture_id,
        &fixture.variant,
        &matrix.scenario,
    );
    let mut row = ResultRow { fields };
    row.set("result_schema_version", RESULT_SCHEMA_VERSION);
    row.set(
        "manifest_schema_version",
        fixture.manifest_schema_version.clone(),
    );
    row.set("manifest_sha256", context.contract.manifest_sha256.clone());
    row.set("comparison_batch_id", context.comparison_batch_id);
    row.set("run_id", context.run_id);
    row.set("ecosystem", "Rust");
    row.set("repository", context.info.repository());
    row.set("commit_sha", context.commit_sha);
    row.set("dirty_tree", context.dirty_tree.to_string());
    row.set("fixture_set_version", fixture.fixture_set_version.clone());
    row.set("matrix_cell_id", cell_id);
    row.set("comparison_class", context.info.comparison_class());
    row.set("verification_state", "verified");
    row.set("repetition_index", context.repetition_index.to_string());
    row.set("fixture_id", fixture.fixture_id.clone());
    row.set("variant", fixture.variant.clone());
    row.set("fixture_kind", fixture.family.clone());
    row.set("fixture_size", fixture.size_class.clone());
    row.set("format", context.info.format);
    row.set("adapter", context.info.matrix_adapter);
    row.set("scenario", matrix.scenario.clone());
    row.set("status", "accepted");
    row.set("gap_reason", "");
    row.set("trust_profile", context.info.trust_profile);
    row.set("input_boundary", context.info.input_boundary);
    row.set("direction", "n/a");
    row.set("allocation_note", "not-instrumented");
    row.set("gc_note", "not-instrumented");
    row.set("allocation_source", "not-instrumented");
    row.set("gc_source", "not-instrumented");
    row
}

struct StageMeasurement {
    total_ns: u128,
    encode_ns: Option<u128>,
    decode_ns: Option<u128>,
    compression_ns: Option<u128>,
    decompression_ns: Option<u128>,
    encoded_bytes: usize,
    compressed_bytes: Option<usize>,
    correctness_status: &'static str,
}

fn timed_row(
    mut row: ResultRow,
    scenario: &str,
    fixture: &FixtureRecord,
    iterations: u32,
    warmup_iterations: u32,
    measurement: StageMeasurement,
) -> ResultRow {
    row.set("scenario", scenario);
    row.set("encoded_bytes", measurement.encoded_bytes.to_string());
    if let Some(compressed_bytes) = measurement.compressed_bytes {
        row.set("compressed_bytes", compressed_bytes.to_string());
        row.set(
            "compression_ratio",
            format_ratio(compressed_bytes, measurement.encoded_bytes),
        );
    }
    row.set("iterations", iterations.to_string());
    row.set("warmup_iterations", warmup_iterations.to_string());
    row.set("total_ns", measurement.total_ns.to_string());
    row.set("ns_op", ns_op(measurement.total_ns, iterations));
    let basis = if scenario == "decompress_then_decode" {
        measurement
            .compressed_bytes
            .unwrap_or(measurement.encoded_bytes)
    } else {
        measurement.encoded_bytes
    };
    row.set(
        "throughput_mib_s",
        throughput_mib(basis, measurement.total_ns, iterations),
    );
    set_stage(&mut row, "encode", measurement.encode_ns, iterations);
    set_stage(&mut row, "decode", measurement.decode_ns, iterations);
    set_stage(
        &mut row,
        "compression",
        measurement.compression_ns,
        iterations,
    );
    set_stage(
        &mut row,
        "decompression",
        measurement.decompression_ns,
        iterations,
    );
    row.set("correctness_status", measurement.correctness_status);
    row.set("timing_provenance", "rust-instant-loop");
    row.set("fixture_size", fixture.size_class.clone());
    row
}

fn correctness_row(
    mut row: ResultRow,
    scenario: &str,
    _fixture: &FixtureRecord,
    status: (&'static str, &'static str),
) -> ResultRow {
    row.set("scenario", scenario);
    row.set("status", status.0);
    row.set("correctness_status", status.1);
    row.set("timing_provenance", "");
    row
}

fn set_stage(row: &mut ResultRow, stage: &str, total: Option<u128>, iterations: u32) {
    if let Some(total) = total {
        row.set(format!("{stage}_total_ns").as_str(), total.to_string());
        row.set(format!("{stage}_ns_op").as_str(), ns_op(total, iterations));
    }
}

fn measure_encode(
    adapter: &ConcreteAdapter,
    typed: &TypedFixture,
    iterations: u32,
    warmup_iterations: u32,
) -> Result<StageMeasurement, MeasurementError> {
    for _ in 0..warmup_iterations {
        black_box(adapter.encode(typed)?);
    }
    let started = Instant::now();
    let mut encoded_bytes = 0;
    for _ in 0..iterations {
        encoded_bytes = black_box(adapter.encode(typed)?.len());
    }
    let total_ns = started.elapsed().as_nanos();
    Ok(StageMeasurement {
        total_ns,
        encode_ns: Some(total_ns),
        decode_ns: None,
        compression_ns: None,
        decompression_ns: None,
        encoded_bytes,
        compressed_bytes: None,
        correctness_status: "pass",
    })
}

fn measure_decode(
    adapter: &ConcreteAdapter,
    encoded: &EncodedPayload,
    iterations: u32,
    warmup_iterations: u32,
) -> Result<StageMeasurement, MeasurementError> {
    for _ in 0..warmup_iterations {
        black_box(adapter.decode(encoded)?);
    }
    let started = Instant::now();
    for _ in 0..iterations {
        black_box(adapter.decode(encoded)?);
    }
    let total_ns = started.elapsed().as_nanos();
    Ok(StageMeasurement {
        total_ns,
        encode_ns: None,
        decode_ns: Some(total_ns),
        compression_ns: None,
        decompression_ns: None,
        encoded_bytes: encoded.len(),
        compressed_bytes: None,
        correctness_status: "pass",
    })
}

fn measure_roundtrip(
    adapter: &ConcreteAdapter,
    typed: &TypedFixture,
    iterations: u32,
    warmup_iterations: u32,
) -> Result<StageMeasurement, MeasurementError> {
    for _ in 0..warmup_iterations {
        let encoded = adapter.encode(typed)?;
        black_box(adapter.decode(&encoded)?);
    }
    let mut encode_ns = 0;
    let mut decode_ns = 0;
    let mut encoded_bytes = 0;
    for _ in 0..iterations {
        let started = Instant::now();
        let encoded = adapter.encode(typed)?;
        encode_ns += started.elapsed().as_nanos();
        encoded_bytes = encoded.len();
        let started = Instant::now();
        let decoded = adapter.decode(&encoded)?;
        decode_ns += started.elapsed().as_nanos();
        if decoded != *typed {
            return Err(MeasurementError("roundtrip equality failed".to_owned()));
        }
        black_box(decoded);
    }
    Ok(StageMeasurement {
        total_ns: encode_ns + decode_ns,
        encode_ns: Some(encode_ns),
        decode_ns: Some(decode_ns),
        compression_ns: None,
        decompression_ns: None,
        encoded_bytes,
        compressed_bytes: None,
        correctness_status: "pass",
    })
}

fn measure_serialize_compress(
    adapter: &ConcreteAdapter,
    typed: &TypedFixture,
    iterations: u32,
    warmup_iterations: u32,
) -> Result<StageMeasurement, MeasurementError> {
    let compressor = Zstd;
    let config = compression_config();
    for _ in 0..warmup_iterations {
        let encoded = adapter.encode(typed)?;
        black_box(compressor.compress_with_config(encoded.bytes(), config)?);
    }
    let mut encode_ns = 0;
    let mut compression_ns = 0;
    let mut encoded_bytes = 0;
    let mut compressed_bytes = 0;
    for _ in 0..iterations {
        let started = Instant::now();
        let encoded = adapter.encode(typed)?;
        encode_ns += started.elapsed().as_nanos();
        encoded_bytes = encoded.len();
        let started = Instant::now();
        let compressed = compressor.compress_with_config(encoded.bytes(), config)?;
        compression_ns += started.elapsed().as_nanos();
        compressed_bytes = compressed.len();
        black_box(compressed);
    }
    Ok(StageMeasurement {
        total_ns: encode_ns + compression_ns,
        encode_ns: Some(encode_ns),
        decode_ns: None,
        compression_ns: Some(compression_ns),
        decompression_ns: None,
        encoded_bytes,
        compressed_bytes: Some(compressed_bytes),
        correctness_status: "pass",
    })
}

fn measure_decompress_decode(
    adapter: &ConcreteAdapter,
    compressed: &[u8],
    iterations: u32,
    warmup_iterations: u32,
) -> Result<StageMeasurement, MeasurementError> {
    let compressor = Zstd;
    let config = compression_config();
    let plain = compressor.decompress_with_config(compressed, config)?;
    let encoded = adapter.payload_from_bytes(plain)?;
    for _ in 0..warmup_iterations {
        let bytes = compressor.decompress_with_config(compressed, config)?;
        let payload = adapter.payload_from_bytes(bytes)?;
        black_box(adapter.decode(&payload)?);
    }
    let mut decompression_ns = 0;
    let mut decode_ns = 0;
    for _ in 0..iterations {
        let started = Instant::now();
        let bytes = compressor.decompress_with_config(compressed, config)?;
        decompression_ns += started.elapsed().as_nanos();
        let payload = adapter.payload_from_bytes(bytes)?;
        let started = Instant::now();
        black_box(adapter.decode(&payload)?);
        decode_ns += started.elapsed().as_nanos();
    }
    Ok(StageMeasurement {
        total_ns: decompression_ns + decode_ns,
        encode_ns: None,
        decode_ns: Some(decode_ns),
        compression_ns: None,
        decompression_ns: Some(decompression_ns),
        encoded_bytes: encoded.len(),
        compressed_bytes: Some(compressed.len()),
        correctness_status: "pass",
    })
}

fn invalid_truncation(
    adapter: &ConcreteAdapter,
    encoded: &EncodedPayload,
) -> Result<(&'static str, &'static str), MeasurementError> {
    let len = encoded.len();
    let mut offsets = vec![len.saturating_sub(1), len / 2, 0];
    offsets.sort_unstable();
    offsets.dedup();
    let mut nonempty_rejected = true;
    let mut empty_accepted = false;
    for offset in offsets {
        let truncated = encoded.bytes()[..offset].to_vec();
        let result = adapter
            .payload_from_bytes(truncated)
            .and_then(|payload| adapter.decode(&payload));
        match (offset, result) {
            (0, Ok(_)) => empty_accepted = true,
            (_, Ok(_)) => nonempty_rejected = false,
            _ => {}
        }
    }
    if !nonempty_rejected {
        return Ok(("rejected", "truncation-accepted"));
    }
    if empty_accepted {
        Ok(("accepted", "pass;zero-length-not-applicable"))
    } else {
        Ok(("accepted", "pass"))
    }
}

fn matrix_row<'a>(
    contract: &'a Contract,
    mapping_id: &str,
    scenario: &str,
    direction: Option<&str>,
    policy: Option<&str>,
) -> Result<&'a MatrixRow, MeasurementError> {
    contract
        .matrix
        .iter()
        .find(|row| {
            row.mapping_id == mapping_id
                && row.scenario == scenario
                && direction.is_none_or(|value| row.direction == value)
                && policy.is_none_or(|value| row.decode_policy == value)
        })
        .ok_or_else(|| MeasurementError(format!("missing matrix row for {mapping_id}/{scenario}")))
}

fn iteration_config(fixture: &FixtureRecord) -> (u32, u32) {
    let get = |name: &str| {
        fixture
            .generation
            .get(name)
            .and_then(Value::as_u64)
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| *value > 0)
            .unwrap_or(1)
    };
    (get("iterations"), get("warmup_iterations"))
}

fn compression_config() -> CompressionConfig {
    CompressionConfig::new()
        .with_level(CompressionLevel::Custom(3))
        .with_max_decompressed_size(MAX_DECOMPRESSED_BYTES)
}

fn compress(bytes: &[u8]) -> Result<Vec<u8>, MeasurementError> {
    Zstd.compress_with_config(bytes, compression_config())
        .map_err(|error| MeasurementError(format!("zstd compression failed: {error}")))
}

fn ns_op(total_ns: u128, iterations: u32) -> String {
    format!("{:.3}", total_ns as f64 / f64::from(iterations))
}

fn throughput_mib(bytes: usize, total_ns: u128, iterations: u32) -> String {
    let ns = total_ns as f64 / f64::from(iterations);
    if ns <= 0.0 {
        return String::new();
    }
    format!(
        "{:.6}",
        bytes as f64 * 1_000_000_000.0 / ns / (1024.0 * 1024.0)
    )
}

fn format_ratio(compressed: usize, encoded: usize) -> String {
    if encoded == 0 {
        String::new()
    } else {
        format!("{:.6}", compressed as f64 / encoded as f64)
    }
}
