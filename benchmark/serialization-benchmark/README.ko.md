# Serialization benchmark

`serialization-benchmark`는 `0.5.x` serialization adapter를 측정하는
게시하지 않는 실행 전용 harness입니다. benchmark 의존성은 production
crate 밖에 두고 명시적 feature만 선택하며 global serializer default를
선택하지 않습니다.

## 0.5.0 기준선 보존과 실행

저장소 루트에서 실행합니다.

```bash
cargo run -p serialization-benchmark --release --locked -- \
  --output docs/benchmark/serialization-0.5.0-rust.csv \
  --report docs/benchmark/serialization-0.5.0-rust.md \
  --raw-output docs/benchmark/raw/serialization-0.5.0-rust.txt
```

명령은 CSV 결과, 한국어 보고서, raw metadata/CSV 캡처를 생성합니다. raw
캡처에는 source commit, toolchain, platform, CPU model, fixture manifest,
canonical fixture source, command, timestamp, run setting을 기록합니다.
필수 provenance 명령이 실패하면 artifact를 쓰기 전에 실행이 실패합니다.

기존 `0.5.0` artifact 경로와 `serialization-0.5.0-v1` fixture manifest는
보존합니다. 이후 측정은 별도 output 경로를 사용합니다.

## 0.5.2 cross-format 비교 실행

같은 six-fixture matrix를 Postcard, JSON, Protobuf에 적용합니다.

```bash
cargo run -p serialization-benchmark --release --locked \
  --no-default-features --features postcard,json,protobuf -- \
  --output docs/benchmark/serialization-0.5.2-rust.csv \
  --report docs/benchmark/serialization-0.5.2-rust.md \
  --raw-output docs/benchmark/raw/serialization-0.5.2-rust.txt
```

비교 table에는 `postcard`, `serde_json`, `prost`만 포함합니다.
`protobuf-any`는 exact type URL과 caller-owned namespace를 요구하는 진단용
opt-in adapter이므로 비교 table에서 제외합니다. 0.5.2 artifact 경로는
보존된 0.5.0 baseline과 분리합니다.

Setup cost는 bounded target directory에서 cold/warm build를 별도로 측정해
report와 raw 기록에 추가합니다. Build time은 steady-state encode/decode loop
metric과 다릅니다.

```bash
time env CARGO_TARGET_DIR=target/issue-116-bench-cold-1 \
  cargo build -p serialization-benchmark --release --locked --features protobuf
time env CARGO_TARGET_DIR=target/issue-116-bench-warm \
  cargo build -p serialization-benchmark --release --locked --features protobuf
```

## Fixture와 metric 계약

고정 manifest는
`docs/benchmark/serialization-fixtures-manifest.csv`이며 canonical 값은
`docs/benchmark/serialization-fixtures.tsv`에 둡니다. fixture별 `fnv1a64`
checksum으로 두 파일의 계약을 확인하고, 후속 adapter도 이 source를
사용해야 합니다. manifest에는 small/nested
DTO, collection/list, Unicode text-heavy, numeric-heavy, optional/null-like,
medium cache payload를 포함합니다. 모든 adapter는 측정 전에 typed
왕복을 통과해야 합니다. Protobuf fixture는 checked-in `prost::Message`
definition이며 benchmark 실행 중 `protoc`나 `prost-build`를 호출하지 않습니다.

공유 CSV schema는 다음과 같습니다.

```text
ecosystem,format,adapter,fixture_id,fixture_kind,fixture_size,direction,
encoded_bytes,iterations,total_ns,ns_op,throughput_mib_s,allocation_note,
timing_provenance
```

`encoded_bytes`와 `ns_op`는 낮을수록 좋고 `throughput_mib_s`는 높을수록
좋습니다. 각 adapter path는 metadata envelope 생성·검증을 포함하며 raw
`prost::Message::encode_to_vec`만으로 비교하지 않습니다. allocation/profiling은
계측하지 않았음을 명시하며 timing provenance는 Rust `Instant` loop입니다.

이 보고서는 짧은 local 실행의 기준선입니다. production 순위, global
default, cross-language compatibility, correctness·security·schema-evolution
검증을 주장하거나 대체하지 않습니다.

## 0.5.5 cross-repository fixture 계약 (Issue #120)

계약-only source는 [canonical JSONL fixture](../../docs/benchmark/serde-cross-repo-fixtures-v1.jsonl),
[checksum manifest](../../docs/benchmark/serde-cross-repo-fixtures-manifest.csv),
[scenario matrix](../../docs/benchmark/serde-cross-repo-scenario-matrix.csv)입니다.
7개 fixture family와 `encode`, `decode`, `roundtrip`,
`serialize_then_compress`, `decompress_then_decode`,
`invalid_truncated_input`, `unknown_field_or_version` scenario를 다룹니다.
Matrix cell은 `equivalent`, `nearest`, `unavailable`를 명시하며,
unavailable은 추정한 구현이나 결과가 아니라 기록된 gap입니다.

