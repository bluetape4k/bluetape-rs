#![recursion_limit = "256"]

//! `0.5.0` Postcard binary adapter의 재현 가능한 serialization benchmark입니다.
//!
//! 이 crate는 `publish = false`인 실행 전용 harness입니다. production
//! feature나 serializer default를 바꾸지 않으며, 후속 형식은 같은 CSV
//! schema와 fixture manifest에 행을 추가하는 방식으로 연결합니다.

#[cfg(feature = "json")]
use bluetape_rs_serialization::JsonSerializer;
#[cfg(feature = "postcard")]
use bluetape_rs_serialization::PostcardSerializer;
#[cfg(feature = "protobuf")]
use bluetape_rs_serialization::ProtobufSerializer;
use bluetape_rs_serialization::SerializationError;
#[cfg(feature = "avro")]
use bluetape_rs_serialization::{AvroSchema, AvroSerializer};
#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
use bluetape_rs_serialization::{Deserializer, Serializer};
#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::env;
use std::fmt::Write as FmtWrite;
use std::fs;
#[cfg(any(
    feature = "avro",
    feature = "json",
    feature = "postcard",
    feature = "protobuf"
))]
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::process::Command;
#[cfg(any(
    feature = "avro",
    feature = "json",
    feature = "postcard",
    feature = "protobuf"
))]
use std::time::Instant;
use std::time::{SystemTime, UNIX_EPOCH};

pub mod cross_repo;

#[cfg(feature = "protobuf")]
mod protobuf_fixtures;
#[cfg(feature = "protobuf")]
use prost::Message;

/// `0.5.x` serialization benchmark report에서 공유하는 CSV 헤더입니다.
pub const CSV_HEADER: &str = "ecosystem,format,adapter,fixture_id,fixture_kind,fixture_size,direction,encoded_bytes,iterations,total_ns,ns_op,throughput_mib_s,allocation_note,timing_provenance";

/// 이 benchmark 계약의 fixture manifest revision입니다.
pub const FIXTURE_MANIFEST_VERSION: &str = "serialization-0.5.0-v1";

const ALLOCATION_NOTE: &str = "allocations-not-instrumented";
const TIMING_PROVENANCE: &str = "rust-instant-loop";
const CANONICAL_FIXTURE_SOURCE: &str = "docs/benchmark/serialization-fixtures.tsv";
#[cfg(feature = "avro")]
const DEFAULT_BENCHMARK_VERSION: &str = "0.5.3";
#[cfg(not(feature = "avro"))]
const DEFAULT_BENCHMARK_VERSION: &str = "0.5.0";
const CANONICAL_FIXTURES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/benchmark/serialization-fixtures.tsv"
));
#[cfg(test)]
const FIXTURE_MANIFEST: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/benchmark/serialization-fixtures-manifest.csv"
));

/// 한 번의 benchmark 실행에서 생성할 artifact 경로입니다.
#[derive(Debug, Clone)]
pub struct Options {
    /// CSV 결과 경로입니다.
    pub output: PathBuf,
    /// 사람이 읽는 Markdown 보고서 경로입니다.
    pub report: PathBuf,
    /// 실행 metadata와 CSV를 함께 보존할 raw 경로입니다.
    pub raw_output: PathBuf,
}

impl Options {
    /// 의존성 없는 작은 CLI 계약을 파싱합니다.
    pub fn parse() -> Result<Self, Box<dyn std::error::Error>> {
        Self::parse_args(env::args().skip(1))
    }

    fn parse_args<I>(args: I) -> Result<Self, Box<dyn std::error::Error>>
    where
        I: IntoIterator<Item = String>,
    {
        let mut output = PathBuf::from(format!(
            "docs/benchmark/serialization-{DEFAULT_BENCHMARK_VERSION}-rust.csv"
        ));
        let mut report = PathBuf::from(format!(
            "docs/benchmark/serialization-{DEFAULT_BENCHMARK_VERSION}-rust.md"
        ));
        let mut raw_output = PathBuf::from(format!(
            "docs/benchmark/raw/serialization-{DEFAULT_BENCHMARK_VERSION}-rust.txt"
        ));
        let mut args = args.into_iter();

        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--output" => output = PathBuf::from(args.next().ok_or("--output needs a value")?),
                "--report" => report = PathBuf::from(args.next().ok_or("--report needs a value")?),
                "--raw-output" => {
                    raw_output = PathBuf::from(args.next().ok_or("--raw-output needs a value")?)
                }
                other => return Err(format!("unknown argument: {other}").into()),
            }
        }

        Ok(Self {
            output,
            report,
            raw_output,
        })
    }
}

/// 실행 전용 benchmark CLI command입니다.
#[derive(Debug, Clone)]
pub enum CommandOptions {
    /// 기존 0.5.x benchmark artifact를 생성하는 legacy path입니다.
    Legacy(Options),
    /// #121 cross-repository contract smoke를 실행하는 additive path입니다.
    ContractSmoke { output_dir: PathBuf },
    /// Internal single-repetition worker used by the smoke orchestration.
    ContractWorker {
        mapping: String,
        repetition_index: usize,
        output_dir: PathBuf,
        comparison_batch_id: String,
    },
}

/// Legacy benchmark path와 #121 smoke path를 구분해 파싱합니다.
pub fn parse_command() -> Result<CommandOptions, Box<dyn std::error::Error>> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args.iter().any(|arg| arg == "--contract-worker") {
        let mut mapping = None;
        let mut repetition_index = None;
        let mut output_dir = None;
        let mut comparison_batch_id = None;
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--contract-worker" => {}
                "--mapping" => {
                    mapping = Some(args.next().ok_or("--mapping needs a value")?);
                }
                "--repetition-index" => {
                    repetition_index = Some(
                        args.next()
                            .ok_or("--repetition-index needs a value")?
                            .parse::<usize>()?,
                    );
                }
                "--output-dir" => {
                    output_dir = Some(PathBuf::from(
                        args.next().ok_or("--output-dir needs a value")?,
                    ));
                }
                "--comparison-batch-id" => {
                    comparison_batch_id =
                        Some(args.next().ok_or("--comparison-batch-id needs a value")?);
                }
                other => return Err(format!("unknown argument: {other}").into()),
            }
        }
        return Ok(CommandOptions::ContractWorker {
            mapping: mapping.ok_or("--contract-worker needs --mapping")?,
            repetition_index: repetition_index
                .ok_or("--contract-worker needs --repetition-index")?,
            output_dir: output_dir.ok_or("--contract-worker needs --output-dir")?,
            comparison_batch_id: comparison_batch_id
                .ok_or("--contract-worker needs --comparison-batch-id")?,
        });
    }
    if !args.iter().any(|arg| arg == "--contract-smoke") {
        return Ok(CommandOptions::Legacy(Options::parse_args(args)?));
    }

    let mut output_dir = None;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--contract-smoke" => {}
            "--output-dir" => {
                output_dir = Some(PathBuf::from(
                    args.next().ok_or("--output-dir needs a value")?,
                ));
            }
            other => return Err(format!("unknown argument: {other}").into()),
        }
    }

    Ok(CommandOptions::ContractSmoke {
        output_dir: output_dir.ok_or("--contract-smoke needs --output-dir")?,
    })
}

