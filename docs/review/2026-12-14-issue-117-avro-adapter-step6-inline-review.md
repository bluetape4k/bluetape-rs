# 이슈 #117 Avro adapter Step 6-R 인라인 7-Tier 검토

날짜: 2026-12-14 KST
이슈: [#117 schema-first Avro serializer/deserializer adapter 추가](https://github.com/bluetape4k/bluetape-rs/issues/117)
마일스톤: `0.5.3`
워크트리: `.worktrees/feat-issue-117-avro-adapter`
브랜치: `feat/issue-117-avro-adapter`
검토 기준: `origin/develop` (`c6ae5fdb8840f5d767507a04aa941294883ff6dc`)
검토 구현 HEAD: `91ce3033680a08b7a78193b556fd59a19d06b400`
검토 대상: 현재 worktree의 Issue #117 구현·테스트·문서·benchmark 변경 전체

## 검토 범위와 근거

이번 변경은 `bluetape-rs-serialization`의 additive `avro` feature와 root
facade의 `serialization-avro` feature를 추가한다. `AvroSerializer<Writer,
Reader>`는 caller가 writer/reader schema를 공급하고, Avro Object Container File
header의 writer schema와 Apache Avro schema resolution을 사용한다. registry,
dynamic type discovery, automatic fallback, Protobuf/Fory transport는 범위 밖이다.

검토 원본은 다음과 같다.

- live Issue #117의 목표·비목표·완료 조건
- `docs/superpowers/specs/2026-12-13-avro-serialization-adapter-design.md`
- `docs/superpowers/plans/2026-12-13-avro-serialization-adapter-plan.md`
- `crates/serialization/src/avro.rs`, `crates/serialization/tests/avro.rs`,
  `tests/serialization_avro.rs`
- benchmark harness와 `docs/benchmark/serialization-0.5.3-rust.{csv,md}` 및 raw
  artifact
- root/crate README, Rustdoc, `CHANGELOG.md`, `WIP.md`

native `code-reviewer`와 verifier lane은 bounded dispatch·probe·interrupt를
시도했지만 다음 host 오류로 repository inspection 전에 종료됐다.

```text
failed to spawn code-mode host
/opt/homebrew/Caskroom/codex/0.177.3/bin/codex-code-mode-host:
host executable was not found
```

receipt에는 `lane-create`, `lane-start`, `stall-record`, `probe-sent`,
`interrupt-result`, `lane-block` 순서를 보존했다. 따라서 아래 판정은
**main-session inline fallback review**이며 독립 reviewer attestation이 아니다.

## 7-Tier 결과

| Tier | 검토 관점 | 확인한 근거 | P0 | P1 | P2 | 판정 |
|---|---|---|---:|---:|---:|---|
| 1 | 요구사항·추적성 | live #117, schema-bound API, round-trip/mismatch/corruption/evolution, codec와 benchmark 조건 | 0 | 0 | 0 | PASS |
| 2 | API·아키텍처 경계 | `AvroSerializer<Writer, Reader>`, additive feature, caller-owned namespace/rollback, registry·fallback 부재 | 0 | 0 | 0 | PASS |
| 3 | 정확성·경계 동작 | OCF header, writer schema equality, one-datum contract, empty/multiple/truncated/malformed rejection, v1↔v2 resolution | 0 | 0 | 0 | PASS |
| 4 | 호환성·의존성 | default feature graph 불변, `apache-avro 0.21.0`, Rust 1.85 기준, feature-off probe, lockfile | 0 | 0 | 0 | PASS |
| 5 | 보안·진단·수명주기 | metadata-first validation, 16 MiB cap, payload-free/redacted backend errors, unsafe legacy profile rejection | 0 | 0 | 0 | PASS |
| 6 | 테스트·CI·성능 | focused/root/workspace tests, clippy, Rustdoc, fmt, diff-check, six-fixture Avro report와 setup cost 분리 | 0 | 0 | 1 | PASS (process provenance) |
| 7 | 문서·운영·유지보수성 | 영문/한국어 README parity, Rustdoc example, WIP/CHANGELOG, deferred #119–#123와 release gate 명시 | 0 | 0 | 0 | PASS |
| **통합** | **inline fallback verdict** | **현재 구현 diff와 fresh command evidence** | **0** | **0** | **1** | **PASS; independent unavailable** |

**Inline verdict: PASS; P0=0, P1=0.**

P2는 native review host 부재라는 프로세스 provenance만 기록한다. 구현 결함으로
승격하지 않으며, PR 이후 Step 7-R에도 같은 독립성 한계를 명시한다.

## Tier별 확인

### Tier 1 — 요구사항·추적성

- live 이슈는 `OPEN`, assignee `debop`, milestone `0.5.3`, `area:serialization`
  및 `area:benchmark`로 확인했다.
- schema-first writer/reader 공급, v1↔v2 evolution, mismatch/corrupted input,
  codec interaction과 Rustdoc·benchmark 완료 조건을 각각 구현·테스트·문서에
  연결했다.
- `apache-avro` 0.21.0은 workspace Rust 1.85와 호환되는 로컬 lockfile/API
  근거로 고정했다. 0.22/0.23은 더 높은 MSRV 때문에 선택하지 않았고,
  legacy `avro-rs`는 유지보수 경계가 맞지 않아 제외했다.

### Tier 2 — API·아키텍처 경계

- `avro` dependency와 public export는 feature 뒤에만 존재하며 default feature는
  변경하지 않았다.
- `with_schemas`가 schema compatibility를 construction 시점에 확인하고,
  `Reader::with_schema`를 통해 reader schema를 명시적으로 적용한다.
- cache namespace, migration, rollback, eviction/rebuild, outer resource budget은
  adapter가 소유하지 않는다.

### Tier 3 — 정확성·경계 동작

- Null/Deflate OCF round-trip을 검증했다.
- writer v1 → reader v2 default field, writer v2 → reader v1 field drop을
  검증했다.
- incompatible reader schema, unexpected writer schema, corrupted/truncated OCF,
  empty container, multiple datum을 모두 `MalformedInput` 또는 `InvalidConfig`로
  고정했다.
- `SerializedPayload::new`가 metadata size와 실제 bytes length를 일치시키고,
  metadata policy가 parser보다 먼저 format/content/version/trust/adapter/size를
  검증한다.

### Tier 4 — 호환성·의존성·ABI

- `cargo tree -e features --no-default-features`에는 `apache-avro`가 나타나지
  않고, `--features avro`에서만 `apache-avro v0.21.0`이 선택된다.
- `cargo check -p bluetape-rs-serialization --no-default-features --locked`와
  feature-on graph를 모두 확인했다.
- 기존 Postcard/JSON/Protobuf contracts와 workspace package version은 이번
  구현에서 변경하지 않았다. 누적 0.5.3 version 정렬은 release gate에서
  별도로 수행한다.

### Tier 5 — 보안·진단·수명주기

- Avro backend 오류는 shared `redacted_adapter_failure`를 사용한다. malformed
  경로에는 payload bytes/value/schema text를 넣지 않는다.
- decode 전에 metadata size cap을 검사하고, adapter는 parser allocation·decoded
  object size·CPU/time·recursion depth를 제한한다고 주장하지 않는다.
- migration-only `UnsafeLegacyCompatibility`는 construction에서 거부한다.

### Tier 6 — 테스트·CI·성능

Fresh evidence:

```text
cargo fmt --all -- --check                                      # passed
cargo test -p bluetape-rs-serialization --features avro --locked # 10 Avro + 15 contract + doctest/compile-fail passed
cargo test -p bluetape-rs --no-default-features --features serialization-avro --locked # root Avro smoke + 4 doctests passed
cargo test -p serialization-benchmark --no-default-features --features avro --locked # 6 tests passed
cargo test --workspace --all-features --locked                  # passed
cargo test --workspace --locked                                  # passed
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings # passed
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps --locked # passed
git diff --check                                               # passed
```

benchmark는 기존 `serialization-0.5.0-v1` six-fixture manifest를 재사용해
Avro `null` codec의 encode/decode 12행을 만들고 schema bytes/setup timing을
loop와 분리했다. 이 결과는 local observation이며 production ranking,
cross-language compatibility, allocation profile, schema correctness를
증명하지 않는다. `deflate`는 interaction test에만 포함했다.

### Tier 7 — 문서·운영·유지보수성

- root/crate README의 영문·한국어 feature mapping과 usage example을 같은
  contract로 맞췄다.
- `crates/serialization/src/avro.rs`와 root facade Rustdoc example이 실제
  feature-on doctest로 컴파일됐다.
- `CHANGELOG.md`, `WIP.md`, benchmark README에 0.5.3 scope, caller-owned
  policy, deferred #119–#123와 release gate를 기록했다.
- PR 생성, Step 7-R, merge, version promotion, signed tag, `cargo publish`,
  crates.io read-back은 이 검토의 후속 게이트이며 아직 완료로 주장하지 않는다.

## Findings와 처분

| 우선순위 | finding | 처분 |
|---|---|---|
| P0/P1 | 없음 | 추가 수정 없이 통과 |
| P2 | native code-mode host 부재로 독립 reviewer/verifier를 실행하지 못함 | receipt에 실제 BLOCKED provenance를 보존하고 main-session inline fallback으로 대체. 독립 PASS로 재명명하지 않음 |

## SPW writer DoD

| 항목 | 결과 | 근거 |
|---|---|---|
| SPW-01 audience·purpose·evidence | PASS | 유지보수자·reviewer를 독자로 지정하고 live #117, 설계/계획, 구현·테스트·artifact 경로를 source ledger로 고정 |
| SPW-02 review contract | PASS | 범위, 7-Tier 근거, severity/disposition, gaps, verdict와 후속 gate를 포함 |
| SPW-03 Korean technical register | PASS | KO-01~KO-07 naturalness/terminology pass, API·명령·식별자 보존 |
| SPW-04 traceability | PASS | issue 완료 조건 → 구현/테스트/문서/benchmark evidence를 연결하고 native blocker를 별도 provenance로 분리 |
| SPW-05 read-back | PASS | 최종 Markdown의 headings/table/code fences, 숫자, exact commands, uncertainty boundary를 다시 읽음 |

## 후속 게이트

- [ ] PR 생성 및 Korean `## DoD Status` 종료 섹션
- [ ] PR exact head·CI·reviews·threads·mergeability read-back
- [ ] Step 7-R post-PR 검토와 fresh P0/P1=0
- [ ] 사용자 merge approval 후 `develop` 병합
- [ ] 0.5.3 release checklist, version promotion, signed tag, GitHub Release,
  `cargo publish --workspace --locked`, crate metadata read-back

이 문서는 구현 diff의 Step 6-R 완료를 기록한다. PR/merge-ready 또는 배포 완료
상태를 의미하지 않는다.
