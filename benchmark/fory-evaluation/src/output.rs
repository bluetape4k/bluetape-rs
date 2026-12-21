use crate::{EvaluationMode, FixtureDirection, MatrixRow, ProbeStatus, RunMetadata};
use std::collections::BTreeMap;

/// 후속 Fory benchmark output이 공유할 CSV header입니다.
pub const CSV_HEADER: &str = "ecosystem,format,adapter,mode,fixture_id,fixture_kind,fixture_size,direction,encoded_bytes,iterations,total_ns,ns_op,throughput_mib_s,setup_ns,allocation_note,timing_provenance";

/// 아직 실행하지 않은 capability를 성공으로 오인하지 않는 artifact 상태입니다.
pub const BLOCKED_ARTIFACT_STATUS: &str = "BLOCKED";

/// 정렬된 표본에서 승인된 nearest-rank percentile을 계산합니다.
///
/// `percentile`은 1부터 100 사이의 정수 백분위수이며, rank는
/// `ceil(percentile * n / 100) - 1` 규칙으로 선택합니다.
pub fn nearest_rank(values: impl IntoIterator<Item = u128>, percentile: u32) -> Option<u128> {
    if !(1..=100).contains(&percentile) {
        return None;
    }
    let mut values = values.into_iter().collect::<Vec<_>>();
    if values.is_empty() {
        return None;
    }
    values.sort_unstable();
    let rank = (percentile as usize * values.len()).div_ceil(100);
    values.get(rank.saturating_sub(1)).copied()
}

/// 한 generation의 mode 상태와 timing provenance입니다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvaluationSummary<'a> {
    /// native Rust probe 상태입니다.
    pub native_status: ProbeStatus,
    /// xlang object probe 상태입니다.
    pub xlang_status: ProbeStatus,
    /// Fory IDL probe 상태입니다.
    pub idl_status: ProbeStatus,
    /// decoded/resource budget observability status입니다.
    pub budget_status: ProbeStatus,
    /// warm-up 횟수입니다.
    pub warmup_iterations: u32,
    /// measured sample 수입니다.
    pub measured_samples: u32,
    /// generation 전체 elapsed nanoseconds입니다.
    pub generation_ns: u128,
    /// blocked/deferred 이유입니다.
    pub reason: &'a str,
}

/// fixture/direction별 measured sample의 provenance입니다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeasurementSample {
    /// Fory mode입니다.
    pub mode: EvaluationMode,
    /// canonical fixture ID입니다.
    pub fixture_id: String,
    /// encode/decode 방향입니다.
    pub direction: FixtureDirection,
    /// measured payload bytes입니다.
    pub encoded_bytes: u64,
    /// steady-state loop 반복 횟수입니다.
    pub iterations: u32,
    /// sample index입니다.
    pub sample_index: u32,
    /// 반복 loop 전체 nanoseconds입니다.
    pub total_ns: u128,
    /// builder와 registration setup nanoseconds입니다.
    pub setup_ns: u128,
}

/// typed row를 deterministic CSV 한 행으로 렌더링합니다.
pub fn render_matrix_row(row: &MatrixRow) -> String {
    let encoded_bytes = row
        .encoded_bytes
        .map_or_else(String::new, |bytes| bytes.to_string());
    let total_ns = row
        .total_ns
        .map_or_else(String::new, |total_ns| total_ns.to_string());
    let ns_op = row
        .total_ns
        .filter(|_| row.iterations > 0)
        .map_or_else(String::new, |total_ns| {
            format!("{:.1}", total_ns as f64 / f64::from(row.iterations))
        });
    let throughput = row
        .total_ns
        .zip(row.encoded_bytes)
        .filter(|(total_ns, _)| row.iterations > 0 && *total_ns > 0)
        .map_or_else(String::new, |(total_ns, encoded_bytes)| {
            let ns_op = total_ns as f64 / f64::from(row.iterations);
            format!(
                "{:.2}",
                encoded_bytes as f64 / ns_op * 1_000_000_000.0 / (1024.0 * 1024.0)
            )
        });
    let setup_ns = row
        .setup_ns
        .map_or_else(String::new, |setup_ns| setup_ns.to_string());
    let fields = [
        row.ecosystem.as_str(),
        row.format.as_str(),
        row.adapter.as_str(),
        &row.mode.to_string(),
        row.fixture_id.as_str(),
        row.fixture_kind.as_str(),
        row.fixture_size.as_str(),
        &row.direction.to_string(),
        encoded_bytes.as_str(),
        &row.iterations.to_string(),
        total_ns.as_str(),
        ns_op.as_str(),
        throughput.as_str(),
        setup_ns.as_str(),
        row.allocation_note.as_str(),
        row.timing_provenance.as_str(),
    ];
    fields
        .iter()
        .map(|field| csv_field(field))
        .collect::<Vec<_>>()
        .join(",")
}

