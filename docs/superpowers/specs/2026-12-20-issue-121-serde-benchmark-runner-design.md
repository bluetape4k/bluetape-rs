# Issue #121 SerDe benchmark runner 설계

## 목표와 범위

이 이슈는 #120에서 고정한 JSONL fixture, manifest, scenario matrix를 Rust
benchmark-only harness가 소비하고, Rust의 네 가지 concrete adapter에 대해
동일한 0.5.5 result contract와 재현 가능한 raw artifact를 생성하도록 한다.
기존 `serialization-0.5.0-v1` TSV runner와 0.5.0/0.5.2/0.5.3 결과물은
변경하지 않는다. Go/JVM runner를 이 저장소에 복사하지 않으며, 실제 명령과
현재 blocker를 문서에 남긴다. crate publish, tag, GitHub Release, #122
추천 보고서는 이 이슈의 범위가 아니다.

## 설계 결정

### 1. Legacy 경계와 새 모듈

현재 `benchmark/serialization-benchmark/src/lib.rs`의 기존 `Options`, `run`,
six-fixture constructor, old CSV/raw/report renderer는 그대로 유지한다. 새
계약은 `cross_repo` 모듈로 격리하고 `main.rs`가 다음 두 경로를 dispatch한다.

- 기본 인자: 기존 0.5.x runner
- `--contract-smoke --output-dir <repo-relative-dir>`: 새 contract runner
- 내부 `--contract-worker --mapping <id> --repetition-index 1..=3`: public
  smoke가 실행하는 한 번의 독립 measurement process

`cross_repo`는 다음 책임으로 나눈다.

| 모듈 | 책임 |
|---|---|
| `contract.rs` | JSONL duplicate-key/NFC/schema validator, manifest·matrix parser, SHA-256과 matrix-cell ID |
| `fixtures.rs` | 9개 fixture의 typed conformance와 absent/null·schema truth table |
| `adapter.rs` | feature별 concrete adapter selection과 typed encode/decode bridge |
| `measurement.rs` | warmup, 3개 timed stage 합, correctness-only row, 16 MiB 사전 제한 |
| `artifact.rs` | repository-relative path, staging, redaction, raw/hash 검증, atomic marker |
| `output.rs` | result CSV, metadata, conformance JSON, report/blocker 문서 |

모든 helper는 benchmark crate 내부 또는 `pub(crate)` 경계에 두고 production
crate에는 새 API를 추가하지 않는다.

### 2. 반복과 행 수

public smoke는 같은 `comparison_batch_id`와 host fingerprint를 사용해
`std::process::Command::current_exe()`로 worker를 세 번 실행한다. 하나의
concrete Rust mapping worker는 각 repetition에 58개 logical row와 raw body를
만들고, 부모는 세 raw body를 보존하면서 승인된 result schema의 174 physical
rows를 `repetition_index=1..3`으로 기록한다. metadata의 `result_rows=58`은
repetition당 logical row 수를, `raw_result_rows=174`는 세 repetition 전체를
뜻한다. median/min/max는 raw body를 읽는 #122 report가 담당한다.

marker와 metadata의 concrete-mapping 수치는 다음처럼 고정한다.

- `result_rows=58`: logical rows per repetition
- `raw_result_rows=174`: 세 repetition raw rows
- `mapping_rows_per_repetition=58`
- `repetition_count=3`
- `expected_row_scope=logical-rows-per-repetition`
- `raw_expected_row_scope=three-repetition-bodies`

확장 matrix accounting은 별도 scope로 기록한다. 다섯 Rust mapping row는
`producer_rows_per_repetition=290`, 세 producer 전체는
`all_producers_rows_per_repetition=870`, 세 repetition 전체 이론값은
`expanded_rows_all_producers_three_repetitions=2610`이다. 도구가 없는 Go/JVM
producer를 성공 row로 합성하지 않으며, 실제 sibling 실행이 없으면 이 값은
계약 accounting일 뿐 accepted artifact row count가 아니다.

worker가 하나라도 실패하거나 adapter selection이 달라지면 부모는 accepted
marker를 만들지 않고 rejected artifact와 replacement `run_id`를 기록한다.

### 3. 측정과 공통 조건

