# Issue #115 xlang/IDL 구현 Step 6-R — 7-Tier 코드 리뷰

Inline verdict: PASS; P0=0, P1=0.

기준일: 2026-12-19 KST
작업 유형: Type A Full Feature, benchmark-only 평가 harness
리뷰 대상 exact head: `33a889273a22d2d7f23db14fa8c330d17b5abf69`
비교 기준선: `ff5a2a85f523271d0dfd9d1a568fce4217237fae`
작업 worktree: `.worktrees/feat-issue-115-xlang-idl`
Issue: #115 `Apache Fory cross-language serialization adapter 평가`

## 리뷰 범위와 판정 경계

기준선부터 exact head까지의 tracked 변경을 검토했다. 범위는
`benchmark/fory-evaluation`의 matrix·provenance·schema·runner receipt·테스트,
양언어 README, `WIP.md`, 연구 문서다. `crates/serialization`, root facade와
default feature graph는 변경하지 않았다. 이번 리뷰는 production adapter 채택,
PR CI, merge, release 또는 실제 다섯 언어 runtime provision을 승인하지 않는다.

독립 native `code-reviewer`, `verifier`, `architect` lane은 수리 전 diff에서
각각 `P0=0/P1=0/P2=4`, `P0=0/P1=3/P2=4`, `P0=0/P1=3/P2=1`을 보고했다. 그
P1은 provenance command, security probe key, matrix artifact provenance,
ambient `PATH`/compiler 실행, canonical row key와 blocker evidence 결합을
수리하면서 해소했다. 이후 exact 수리 diff에 대한 bounded liveness 관찰에서
세 lane이 fresh verdict를 내지 못해 receipt에 `lane_blocked`로 남겼다. 따라서
아래 결과는 독립 reviewer attestation이 아니라 workflow가 허용한 **main-session
inline fallback review**다. 이전 pre-repair verdict를 현재 head에 승계하지 않았다.

## 7-Tier 결과

### Tier 1 — API와 계약

**PASS (P0=0, P1=0).** `EvidenceInventory`가 다섯 언어, 여섯 fixture, 두
operation과 `xlang_object`/`fory_idl` 두 mode를 고정한다. 각 mode는
`5 × 5 × 6 × 2 = 300`행이고 전체는 600행이다. 모든 metric row는
`row-v1` 7-field canonical key, typed blocker, reproduction command,
`source_ref`, `evidence_ref`, `evidence_sha256`를 갖는다. `probe_language_capabilities`
는 checked-in runner descriptor만 읽고 `PATH`를 실행하지 않으며,
`probe_idl_compiler`는 checked-in FDL/generated-output receipt를 검증한다.

근거: `benchmark/fory-evaluation/src/matrix.rs:620-688, 821-1020`,
`schema/evidence-inventory-v1.json`, focused matrix tests.

### Tier 2 — 정확성, 경계값과 오류

**PASS (P0=0, P1=0).** inventory loader가 누락·중복·unknown row를 거부하고
정확한 cardinality를 확인한다. evolution 48행, reference 12행, malformed
32행과 security 5개 probe의 exact set을 검증하며, 양방향 evolution의
`writer_schema`/`reader_schema` 방향과 fallback code도 확인한다. runner가
없을 때 partial success를 만들지 않고 600행을 `BLOCKED`로 materialize한다.

근거: `schema/{evolution-v1-v2,reference-vectors,malformed-vectors,security-probes}.tsv`,
`tests/{matrix,modes,cli}.rs`, `cargo test -p fory-evaluation --locked --tests`.

### Tier 3 — 보안, 자원과 신뢰 경계

**PASS (P0=0, P1=0).** 실행 시 ambient toolchain discovery를 하지 않고
checked-in executable path/digest가 없는 언어는 `not-provisioned`로 유지한다.
FDL source, runner manifest, generated-output manifest와 combined digest를
evidence projection에 결합해 row별 blocker SHA를 만든다. network egress,
memory limit, process count/tree containment probe는 metric과 분리된
non-metric oracle로 고정되어, 실행하지 않은 sandbox 보장을 PASS로 과장하지
않는다.

남은 P2는 security probe가 실제 locked runner sandbox를 아직 실행하지 못한다는
범위 경계다. 이는 이번 변경의 결함이 아니라 runner provision 전제이며,
provision 후 동일 5개 key를 실제 실행해 read-back해야 한다.

근거: `src/matrix.rs:531-550, 620-688, 830-848`,
`schema/security-probes.tsv`, `provenance/expected-runner-digests.json`.

### Tier 4 — 호환성, provenance와 feature 격리

**PASS (P0=0, P1=0).** Fory 1.7.8와 `fory-compiler==1.7.8`의 source ledger,
FDL SHA-256, generated-output manifest SHA-256, runner manifest SHA-256을
기록한다. matrix artifact에는 repository commit, Rust/Cargo, platform/CPU,
fixture digest, inventory/runner/generated-output digest와 실행 command가
포함된다. production serialization crate와 root facade에 Fory dependency나
feature edge를 추가하지 않았다.

근거: `src/provenance.rs`, `src/matrix.rs:740-800`,
`provenance/{expected-sources,expected-runner-digests,generated-output-v1}.json`,
`cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`.

### Tier 5 — 성능, 안정성과 artifact lifecycle

