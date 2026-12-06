# 이슈 #113 serialization 문서 정합성 Step 6-R 검토

날짜: 2026-12-06 KST  
이슈: [#113 binary serialization 문서·README parity·facade example 갱신](https://github.com/bluetape4k/bluetape-rs/issues/113)  
마일스톤: `0.5.0`  
워크트리: `.worktrees/docs-serialization-docs-parity-113`  
브랜치: `docs/serialization-docs-parity-113`  
기준 `develop`: `a64225b5a44c2923f649ca60c83cae185b74a7d1`

## 검토 범위와 변경 경계

이 변경은 Issue #113의 문서·Rustdoc 정합성만 다룬다. 다음 여섯 경로만
수정했으며, serialization production behavior, dependency graph, public
runtime API implementation은 변경하지 않았다.

- `README.md`, `README.ko.md`
- `WIP.md`
- `src/lib.rs` root facade Rustdoc
- `crates/serialization/README.md`, `crates/serialization/README.ko.md`

문서는 `0.5.0` binary-first/cache-oriented 방향을 Postcard로 고정하고,
focused crate feature와 root facade feature의 대응, test-support의 additive
경계, trust profile, cache miss/namespace/resource-limit 주의사항, 후속
format과 인프라 범위를 같은 의미로 설명한다. `0.5.0`은 아직 publish 또는
stable promotion되지 않았다는 상태도 명시한다.

## 검토 방식과 증거 경계

leader가 현재 diff, Cargo feature metadata, live GitHub 이슈 범위와 fresh
검증 결과를 직접 대조해 아래 7-Tier를 수행했다. native 독립 verifier lane도
시도했지만 repository inspection 전에 다음 host 오류로 종료됐다.

```text
failed to spawn code-mode host /opt/homebrew/Caskroom/codex/0.173.0/bin/codex-code-mode-host: host executable was not found
```

따라서 이 문서의 verdict는 **leader-side inline fallback review**이며 독립
reviewer attestation이 아니다. 이 provenance gap을 독립 PASS 또는 merge-ready
승인으로 재명명하지 않는다.

## 7-Tier 결과

| Tier | 검토 관점 | 근거 | P0 | P1 | P2 | 판정 |
|---|---|---|---:|---:|---:|---|
| 1 | 요구사항·추적성 | live #113/#107/#114/#118 범위와 six-path 문서 변경 대조 | 0 | 0 | 0 | PASS |
| 2 | API·feature 경계 | Cargo feature와 root/focused mapping, test-support additive 경계 | 0 | 0 | 0 | PASS |
| 3 | 예제·정확성 | `src/lib.rs:25-37` facade example 및 README dependency/example caveat | 0 | 0 | 0 | PASS |
| 4 | 테스트·CI·toolchain | fmt, workspace test, clippy, Rustdoc, diff-check, feature parity | 0 | 0 | 0 | PASS |
| 5 | 보안·수명주기 | trust profile, untrusted resource policy, cache miss/namespace, 16 MiB 한계 | 0 | 0 | 0 | PASS |
| 6 | 호환성·release 경계 | default-off 유지, no dependency/API behavior change, `0.5.0` 미게시 상태 | 0 | 0 | 0 | PASS |
| 7 | 문서·언어·유지보수성 | English/Korean parity, WIP/roadmap, Korean terminology audit | 0 | 0 | 0 | PASS |
| **통합** | **Step 6-R inline verdict** | **현재 diff와 fresh command evidence** | **0** | **0** | **1** | **PASS; independent unavailable** |

## Tier별 확인

### Tier 1 — 요구사항·추적성

- Issue #113은 `OPEN`, assignee `debop`, milestone `0.5.0`이며 README,
  Rustdoc, crate README, WIP parity를 요구한다.
- Epic #107의 후속 범위와 #114 release readiness를 확인해 이번 변경을
  stable promotion이나 publish로 확장하지 않았다.
- #118은 `0.5.0` 선택 adapter의 baseline/report 형식으로 기록하고,
  cross-repository 비교와 tuning은 `0.5.5`로 분리했다.

### Tier 2 — API·feature 경계

- `Cargo.toml`의 root feature `serialization`,
  `serialization-postcard`, `serialization-test-support`와 focused feature
  `postcard`, `test-support`를 문서 표에 그대로 반영했다.
- `serialization-test-support`는 assertion만 추가하고 binary format이나
  cache policy를 선택하지 않는다고 명시했다 (`README.md:72-82`,
  `crates/serialization/README.md:27-38`).
- 새 dependency, feature alias, production implementation 변경은 없다.

### Tier 3 — 예제·정확성

- root facade Rustdoc의 `PostcardSerializer::<u32>::new_default()` 예제는
  `serialization-postcard` cfg 뒤에 있고 workspace doctest로 compile된다
  (`src/lib.rs:25-37`).
- README dependency snippet은 illustrative로 표시하고, 실제 compile-checked
  근거를 root Rustdoc과 doctest 명령으로 분리했다 (`README.md:166-178`).
- Postcard의 non-self-describing 특성, caller-owned `postcard-v1` namespace,
  metadata/trailing-byte 실패의 cache miss 처리를 문서 간 동일하게 맞췄다.

### Tier 4 — 테스트·CI·toolchain

Fresh evidence:

```text
cargo fmt --all --check                                  # PASS
git diff --check                                          # PASS
cargo test --workspace --all-features --locked           # PASS
cargo test --doc -p bluetape-rs --locked                 # PASS
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps  # PASS
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings  # PASS
feature/reference parity script                           # PASS
```

Feature parity 검사는 Cargo metadata의 root/focused feature와 여섯 문서의
feature 및 deferred-scope token을 비교했다. 실패한 command나 재시도 green을
성공 근거로 섞지 않았다.

### Tier 5 — 보안·수명주기

- 기본 trust profile은 `StaticallyTyped`이고 내부 payload에만
  `TrustedInternal`을 사용할 수 있으며, untrusted input에는 caller의 outer
  resource policy가 필요하다고 기록했다 (`src/lib.rs:15-23`).
- `UnsafeLegacyCompatibility`와 `AllowListedTypes`를 typed adapter가
  허용하지 않는다는 사실을 유지했다.
- 16 MiB는 최종 `postcard::to_allocvec` 결과에만 적용되고 intermediate
  allocation, CPU, decoded allocation, nesting depth를 제한하지 않는다고
  명시했다. cache eviction/rebuild와 schema migration은 caller 경계다.

### Tier 6 — 호환성·release 경계

- root default feature와 focused crate feature contract를 바꾸지 않았다.
- JSON, Protobuf, Avro, Fory, cross-language compatibility, automatic
  detection, dynamic registry, fallback은 이번 milestone 비목표다.
- Testcontainers, SQL/SQLx, resilience, cache coordination은 later milestone로
  분리했고, `0.5.0`은 아직 publish되지 않았다고 README/WIP에 명시했다.

### Tier 7 — 문서·언어·유지보수성

- `README.md`와 `README.ko.md`, focused crate 두 README, WIP, root Rustdoc이
  같은 feature 이름과 deferred scope를 설명한다.
- 한국어 reader-facing prose와 Rustdoc을 유지하고, code/commands/API names는
  원문 token을 보존했다.
- Korean terminology audit 결과는 다음과 같다.

```text
node /Users/debop/.codex/skills/bluetape-writer/scripts/audit-korean-terms.mjs README.ko.md WIP.md crates/serialization/README.ko.md src/lib.rs
Terminology audit passed: 4 file(s), series=clinic-appointment, findings=0.
```

## Findings와 처분

| 우선순위 | finding | 처분 |
|---|---|---|
| P0/P1 | 없음 | 수정 없이 통과 |
| P2 | native verifier host 부재로 독립 provenance 미확보 | 오류 원문을 보존하고 leader-side inline fallback으로 검토; 독립 attestation으로 주장하지 않음 |

## 최종 판정과 DoD

Inline Step 6-R verdict: **PASS; P0=0, P1=0, P2=1(process provenance only)**.

- [x] issue-scoped worktree와 Type E documentation/maintenance boundary 유지
- [x] root/focused feature flag와 binary-first Postcard 범위 문서화
- [x] facade Rustdoc example과 README illustrative-example caveat 정합성 확보
- [x] English/Korean README, WIP, crate README parity 확보
- [x] trust, cache miss, namespace, resource-limit, migration caveat 문서화
- [x] fmt, diff-check, workspace test, clippy, Rustdoc, feature parity 검증
- [x] Korean terminology audit findings=0
- [x] self-audit 및 workflow contract validation PASS
- [x] native lane 실패 원문과 inline fallback 한계 기록
- [ ] PR 생성, Step 7-R, exact-head CI/merge 검토 — 별도 delivery 승인 대기

이 문서는 구현과 local Step 6-R 완료를 기록하지만 PR 생성, CI exact-head
검토, `develop` 병합 또는 stable release readiness를 주장하지 않는다.
