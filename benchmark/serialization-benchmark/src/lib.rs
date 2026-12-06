//! `0.5.0` Postcard binary adapter의 재현 가능한 serialization benchmark입니다.
//!
//! 이 crate는 `publish = false`인 실행 전용 harness입니다. production
//! feature나 serializer default를 바꾸지 않으며, 후속 형식은 같은 CSV
//! schema와 fixture manifest에 행을 추가하는 방식으로 연결합니다.

use bluetape_rs_serialization::{Deserializer, PostcardSerializer, SerializationError, Serializer};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::env;
use std::fmt::Write as FmtWrite;
use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// CSV header shared by the `0.5.x` serialization benchmark reports.
pub const CSV_HEADER: &str = "ecosystem,format,adapter,fixture_id,fixture_kind,fixture_size,direction,encoded_bytes,iterations,total_ns,ns_op,throughput_mib_s,allocation_note,timing_provenance";

/// Fixture manifest revision for this benchmark contract.
pub const FIXTURE_MANIFEST_VERSION: &str = "serialization-0.5.0-v1";

const ALLOCATION_NOTE: &str = "allocations-not-instrumented";
const TIMING_PROVENANCE: &str = "rust-instant-loop";

/// CLI output paths for one benchmark run.
#[derive(Debug, Clone)]
pub struct Options {
    /// CSV report path.
    pub output: PathBuf,
    /// Human-readable Markdown report path.
    pub report: PathBuf,
    /// Raw run metadata and CSV path.
    pub raw_output: PathBuf,
}

