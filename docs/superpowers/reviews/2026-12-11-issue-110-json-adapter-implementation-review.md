# Issue #110 JSON 어댑터 구현 리뷰

기준일: 2026-12-11 KST
검토 유형: Step 5 검증 및 Step 6-R 구현 리뷰
대상: `bluetape-rs`, branch `feat/json-serializer-110`
기준 commit: `dadf71b8880939be52890a40f4c52b7e8e6305f3`
검토 시 HEAD: `c8f3a8bb610d8f9bcc3e698892771facc58b02c6`와 해당 commit 이후 issue worktree diff
검토 시 NUL-safe 변경 path: 22개 (tracked 수정 16개, 신규 6개)

## 최종 판정

**Inline verdict: PASS; P0=0, P1=0.**

Step 5 requirement-to-test, 범위, README/Rustdoc parity, 위험-검증 연결 및 현재
validation 결과는 독립 verifier가 PASS했다. Step 6-R 여섯 관점과 main-session
통합 판정은 PASS이며 P0=0/P1=0이다. API/security와 최종 writer 재검토도 PASS했다.
문서·예제·테스트 contract에서 발견한 항목은 수정 후 재검토했다. 해결되지 않은
성능 P2 두 건은 Issue #118의 canonical fixture/provenance 측정으로 보류한다.
Ops 독립 review lane은 완료되지 않아 main-session inline fallback으로 확인했으며,
독립 attestation으로 주장하지 않는다. 이 리뷰 과정에서는 production behavior를 바꾸지 않았다.

이 판정은 로컬 구현 diff에 한정한다. PR exact-head CI, Step 7-R, merge와 publication
증거를 대신하지 않는다.

## SPW-01 — 범위와 독자

Issue #110의 `bluetape-rs-serialization` `json` feature와 root facade의
`serialization-json` feature를 검토했다. 독자는 Rust API caller와 repository
maintainer다. 검토 산출물과 reader-facing prose는 한국어로 작성하고, Rust API,
feature, command 및 file path는 원문을 유지한다.

최종 검토에서 `git status --porcelain=v1 -z`를 확인해 22개 변경 path를 확인했다.
tracked 수정 16개와 신규 6개(source/test/readiness/review/lesson)가 모두 Issue #110
범위다. 다른 worktree path는 발견하지 않았다.

## SPW-02 — 관점별 판정

| 관점 | 검토 역할 | 초기 발견 | 최종 처분 |
|---|---|---|---|
| 성능 | `code-reviewer` | P2 2건 | 중복 UTF-8 scan과 metadata policy clone 측정을 #118로 보류. 새 성능 주장을 하지 않는다. |
| 안정성 | `verifier` | P2 2건, P3 2건 | 크기·신뢰 경계를 문서화하고 다중 바이트 제한 테스트를 추가했다. 기존 depth-256 typed-error/no-panic 테스트가 승인 계약을 충족한다. serde 내부 임계값 근처의 추가 테스트는 공개 계약이 아니므로 불필요하다. |
| 보안 | `code-reviewer` | P2 2건, P3 1건 | 크기 제한의 실제 경계와 trust metadata의 인증·무결성 비보장을 README와 readiness 문서에 명시했다. P0/P1은 없었다. |
| Ops | `verifier` 및 main-session inline review | 독립 lane 미완료 | agent 중단 후 독립 attestation은 없다고 기록한다. 동기식 pure converter, 외부 I/O 및 lifecycle 부재, CI workflow 변경 부재를 inline으로 확인했다. P0/P1 없음. |
| Developer/API | `code-reviewer` | P2 3건, P3 1건 | `String` target UTF-8 test, escaped oversize test, focused/root Rustdoc 예시를 보완했다. 마지막 영문 Rustdoc 문장을 한국어로 바꾸고 재검토했다. |
| User/caller | `verifier` | P2 2건 | README에 direct `serde` derive dependency를 적고 모든 새 JSON Markdown 예시를 완전한 `fn main`으로 바꿨다. |
| Step 5 통합 검증 | `verifier` | 독립 검증 lane PASS | 당시 20개 planned implementation path, spec 추적표, 다국어 문서, feature matrix, validation 및 알려진 제한을 확인했다. 아래 22개는 최종 상태에서 별도로 NUL-safe 재집계했다. |
| 문서·한국어 | `writer` | 초기 P2 3건, 재검토 P2 2건/P3 1건 | 의존성 안내, 완료 evidence, 미사용 import를 고쳤다. 최종 재검토는 P0/P1/P2/P3 모두 0이다. |

