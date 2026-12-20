# 이슈 #121 SerDe benchmark runner Step 6-R 검토

날짜: 2026-12-20 KST  
이슈: [#121 SerDe cross-repository benchmark runner](https://github.com/bluetape4k/bluetape-rs/issues/121)  
작업 트리: `.worktrees/feat-issue-121-serde-benchmark-runner`  
기준선: `origin/develop@26b42454dbaee1b7a9a507f0a399df3c464a4025`  
검토 기준 HEAD: `485c949f9b7054816475924090e8805a029f1db3`  
게이트: Step 6-R 구현 diff 7-Tier review

## 검토 범위

Issue #121의 범위는 Rust-native benchmark runner가 Issue #120의 checked-in
fixture·manifest·matrix contract를 네 가지 독립 feature에서 소비하고, typed
conformance와 재현 가능한 artifact를 생성하는 것이다. 이번 변경에는 다음
경로만 포함했다.

- `benchmark/serialization-benchmark/src/cross_repo/adapter.rs`
- `benchmark/serialization-benchmark/src/cross_repo/artifact.rs`
- `benchmark/serialization-benchmark/src/cross_repo/fixtures.rs`
- `benchmark/serialization-benchmark/src/cross_repo/measurement.rs`
- `benchmark/serialization-benchmark/src/cross_repo/mod.rs`
- `benchmark/serialization-benchmark/src/cross_repo/protobuf.rs`
- `benchmark/serialization-benchmark/tests/serde_cross_repo_contract.rs`

Fory adapter, Issue #122 report/ranking, crates.io publish, GitHub Release,
PR 생성·merge는 이번 게이트의 범위가 아니다.

## 검토 레인과 receipt/liveness 처리

복구 receipt run은 `20261220T094928Z-cfadd9fa`이며, 손상된 원래 run은
quarantine한 뒤 새 owner handle로 재개했다. native lane은 startup ACK,
stall/probe, interrupt 전이를 receipt sequence `10..24`에 기록했다.

| 레인 | 결과 | 근거 |
|---|---:|---|
| native `code-reviewer` | `BLOCKED` | locator 수정 전 P1=1 verdict가 남아 있었고, 수정 후 bounded probe에서 새 verdict가 오지 않아 `interrupt-result`와 `lane-fail`을 기록했다. |
| native `test-engineer` | `PARTIAL` | 최신 diff에서 P0=0, P1=0을 확인하고 독립 target exact-feature, workspace test, promotion/hash 회귀 검증을 제출했지만 probe 이후 terminal receipt는 확보하지 못했다. |
| native `verifier` | `BLOCKED` | bounded probe grace 후 usable verdict가 없어 `interrupt-result`와 `lane-fail`을 기록했다. |
| main-session inline 7-Tier | `PASS` | 아래 exact HEAD, diff, artifact, test, security, lifecycle 및 문서 검토를 직접 재확인했다. |

native lane의 실패·부분 결과는 보존했고, 승인된
`bluetape-workflow` independent-review fallback에 따라 아래 문서를 exact
HEAD에 고정한 inline fallback report로 사용한다. 이는 native 독립 attestation을
대체한다고 주장하지 않는다.

## 7-Tier 결과

| Tier | 확인 내용 | 결과 | 근거 |
|---|---|---:|---|
| 1. 요구사항·범위 | 9개 fixture, 150개 canonical matrix cell, 4개 exact feature, 3회 repetition과 Issue #121 경계를 구현했는가 | Pass | checked-in contract read-back, `ConcreteAdapter::selected`, `repetition_count=3`, four-feature smoke |
| 2. 소스·변경 계약 | 각 adapter가 canonical string이 아닌 typed fixture를 encode/decode하고, Protobuf가 native `prost::Message` oneof DTO와 fixture ID/variant/nested 필드를 검증하는가 | Pass | `adapter.rs`, `protobuf.rs`; malformed required nested message test; protobuf metadata selection에 `ProtobufFixtureEnvelope` 포함 |
| 3. 테스트·검증 | hostile input, canonical cell ID, staging promotion, raw SHA provenance, exact-feature와 workspace contract를 검증하는가 | Pass | unit 24개, exact-feature integration 4×4, workspace all-features, smoke artifact read-back; raw path 존재 및 SHA 재계산 통과 |
| 4. CI·도구체인 | feature 간 stale binary를 피하고 locked dependency/toolchain에서 동일한 결과를 재현하는가 | Pass | feature별 독립 `CARGO_TARGET_DIR`; `cargo clippy --all-features -D warnings`, `cargo doc --workspace --no-deps --locked` 통과 |
| 5. API·ABI·아키텍처 | Rust-native typed adapter, exactly-one feature 선택, staging write root와 published locator 분리, 기존 0.5.x artifact 보존을 지키는가 | Pass | adapter selection label, `promote_batch_staging`, symlink-aware relative path validation, legacy immutability pass |
| 6. lifecycle·security | 실패 시 worker/staging cleanup과 rejected envelope, credential/path redaction 및 accepted marker의 provenance가 fail-closed인가 | Pass | staging promotion 회귀 테스트, symlink rejection, rejected envelope redaction, four smoke artifacts의 published raw path/hash 검증; non-blocking P2 follow-up은 아래에 기록 |
| 7. 역사·문서·릴리스 | 현재 구현이 Issue #120 contract와 후속 #122/report/release 경계를 혼동하지 않는가 | Pass | 이 문서와 Lore commit에 exact HEAD·검증 명령·미실행 PR/Release를 명시; README/report publication은 후속 범위로 유지 |

## 검증 근거

```text
review_head=485c949f9b7054816475924090e8805a029f1db3
base_head=26b42454dbaee1b7a9a507f0a399df3c464a4025
cargo_fmt=pass
cargo_clippy_serialization_benchmark_all_features=pass
cargo_test_workspace_locked_all_features=pass
cargo_doc_workspace_no_deps_locked=pass
git_diff_check=pass
exact_feature_integration=postcard:4/4,json:4/4,protobuf:4/4,avro:4/4
contract_smoke=postcard:pass,json:pass,protobuf:pass,avro:pass
smoke_result_rows_per_feature=174
smoke_repetitions_per_feature=3
smoke_conformance_fixtures_per_feature=9
smoke_matrix_cell_id_formula=sha256(serialization-cross-repo-0.5.5-v1|ecosystem|format|adapter|fixture_id|variant|scenario)
smoke_raw_locator_and_sha=pass
protobuf_adapter_label=ProtobufSerializer+prost::Message
protobuf_typed_selection=ProtobufFixtureEnvelope
legacy_artifact_immutability=pass (12 paths)
benchmark_dependency_isolation=pass
```

공용 target에서 feature를 연속 실행하면 stale binary가 선택될 수 있어,
exact-feature 증거는 위 독립 target 실행만 인정했다. raw provenance는 promotion
후 `raw_output_path`가 최종 output 아래의 실제 파일을 가리키고, row와 metadata의
SHA-256이 동일한지 재계산했다.

## 발견 사항과 disposition

| 우선순위 | 상태 | 내용 |
|---|---:|---|
| P0 | 0 | credential/path escape, unsafe executable side effect, 무결성 우회 또는 release side effect를 확인하지 못했다. |
| P1 | 0 | 이전 native review의 staging raw locator P1은 `published_output_dir` 분리와 promotion 후 raw path/hash 회귀 assertion으로 수정·검증했다. |
| P2 | 9 | conformance equality fail-closed 강화, raw row 필수 field exactness, zstd lock drift, redaction 범위, subprocess/rejected cleanup end-to-end, promotion negative path, hostile input/truncation assertion, quarantine malformed/future expiry, Protobuf envelope ID/variant negative test는 후속 hardening으로 추적한다. 현재 accepted smoke와 P0/P1 판정을 막지 않는다. |
| P3 | 3 | worker API visibility, canonical cell-id golden vector, integration marker/output cleanup은 후속 품질 개선으로 남긴다. |

## SPW 문서 검토

| SPW | 결과 | 근거 |
|---|---:|---|
| SPW-01 정확성 | Pass | exact HEAD/base, receipt run, command 결과, row/repetition/fixture 수, P0/P1 disposition을 artifact read-back과 대조했다. |
| SPW-02 독자 경로 | Pass | Issue #120 contract → Issue #121 typed runner → #122 report/release 경계 순서로 신규 기여자가 따라갈 수 있다. |
| SPW-03 한국어 자연스러움 | Pass | `audit-korean-terms.mjs --json` 결과 `findings=[]`; `korean-naturalness-checklist.md`의 KO-01..KO-07을 수동 read-back으로 적용했다. |
| SPW-04 locale parity | N/A | 이번 변경은 reader-facing Korean review artifact이며 EN/KR README parity를 변경하지 않았다. |
| SPW-05 명령·경로 안전성 | Pass | 모든 명령과 경로는 repository-relative 또는 explicit absolute tool path이며, PR/merge/publish를 완료했다고 주장하지 않는다. |

## 게이트 판정

native reviewer lane의 unavailable 상태는 receipt에 보존했고, inline fallback은
실패한 native attestation으로 재라벨링하지 않았다. 최신 구현 diff, 독립
feature smoke, workspace quality gate와 P2/P3 disposition을 종합하면:

**Step 6-R: PASS — P0=0, P1=0.**

## DoD 상태

| 항목 | 상태 |
|---|---|
| Issue #121 typed benchmark runner 구현 | 완료 |
| Protobuf native typed envelope 및 canonical adapter label | 완료 |
| staging promotion 및 published raw provenance | 완료 |
| exact-feature/workspace/doc/smoke 검증 | 완료 |
| Step 6-R 7-Tier review | 완료 (native lane 보존 + inline fallback) |
| P0/P1 disposition | `P0=0`, `P1=0` |
| P2/P3 hardening | 후속 이슈로 추적 필요 |
| PR 생성 및 Step 7-R | 대기 — 사용자 승인 필요 |
| merge, publish, GitHub Release | 대기 — 별도 승인 필요 |
