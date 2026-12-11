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
