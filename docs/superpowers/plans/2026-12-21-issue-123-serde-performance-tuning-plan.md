# Issue #123 SerDe 성능 개선 실행 계획

## 승인과 목표

사용자는 2026-12-21 활성 thread에서 이 계획을 승인했다. 이 작업은
Milestone `0.5.5`의 Issue #123을 대상으로 하며, Issue #122가 공개한 Rust-only
관측값을 안전한 후속 tuning의 입력으로 사용한다.

목표는 Rust 내부 cache payload 후보인 `Postcard`의 반복 왕복 비용을 fresh
release benchmark로 개선하는 것이다. 개선이 benchmark에서 재현되지 않으면
코드를 억지로 바꾸지 않고 `유효한 개선 없음`으로 종료한다.

## F-01 benchmark 계약

| 항목 | 고정값 |
| --- | --- |
| 주 metric | `rust-cache-binary-postcard`의 `roundtrip` 행 `ns_op` median |
| 방향 | 낮을수록 좋음 |
| 최소 개선폭 | fresh baseline median 대비 `5%` 이상 감소 |
| baseline | 동일 worktree·release command 3회, 각 run은 독립 output directory |
| secondary guard | `encoded_bytes`와 conformance는 동일해야 하며, encode/decode/compression/decompression median은 baseline 대비 `5%` 초과 악화 금지 |
| iteration budget | 최대 2개 후보, 2회 연속 개선폭 `<2%`이면 plateau stop |
| circuit breaker | guard 또는 correctness가 한 번이라도 실패하면 해당 후보를 즉시 폐기하고 다음 후보를 만들지 않음 |
| benchmark command | `cargo run -p serialization-benchmark --release --locked --features postcard -- --contract-smoke --output-dir <run-dir>/postcard` |
| parser | `python3 benchmark/serialization-benchmark/scripts/issue-123-metrics.py <result.csv>...` |
| 환경 | worktree의 Rust/Cargo lockfile, macOS `aarch64`, 실행 전 `rustc -Vv`, `cargo -V`, CPU/OS 기록 |

`result.csv`는 각 run의 174 physical rows를 검사한다. parser는
`adapter=PostcardSerializer`, `format=cache_binary`, `status=accepted`인 9개
fixture의 timed rows만 집계하고, correctness-only row와 다른 mapping은 metric에
넣지 않는다. missing/duplicate row, blank timing, non-finite number, duplicate
schema-policy row, non-integer byte count, conformance 실패가 있으면 run 전체를
invalid로 판정한다.

## 범위와 sealed input

### 허용 경로

- `crates/serialization/src/postcard.rs` 및 해당 adapter의 targeted tests
- `benchmark/serialization-benchmark`의 측정 경계와 benchmark-only helper
- `docs/benchmark/serde-cross-repo-0.5.5-issue-123/` 아래의 새 raw evidence
- 이 계획과 Type-F tracking state

### 보호 경계

- `docs/benchmark/serde-cross-repo-fixtures-v1.jsonl`
- `docs/benchmark/serde-cross-repo-fixtures-manifest.csv`
- `docs/benchmark/serde-cross-repo-scenario-matrix.csv`
- `benchmark/serialization-benchmark/src/cross_repo/contract.rs`
- `benchmark/serialization-benchmark/src/cross_repo/output.rs`
- `benchmark/serialization-benchmark/scripts/issue-123-metrics.py`
- 기존 `docs/benchmark/serde-cross-repo-0.5.5/` accepted artifact와 #122 report
- `Cargo.lock`, legacy 0.5.0/0.5.2/0.5.3 artifact, feature defaults

sealed input을 변경해서 metric을 낮추거나 결과 parser를 조작하는 후보는
측정하지 않는다. Go/JVM runner, Fory adapter, sibling repository, release/tag,
crates.io, GitHub Release 및 global serializer default는 범위 밖이다.

## 실행 순서

### F-01 — 계약과 baseline

- [x] `settings.json`, `goal.md`, `harness.md`, `state.json`을 만들고 반복 실행
  신뢰와 stop rule을 기록한다.
- [x] `rustc -Vv`, `cargo -V`, OS/arch/CPU와 clean tree를 기록한다.
- [x] 동일 명령으로 Postcard contract smoke를 새 parser 계약 기준으로 3회 실행한다.
- [x] parser가 각 run의 row/cardinality/correctness, duplicate/missing timed key,
  duplicate schema-policy row, non-negative integer byte invariant, conformance
  truth table과 median을 fail-closed로 검증하고
  `tracking/baseline.json`, `tracking/raw_data.json`에 raw path와 checksum을
  기록한다.