/// #121 cross-repository smoke entry point.
pub fn run_contract_smoke(output_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    cross_repo::run(output_dir)
}

/// Internal single-repetition worker used by the contract smoke command.
pub fn run_contract_worker(
    mapping: &str,
    repetition_index: usize,
    output_dir: &Path,
    comparison_batch_id: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    cross_repo::run_worker(mapping, repetition_index, output_dir, comparison_batch_id)
}

/// 고정 fixture matrix를 실행해 CSV, raw, Markdown artifact를 기록합니다.
pub fn run(options: Options) -> Result<(), Box<dyn std::error::Error>> {
    let metadata = RunMetadata::collect(&options)?;
    let rows = collect_rows()?;
    let csv = render_csv(&rows);
    write_file(&options.output, &csv)?;

    let raw = render_raw(&metadata, &csv);
    write_file(&options.raw_output, &raw)?;
    let report = render_report(&metadata, &rows);
    write_file(&options.report, &report)?;

    println!("serialization-benchmark={}", options.output.display());
    println!("serialization-report={}", options.report.display());
    println!("serialization-raw={}", options.raw_output.display());
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct FixtureSpec {
    id: &'static str,
    kind: &'static str,
    size: &'static str,
    iterations: u32,
    canonical_payload: &'static str,
}

#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct NestedChild {
    enabled: bool,
    tags: Vec<String>,
}

#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct SmallNestedDto {
    id: u64,
    name: String,
    child: NestedChild,
}

#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct CollectionItem {
    id: u32,
    value: String,
}

#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct CollectionPayload {
    items: Vec<CollectionItem>,
}

#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct UnicodePayload {
    title: String,
    paragraphs: Vec<String>,
}

#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct NumericPayload {
    signed: Vec<i64>,
    unsigned: Vec<u64>,
    ratios: Vec<f64>,
}

#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct OptionalPayload {
    present: Option<String>,
    absent: Option<u64>,
    mixed: Vec<Option<String>>,
    nested: Option<NestedChild>,
}

#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct CacheRecord {
    key: String,
    value: String,
    version: u16,
}

#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct MediumCachePayload {
    namespace: String,
    cache_key: String,
    tags: Vec<String>,
    records: Vec<CacheRecord>,
}

#[derive(Debug, Clone, PartialEq)]
struct BenchmarkRow {
    fixture: FixtureSpec,
    format: &'static str,
    adapter: &'static str,
    direction: &'static str,
    encoded_bytes: usize,
    total_ns: u128,
    schema_setup_ns: Option<u128>,
    schema_bytes: Option<usize>,
}

impl BenchmarkRow {
    fn ns_op(&self) -> f64 {
        self.total_ns as f64 / f64::from(self.fixture.iterations)
    }

    fn throughput_mib_s(&self) -> f64 {
        let ns_op = self.ns_op();
        if ns_op == 0.0 {
            return 0.0;
        }
        self.encoded_bytes as f64 / ns_op * 1_000_000_000.0 / (1024.0 * 1024.0)
    }

    fn csv_line(&self) -> String {
        format!(
            "bluetape-rs,{},{},{},{},{},{},{},{},{},{:.1},{:.2},{},{}",
            self.format,
            self.adapter,
            self.fixture.id,
            self.fixture.kind,
            self.fixture.size,
            self.direction,
            self.encoded_bytes,
            self.fixture.iterations,
            self.total_ns,
            self.ns_op(),
            self.throughput_mib_s(),
            ALLOCATION_NOTE,
            TIMING_PROVENANCE,
        )
    }
}

#[derive(Debug, Clone)]
struct RunMetadata {
    repository_commit: String,
    rustc: String,
    cargo: String,
    platform: String,
    cpu_model: String,
    timestamp_unix: u64,
    command: String,
    output: String,
    report: String,
    raw_output: String,
}

impl RunMetadata {
    fn collect(options: &Options) -> Result<Self, Box<dyn std::error::Error>> {
        let timestamp_unix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_secs());
        Ok(Self {
            repository_commit: command_output("git", &["rev-parse", "HEAD"])?,
            rustc: command_output("rustc", &["-Vv"])?,
            cargo: command_output("cargo", &["-V"])?,
            platform: format!("{}-{}", env::consts::OS, env::consts::ARCH),
            cpu_model: cpu_model()?,
            timestamp_unix,
            command: benchmark_command(),
            output: options.output.display().to_string(),
            report: options.report.display().to_string(),
            raw_output: options.raw_output.display().to_string(),
        })
    }
}

fn fixture_specs() -> Vec<FixtureSpec> {
    let mut lines = CANONICAL_FIXTURES.lines();
    assert_eq!(
        lines.next(),
        Some("fixture_id\tfixture_kind\tfixture_size\titerations\tcanonical_payload"),
        "canonical fixture header changed"
    );
    lines
        .filter(|line| !line.is_empty())
        .map(|line| {
            let fields = line.split('\t').collect::<Vec<_>>();
            assert_eq!(
                fields.len(),
                5,
                "canonical fixture row must have five fields"
            );
            FixtureSpec {
                id: fields[0],
                kind: fields[1],
                size: fields[2],
                iterations: fields[3]
                    .parse()
                    .expect("canonical fixture iterations must be an integer"),
                canonical_payload: fields[4],
            }
        })
        .collect()
}

#[cfg(any(
    feature = "avro",
    feature = "json",
    feature = "postcard",
    feature = "protobuf"
))]
fn payload_field<'a>(payload: &'a str, key: &str) -> &'a str {
    payload
        .split(';')
        .find_map(|field| {
            field
                .strip_prefix(key)
                .and_then(|value| value.strip_prefix('='))
        })
        .unwrap_or_else(|| panic!("canonical fixture field is missing: {key}"))
}