초기 lane의 P2 개수는 관점 간 같은 사실을 중복 집계한다. 아래 통합 목록은 중복을
합쳐 각각 한 번만 판정한다.

## 발견과 처분

### 수정 또는 수용한 문서·테스트 누락

- invalid raw UTF-8 경계를 `JsonSerializer::<String>`으로 검증한다.
  (`crates/serialization/tests/json.rs:214-223`)
- escaped valid/malformed oversize input을 parser 전에 크기 제한으로 거부하고,
  다중 바이트 JSON을 UTF-8 byte 길이로 계산한다.
  (`crates/serialization/tests/json.rs:381-462`)
- 기존 depth 256 hostile-input test가 typed error와 no-panic 계약을 검증한다.
  serde_json의 비공개 내부 깊이 임계값 바로 아래/위의 별도 성공 조건은 adapter
  계약에 추가하지 않는다. (`crates/serialization/tests/json.rs:339-350`)
- Focused README의 실행 예시에 direct `serde` derive 의존성과 완전한 `fn main`을
  넣었다. Postcard DTO의 derive dependency를 `serde = { version = "1.0", features = ["derive"] }`
  로 명시하고 test-support 예제의 미사용 trait import를 제거했다. Root/focused README의
  Rust 예제 다섯 개를 strict warning check했다.
  (`crates/serialization/README.md:12-20, 54-70, 144-161`; root README의 serializer 예시)
- Focused crate와 root facade Rustdoc에 typed bytes round-trip 및 compact
  unenveloped string 예시를 둔다. 새 public Rustdoc heading은 한국어다.
  (`crates/serialization/src/json.rs:30-49`; `src/lib.rs:45-73`)
- Readiness 제목과 독자용 heading을 한국어로 정리했다. README와 readiness 문서에
  최종 bytes/input bytes 제한, intermediate/decoded allocation, CPU/time, parser
  depth 한계와 authentication/integrity caller 책임을 적었다.
  (`docs/release/2026-12-10-v0.5.1-json-readiness.md:74-97`)

### 성능 관찰 — Issue #118로 보류

- Envelope decode는 `std::str::from_utf8`로 payload-free invalid-UTF-8 오류를
  구별한 뒤 `serde_json::from_slice`를 호출한다. JSON bytes가 재검사될 수 있다.
  보안 오류 계약을 유지하고 현재 issue에서 성능 주장을 하지 않는다.
  같은 fixture와 provenance를 사용하는 #118에서 측정한 후 최적화를 판단한다.
  (`crates/serialization/src/json.rs:269-279`)
- `expected_metadata()`가 `metadata_policy()`를 반환하므로 decode마다 owned policy
  string 복사가 발생한다. 공유 trait 계약을 바꾸는 일은 이 범위보다 넓다. #118에서
  비용을 측정하고 변경 필요성을 판단한다.
  (`crates/serialization/src/json.rs:281-283`)
- 16 MiB 설정은 최종 encoded bytes 및 입력 JSON byte 길이 검사다. 전체 peak
  allocation, decode 결과, 실행 시간 또는 parser nesting의 hard bound가 아니다.
  `TrustedInternal` metadata는 암호학적 인증이나 변조 탐지를 하지 않는다. 이는
  명시된 비목표이며 README와 readiness에서 caller 책임을 밝혔다.

