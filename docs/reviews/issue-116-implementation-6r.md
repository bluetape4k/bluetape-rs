# Issue #116 구현 Step 6-R — 7-Tier 코드 리뷰

기준일: 2026-12-13 KST  
대상: `origin/develop...feat/issue-116-protobuf-adapter`  
승인 범위: Issue #116, milestone `0.5.2`, 승인된 Type-A 계획·Step 3-R·Step 3-P  
검토 방식: native `code-reviewer`/`verifier` host 부재를 명시한 main-session
inline fallback

## 범위와 provenance

이번 Step 6-R은 `origin/develop`부터 현재 구현 head까지의 코드, 테스트,
benchmark artifact, 공개 문서와 rollout 계약을 7개 관점으로 읽었다. 구현은
`prost` 기반 typed adapter를 기본 feature와 분리하고, `protobuf-any`는
별도 opt-in으로 exact type URL을 요구한다. `ProtobufSerializer<T>`와
`ProtobufAnySerializer<T>`는 기존 Serde serializer trait을 암묵적으로
구현하지 않는다.

구성된 native host
`/opt/homebrew/Caskroom/codex/0.177.3/bin/codex-code-mode-host`는 실행 파일이
없어 독립 lane을 수행할 수 없었다. 이 실패와 이전 receipt의 bounded recovery
기록은 보존하며, 아래 verdict는 독립 reviewer attestation이 아닌 workflow가
허용한 inline fallback이다. 사람 리뷰는 단일 maintainer 범위에 따라
`N/A (single-developer lane)`로 기록한다.

## 통합 verdict

**PASS — P0=0, P1=0, P2=0, P3=0**

`Inline verdict: PASS; P0=0, P1=0.`

현재 구현 범위에서 P0/P1 차단 결함은 찾지 못했다. PR 생성, CI read-back,
merge, publish, tag는 이 리뷰의 승인 범위가 아니며 별도 workflow gate로
남긴다.

## 7-Tier 결과

### Tier 1 — API와 계약

- **판정: PASS (P0=0, P1=0).**
- `crates/serialization/src/protobuf.rs`의 `ProtobufSerializer<T>`는
  `format=protobuf`, `content_type=application/protobuf`, `adapter=prost`,
  `version=1` canonical metadata를 constructor에서 고정한다.
- `serialize_message`/`deserialize_message`는 `prost::Message`와
  `Default` 경계를 명시하고, root facade는
  `serialization-protobuf` feature로만 이를 노출한다.
- `ProtobufAnySerializer<T>`는 `protobuf-any` 아래에서만 노출되며
  `prost::Name::type_url()`을 계약의 일부로 삼는다. 기존 Serde API와
  자동 fallback을 추가하지 않았다.
- 근거: `cargo test`의 focused protobuf/Any와 root facade tests, focused
  Rustdoc doctest, `src/lib.rs` 및 crate Rustdoc.

### Tier 2 — 정확성, 경계값과 오류

- **판정: PASS (P0=0, P1=0).**
- round-trip, known fixture, unknown field 보존, truncation/malformed
  wire, wire-incompatible target, exact size limit, metadata mismatch와
  Any wrong URL/value 오류를 각각 테스트했다.
- `deserialize_message`는 `T::decode`보다 먼저 metadata를 검증한다.
  Any는 envelope decode 후 exact type URL을 비교하고 value를 decode한다.
- 사용자 입력의 payload, URL, source error를 오류 문자열에 싣지 않고
  고정된 `SerializationError` 문구로 redaction한다.
- 근거: `crates/serialization/tests/protobuf.rs`와
  `crates/serialization/tests/protobuf_any.rs`의 12개/4개 테스트,
  root facade test, `cargo test --workspace --all-features --locked`.

### Tier 3 — 보안, 자원과 신뢰 경계

- **판정: PASS (P0=0, P1=0).**
- 기본 `DEFAULT_MAX_PAYLOAD_SIZE` 16 MiB는 parser 전에 확인하는 입력 byte
  cap이다. decoded allocation, CPU/time, nesting depth, authentication과
  integrity 보장을 주장하지 않고 Rustdoc과 README에서 한계를 명시했다.
- Any의 type URL과 payload는 로그/오류로 유출하지 않으며, caller-owned
  namespace와 outer resource budget을 유지한다.
- raw payload/URL/schema를 관측 명령에 기록하지 않는 rollout 계약을
  `README`, `README.ko`, `WIP.md`에 고정했다.
- 추가적인 인증/서명 계층이나 dynamic registry를 발명하지 않았다.
- 근거: metadata-before-parser 및 redaction tests, `config.rs`, Rustdoc,
  `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`.

### Tier 4 — 호환성, feature 격리와 API 진화