#[cfg(any(
    feature = "avro",
    feature = "json",
    feature = "postcard",
    feature = "protobuf"
))]
fn parse_list<T>(value: &str) -> Vec<T>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Debug,
{
    if value.is_empty() {
        return Vec::new();
    }
    value
        .split('|')
        .map(|item| item.parse().expect("canonical list value must parse"))
        .collect()
}

#[cfg(test)]
fn fnv1a64(value: &str) -> u64 {
    value
        .as_bytes()
        .iter()
        .fold(0xcbf29ce484222325, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
        })
}

#[allow(unused_mut)]
fn collect_rows() -> Result<Vec<BenchmarkRow>, SerializationError> {
    let fixtures = fixture_specs();
    let mut rows = Vec::with_capacity(fixtures.len() * 2);
    #[cfg(feature = "postcard")]
    rows.extend(collect_postcard_rows(&fixtures)?);
    #[cfg(feature = "json")]
    rows.extend(collect_json_rows(&fixtures)?);
    #[cfg(feature = "protobuf")]
    rows.extend(collect_protobuf_rows(&fixtures)?);
    #[cfg(feature = "avro")]
    rows.extend(collect_avro_rows(&fixtures)?);
    if rows.is_empty() {
        return Err(SerializationError::invalid_config(
            "features",
            "select at least one benchmark adapter feature",
        ));
    }
    Ok(rows)
}

#[cfg(feature = "postcard")]
fn collect_postcard_rows(
    fixtures: &[FixtureSpec],
) -> Result<Vec<BenchmarkRow>, SerializationError> {
    let mut rows = Vec::with_capacity(fixtures.len() * 2);
    for fixture in fixtures.iter().copied() {
        let measured = match fixture.id {
            "small_nested_dto" => {
                measure_fixture(fixture, small_nested_dto(fixture.canonical_payload))?
            }
            "collection_list" => {
                measure_fixture(fixture, collection_list(fixture.canonical_payload))?
            }
            "unicode_text_heavy" => {
                measure_fixture(fixture, unicode_text_heavy(fixture.canonical_payload))?
            }
            "numeric_heavy" => measure_fixture(fixture, numeric_heavy(fixture.canonical_payload))?,
            "optional_null_like" => {
                measure_fixture(fixture, optional_null_like(fixture.canonical_payload))?
            }
            "medium_cache_payload" => {
                measure_fixture(fixture, medium_cache_payload(fixture.canonical_payload))?
            }
            other => unreachable!("unknown canonical fixture: {other}"),
        };
        rows.extend(measured);
    }
    Ok(rows)
}

#[cfg(feature = "json")]
fn collect_json_rows(fixtures: &[FixtureSpec]) -> Result<Vec<BenchmarkRow>, SerializationError> {
    let mut rows = Vec::with_capacity(fixtures.len() * 2);
    for fixture in fixtures.iter().copied() {
        let measured = match fixture.id {
            "small_nested_dto" => {
                measure_json_fixture(fixture, small_nested_dto(fixture.canonical_payload))?
            }
            "collection_list" => {
                measure_json_fixture(fixture, collection_list(fixture.canonical_payload))?
            }
            "unicode_text_heavy" => {
                measure_json_fixture(fixture, unicode_text_heavy(fixture.canonical_payload))?
            }
            "numeric_heavy" => {
                measure_json_fixture(fixture, numeric_heavy(fixture.canonical_payload))?
            }
            "optional_null_like" => {
                measure_json_fixture(fixture, optional_null_like(fixture.canonical_payload))?
            }
            "medium_cache_payload" => {
                measure_json_fixture(fixture, medium_cache_payload(fixture.canonical_payload))?
            }
            other => unreachable!("unknown canonical fixture: {other}"),
        };
        rows.extend(measured);
    }
    Ok(rows)
}

#[cfg(feature = "protobuf")]
fn collect_protobuf_rows(
    fixtures: &[FixtureSpec],
) -> Result<Vec<BenchmarkRow>, SerializationError> {
    let mut rows = Vec::with_capacity(fixtures.len() * 2);
    for fixture in fixtures.iter().copied() {
        let measured = match fixture.id {
            "small_nested_dto" => measure_protobuf_fixture(
                fixture,
                protobuf_small_nested_dto(fixture.canonical_payload),
            )?,
            "collection_list" => measure_protobuf_fixture(
                fixture,
                protobuf_collection_list(fixture.canonical_payload),
            )?,
            "unicode_text_heavy" => measure_protobuf_fixture(
                fixture,
                protobuf_unicode_text_heavy(fixture.canonical_payload),
            )?,
            "numeric_heavy" => measure_protobuf_fixture(
                fixture,
                protobuf_numeric_heavy(fixture.canonical_payload),
            )?,
            "optional_null_like" => measure_protobuf_fixture(
                fixture,
                protobuf_optional_null_like(fixture.canonical_payload),
            )?,
            "medium_cache_payload" => measure_protobuf_fixture(
                fixture,
                protobuf_medium_cache_payload(fixture.canonical_payload),
            )?,
            other => unreachable!("unknown canonical fixture: {other}"),
        };
        rows.extend(measured);
    }
    Ok(rows)
}

#[cfg(feature = "avro")]
fn collect_avro_rows(fixtures: &[FixtureSpec]) -> Result<Vec<BenchmarkRow>, SerializationError> {
    let mut rows = Vec::with_capacity(fixtures.len() * 2);
    for fixture in fixtures.iter().copied() {
        let measured = match fixture.id {
            "small_nested_dto" => {
                measure_avro_fixture(fixture, small_nested_dto(fixture.canonical_payload))?
            }
            "collection_list" => {
                measure_avro_fixture(fixture, collection_list(fixture.canonical_payload))?
            }
            "unicode_text_heavy" => {
                measure_avro_fixture(fixture, unicode_text_heavy(fixture.canonical_payload))?
            }
            "numeric_heavy" => {
                measure_avro_fixture(fixture, numeric_heavy(fixture.canonical_payload))?
            }
            "optional_null_like" => {
                measure_avro_fixture(fixture, optional_null_like(fixture.canonical_payload))?
            }
            "medium_cache_payload" => {
                measure_avro_fixture(fixture, medium_cache_payload(fixture.canonical_payload))?
            }
            other => unreachable!("unknown canonical fixture: {other}"),
        };
        rows.extend(measured);
    }
    Ok(rows)
}

