# 이슈 #112 serialization test-support Step 6-R 검토

날짜: 2026-12-06 KST
이슈: [#112 binary serialization test utility 및 cache payload 검증 추가](https://github.com/bluetape4k/bluetape-rs/issues/112)
마일스톤: `0.5.0`
워크트리: `.worktrees/feat-serialization-test-utility-112`
브랜치: `feat/serialization-test-utility-112`
기준 `develop`: `48f70303868d172eb36a8f792f9e1215c2d9ffe9`

## 검토 범위와 설계 고정

현재 변경은 `bluetape-rs-serialization` 내부의 additive `test-support`
feature와 root facade의 opt-in feature를 제공한다. 새 crate, 외부 dependency,
production cache runtime, eviction/migration/schema-drift abstraction은 추가하지
않았다. helper는 기존 `Serializer`/`Deserializer`, `SerializationError`,
`SerializedPayload` 계약을 그대로 사용한다.

후보 비교의 결론은 다음과 같다.

| 후보 | 판단 | 이유 |
|---|---|---|
| `crates/serialization`의 feature-gated module | 채택 | metadata/error/typed adapter 경계를 재사용하고 dependency를 늘리지 않는다. |
| `crates/test`에 serialization 의존 추가 | 기각 | generic test crate가 serialization contract를 소유하게 되고 feature graph가 넓어진다. |
| 별도 `serialization-test-support` crate | 기각 | 새 package/public publication boundary가 생겨 Type B 범위를 넘는다. |

공개 helper는 `assert_round_trip`, `assert_error_kind`,
`assert_deserialize_error`, `assert_malformed`,
`assert_cache_payload_boundary`로 한정했다. `assert_round_trip`은 caller가
compile-time으로 고정한 `T`만 사용하며, failure panic에는 error kind만 포함해
custom adapter source가 raw payload를 출력하지 않도록 했다. cache lifecycle은
helper가 소유하지 않는다.

## 검토 방식과 증거 경계

leader가 현재 diff를 직접 검사하고 아래 7-Tier를 수행했다. native 독립 lane도
시도했지만 다음 host 오류로 repository inspection 전에 종료됐다.

```text
failed to spawn code-mode host /opt/homebrew/Caskroom/codex/0.173.0/bin/codex-code-mode-host: host executable was not found
```

`code-reviewer`, `verifier`, `architect`, 보안 lane과 retry 모두 같은 오류를
보고했다. 따라서 아래 verdict는 **inline fallback review**이며 독립 reviewer
attestation이 아니다. native host가 복구되기 전에는 이를 독립 PASS 또는
merge-ready 승인으로 재명명하지 않는다.

## 7-Tier 결과

| Tier | 검토 관점 | 근거 | P0 | P1 | P2 | 판정 |
|---|---|---|---:|---:|---:|---|
| 1 | 요구사항·추적성 | live #112 범위, round-trip/failure/boundary 요구, feature/docs 변경 | 0 | 0 | 0 | PASS |
| 2 | API·아키텍처 경계 | `test_support` feature, root opt-in, 기존 trait/error/payload 재사용 | 0 | 0 | 0 | PASS |
| 3 | 정확성·경계 동작 | malformed/type/format/version/invalid metadata, empty/large/Unicode/nested/optional, cache limit | 0 | 0 | 0 | PASS |
| 4 | 호환성·의존성·ABI | default feature 불변, additive graph, 새 dependency 없음, Rust 2024/MSRV 유지 | 0 | 0 | 0 | PASS |
| 5 | 보안·진단·수명주기 | panic raw source 차단, payload-free typed kind, cache lifecycle 비소유 명시 | 0 | 0 | 0 | PASS |
| 6 | 테스트·CI·운영 | targeted/root/workspace tests, feature-off, clippy, rustdoc, fmt/diff | 0 | 0 | 1 | PASS (process gap) |
| 7 | 문서·유지보수성 | public Rustdoc, direct/root README guidance, Korean/English parity | 0 | 0 | 0 | PASS |
| **통합** | **inline fallback verdict** | **현재 구현 diff와 fresh command evidence** | **0** | **0** | **1** | **PASS; independent unavailable** |

## Tier별 확인

### Tier 1 — 요구사항·추적성

- live issue #112는 `OPEN`, `debop` assignee, milestone `0.5.0`, serialization 및
  test-support 범위임을 재확인했다.
- RED 단계에서 feature만 선언한 뒤 targeted test가 public module 부재로
  실패했다.

  ```text
  error[E0432]: unresolved import `bluetape_rs_serialization::test_support`
  ```

- GREEN 구현 후 reusable round-trip, malformed bytes, invalid metadata,
  format/version mismatch, target type mismatch, empty/large/Unicode/nested/
  optional value, cache payload boundary를 테스트로 고정했다.
- schema-drift, cache eviction/migration, benchmark은 명시적으로 범위 밖이다.

### Tier 2 — API·아키텍처 경계

- `crates/serialization/src/lib.rs`의 `#[cfg(feature = "test-support")] pub mod
  test_support;`는 기본 public surface를 바꾸지 않는다.
- root `serialization-test-support`는 direct crate feature를 연결하며,
  `serialization-postcard`와 함께 사용할 때 Postcard adapter와 helper가
  동시에 노출된다.
- `crates/test`는 수정하지 않았고, helper는 기존 trait와 caller-owned payload를
  받는 좁은 함수 API다.

### Tier 3 — 정확성·경계 동작

- `assert_round_trip`은 serialize → deserialize → `PartialEq` 순서를 보장하고
  payload를 반환해 boundary assertion을 연결한다.
- `assert_error_kind`는 invalid metadata와 encode/decode 오류를 같은 typed
  kind assertion으로 검증한다.
- `assert_deserialize_error`는 `Deserialize` operation을 추가 확인하고,
  `assert_malformed`는 `MalformedInput`으로 고정한다.
- `assert_cache_payload_boundary`는 `payload_size == bytes.len()`과 양수
  caller limit을 검사한다. empty payload 의미는 adapter 계약에 남긴다.

### Tier 4 — 호환성·의존성·ABI

- 기존 `default = []`, optional `postcard`, workspace dependency를 유지했다.
- 새 dependency와 `Cargo.lock` 변경은 없다.
- root no-default feature tree에 serialization/postcard가 없고, opt-in 조합에서만
  Postcard가 선택된다.
- Rust 2024와 workspace MSRV `1.85`에 맞는 표준 API만 사용했다.

### Tier 5 — 보안·진단·수명주기

- helper panic은 `SerializationErrorKind`만 출력하므로 custom error의
  Display/source가 raw payload를 포함해도 helper가 재출력하지 않는다.
- mismatch/malformed action은 payload-free typed error contract에 의존하며,
  helper가 raw bytes를 로깅하거나 cache를 자동 evict/rebuild하지 않는다.
- `test-support`는 test-only opt-in이고 production default에 포함되지 않는다.

### Tier 6 — 테스트·CI·운영 준비

Fresh evidence:

```text
cargo test -p bluetape-rs-serialization --no-default-features --features 'postcard,test-support' --test test_support --locked  # 3 passed
cargo test -p bluetape-rs --no-default-features --features 'serialization-postcard,serialization-test-support' --test serialization_test_support --locked  # 1 passed
cargo test -p bluetape-rs-serialization --no-default-features --locked  # contract tests and doctests passed
cargo test -p bluetape-rs --no-default-features --locked  # feature-off tests/doctest passed
cargo test --workspace --all-features --locked  # workspace tests and doctests passed
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings  # passed
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps --locked  # passed
cargo fmt --all --check  # passed
git diff --check  # passed
```

### Tier 7 — 문서·유지보수성

- `crates/serialization/src/test_support.rs`의 모든 public helper에 Korean
  Rustdoc과 examples/경계 설명을 추가했다.
- `crates/serialization/README.md`와 `README.ko.md`에 direct crate feature,
  root facade feature 조합, plain `serde` DTO 예제, malformed/empty/missing
  payload 의미, cache boundary 비목표를 기록했다.
- root `README.md`/`README.ko.md`, WIP/roadmap, release/publish 문서는 #113과
  #114 범위에 남겼다.

## Findings와 처분

| 우선순위 | finding | 처분 |
|---|---|---|
| P0/P1 | 없음 | 추가 수정 없이 통과 |
| P2 | native `code-reviewer`/`verifier`/`architect`/보안 lane host 부재 | 오류 원문을 보존하고 inline fallback으로 검토; 독립 attestation으로 주장하지 않음 |

## 최종 판정과 DoD

Inline Step 6-R verdict: **PASS; P0=0, P1=0, P2=1(process provenance only)**.

- [x] issue-scoped worktree와 Type B boundary 유지
- [x] RED unresolved-import 증거 후 GREEN helper 구현
- [x] direct/root feature opt-in 및 default-off 확인
- [x] round-trip/failure/cache-boundary 테스트 추가
- [x] Rustdoc와 README 양 언어 갱신
- [x] fmt, diff-check, targeted, feature-off, workspace, clippy, Rustdoc 검증
- [x] native lane 실패 원문과 inline fallback 한계 기록
- [ ] PR 생성/CI exact-head 검토/merge approval — 사용자 권한과 다음 delivery gate 대기

이 문서는 구현 완료를 기록하지만 PR/merge-ready 또는 canonical `develop`
통합을 주장하지 않는다.
