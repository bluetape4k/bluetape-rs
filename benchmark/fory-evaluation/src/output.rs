use crate::{EvaluationMode, MatrixRow, ProbeStatus, RunMetadata};

/// 후속 Fory benchmark output이 공유할 CSV header입니다.
pub const CSV_HEADER: &str =
    "ecosystem,format,adapter,mode,fixture_id,fixture_kind,fixture_size,direction,encoded_bytes";

/// 아직 실행하지 않은 capability를 성공으로 오인하지 않는 artifact 상태입니다.
pub const BLOCKED_ARTIFACT_STATUS: &str = "BLOCKED";

/// 한 generation의 mode 상태와 timing provenance입니다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvaluationSummary<'a> {
    /// native Rust probe 상태입니다.
    pub native_status: ProbeStatus,
    /// xlang object probe 상태입니다.
    pub xlang_status: ProbeStatus,
    /// Fory IDL probe 상태입니다.
    pub idl_status: ProbeStatus,
    /// warm-up 횟수입니다.
    pub warmup_iterations: u32,
    /// measured sample 수입니다.
    pub measured_samples: u32,
    /// generation 전체 elapsed nanoseconds입니다.
    pub generation_ns: u128,
    /// blocked/deferred 이유입니다.
    pub reason: &'a str,
}

/// typed row를 deterministic CSV 한 행으로 렌더링합니다.
pub fn render_matrix_row(row: &MatrixRow) -> String {
    format!(
        "{},{},{},{},{},{},{},{},{}",
        row.ecosystem,
        row.format,
        row.adapter,
        row.mode,
        row.fixture_id,
        row.fixture_kind,
        row.fixture_size,
        row.direction,
        row.encoded_bytes
            .map_or_else(|| "".to_owned(), |bytes| bytes.to_string())
    )
}

/// 측정된 matrix row를 deterministic CSV artifact로 렌더링합니다.
pub fn render_matrix_csv(rows: &[MatrixRow]) -> String {
    let mut output = String::from(CSV_HEADER);
    output.push('\n');
    for row in rows {
        output.push_str(&render_matrix_row(row));
        output.push('\n');
    }
    output
}

/// native/xlang 측정과 IDL deferred 판정을 함께 기록하는 report입니다.
pub fn render_evaluation_report(metadata: &RunMetadata, summary: &EvaluationSummary<'_>) -> String {
    format!(
        "# Fory evaluation\n\nstatus: BLOCKED\nreason: {reason}\nbenchmark_version: {}\nfory_version: {}\nfixture_manifest_version: {}\ncanonical_source_digest: {}\nfixture_manifest_digest: {}\nnative_rust_status: {native_status}\nxlang_object_status: {xlang_status}\nfory_idl_status: {idl_status}\nwarmup_iterations: {warmup_iterations}\nmeasured_samples: {measured_samples}\ngeneration_ns: {generation_ns}\n",
        metadata.benchmark_version,
        metadata.fory_version,
        metadata.fixture_manifest_version,
        metadata.canonical_source_digest,
        metadata.fixture_manifest_digest,
        reason = summary.reason,
        native_status = summary.native_status,
        xlang_status = summary.xlang_status,
        idl_status = summary.idl_status,
        warmup_iterations = summary.warmup_iterations,
        measured_samples = summary.measured_samples,
        generation_ns = summary.generation_ns,
    )
}

/// mode별 measured sample과 provenance를 raw artifact로 기록합니다.
pub fn render_evaluation_raw(
    metadata: &RunMetadata,
    samples: &[(EvaluationMode, u128)],
    reason: &str,
) -> String {
    let mut output = format!(
        "status=BLOCKED\nreason={reason}\nsource_digest={}\nmanifest_digest={}\nmode,elapsed_ns\n",
        metadata.canonical_source_digest, metadata.fixture_manifest_digest,
    );
    for (mode, elapsed_ns) in samples {
        output.push_str(&format!("{mode},{elapsed_ns}\n"));
    }
    output
}

/// 실행 결과 manifest를 JSON으로 기록합니다.
pub fn render_evaluation_manifest(
    metadata: &RunMetadata,
    native_status: ProbeStatus,
    xlang_status: ProbeStatus,
    idl_status: ProbeStatus,
    reason: &str,
) -> String {
    format!(
        "{{\n  \"status\": \"BLOCKED\",\n  \"reason\": \"{reason}\",\n  \"benchmark_version\": \"{}\",\n  \"fory_version\": \"{}\",\n  \"native_rust_status\": \"{native_status}\",\n  \"xlang_object_status\": \"{xlang_status}\",\n  \"fory_idl_status\": \"{idl_status}\",\n  \"canonical_source_digest\": \"{}\",\n  \"fixture_manifest_digest\": \"{}\"\n}}\n",
        metadata.benchmark_version,
        metadata.fory_version,
        metadata.canonical_source_digest,
        metadata.fixture_manifest_digest,
    )
}

/// IDL probe가 deferred인 동안 생성하는 명시적 blocked CSV입니다.
pub fn render_blocked_csv(reason: &str) -> String {
    format!("status,reason\n{BLOCKED_ARTIFACT_STATUS},{reason}\n")
}

/// 실행하지 않은 benchmark를 성공으로 보이지 않게 하는 report입니다.
pub fn render_blocked_report(metadata: &RunMetadata, reason: &str) -> String {
    format!(
        "# Fory evaluation\n\nstatus: {BLOCKED_ARTIFACT_STATUS}\nreason: {reason}\nbenchmark_version: {}\nfory_version: {}\nfixture_manifest_version: {}\ncanonical_source_digest: {}\nfixture_manifest_digest: {}\n",
        metadata.benchmark_version,
        metadata.fory_version,
        metadata.fixture_manifest_version,
        metadata.canonical_source_digest,
        metadata.fixture_manifest_digest,
    )
}

/// 원시 artifact에도 상태와 provenance를 남깁니다.
pub fn render_blocked_raw(metadata: &RunMetadata, reason: &str) -> String {
    format!(
        "status={BLOCKED_ARTIFACT_STATUS}\nreason={reason}\nsource_digest={}\nmanifest_digest={}\n",
        metadata.canonical_source_digest, metadata.fixture_manifest_digest,
    )
}