각 fixture는 `encode`, `decode`, `roundtrip`, `serialize_then_compress`,
`decompress_then_decode`의 다섯 timed scenario를 사용한다. 단조 시계의 같은
구간에서 stage 시간을 측정하고 setup/adapter construction은 제외한다.

- `roundtrip.total_ns = encode + decode`
- `serialize_then_compress.total_ns = serialize + compression`
- `decompress_then_decode.total_ns = decompression + decode`
- `invalid_truncated_input`, `unknown_field_or_version`는 correctness-only이며
  timing/numeric field를 비운다.

compression 조건은 Rust/Go/JVM command에 공통으로 기록할 수 있도록
`zstd` crate `0.13.3`, `zstd-sys 2.0.16+zstd.1.5.7`, level `3`, bulk frame으로
고정한다. lockfile에서 이 exact version이 바뀌면 해당 cell은
`non-comparable`로 강등한다. Rust benchmark는 `bluetape-rs-compression`의
`zstd` feature를 사용하고 `compressor`, `compressor_version`,
`compression_level`을 metadata/result identity에 기록한다.

### 4. 의존성과 canonicalization

새 direct dependency는 benchmark crate에만 둔다. #120 문서의
`serde_json` 최소 handoff를 확장하는 이유는 #121이 요구하는 full-file
SHA-256, NFC 검사와 공통 compression stage를 표준 library만으로 안전하게
구현할 수 없기 때문이다. 이 예외는 benchmark-only 범위로 제한하며
production dependency graph/default feature는 여전히 변경하지 않는다.

- `serde_json`: JSONL typed value와 conformance JSON
- `sha2`: 요구된 lowercase SHA-256
- `unicode-normalization`: 모든 문자열의 NFC 검증
- `bluetape-rs-compression` (`zstd`): 고정 compression scenario

workspace production crate의 dependency graph, default feature, public API는
변경하지 않는다. JSONL은 `serde_json::Deserializer`의 custom visitor로
중복 key를 거부하고, non-finite number와 non-NFC string을 거부한다.
`fixture_source_sha256`는 JSONL 전체 bytes, `manifest_sha256`는 manifest 전체
bytes, `record_sha256`는 각 canonical line의 마지막 LF를 제외한 bytes를
해시한다. `manifest_schema_version`과 `fixture_set_version`은 서로 다른
metadata field이며 unknown major는 시작 전에 거부한다.

### 5. Artifact lifecycle과 보안

출력 root는 repository-relative path만 허용한다. 각 run은 고유한 staging
directory에서 `raw/*.txt`, `result.csv`, `metadata.json`,
`conformance.json`, report를 먼저 쓴다. 모든 expected-row/hash/redaction
검사를 통과한 뒤 `COMPLETED.json.tmp`를 같은 directory에 쓰고
`rename`으로 `COMPLETED.json`을 마지막에 만든다.

`COMPLETED.json`이 없으면 report/README가 결과를 링크하지 않는다. accepted와
rejected artifact는 `create_new`로만 만들며, 기존 `run_id`를 덮어쓰지 않는다.
credential-like token/password/secret/credential, absolute home path 또는
secret raw body가 발견되면 `artifact_state=rejected`로 전이하고 marker를
만들지 않는다. raw body는 mode `0700`인 `/tmp/issue-120-secret-quarantine.XXXXXX`
아래에만 두며 public output에는 scan reason과 replacement ID만 남긴다.
quarantine에는 `quarantine_expires_at_utc=detected_at+24h`를 기록하고,
runner 시작 시 만료 directory를 삭제한 뒤
`quarantine_deleted_at_utc`, reason, replacement run ID만 sanitized metadata에
남긴다. rejected/accepted state는 다시 전이하거나 overwrite하지 않는다.

### 6. Metadata와 retention contract

각 `metadata.json`과 `COMPLETED.json`은 다음 필드를 반드시 포함한다.