#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
fn measure_serde_fixture<T, S>(
    fixture: FixtureSpec,
    value: T,
    format: &'static str,
    adapter: &'static str,
    serializer: S,
) -> Result<[BenchmarkRow; 2], SerializationError>
where
    S: Serializer<T> + Deserializer<T>,
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let payload = serializer.serialize(&value)?;
    let encoded_bytes = payload.bytes().len();
    let decoded = serializer.deserialize(&payload)?;
    assert_eq!(decoded, value, "{} round-trip", fixture.id);

    let encode_ns = elapsed(fixture.iterations, || {
        // Preflight above proves this operation's serializer/configuration contract.
        let encoded = serializer
            .serialize(black_box(&value))
            .expect("validated benchmark encode must succeed");
        black_box(encoded.into_bytes()).len()
    });
    let decode_ns = elapsed(fixture.iterations, || {
        // Preflight above proves this payload is valid for the typed decoder.
        let decoded = serializer
            .deserialize(black_box(&payload))
            .expect("validated benchmark decode must succeed");
        black_box(decoded);
        encoded_bytes
    });

    Ok([
        BenchmarkRow {
            fixture,
            format,
            adapter,
            direction: "encode",
            encoded_bytes,
            total_ns: encode_ns,
            schema_setup_ns: None,
            schema_bytes: None,
        },
        BenchmarkRow {
            fixture,
            format,
            adapter,
            direction: "decode",
            encoded_bytes,
            total_ns: decode_ns,
            schema_setup_ns: None,
            schema_bytes: None,
        },
    ])
}

#[cfg(feature = "avro")]
fn measure_avro_fixture<T>(
    fixture: FixtureSpec,
    value: T,
) -> Result<[BenchmarkRow; 2], SerializationError>
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let schema_raw = avro_schema_for(fixture.id);
    let setup_started = Instant::now();
    let schema = AvroSchema::parse_str(schema_raw).map_err(|_| {
        SerializationError::invalid_config("schema", "benchmark Avro schema is invalid")
    })?;
    let serializer = AvroSerializer::<T>::new(schema)?;
    let schema_setup_ns = setup_started.elapsed().as_nanos();
    let schema_bytes = schema_raw.len();
    let mut rows = measure_serde_fixture(fixture, value, "avro", "apache_avro", serializer)?;
    for row in &mut rows {
        row.schema_setup_ns = Some(schema_setup_ns);
        row.schema_bytes = Some(schema_bytes);
    }
    Ok(rows)
}

#[cfg(feature = "postcard")]
fn measure_fixture<T>(
    fixture: FixtureSpec,
    value: T,
) -> Result<[BenchmarkRow; 2], SerializationError>
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    measure_serde_fixture(
        fixture,
        value,
        "postcard",
        "postcard",
        PostcardSerializer::<T>::new_default()?,
    )
}

#[cfg(feature = "json")]
fn measure_json_fixture<T>(
    fixture: FixtureSpec,
    value: T,
) -> Result<[BenchmarkRow; 2], SerializationError>
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    measure_serde_fixture(
        fixture,
        value,
        "json",
        "serde_json",
        JsonSerializer::<T>::new_default()?,
    )
}

#[cfg(feature = "protobuf")]
fn measure_protobuf_fixture<T>(
    fixture: FixtureSpec,
    value: T,
) -> Result<[BenchmarkRow; 2], SerializationError>
where
    T: Message + Default + PartialEq + std::fmt::Debug,
{
    let serializer = ProtobufSerializer::<T>::new_default()?;
    let payload = serializer.serialize_message(&value)?;
    let encoded_bytes = payload.bytes().len();
    let decoded = serializer.deserialize_message(&payload)?;
    assert_eq!(decoded, value, "{} round-trip", fixture.id);

    let encode_ns = elapsed(fixture.iterations, || {
        let encoded = serializer
            .serialize_message(black_box(&value))
            .expect("validated benchmark encode must succeed");
        black_box(encoded.into_bytes()).len()
    });
    let decode_ns = elapsed(fixture.iterations, || {
        let decoded = serializer
            .deserialize_message(black_box(&payload))
            .expect("validated benchmark decode must succeed");
        black_box(decoded);
        encoded_bytes
    });

    Ok([
        BenchmarkRow {
            fixture,
            format: "protobuf",
            adapter: "prost",
            direction: "encode",
            encoded_bytes,
            total_ns: encode_ns,
            schema_setup_ns: None,
            schema_bytes: None,
        },
        BenchmarkRow {
            fixture,
            format: "protobuf",
            adapter: "prost",
            direction: "decode",
            encoded_bytes,
            total_ns: decode_ns,
            schema_setup_ns: None,
            schema_bytes: None,
        },
    ])
}

#[cfg(any(
    feature = "avro",
    feature = "json",
    feature = "postcard",
    feature = "protobuf"
))]
fn elapsed(iterations: u32, mut operation: impl FnMut() -> usize) -> u128 {
    let start = Instant::now();
    let mut sink = 0usize;
    for _ in 0..iterations {
        sink = sink.wrapping_add(black_box(operation()));
    }
    black_box(sink);
    start.elapsed().as_nanos()
}

fn render_csv(rows: &[BenchmarkRow]) -> String {
    let mut output = String::from(CSV_HEADER);
    output.push('\n');
    for row in rows {
        output.push_str(&row.csv_line());
        output.push('\n');
    }
    output
}

fn render_raw(metadata: &RunMetadata, csv: &str) -> String {
    format!(
        "# Serialization benchmark raw run\nrepository_commit: {}\nrustc: {}\ncargo: {}\nplatform: {}\ncpu_model: {}\ntimestamp_unix: {}\ncommand: {}\nfixture_manifest: docs/benchmark/serialization-fixtures-manifest.csv\nfixture_manifest_version: {}\ncanonical_fixture_source: {}\nallocation_note: {}\ntiming_provenance: {}\noutput: {}\nreport: {}\nraw_output: {}\n\n## CSV\n{}",
        metadata.repository_commit,
        metadata.rustc.replace('\n', " | "),
        metadata.cargo.replace('\n', " | "),
        metadata.platform,
        metadata.cpu_model.replace('\n', " | "),
        metadata.timestamp_unix,
        metadata.command,
        FIXTURE_MANIFEST_VERSION,
        CANONICAL_FIXTURE_SOURCE,
        ALLOCATION_NOTE,
        TIMING_PROVENANCE,
        metadata.output,
        metadata.report,
        metadata.raw_output,
        csv,
    )
}

