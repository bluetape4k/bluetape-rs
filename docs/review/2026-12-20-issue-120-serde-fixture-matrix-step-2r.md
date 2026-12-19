# Issue #120 공유 SerDe fixture 및 scenario matrix Step 2-R 리뷰

## 리뷰 범위

- 대상 문서: `docs/superpowers/specs/2026-12-20-issue-120-serde-fixture-matrix-design.md`
- 대상 issue: `bluetape-rs#120`
- milestone: `0.5.5`
- 리뷰 기준: `review-perspectives.md`의 six independent lanes와 main-session integration
- 근거: Rust benchmark harness, 기존 `serialization-0.5.0-v1` fixture/manifest,
  `bluetape-go` #399 fixture contract/lessons, JVM serializer README와 trust profile

## 독립 관점 결과

| 관점 | 최신 결과 | 근거와 처분 |
|---|---|---|
| Performance | PASS, P0=0 P1=0 P2=0 P3=0 | canonical JSONL, stage별 timing/byte basis, 3회 repetition median/spread, runtime-specific allocation/GC source를 고정했다. |
| Stability | PASS, P0=0 P1=0 P2=0 P3=0 | record/manifest hash, complete fixture value, schema truth table, truncation offsets, raw body hash 경계, staging/`COMPLETED.json`과 rejected retention을 고정했다. |
| Security | PASS, P0=0 P1=0 P2=0 P3=0 | `trust_profile`/`input_boundary`, unsafe legacy exclusion, command/path/env와 raw secret scan, 16 MiB input/decompression limit을 fail-closed로 정의했다. |
| Operator/Ops | PASS, P0=0 P1=0 P2=0 P3=0 | host/runtime fingerprint 분리, producer ownership, `retention_state`, `artifact_state`, durable locator/hash와 contract-only README/release boundary를 정의했다. |
| Developer/API | PASS, P0=0 P1=0 P2=0 P3=0 | JSONL/`manifest_schema_version`/`fixture_set_version`, result schema, `matrix_cell_id`, `comparison_class`, `verification_state`, benchmark-only `serde_json` ownership을 고정했다. |
| User/Caller | PASS, P0=0 P1=0 P2=0 P3=0 | equivalent/nearest/unavailable과 실행 status를 분리하고, complete values, non-placeholder example, root 및 benchmark README locale 노출 경계를 정의했다. |

초기 review에서 제기된 P1은 다음 수정으로 닫혔다.

1. JSONL canonical bytes, escaping, per-record/full-manifest SHA-256, complete
   values와 schema-evolution truth table을 추가했다.
2. `serialization-benchmark-0.5.5-v1` 전체 header와 scenario별 byte/time
   semantics, allocation/GC source/scope, same-host batch 및 3회 집계를 추가했다.
3. repository-relative provenance, redaction/raw secret scan, resource limits,
   atomic staging/`COMPLETED.json`, rejected retention과 artifact lifecycle을
   추가했다.
4. Rust/Go/JVM mapping table과 `comparison_class`, `verification_state`,
   `matrix_cell_id`를 추가해 `status`와 분류 축을 분리했다.
5. metadata의 `manifest_schema_version`, `fixture_set_version`,
   `manifest_sha256` 이름을 result schema와 일치시켰다.

## Main-session integration

검토 결과의 범위를 중복 제거하고 다음 불변을 확인했다.

- 기존 `serialization-0.5.0-v1` CSV/Markdown/raw는 변경하지 않는다.
- `equivalent`는 performance comparison class일 뿐 wire interoperability나
  security approval이 아니다.
- `status`는 실행/evidence lifecycle이고 `comparison_class` 및
  `verification_state`와 독립적이다.
- `manifest_schema_version`은 parser contract, `fixture_set_version`은
  payload revision이다.
- `raw_sha256`는 metadata/CSV를 포함하지 않는 immutable measurement body를
  대상으로 하므로 순환 hash가 없다.
- #120은 contract/manifest/matrix와 README/WIP 노출만 소유한다. #121 runner,
  #122 accepted report/recommendation, #123 evidence-backed tuning 및 release
  closeout은 후속 경계다.

### SPW gate

| Gate | 결과 | 증거 |
|---|---|---|
| SPW-01 | PASS | Korean Rust/benchmark contributor audience, purpose, evidence, unknown boundary가 설계 sections 1-2에 명시됨 |
| SPW-02 | PASS | manifest, matrix, result header, metadata, lifecycle, acceptance criteria가 sections 4-10에 명시됨 |
| SPW-03 | PASS | Korean naturalness checklist와 contextual terminology audit 결과 findings=0 |
| SPW-04 | PASS | Rust/Go/JVM 근거 path와 equivalent/nearest/unavailable 및 trust/provenance 경계가 traceable함 |
| SPW-05 | PASS | placeholder/section scan, `git diff --check`, rendered read-back과 audit를 최신 문서에 재실행함 |

## 최종 verdict

**PASS — P0=0, P1=0, P2=0, P3=0.**

설계 문서는 Step 3 implementation plan 작성으로 전환할 수 있다. 사용자 설계
승인 전에는 plan/implementation을 시작하지 않는다.