**PASS (P0=0, P1=0).** matrix 생성은 fixed inventory를 한 번 확장하고
deterministic CSV/manifest/raw/report를 만든다. 600개 row의 cardinality와
unique evidence key를 CLI smoke에서 확인했으며, 이번 변경은 cross-language
성능 우위를 주장하지 않는다. 기존 native/xlang 측정 경로와 IDL deferred
상태를 섞지 않는다.

P2로 남긴 후속 hardening은 `write_matrix_artifacts`가 각 artifact를 순차적으로
`fs::write`한다는 점이다. private staging directory와 atomic rename은 아직
없으므로 프로세스 중단 시 부분 산출물이 남을 수 있다. 이는 현재 BLOCKED
receipt의 정확성을 깨뜨리지 않지만, 실제 runner를 provision하는 후속 작업에서
수리할 항목이다.

근거: `benchmark/fory-evaluation/src/main.rs:243-302`,
`src/matrix.rs:1055-1128`, CLI 600-row smoke.

### Tier 6 — 테스트와 관측성

**PASS (P0=0, P1=0).** focused tests, workspace tests, Clippy, Rustdoc, format,
diff check, source checksum과 CLI smoke를 모두 fresh run으로 확인했다. CLI
manifest는 `expected_rows=600`, `observed_rows=600`, mode별 300행과 600개의
unique `evidence_ref`/`evidence_sha256`를 내보냈고, IDL compiler receipt는
`available=true`, `resolved_path=null`, blocker
`BLOCKED_LANGUAGE_RUNNER_NOT_PROVISIONED`로 read-back했다.

근거: 아래 Validation 명령과 `/tmp/fory-eval-smoke.B6dUER`의 read-back 결과.

### Tier 7 — 사용자 문서, 운영과 release handoff

**PASS (P0=0, P1=0).** README 두 locale, `WIP.md`, 연구 문서는 Issue #115가
benchmark-only이며 실제 runner가 준비되기 전에는 `BLOCKED`라는 점을 같은
용어로 설명한다. Fory compiler receipt 성공을 cross-language compatibility
성공으로 확장하지 않는다. PR 생성·CI read-back·merge·tag·publish는 이번
요청 범위가 아니며 다음 workflow gate로 남겼다.

근거: `README.md`, `README.ko.md`, `WIP.md`,
`docs/research/2026-12-19-issue-115-fory-xlang-idl.md`.

## 통합 findings와 Step 6-R verdict

| 분류 | 결과 | 처리 |
| --- | ---: | --- |
| P0 | 0 | 차단 결함 없음 |
| P1 | 0 | 수리 후 차단 결함 없음 |
| P2 | 2 | 실제 five-language runner/sandbox 실행과 atomic artifact write는 후속 hardening |
| P3 | 0 | 추가 finding 없음 |

**Step 6-R: PASS — P0=0, P1=0.** 이 verdict는 exact head에 대한 main-session
inline fallback이며 독립 native reviewer attestation이 아니다. `N/A (single-
developer lane)`은 maintainer 범위에 따른 human-review subgate에만 적용한다.

## Fresh validation

| 명령 | 결과 |
| --- | --- |
| `cargo fmt --all` | PASS |
| `cargo test -p fory-evaluation --locked --tests` | PASS |
| `cargo test --workspace --locked` | PASS |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | PASS |
| `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps --locked` | PASS |
| `cargo fmt --all -- --check && git diff --check origin/develop...HEAD` | PASS |
| `shasum -a 256 --check benchmark/fory-evaluation/provenance/expected-sources.sha256` | PASS |
| `cargo run -p fory-evaluation --locked -- run --output <smoke-dir> --version 0.5.4` + manifest assertions | PASS; 600 rows, mode별 300, unique evidence 600 |

## Writer DoD

| 항목 | 결과 | 근거 |
| --- | --- | --- |
| SPW-01 | PASS | review 범위, 독자, exact head/base, source path와 미해결 runner 전제를 상단에 고정 |
| SPW-02 | PASS | 7개 tier, finding severity/disposition, validation, release boundary와 verdict를 포함 |
| SPW-03 | PASS | 한국어 기술 문체, 명령·식별자·상태 token 보존, `bluetape-writer` 자연스러움 checklist read-back |
| SPW-04 | PASS | 구현 source, schema, tests, CLI manifest와 native receipt를 대조하고 pre-repair 결과를 승계하지 않음 |
| SPW-05 | PASS | 최종 Markdown read-back과 P0/P1 gate를 이 문서에 기록 |

KO-01~KO-07: PASS. 변경된 한국어 문서에 대해 사실·숫자·명령·식별자를
보존했고, generic claim을 evidence로 치환했으며, `audit-korean-terms.mjs`
결과는 `findings=0`이다.

## 다음 gate

현재 worktree는 exact commit에서 보존한다. 다음 작업은 다섯 언어의 locked/offline
runner, generated registration과 payload round-trip을 provision한 뒤 동일한
600-row inventory와 5개 security probe를 재실행하는 것이다. 이 pre-PR 증거를
기준으로 PR #150이 `develop`에 생성되었고, Step 7-R은 실제 PR diff와 live CI를
대상으로 별도 수행한다. merge와 release는 여전히 이 문서의 범위 밖이다.
