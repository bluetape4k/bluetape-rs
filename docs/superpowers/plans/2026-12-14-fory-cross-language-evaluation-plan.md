# Apache Fory cross-language 평가 구현 계획

> 이 계획은 승인된 [Issue #115 설계](../specs/2026-12-14-fory-cross-language-evaluation-design.md)를
> benchmark-only 평가 harness와 재현 가능한 다언어 evidence로 구현하기 위한
> 실행 순서다. `crates/serialization`과 root facade의 production contract는
> 변경하지 않는다.

## 기준선과 권한

| 항목 | 값 |
| --- | --- |
| issue | #115 `Apache Fory cross-language serialization adapter 평가` |
| milestone | `0.5.4` |
| repository | `bluetape4k/bluetape-rs` |
| base | `origin/develop` `c6347ccbfd34556aea8ad71225c635484dbbfd6c` |
| worktree | `.worktrees/feat-issue-115-fory-evaluation` |
| branch | `feat/issue-115-fory-evaluation` |
| approved design commit | `398c09e10cb896285e4aa86c0aed44394d73f23a` |
| evaluation dependency | `fory = 1.7.8`, benchmark package 전용 |
| production boundary | `crates/serialization`, root facade, default feature graph 불변 |
| release boundary | publish/merge/tag/release는 별도 승인 gate에서만 수행 |

모든 reader-facing 문서와 report는 한국어로 작성한다. code, command, API,
identifier, URL, version, compiler token은 원문을 보존한다.

## 목표와 고정 제약

- `benchmark/fory-evaluation`을 `publish = false` package로 추가한다.
- canonical source인 `docs/benchmark/serialization-fixtures.tsv`와
  `docs/benchmark/serialization-fixtures-manifest.csv`를 수정하거나
  `docs/benchmark/serialization-0.5.0-rust.csv`를 덮어쓰지 않는다.
- `native Rust`, `xlang object`, `Fory IDL subset`을 동일한 six-fixture와
  provenance 규칙으로 관측한다.
- xlang/IDL에서 Rust·Go·Kotlin·Java·Python의 same-language 및 directed
  cross-language matrix를 기록한다.
- schema evolution, reference behavior, malformed/truncated input, payload
  size, type identity, error redaction을 benchmark ranking과 분리한다.
- Fory API, IDL compiler, generated output, language runtime을 재현하지 못하면
  해당 mode를 `BLOCKED`로 기록하고 production adoption으로 진행하지 않는다.
- Fory를 default serializer, global registry, Protobuf/Avro replacement,
  implicit fallback, production `build.rs` dependency로 노출하지 않는다.

## 파일·책임 지도

| 영역 | 계획 파일 | 책임 |
| --- | --- | --- |
| workspace/package | `Cargo.toml`, `Cargo.lock`, `benchmark/fory-evaluation/Cargo.toml` | benchmark member, exact `fory 1.7.8`, `publish = false` |
| Rust runner | `benchmark/fory-evaluation/src/{lib.rs,main.rs,error.rs,fixtures.rs,modes.rs,runner.rs,provenance.rs,output.rs}` | typed fixture, three mode, error boundary, measurement, artifact rendering |
| Rust tests | `benchmark/fory-evaluation/tests/{modes,negative,matrix,provenance}.rs` | round-trip, trust, evolution, provenance, no-panic contract |
| IDL/계약 | `benchmark/fory-evaluation/schema/{fory-fixtures.fdl,registry.toml,evolution-v1-v2.tsv,malformed-vectors.tsv,reference-vectors.tsv,security-probes.tsv}` | checked-in subset source, logical-name/namespace allowlist, evolution·malformed·reference·sandbox probe 계약 |
| 공급망 manifest | `benchmark/fory-evaluation/provenance/{expected-sources.json,expected-sources.sha256}` | IDL compiler·언어 package의 expected SHA-256/signature/source revision |
| 언어 runner | `benchmark/fory-evaluation/runners/{go,kotlin,java,python}/` | lockfile/toolchain command, payload file exchange, generated model smoke |
| baseline timing | `benchmark/serialization-benchmark/src/{lib.rs,main.rs}` | Postcard에도 `setup-runs/warmup/samples/timing-protocol` 동일 측정 계약을 제공 |
| 결과 | generation-root 상대 `benchmark/fory-0.5.4-{rust,xlang,idl,cross-language}.{csv,md,manifest.json}`, `benchmark/raw/fory-0.5.4-{rust,xlang,idl,cross-language}.txt`, `benchmark/raw/{rust-samples,cross-language-samples}.ndjson`, `benchmark/{fixture-manifest-checksums.json,SUCCESS}`, root `MANIFEST.json` | pointer가 노출하는 raw/CSV/report/분리 manifest와 source checksum |
| 연구 report | `docs/research/2026-12-14-fory-cross-language-evaluation.md` | 선택/defer, maintenance risk, blocker, 재현 command |
| reader docs | `benchmark/fory-evaluation/README{,.ko}.md`, `README{,.ko}.md`, `WIP.md` | 실행법, 비목표, artifact 해석, milestone 상태 |

## Task 1: workspace와 dependency 격리

- [ ] root `Cargo.toml`의 workspace members에
      `benchmark/fory-evaluation`을 추가한다.
- [ ] `benchmark/fory-evaluation/Cargo.toml`을 생성한다.
      `edition.workspace`, `rust-version.workspace`, `publish = false`를
      사용하고 `fory = { version = "=1.7.8", default-features = false }`를
      이 package에만 둔다.
- [ ] `serde`, `serde_json`, `thiserror` 등 기존 workspace dependency는
      필요한 경우에만 사용하고 신규 dependency를 추가하지 않는다.
- [ ] `Cargo.lock`에서 `fory 1.7.8` source/checksum과 transitive feature를
      read-back한다.
- [ ] 다음 명령으로 production graph에 Fory가 들어가지 않음을 증명한다.

  ```bash
  cargo metadata --format-version 1 --locked --no-deps
  cargo tree -p bluetape-rs --no-default-features -e features --locked
  cargo tree -p fory-evaluation -e features --locked
  ```

- [ ] `cargo info fory@1.7.8`와 `rust-version 1.70` metadata를 source
      ledger에 기록하고 workspace MSRV `1.85`에서의 compile 가능성을 별도
      판정한다.

**검증/rollback:** package metadata 또는 lockfile이 production feature graph를
변경하면 `Cargo.toml`/`Cargo.lock` diff를 되돌리고 Task 1을 다시 승인한다.

## Task 2: canonical fixture와 typed evaluation contract

- [ ] `fixtures.rs`에서 기존 TSV/manifest를 읽고 six fixture ID, kind, size,
      canonical payload, `fnv1a64`/manifest checksum을 검증한다.
- [ ] `EvaluationMode::{NativeRust,XlangObject,ForyIdl}`,
      `FixtureDirection`, `MatrixRow`, `RunMetadata`, `ArtifactPaths`를
      typed Rust 구조체로 정의한다.
- [ ] `ResourceBudget`를 다음 고정값으로 정의하고 모든 ingress·parser·child
      output·artifact writer에 적용한다: `max_input_bytes=16 MiB`,
      `max_decoded_bytes=64 MiB`, `max_schema_bytes=1 MiB`,
      `max_depth=64`, `max_references=100_000`, `max_records=10_000`,
      `max_runner_output_bytes=32 MiB`, `max_temp_bytes=256 MiB`,
      `max_runner_memory_bytes=512 MiB`, `max_runner_processes=64`,
      `max_runner_wall_time=30 s` per child invocation/row attempt,
      `max_generation_wall_time=1800 s` for the complete harness run.
      runner task/process semantics는 플랫폼 차이를 없애기 위해 process-count
      probe 동안 모든 언어 runtime의 worker/thread 수를 1로 고정하고,
      `runner_parallelism<=64`를 manifest에 기록한다. Linux `pids.max`는
      task/thread를 함께 세므로 process-count evidence에는 task count와
      process-tree PID count를 모두 기록하고, Windows는 Job Object active
      process count를, macOS는 process-group descendant set을 별도로 기록한다.
      `max_runner_processes=64`의 scope는 **단일 child sandbox와 그 전체
      descendant tree**이며 supervisor와 다른 parallel rows는 포함하지 않는다.
      `runner_parallelism`은 harness 전체 동시 sandbox 수이고 별도 필드다.
      Linux/Windows/macOS probe는 supervisor PID, child root, descendant set을
      명시적으로 분리해 동일 scope predicate를 검증한다.
      `SerializationConfig::max_payload_size()`의
      16 MiB boundary는 parser 호출 전에 적용하고, decoded/container/graph
      budget은 wrapper가 관측·거부한다. Fory가 해당 limit을 노출하지 않으면
      추측성 shim을 만들지 말고 trust 결과를 `BLOCKED`로 남긴다.
- [ ] `schema/registry.toml`에 다음 namespace와 six logical full name을
      고정한다: `bluetape.fory.evaluation.native.v1`,
      `bluetape.fory.evaluation.xlang.v1`,
      `bluetape.fory.evaluation.idl.v1`; logical name은
      `SmallNestedDto`, `CollectionList`, `UnicodeTextHeavy`, `NumericHeavy`,
      `OptionalNullLike`, `MediumCachePayload`로 제한한다. 이름은
      `[A-Za-z][A-Za-z0-9_.-]{0,127}` 규칙, case-sensitive unique key,
      control/whitespace/`postcard-v1` namespace/cross-mode collision 거부를
      typed validation으로 고정한다.
- [ ] registry manifest의 six-fixture mapping은 다음으로 고정한다:
      `small_nested_dto→SmallNestedDto`, `collection_list→CollectionList`,
      `unicode_text_heavy→UnicodeTextHeavy`, `numeric_heavy→NumericHeavy`,
      `optional_null_like→OptionalNullLike`,
      `medium_cache_payload→MediumCachePayload`. 각 mapping에는
      `fixture_kind`, canonical checksum, field/tag order와 expected value
      class를 함께 기록한다.
- [ ] mode별 namespace, logical type name, `compatible` flag, registration
      allowlist, IDL revision을 한 곳에서 검증한다. unknown·duplicate·cross-
      mode registration은 negative test에서 거부한다.
- [ ] public Rustdoc에 evaluation-only, trusted/untrusted input, `BLOCKED`
      semantics, payload-free error 경계를 설명한다.

**검증:** fixture checksum mismatch, unknown fixture, zero/oversized input,
decoded/depth/reference/record/output/temp/schema/wall-time budget의 exact
boundary와 +1, unknown·duplicate·collision mode/type, namespace 오용은 typed
error로 실패하며 panic하지 않는다. `malformed-vectors.tsv`의 모든 vector는
기대 category와 failure precedence를 read-back한다. precedence는
`input_bytes > max_input → schema_bytes > max_schema → decoded_bytes >
max_decoded → depth > max_depth → references > max_references → records >
max_records → process_count > max_runner_processes → output > max_runner_output → temp > max_temp → wall_time >
max_runner_wall_time → symlink → registration → wrong_mode → wrong_type →
      empty_input → random_bytes → truncated`의
단일 순서로 고정한다. 각 vector는 정확히 하나의 `first_failure_code`를
      가지며 ordinary boundary/negative vector는 해당 단계만 위반하도록
      나머지 값을 생성한다. 동시 위반은 Task 4의 별도 `precedence-probe`에서
      stage별로만 허용하고 같은 순서의 첫 code를 검증한다.

## Task 3: native Rust와 xlang object runner

- [ ] `modes.rs`에서 `Fory::builder().xlang(false)` native path와
      `Fory::builder().xlang(true)` xlang path를 분리한다.
- [ ] native path는 `xlang=false`, `compatible=false`를 manifest에 고정한
      Rust-only cache 후보로만 기록하고 shared/circular reference fixture를
      별도 row로 남긴다. `reference-vectors.tsv`의
      `reference_circular` 기대 결과는 승인 설계와 동일하게
      `PASS_REQUIRED`이며 PASS와 전체 mode result를 xlang 결과와 합치지 않는다.
      실제 Fory 1.7.8 API가 circular identity를 충족하지 못하면
      `BLOCKED_API_UNSUPPORTED`를 source-backed evidence와 함께 남기고 설계
      repair gate로 돌아간다.
- [ ] xlang path는 `xlang=true`, `compatible=true`를 manifest에 고정하고
      모든 root type을 `register_by_name` allowlist에 등록한다. dynamic
      registry, trait-object root, implicit type loading은 거부한다. 실제
      1.7.8 API가 이 signature/flag를 지원하지 않으면 해당 mode를 `BLOCKED`로
      기록한다.
- [ ] `runner.rs`에서 setup(`builder`, registration, schema load)과
      steady-state encode/decode를 분리 측정한다. prebuilt release runner에서
      process startup/compiler/JIT/GC는 steady-state에 포함하지 않고 별도
      `startup_ns`/`setup_ns`로 기록한다. fixture별 warm-up 10회, measured
      sample 30회, sample 내부 iteration은 canonical manifest 값을 사용하며
      median·p95·min/max와 raw sample list를 보존한다. 모든 run은
      `LC_ALL=C`, `LANG=C`, fixed locale, release profile로 고정한다. Postcard
      비교가 의미 있는 NativeRust의 canonical six-fixture encode/decode 12행만
      `pair_scope=NativeRustSerialization`과 결정적
      `pair_id=<row_key>:<fixture-iteration>`를 부여한다. 이 12행은 canonical
      row ordinal 짝수에서 `baseline→Fory`, 홀수에서 `Fory→baseline`으로
      교차 실행하고 `execution_order`를 기록한다. cross-language 600행과
      NativeRust reference 4행은 `pair_scope=none`, `pair_id=null`,
      `execution_order=N/A`로 고정하며 Postcard ranking에서 제외한다. 비교
      대상 12행은 각 pair ID에 두 order가 정확히 하나씩 있어야 하고 누락·중복
      시 `BLOCKED_ORDER_BIAS`로 남긴다.
- [ ] `malformed-vectors.tsv`는 다음 32개 고정 row를 가진다: `zero`,
      `input-exact`, `input-plus-one`, `schema-exact`, `schema-plus-one`,
      `decoded-exact`, `decoded-plus-one`, `depth-exact`, `depth-plus-one`,
      `reference-exact`, `reference-plus-one`, `record-exact`,
      `record-plus-one`, `output-exact`, `output-plus-one`, `temp-exact`,
      `temp-plus-one`, `wall-time-exact`, `wall-time-plus-one`,
      `truncated-first`, `truncated-middle`, `truncated-last`, `random-bytes`,
      `wrong-mode`, `wrong-type`, `unknown-namespace`, `depth-bomb`,
      `huge-record`, `huge-reference`, `symlink-input`, `output-flood`,
      `timeout-child`. 각 row는 fixture ID, vector bytes/child command,
      expected category, first-failure code와 precedence를 가진다.
      `Display`/`Debug`/`source()`/stdout/stderr에 sentinel payload가
      나타나지 않는 테스트를 포함한다.
- [ ] Fory 1.7.8의 실제 Rust API signature가 문서/compile probe와 다르면
      추측으로 shim을 추가하지 말고 해당 mode를 `BLOCKED`로 기록한다.

**검증 명령:**

```bash
cargo test -p fory-evaluation --locked --test modes
cargo test -p fory-evaluation --locked --test negative
cargo doc -p fory-evaluation --no-deps --locked
```

## Task 4: Fory IDL subset과 다섯 언어 runner

- [ ] 세 mode의 builder/registration/reference tuple을 run manifest에
      고정한다: `NativeRust={xlang:false,compatible:false,
      reference_tracking:true,registration:static_rust}`, `XlangObject=
      {xlang:true,compatible:true,reference_tracking:false,
      registration:explicit_name_allowlist}`, `ForyIdl={xlang:true,
      compatible:true,reference_tracking:false,registration:generated_static,
      schema_revision:idl-v1}`. Fory 1.7.8가 어느 필드나 signature를
      지원하지 않으면 shim 없이 해당 mode 전체를 `BLOCKED`로 materialize한다.
- [ ] `schema/fory-fixtures.fdl`에 six logical type과 field/tag/name mapping을
      고정하고 schema revision을 기록한다. `evolution-v1-v2.tsv`에 field
      add/remove/default/reorder와 writer→reader·reader→writer 방향을
      checked-in vector로 고정한다.
- [ ] `evolution-v1-v2.tsv`는 six fixture × four change
      (`add`,`remove`,`default`,`reorder`) × two directions = 48 rows이며,
      각 row에 writer schema hash, reader schema hash, expected canonical
      value 또는 exact unsupported code를 가진다. `malformed-vectors.tsv`는
      다음 32개 row로 고정한다: `zero`, `input-exact`, `input-plus-one`,
      `schema-exact`, `schema-plus-one`, `decoded-exact`, `decoded-plus-one`,
      `depth-exact`, `depth-plus-one`, `reference-exact`,
      `reference-plus-one`, `record-exact`, `record-plus-one`,
      `output-exact`, `output-plus-one`, `temp-exact`, `temp-plus-one`,
      `wall-time-exact`, `wall-time-plus-one`, `truncated-first`,
      `truncated-middle`, `truncated-last`, `random-bytes`, `wrong-mode`,
      `wrong-type`, `unknown-namespace`, `depth-bomb`, `huge-record`,
      `huge-reference`, `symlink-input`, `output-flood`, `timeout-child`.
      각 row는 fixture ID, vector bytes/child command, expected category,
      first-failure code와 precedence를 가진다.
      checked-in `benchmark/fory-evaluation/evidence-inventory-v1.json`에는 위 vector 파일의 SHA-256, mode/runner
      expansion rule, `all|runner` applicability와 non-metric key grammar를
      checked-in authoritative input으로 고정한다. 실행 시 이 파일과 TSV
      digest가 다르면 전체 generation을 `BLOCKED_EVIDENCE_INVENTORY_DRIFT`로
      materialize한다.
- [ ] `reference-vectors.tsv`는 `reference_shared`와
      `reference_circular`의 encode/decode를 세 mode별로 총 12 rows로
      고정한다. NativeRust shared는 `PASS_REQUIRED`, circular은
      `PASS_REQUIRED`를 정확한 기대값으로 고정한다. Fory API가 승인 설계의
      circular identity contract를 충족하지 못할 때만
      `BLOCKED_API_UNSUPPORTED`로 기록하고 조용히 기대값을 완화하지 않는다.
      XlangObject와 ForyIdl은 tuple의 `reference_tracking=false`에 따라 두
      case 모두 `BLOCKED_REFERENCE_POLICY`가 기대값이다. capability가 더
      넓다는 실행 결과는 계획을 조용히 완화하지 않고 별도 설계 repair
      대상으로 남긴다.
- [ ] `provenance/expected-sources.json`에 IDL compiler version,
      download/source SHA-256, `signature:none` 또는 trusted signer
      fingerprint, source revision, language package lock hash와 expected
      generated-output hash를 사전 기록한다. SHA-256은
      `shasum -a 256 --check provenance/expected-sources.sha256`로 검증하고,
      signature가 non-none이면 manifest의 fingerprint와 exact verifier
      command를 함께 요구한다. 실행 전 digest/signature mismatch,
      mutable/remote source, remote IDL import, unlocked 또는 network-required
      install이면 즉시 `BLOCKED`로 종료한다. `--offline --locked`/`--frozen`에
      해당하는 언어별 명령과 checked-in lock/cache source를 고정한다.
- [ ] `runners/go`, `runners/kotlin`, `runners/java`, `runners/python`에
      언어별 lockfile/build command와 payload file exchange protocol을 둔다.
      Go는 `go.mod`/`go.sum`, Kotlin·Java는 Gradle wrapper/lock, Python은
      `requirements.lock`/hash를 사용하고, 각 runner는 version command와
      no-network sanitized environment를 provenance에 기록한다. Rust runner는
      Task 3의 xlang/IDL path를 사용한다.
- [ ] generated source는 고정된 `target/fory-runs/<run-id>/<language>` 아래
      mode 0700로 생성한 뒤 실행 전 immutable mode 0500으로 잠그고, 파일 0600,
      symlink/no-follow 거부, streaming input/output cap, 30초 wall timeout,
      `max_runner_processes=64`, process-tree containment와 kill/reap(직계·descendant 모두),
      32 MiB output·256 MiB temp·512 MiB resident memory budget으로 생성하고
      commit하지 않는다.
      Linux는 runner cgroup의 `pids.max=64`와 cgroup kill을, Windows는 Job
      Object의 active-process limit·kill-on-close를, macOS는 process-group
      containment와 descendant `setsid` escape probe를 증명한다. escape 또는
      process-count cap을 관측하지 못하는 platform/mode는
      `BLOCKED_PROCESS_CONTAINMENT_UNPROVEN`으로 materialize한다.
      runner manifest에는 검증된 toolchain directory의
      `executable_abs_path`, 실행 파일 `executable_sha256`, `shell=false`,
      `inherited_fds=[]`를 고정한다. `Command`의 direct argv만 사용하고
      shell 평가나 `PATH` 검색으로 executable을 선택하지 않는다. 실행 직전
      부모 directory fd를 `O_DIRECTORY|O_NOFOLLOW`로 고정하고 executable을
      `O_RDONLY|O_NOFOLLOW`로 연다. **최종 실행 handle 자체**에서 bytes를
      다시 읽어 `final_executable_sha256`를 계산하고, 기대 digest와 exact
      일치하는지 확인한 뒤 `fstat`/동등 API의 device·inode·size를 receipt에
      기록한다. 그 handle을 닫거나 경로로 재해석하지 않고 hash→exec 사이에
      immutable mode 0500 및 private directory 0700을 유지한다. Linux는
      `execveat(AT_EMPTY_PATH)`, Unix는 `fexecve`, non-Unix는 동등한
      handle-exec를 사용하고, `exec_strategy`, `exec_handle_id`, child PID와
      `final_executable_sha256`를 하나의 launch evidence에 결합한다. path
      기반 spawn, 이전 경로 digest만 사용한 spawn, handle digest와 expected
      digest 불일치는 금지한다. 열린 handle의 bytes를 hash부터 exec까지
      변경 불가함을 증명할 수 없는 platform은
      `BLOCKED_EXECUTABLE_TOCTOU`로 materialize한다.
      checked-in `benchmark/fory-evaluation/provenance/expected-runner-digests.json`에는 runner name,
      toolchain/source lock hash, expected executable SHA-256와 trusted
      provenance revision을 checked-in 상태로 고정한다. Rust build tuple도
      `rustc -Vv` toolchain, target triple, linker path/digest 또는
      `default-rustc-linker`, `CARGO_PROFILE_RELEASE_DEBUG=0`,
      `CARGO_PROFILE_RELEASE_INCREMENTAL=false`, `CARGO_INCREMENTAL=0`,
      `RUSTFLAGS`, `SOURCE_DATE_EPOCH=git show --format=%ct <source_commit>`로
      ledger에 고정한다. build 직후와 최종 handle open 직후의 digest는 이
      ledger와 exact-equal이어야 하며, tuple·offline cache·ledger가 없거나
      mismatch이면 `BLOCKED_REPRODUCIBLE_BUILD` 또는
      `BLOCKED_EXECUTABLE_PROVENANCE`로 materialize한다.
      Unix에서는 `pre_exec`에서
      `close_range(3, u32::MAX, CLOSE_RANGE_CLOEXEC)` 또는 동등한 descriptor
      sweep를 적용하고, non-Unix도 지원 API의 close-on-exec 정책을 사용한다.
      sentinel FD 9를 parent에 열고 `FD_CLOEXEC`를 명시적으로 clear한 뒤
      child가 `/proc/self/fd` 또는 platform equivalent로 이를 볼 수 없는지
      검증하며, close enforcement나 sentinel
      test를 증명할 수 없는 platform/mode는 `BLOCKED_FD_INHERIT_UNPROVEN`으로
      materialize한다. 이 증거가 없으면 해당 mode를 `BLOCKED`로
      materialize한다. POSIX 환경은 allowlist `PATH,LANG,LC_ALL,TMPDIR`만,
      Windows 환경은 `PATH,LANG,LC_ALL,TMPDIR,TEMP,TMP`만 전달하며 그 밖의
      모든 secret, inherited fd, network capability를 제거한다. no-network
      UTF-8 runtime 고정은 inherited environment가 아니라 direct argv/tool
      option으로만 전달한다(Python `-X utf8`, JVM/Kotlin
      `-Dfile.encoding=UTF-8 -Duser.language=en -Duser.country=US`, Go byte API).
      이 옵션과 allowlist 환경의 normalized capture를 provenance에 저장한다.
      sandbox capability manifest에는 `network_policy=deny-all`,
      `network_namespace_or_seatbelt_id`, `memory_limit_bytes=536870912`,
      `memory_enforcement_probe`, `network_denial_probe`,
      `process_containment_probe`와 verifier command를 기록한다. runner는
      sandbox 안에서 `security-probes.tsv`의 `network-egress`를 실행한다.
      canary는 namespace-local loopback이 아니라 sandbox에서 라우팅되는
      전용 host/bridge address를 사용하고, (a) sandbox 외부 positive control,
      (b) 동일 sandbox namespace에서 deny policy를 잠시 끈 paired control의
      `Connected`, (c) deny policy를 켠 실제 child의
      `NetworkDenied/network_denied`를 같은 host/port와 PID evidence로
      기록한다. 세 control은 같은 final executable handle의 dup/복제본,
      exact argv bytes, host/port, namespace inode와 policy/profile digest를
      사용하고, (b)→(c) 사이에는 deny bit 하나만 바꾼다. 실제 child에는
      kernel `errno`/audit, `sandbox_check`, Windows network-denial query 중
      플랫폼 동등 증거가 반드시 있어야 한다. (a) 또는 (b)가 실패하거나 동일 경로의 reachability를
      증명하지 못하면 `BLOCKED_NETWORK_POLICY_UNPROVEN`으로 남긴다.
      `memory-limit-plus-one`은 페이지를 실제 touch하는 deterministic
      allocation으로 limit을 넘기고, probe 전용 cgroup/job의 before/after
      counter와 child exit/typed result를 결합한다. probe는 wrapper가 아닌
      실제 child PID·final executable handle evidence에 결합한다. Linux는
      `/proc/<pid>/ns/net` inode, child PID가 속한 cgroup의 `cgroup.procs` membership,
      cgroup-v2 `memory.max=536870912`와 probe 전후 `memory.events` delta를
      read-back하고, macOS는 seatbelt profile
      digest·`sandbox_check` network denial과 kernel task/job memory policy를,
      Windows는 AppContainer/Job Object network denial·memory limit query를
      read-back한다. child PID가 해당 sandbox/cgroup/job에 속하지 않거나
      canary의 두 positive control과 안쪽 deny의 차이, probe 전용 counter의
      `oom|oom_kill|max` 중 limit에 해당하는 delta, child의
      `MemoryLimit/memory_bytes` 또는 OS-level limit termination을 동일
      attempt로 귀속하지 못하면 enforcement로 인정하지 않는다. memory probe는
      allocation 전후 parent·descendant·thread의 전체 PID/task 기준 집합을
      취하고, probe 전용 cgroup/job이 그 set만 포함하며 migration/breakaway가
      없음을 확인한다. 기준 집합 밖의 task가 counter를 증가시키거나
      descendant가 그룹 밖에서 살아남으면 FAIL/BLOCKED다. OS가 child를
      종료한 경우 parent harness가 exit/signal과 counter delta를 읽어
      `MemoryLimit` typed result를 생성하며, allocation이 실제 페이지를
      touch하지 않았거나 다른 workload의 counter이면 FAIL/BLOCKED다.
      process-count probe는 exact cap에서 ACCEPT, cap+1 및 descendant escape
      시 `ProcessLimit/process_count` 또는 `ProcessContainmentDenied`를
      기대하고, descendant PID/task의 cgroup/Job/process-group membership,
      migration/breakaway 거부, cap 초과와 kill/reap 결과를 플랫폼별로
      read-back한다. 이 증거가 없으면
      `BLOCKED_PROCESS_CONTAINMENT_UNPROVEN`이다. 플랫폼별 kernel observation 중 하나라도 없으면
      namespace/seatbelt, cgroup/job-object 또는 동등한 observable proof와
      두 negative probe를 플랫폼에서 강제·검증할 수 없으면
      `XlangObject=300`, `ForyIdl=300`의 expected rows를 각각
      `BLOCKED`로 materialize한다. NativeRust는 child runner를 쓰지 않지만
      동일한 실행 파일·FD·budget 증거가 필요한 row는 `NativeRust=16`으로
      차단한다. expected hash와 재생성 hash가 모두 일치한 경우에만 PASS로
      기록한다.
- [ ] 각 mode에 대해 다섯 언어·six fixture의 same-language round-trip은
      fixture별 5 cases(총 30 cases), 각 case의 encode/decode 두 metric row
      (총 60 rows)로 고정한다. 20 directed pair × six-fixture는 방향별
      encode/decode 두 row(총 240 rows)로 고정한다. 따라서 mode별 예상
      matrix는 `same=60`, `cross=240`, `total=300`, 두 mode 합계 600 rows다.
      `producer`/`consumer` 허용값은 `rust|go|kotlin|java|python`,
      `operation`은 `encode|decode`, `direction`은 same-language의 `same`,
      cross-language의 `producer_to_consumer`, Native reference row의
      `native_reference` 중 하나로 고정한다. `payload_kind`는
      `encode→raw_fory`, `decode→combined`으로 결정적으로 매핑하며
      `metadata_envelope`는 별도 diagnostic bytes로만 기록하고 acceptance
      matrix row를 추가하지 않는다. 모든 verifier/CSV/manifest/hash가 같은
      unique key `(mode,producer,consumer,fixture_id,operation,direction,
      payload_kind)`를 사용하며 누락·중복·unexpected 값은 실패시킨다.
      `row_key`의 canonical text는
      `row-v1|7|<byte-len>:<percent-encoded-utf8>;...`로 고정하고
      field 순서는 위 tuple 순서, percent encoding은 unreserved
      `[A-Za-z0-9._~-]` 외 모든 UTF-8 byte를 대문자 `%HH`로 표현한다.
      NFC normalization을 적용한 뒤 정규화된 원문 UTF-8 byte length를
      `<byte-len>`으로 계산하고, 그 후 percent encoding을 적용한다. delimiter와 escape는
      구현 언어와 무관하게 이 규칙만 사용한다. NativeRust의 reference 4 rows는
      `producer=rust`, `consumer=rust`, `fixture_id=reference_shared|
      reference_circular`, `direction=native_reference`, operation과
      payload_kind는 canonical encode/decode 매핑을 따르므로 같은 key schema로
      hash된다.
      방향, logical type identity, canonical value, Unicode, optional/null-like,
      numeric boundary, record count를 모두 read-back한다.
- [ ] compiler/runtime/package를 재현할 수 없거나 한 pair라도 contract를
      만족하지 못하면 IDL mode 또는 해당 pair를 정확한 `BLOCKED`/`FAIL`과
      재현 command로 남긴다.

**검증:** `cargo test -p fory-evaluation --locked --test matrix`와 언어별
runner의 locked/offline command를 순차 실행하고, expected cardinality·unique
key·source/generated hash를 assertion한다. partial matrix 성공을 전체 성공으로
승격하지 않으며, missing/duplicate/unknown row는 `FAIL`, 재현 불가 runner는
`BLOCKED`로 남긴다. mode가 전체적으로 재현 불가이면
`XlangObject=300`, `ForyIdl=300`, `NativeRust=16`의 expected metric row를
모두 `row_status=BLOCKED`와 동일 `blocker_code`로 materialize하고, top-level
`mode_status=BLOCKED`를 함께 기록해 partial success로 오인하지 않게 한다.
이 규칙의 cardinality는 `XlangObject=300`, `ForyIdl=300`,
`NativeRust=16`이며 mode별 verifier가 각각 검사한다.

### malformed vector oracle

`malformed-vectors.tsv`는 아래 32개 row를 authoritative oracle로 사용한다.
경계 row의 `expected_outcome=ACCEPT`는 inclusive exact boundary를 뜻하고,
나머지는 typed rejection을 뜻한다. runner 전용 row는 `mode_applicability=runner`,
그 밖의 row는 `all`이다. harness가 기대 category와 code를 관측하면
`row_status=PASS`로 기록하며, `precedence-probe`는 32개 cardinality에 포함하지
않는 별도 deterministic test다.

| vector_id | mode_applicability | deterministic construction/boundary | precedence_stage | expected category | first_failure_code | expected_outcome |
| --- | --- | --- | --- | --- | --- | --- |
| `zero` | all | 0-byte input | `empty_input` | `EmptyInput` | `empty_input` | REJECT |
| `input-exact` | all | exactly `max_input_bytes` | `none` | `None` | `none` | ACCEPT |
| `input-plus-one` | all | `max_input_bytes+1` before parse | `input_bytes` | `PayloadTooLarge` | `input_bytes` | REJECT |
| `schema-exact` | all | exactly `max_schema_bytes` | `none` | `None` | `none` | ACCEPT |
| `schema-plus-one` | all | `max_schema_bytes+1` before registration | `schema_bytes` | `SchemaTooLarge` | `schema_bytes` | REJECT |
| `decoded-exact` | all | preflight metadata exactly `max_decoded_bytes` | `none` | `None` | `none` | ACCEPT |
| `decoded-plus-one` | all | preflight metadata `max_decoded_bytes+1` | `decoded_bytes` | `ResourceLimit` | `decoded_bytes` | REJECT |
| `depth-exact` | all | root depth 0 and max edge depth exactly `max_depth` | `none` | `None` | `none` | ACCEPT |
| `depth-plus-one` | all | one edge beyond `max_depth` | `depth` | `ResourceLimit` | `depth` | REJECT |
| `reference-exact` | all | unique reference IDs exactly `max_references` | `none` | `None` | `none` | ACCEPT |
| `reference-plus-one` | all | one new unique reference beyond limit | `references` | `ResourceLimit` | `references` | REJECT |
| `record-exact` | all | logical records emitted exactly `max_records` | `none` | `None` | `none` | ACCEPT |
| `record-plus-one` | all | one logical record beyond limit | `records` | `ResourceLimit` | `records` | REJECT |
| `output-exact` | runner | bytes written exactly `max_runner_output_bytes` | `none` | `None` | `none` | ACCEPT |
| `output-plus-one` | runner | one byte beyond output budget before write | `output` | `ResourceLimit` | `output` | REJECT |
| `temp-exact` | runner | bytes staged exactly `max_temp_bytes` | `none` | `None` | `none` | ACCEPT |
| `temp-plus-one` | runner | one byte beyond temp budget before write | `temp` | `ResourceLimit` | `temp` | REJECT |
| `wall-time-exact` | runner | fake child clock exactly `30_000` ms | `none` | `None` | `none` | ACCEPT |
| `wall-time-plus-one` | runner | fake child clock at `30_001` ms | `wall_time` | `Timeout` | `wall_time` | REJECT |
| `truncated-first` | all | truncate first framed byte | `truncated` | `InvalidData` | `truncated` | REJECT |
| `truncated-middle` | all | truncate middle framed byte | `truncated` | `InvalidData` | `truncated` | REJECT |
| `truncated-last` | all | truncate final framed byte | `truncated` | `InvalidData` | `truncated` | REJECT |
| `random-bytes` | all | deterministic seeded random bytes | `random_bytes` | `InvalidData` | `random_bytes` | REJECT |
| `wrong-mode` | all | valid payload with another mode tuple | `wrong_mode` | `TypeMismatch` | `wrong_mode` | REJECT |
| `wrong-type` | all | valid envelope with another logical type | `wrong_type` | `TypeMismatch` | `wrong_type` | REJECT |
| `unknown-namespace` | all | valid type under non-allowlisted namespace | `registration` | `RegistrationDenied` | `unknown_namespace` | REJECT |
| `depth-bomb` | all | deterministic nesting one edge beyond `max_depth` | `depth` | `ResourceLimit` | `depth` | REJECT |
| `huge-record` | all | deterministic records one beyond `max_records` | `records` | `ResourceLimit` | `records` | REJECT |
| `huge-reference` | all | deterministic refs one beyond `max_references` | `references` | `ResourceLimit` | `references` | REJECT |
| `symlink-input` | runner | input path is a symlink | `symlink` | `InputRejected` | `symlink` | REJECT |
| `output-flood` | runner | child attempts `max_runner_output_bytes+1` | `output` | `ResourceLimit` | `output` | REJECT |
| `timeout-child` | runner | deterministic child exceeds fake wall clock | `wall_time` | `Timeout` | `wall_time` | REJECT |

`security-probes.tsv`는 malformed 32개 cardinality와 분리된 runner capability
oracle이다. exact key 집합은 `network-egress`, `memory-limit-plus-one`,
`process-count-exact`, `process-count-plus-one`, `process-tree-containment`의
5개이며, 각 mode·runner에 대해 expected outcome과 evidence schema를 가진다.
`network-egress`는 harness가 sandbox에서 라우팅되는 전용 host/bridge
ephemeral-port canary를 열고 sandbox 밖 positive control과 동일 namespace의
deny-policy-off paired control이 `Connected`임을 확인한 뒤, deny-policy-on
실제 child가 같은 canary에 `NetworkDenied/network_denied`를 반환하는지
검증한다. canary PID/port, namespace/policy identifier와 세 결과가 같은 run
evidence에 있어야 하며 positive control이 실패하면 probe 자체를
`BLOCKED_NETWORK_POLICY_UNPROVEN`으로 기록한다. namespace-local loopback만
사용한 결과는 deny-all egress 증거로 인정하지 않는다.
      `memory-limit-plus-one`은 `max_runner_memory_bytes+1`의 page-aligned
      allocation을 모두 실제 touch해 committed charge를 발생시키는
      deterministic probe로 고정하고, probe 전용 cgroup/job의 counter delta,
      child PID, exit/signal을 함께 읽어 `MemoryLimit/memory_bytes`를 기대한다.
`process-count-exact`/`process-count-plus-one`은 모든 runtime thread를 1로
고정한 뒤 supervisor를 제외하고 child root+모든 descendant task를 포함한
동일 PID/task set에서 cap과 cap+1을 각각 시도해 `None`/`ProcessLimit`을
검증한다. set membership 기준 집합이 cap predicate의 authoritative input이며,
`process-tree-containment`은 descendant의 setsid/breakaway와
kill/reap를 시도해 모든 descendant membership·cap·종료 결과를 기록한다.
probe가 성공하거나 관측 가능한 deny/limit/containment 증거가 없으면 해당
mode 전체를 `BLOCKED`로 materialize한다.

`precedence-probe`는 malformed bytes를 억지로 서로 겹치게 만드는 실행이
아니라 test-only `FailurePlan` synthetic gate를 사용하는 별도 deterministic
검증이다. 각 run은 canonical valid envelope에 후보 stage와 그 뒤의
*applicable* stage fault만 주입하고, 앞선 stage fault는 끈다. 예를 들어
`empty_input`, `random_bytes`, `truncated`는 실제 payload에서 서로 배타적인
분류이므로 이 세 stage를 동시에 구성하지 않고, parser classification gate에
synthetic fault를 주입해 stage→first-failure-code mapping만 검증한다. budget,
path, registration, type gate는 독립 boolean fault로 구성하며 매 run의
`FailurePlan`과 기대 stage/code를 receipt에 남긴다. 따라서 모든 stage가
구현 가능한 입력이라고 가장하지 않으면서도 `input_bytes`, `schema_bytes`,
`decoded_bytes`, `depth`, `references`, `records`, `process_count`, `output`, `temp`,
`wall_time`, `symlink`, `registration`, `wrong_mode`, `wrong_type`,
`empty_input`, `random_bytes`, `truncated` 순서의 첫 code를 결정적으로
assert한다. 실제 malformed vector의 물리적 입력·typed error 검증은 위 32개
oracle이 별도로 담당한다. `depth`는 root=0인 container edge count,
`references`는 unique reference ID count(첫 root ID 포함), `records`는 typed
record가 output에 emit되기 직전의 logical record count, `output`/`temp`는
write 직전 누적 byte count, `wall_time`의 one tick은 1 ms로 고정한다. fake
monotonic clock, typed preflight counts, write-byte counters를 사용해 실제
시계·filesystem 여유 공간·사후 decoded size에 의존하지 않는다.

## Task 5: benchmark와 provenance artifact

- [ ] `output.rs`에서 다음 CSV schema를 고정한다.

  ```text
  ecosystem,format,adapter,mode,producer,consumer,operation,fixture_id,fixture_kind,fixture_size,direction,
  payload_kind,raw_bytes,envelope_bytes,logical_bytes,iterations,total_ns,ns_op,
  throughput_mib_s,throughput_basis,sample_count,median_ns,p95_ns,min_ns,max_ns,
  setup_ns,setup_median_ns,setup_p95_ns,startup_ns,protocol_overhead_ns,
  pair_scope,pair_id,execution_order,runtime_encoding,allocation_note,timing_provenance,row_status,blocker_code,
  reproduction_command,evidence_ref,evidence_sha256
  ```

- [ ] `payload_kind`는 `raw_fory|metadata_envelope|combined` 중 하나이며,
      `raw_bytes`, `envelope_bytes`, `logical_bytes`를 항상 채운다.
      acceptance matrix에서의 결정적 매핑은 Task 4의 규칙을 따르고,
      `throughput_basis`는 `logical_bytes_per_op|raw_bytes_per_op|
      combined_bytes_per_op` 중 하나로 고정한다. `logical_bytes_per_op`는
      `logical_bytes`, `raw_bytes_per_op`는 `raw_bytes`,
      `combined_bytes_per_op`는 `raw_bytes+envelope_bytes`를 basis bytes로
      사용하며 계산식을 report와 test에 동일하게 구현한다. 실제 payload bytes는
      checked-in raw/report에 쓰지 않고 length·SHA-256·fixture checksum만
      기록한다. raw bytes가 필요한 디버깅 산출물은 VCS 밖의 mode 0600
      quarantine에만 보관한다.
- [ ] warm-up 10회, measured sample 30회, canonical fixture iteration,
      median/p95/min/max, CPU/platform, release profile, locale, Rust/Fory/
      language version, source commit, fixture manifest checksum, command,
      timestamp와 `compatible`/allowlist/schema revision/build target을
      row-level provenance에 남긴다. `raw_bytes_digest`와
      `envelope_bytes_digest` mismatch는 ranking을 금지한다.
      다섯 언어 runner의 UTF-8은 inherited locale에 의존하지 않는다. Python은
      `-X utf8` 또는 equivalent command flag, JVM/Kotlin은
      `-Dfile.encoding=UTF-8 -Duser.language=en -Duser.country=US`, Go는
      UTF-8 byte API를 command에 고정하고, 각 runtime flag를 provenance에
      기록한다. allowlist 환경값과 runtime encoding capture가 없으면 해당
      row를 BLOCKED로 남긴다.
- [ ] `startup_ns`는 prebuilt runner process의 spawn 시각부터 고정
      `RUNNER_READY\n` marker까지의 외부 monotonic timer, `setup_ns`는
      marker 이후 fixture별 `SETUP_DONE <row_key>\n`까지의 내부 monotonic
      timer로 정의한다. steady-state operation은 모든 runner와 Postcard가
      동일한 control protocol을 사용한다. child가 setup을 끝내면
      `OP_READY <attempt_id>\n`를 보내고, parent는 `OP_START <attempt_id>\n`
      직전 `t0=Instant::now()`를 취한다. child는 정확히 canonical
      `iterations`회 operation loop를 수행한 뒤 `OP_DONE <attempt_id>\n`를
      쓰며, parent는 complete line을 읽은 직후 `t1=Instant::now()`를 취한다.
      같은 channel·marker·process 경로의 no-op control을 row마다 3회 수행해
      median `protocol_overhead_ns`를 구하고, raw span이 overhead 이상일 때만
      measured elapsed를 `t1-t0-protocol_overhead_ns`로 고정한다. raw span이
      overhead보다 작거나 marker/attempt 순서가 어긋나면 해당 row를 FAIL로
      기록한다.
      child가 보고한 elapsed 값은 사용하지 않는다. 각 row는 setup calibration run 3회
      (`setup_run_index=0..2`)에서 startup/setup sample을 각각 하나씩 만들고,
      row-level `startup_ns`와 `setup_ns`는 그 세 값의 median,
      `setup_median_ns`는 같은 세 setup 값의 median,
      `setup_p95_ns`는 nearest-rank p95로 고정한다. 별도 measurement run은
      `setup_run_index=3`으로 고정하고 warm-up 10회와 measured 30회를
      수행한다. cargo build/IDL compiler/process spawn은 steady-state sample에서
      제외하고, warm-up 후 30 measured sample만 위 `OP_START`/`OP_DONE` pair로
      기록한다. PASS/FAIL row의 raw sample cardinality는 startup 3 + setup 3 +
      warmup 10 + steady_state 30 = 정확히 46개이며, phase별
      `sample_index` 범위·`setup_run_index`(startup/setup=0..2,
      warmup/steady_state=3)·marker 수를 verifier가 exact assertion한다.
      BLOCKED row는 metric과 sample을 만들지 않고 blocker receipt만 남긴다.
      `raw-samples.ndjson`의 `pair_scope:string`, `pair_id:string|null`,
      `execution_order:enum`, `setup_run_index:u8`, `attempt_id:string`,
      `phase` enum (`startup|setup|warmup|steady_state`), `status` enum
      (`PASS|FAIL|BLOCKED|QUARANTINED`), `elapsed_ns:u64`와
      `sample_index:u32`를 필수로 한다. `sample_index`는 phase별 0-based
      index이며, `attempt_id`는 volatile 값이 아닌
      `<row_key>:<pair_id-or-none>:<execution_order>:<setup_run_index>:<phase>:<sample_index>`의
      exact 문자열이다. 따라서 두 paired order가 같은 metric `row_key`를
      공유해도 raw evidence에서 충돌하지 않고 verifier가 각 pair의 두 order를
      재구성할 수 있다.
      따라서 raw sample cardinality와 sort key가 실행마다 동일하다.
      steady-state `total_ns`는 measurement run의 30개 measured
      operation-batch `elapsed_ns` 합이다. `elapsed_ns`, median/p95/min/max는
      모두 `iterations`개 operation을 묶은 batch 단위이며 `ns_op`만 batch를
      `iterations`로 나눈 per-operation 값이다. `elapsed_ns`의 clock owner는
      child가 아니라 parent harness의 monotonic `Instant`(`timing_provenance=
      parent-monotonic-v1`)이며, parent의 OP protocol 경계와 no-op 보정으로
      고정한다. marker 순서·row_key·sample_index가 어긋나거나 timeout이면
      해당 row를 FAIL/BLOCKED로 기록한다.
- [ ] `logical_bytes`는 canonical fixture UTF-8 byte length,
      `combined`는 `raw_bytes + envelope_bytes`, `ns_op`는
      `total_ns / (sample_count * iterations)`로 정의한다. `sample_count=30`인
      steady-state row에서 `throughput_mib_s`는
      `basis_bytes * sample_count * iterations * 1_000_000_000 /
      (total_ns * 1_048_576)` 또는 동치인
      `basis_bytes * 1_000_000_000 / (ns_op * 1_048_576)`로 계산한다.
      `throughput_basis`별 `basis_bytes` 매핑은 위 payload 규칙을 그대로
      사용한다. sample values는 오름차순 정렬 후 nearest-rank
      `ceil(q*n)-1`(q=`0.50`,`0.95`)으로 `median_ns`/`p95_ns`를 계산하고
      min/max도 기록한다. `row_status=BLOCKED` 행은 모든 metric을 null로
      만들고 `blocker_code`, sanitized relative `reproduction_command`,
      `evidence_ref`, `evidence_sha256`를 non-null로 둔다. raw sample은
      `raw-samples.ndjson`의 고정 schema는 위 paired-order 필드를 포함한
      `{row_key:string,pair_scope:string,pair_id:string|null,
      execution_order:enum,setup_run_index:u8,attempt_id:string,
      sample_index:u32,phase:enum,iterations:u32,elapsed_ns:u64,status:enum}`로
      staging에 보존한다. 이 schema와 canonical sort key는 동일한 필드 집합을
      사용하며, canonical sort key는 full schema의 검증 가능한 subset
      `(row_key,pair_id,execution_order,setup_run_index,sample_index,phase,attempt_id)`로
      고정한다. sort key에 없는 `pair_scope`, `iterations`, `elapsed_ns`,
      `status`도 schema·range·status 규칙을 독립적으로 검증하고 duplicate
      sort key·`attempt_id`·full record를 모두 거부한다. `pair_id=null`인
      non-paired row도
      `execution_order=N/A`를 명시적으로 기록한다.
- [ ] 기존 `docs/benchmark/serialization-0.5.0-rust.csv`를 보존하고,
      동일 `cargo run --release`/locale/CPU/platform/fixture iteration/sample
      protocol의 fresh Postcard rerun을 `target/fory-runs/<run-id>/baseline`
      에 먼저 생성한 경우만 상대 비교한다. 이를 위해
      `serialization-benchmark`에 `--setup-runs 3 --warmup 10 --samples 30`
      canonical timing protocol을 추가하고 Fory와 동일한 parent-monotonic
      timer/raw-samples schema를 사용한다. 기존 단일 `Instant` 실행 결과를
      이 baseline으로 재사용하지 않는다. 다른 환경의 수치는 ranking하지
      않는다. Task 6 trust/evolution/negative gate 전에는 산출물을
      `provisional=true` staging으로만 유지한다.
- [ ] 예상 산출물은 Task 6 gate 이후 atomic publish한다. 아래 목록은
      generation root(`docs/.fory-generations/<run-id>/`) 기준 상대 경로이며,
      pointer가 이 root를 `docs/` logical tree로 노출한다.

  ```text
  benchmark/fory-0.5.4-rust.csv
  benchmark/fory-0.5.4-rust.md
  benchmark/raw/fory-0.5.4-rust.txt
  benchmark/fory-0.5.4-xlang.csv
  benchmark/fory-0.5.4-xlang.md
  benchmark/raw/fory-0.5.4-xlang.txt
  benchmark/fory-0.5.4-idl.csv
  benchmark/fory-0.5.4-idl.md
  benchmark/raw/fory-0.5.4-idl.txt
  benchmark/fory-0.5.4-cross-language.csv
  benchmark/fory-0.5.4-cross-language.md
  benchmark/fory-0.5.4-rust.manifest.json
  benchmark/fory-0.5.4-xlang.manifest.json
  benchmark/fory-0.5.4-idl.manifest.json
  benchmark/fory-0.5.4-cross-language.manifest.json
  benchmark/evidence.json
  benchmark/evidence-inventory-v1.json
  benchmark/provenance/expected-runner-digests.json
  provenance-environment.txt
  benchmark/raw/rust-samples.ndjson
  benchmark/raw/cross-language-samples.ndjson
  benchmark/raw/fory-0.5.4-cross-language.txt
  MANIFEST.json
  benchmark/fixture-manifest-checksums.json
  benchmark/SUCCESS
  research/2026-12-14-fory-cross-language-evaluation.md
  ```

- [ ] `sha256sum`과 fixture/manifest checksum을 report와 provenance ledger에
      read-back한다. canonical hash는 `canonical-json-v1` 하나의 알고리즘을
      사용한다. hash input은 generation directory 내부의 정확한 allowlist
      `[MANIFEST.json,benchmark/fory-0.5.4-rust.csv,
      benchmark/fory-0.5.4-rust.md,benchmark/fory-0.5.4-xlang.csv,
      benchmark/fory-0.5.4-xlang.md,benchmark/fory-0.5.4-idl.csv,
      benchmark/fory-0.5.4-idl.md,benchmark/fory-0.5.4-cross-language.csv,
      benchmark/fory-0.5.4-cross-language.md,
      benchmark/fory-0.5.4-rust.manifest.json,
      benchmark/fory-0.5.4-xlang.manifest.json,
      benchmark/fory-0.5.4-idl.manifest.json,
      benchmark/fory-0.5.4-cross-language.manifest.json,
      benchmark/evidence.json,benchmark/evidence-inventory-v1.json,
      benchmark/provenance/expected-runner-digests.json,provenance-environment.txt,
      benchmark/raw/rust-samples.ndjson,benchmark/raw/cross-language-samples.ndjson,
      benchmark/raw/fory-0.5.4-rust.txt,benchmark/raw/fory-0.5.4-xlang.txt,
      benchmark/raw/fory-0.5.4-idl.txt,
      benchmark/raw/fory-0.5.4-cross-language.txt,
      research/2026-12-14-fory-cross-language-evaluation.md,
      benchmark/fixture-manifest-checksums.json,benchmark/SUCCESS]`만 사용한다. 각 file은
      `<relative-path>\0<decimal-byte-length>\0<UTF-8 bytes>\0` framing으로
      ASCII lexicographic path 순으로 연결한다. JSON object key는 재귀 ASCII
      lexicographic sort, 모든 배열은 정의된 semantic key 또는 ASCII value
      순으로 정렬, `rows[]`와 CSV는 동일한
      `(mode,producer,consumer,fixture_id,operation,direction,payload_kind)`
      key, `raw-samples.ndjson`는 `(row_key,pair_id,execution_order,
      setup_run_index,sample_index,phase,attempt_id)` key로 sort한다. CSV는 고정 header,
      RFC-4180 escaping/UTF-8/LF, 숫자는 base-10 integer 또는 소수점 6자리로
      직렬화한다. JSON string은 control만 `\\u00XX`로 escape하고 whitespace는
      제거하며, JSON number는 exponent 없는 base-10 또는 소수점 6자리로
      직렬화한다. `timestamp`, `generated_at`, `created_at`, `run_id`, git
      short head, absolute command path, temporary path, host name, PID,
      `canonical_hash`, `quarantine_receipt.created_at`,
      `quarantine_receipt.cleanup_command` field는 hash input에서 항상 omit한다
      (placeholder 선택 없음). CSV는 행 projection 후 재직렬화한다. Markdown generator는
      `<!-- canonical-begin -->`와 `<!-- canonical-end -->` 사이에만 stable
      table/decision bytes를 쓰고 hash projection은 그 구간의 UTF-8 LF bytes로
      고정한다. raw `.txt` projection은 첫 `## CSV\n` marker부터 EOF까지의
      canonical CSV bytes로 고정하고 그 앞의 timestamp/command/path header는
      제외한다. 연구 report에는 volatile 값을 기록하지 않는다. 이
      format-specific projection은 fixture를 넣은 golden hash test로 고정하며,
      `provenance-environment.txt`는 allowlisted runtime/locale/version만
      redacted projection으로 저장하고 user home, token, secret, 절대 temp path는
      제거한다. 원문 provenance receipt는 staging의 owner-only 0600 영역에서만
      보존하고 published generation, pointer, canonical hash allowlist에는
      포함하지 않는다. hash digest 함수는
      `SHA-256`이며 lowercase hexadecimal 64자
      문자열로 `canonical_hash`를 기록한다. hash dependency는 다음 DAG와
      정확한 generation-root 상대 경로로 고정한다.

      1. 각 per-mode manifest(`benchmark/fory-0.5.4-{rust,xlang,idl}.manifest.json`)
         의 `manifest_hash`는 자기 JSON projection에서 자기 `manifest_hash`,
         `canonical_hash`, 위 volatile/receipt-only field를 omit한 SHA-256이다.
         각 mode의 `canonical_hash`는 해당 manifest와 mode-owned
         CSV/Markdown/raw subset을 framing한 projection에서 모든
         `canonical_hash` field만 omit한 SHA-256이며, 이미 계산된
         `manifest_hash`는 포함한다.
      2. aggregate manifest(`benchmark/fory-0.5.4-cross-language.manifest.json`)의
         `manifest_hash`는 자기 JSON에서 두 hash field와 volatile/receipt-only
         field를 omit한 SHA-256이다. 이 projection에는 sorted
         `child_manifest_hashes`만 들어간다.
      3. generation index(`MANIFEST.json`)의 `manifest_hash`는 자기 JSON에서 두
         hash field와 volatile/receipt-only field를 omit한 SHA-256이다. index는
         세 per-mode manifest path/hash와 expected/status만 참조하고 aggregate
         manifest hash는 참조하지 않는다.
      4. aggregate `canonical_hash`는 전체 published allowlist를 framing하되
         모든 JSON `canonical_hash` field와 receipt-only field를 omit한다.
         `evidence_ref`와 `evidence_sha256`는 normalized relative JSON-pointer와
         digest로 canonical input에 포함하고, generation index의 `manifest_hash`와 각 manifest의
         `manifest_hash`는 포함하되 aggregate/generation의 `canonical_hash`는
         포함하지 않는다. generation `canonical_hash`도 같은 allowlist와
         projection을 사용하되 자기/aggregate `canonical_hash`를 omit한다.
         그러므로 child manifest hash → aggregate/generation manifest hash →
         aggregate/generation canonical hash 순서가 단방향이고 cycle이 없다.
      `XlangObject` child는 `fory-0.5.4-xlang.{csv,md}`와
      `raw/fory-0.5.4-xlang.txt`만, `ForyIdl` child는 대응하는 `idl` 세 파일만,
      `NativeRust` child는 `rust` 세 파일만 소유한다. combined
      `cross-language` 파일의 per-mode projection은 구현자가 임의 filter하지
      않고 이 세 child 파일을 생성할 때 사용한 exact row-key subset과 같은
      canonical renderer를 재사용한다. generation `MANIFEST.json`은 sorted
      child hashes만 참조하고 aggregate hash를 참조하지 않으며, aggregate는
      generation index의 자기 `canonical_hash`를 omit한 bytes를 포함한다.
      benchmark artifact 생성 실패·row mismatch·security UNKNOWN이면 partial
      artifact를 성공 결과로 commit하지 않고 `QUARANTINED` 또는 `BLOCKED`
      상태만 남긴다.
- [ ] `benchmark/evidence.json`은 정확히
      `{"schema_version":"evidence-v1","rows":{"<row_key>":<evidence_object>},"sources":{"<source_key>":<typed_result>}}`
      형태의 object이며, `rows` key는 canonical `row_key` 원문을 사용해
      ASCII 정렬한다. `evidence_object` 필드는
      `{status,blocker_code,reproduction_command,exit_code,stdout_sha256,
      stderr_sha256,source_ref}`로 고정하고 raw stdout/stderr·secret은 넣지
      않는다. `status`는 `PASS|FAIL|BLOCKED` enum, `blocker_code`는 sanitized
      generation-relative string 또는 null, `source_ref`는 같은
      `benchmark/evidence.json#/sources/<percent-encoded-source-key>`를 가리키는
      RFC 6901 URI fragment 또는 null, `reproduction_command`는
      sanitized relative string non-null, `exit_code`는 integer 또는 null,
      `stdout_sha256`/`stderr_sha256`는 lowercase 64-hex 또는 null이며 unknown
      field와 duplicate key는 거부한다. BLOCKED object에서는 blocker code,
      command, source_ref와 관측된 stream digest가 non-null이어야 한다.
      `sources`의 typed result schema는
      `{source_key:string,kind:enum,mode:enum,runner:string,id:string,
      reproduction_command:string,status:PASS|FAIL|BLOCKED,
      expected_result:string,observed_result:string,
      blocker_code:string|null,stdout_sha256:string,stderr_sha256:string}`로
      고정하고 `kind` enum에는 `evolution|malformed|reference|precedence|security|
      generation-deadline`만 허용한다. unknown field·중복 key·null digest를
      거부한다. `source_key`는
      `evidence-v1|<kind>|<mode>|<runner>|<percent-encoded-id>` grammar와
      exact-equal이며, `id`는 RFC 6901 escape 후 UTF-8 unreserved 외 byte를
      uppercase `%HH`로 percent-encode해 delimiter `|`와 충돌하지 않게 한다.
      containing row와 canonical key/status/expected outcome을 exact-equal로
      포함한다. source의 `stdout_sha256`/`stderr_sha256`는 lowercase 64-hex이고
      containing evidence row의 같은 두 digest, `status`, `blocker_code`,
      `reproduction_command`와 exact-equal이어야 한다. verifier는 `id`를
      percent-decode하고 RFC 6901 token을 복원한 뒤 containing row/evidence key의
      원문 UTF-8 bytes와 exact-equal인지 비교한다. encoded `|`, `%`, `~`, `/`를
      서로 바꾼 mutation은 `EvidenceSourceMismatch`로 거부한다. `source_ref`
      resolve 결과는 이 object와 exact-equal이어야 하고
      `sources` object도 rows와 함께 canonical hash allowlist에 포함한다.
      `evidence_ref`는 RFC 6901 JSON-pointer URI fragment로
      `benchmark/evidence.json#/rows/<percent-encoded-token>`를 사용한다. source
      token도 동일하게 source key에 RFC 6901 escape 후 percent-encoding을
      적용하며, row/source key 모두 ASCII 정렬과 exact key derivation을 사용한다.
      token은
      containing metric row_key 또는 non-metric evidence_key에 `~→~0`, `/→~1`
      escape를 적용한 뒤 UTF-8 unreserved 외 byte를
      uppercase `%HH`로 percent-encode한다. `evidence_sha256`는 pointer가 가리키는
      object를 canonical-json-v1 규칙(ASCII key sort, UTF-8, no whitespace,
      no trailing LF)으로 직렬화한 bytes의 SHA-256 lowercase 64 hex다. verifier는
      outer canonical hash 비교 전에 pointer resolve·object schema·digest를
      독립적으로 검사한다. golden mutation test는 (a) ref만 변경, (b) 다른
      valid row의 pointer로 cross-row swap, (c) object field만 변경, (d) digest만
      변경한 네 fixture에서 outer manifest/canonical hash를 다시 계산한 뒤에도
      containing row key에서 파생한 exact expected reference와 object digest를
      비교해 `EvidenceReferenceMismatch`로 각각 거부되는지 확인한다. 추가로
      referenced object의 `status`, `blocker_code`, `reproduction_command`와
      containing manifest row의 동일 필드를 exact-equal 비교하고, status별
      nullable 규칙을 적용한다. 같은 row의 status/code/command만 바꾼 mutation도
      outer hash를 다시 계산한 뒤 `EvidenceReferenceMismatch`로 거부되는지
      확인한다. source typed result의 stdout/stderr digest 또는 status/code/
      command만 바꾼 mutation도 outer hash를 다시 계산한 뒤 containing row와의
      exact equality 검증에서 `EvidenceSourceMismatch`로 거부되는지 확인한다.
      `evidence.json`의 rows key는 metric row와 non-metric gate row의 합집합이다.
      metric key는 기존 canonical `row_key`를 그대로 사용하고, non-metric key는
      `evidence-v1|<kind>|<mode>|<runner>|<percent-encoded-id>`를 같은 UTF-8
      percent-encoding 규칙으로 직렬화한다. authoritative applicability expansion은
      checked-in TSV와 다음 고정 집합의 Cartesian product로만 허용한다:
      `malformed-vectors.tsv`의 32개 vector 중 `all` 23개는
      `{NativeRust,XlangObject,ForyIdl}×runner=none`으로 69개,
      `runner` 9개는
      `{XlangObject,ForyIdl}×{rust,go,kotlin,java,python}`으로 90개를
      전개해 malformed evidence를 정확히 159개로 만든다. `all`/`runner`가
      아닌 mode/runner 조합은 `N/A`로만 기록하고 evidence key를 생성하지
      않는다.
      evolution은 각 compatible mode의 `{fixture×change×direction}=48행`,
      두 mode 합계 96행으로 고정하고, reference는 세 mode×runner=none의
      12행, precedence는 세 mode×
      runner=none의 17 stage, security는
      `{NativeRust,rust}∪({XlangObject,ForyIdl}×{rust,go,kotlin,java,python})`
      각각에 5 probe를 전개한다. 따라서 non-metric inventory는
      `NativeRust=49`, `XlangObject=162`, `ForyIdl=162`, compatible aggregate
      `XlangObject∪ForyIdl=324`, generation 전체 unique union `373`개다.
      manifest와 CSV의 metric row key,
      evolution/malformed/reference/precedence/security evidence key의 union이
      `evidence.json.rows`와 정확히 같아야 하며, 누락·추가·중복 key mutation은
      `EvidenceInventoryMismatch`로 실패한다. per-mode manifest는
      `expected_metric_rows`, `observed_metric_rows`,
      `expected_evidence_keys`, `observed_evidence_keys`를 함께 기록하고,
      aggregate/generation은 이를 합산한 inventory digest를 기록한다.
      모든 evidence object는 `status == containing row_status`를 강제한다.
      `PASS`는 exit_code=0, stdout/stderr digest non-null, blocker_code=null을
      요구한다. metric row의 PASS/FAIL은 manifest metric columns를 각각
      non-null/실패 상태로 검증하고, non-metric gate row는 `source_ref`가
      가리키는 typed gate result와 exact expected outcome을 검증한다. `FAIL`은
      실행된 command의 exit_code 또는 typed failure와 두 stream digest
      non-null을, `BLOCKED`는 metric null,
      blocker_code·source_ref·reproduction_command·관측된 stream digest
      non-null을 요구한다. 이 nullable/status 규칙을 만족하지 않는 object는
      outer hash 검증 전 `EvidenceStatusMismatch`로 거부한다.
- [ ] `SUCCESS`는 staging에서 먼저 `create_new`로 고정 bytes `SUCCESS\n`를
      만들고, 그 bytes를 canonical hash input에 포함한다. hash·row·redaction·
      supply-chain gate 후 staging의 marker bytes를 다시 비교한 다음 directory
      전체를 publish한다. publish 전후 marker를 수정하거나 새로 생성하지
      않으며, reader는 fixed bytes를 다시 검증한다. 따라서 `SUCCESS`가 hash
      계산 뒤에 생겨 canonical digest가 달라지는 순서를 허용하지 않는다.
- [ ] `MANIFEST.json`은 다음 필드를 필수로 한다: `schema_version`, `run_id`,
      `source_commit`, `mode`, `mode_status`, `expected_rows`,
      `observed_rows`, `expected_metric_rows`, `observed_metric_rows`,
      `expected_evidence_keys`, `observed_evidence_keys`, `row_key`, `rows[]`,
      `evidence_rows[]`, `source_hashes`, `config_tuple`,
      `budget`, `manifest_hash`, `canonical_hash`, `blocker_code`,
      `reproduction_command`, `redaction_sweep`, `supply_chain_evidence`,
      `quarantine_receipt`. per-mode manifest의 `rows[]`는 metric row의
      status·metric 또는 null·blocker·reproduction command·evidence ref를
      구조화하고, `evidence_rows[]`는 non-metric gate row의 key/status/source
      binding을 구조화한다. aggregate/generation manifest는 이를 `modes[]`와
      `child_manifest_hashes`로 대체한다. `canonical_hash`는
      자기 자신을 제외한다. `row_status=BLOCKED`이면 모든 metric이 null이고
      `blocker_code`, sanitized relative `reproduction_command`,
      `evidence_ref`, `evidence_sha256`가 non-null이어야 한다.
      `evidence_ref`는 generation-root 상대의 고정 JSON-pointer
      `benchmark/evidence.json#/rows/<percent-encoded-token>`만 허용하고
      absolute/temp path와 fragment 이외의 외부 receipt 경로는 거부한다. token은
      canonical row key에 RFC 6901 token escape(`~→~0`, `/→~1`)를 먼저 적용한
      뒤 UTF-8 bytes를 URI fragment의 unreserved(`[A-Za-z0-9._~-]`) 외에는
      uppercase `%HH`로 percent-encode한다(`|`→`%7C`, `%`→`%25`). verifier는 pointer가 가리키는
      canonical evidence object의 SHA-256이 `evidence_sha256`와 일치하는지
      publication 전후 read-back하고, pointer·evidence object·digest 중 하나만
      바꾼 mutation test를 실패시킨다. `mode_status=BLOCKED`는 모든 expected
      metric/evidence key가 동일 `blocker_code`의 `BLOCKED`로 materialize되고
      `PASS`/`FAIL` key가 하나도 없는 경우에만 허용한다. expected key가
      누락되거나 `PASS`/`FAIL`이 섞이거나 blocker code가 다르면
      `mode_status=FAIL`로 고정하고 PASS publish를 금지한다. `QUARANTINED`는 staging/receipt 전용이고 final
      published artifact의 row 또는 mode status로 허용하지 않는다.
      per-mode manifest는 이 `rows[]` schema를 사용한다. aggregate와
      generation index는 `rows[]` 대신 `modes[]`/`child_manifest_hashes`를
      사용하고 `mode="aggregate"` 또는 `mode="generation"`으로 구분한다.
      metric/evidence rows가 모두 PASS이면 PASS, global capability gate가
      실패해 모든 expected metric/evidence key를 동일 blocker로 BLOCKED materialize하면
      BLOCKED, 그 밖에 하나라도 FAIL 또는 BLOCKED가 섞이면 FAIL로 고정한다.
      raw sample의 `QUARANTINED`는 staging에서만 허용하며 해당 row를
      `BLOCKED_QUARANTINED_SAMPLE`(metric null)로 변환한 뒤 mode status 규칙을
      적용한다. final `raw-samples.ndjson` projection에서는 QUARANTINED sample
      line을 제거하고 대응하는 sanitized quarantine receipt만 남기며, final
      generation tree와 canonical allowlist에는 `status=QUARANTINED`가 남지
      않는지 verifier가 exact-scan한다.
- [ ] `fory-0.5.4-xlang.manifest.json`, `fory-0.5.4-idl.manifest.json`,
      `fory-0.5.4-rust.manifest.json`은 각각 단일 mode와
      `mode_status`/`blocker_code`를 소유한다. aggregate
      `fory-0.5.4-cross-language.manifest.json`은 `mode="aggregate"`와
      `modes[]=[{mode,manifest_path,manifest_hash,expected_rows,
      observed_rows,expected_metric_rows,observed_metric_rows,
      expected_evidence_keys,observed_evidence_keys,mode_status}]`를
      사용한다. aggregate `expected_metric_rows=600=300(XlangObject)+300(ForyIdl)`이며
      `expected_evidence_keys`는 두 compatible mode의 evolution/malformed/
      reference/precedence/security inventory union으로 exact materialize한다.
      native 16 metric rows와 그 mode의 non-metric inventory는 별도 manifest다.
      aggregate `mode_status`는 child에 `FAIL`이 하나라도 있으면 `FAIL`,
      그렇지 않고 `BLOCKED`가 있으면 `BLOCKED`, 모두 PASS이면 PASS로
      결정한다.
- [ ] generation root의 `MANIFEST.json`은 `mode="generation"`,
      `mode_status`, `expected_metric_rows=616`, `observed_metric_rows=616`,
      sorted unique `expected_evidence_keys`와 `observed_evidence_keys`를
      exact-equal로 기록하고 observed inventory digest를 manifest paths와
      함께 가진다. generation evidence key set은
      `unique(NativeRust ∪ XlangObject ∪ ForyIdl)`이며 정확히 373개이고,
      aggregate manifest의 key set은
      `unique(XlangObject ∪ ForyIdl)`이며 정확히 324개다. aggregate key set을
      generation에 다시 append하지 않으며, 각 key는 한 번만 canonicalize한다.
      `child_manifest_hashes`에는 세 per-mode hash만 넣고 aggregate manifest
      hash는 넣지 않는 index다. 이 index는 aggregate manifest의 hash를
      역참조하지 않아 canonical hash dependency cycle을 만들지 않는다.
      generation `mode_status`는 child에 `FAIL`이 하나라도 있으면 `FAIL`,
      그렇지 않고 `BLOCKED`가 하나라도 있으면 `BLOCKED`, 모두 PASS이면
      PASS로 결정하며 `manifest_hash`/`canonical_hash`는 generation index 자기
      projection에서 omit한다. 이 aggregation 대상은 NativeRust·XlangObject·
      ForyIdl 세 per-mode status뿐이며, duplicate `cross-language` aggregate
      status는 다시 세지 않는다.
- [ ] `quarantine_receipt`는 staging에서는 `status=QUARANTINED`,
      `reason`, `source_hashes`, `payload_digests`, `permission=0600`,
      `retention`, `cleanup_command`, `redaction_sweep`, `created_at`을 가진다.
      최종 manifest에서는 quarantine가 없으면 `quarantine_receipt=null`로
      기록하고, quarantine가 있었지만 final evidence로 승격할 때는
      `status=BLOCKED`인 sanitized receipt로 변환한다. 따라서 final
      generation tree에는 `status=QUARANTINED`가 남지 않고, verifier가
      `null|BLOCKED`만 허용한다. 승격된 receipt도 `reason`, source/payload
      digest, `permission=0600`, `retention`, `cleanup_command`,
      `redaction_sweep`, `created_at`과 연결된 `evidence_key`/`evidence_ref`를
      모두 가져야 하며, publication 실패 시 `SUCCESS`를 만들지 않고 이전
      pointer와 sanitized BLOCKED receipt만 보존한다. `SUCCESS`는 고정 문자열 `SUCCESS\n`이며
      payload/secret/환경변수/절대 경로를 포함하지 않는다.

## Task 6: schema evolution·trust·운영 판정

- [ ] compatible mode에서 field add/remove/default/reorder를 writer→reader와
      reader→writer 방향별로 `evolution-v1-v2.tsv`의 exact vector를 실행하고,
      unsupported behavior도 명시한다. `compatible`/reference tracking 값과
      schema revision은 run manifest에서 고정한다.
- [ ] reference/shared/circular fixture의 지원 범위, cycle/amplification 비용,
      mode별 차이를 별도 표로 기록한다. `reference-vectors.tsv`의 기대값은
      조건 없이 NativeRust `reference_shared=PASS_REQUIRED`,
      NativeRust `reference_circular=PASS_REQUIRED`,
      XlangObject와 ForyIdl의 shared/circular encode/decode 모두
      `BLOCKED_REFERENCE_POLICY`로 고정한다. 실행 capability가 더 넓어도
      이 계획의 기대값을 조용히 완화하지 않는다. NativeRust가 승인 설계의
      circular identity를 충족하지 못하면 `BLOCKED_API_UNSUPPORTED`와
      source-backed evidence를 남기고 설계 repair로 되돌린다.
- [ ] size/depth/reference/record/decoded/output/temp budget, registration
      allowlist, namespace, cache miss/rebuild/rollback trigger, raw payload
      redaction을 negative test와 report에 연결한다. `PASS|FAIL|BLOCKED|
      QUARANTINED` 상태 외의 `UNKNOWN` security evidence는 adoption blocker다.
- [ ] decoded budget은 사후 크기 관측만으로 통과시키지 않는다. wire header/
      schema metadata preflight와 bounded counting reader/child memory limit로
      `max_decoded_bytes=64 MiB`·depth·reference·record budget을 decode 전에
      거부한다. Fory API 또는 실행 플랫폼이 preflight/child limit을 보장하지
      못하면 `XlangObject=300`, `ForyIdl=300`, `NativeRust=16`의 해당 decode
      row 전체를 `BLOCKED_DECODE_BUDGET_UNENFORCED`로 materialize하고 final
      publish를 금지한다. capability 증거가 일부 row에만 있으면 mode 전체를
      차단하며 partial PASS를 허용하지 않는다.
- [ ] `trusted/internal`과 `untrusted/external` input을 분리하고, parser
      panic 없음만으로 PASS하지 않는다. sentinel secret이 typed error,
      `Display`/`Debug`/`source()`, stdout/stderr, CSV/Markdown/raw ledger,
      `MANIFEST.json`, `SUCCESS`, quarantine receipt, generated source,
      command/environment 기록, panic/backtrace에 남지 않는 전면
      redaction sweep를 요구한다. receipt-only 원문 provenance와 private
      `TMPDIR` 경로는 final generation으로 승격하지 않고, redacted
      projection만 allowlist에 포함한다.
- [ ] maintenance risk ledger에 upstream release cadence, issue/PR activity,
      license/owner, Rust crate release, language runtime/compiler provenance와
      확인일을 기록한다.
- [ ] Task 5의 provisional staging은 이 Task의 trust/evolution/negative
      evidence와 row manifest가 모두 PASS 또는 정확한 FAIL/BLOCKED로
      정리된 뒤에만 final artifact로 승격한다. `QUARANTINED` payload는
      VCS에 복사하지 않고 digest·metadata·sanitized failure receipt만
      보존한다.

## Task 7: 문서와 reader-facing 사용법

- [ ] `benchmark/fory-evaluation/README.md`와 `README.ko.md`에 설치 전제,
      exact command, expected artifact, `BLOCKED`/`FAIL` 해석, cleanup과
      production 비목표를 설명한다.
- [ ] root `README.md`, `README.ko.md`, `WIP.md`에 Issue #115의 평가 범위,
      Fory default 미채택, `0.5.5` cross-repository benchmark와의 경계를
      동기화한다.
- [ ] `docs/research/2026-12-14-fory-cross-language-evaluation.md`에
      maturity/version/MSRV/features/maintenance risk, 후보 비교, matrix,
      benchmark, trust, schema evolution, 선택/defer 결론을 기록한다.
- [ ] reader-facing 문서에서 production adapter가 구현되었다고 오해할 표현,
      Fory가 Protobuf/Avro를 대체한다는 표현, benchmark 수치의 global ranking
      표현을 제거한다.

## Task 8: 통합 검증과 gate evidence

- [ ] Rust quality gate를 하나의 self-contained script로 실행한다. 시작 시
  full `SOURCE_COMMIT=$(git rev-parse HEAD)`를 고정하고
  `git status --porcelain`, `git diff --quiet`, `git diff --cached --quiet`가
  모두 빈 결과인지 확인한다. dirty tree 또는 HEAD read-back mismatch이면
  fail-closed하며 수치를 생성하지 않는다. `source_commit`에는 short SHA가
  아닌 이 full SHA를 기록한다. `RUN_ID`는
  unique staging directory basename인 UTC
  `YYYYMMDDTHHMMSSZ-<git-short-head>-<six-char-random-suffix>`이고,
  `RUN_DIR`은 repository 내부 `target/fory-runs/$RUN_ID`로 path-guard하며,
  모든 `$RUN_ID`/`$RUN_DIR` 참조보다 먼저 초기화한다. benchmark와 fresh
  Postcard baseline은 동일 `--release`, locale, fixture iteration/sample,
  platform에서 실행하고 paired order를 manifest에 보존한다.

  ```bash
  set -euo pipefail
  REPO_ROOT="$(git rev-parse --show-toplevel)"
  test -f "$REPO_ROOT/Cargo.toml"
  test -f "$REPO_ROOT/docs/benchmark/serialization-fixtures.tsv"
  test "$(git branch --show-current)" = "feat/issue-115-fory-evaluation"
  cd "$REPO_ROOT"
  SOURCE_COMMIT="$(git rev-parse HEAD)"
  test -z "$(git status --porcelain)" && git diff --quiet && git diff --cached --quiet
  export LC_ALL=C
  export LANG=C
  umask 077
  if test -e "$REPO_ROOT/target"; then
    test -d "$REPO_ROOT/target" && test ! -L "$REPO_ROOT/target"
  else
    mkdir -m 700 "$REPO_ROOT/target"
  fi
  test ! -L "$REPO_ROOT/target" || { echo 'target symlink' >&2; exit 1; }
  TARGET_UID="$(stat -f '%u' "$REPO_ROOT/target" 2>/dev/null || stat -c '%u' "$REPO_ROOT/target")"
  test "$TARGET_UID" = "$(id -u)"
  RUN_STEM="$(date -u +%Y%m%dT%H%M%SZ)-$(git rev-parse --short HEAD)"
  PRIVATE_DIR_HELPER="$REPO_ROOT/benchmark/fory-evaluation/scripts/create_private_dir_nofollow.py"
  test -x "$PRIVATE_DIR_HELPER"
  python3 "$PRIVATE_DIR_HELPER" --ensure-parent "$REPO_ROOT/target" \
    --name fory-runs --mode 700 --owner "$(id -u)" --hold-dirfd
  test -d "$REPO_ROOT/target/fory-runs" && test ! -L "$REPO_ROOT/target/fory-runs" && \
    test "$(stat -f '%Lp' "$REPO_ROOT/target/fory-runs" 2>/dev/null || stat -c '%a' "$REPO_ROOT/target/fory-runs")" = 700
  RUN_DIR="$(python3 "$PRIVATE_DIR_HELPER" --parent "$REPO_ROOT/target/fory-runs" \
    --prefix "$RUN_STEM" --mode 700 --owner "$(id -u)" --hold-dirfd)"
  RUN_ID="$(basename "$RUN_DIR")"
  test -d "$RUN_DIR" && test ! -L "$RUN_DIR" && test "$(stat -f '%Lp' "$RUN_DIR" 2>/dev/null || stat -c '%a' "$RUN_DIR")" = 700
  test "$(git rev-parse HEAD)" = "$SOURCE_COMMIT"
  python3 "$PRIVATE_DIR_HELPER" --parent "$RUN_DIR" --name baseline --mode 700 --owner "$(id -u)" --hold-dirfd
  TMP_DIR="$(python3 "$PRIVATE_DIR_HELPER" --parent "$RUN_DIR" --name tmp --mode 700 --owner "$(id -u)" --hold-dirfd)"
  export TMPDIR="$TMP_DIR"
  test -d "$TMPDIR" && test ! -L "$TMPDIR"
  {
    printf 'source_commit=%s\n' "$SOURCE_COMMIT"
    printf 'locale=%s\n' "$(locale)"
    printf 'runtime_encoding=UTF-8\n'
    printf 'rustc='; rustc -Vv
    printf 'cargo='; cargo -V
    printf 'git='; git version
    printf 'kernel='; uname -srm
    case "$(uname -s)" in
      Darwin) sysctl -n hw.model hw.ncpu hw.memsize ;;
      Linux) lscpu --json ;;
      MINGW*|MSYS*|CYGWIN*) printf 'platform=Windows\n' ;;
      *) printf 'platform=unsupported\n' ;;
    esac
    case "$(uname -s)" in
      MINGW*|MSYS*|CYGWIN*) printf 'allowlisted_env=PATH,LANG,LC_ALL,TMPDIR,TEMP,TMP\n' ;;
      *) printf 'allowlisted_env=PATH,LANG,LC_ALL,TMPDIR\n' ;;
    esac
    printf 'PATH_SHA256=%s\n' "$(printf '%s' "${PATH:-}" | shasum -a 256 | awk '{print $1}')"
    printf 'LANG=%s\nLC_ALL=%s\nTMPDIR_POLICY=private-run-dir\n' "${LANG:-}" "${LC_ALL:-}"
  } > "$RUN_DIR/provenance-environment.txt"
  TARGET_TRIPLE="$(rustc -vV | awk '/^host:/{print $2}')"
  export SOURCE_DATE_EPOCH="$(git show -s --format=%ct "$SOURCE_COMMIT")"
  export CARGO_BUILD_TARGET="$TARGET_TRIPLE"
  export CARGO_INCREMENTAL=0
  export CARGO_PROFILE_RELEASE_DEBUG=0
  export CARGO_PROFILE_RELEASE_INCREMENTAL=false
  export RUSTFLAGS='-C debuginfo=0'
  test -f "$REPO_ROOT/benchmark/fory-evaluation/provenance/expected-runner-digests.json"
  LINKER_PATH="$(python3 benchmark/fory-evaluation/scripts/verify_build_tuple.py \
    --ledger "$REPO_ROOT/benchmark/fory-evaluation/provenance/expected-runner-digests.json" \
    --target "$TARGET_TRIPLE" --print-linker)"
  TARGET_ENV_KEY="$(printf '%s' "$TARGET_TRIPLE" | tr '[:lower:]-' '[:upper:]_')"
  if test "$LINKER_PATH" = default-rustc-linker; then
    unset "CARGO_TARGET_${TARGET_ENV_KEY}_LINKER"
    LINKER_SHA256=default-rustc-linker
  else
    test -x "$LINKER_PATH"
    export "CARGO_TARGET_${TARGET_ENV_KEY}_LINKER=$LINKER_PATH"
    LINKER_SHA256="$(shasum -a 256 "$LINKER_PATH" | awk '{print $1}')"
  fi
  printf 'target_triple=%s\nSOURCE_DATE_EPOCH=%s\nlinker_sha256=%s\n' \
    "$TARGET_TRIPLE" "$SOURCE_DATE_EPOCH" "$LINKER_SHA256" \
    >> "$RUN_DIR/provenance-environment.txt"
  python3 benchmark/fory-evaluation/scripts/verify_build_tuple.py \
    --ledger "$REPO_ROOT/benchmark/fory-evaluation/provenance/expected-runner-digests.json" \
    --rustc rustc --cargo cargo --target "$TARGET_TRIPLE" --linker "$LINKER_PATH" \
    --source-date-epoch "$SOURCE_DATE_EPOCH" --rustflags "$RUSTFLAGS"
  cargo build -p serialization-benchmark --release --locked --offline --target "$TARGET_TRIPLE" --no-default-features --features postcard
  cargo build -p fory-evaluation --release --locked --offline --target "$TARGET_TRIPLE"
  BIN_ROOT="$REPO_ROOT/target/$TARGET_TRIPLE/release"
  POSTCARD_BIN="$BIN_ROOT/serialization-benchmark"
  FORY_BIN="$BIN_ROOT/fory-evaluation"
  test -x "$POSTCARD_BIN" && test -x "$FORY_BIN"
  POSTCARD_SHA="$(shasum -a 256 "$POSTCARD_BIN" | awk '{print $1}')"
  FORY_SHA="$(shasum -a 256 "$FORY_BIN" | awk '{print $1}')"
  test -f "$REPO_ROOT/benchmark/fory-evaluation/provenance/expected-runner-digests.json"
  python3 benchmark/fory-evaluation/scripts/verify_runner_digest_ledger.py \
    --ledger "$REPO_ROOT/benchmark/fory-evaluation/provenance/expected-runner-digests.json" \
    --binary "$POSTCARD_BIN" --binary "$FORY_BIN"
  BASELINE_BEFORE="$(shasum -a 256 docs/benchmark/serialization-0.5.0-rust.csv)"
  python3 benchmark/fory-evaluation/scripts/exec_verified_handle.py \
    --binary "$POSTCARD_BIN" --expected-sha256 "$POSTCARD_SHA" -- \
    --setup-runs 3 --warmup 10 --samples 30 --timing-protocol canonical-v1 \
    --output "$RUN_DIR/baseline/serialization-0.5.0-rust.csv" \
    --report "$RUN_DIR/baseline/serialization-0.5.0-rust.md" \
    --raw-output "$RUN_DIR/baseline/serialization-0.5.0-rust.txt"
  test "$BASELINE_BEFORE" = "$(shasum -a 256 docs/benchmark/serialization-0.5.0-rust.csv)"
  test "$POSTCARD_SHA" = "$(shasum -a 256 "$POSTCARD_BIN" | awk '{print $1}')"
  test "$FORY_SHA" = "$(shasum -a 256 "$FORY_BIN" | awk '{print $1}')"
  cargo fmt --all --check
  python3 benchmark/fory-evaluation/scripts/exec_verified_handle.py \
    --binary "$FORY_BIN" --expected-sha256 "$FORY_SHA" -- \
    --run-id "$RUN_ID" --stage "$RUN_DIR" \
    --max-generation-wall-time-ms 1800000
  cargo test -p fory-evaluation --locked
  cargo test -p fory-evaluation --locked --test matrix -- --exact expected_matrix_cardinality
  cargo test -p fory-evaluation --locked canonical_hash_golden
  cargo test -p serialization-benchmark --locked timing_protocol
  cargo test --workspace --locked
  cargo clippy -p fory-evaluation --all-targets --all-features --locked -- -D warnings
  cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
  cargo doc -p fory-evaluation --no-deps --locked
  git diff --check
  ```

  위 POSIX shell gate를 사용할 수 없는 Windows에서는 동일한 단계 전체를
  checked-in `benchmark/fory-evaluation/scripts/run_windows.ps1`가 수행한다.
  정확한 호출은 `pwsh -NoProfile -File
  benchmark/fory-evaluation/scripts/run_windows.ps1 --run-id "$RUN_ID" --stage
  "$RUN_DIR" --target-from-ledger`이며, helper가
  `expected-runner-digests.json`에서 target triple·linker·`SOURCE_DATE_EPOCH`를
  읽어 검증하고 `TMPDIR`, `TEMP`, `TMP`를 run-private tmp directory로
  모두 설정한다. private directory handle, redacted provenance,
  `verify_build_tuple.py`, offline locked build, digest ledger,
  Job Object/AppContainer와 publication receipt를 동일한 schema로 생성한다.
  helper·PowerShell·API proof가 없으면 전체 generation을
  `BLOCKED_PLATFORM_UNSUPPORTED`로 materialize하고 POSIX pathname fallback을
  사용하지 않는다.

  harness는 `runner_parallelism=min(64, configured_cap)`의 bounded queue로
  row를 스케줄하고 generation 시작부터 `1800 s` global monotonic deadline을
  강제한다. 각 child의 30초 budget과 queue/setup/verification 시간을 포함해
  deadline에 도달하면 아직 시작하지 않은 expected metric/evidence key와 이미
  시작했지만 kill/reap된 in-flight key를 모두
  `BLOCKED_GENERATION_DEADLINE`으로 exact materialize한다. in-flight key는
  parent가 관측한 exit signal/status, partial-or-empty(stdout/stderr는 빈
  stream도 SHA-256한다) digest, kill timestamp와 `evidence.sources`의
  typed result를 먼저 create한 뒤, 그 result를 가리키는 `source_ref`/
  `evidence_ref`를 기록하고 terminal 상태로 전이한다. 이 source는
  `kind=generation-deadline`, `mode=<mode>`, `runner=<runner>`,
  `id=<percent-encoded-row_key>`와
  `source_key=evidence-v1|generation-deadline|<mode>|<runner>|<percent-encoded-row_key>`,
  `status=BLOCKED`, `expected_result=BLOCKED_GENERATION_DEADLINE`,
  `observed_result=<exit-status-or-signal>`, `blocker_code=BLOCKED_GENERATION_DEADLINE`,
  두 stream digest를 exact하게 가진다.
  pre-kill raw sample line은 최종 `raw-samples.ndjson` projection에서 제거하고
  그 digest와 종료 정보만 sanitized receipt에 남긴다. 따라서 deadline 이후
  RUNNING key나 PASS metric이 남지 않고, 누락 row를 성공으로 축약하지 않는다.
  `generation_elapsed_ns`, concurrency, 시작/종료 attempt를
  manifest에 남기고 deadline 이후 child
  binary는 quality script가 앞서 `cargo build --release --locked --offline
  --target "$TARGET_TRIPLE"`한 absolute path만 사용하며 measurement loop에서
  compile/build/cache miss가 관측되면
  즉시 FAIL한다. Windows에서는 checked-in
  `benchmark/fory-evaluation/scripts/run_windows.ps1`를
  `pwsh -NoProfile -File ... --run-id "$RUN_ID" --stage "$RUN_DIR"`로
  실행하고, helper SHA-256·PowerShell version·Job Object/AppContainer
  operation receipt를 `benchmark/provenance/expected-runner-digests.json`과
  evidence에 결합한다. helper가 없거나 digest/API proof가 없는 플랫폼은
  `BLOCKED_PLATFORM_UNSUPPORTED` evidence와 expected inventory를 생성한다.
  단순 shell exit만으로 rows를 생략하거나 PASS로 승격하지 않는다.
  `create_private_dir_nofollow.py`는 bootstrap 단계에서 target/fory-runs와 각
  run/baseline/tmp parent를 `O_DIRECTORY|O_NOFOLLOW`/동등한 handle로 열어
  owner·mode·regular-directory를 확인하고, `openat`/동등한 exclusive create로
  child를 만든 뒤 생성 경로와 검증 receipt만 반환한다. helper subprocess가
  종료된 뒤에는 Fory Rust harness가 repository root에서 target/fory-runs/run/
  baseline/tmp까지 각 directory component를 다시 `O_DIRECTORY|O_NOFOLLOW`/동등한
  no-follow pinned dirfd chain으로 열고 owner·mode를 재검증하며, 이 chain을
  harness와 publication 완료까지 보유한다. `TMPDIR`은 이 chain의 `tmp` dirfd를
  통해서만 전달하고, Windows는 `TMPDIR`·`TEMP`·`TMP`가 모두 같은 private
  directory를 가리키는지 read-back한다. harness가 helper의 path 문자열만
  재사용하거나 dirfd chain을 확보하지 못한 경우는 허용하지 않고
  `BLOCKED_STAGING_PATH_UNPROVEN`으로 materialize한다. path-only `mktemp -d`와
  check-then-use fallback도 같은 blocker로 처리한다.

  baseline output은 기존 `docs/benchmark/serialization-0.5.0-rust.csv`와
  경로·checksum을 비교해 source artifact가 변경되지 않았음을 확인한다.
  baseline preflight 자체는 source 보존 확인을 위해 먼저 실행하지만 ranking용
  paired measurement는 `pair_scope=NativeRustSerialization`인 12행만 canonical
  row ordinal 짝수에서 `baseline→Fory`, 홀수에서 `Fory→baseline` 순서를 적용한다.
  각 pair의 `pair_id`, `execution_order`, environment capture와
  `protocol_overhead_ns`를 manifest에 기록하고, 두 순서의 pair가 모두
  수집되지 않으면 `BLOCKED_ORDER_BIAS`로 남긴다. cross-language 600행과
  NativeRust reference 4행은 비교 pair가 아니므로 `N/A`로 검증한다. 다섯 언어 runner도 각자의
  locked/offline command와 위 `LC_ALL=C`/`LANG=C` sanitized environment로
  실행하고, timeout/kill/reap 후 exit code를 확인한다.

- [ ] production boundary를 검증한다.

  ```bash
  cargo tree -p bluetape-rs --all-features -e features --locked
  cargo metadata --format-version 1 --locked --no-deps
  ```

  다음 fail-fast assertion으로 root와 focused production package 모두에
  `fory` edge가 없음을 machine-check한다.

  ```bash
  set -euo pipefail
  if cargo tree -p bluetape-rs --all-features -e features --locked | rg -n '\bfory\b'; then
    echo 'unexpected fory edge in production graph' >&2
    exit 1
  fi
  if cargo metadata --format-version 1 --locked --no-deps \
      | jq -e '[.packages[] | select(.name == "bluetape-rs" or .name == "bluetape-rs-serialization")
               | .dependencies[]? | select(.name == "fory")] | length > 0' >/dev/null; then
    echo 'unexpected direct fory dependency in production metadata' >&2
    exit 1
  fi
  ```
- [ ] 언어별 runner의 version/lockfile/command와 matrix row count를 report와
      raw artifact에 대조한다.
- [ ] cross-language CSV의 `--expected-rows 600`은
      `mode in {XlangObject,ForyIdl}`의 `same=60 + cross=240`에만 적용한다.
      native Rust CSV는 canonical six fixture encode/decode 12 rows와
      reference/shared·circular 4 rows, 총 16 rows의 별도 manifest assertion을
      사용하며 cross-language 600에 합산하지 않는다.
- [ ] verifier는 다음 명령을 각각 실행한다: `verify_artifacts.py
      --manifest fory-0.5.4-xlang.manifest.json --mode XlangObject
      --expected-rows 300`, `verify_artifacts.py
      --manifest fory-0.5.4-idl.manifest.json --mode ForyIdl
      --expected-rows 300`, `verify_artifacts.py
      --manifest fory-0.5.4-cross-language.manifest.json
      --modes XlangObject,ForyIdl --expected-rows 600`,
      `verify_artifacts.py --manifest fory-0.5.4-rust.manifest.json
      --mode NativeRust --expected-rows 16`, 그리고 aggregate check
      `expected_metric_total=616 (600+16)`와 non-metric evidence inventory
      exact-set을 함께 검증한다. mode별 300 blocked rows와 native 16 rows를
      별도 status로 검증해 aggregate count만으로 partial evidence가 통과하지
      않게 한다. `--require-evidence-inventory`
      `benchmark/fory-evaluation/evidence-inventory-v1.json`은 위의 고정 mode/runner expansion 규칙과
      checked-in TSV를 읽어 expected key를 직접 생성하며, scalar count를
      인자로 받아 추정하지 않는다. manifest/evidence의 expected·observed
      metric/evidence counts와 source/status binding이 모두 exact-equal이어야
      한다.
- [ ] `MANIFEST.json`은 `schema_version`, `run_id`, `source_commit`,
      `mode`, `mode_status`, `expected_rows`, `observed_rows`,
      `expected_metric_rows`, `observed_metric_rows`, `expected_evidence_keys`,
      `observed_evidence_keys`, `row_key`, `rows[]`, `evidence_rows[]`(per-mode) 또는 `modes[]`/`child_manifest_hashes`
      (aggregate/generation), `source_hashes`, `config_tuple`, `budget`,
      `manifest_hash`, `canonical_hash`,
      `blocker_code`, `reproduction_command`, `redaction_sweep`,
      `supply_chain_evidence`, `quarantine_receipt`를 필수로 한다. 전체 mode
      `BLOCKED` 시에도 expected rows를 materialize하고
      `observed_rows=expected_rows=expected_metric_rows=observed_metric_rows`로
      기록하고, `observed_evidence_keys`는 `expected_evidence_keys`와 exact
      equal이어야 한다. `row_status=BLOCKED`는
      metric null·blocker code non-null·sanitized relative command/evidence
      ref·evidence_sha256 non-null을 모두 만족해야 하며, `mode_status=BLOCKED`는
      metric/evidence rows의 **모든** expected key가 동일 blocker code의
      `BLOCKED`이고 `PASS`/`FAIL` key가 전혀 없을 때만 허용한다. expected key가
      누락되거나 status가 섞이거나 blocker code가 다르면 `mode_status=FAIL`로
      고정한다. `QUARANTINED`는 staging과
      receipt에서만 허용한다.
- [ ] `python3 benchmark/fory-evaluation/scripts/verify_artifacts.py
      --stage "$RUN_DIR" --cross-rows 600 --native-rows 16
      --aggregate-total 616 --require-status PASS,FAIL,BLOCKED`
      로 위 per-mode manifest 명령을 재현하고 row uniqueness/cardinality,
      source/generated hash, payload digest, canonical artifact hash,
      report/raw parity와 `SUCCESS` marker를 검증한다. verifier는 published
      allowlist와 staging-only receipt를 exact-set 비교하고
      generation root의 `MANIFEST.json`, `benchmark/fixture-manifest-checksums.json`,
      `benchmark/evidence.json`, `benchmark/SUCCESS`가 존재하며 canonical hash에
      포함됐는지도 확인한다. verifier는 metric뿐 아니라 evolution/malformed/
      reference/precedence/security의 모든 evidence row에 대해 expected
      inventory key-set과 `evidence.json.rows`를 exact-equal 비교한다. 각 row의
      `status == row_status`, nullable/status 규칙, `evidence_ref`/
      `evidence_sha256`와 `source_ref`의 `sources` pointer를 다시 해석하고,
      ref·source object·evidence object·digest·누락/추가 key 단독 mutation을
      모두 거부한다. source pointer가 가리키는 typed result의
      key/status/expected/observed outcome과 canonical hash binding이
      exact하지 않으면 `EvidenceSourceMismatch`로 실패한다. pointer publisher는
      unlink/rebind/symlink adversarial race, no-replace primitive, rename 후
      parent fsync/FlushFileBuffers receipt를 verifier가 read-back하고,
      하나라도 없으면 `BLOCKED_POINTER_PUBLISH_UNPROVEN`으로 유지한다.
      `security-probes.tsv`의 network-denial·memory-limit 결과와 sandbox
      capability manifest도 read-back하며, deny/limit 증거가 `UNKNOWN`이거나
      `max_runner_memory_bytes` enforcement가 증명되지 않으면 관련 mode를
      PASS로 승격하지 않고 `BLOCKED`로 유지한다.
      trust/evolution/
      security evidence가 `UNKNOWN`이면 명령은 실패하고 final publish를
      금지한다.
- [ ] `node /Users/debop/.codex/skills/bluetape-writer/scripts/audit-korean-terms.mjs`
      를 변경된 한국어 문서에 실행하고 `find`/`rg` placeholder scan을 통과한다.
- [ ] 기존 0.5.0 artifact diff가 없고, 새 artifact의 SHA-256, source commit,
      report/raw parity를 read-back한다.
- [ ] publication layout은 `docs/.fory-generations/<run-id>/`를 immutable
      generation root로, `docs/fory-0.5.4.current`를 mode 0600 relative-pointer
      파일로 고정한다. pointer bytes는
      `.fory-generations/<run-id>\n`이며 reader는 이를 root에 join해
      `benchmark/`와 `research/` logical paths를 resolve한다. 따라서
      `docs/benchmark/fory-0.5.4-*`와 `docs/research/2026-12-14-...md`는
      pointer target 아래의 logical names이고, root에 직접 순차 복사하지 않는다.
- [ ] 모든 산출물은 먼저 immutable run-id staging directory에 쓰고, 고정
      `SUCCESS\n` candidate를 hash 전에 `create_new`로 만든다. redaction·row·
      supply-chain 검증 통과 후 canonical-hash field를 비운 manifest skeleton을
      `create_new`로 만들고, child/aggregate/generation hash를 계산한다.
      계산 후 hash fields만 omit 규칙에 따라 채우고 projection bytes가 변하지
      않았음을 재검증하며, 앞서 만든 SUCCESS bytes도 다시 비교한다. staging과
      target은 같은
      filesystem의 unique generation directory를 사용한다. generation parent와
      staging parent는 pointer parent와 동일한 no-follow pinned-dirfd rule을
      적용하고, parent handle이 없으면 publish를 차단한다.
      각 regular file write 후 file `fsync`, 각 staging directory의 children
      생성 후 directory `fsync`, generation directory의 no-replace rename 후
      generation parent `fsync`를 수행한 뒤 pointer를 교체한다.
      generation directory와 pointer file의 publication primitive를 분리한다.
      generation directory는 Linux
      `renameat2(RENAME_NOREPLACE)+fsync(dirfd)`, macOS
      `renameatx_np(RENAME_EXCL)+fsync(dirfd)`, Windows는 같은 volume임을
      handle로 확인한 **populated staging directory 자체**를 source directory
      handle로 열고 `SetFileInformationByHandle(FileRenameInfoEx,
      FILE_RENAME_FLAG_POSIX_SEMANTICS)`를 호출한다. 이때
      `FILE_RENAME_INFO.RootDirectory=parent_handle`와 단일 relative
      `FileName=<final-component>`을 사용하고, Windows no-replace 계약은
      `FILE_RENAME_FLAG_REPLACE_IF_EXISTS`를 설정하지 않는 것으로 고정한다.
      owner-only pinned parent의 아직 존재하지 않는 final path로 이동한 뒤
      parent handle `FlushFileBuffers`로 고정한다. 이동 후 source/destination
      run-id·canonical digest를 exact read-back하며, destination이 이미 있거나
      source/destination handle·volume·durability receipt를 증명하지 못하면
      empty-directory 생성이나 copy fallback을 사용하지 않고
      `BLOCKED_POINTER_PUBLISH_UNPROVEN`으로 남긴다. pointer file 교체는
      Linux/macOS의 같은 pinned dirfd `renameat`와 parent `fsync`, Windows
      temp handle을 `SetFileInformationByHandle(FileRenameInfoEx,
      FILE_RENAME_FLAG_REPLACE_IF_EXISTS|FILE_RENAME_FLAG_POSIX_SEMANTICS)`로
      교체한다. 이 호출도 `FILE_RENAME_INFO.RootDirectory=parent_handle`와
      단일 relative `FileName=<pointer-name>`을 사용해 owner-only pointer
      path에만 결속하고 parent handle `FlushFileBuffers`를
      수행한다. 각 primitive/API와 receipt는
      platform support matrix에 exact하게 기록하고, directory no-replace,
      pointer replace 또는 durability proof가 없는 platform은
      `BLOCKED_POINTER_PUBLISH_UNPROVEN`으로 남긴다. pointer parent directory는
      `O_DIRECTORY|O_NOFOLLOW`/동등한 pinned handle로 먼저 열고, 임시 pointer
      이름은 POSIX에서 그 dirfd의 `openat(O_CREAT|O_EXCL|O_NOFOLLOW,0600)`로,
      Windows에서 `NtCreateFile`의 `OBJECT_ATTRIBUTES.RootDirectory=parent_handle`,
      `CreateDisposition=FILE_CREATE`,
      `CreateOptions=FILE_NON_DIRECTORY_FILE|FILE_OPEN_REPARSE_POINT`와
      `FileAttributeTagInfo` reparse-point 거부로 생성한다. `NtCreateFile`은
      parent path를 다시 해석하지 않고 pinned handle 아래에서만 이름을
      생성하며, `STATUS_OBJECT_NAME_COLLISION`은 no-replace 실패로 기록한다.
      이 exact root-handle/API/flag proof가 없는 platform은
      `BLOCKED_POINTER_PUBLISH_UNPROVEN`으로 남긴다.
      임시 파일을 경로로 다시 열지 않고
      `fstat`로 regular file·mode 0600을 확인한 뒤 write/fsync하고, owner-only
      (0700) pointer directory와 interprocess writer lock
      (`flock`/Windows mutex/equivalent)를 rename 완료까지 유지한다. lock
      acquisition 및 adversarial unlink/rebind/symlink race probe를 통과한
      경우에만 POSIX의 같은 pinned dirfd `renameat` 또는 Windows의 검증된
      source handle `SetFileInformationByHandle(FileRenameInfoEx)` atomic replace로
      교체한다. lock/owner proof 또는 race probe가 없으면
      `BLOCKED_POINTER_PUBLISH_UNPROVEN`이며 기존 pointer를 보존한다. pointer content는 정확히
      한 개의 terminal `LF`를 포함한 한 줄만 허용한다. rename 직후 pointer
      parent dirfd를 다시 `fsync`/`FlushFileBuffers`하고 그 성공을 receipt에
      기록한다. reader는 pointer의 부모 및 generation
      path의 directory component를 `O_NOFOLLOW|O_DIRECTORY`/동등한 no-follow로
      열어 symlink 교체를 거부한다. pointer 자체는 `O_NOFOLLOW`만 사용해
      regular file·mode 0600인지 확인하고, bytes에서 정확히 하나의 terminal
      `LF`를 제거한 뒤 나머지 한 줄에 정규식
      `^\.fory-generations/[A-Za-z0-9._-]+$`를 적용한다. `<run-id>` component가
      `.` 또는 `..`이면 거부한다. generation을 `O_NOFOLLOW`/동등한 no-follow로
      열어 `SUCCESS` 및 canonical hash를 다시 검증한다. 개별 CSV/Markdown 파일을 target에
      순차 rename하지 않으며, 기존 generation/0.5.0 baseline은 no-overwrite로
      보존한다. 중단 시 이전 generation과 새 staging은 혼합되지 않는다.
      pointer 교체 전에는 이전 pointer bytes·generation path·digest를 owner-only
      recovery receipt에 고정한다. rename 후 parent fsync 또는 reader
      read-back이 실패하면 같은 lock/pinned dirfd와 검증된 primitive로 이전
      pointer bytes를 새 임시 파일에 다시 써서 atomic replace하고 parent
      fsync/read-back한다. rollback이 성공하면 새 generation을 sanitized
      `BLOCKED_POINTER_PUBLISH_UNPROVEN` quarantine receipt로 남기고 이전
      pointer를 복구한다. rollback 자체가 실패하면 성공을 보고하지 않고
      관측된 pointer/new-generation/old-generation digest를 모두 기록한
      `BLOCKED_POINTER_ROLLBACK_UNPROVEN` receipt를 남기며, 어느 pointer가
      durable한지 다시 read-back할 때까지 generation 삭제나 pointer 재시도를
      하지 않는다. 모든 실패 시 `SUCCESS`를 만들지 않고 기존 baseline은
      건드리지 않는다.
- [ ] Step 6-R 7-Tier local review와 Step 7-R post-PR review를 별도 receipt로
      기록한다. 각 review의 최신 통합 결과는 `P0=0, P1=0`이어야 한다.

## Task 9: PR 전후 delivery gate (side effect hold)

- [ ] 계획 승인·구현·검증이 끝난 뒤에만 Korean PR body와 `## DoD Status`를
      작성한다.
- [ ] PR 생성 전 exact branch/head, diff, tests, artifact inventory, issue
      linkage를 read-back한다.
- [ ] PR 생성은 사용자가 지정한 base/head 승인 후 수행하고, merge/tag/publish는
      별도 fresh approval 없이는 실행하지 않는다.
- [ ] PR head가 바뀌면 CI·review/thread·mergeability·exact head를 다시
      검증하고 Step 7-R을 재실행한다.

## Risk matrix와 rerun point

| ID | 위험 신호 | 완화 | rollback/rerun |
| --- | --- | --- | --- |
| R-01 | Fory Rust API 또는 MSRV compile 실패 | exact crate/docs probe, production graph 격리 | Fory package/runner만 되돌리고 BLOCKED source ledger 갱신 |
| R-02 | IDL compiler 또는 generated hash drift | expected source/signature/hash manifest, offline/locked install, remote import 금지 | IDL mode를 BLOCKED로 남기고 Rust native/xlang 관측과 분리 |
| R-03 | 언어 runtime/package version drift | per-run version command와 lockfile capture, sanitized no-network runner | 해당 directed row만 FAIL/BLOCKED, 전체 성공으로 대체하지 않음 |
| R-04 | malformed input resource amplification | parser 전 size cap, decoded/depth/reference/record/output/temp/time budget, exact negative vector | staged artifact를 QUARANTINED로 보존하고 sanitized receipt 후 negative suite부터 재실행 |
| R-05 | benchmark confounding | warm-up/setup/steady-state 10/30 protocol, release profile, same-env baseline, stable canonical hash | ranking을 보류하고 동일 조건으로 rerun |
| R-06 | production dependency leakage | Cargo feature/tree/metadata assertion | `Cargo.toml`/lockfile 변경 revert, benchmark package만 유지 |
| R-07 | raw payload 또는 secret 노출 | checked-in artifact에는 length/digest만, 0600 quarantine·sentinel redaction·atomic publish | payload quarantine은 폐기하고 digest/metadata/sanitized receipt만 남긴 뒤 rerun |
| R-08 | matrix 규모로 인한 partial evidence | explicit row inventory와 stop-on-missing rule | 누락 row를 BLOCKED로 기록하고 adoption 판단 중지 |

## Traceability

| 설계 acceptance | 계획 task | 증거 |
| --- | --- | --- |
| production graph 불변 | 1, 8 | Cargo tree/metadata, diff |
| native/xlang/IDL 비교 | 2, 3, 4 | mode runner, matrix CSV/raw |
| five-language compatibility | 4 | same-language/directed pair inventory |
| 0.5.0 size/throughput 비교 | 5 | same-env baseline, Fory CSV/report |
| error/config/reference/schema evolution | 2, 3, 6 | typed negative/evolution/reference matrix |
| trust/rollout/rollback | 2, 6, risk matrix | report, redaction/namespace evidence |
| 선택 또는 defer | 6, 7 | Korean research report와 후속 issue decision |

## Stop conditions

- Fory `1.7.8`, Rust MSRV, IDL compiler, language runtime version을 재현하지
  못하면 해당 mode를 `BLOCKED`로 남기고 다음 adoption 단계로 가지 않는다.
- required directed pair, evolution, malformed/trust row에 P0/P1이 있으면
  benchmark ranking과 production adoption을 중지한다.
- expected source/signature/generated hash, locked/offline install, no-network
  runner, resource budget 또는 redaction 증거가 `UNKNOWN`이면 `BLOCKED`로
  고정하고 artifact publish/adoption을 수행하지 않는다.
- provenance/fixture checksum/0.5.0 same-condition 증거가 없으면 수치를
  비교 완료로 보고하지 않는다.
- staging manifest·`SUCCESS` marker·canonical hash가 없거나 row
  cardinality/unique key가 어긋나면 결과는 `QUARANTINED`이며 partial CSV를
  성공으로 승격하지 않는다.
- production `Cargo.toml`, root feature graph, published metadata에 Fory가
  의도치 않게 들어가면 즉시 implementation을 멈추고 Task 1 gate로 돌아간다.
- native review, Step 6-R, Step 7-R, exact-head CI 또는 PR thread evidence가
  없으면 PR/merge/release side effect를 수행하지 않는다.

## 구현 완료 DoD

- [ ] benchmark-only `fory 1.7.8` package가 Rust 2024/MSRV에서 locked compile
      된다.
- [ ] six-fixture native/xlang/IDL evidence와 five-language matrix inventory가
      raw/CSV/report에 존재한다.
- [ ] malformed/trust/evolution/reference/size 결과가 ranking과 분리되어 있다.
- [ ] all required row가 PASS, FAIL 또는 정확한 BLOCKED와 재현 command를 가진다.
- [ ] six-fixture·two-mode matrix가 expected 600 metric rows와 unique key를
      만족하고, resource/supply-chain/redaction evidence가 UNKNOWN 없이
      final status `PASS|FAIL|BLOCKED`로 종결된다. `QUARANTINED`는 staging/
      receipt에만 존재하고 final artifact에는 남지 않는다.
- [ ] production crate/root facade/default feature graph와 0.5.0 baseline이
      변하지 않는다.
- [ ] 문서, report, lockfile, checksum, review receipt가 exact head에 함께
      read-back된다.
- [ ] `P0=0, P1=0`인 Step 3-R 및 이후 required review evidence가 있다.

## SPW writer DoD

| 항목 | 결과 | 근거 |
| --- | --- | --- |
| SPW-01 audience·purpose·evidence | PASS | 구현자, benchmark operator, reviewer를 독자로 지정하고 승인 spec·issue·worktree·exact head를 고정 |
| SPW-02 executable plan contract | PASS | dependency order, exact paths, commands, expected evidence, rollback, approval gate를 Task 1–9로 분리 |
| SPW-03 Korean technical register | PASS | 한국어 prose와 exact API/command/version token을 분리하고 reader-facing 문서 범위를 명시 |
| SPW-04 traceability | PASS | 설계 acceptance와 Task 1–9, risk matrix, stop condition을 직접 연결 |
| SPW-05 read-back | PASS | 최종 Markdown을 line-by-line read-back하고 placeholder/terminology/diff diagnostics를 실행 |