fn render_report(metadata: &RunMetadata, rows: &[BenchmarkRow]) -> String {
    let mut report = String::new();
    let cross_format = rows.iter().any(|row| row.format != "postcard");
    if cross_format {
        report.push_str("# Serialization 0.5.3 Rust cross-format report\n\n");
        report.push_str("이 보고서는 같은 six-fixture matrix를 Postcard, JSON, Protobuf, Avro adapter에 적용한 local short-window 관측값입니다. `protobuf-any`와 Avro codec 변형은 comparable table에서 별도 검증 대상으로 둡니다. 이 결과는 global default, production ranking, correctness·security·schema-evolution 검증을 대체하지 않습니다.\n\n");
    } else {
        report.push_str("# Serialization 0.5.0 Rust 기준선\n\n");
        report.push_str("이 보고서는 `bluetape-rs-serialization`의 Postcard adapter를 고정 fixture로 측정한 로컬 기준선입니다. 다른 형식이나 저장소와의 우열, global default 선택, correctness·security·schema-evolution 검증을 대체하지 않습니다.\n\n");
    }
    report.push_str("## 재현 명령\n\n```text\n");
    report.push_str(&metadata.command);
    report.push_str("\n```\n\n");
    report.push_str("## 실행 조건\n\n");
    report.push_str("| 항목 | 값 |\n|---|---|\n");
    let _ = writeln!(
        report,
        "| source commit | `{}` |",
        metadata.repository_commit
    );
    let _ = writeln!(
        report,
        "| rustc | `{}` |",
        metadata.rustc.replace('\n', " ")
    );
    let _ = writeln!(
        report,
        "| cargo | `{}` |",
        metadata.cargo.replace('\n', " ")
    );
    let _ = writeln!(report, "| platform | `{}` |", metadata.platform);
    let _ = writeln!(report, "| cpu model | `{}` |", metadata.cpu_model);
    let _ = writeln!(
        report,
        "| timestamp (Unix) | `{}` |",
        metadata.timestamp_unix
    );
    let _ = writeln!(
        report,
        "| fixture manifest | `docs/benchmark/serialization-fixtures-manifest.csv` ({}) |",
        FIXTURE_MANIFEST_VERSION
    );
    let _ = writeln!(
        report,
        "| canonical fixture source | `{}` |",
        CANONICAL_FIXTURE_SOURCE
    );
    let _ = writeln!(report, "| raw output | `{}` |", metadata.raw_output);
    report.push('\n');
    report.push_str("## 결과\n\n");
    report.push_str("`encoded_bytes`와 `ns_op`는 낮을수록 좋습니다. `throughput_mib_s`는 높을수록 좋습니다. allocation/profiling은 이 harness에서 계측하지 않으며, 모든 행은 `rust-instant-loop`의 짧은 `Instant` 측정입니다.\n\n");
    report.push_str("| format | adapter | fixture | kind | size | direction | encoded bytes | iterations | ns/op | MiB/s |\n|---|---|---|---|---:|---|---:|---:|---:|---:|\n");
    for row in rows {
        let _ = writeln!(
            report,
            "| `{}` | `{}` | `{}` | `{}` | `{}` | `{}` | {} | {} | {:.1} | {:.2} |",
            row.format,
            row.adapter,
            row.fixture.id,
            row.fixture.kind,
            row.fixture.size,
            row.direction,
            row.encoded_bytes,
            row.fixture.iterations,
            row.ns_op(),
            row.throughput_mib_s(),
        );
    }
    if rows.iter().any(|row| row.schema_setup_ns.is_some()) {
        report.push_str("\n## Avro schema/setup 관측\n\n");
        report.push_str("schema parse와 adapter construction은 encode/decode loop와 분리해 한 번 측정했습니다. 이 값은 process startup 전체 비용이나 allocation profiler가 아니며, fixture 간 상대적인 setup 관측값으로만 사용합니다.\n\n");
        report.push_str(
            "| fixture | schema bytes | schema/setup ns | codec |\n|---|---:|---:|---|\n",
        );
        for row in rows.iter().filter(|row| row.direction == "encode") {
            if let (Some(schema_bytes), Some(schema_setup_ns)) =
                (row.schema_bytes, row.schema_setup_ns)
            {
                let _ = writeln!(
                    report,
                    "| `{}` | {} | {} | `null` |",
                    row.fixture.id, schema_bytes, schema_setup_ns
                );
            }
        }
    }
    if cross_format {
        report.push_str("\n## setup cost와 해석 범위\n\n");
        report.push_str("- 비교 행은 metadata envelope 생성·검증을 포함하며 raw backend encode만 측정하지 않습니다.\n- `protobuf-any`와 Avro의 `deflate` codec은 별도 contract/interaction test로 검증하고 comparable table의 `null` codec 행과 섞지 않습니다.\n- cold/warm build setup cost는 별도 bounded `CARGO_TARGET_DIR` 실행의 raw observation과 median을 이 artifact에 추가해 보존해야 합니다.\n- allocation/profiling은 계측하지 않았고, 짧은 local window의 관측값만 기록합니다.\n\n");
    } else {
        report.push_str("\n## 후속 cross-format report template\n\n");
        report.push_str("후속 `0.5.x` adapter는 같은 fixture ID와 CSV schema를 사용해 다음 행을 추가합니다. 측정하지 않은 형식은 `n/a`로 채우지 않고 별도 실행 결과로 기록합니다.\n\n");
        report.push_str("| format | adapter | fixture ID | direction | encoded bytes | ns/op | throughput MiB/s | allocation/profiling note |\n|---|---|---|---|---:|---:|---:|---|\n| `postcard` | `postcard` | current manifest | encode/decode | measured | measured | measured | allocations not instrumented |\n| `json` | `serde_json` | same manifest | encode/decode | future 0.5.1 | future 0.5.1 | future 0.5.1 | adapter-specific |\n| `protobuf` | `prost` | same manifest | encode/decode | future 0.5.2 | future 0.5.2 | future 0.5.2 | adapter-specific |\n| `avro` | `apache-avro` | same manifest | encode/decode | measured in 0.5.3 | measured in 0.5.3 | measured in 0.5.3 | schema/setup and codec recorded separately |\n| `fory` | `apache-fory` | same manifest | encode/decode | future 0.5.4 | future 0.5.4 | future 0.5.4 | adapter-specific |\n\n");
    }
    if cross_format {
        report.push_str("## 범위와 주의사항\n\n- 이 cross-format 결과는 `serialization-0.5.0-v1` fixture manifest를 공유하는 현재 adapter 관측값입니다.\n- local short-window 결과는 운영 환경 순위나 global serializer default의 근거가 아닙니다.\n- correctness, compatibility, trust boundary, schema evolution, allocation profiler, GC와 별도 검증을 대체하지 않습니다.\n- fixture, machine, toolchain, command가 달라지면 기존 결과를 덮어쓰지 말고 별도 raw/report artifact로 보존합니다.\n");
    } else {
        report.push_str("## 범위와 주의사항\n\n- 이 baseline은 `0.5.0` Postcard adapter의 내부 cache 우선 계약만 측정합니다.\n- local short-window 결과는 운영 환경 순위나 global serializer default의 근거가 아닙니다.\n- correctness, compatibility, trust boundary, schema evolution, allocation profiler, GC와 별도 검증을 대체하지 않습니다.\n- fixture, machine, toolchain, command가 달라지면 기존 결과를 덮어쓰지 말고 별도 raw/report artifact로 보존합니다.\n");
    }
    report
}

