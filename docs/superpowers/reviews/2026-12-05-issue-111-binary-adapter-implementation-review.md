# 이슈 #111 Postcard binary adapter 구현 Step 6-R 검토

날짜: 2026-12-05 KST
이슈: [#111 첫 binary serialization adapter 선택 및 추가](https://github.com/bluetape4k/bluetape-rs/issues/111)
마일스톤: `0.5.0`
워크트리: `.worktrees/feat-serialization-adapter-111`
브랜치: `feat/serialization-adapter-111`
기준 브랜치: `develop` (`93e456e`)
검토 범위: 승인된 설계·계획과 구현/테스트/문서 diff

## 검토 방식과 증거 경계

이번 Step 6-R은 승인된 설계와 계획을 기준으로 현재 구현을 exact head에서
검토했다. `PostcardSerializer<T>`의 source, 실패 경로, API/feature 경계,
의존성, 테스트, CI/toolchain, 문서, cache lifecycle을 일곱 tier로 나누고
주 세션에서 통합했다.

독립 native review lane은 먼저 시도했다. `code-reviewer`, `verifier`,
`critic`(보안) lane과 각 retry가 모두 다음 로컬 host 오류로 셸 실행 전에
종료됐다.

```text
failed to spawn code-mode host /opt/homebrew/Caskroom/codex/0.173.0/bin/codex-code-mode-host: host executable was not found
```

`omx native-runtime hydrate`는 `/Users/debop/.cache/oh-my-codex/native/0.22.29/darwin-arm64/omx-runtime/omx-runtime`을 복구했지만, 누락된 code-mode host를 만들지 못했다. 따라서 아래 판정은 **inline fallback review**이며 독립 reviewer attestation이 아니다. 실패한 native lane의 원문 상태는 유지하고, host 복구 전에는 독립 PASS로 재명명하지 않는다.

## 7-Tier 결과

| Tier | 검토 관점 | 근거 | P0 | P1 | P2 | 판정 |
|---|---|---|---:|---:|---:|---|
| 1 | 요구사항·근거 추적성 | live #111, 승인 설계/계획, #118 live 상태, 구현 diff | 0 | 0 | 0 | PASS |
| 2 | API·아키텍처 경계 | `PostcardSerializer<T>`, direct/root feature, config accessor, typed trait bound | 0 | 0 | 0 | PASS |
| 3 | 정확성·경계 동작 | metadata 선검증, `take_from_bytes`, remainder 거부, empty/malformed 계약 | 0 | 0 | 0 | PASS |
| 4 | 호환성·의존성·ABI | Rust 2024/MSRV 1.85, `postcard ~1.1.3` lock, `alloc` only, default-off | 0 | 0 | 0 | PASS |
| 5 | 보안·신뢰·수명주기 | redacted adapter source, trust profile, size caveat, namespace/rollback | 0 | 0 | 0 | PASS |
| 6 | 테스트·CI·운영 준비 | targeted/workspace test, clippy, docs, negative feature probe, CI flag read-back | 0 | 0 | 1 | PASS |
| 7 | 문서·이력·유지보수성 | Rustdoc compile-fail, README 양 언어, WIP 기준 시점, Lore commits | 0 | 0 | 0 | PASS |
| **통합** | **inline fallback verdict** | **현재 구현과 fresh verification evidence** | **0** | **0** | **1** | **PASS** |

## Tier별 확인

### Tier 1 — 요구사항·근거 추적성

- `gh issue view 111 --repo bluetape4k/bluetape-rs --json state,title,url,milestone,labels,assignees,comments`에서 issue가 `OPEN`, assignee `debop`, milestone `0.5.0`임을 재확인했다.
- `docs/superpowers/specs/2026-12-05-binary-serialization-adapter-design.md`와 승인된 계획 `docs/superpowers/plans/2026-12-05-binary-serialization-adapter-plan.md`의 format/adapter ID, trust 집합, version `1`, metadata-first decode, feature 경계를 구현과 대조했다.
- `gh issue view 118 --repo bluetape4k/bluetape-rs --json state,title,url,body,comments`는 benchmark harness가 `OPEN`이고 현재 변경으로 성능 우위를 주장하지 않도록 하는 비목표를 확인했다.

### Tier 2 — API·아키텍처 경계

- `crates/serialization/src/postcard.rs:82-163`의 `PostcardSerializer<T>`는 `PhantomData<fn() -> T>`로 타입을 compile-time에 고정하고 constructor에는 `Serialize`/`DeserializeOwned` bound를 두지 않는다.
- `crates/serialization/src/lib.rs:31-32`의 `#[cfg(feature = "postcard")] pub use postcard::PostcardSerializer;`와 root `Cargo.toml:73-74`의 `serialization-postcard`가 direct/root 공개 경로를 분리한다.
- `crates/serialization/src/config.rs:178-182`의 `adapter_id()`는 registry나 dynamic dispatch를 추가하지 않는 read-only accessor다.

### Tier 3 — 정확성·경계 동작

- Encode 순서는 `postcard::to_allocvec` → `metadata_for_size` → `SerializedPayload::new`다(`postcard.rs:165-179`).
- Decode는 `expected_metadata().validate`를 먼저 호출하고 `postcard::take_from_bytes`의 remainder를 검사한다(`postcard.rs:182-207`).
- `crates/serialization/tests/postcard.rs:197-235`는 truncated/bad-varint/UTF-8/enum/option, trailing bytes, unit-like empty와 ordinary empty를 검증한다.
- `crates/serialization/tests/postcard.rs:237-321`은 format/version/size metadata가 adapter decode보다 먼저 실패하는지 검증한다.

### Tier 4 — 호환성·의존성·ABI

- workspace dependency는 `Cargo.toml:43-45`의 `postcard = { version = "~1.1.3", default-features = false }`이고 lock은 `postcard v1.1.3`을 선택했다.
- `crates/serialization/Cargo.toml:17-24`는 crate default `[]`, `postcard = ["dep:postcard"]`, dependency `features = ["alloc"]`을 유지한다. feature tree에서 `heapless-cas`가 활성화되지 않았다.
- `cargo check -p bluetape-rs-serialization --no-default-features --locked` 및 feature-off negative probe는 direct crate surface가 기본 빌드에 Postcard를 끌어오지 않음을 증명했다.
- root `default = ["core"]`는 변경하지 않았고, `cargo tree -e features -p bluetape-rs --no-default-features --locked` 출력에는 `postcard`가 없었다.

### Tier 5 — 보안·신뢰·수명주기

- Encode adapter error는 private zero-sized `PostcardAdapterFailure`를 통해 redacted `AdapterFailure`로 변환하며 raw Postcard source를 노출하지 않는다(`postcard.rs:169-176`, test `postcard.rs:344-367`).
- Decode는 payload bytes를 error에 넣지 않고 malformed/trailing을 typed `MalformedInput`으로 반환한다.
- `TrustedInternal`과 `StaticallyTyped`만 허용하고 `AllowListedTypes`와 `UnsafeLegacyCompatibility`를 거부한다(`postcard.rs:143-151`, tests `postcard.rs:78-143,383-406`).
- 16 MiB는 최종 `to_allocvec` 결과 크기 검사일 뿐 intermediate allocation, custom `Serialize` CPU/메모리, decoded allocation, nesting depth의 hard bound가 아님을 Rustdoc/README에 명시했다.
- `postcard-v1` namespace, mixed-version isolation, rollback/no fallback, cache miss 시 evict/rebuild/alert caller action을 Rustdoc/README/WIP에 기록했다.

### Tier 6 — 테스트·CI·운영 준비

Fresh evidence:

```text
cargo test -p bluetape-rs-serialization --no-default-features --features postcard --test postcard --locked  # 18 passed
cargo test -p bluetape-rs-serialization --no-default-features --test contracts --locked                 # 15 passed
cargo test -p bluetape-rs-serialization --all-features --doc --locked                                   # 9 + 2 doctests passed
cargo test -p bluetape-rs --no-default-features --features serialization-postcard --test serialization_postcard --locked # 1 passed
cargo test --workspace --all-features --locked                                                           # workspace passed
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings                             # passed
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps --locked                       # passed
cargo fmt --all --check; git diff --check                                                            # passed
```

`RUSTFLAGS='--cfg bluetape_feature_off_probe' cargo check -p bluetape-rs-serialization --no-default-features --test feature_off --locked`는 `rc=101`이고 `unresolved import ... PostcardSerializer`를 출력했다. 이는 feature-off surface가 닫혀 있다는 의도된 negative proof다.

CI read-back에서 `.github/workflows/ci.yml`와 `.github/workflows/nightly-tests.yml`의 check/test/clippy/coverage는 `--all-features`를 사용하고 docs job은 `--all-features`를 사용하지 않는 것으로 확인했다. 로컬 all-features test/clippy/doc를 모두 실행했으며 workflow YAML은 변경하지 않았다. `cargo-llvm-cov`는 설치되지 않아 coverage는 실행하지 못했다(P2, 비차단 환경 gap).

### Tier 7 — 문서·이력·유지보수성

- `crates/serialization/src/postcard.rs`에 feature, success example, `# Errors`, compile-fail typed boundary, namespace/rollback/no fallback, trust/resource caveat, caller cache miss action을 기록했다.
- `README.md`, `README.ko.md`, `crates/serialization/README.md`, `crates/serialization/README.ko.md`, `WIP.md`의 feature/운영 범위를 동기화했고 WIP 기준 시점은 `2026-12-05 KST`다.
- `cargo test -p bluetape-rs-serialization --doc --features postcard --locked`, root docs, workspace Rustdoc warnings-denied가 통과했다.
- 구현 커밋은 Lore trailers를 사용하고, `git diff 93e456e..HEAD`에 승인 계획/설계와 무관한 workflow 또는 CI 변경이 없다.

## 초기 finding과 처분

| 우선순위 | finding | 처분 |
|---|---|---|
| P0/P1 | 없음 | 추가 수정 불필요 |
| P2 | `cargo-llvm-cov` 미설치 | coverage 실행 gap으로 기록; CI에서는 workflow가 별도로 실행하며 현재 adapter correctness gate를 막지 않음 |
| P2 | native `code-reviewer`/`verifier`/보안 lane host 부재 | 실패 원문과 retry 결과를 보존하고 inline fallback으로 재검토; 독립 attestation으로 재명명하지 않음 |

## SPW-01..05 및 한국어 자연성

- **SPW-01:** artifact는 구현 review이며 대상 독자는 Rust maintainer와 adapter 호출자다. 근거는 issue #111/#118, 승인 spec/plan, 현재 source/test/docs, fresh command output이다. unsupported benchmark superiority와 independent attestation은 명시적으로 제외했다.
- **SPW-02:** scope, 7-tier evidence, finding severity/disposition, gaps, fallback provenance, verdict와 DoD를 포함했다.
- **SPW-03:** Korean technical register를 사용하고 API/feature/command/URL/exact error는 원문을 보존했다. `KO-01..KO-07`을 적용하고 terminology audit 결과를 기록한다.
- **SPW-04:** source line, test name, command, live issue, CI flag와 각 finding을 연결했다.
- **SPW-05:** 저장 후 headings/table/code fence와 exact evidence를 read-back하고, 다음 receipt check-result에 artifact path와 verdict를 연결한다.

## 최종 판정

Inline verdict: PASS; P0=0, P1=0.

Step 6-R의 주 세션 inline fallback review는 통과했다. 독립 native reviewer
attestation은 code-mode host 부재로 제공되지 않았으며, 이는 별도 provenance
제한으로 남긴다. PR/merge-ready claim과 merge approval은 아직 수행하지 않았다.
Step 7-R은 PR 생성 후 fresh exact-head CI, review/thread, mergeability를 다시
읽어 이 문서 하단에 기록한다.

## Exact-head refresh

PR branch를 publish하기 전 `git diff --check origin/develop...HEAD`에서 이 문서의
Markdown trailing whitespace를 발견했다. 해당 whitespace만 제거했으며 Rust source,
API, feature, dependency, test 계약은 변경하지 않았다. 수정 후 targeted/workspace
test, clippy, Rustdoc warnings-denied, `cargo fmt --all --check`,
`git diff --check origin/develop...HEAD`, terminology audit를 새 exact head에서
재실행한다. 이 refresh 이후에도 위 inline verdict와 native host blocker provenance를
유지하며, 독립 reviewer attestation으로 재명명하지 않는다.

## Post-PR CI repair

PR #135의 exact head `50c1452aea2b05416cb72c7a46421bd859b58ca2`에서 GitHub Actions
CI run `47527962227`의 `Clippy` job이 Rust `1.85.0`에서
`crates/serialization/tests/postcard.rs:229`의 `clippy::unit_cmp`를 보고했다.
unit 값에 대한 `assert_eq!`는 항상 성공하므로 decode 성공과 `()` 타입을 직접
확인하는 `let _: () = ...`로 한 줄만 바꿨다. production API, serialization
계약, payload 경계는 변경하지 않았다.

수정 후 fresh evidence:

```text
cargo test -p bluetape-rs-serialization --no-default-features --features postcard --test postcard --locked  # 18 passed
cargo clippy -p bluetape-rs-serialization --test postcard --all-features --locked -- -D warnings        # passed
cargo test --workspace --all-features --locked                                                           # workspace passed
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings                             # passed
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps --locked                       # passed
cargo fmt --all --check; git diff --check origin/develop...HEAD                                          # passed
```

이 repair는 CI가 지적한 test-only lint 계약만 해결하는 최소 변경이며, 새
commit/push 후 exact-head CI를 다시 확인해야 한다. 기존 inline fallback
verdict는 `P0=0 P1=0`으로 유지하고, native reviewer host 부재를 독립
attestation으로 주장하지 않는다.

## Step 7-R Post-PR exact-head review

PR #135의 repair head `39e525802a62d81d805484514f044029e72cc0cc`에서
`gh pr checks 135 --repo bluetape4k/bluetape-rs`를 재확인했고 CI run
`47528606978`의 `Format`, `Check`, `Test`, `Coverage`, `Clippy`, `Rustdoc`가
모두 `pass`였다. `gh pr view --json mergeable,mergeStateStatus`는
`MERGEABLE`/`CLEAN`을 반환했다.

같은 exact head에서 `reviews`와 `comments`를 다시 읽었으며 unresolved thread나
P0/P1 review blocker는 없었다. 추가 maintainer가 없는 `debop` 단일 개발자
lane이므로 live human-review sub-item은 `N/A (single-developer lane)`로
기록한다. 이 N/A는 exact-head CI, inline code review, review/thread read-back을
대체하지 않는다.

PR diff와 `git diff --check origin/develop...HEAD`를 다시 읽은 결과,
post-PR source/test 변경은 Rust 1.85 Clippy의 `unit_cmp`를 피하는
`let _: () = ...` 한 줄뿐이며 serialization behavior/API/feature/dependency
경계를 바꾸지 않는다. review artifact에 이 evidence를 추가하는 현재 commit도
문서-only 변경이다.

Post-PR inline fallback verdict: PASS; `P0=0 P1=0`.
P2는 `cargo-llvm-cov` 로컬 미설치와 native reviewer host 부재로 유지하며,
전자는 CI coverage PASS로 보완되고 후자는 독립 attestation이 아닌 fallback
provenance로 남긴다. CG-15 merge-ready 보고, CG-16 fresh merge approval,
CG-17 이후 closeout은 아직 수행하지 않았다.