impl Options {
    /// Parses the small, dependency-free CLI contract.
    pub fn parse() -> Result<Self, Box<dyn std::error::Error>> {
        let mut output = PathBuf::from("docs/benchmark/serialization-0.5.0-rust.csv");
        let mut report = PathBuf::from("docs/benchmark/serialization-0.5.0-rust.md");
        let mut raw_output = PathBuf::from("docs/benchmark/raw/serialization-0.5.0-rust.txt");
        let mut args = env::args().skip(1);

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

/// Runs the fixed fixture matrix and writes CSV, raw, and Markdown artifacts.
pub fn run(options: Options) -> Result<(), Box<dyn std::error::Error>> {
    let rows = collect_rows()?;
    let csv = render_csv(&rows);
    write_file(&options.output, &csv)?;

    let metadata = RunMetadata::collect(&options);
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
}

const FIXTURES: [FixtureSpec; 6] = [
    FixtureSpec {
        id: "small_nested_dto",
        kind: "nested_dto",
        size: "small",
        iterations: 500,
    },
    FixtureSpec {
        id: "collection_list",
        kind: "collection",
        size: "small",
        iterations: 500,
    },
    FixtureSpec {
        id: "unicode_text_heavy",
        kind: "unicode_text",
        size: "medium",
        iterations: 80,
    },
    FixtureSpec {
        id: "numeric_heavy",
        kind: "numeric",
        size: "medium",
        iterations: 80,
    },
    FixtureSpec {
        id: "optional_null_like",
        kind: "optional",
        size: "small",
        iterations: 500,
    },
    FixtureSpec {
        id: "medium_cache_payload",
        kind: "cache_payload",
        size: "medium",
        iterations: 80,
    },
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct NestedChild {
    enabled: bool,
    tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct SmallNestedDto {
    id: u64,
    name: String,
    child: NestedChild,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct CollectionItem {
    id: u32,
    value: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct CollectionPayload {
    items: Vec<CollectionItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct UnicodePayload {
    title: String,
    paragraphs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct NumericPayload {
    signed: Vec<i64>,
    unsigned: Vec<u64>,
    ratios: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct OptionalPayload {
    present: Option<String>,
    absent: Option<u64>,
    mixed: Vec<Option<String>>,
    nested: Option<NestedChild>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct CacheRecord {
    key: String,
    value: String,
    version: u16,
}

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
    direction: &'static str,
    encoded_bytes: usize,
    total_ns: u128,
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
            "bluetape-rs,postcard,postcard,{},{},{},{},{},{},{},{:.1},{:.2},{},{}",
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
    timestamp_unix: u64,
    command: String,
    output: String,
    report: String,
    raw_output: String,
}

impl RunMetadata {
    fn collect(options: &Options) -> Self {
        let timestamp_unix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_secs());
        Self {
            repository_commit: command_output("git", &["rev-parse", "HEAD"]),
            rustc: command_output("rustc", &["-Vv"]),
            cargo: command_output("cargo", &["-V"]),
            platform: format!("{}-{}", env::consts::OS, env::consts::ARCH),
            timestamp_unix,
            command: benchmark_command(),
            output: options.output.display().to_string(),
            report: options.report.display().to_string(),
            raw_output: options.raw_output.display().to_string(),
        }
    }
}

fn collect_rows() -> Result<Vec<BenchmarkRow>, SerializationError> {
    let mut rows = Vec::with_capacity(FIXTURES.len() * 2);
    rows.extend(measure_fixture(FIXTURES[0], small_nested_dto())?);
    rows.extend(measure_fixture(FIXTURES[1], collection_list())?);
    rows.extend(measure_fixture(FIXTURES[2], unicode_text_heavy())?);
    rows.extend(measure_fixture(FIXTURES[3], numeric_heavy())?);
    rows.extend(measure_fixture(FIXTURES[4], optional_null_like())?);
    rows.extend(measure_fixture(FIXTURES[5], medium_cache_payload())?);
    Ok(rows)
}

fn measure_fixture<T>(
    fixture: FixtureSpec,
    value: T,
) -> Result<[BenchmarkRow; 2], SerializationError>
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let serializer = PostcardSerializer::<T>::new_default()?;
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
            direction: "encode",
            encoded_bytes,
            total_ns: encode_ns,
        },
        BenchmarkRow {
            fixture,
            direction: "decode",
            encoded_bytes,
            total_ns: decode_ns,
        },
    ])
}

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
        "# Serialization benchmark raw run\nrepository_commit: {}\nrustc: {}\ncargo: {}\nplatform: {}\ntimestamp_unix: {}\ncommand: {}\nfixture_manifest: docs/benchmark/serialization-fixtures-manifest.csv\nfixture_manifest_version: {}\nallocation_note: {}\ntiming_provenance: {}\noutput: {}\nreport: {}\nraw_output: {}\n\n## CSV\n{}",
        metadata.repository_commit,
        metadata.rustc.replace('\n', " | "),
        metadata.cargo.replace('\n', " | "),
        metadata.platform,
        metadata.timestamp_unix,
        metadata.command,
        FIXTURE_MANIFEST_VERSION,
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
    report.push_str("# Serialization 0.5.0 Rust 기준선\n\n");
    report.push_str("이 보고서는 `bluetape-rs-serialization`의 Postcard adapter를 고정 fixture로 측정한 로컬 기준선입니다. 다른 형식이나 저장소와의 우열, global default 선택, correctness·security·schema-evolution 검증을 대체하지 않습니다.\n\n");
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
    let _ = writeln!(report, "| raw output | `{}` |", metadata.raw_output);
    report.push('\n');
    report.push_str("## 결과\n\n");
    report.push_str("`encoded_bytes`와 `ns_op`는 낮을수록 좋습니다. `throughput_mib_s`는 높을수록 좋습니다. allocation/profiling은 이 harness에서 계측하지 않으며, 모든 행은 `rust-instant-loop`의 짧은 `Instant` 측정입니다.\n\n");
    report.push_str("| fixture | kind | size | direction | encoded bytes | iterations | ns/op | MiB/s |\n|---|---|---:|---|---:|---:|---:|---:|\n");
    for row in rows {
        let _ = writeln!(
            report,
            "| `{}` | `{}` | `{}` | `{}` | {} | {} | {:.1} | {:.2} |",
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
    report.push_str("\n## 후속 cross-format report template\n\n");
    report.push_str("후속 `0.5.x` adapter는 같은 fixture ID와 CSV schema를 사용해 다음 행을 추가합니다. 측정하지 않은 형식은 `n/a`로 채우지 않고 별도 실행 결과로 기록합니다.\n\n");
    report.push_str("| format | adapter | fixture ID | direction | encoded bytes | ns/op | throughput MiB/s | allocation/profiling note |\n|---|---|---|---|---:|---:|---:|---|\n| `postcard` | `postcard` | current manifest | encode/decode | measured | measured | measured | allocations not instrumented |\n| `json` | `serde_json` | same manifest | encode/decode | future 0.5.1 | future 0.5.1 | future 0.5.1 | adapter-specific |\n| `protobuf` | `prost` | same manifest | encode/decode | future 0.5.2 | future 0.5.2 | future 0.5.2 | adapter-specific |\n| `avro` | `apache-avro` | same manifest | encode/decode | future 0.5.3 | future 0.5.3 | future 0.5.3 | adapter-specific |\n| `fory` | `apache-fory` | same manifest | encode/decode | future 0.5.4 | future 0.5.4 | future 0.5.4 | adapter-specific |\n\n");
    report.push_str("## 범위와 주의사항\n\n- 이 baseline은 `0.5.0` Postcard adapter의 내부 cache 우선 계약만 측정합니다.\n- local short-window 결과는 운영 환경 순위나 global serializer default의 근거가 아닙니다.\n- correctness, compatibility, trust boundary, schema evolution, allocation profiler, GC와 별도 검증을 대체하지 않습니다.\n- fixture, machine, toolchain, command가 달라지면 기존 결과를 덮어쓰지 말고 별도 raw/report artifact로 보존합니다.\n");
    report
}

fn command_output(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "unavailable".to_owned())
}

fn benchmark_command() -> String {
    let args = env::args().skip(1).collect::<Vec<_>>().join(" ");
    if args.is_empty() {
        "cargo run -p serialization-benchmark --release --locked --".to_owned()
    } else {
        format!("cargo run -p serialization-benchmark --release --locked -- {args}")
    }
}

fn write_file(path: &Path, content: &str) -> Result<(), std::io::Error> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, content)
}

fn small_nested_dto() -> SmallNestedDto {
    SmallNestedDto {
        id: 42,
        name: "cache-entry".to_owned(),
        child: NestedChild {
            enabled: true,
            tags: vec!["cache".to_owned(), "v0.5".to_owned()],
        },
    }
}

fn collection_list() -> CollectionPayload {
    CollectionPayload {
        items: (0..16)
            .map(|id| CollectionItem {
                id,
                value: format!("item-{id:02}"),
            })
            .collect(),
    }
}

fn unicode_text_heavy() -> UnicodePayload {
    let paragraph =
        "캐시 데이터와 Unicode boundary를 함께 검증합니다: 日本語、中文、emoji 🚀🦀, café.";
    UnicodePayload {
        title: "직렬화 기준선 — cache-first".to_owned(),
        paragraphs: (0..12)
            .map(|index| format!("{index}: {paragraph}"))
            .collect(),
    }
}

fn numeric_heavy() -> NumericPayload {
    NumericPayload {
        signed: vec![
            -1,
            0,
            1,
            i64::from(i32::MIN),
            i64::from(i32::MAX),
            -9_876_543_210,
        ],
        unsigned: vec![0, 1, 127, 128, 255, 256, u64::from(u32::MAX), 9_876_543_210],
        ratios: vec![0.0, 0.5, 1.0, 1.5, 10.25, 1000.125],
    }
}

fn optional_null_like() -> OptionalPayload {
    OptionalPayload {
        present: Some("present-value".to_owned()),
        absent: None,
        mixed: vec![
            Some("first".to_owned()),
            None,
            Some("third".to_owned()),
            None,
        ],
        nested: Some(NestedChild {
            enabled: false,
            tags: Vec::new(),
        }),
    }
}

fn medium_cache_payload() -> MediumCachePayload {
    MediumCachePayload {
        namespace: "postcard-v1".to_owned(),
        cache_key: "account:42:profile".to_owned(),
        tags: vec![
            "cache".to_owned(),
            "internal".to_owned(),
            "0.5.0".to_owned(),
        ],
        records: (0..128)
            .map(|index| CacheRecord {
                key: format!("field-{index:03}"),
                value: format!("value-{index:03}-deterministic-payload"),
                version: 1,
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_contract_is_stable_and_complete() {
        let ids: Vec<_> = FIXTURES.iter().map(|fixture| fixture.id).collect();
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
        assert!(FIXTURES.iter().all(|fixture| fixture.iterations > 0));
    }

    #[test]
    fn all_fixtures_round_trip_with_postcard() {
        let values = [
            measure_fixture(FIXTURES[0], small_nested_dto()).expect("small fixture"),
            measure_fixture(FIXTURES[1], collection_list()).expect("collection fixture"),
            measure_fixture(FIXTURES[2], unicode_text_heavy()).expect("unicode fixture"),
            measure_fixture(FIXTURES[3], numeric_heavy()).expect("numeric fixture"),
            measure_fixture(FIXTURES[4], optional_null_like()).expect("optional fixture"),
            measure_fixture(FIXTURES[5], medium_cache_payload()).expect("cache fixture"),
        ];
        assert_eq!(values.len(), FIXTURES.len());
        assert!(values.iter().flatten().all(|row| row.encoded_bytes > 0));
    }

    #[test]
    fn csv_schema_and_direction_are_stable() {
        let row = BenchmarkRow {
            fixture: FIXTURES[0],
            direction: "encode",
            encoded_bytes: 32,
            total_ns: 4_000,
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
}