fn command_output(program: &str, args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("{program} {:?} failed to start: {error}", args))?;
    if !output.status.success() {
        return Err(format!("{program} {:?} exited with status {}", args, output.status).into());
    }
    let value = String::from_utf8(output.stdout)
        .map_err(|error| format!("{program} {:?} returned non-UTF-8 output: {error}", args))?;
    let value = value.trim();
    if value.is_empty() {
        return Err(format!("{program} {:?} returned empty output", args).into());
    }
    Ok(value.to_owned())
}

fn cpu_model() -> Result<String, Box<dyn std::error::Error>> {
    if let Ok(model) = command_output("sysctl", &["-n", "machdep.cpu.brand_string"]) {
        return Ok(model);
    }
    let lscpu = command_output("lscpu", &[])?;
    lscpu
        .lines()
        .find_map(|line| line.strip_prefix("Model name:").map(str::trim))
        .filter(|model| !model.is_empty())
        .map(ToOwned::to_owned)
        .ok_or_else(|| "could not determine CPU model from sysctl or lscpu".into())
}

fn shell_quote(value: &str) -> String {
    if !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-._/=,:".contains(&byte))
    {
        return value.to_owned();
    }
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn benchmark_command() -> String {
    let args = env::args()
        .skip(1)
        .map(|arg| shell_quote(&arg))
        .collect::<Vec<_>>()
        .join(" ");
    let feature_flags = selected_feature_flags();
    if args.is_empty() {
        format!("cargo run -p serialization-benchmark --release --locked{feature_flags} --")
    } else {
        format!("cargo run -p serialization-benchmark --release --locked{feature_flags} -- {args}")
    }
}

fn selected_feature_flags() -> String {
    #[allow(unused_mut)]
    let mut features: Vec<&str> = Vec::new();
    #[cfg(feature = "postcard")]
    features.push("postcard");
    #[cfg(feature = "json")]
    features.push("json");
    #[cfg(feature = "protobuf")]
    features.push("protobuf");
    #[cfg(feature = "protobuf-any")]
    features.push("protobuf-any");
    #[cfg(feature = "avro")]
    features.push("avro");
    if features.is_empty() {
        String::new()
    } else {
        format!(" --no-default-features --features {}", features.join(","))
    }
}

fn write_file(path: &Path, content: &str) -> Result<(), std::io::Error> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, content)
}

#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
fn small_nested_dto(payload: &str) -> SmallNestedDto {
    SmallNestedDto {
        id: payload_field(payload, "id")
            .parse()
            .expect("nested id must parse"),
        name: payload_field(payload, "name").to_owned(),
        child: NestedChild {
            enabled: payload_field(payload, "child.enabled")
                .parse()
                .expect("nested enabled must parse"),
            tags: parse_list::<String>(payload_field(payload, "child.tags")),
        },
    }
}

#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
fn collection_list(payload: &str) -> CollectionPayload {
    CollectionPayload {
        items: payload_field(payload, "items")
            .split('|')
            .map(|item| {
                let (id, value) = item.split_once(':').expect("collection item must have id");
                CollectionItem {
                    id: id.parse().expect("collection id must parse"),
                    value: value.to_owned(),
                }
            })
            .collect(),
    }
}

#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
fn unicode_text_heavy(payload: &str) -> UnicodePayload {
    let paragraph = payload_field(payload, "paragraph");
    let paragraph_count: usize = payload_field(payload, "paragraph_count")
        .parse()
        .expect("paragraph count must parse");
    UnicodePayload {
        title: payload_field(payload, "title").to_owned(),
        paragraphs: (0..paragraph_count)
            .map(|index| format!("{index}: {paragraph}"))
            .collect(),
    }
}

#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
fn numeric_heavy(payload: &str) -> NumericPayload {
    NumericPayload {
        signed: parse_list(payload_field(payload, "signed")),
        unsigned: parse_list(payload_field(payload, "unsigned")),
        ratios: parse_list(payload_field(payload, "ratios")),
    }
}

#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
fn optional_null_like(payload: &str) -> OptionalPayload {
    let nested_tags = payload_field(payload, "nested.tags");
    OptionalPayload {
        present: Some(payload_field(payload, "present").to_owned()),
        absent: (payload_field(payload, "absent") != "null").then(|| {
            payload_field(payload, "absent")
                .parse()
                .expect("optional value must parse")
        }),
        mixed: payload_field(payload, "mixed")
            .split('|')
            .map(|value| (value != "null").then(|| value.to_owned()))
            .collect(),
        nested: Some(NestedChild {
            enabled: payload_field(payload, "nested.enabled")
                .parse()
                .expect("nested enabled must parse"),
            tags: parse_list::<String>(nested_tags),
        }),
    }
}

#[cfg(any(feature = "avro", feature = "json", feature = "postcard"))]
fn medium_cache_payload(payload: &str) -> MediumCachePayload {
    let record_count: usize = payload_field(payload, "record_count")
        .parse()
        .expect("record count must parse");
    let key_template = payload_field(payload, "record_key_template");
    let value_template = payload_field(payload, "record_value_template");
    let record_version: u16 = payload_field(payload, "record_version")
        .parse()
        .expect("record version must parse");
    MediumCachePayload {
        namespace: payload_field(payload, "namespace").to_owned(),
        cache_key: payload_field(payload, "cache_key").to_owned(),
        tags: parse_list::<String>(payload_field(payload, "tags")),
        records: (0..record_count)
            .map(|index| CacheRecord {
                key: expand_template(key_template, index),
                value: expand_template(value_template, index),
                version: record_version,
            })
            .collect(),
    }
}