- **판정: PASS (P0=0, P1=0).**
- `prost`/`prost-types`는 optional feature edge로 격리된다. no-feature
  production graph에는 두 crate가 없고, `protobuf`에서만 `prost`,
  `protobuf-any`에서만 `prost-types`가 production edge로 나타난다.
- feature-off compile probes는 `ProtobufSerializer`/`ProtobufAnySerializer`
  가 의도적으로 unresolved임을 확인하며, opt-in API가 기본 feature로
  새지 않는 것을 입증한다.
- Rust 2024와 locked dependency를 유지하고, gRPC/tonic, dynamic registry,
  implicit format fallback은 범위 밖으로 남겼다.
- 근거: 세 `cargo tree` read-back, no-feature `cargo check`, 두 expected
  failure probe, workspace all-features test/doc.

### Tier 5 — lifecycle, cache rollout과 운영

- **판정: PASS (P0=0, P1=0).**
- namespace를 `protobuf-v1-<type-schema>`와
  `protobuf-any-v1-<type-schema>`처럼 caller-owned로 문서화했다.
- rollout 순서는 writer 전환 → 검증된 reader 전환 → 의도적 cache miss와
  rebuild 관측 → checksum/metadata/type URL 불일치 시 rollback으로
  고정했다. 동시 전환을 완료로 추론하지 않으며 raw payload를 관측하지
  않는다.
- reader는 metadata와 type URL을 먼저 확인하므로 잘못된 entry가 target
  parser로 흘러가지 않는다. cache eviction/rebuild와 외부 consistency
  정책은 caller 책임으로 남겨 과장하지 않았다.
- 근거: root/crate README 양언어, `WIP.md`, `CHANGELOG.md`, rollout
  observation/rollback sections와 corresponding tests.

### Tier 6 — 성능, benchmark와 재현성

- **판정: PASS (P0=0, P1=0).**
- benchmark는 같은 six-fixture matrix에 Postcard, JSON, typed Protobuf를
  적용하고 metadata envelope 생성·검증을 포함한다. `protobuf-any`는 다른
  wire shape와 exact URL 진단 목적 때문에 비교표에서 제외했다.
- checked-in fixture mapping, manifest/FNV checksum, selected feature를
  출력하는 `benchmark_command()`와 0.5.2 CSV/Markdown/raw provenance를
  고정했다. 0.5.0 baseline은 diff 없이 보존했다.
- cold setup median `3.09s`, warm steady median `0.02s`는 이 환경의
  bounded local observation이며 production superiority나 allocation,
  profiling 결론으로 확장하지 않는다.
- 근거: `benchmark/serialization-benchmark/src/lib.rs`,
  `protobuf_fixtures.rs`, generated artifact SHA-256 및 baseline diff,
  benchmark mapping test.

### Tier 7 — 문서, 테스트와 release handoff

- **판정: PASS (P0=0, P1=0).**
- root/crate README와 `.ko` locale, root/crate Rustdoc, `WIP.md`,
  `CHANGELOG.md`가 feature/API/Any/resource/rollout 경계를 서로 맞춘다.
- writer DoD는 SPW-01~SPW-05를 PASS로 기록했고 terminology audit은
  `findings=0`이다. `cargo fmt`, focused tests/doctests, workspace
  all-features test, Clippy, Rustdoc, diff check가 모두 fresh PASS다.
- release-facing 상태는 아직 `0.5.1` package line이며, 0.5.2 PR/CI/merge/
  publish/tag는 수행하지 않았다. 이 review PASS를 release 승인으로
  확장하지 않는다.
- 근거: `docs/reviews/issue-116-writer-dod.md`,
  `docs/reviews/issue-116-implementation-verifier.md`, full verification
  command read-back.

## Findings와 잔여 위험

| 분류 | 결과 | 처리 |
|---|---:|---|
| P0 | 0 | 차단 결함 없음 |
| P1 | 0 | 차단 결함 없음 |
| P2/P3 | 0 | 현재 구현 범위에서 추가 조치 없음 |

남은 위험은 결함 판정이 아니라 다음 gate의 증거 범위다.

1. native independent reviewer/verifier host는 실행되지 않았고 실패
   provenance만 보존했다.
2. CI와 GitHub PR 상태, mergeability, human review read-back은 PR 생성 후
   exact head에서 다시 확인해야 한다.
3. publish/tag와 실제 downstream cache rollout은 이 worktree 검토 대상이
   아니다.

## Step 6-R closeout

이 보고서와 verifier/writer DoD는 receipt의 `--expected-head`에 바인딩하여
현재 구현 head의 pre-PR 증거로 기록한다. 이후 gate는 PR 생성 요청이 명시될
때에만 시작한다.