`repository`, `commit_sha`, `dirty_tree`, `comparison_batch_id`, `run_id`,
`repetition_count`, `run_order`, `window_start_utc`, `window_end_utc`,
`timestamp_utc`, `host_fingerprint`, `runtime_fingerprint`, `runtime`, `toolchain`,
`dependency_lock`, `os`, `arch`, `cpu_model`, `command`, `feature_set`,
`implementation`, `scenario`, `environment_names`, `serializer_set`, `adapter_selection`, `comparison_class`,
`verification_state`, `status`, `gap_reason`, `manifest_schema_version`,
`fixture_set_version`, `manifest_sha256`, `fixture_source_sha256`, `warmup_iterations`,
`iterations`, `max_input_bytes`, `max_decompressed_bytes`, `report_path`,
`redaction_status`, `artifact_state`, `expected_row_scope`,
`raw_expected_row_scope`,
`result_rows`, `raw_result_rows`, `retention_state`, `copied`, `immutable_locator`,
`allocation_note`, `allocation_source`, `gc_note`, `gc_source`,
`compressor`, `compressor_version`, `compression_level`.

각 repetition의 `metadata.json`과 `COMPLETED.json`은 #120 raw provenance를
위해 `repetition_index`, `raw_output_path`, `raw_sha256`를 singular field로
반드시 포함한다. 이 세 필드는 해당 repetition의 immutable measurement body를
직접 가리킨다.

batch-level `metadata.json`과 `COMPLETED.json`은 추가로
`repetitions` 배열을 포함한다. 배열은 정확히 세 객체를 가지며 각 객체는
`run_id`, `repetition_index`(`1|2|3`), `raw_output_path`, `raw_sha256`,
`result_rows`(`58`), `adapter_selection`, `window_start_utc`,
`window_end_utc`를 가진다. 각 result CSV row의 `raw_output_path`와
`raw_sha256`는 해당 repetition 객체와 byte-for-byte 일치해야 한다. batch-level
`raw_result_rows=174`는 세 객체의 58행 합계이며, batch envelope의 repetition
provenance는 `repetitions[]`가 소유한다. 승인된 result CSV의 각 row와 각
repetition envelope의 singular path/hash가 byte-for-byte 일치해야 한다.

`command`, path, environment variable names에는 token/password 값이나 absolute
home path를 넣지 않는다. `retention_state`는
`repository-commit|release-asset|local-only`, `copied`는 boolean이며 현재
local smoke는 `local-only`, `copied=false`로 기록한다. immutable locator와
body hash가 없으면 #122 report가 소비할 수 없다.

### 7. Cross-ecosystem 경계

Rust smoke는 Rust mapping 네 개만 concrete로 실행한다. Fory는 0.5.5에서
`unavailable/blocked`로 유지한다. Go와 JVM은 다음 exact command를 문서에
기록하고, 현재 test/fixture가 없거나 실행할 수 없으면 exact HEAD, 명령,
blocker path, 후속 이슈를 남긴다. 성공하지 않은 sibling run을 conformance
pass로 합성하지 않는다.

```text
go test ./serialization -run '^TestCrossRepoSerdeContract$' -count=1
./gradlew :serializer-benchmark:test --tests io.bluetape4k.benchmark.serializer.CrossRepoSerdeContractTest
```

## 수용 기준

- JSONL 9개, manifest 9행, matrix 150행과 두 full-file hash를 검증한다.
- duplicate key, non-finite, non-NFC, malformed CSV, unknown major, checksum
  mismatch, 16 MiB 초과 input/decompressed output을 timing 전에 거부한다.
- 9개 typed fixture, absent/null 구분, schema v1→v2 및 v2→v1의 strict/lenient
  truth table을 `conformance.json`으로 출력한다.
- 네 feature smoke가 모두 `contract_smoke=pass`, `matrix_rows=150`,
  `mapping_rows_per_repetition=58`, 두 hash를 출력하고 accepted marker를 만든다.
- concrete mapping `result.csv`는 정확히 174 physical schema rows
  (`repetition_index=1..3`)이고, 각 repetition은 58행이다. marker에는
  `result_rows=58`, `raw_result_rows=174`, 두 expected-row scope와
  `mapping_rows_per_repetition=58`을 기록하며, median/min/max 집계는 #122
  report가 raw body를 읽어 수행한다.
- 기존 legacy source/artifact와 production crate/default feature가 변경되지
  않는다.
- Rust 품질 명령과 `git diff --check`가 통과하고, Go/JVM blocker가 증거와
  함께 기록된다.

## 범위 밖

accepted cross-ecosystem report와 ranking, serializer default 결정, benchmark
tuning, crates.io cumulative publish, signed tag, GitHub Release는 각각 #122,
#123 및 release closeout에서 처리한다.