### F-02/F-03 — 후보 격리

- [x] sealed input은 trusted production base `e3f551e315c95f204001ec23be86a98086612d17`에서 고정하고, 측정 parser 계약 수리 `b4aa079a9bf3c36a5ab4dae1e7135a9176b01fb6`, duplicate/bytes/conformance 수리 `688a676be53a00cb2edf305a0790ce7197a0518f`, schema-policy/byte-type 수리 `6f0be86733ecd95118e94d97b83b6777f62d1d18`를 pre-tuning baseline으로 재고정한다. parser 수리는 후보 메커니즘이 아니라 baseline measurement-contract repair이며, sealed validation의 base도 `6f0be86...`로 명시한다.
- [x] 후보마다 `.worktrees/` 아래 독립 경로와 rollback commit을 사용한다.
- [x] 후보는 한 번에 하나의 measurable mechanism만 검증한다.

### F-04/F-05 — 단일 후보 TDD

- [x] baseline에서 확인된 병목과 직접 연결되는 후보만 선택한다.
- [x] 우선순위는 adapter/benchmark 경계의 불필요한 clone 또는 allocation이며,
  production API, metadata validation, trust boundary를 바꾸지 않는다.
- [x] targeted RED/GREEN와 sealed validation을 통과한 뒤 같은 release command로
  후보를 측정한다.

### F-06/F-07 — 수용과 checkpoint

- [x] 주 metric이 5% 이상 개선되고 모든 guard가 PASS인 후보만 winner로 채택한다.
- [x] 기준 미달·회귀·invalid artifact 후보는 코드와 함께 통합하지 않고 raw
  evidence와 rejection reason만 보존한다.
- [x] accepted winner는 `improve/issue-123-serde-postcard-cache`에 한 번만
  local integrate하고 state를 atomic checkpoint한다.

### F-08 — stop 및 Step 6-R handoff

- [x] 목표 달성, plateau, budget, circuit breaker 중 실제 stop reason을 기록한다.
- [x] `cargo fmt --all -- --check`, targeted/workspace test, clippy, doc, diff
  check를 실행한다.
- [x] native `code-reviewer`와 `verifier`가 구현·artifact exact head를 독립
  검토하고 `P0=0 P1=0`을 확인했다. 최종 publication head의 docs-only 변경은
  새 exact-head lane 검증으로 재확인한다.
- [ ] PR 생성·push·merge는 별도 승인 전에는 실행하지 않는다.

## 롤백과 failure handling

- benchmark/parser/fixture가 invalid이면 후보를 benchmark하지 않고 baseline으로
  복귀한다.
- public API, default feature, sealed input, legacy artifact가 변경되면 후보를
  즉시 폐기한다.
- baseline의 세 run이 비교 가능한 분산을 보이지 않으면 개선 주장을 하지 않고
  `PENDING` 또는 `유효한 개선 없음`으로 중단한다.

## SPW 및 Korean technical-register DoD

- **SPW-01 PASS:** Issue #123, #122 report, 현재 `develop` head, benchmark source,
  fixture/matrix paths와 unsupported sibling/Fory claims를 source ledger로 고정했다.
- **SPW-02 PASS:** 목표, metric, threshold, scope, sealed input, 실행 순서,
  acceptance, rollback, stop condition, approval gate를 포함한다.
- **SPW-03 PASS:** 한국어 technical register를 사용하고 commands, identifiers,
  numbers, uncertainty를 그대로 보존했다.
- **SPW-04 PASS:** Issue body·report·README·source의 metric 방향과 row contract를
  대조해 plan claim을 확인한다.
- **SPW-05 PASS:** 이 파일을 rendered Markdown으로 read-back하고 checklist와
  링크/코드 fence/표 구조를 확인한다.

### KO checklist

- KO-01 PASS — facts, identifiers, commands, dates, uncertainty preserved
- KO-02 PASS — unsupported efficiency/importance claims omitted
- KO-03 PASS — translationese and formulaic transitions removed
- KO-04 PASS — `baseline`, `candidate`, `sealed`, `winner`, `blocked` terminology consistent
- KO-05 PASS — no invented metaphor or promotional voice
- KO-06 PASS — headings, tables, code fences, and links read back
- KO-07 PASS — `audit-korean-terms.mjs` result recorded with this plan

## 현재 승인 이후 상태

- WF-00~WF-04: PASS
- F-01~F-07: 재측정 PASS (`roundtrip` median `458.500 → 388.902 ns/op`, `15.179%` 개선)
- F-08: Step 6-R PASS (`P0=0 P1=0`, v3 evidence 및 독립 review 문서 고정)
- PR/merge/publish: 승인 범위 밖