fn csv_field(field: &str) -> String {
    if field
        .chars()
        .any(|character| matches!(character, ',' | '"' | '\n' | '\r'))
    {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_owned()
    }
}

fn json_string(value: &str) -> String {
    value
        .chars()
        .flat_map(|character| match character {
            '"' => ['\\', '"'].into_iter().collect::<Vec<_>>(),
            '\\' => ['\\', '\\'].into_iter().collect::<Vec<_>>(),
            '\n' => ['\\', 'n'].into_iter().collect::<Vec<_>>(),
            '\r' => ['\\', 'r'].into_iter().collect::<Vec<_>>(),
            '\t' => ['\\', 't'].into_iter().collect::<Vec<_>>(),
            character => [character].into_iter().collect::<Vec<_>>(),
        })
        .collect()
}

fn render_provenance_lines(metadata: &RunMetadata) -> String {
    format!(
        "repository_commit: {}\nrustc: {}\ncargo: {}\nplatform: {}\ncpu_model: {}\ntimestamp_unix: {}\ncommand: {}\n",
        metadata.repository_commit.replace('\n', " | "),
        metadata.rustc.replace('\n', " | "),
        metadata.cargo.replace('\n', " | "),
        metadata.platform.replace('\n', " | "),
        metadata.cpu_model.replace('\n', " | "),
        metadata.timestamp_unix,
        metadata.command.replace('\n', " | "),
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
        "# Fory evaluation\n\nstatus: BLOCKED\nreason: {reason}\nbenchmark_version: {}\nfory_version: {}\nfixture_manifest_version: {}\ncanonical_source_digest: {}\nfixture_manifest_digest: {}\n{provenance}native_rust_status: {native_status}\nxlang_object_status: {xlang_status}\nfory_idl_status: {idl_status}\nbudget_status: {budget_status}\nmeasurement_schema: ecosystem,format,adapter,mode,fixture_id,fixture_kind,fixture_size,direction,encoded_bytes,iterations,total_ns,ns_op,throughput_mib_s,setup_ns,allocation_note,timing_provenance\nwarmup_iterations: {warmup_iterations}\nmeasured_samples: {measured_samples}\ngeneration_ns: {generation_ns}\n",
        metadata.benchmark_version,
        metadata.fory_version,
        metadata.fixture_manifest_version,
        metadata.canonical_source_digest,
        metadata.fixture_manifest_digest,
        provenance = render_provenance_lines(metadata),
        reason = summary.reason,
        native_status = summary.native_status,
        xlang_status = summary.xlang_status,
        idl_status = summary.idl_status,
        budget_status = summary.budget_status,
        warmup_iterations = summary.warmup_iterations,
        measured_samples = summary.measured_samples,
        generation_ns = summary.generation_ns,
    )
}