Checked-in `serialization-0.5.0-v1` TSV, manifest, raw output, report는
immutable로 유지합니다. `serialization-benchmark`는 계속 `publish = false`인
실행 전용 crate입니다. #120은 runner output, result ranking, 기본 serializer
결정을 추가하지 않습니다. #121은 benchmark-only consumer를, #122는 accepted
report와 recommendation을 소유합니다. [metric schema](../../docs/superpowers/specs/2026-12-20-issue-120-serde-fixture-matrix-design.md#62-공통-metric)는
별도 설계 계약으로 유지합니다.

#121 handoff는 `manifest_schema_version`과 `fixture_set_version`을 분리하고,
모르는 major version을 거부하며, additive minor field를 무시한 사실을
기록해야 합니다. process batch마다 concrete `adapter_selection` 하나를
선택하고 source/manifest hash를 각각 재계산해야 합니다. Path는 repository
relative로 기록하고 credential-like 값과 absolute home path를 redaction하며,
scan match는 fail closed로 처리합니다. Staging의 expected row, redaction,
immutable raw hash가 통과한 뒤에만 `COMPLETED.json`을 기록합니다. 세
repetition이 있어야 #122가 durable report를 소비할 수 있으며, `nearest`,
`unavailable`, local-only, correctness-only evidence는 winner나 shared
default가 될 수 없습니다.

## 0.5.5 cross-repository contract smoke 실행

#120의 JSONL, manifest, matrix는 immutable input입니다. Additive runner는 기존
six-fixture 명령과 `publish = false` 경계를 유지합니다. Duplicate key,
non-finite number, NFC text, 고정 row 수와 두 full-file SHA-256을 먼저 검증한
뒤 측정합니다. 각 feature command는 repository-relative `result.csv`,
`conformance.json`, `report.md`, 세 raw measurement body, repetition별
`metadata.json`/`COMPLETED.json`, batch `COMPLETED.json`을 raw path/hash
cross-check가 끝난 뒤에만 기록합니다.

```bash
cargo run -p serialization-benchmark --locked --features postcard -- --contract-smoke --output-dir target/serde-cross-repo-smoke/postcard
cargo run -p serialization-benchmark --locked --features json -- --contract-smoke --output-dir target/serde-cross-repo-smoke/json
cargo run -p serialization-benchmark --locked --features protobuf -- --contract-smoke --output-dir target/serde-cross-repo-smoke/protobuf
cargo run -p serialization-benchmark --locked --features avro -- --contract-smoke --output-dir target/serde-cross-repo-smoke/avro
```

다섯 timed scenario는 zstd bulk compression level 3을 사용하며 같은 monotonic
stage interval 합으로 `total_ns`를 계산합니다. Truncation과 schema-policy
row는 correctness-only라 timing field를 채우지 않습니다. `equivalent`,
`nearest`, `unavailable` matrix 상태를 섞지 않고 Go/JVM/Fory runner 부재는
synthetic success가 아닌 blocked evidence로 기록합니다. 세 repetition
로컬 실행 결과는 순위나 release recommendation이 아니며 accepted report는
#122가 소유합니다. [accepted report](../../docs/benchmark/serde-cross-repo-0.5.5-report.md)는
Rust-only median, recommendation matrix, blocked sibling row와 durable raw
artifact link를 공개합니다. Go/JVM/Fory row 부재를 synthetic result나 global
default로 바꾸지 않습니다.

Issue #123의 Postcard tuning은 [before/after 보고서](../../docs/benchmark/serde-cross-repo-0.5.5-issue-123/report.md)에
별도 보존합니다. 동일한 fixture와 contract-smoke 명령을 사용한 3회 baseline과
3회 exact-head candidate를 비교하며, `roundtrip` `15.179%` 개선과 모든
correctness/bytes/회귀 guard를 기록합니다. 이 tuning 결과는 Rust 내부 cache
경로에만 적용하고 cross-language ranking이나 default 결정으로 해석하지 않습니다.

Sibling evidence는 verified repository와 tool이 있을 때만 다음 exact command를
실행하며, 없으면 row를 blocked로 유지합니다.

```bash
go test ./serialization -run '^TestCrossRepoSerdeContract$' -count=1
./gradlew :serializer-benchmark:test --tests io.bluetape4k.benchmark.serializer.CrossRepoSerdeContractTest
```

`encoded_bytes`는 serialized payload byte 수이며
`encode`와 `decode`는 별도 행으로 기록합니다.

## 0.5.3 Avro 관측 실행

같은 six-fixture manifest에 schema-first Avro adapter를 적용합니다. 기본
`null` codec의 encode/decode를 측정하고 schema parse와 adapter construction
비용은 별도 setup 관측값으로 기록합니다.

```bash
cargo run -p serialization-benchmark --release --locked \
  --no-default-features --features avro -- \
  --output docs/benchmark/serialization-0.5.3-rust.csv \
  --report docs/benchmark/serialization-0.5.3-rust.md \
  --raw-output docs/benchmark/raw/serialization-0.5.3-rust.txt
```

Report의 Avro schema bytes와 setup timing은 관측값일 뿐입니다. `deflate`
codec은 adapter interaction test에서 검증하며 `null` codec 비교 표와 섞지
않습니다. Checked-in 0.5.3 artifact는 local baseline이며 production 순위나
cross-language compatibility 근거가 아닙니다.
