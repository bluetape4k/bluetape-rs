# Avro schema-first adapter 구현 계획

> 이 계획은 `docs/superpowers/specs/2026-12-13-avro-serialization-adapter-design.md`의
> 승인된 설계를 구현·검증·배포하기 위한 실행 기록이다.

## 기준선과 권한

| 항목 | 값 |
| --- | --- |
| issue | #117 `schema-first Avro serializer/deserializer adapter 추가` |
| milestone | `0.5.3` |
| repository | `bluetape4k/bluetape-rs` |
| base | `origin/develop` at `c6ae5fdb8840f5d767507a04aa941294883ff6dc` |
| worktree | `.worktrees/feat-issue-117-avro-adapter` |
| branch | `feat/issue-117-avro-adapter` |
| backend | `apache-avro = 0.21.0`, default features off |
| release assumption | cumulative workspace `0.5.3` (Protobuf + Avro) |

모든 public GitHub/reader-facing 문서는 한국어로 작성하고 code, command, API,
identifier, URL, version token은 그대로 보존한다. #119–#123은 이슈를 새로
만들거나 수정하지 않고 0.5.5 deferred evidence만 남긴다.

## Task 1: dependency와 feature graph

- [x] workspace `apache-avro = { version = "0.21.0", default-features = false }`
      추가 및 lockfile 고정
- [x] focused crate `avro` optional edge 추가
- [x] root facade `serialization-avro` additive feature 추가
- [x] `lib.rs` re-export와 feature-off compile probe 추가
- [x] `cargo tree -e features --locked`로 default-off/opt-in graph 확인

## Task 2: shared contract와 adapter

- [x] `AvroCodec::{Null,Deflate}`와 canonical metadata 정의
- [x] `AvroSerializer<Writer, Reader = Writer>` 저장 상태 및 constructors 구현
- [x] `Writer::with_codec`/`Reader::with_schema` OCF encode/decode 연결
- [x] writer schema equality와 `SchemaCompatibility::can_read` 검증
- [x] `Serializer`/`Deserializer` 구현 및 기존 metadata/error contract 재사용
- [x] backend source를 redacted/payload-free 오류로 매핑

## Task 3: focused tests와 Rustdoc

- [x] representative record round-trip 및 direct/focused API test
- [x] v1→v2 default field, v2→v1 extra field discard fixture
- [x] incompatible reader schema, writer schema mismatch, corrupted/truncated,
      empty/multiple datum, wrong metadata, size limit test
- [x] Null/Deflate codec interaction test
- [x] feature-off compile surface, root facade smoke, incompatible target compile
      probe
- [x] `cargo test -p bluetape-rs-serialization --features avro --locked`
      및 `cargo doc` Rustdoc examples

## Task 4: benchmark와 문서

- [x] serialization benchmark `avro` feature와 six-fixture mapping 추가
- [x] `docs/benchmark/serialization-0.5.3-rust.csv`, `.md`, raw artifact 생성
- [x] encoded size/time/schema setup cost/codec/manifest checksum 기록
- [x] README/README.ko.md, focused README 양언어, root Rustdoc, WIP,
      CHANGELOG에 feature·namespace·비목표·rollout 반영
- [x] #119–#123 comparison은 0.5.5 deferred/N/A로 명시
- [x] `git diff --check`, terminology audit, README example check

## Task 5: local review와 PR

- [x] `cargo fmt --all --check`
- [x] focused tests, workspace tests, clippy, rustdoc, benchmark smoke
- [x] Step 6-R local/native 7-Tier review; native host 차단 receipt를 보존하고
      main-session inline fallback report를 작성
- [x] code-reviewer/verifier native lane은 BLOCKED로 기록하고 inline verdict에서
      P0=0/P1=0을 fresh evidence로 고정
- [ ] Korean PR body에 `## DoD Status`와 receipt/evidence를 포함해 develop PR 생성
- [ ] PR exact head, CI, reviews, threads, mergeability를 재검증하고 Step 7-R
      실행
- [ ] fresh merge approval 후 `--match-head-commit`으로 develop 병합

## Task 6: issue/milestone closeout

- [ ] merge commit과 canonical `develop` parity를 read-back
- [ ] #117을 구현 PR로 close하고 milestone open issue가 0인지 확인
- [ ] receipt worktree/branch는 merged·clean·receipt 필요 여부를 판정한 뒤
      CG-17B 정책에 따라 보존 또는 정리
- [ ] CG-18 lesson/GNO 상태를 canonical checkout에서 기록

## Task 7: cumulative 0.5.3 release

- [ ] release-prep branch를 최신 `develop`에서 생성
- [ ] 모든 publish 대상 package/path dependency version을 `0.5.3`으로 정렬
- [ ] CHANGELOG, README, WIP, release readiness와 package inventory 갱신
- [ ] `cargo fmt --all --check`, `git diff --check`, workspace all-features
      test/clippy/doc, metadata, `cargo publish --workspace --dry-run --locked`
- [ ] release-prep PR → develop 병합 후 promotion PR → main exact-head 검증
- [ ] fresh irreversible-action hold 뒤 main exact head에 signed annotated
      tag `v0.5.3` 생성
- [ ] GitHub Release `v0.5.3` 생성 및 live read-back
- [ ] `cargo publish --workspace --locked` 실행, 각 crate metadata/version
      검증, partial publication이면 즉시 기록
- [ ] local develop/main sync, merged task state cleanup, final release evidence

## Stop conditions

- dependency MSRV/lockfile가 Rust `1.85`에서 재현되지 않으면 implementation을
  중지하고 pin을 재검토한다.
- any P0/P1, failed required check, stale exact head, unresolved review/thread,
  incompatible schema contract가 있으면 다음 gate로 진행하지 않는다.
- crates.io publication은 되돌릴 수 없으므로 dry-run·promotion·signed tag와
  exact version read-back 없이 실행하지 않는다.

## SPW writer DoD

| 항목 | 결과 | 근거 |
|---|---|---|
| SPW-01 audience·purpose·evidence | PASS | 구현자와 release maintainer를 독자로 지정하고 승인 설계·live issue·worktree·검증 명령을 source ledger로 고정 |
| SPW-02 plan contract | PASS | dependency order, exact files/actions, expected evidence, tests, rerun/rollback points, approval gates를 분리 |
| SPW-03 Korean technical register | PASS | KO-01~KO-07 naturalness/terminology pass, API·명령·식별자·버전 토큰 보존 |
| SPW-04 traceability | PASS | 설계 acceptance → Task 1–7 체크박스와 release stop condition을 연결 |
| SPW-05 read-back | PASS | 최종 Markdown의 순서, 체크박스, stop conditions, release side-effect 경계를 다시 읽음 |