/// mode별 measured sample과 provenance를 raw artifact로 기록합니다.
pub fn render_evaluation_raw(
    metadata: &RunMetadata,
    samples: &[MeasurementSample],
    reason: &str,
) -> String {
    let mut output = format!(
        "status=BLOCKED\nreason={reason}\nsource_digest={}\nmanifest_digest={}\n{provenance}mode,fixture_id,direction,sample_index,encoded_bytes,iterations,total_ns,ns_op,throughput_mib_s,setup_ns\n",
        metadata.canonical_source_digest,
        metadata.fixture_manifest_digest,
        reason = json_string(reason),
        provenance = render_provenance_lines(metadata),
    );
    for sample in samples {
        output.push_str(&format_sample(sample));
    }
    output.push_str("\n# Summary statistics\nmode,fixture_id,direction,count,min_ns,median_ns,p95_ns,max_ns,setup_ns\n");
    if samples.is_empty() {
        output.push_str("no-samples\n");
        return output;
    }
    let mut groups =
        BTreeMap::<(EvaluationMode, String, FixtureDirection), Vec<&MeasurementSample>>::new();
    for sample in samples {
        groups
            .entry((sample.mode, sample.fixture_id.clone(), sample.direction))
            .or_default()
            .push(sample);
    }
    for ((mode, fixture_id, direction), mut group) in groups {
        group.sort_by_key(|sample| sample.total_ns);
        let values = group
            .iter()
            .map(|sample| sample.total_ns)
            .collect::<Vec<_>>();
        let median = nearest_rank(values.iter().copied(), 50).expect("non-empty sample group");
        let p95 = nearest_rank(values.iter().copied(), 95).expect("non-empty sample group");
        let setup_ns = group[0].setup_ns;
        output.push_str(&format!(
            "{mode},{fixture_id},{direction},{},{},{},{},{},{}\n",
            values.len(),
            values[0],
            median,
            p95,
            values[values.len() - 1],
            setup_ns,
            mode = csv_field(&mode.to_string()),
            fixture_id = csv_field(&fixture_id),
            direction = csv_field(&direction.to_string()),
        ));
    }
    output
}

fn format_sample(sample: &MeasurementSample) -> String {
    let (ns_op, throughput) = if sample.iterations == 0 {
        (String::new(), String::new())
    } else {
        let ns_op = sample.total_ns as f64 / f64::from(sample.iterations);
        let throughput = sample.encoded_bytes as f64 / ns_op * 1_000_000_000.0 / (1024.0 * 1024.0);
        (format!("{ns_op:.1}"), format!("{throughput:.2}"))
    };
    format!(
        "{},{},{},{},{},{},{},{},{},{}\n",
        csv_field(&sample.mode.to_string()),
        csv_field(&sample.fixture_id),
        csv_field(&sample.direction.to_string()),
        sample.sample_index,
        sample.encoded_bytes,
        sample.iterations,
        sample.total_ns,
        ns_op,
        throughput,
        sample.setup_ns,
    )
}

/// 실행 결과 manifest를 JSON으로 기록합니다.
pub fn render_evaluation_manifest(
    metadata: &RunMetadata,
    summary: &EvaluationSummary<'_>,
) -> String {
    format!(
        "{{\n  \"status\": \"BLOCKED\",\n  \"reason\": \"{reason}\",\n  \"benchmark_version\": \"{benchmark_version}\",\n  \"fory_version\": \"{fory_version}\",\n  \"native_rust_status\": \"{native_status}\",\n  \"xlang_object_status\": \"{xlang_status}\",\n  \"fory_idl_status\": \"{idl_status}\",\n  \"budget_status\": \"{budget_status}\",\n  \"measurement_schema\": \"fory-matrix-v2\",\n  \"warmup_iterations\": {warmup_iterations},\n  \"measured_samples\": {measured_samples},\n  \"repository_commit\": \"{repository_commit}\",\n  \"rustc\": \"{rustc}\",\n  \"cargo\": \"{cargo}\",\n  \"platform\": \"{platform}\",\n  \"cpu_model\": \"{cpu_model}\",\n  \"timestamp_unix\": {timestamp_unix},\n  \"command\": \"{command}\",\n  \"canonical_source_digest\": \"{source_digest}\",\n  \"fixture_manifest_digest\": \"{manifest_digest}\"\n}}\n",
        reason = json_string(summary.reason),
        benchmark_version = json_string(&metadata.benchmark_version),
        fory_version = json_string(&metadata.fory_version),
        native_status = json_string(&summary.native_status.to_string()),
        xlang_status = json_string(&summary.xlang_status.to_string()),
        idl_status = json_string(&summary.idl_status.to_string()),
        budget_status = json_string(&summary.budget_status.to_string()),
        warmup_iterations = summary.warmup_iterations,
        measured_samples = summary.measured_samples,
        repository_commit = json_string(&metadata.repository_commit),
        rustc = json_string(&metadata.rustc),
        cargo = json_string(&metadata.cargo),
        platform = json_string(&metadata.platform),
        cpu_model = json_string(&metadata.cpu_model),
        timestamp_unix = metadata.timestamp_unix,
        command = json_string(&metadata.command),
        source_digest = json_string(&metadata.canonical_source_digest),
        manifest_digest = json_string(&metadata.fixture_manifest_digest),
    )
}