## SPW-03 — 한국어 자연스러움과 용어

기술 식별자, Rust API, feature 이름, 명령과 error token은 그대로 두고 설명과
판정은 한국어로 작성했다. 새 review/lesson을 포함해 root/focused 한국어 README,
WIP, CHANGELOG, benchmark README, readiness, plan, review, lesson 등 9개 문서에
`audit-korean-terms.mjs`를 실행했다. 2026-12-11 최종 실행은 findings=0이다.

## SPW-04 — 기술 정확성과 검증 연결

| 주장 | 증거 |
|---|---|
| Metadata를 JSON parse 전에 검증 | `crates/serialization/src/json.rs:269-279`; metadata-first failure test |
| 잘못된 UTF-8이 payload 없이 분류됨 | `json.rs:271-277`; String target test `json.rs:221-223` |
| Oversize escaped input parse 이전 거부 | `json.rs` string helper와 `tests/json.rs:411-425` |
| UTF-8 byte length 경계 | `tests/json.rs:429-462` |
| Parser depth 오류는 panic 없이 typed 반환 | `tests/json.rs:339-350` |
| Default dependency graph에서 JSON 제외, opt-in graph에서 활성 | `cargo tree` default/opt-in 실행 결과와 feature-off negative probe |

검토에서 확인한 validation 결과:

- JSON direct integration test: 17/17 통과.
- Root facade `serialization-json` smoke test: 1/1 통과.
- Focused crate Rustdoc: 일반 9개와 compile-fail 2개 통과.
- Root facade Rustdoc: feature-on 2/2, feature-off 2/2 통과; JSON 예시는
  `RUSTDOCFLAGS="-D warnings"`로 실행했다.
- `cargo test --workspace --all-features --locked`: 통과.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`:
  통과.
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked`:
  통과.
- `cargo fmt --all -- --check`, `git diff --check`, Korean terminology audit:
  통과.
- Root/focused README의 Rust code fence 다섯 개를 임시 scratch package로 추출해
  `RUSTFLAGS="-D warnings" cargo check --offline --examples`: 통과.
- Feature-off negative compile probe는 예상대로 exit code 101을 반환했다.
- API/security reviewer의 `cargo check -p bluetape-rs-serialization
  --no-default-features --features json --tests --locked`와
  `rust-analyzer diagnostics .`에서 error diagnostic은 없었다.

이 결과는 로컬 worktree 검증이다. GitHub PR checks나 exact-head CI를 뜻하지 않는다.

## SPW-05 — 산출물 read-back

PASS — 최종 수정 뒤 이 문서 전체를 read-back해 header, verdict, review lens,
finding disposition, evidence table, code fence와 표를 확인했다. 9개 문서 terminology
audit은 findings=0이고, NUL-safe 변경 path는 22개다. 최종 writer 재검토는
P0=0/P1=0/P2=0/P3=0이며 수정 사항이 없다.

## DoD와 남은 범위

- Step 5 독립 verifier: PASS.
- Step 6-R 통합: PASS, P0=0/P1=0. 최종 writer/API-security 재검토도 PASS, P0/P1/P2/P3=0.
- 남은 P2: 성능 관찰 2건을 #118에서 측정한다. 다른 P2/P3는 수정 후 재검토했다.
- Ops: 독립 lane은 완료되지 않았다. Main-session inline fallback PASS이며 독립 attestation은 아니다.
- Production behavior: review repair에서 바뀌지 않았다.
- PR, exact-head CI, Step 7-R, merge, tag, publication: 아직 수행하지 않았으며 별도
  권한/후속 gate다.
- SPW-01~05: PASS. Korean audit과 final read-back을 완료했다.

## Step 7-R — PR #140 사후 검토

### 검토 범위와 근거