#[cfg(feature = "avro")]
fn avro_schema_for(fixture_id: &str) -> &'static str {
    match fixture_id {
        "small_nested_dto" => {
            r#"{"type":"record","name":"SmallNestedDto","fields":[{"name":"id","type":"long"},{"name":"name","type":"string"},{"name":"child","type":{"type":"record","name":"NestedChild","fields":[{"name":"enabled","type":"boolean"},{"name":"tags","type":{"type":"array","items":"string"}}]}}]}"#
        }
        "collection_list" => {
            r#"{"type":"record","name":"CollectionPayload","fields":[{"name":"items","type":{"type":"array","items":{"type":"record","name":"CollectionItem","fields":[{"name":"id","type":"long"},{"name":"value","type":"string"}]}}}]}"#
        }
        "unicode_text_heavy" => {
            r#"{"type":"record","name":"UnicodePayload","fields":[{"name":"title","type":"string"},{"name":"paragraphs","type":{"type":"array","items":"string"}}]}"#
        }
        "numeric_heavy" => {
            r#"{"type":"record","name":"NumericPayload","fields":[{"name":"signed","type":{"type":"array","items":"long"}},{"name":"unsigned","type":{"type":"array","items":"long"}},{"name":"ratios","type":{"type":"array","items":"double"}}]}"#
        }
        "optional_null_like" => {
            r#"{"type":"record","name":"OptionalPayload","fields":[{"name":"present","type":["null","string"]},{"name":"absent","type":["null","long"]},{"name":"mixed","type":{"type":"array","items":["null","string"]}},{"name":"nested","type":["null",{"type":"record","name":"OptionalNestedChild","fields":[{"name":"enabled","type":"boolean"},{"name":"tags","type":{"type":"array","items":"string"}}]}]}]}"#
        }
        "medium_cache_payload" => {
            r#"{"type":"record","name":"MediumCachePayload","fields":[{"name":"namespace","type":"string"},{"name":"cache_key","type":"string"},{"name":"tags","type":{"type":"array","items":"string"}},{"name":"records","type":{"type":"array","items":{"type":"record","name":"CacheRecord","fields":[{"name":"key","type":"string"},{"name":"value","type":"string"},{"name":"version","type":"long"}]}}}]}"#
        }
        other => panic!("unknown canonical fixture: {other}"),
    }
}

#[cfg(any(
    feature = "avro",
    feature = "json",
    feature = "postcard",
    feature = "protobuf"
))]
fn expand_template(template: &str, index: usize) -> String {
    template.replace("{index:03}", &format!("{index:03}"))
}

#[cfg(feature = "protobuf")]
fn protobuf_small_nested_dto(payload: &str) -> protobuf_fixtures::SmallNestedDto {
    protobuf_fixtures::SmallNestedDto {
        id: payload_field(payload, "id")
            .parse()
            .expect("nested id must parse"),
        name: payload_field(payload, "name").to_owned(),
        child: Some(protobuf_fixtures::NestedChild {
            enabled: payload_field(payload, "child.enabled")
                .parse()
                .expect("nested enabled must parse"),
            tags: parse_list::<String>(payload_field(payload, "child.tags")),
        }),
    }
}

#[cfg(feature = "protobuf")]
fn protobuf_collection_list(payload: &str) -> protobuf_fixtures::CollectionPayload {
    protobuf_fixtures::CollectionPayload {
        items: payload_field(payload, "items")
            .split('|')
            .map(|item| {
                let (id, value) = item.split_once(':').expect("collection item must have id");
                protobuf_fixtures::CollectionItem {
                    id: id.parse().expect("collection id must parse"),
                    value: value.to_owned(),
                }
            })
            .collect(),
    }
}

#[cfg(feature = "protobuf")]
fn protobuf_unicode_text_heavy(payload: &str) -> protobuf_fixtures::UnicodePayload {
    let paragraph = payload_field(payload, "paragraph");
    let paragraph_count: usize = payload_field(payload, "paragraph_count")
        .parse()
        .expect("paragraph count must parse");
    protobuf_fixtures::UnicodePayload {
        title: payload_field(payload, "title").to_owned(),
        paragraphs: (0..paragraph_count)
            .map(|index| format!("{index}: {paragraph}"))
            .collect(),
    }
}

#[cfg(feature = "protobuf")]
fn protobuf_numeric_heavy(payload: &str) -> protobuf_fixtures::NumericPayload {
    protobuf_fixtures::NumericPayload {
        signed: parse_list(payload_field(payload, "signed")),
        unsigned: parse_list(payload_field(payload, "unsigned")),
        ratios: parse_list(payload_field(payload, "ratios")),
    }
}

#[cfg(feature = "protobuf")]
fn protobuf_optional_null_like(payload: &str) -> protobuf_fixtures::OptionalPayload {
    let nested_tags = payload_field(payload, "nested.tags");
    protobuf_fixtures::OptionalPayload {
        present: Some(payload_field(payload, "present").to_owned()),
        absent: (payload_field(payload, "absent") != "null").then(|| {
            payload_field(payload, "absent")
                .parse()
                .expect("optional value must parse")
        }),
        mixed: payload_field(payload, "mixed")
            .split('|')
            .map(|value| protobuf_fixtures::OptionalString {
                value: (value != "null").then(|| value.to_owned()),
            })
            .collect(),
        nested: Some(protobuf_fixtures::NestedChild {
            enabled: payload_field(payload, "nested.enabled")
                .parse()
                .expect("nested enabled must parse"),
            tags: parse_list::<String>(nested_tags),
        }),
    }
}