/// IDL probe가 deferred인 동안 생성하는 명시적 blocked CSV입니다.
pub fn render_blocked_csv(reason: &str) -> String {
    format!(
        "status,reason\n{},{}\n",
        csv_field(BLOCKED_ARTIFACT_STATUS),
        csv_field(reason)
    )
}

/// 실행하지 않은 benchmark를 성공으로 보이지 않게 하는 report입니다.
pub fn render_blocked_report(metadata: &RunMetadata, reason: &str) -> String {
    format!(
        "# Fory evaluation\n\nstatus: {BLOCKED_ARTIFACT_STATUS}\nreason: {reason}\nbenchmark_version: {}\nfory_version: {}\nfixture_manifest_version: {}\ncanonical_source_digest: {}\nfixture_manifest_digest: {}\n{provenance}",
        metadata.benchmark_version,
        metadata.fory_version,
        metadata.fixture_manifest_version,
        metadata.canonical_source_digest,
        metadata.fixture_manifest_digest,
        reason = reason.replace('\n', " | "),
        provenance = render_provenance_lines(metadata),
    )
}

/// 원시 artifact에도 상태와 provenance를 남깁니다.
pub fn render_blocked_raw(metadata: &RunMetadata, reason: &str) -> String {
    format!(
        "status={BLOCKED_ARTIFACT_STATUS}\nreason={reason}\nsource_digest={}\nmanifest_digest={}\n{provenance}",
        metadata.canonical_source_digest,
        metadata.fixture_manifest_digest,
        reason = json_string(reason),
        provenance = render_provenance_lines(metadata),
    )
}

/// 실행 단계에서 오류가 발생해도 재현 가능한 blocked manifest를 남깁니다.
pub fn render_blocked_manifest(metadata: &RunMetadata, reason: &str) -> String {
    format!(
        "{{\n  \"status\": \"{BLOCKED_ARTIFACT_STATUS}\",\n  \"reason\": \"{reason}\",\n  \"benchmark_version\": \"{benchmark_version}\",\n  \"fory_version\": \"{fory_version}\",\n  \"native_rust_status\": \"FAILED\",\n  \"xlang_object_status\": \"FAILED\",\n  \"fory_idl_status\": \"DEFERRED_NOT_PROBED\",\n  \"budget_status\": \"FAILED\",\n  \"warmup_iterations\": 0,\n  \"measured_samples\": 0,\n  \"generation_ns\": 0,\n  \"repository_commit\": \"{repository_commit}\",\n  \"rustc\": \"{rustc}\",\n  \"cargo\": \"{cargo}\",\n  \"platform\": \"{platform}\",\n  \"cpu_model\": \"{cpu_model}\",\n  \"timestamp_unix\": {timestamp_unix},\n  \"command\": \"{command}\",\n  \"canonical_source_digest\": \"{source_digest}\",\n  \"fixture_manifest_digest\": \"{manifest_digest}\"\n}}\n",
        reason = json_string(reason),
        benchmark_version = json_string(&metadata.benchmark_version),
        fory_version = json_string(&metadata.fory_version),
        repository_commit = json_string(&metadata.repository_commit),
        rustc = json_string(&metadata.rustc),
        cargo = json_string(&metadata.cargo),
        platform = json_string(&metadata.platform),
        cpu_model = json_string(&metadata.cpu_model),
        timestamp_unix = metadata.timestamp_unix,
        command = json_string(&metadata.command),
        source_digest = json_string(&metadata.canonical_source_digest),
        manifest_digest = json_string(&metadata.fixture_manifest_digest),
    )
}