- 작업 유형: Issue #110 Type A의 `bluetape-workflow` Step 7-R.
- PR: [#140](https://github.com/bluetape4k/bluetape-rs/pull/140), base `develop`, 검토 시작 시 head `3cce13fe536c705ab39178dc8c2c698806ebf4db`.
- 비교 기준: `dadf71b8880939be52890a40f4c52b7e8e6305f3...3cce13fe536c705ab39178dc8c2c698806ebf4db`, tracked path 25개, 2,922 insertions / 79 deletions.
- 입력: live Issue #110의 범위와 완료 조건, 승인 설계·계획·Step 6-R 보고서, 현재 Rust source/test/doc diff, PR body·metadata·reviews·threads와 exact-head CI.
- PR read-back: `develop` 대상, milestone `0.5.1`, assignee `debop`, Issue #110의 label 집합 일치, `MERGEABLE`. Review와 inline thread는 0건이다.
- exact-head CI run [48787512601](https://github.com/bluetape4k/bluetape-rs/actions/runs/48787512601): `Check`, `Clippy`, `Coverage`, `Format`, `Rustdoc`, `Test` 6/6 PASS.

### Native review 재시도와 inline 보완

최초 bounded recovery에서 code-reviewer, security-reviewer, verifier replacement lane이 중단 상태가 되었다. 사용자의 재시도 요청에 따라 새 replacement를 만들지 않고 같은 reviewer ID에 follow-up을 보냈다. 현재 기준 정보의 role mapping은 세 역할 모두 `gpt-6-luna` / `max`이며 별도 모델 override를 넣지 않았다. code-reviewer와 security-reviewer는 exact head `3cce13fe536c705ab39178dc8c2c698806ebf4db`에서 PASS를 반환했고, verifier는 구현·acceptance를 PASS로 확인했지만 sequence 60 receipt의 미완료 때문에 전체 DoD를 BLOCKED로 반환했다. 코드·보안·검증 결과는 독립된 역할 결과로 기록하되, receipt에 아직 새 follow-up 응답을 첨부하지 않았으므로 helper가 승인한 terminal lane evidence로 오인하지 않는다.

주 세션은 나머지 관점과 통합을 inline으로 검토했다. 아래 표는 독립 결과와 inline 결과의 출처를 나누어 표시한다.

| 관점 | 판정 | 근거와 처분 |
|---|---|---|
| 성능 | PASS; P0=0, P1=0 | Inline과 code-reviewer가 UTF-8 재검사 및 `expected_metadata()` owned policy clone을 확인했다. 동작 결함이나 benchmark-backed 우위 주장은 없다. 측정 추적이 닫힌 #118을 가리키는 점을 P2-02에 기록한다. |
| 안정성 | PASS; P0=0, P1=0 | Inline 검토에서 parser depth 256 hostile-input test가 panic 없이 typed error를 확인하는 것과 잘린 문서, trailing input, UTF-8 및 정확한/초과 크기 경계를 대조했다. 동기식 pure conversion이므로 task·resource shutdown 경계는 없다. |
| 보안 | 독립 security reviewer PASS; P0=0, P1=0, P2=2 | `T: DeserializeOwned`가 decode target을 고정하고 payload가 type을 선택하지 않는다. Metadata를 parser보다 먼저 검증하며 invalid UTF-8 및 parser 오류는 payload를 드러내지 않는다. Reviewer가 결과·중간 할당 한계와 decode 재순회를 P2로 확인했으며 두 경계는 Rustdoc과 README에 공개되어 있다. |
| 운영 | Inline PASS; P0=0, P1=0 | Adapter는 외부 I/O, background task, logging, metrics, shared state를 추가하지 않는다. Health/readiness, shutdown, rollout automation과 runtime runbook은 이 scope에서 N/A다. Namespace·rollback·cache 조치는 caller 책임으로 문서화했다. |
| 개발자/API | 독립 code-reviewer PASS; P0=0, P1=0, P2=1 (수정, 재검토 대기) | Optional `json` / `serialization-json` feature, typed errors, Rustdoc success/compile-fail example, focused crate/root facade export와 feature-off 경계를 확인했다. JSON README의 `0.5.1` dependency 예제가 publish 전 사용 가능한 것처럼 보인다는 P2를 찾았고 네 README에 publish 시점 안내를 추가했다. |
| 사용자/호출자 | Inline PASS; P0=0, P1=0 | README 양언어의 feature 선택, serde derive 의존성, bytes envelope와 unenveloped inspection 차이, namespace/rollback, redaction 경고 및 JSON 예제의 배포 시점을 대조했다. Known JSON output assertion과 UTF-8 byte 크기 검사가 있다. |
| main-session 통합 | Inline PASS; P0=0, P1=0 | Issue acceptance, Cargo feature 경계, source/test/docs, CHANGELOG, `WIP.md`, benchmark/readiness 자료와 독립 결과를 대조했다. verifier는 구현·acceptance를 PASS로 보고했으나 workflow receipt 미완료를 이유로 전체 DoD를 BLOCKED로 남겼다. |

### Findings와 처분

- **P0=0, P1=0.** code-reviewer, security-reviewer, verifier 및 inline 통합에서 메모리 안전성, typed decode 경계, 오류 유출, default feature 누출, async lifecycle 또는 acceptance coverage blocker를 찾지 못했다.
- **P2-01 — 크기 제한은 전체 resource budget이 아님:** `crates/serialization/src/json.rs:153-188, 252-261`의 serialize 크기 제한은 결과 materialization 후 적용되어 intermediate/peak allocation이나 CPU를 제한하지 않는다. Decode 입력 byte 제한도 decoded object allocation, CPU 또는 parser depth 한도가 아니다. Rustdoc과 양언어 README가 한계를 명시하며, 이 동작은 승인된 설계 계약이다. hard budget이 필요하면 caller-side budget 또는 별도 bounded/streaming 설계가 필요하다.
- **P2-02 — JSON 성능 관찰에 유효한 후속 추적이 없음:** `crates/serialization/src/json.rs:269-283`은 invalid UTF-8을 먼저 분류한 뒤 parser가 입력을 다시 순회하고, metadata policy를 반환할 때 owned 값 복사가 발생한다. 기존 Step 6-R은 측정을 #118에 보류했으나 live #118은 PR #139로 닫혔다. #139는 Postcard 기준선과 harness를 추가했고 [현재 report table](../../benchmark/serialization-0.5.0-rust.md#후속-cross-format-report-template)은 JSON 측정 값을 `future 0.5.1`로 남긴다. #110은 benchmark 결과나 성능 우위 주장을 추가하지 않았다. 측정 전에는 최적화하지 않으며 후속 측정에는 새 추적 항목이 필요하다. 이번 요청에서 새 GitHub issue는 만들지 않았다.
- **수정된 P2 — publish 전 JSON 의존성 예제:** independent code-reviewer가 현재 미배포 `0.5.1` dependency 선언을 즉시 사용 가능한 것처럼 보이는 문제로 지적했다. root와 crate README의 EN/KR 네 파일에 `0.5.1` publish 이후 사용할 선언임을 분명히 하는 안내를 추가했다. 수정은 문서 범위이며 코드 동작은 바꾸지 않는다.

### Acceptance와 검증 대조

| Issue #110 요구 | 검토 증거 | 상태 |
|---|---|---|
| Struct/enum typed round-trip 및 명시적 target type | `crates/serialization/tests/json.rs:176-212`, `json.rs` compile-fail Rustdoc | PASS |
| Invalid JSON/UTF-8/type mismatch의 payload-free typed error | `crates/serialization/tests/json.rs:214-251, 310-350, 464-475` | PASS |
| Optional backend와 기본 feature 분리 | `Cargo.toml`, `crates/serialization/Cargo.toml`, `src/lib.rs`; 기존 feature tree/feature-off 증거; PR CI | PASS |
| 크기 제한과 검사 순서 | `crates/serialization/src/json.rs:169-219, 252-279`; exact/oversize 및 Unicode 경계 테스트 | PASS |
| Compact JSON inspection example과 cache envelope 경계 | root/focused Rustdoc 및 README 양언어 | PASS |
| PR exact-head 품질 확인 | run `48787512601`, 6/6 required checks | PASS |

Inline static scan에서 production Rust source의 `unsafe`, panic, task spawn, lock/atomic hit은 없었다. 유일한 `unwrap()` hit는 `json.rs` compile-fail Rustdoc 예제의 실패 경로다. code-reviewer/security-reviewer는 `git diff --check`, feature-off/default dependency 분리와 Rust analyzer diagnostic을 확인했으며 로컬 tests는 실행하지 않았다. CI run `48787512601`의 6개 check는 code head `3cce13f...`에서 PASS다. 새 문서 read-back 뒤 변경 head의 새 CI를 확인한다. 앞선 Step 6-R의 local test 수치는 이전 evidence이며 새 실행이라고 주장하지 않는다.

### Workflow receipt 상태

Receipt run `20261211T112619Z-0eea142d`의 현재 helper 기록은 sequence 60이며 `resume-check`는 chain 손상 없이 `running`을 확인했다. Replacement 한도 도달 시 `liveness-check`가 `main_takeover`를 권고했고, 이전 native interrupt 이후 `interrupt-result`는 `coordinator_conflict: liveness policy does not authorize interrupt`로 거부됐다. 사용자가 동일 reviewer 재시도를 요청한 뒤 code/security 결과와 verifier의 BLOCKED 판정은 돌아왔으나 helper에는 아직 기록하지 않았다. 이 follow-up 결과를 기존 probe acknowledgement와 완료 전이로 정직하게 반영할 수 있는지, main lane·component evidence를 보완한 후 `completion-check`로 확인한다. helper가 거부하면 직접 receipt를 편집하거나 독립 결과를 위조하지 않고 CG-14를 BLOCKED로 둔다.

현재 Step 7-R 결과는 **P0=0, P1=0, P2=2; overall workflow receipt PENDING**이다. PR merge, local canonical sync, cleanup, release와 publish는 수행하지 않았다.

### SPW-01~05 및 DoD

- **SPW-01 — 범위·독자·근거:** PASS — Type A Step 7-R, PR #140, Issue #110, code head/base, 25개 tracked path, 승인 spec/plan, live CI·PR metadata, 동일-model reviewer 재시도 결과를 고정했다. #118/#139와 report table을 다시 확인했다.
- **SPW-02 — 리뷰 산출물 계약:** PASS — 독립·inline 결과 provenance, 여섯 관점, 통합 판정, P0/P1/P2 disposition, acceptance matrix, 검증 경계와 receipt blocker를 기록했다.
- **SPW-03 — 한국어 기술 문체:** PASS — `KO-01`~`KO-07`을 facts/identifiers freeze 후 적용했고 English API·command·URL·status token만 보존했다. Korean locale 산출물 4개 terminology audit은 findings=0으로 통과했다.
- **SPW-04 — 근거 추적성:** PASS — file/line, issue/PR/CI 번호와 상태를 source 또는 live GitHub read-back과 대조했다. #118의 closed 상태, 아직 없는 JSON measurement, README P2 수정 결과를 분리했다.
- **SPW-05 — 최종 read-back:** PENDING — 마지막 README/report/WIP 변경 뒤 `git diff --check`, terminology audit, 전체 artifact read-back, exact-head PR/CI 및 receipt `completion-check`를 갱신한다.

**Inline verdict: PASS; P0=0, P1=0.** Independent reviewer 재시도도 P0/P1=0을 반환했다. Non-blocking P2: 2 (unpublished-version 문서 문제는 수정됨). 이 verdict는 receipt closeout이나 CG-14 완료를 대체하지 않는다.