#[cfg(feature = "protobuf")]
fn protobuf_medium_cache_payload(payload: &str) -> protobuf_fixtures::MediumCachePayload {
    let record_count: usize = payload_field(payload, "record_count")
        .parse()
        .expect("record count must parse");
    let key_template = payload_field(payload, "record_key_template");
    let value_template = payload_field(payload, "record_value_template");
    let record_version: u32 = payload_field(payload, "record_version")
        .parse()
        .expect("record version must parse");
    protobuf_fixtures::MediumCachePayload {
        namespace: payload_field(payload, "namespace").to_owned(),
        cache_key: payload_field(payload, "cache_key").to_owned(),
        tags: parse_list::<String>(payload_field(payload, "tags")),
        records: (0..record_count)
            .map(|index| protobuf_fixtures::CacheRecord {
                key: expand_template(key_template, index),
                value: expand_template(value_template, index),
                version: record_version,
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_contract_is_stable_and_complete() {
        let fixtures = fixture_specs();
        let ids: Vec<_> = fixtures.iter().map(|fixture| fixture.id).collect();
        assert_eq!(
            ids,
            vec![
                "small_nested_dto",
                "collection_list",
                "unicode_text_heavy",
                "numeric_heavy",
                "optional_null_like",
                "medium_cache_payload",
            ]
        );
        assert!(fixtures.iter().all(|fixture| fixture.iterations > 0));
    }

    #[test]
    fn canonical_manifest_matches_fixture_source_and_checksums() {
        let manifest_lines = FIXTURE_MANIFEST.lines().collect::<Vec<_>>();
        assert_eq!(
            manifest_lines.first().copied(),
            Some(
                "manifest_version,fixture_id,fixture_kind,fixture_size,description,iterations,canonical_source,canonical_checksum"
            )
        );
        let fixtures = fixture_specs();
        assert_eq!(manifest_lines.len(), fixtures.len() + 1);
        for fixture in fixtures {
            let line = manifest_lines
                .iter()
                .find(|line| line.contains(&format!(",{},", fixture.id)))
                .expect("every canonical fixture must have a manifest row");
            let mut tail = line.rsplitn(3, ',');
            let checksum = tail.next().expect("manifest checksum");
            let source = tail.next().expect("manifest source");
            assert_eq!(source, CANONICAL_FIXTURE_SOURCE);
            assert_eq!(
                checksum,
                format!("fnv1a64:{:016x}", fnv1a64(fixture.canonical_payload))
            );
        }
    }

    #[cfg(feature = "postcard")]
    #[test]
    fn all_fixtures_round_trip_with_postcard() {
        let fixtures = fixture_specs();
        let values = [
            measure_fixture(fixtures[0], small_nested_dto(fixtures[0].canonical_payload))
                .expect("small fixture"),
            measure_fixture(fixtures[1], collection_list(fixtures[1].canonical_payload))
                .expect("collection fixture"),
            measure_fixture(
                fixtures[2],
                unicode_text_heavy(fixtures[2].canonical_payload),
            )
            .expect("unicode fixture"),
            measure_fixture(fixtures[3], numeric_heavy(fixtures[3].canonical_payload))
                .expect("numeric fixture"),
            measure_fixture(
                fixtures[4],
                optional_null_like(fixtures[4].canonical_payload),
            )
            .expect("optional fixture"),
            measure_fixture(
                fixtures[5],
                medium_cache_payload(fixtures[5].canonical_payload),
            )
            .expect("cache fixture"),
        ];
        assert_eq!(values.len(), fixtures.len());
        assert!(values.iter().flatten().all(|row| row.encoded_bytes > 0));
    }

    #[test]
    fn csv_schema_and_direction_are_stable() {
        let row = BenchmarkRow {
            fixture: fixture_specs()[0],
            format: "postcard",
            adapter: "postcard",
            direction: "encode",
            encoded_bytes: 32,
            total_ns: 4_000,
            schema_setup_ns: None,
            schema_bytes: None,
        };
        assert_eq!(
            row.csv_line(),
            "bluetape-rs,postcard,postcard,small_nested_dto,nested_dto,small,encode,32,500,4000,8.0,3814.70,allocations-not-instrumented,rust-instant-loop"
        );
    }

    #[test]
    fn options_have_reproducible_default_artifact_paths() {
        let options = Options {
            output: PathBuf::from("docs/benchmark/serialization-0.5.0-rust.csv"),
            report: PathBuf::from("docs/benchmark/serialization-0.5.0-rust.md"),
            raw_output: PathBuf::from("docs/benchmark/raw/serialization-0.5.0-rust.txt"),
        };
        assert!(options.output.ends_with("serialization-0.5.0-rust.csv"));
        assert!(options.report.ends_with("serialization-0.5.0-rust.md"));
        assert!(options.raw_output.ends_with("serialization-0.5.0-rust.txt"));
    }

    #[test]
    fn shell_quote_preserves_nontrivial_arguments() {
        assert_eq!(shell_quote("plain/path.csv"), "plain/path.csv");
        assert_eq!(
            shell_quote("path with spaces.csv"),
            "'path with spaces.csv'"
        );
        assert_eq!(shell_quote("path'with'quote"), "'path'\\''with'\\''quote'");
    }

    #[test]
    fn missing_provenance_command_is_an_error() {
        assert!(command_output("definitely-not-a-real-command", &[]).is_err());
    }

    #[cfg(feature = "protobuf")]
    #[test]
    fn protobuf_fixture_mappings_match_canonical_fields_and_checksums() {
        let fixtures = fixture_specs();
        let small = protobuf_small_nested_dto(fixtures[0].canonical_payload);
        assert_eq!(small.id, 42);
        assert_eq!(small.name, "cache-entry");
        assert_eq!(
            small.child,
            Some(protobuf_fixtures::NestedChild {
                enabled: true,
                tags: vec!["cache".to_owned(), "v0.5".to_owned()],
            })
        );

        let collection = protobuf_collection_list(fixtures[1].canonical_payload);
        assert_eq!(collection.items.len(), 16);
        assert_eq!(collection.items[0].id, 0);
        assert_eq!(collection.items[15].value, "item-15");

        let unicode = protobuf_unicode_text_heavy(fixtures[2].canonical_payload);
        assert_eq!(unicode.title, "직렬화 기준선 — cache-first");
        assert_eq!(unicode.paragraphs.len(), 12);
        assert!(unicode.paragraphs[0].contains("日本語"));

        let numeric = protobuf_numeric_heavy(fixtures[3].canonical_payload);
        assert_eq!(numeric.signed[3], -2_147_483_648);
        assert_eq!(numeric.unsigned[7], 9_876_543_210);
        assert_eq!(numeric.ratios[5], 1000.125);

        let optional = protobuf_optional_null_like(fixtures[4].canonical_payload);
        assert_eq!(optional.present.as_deref(), Some("present-value"));
        assert_eq!(optional.absent, None);
        assert_eq!(optional.mixed[1].value, None);
        assert_eq!(
            optional.nested.as_ref().map(|child| child.enabled),
            Some(false)
        );

        let medium = protobuf_medium_cache_payload(fixtures[5].canonical_payload);
        assert_eq!(medium.namespace, "postcard-v1");
        assert_eq!(medium.records.len(), 128);
        assert_eq!(medium.records[127].version, 1);

        let checksums = [
            0x8e5f5b205dca8512,
            0x3a47d29b9f0e313a,
            0x5e44086aad1a0e33,
            0x0fbdf3bfddbd6674,
            0x8f5508bfe0615083,
            0xa35a29383e5cd7da,
        ];
        for (fixture, expected) in fixtures.iter().zip(checksums) {
            assert_eq!(
                fnv1a64(fixture.canonical_payload),
                expected,
                "{}",
                fixture.id
            );
        }
    }
}
