# 0.5.5 cross-repository SerDe benchmark 수용 보고서

Issue #122의 수용 보고서다. 이 문서는 Issue #120이 고정한 fixture·manifest·scenario
계약과 Issue #121 runner가 생성한 산출물을 연결한다. 현재 checkout에서 검증된
Rust 결과는 공개 가능한 durable evidence로 보존하지만, Go/JVM/Fory 실행기가
없으므로 cross-language winner나 global serializer default를 선언하지 않는다.

## 결론

- Rust 네 가지 mapping은 모두 `accepted`이며 mapping마다 3회 repetition, 174개
  physical row, conformance/logical equality 통과를 기록했다.
- Rust-only 수치에서 `Postcard`는 median encoded bytes와 encode/decode/roundtrip
  비용이 가장 작았다. 따라서 Rust 내부 cache payload의 후보로 기록하지만,
  cross-language 또는 제품 전체의 기본값으로 승격하지 않는다.
- `Protobuf`는 이번 Rust 실행 결과에서 Postcard보다 큰 payload를 사용하지만 JSON보다 작은
  payload와 높은 encode/roundtrip throughput을 보여 schema-first 후보로 기록한다.
- `JSON`은 사람이 읽는 payload가 필요한 경우의 후보로 기록한다. 성능 우승이나
  global default를 의미하지 않는다.
- `Avro`는 median compressed bytes가 가장 작았지만 decode/roundtrip 비용이 가장
  높았다. 압축 저장 중심의 별도 후보일 뿐, 일반적인 request/cache default로
  추천하지 않는다.
- Go와 JVM의 계약 테스트 대상 checkout/runner가 없고, Rust Fory production
  adapter는 0.5.5 범위 밖이다. 이 세 row는 `blocked/unavailable`로 유지하며
  synthetic result를 만들지 않았다.

## 실행 조건과 provenance

| 항목 | 값 |
|---|---|
| 실행 대상 | `bluetape-rs` |
| commit | `289a6a513a5506115a1ae2456b058ac7b78ac79f` |
| dirty tree | `false` |
| OS/arch | `macos` / `aarch64` |
| CPU 식별자 | `Mac16,11` |
| Rust toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)` |
| runtime | Rust |
| compressor | zstd `0.13.3`, level `3` |
| fixture set | `serialization-cross-repo-0.5.5-v1` |
| manifest SHA-256 | `1d307af6d7108e764a5e3f2fa87eb1d038e558a36648fe5a7c885f82edca928e` |
| fixture source SHA-256 | `3d6b2ca9af171b9898fde66dd335b1e67030f8dc8f0520065dad604c4fca7527` |
| 반복 | mapping별 3회, repetition별 58 logical row / 174 physical row |
| 계측하지 않은 값 | allocation, allocation count, GC collection |

실행 명령은 mapping별로 동일한 계약을 사용했다.

```bash
cargo run -p serialization-benchmark --locked --features postcard -- \
  --contract-smoke --output-dir target/issue-122-serde-cross-repo-evidence/postcard
cargo run -p serialization-benchmark --locked --features json -- \
  --contract-smoke --output-dir target/issue-122-serde-cross-repo-evidence/json
cargo run -p serialization-benchmark --locked --features protobuf -- \
  --contract-smoke --output-dir target/issue-122-serde-cross-repo-evidence/protobuf
cargo run -p serialization-benchmark --locked --features avro -- \
  --contract-smoke --output-dir target/issue-122-serde-cross-repo-evidence/avro
```

위 명령의 결과는 저장소에 보존할 때 `docs/benchmark/serde-cross-repo-0.5.5/`
아래로 복사했으며, 복사 후 metadata의 raw path도 같은 durable 경로로 갱신했다.
실제 실행 시점은 `2026-12-20T17:05:57Z`부터 `2026-12-20T17:06:41Z` 사이였다.
각 mapping의 `metadata.json`, `COMPLETED.json`, `conformance.json`, `result.csv`,
`report.md`, repetition별 raw JSONL은 [durable artifact directory](serde-cross-repo-0.5.5/)
에서 확인할 수 있다.

## Rust accepted 결과

아래 값은 각 mapping의 `result.csv`에서 다섯 timed scenario에 대해 계산한
median이다. `encoded_bytes`와 `ns/op`는 낮을수록 좋고, throughput은 높을수록
좋다. correctness-only scenario에는 timing ranking을 적용하지 않았다.

| mapping | encoded bytes | encode ns/op | decode ns/op | roundtrip ns/op | roundtrip MiB/s | compressed bytes | compression ratio |
|---|---:|---:|---:|---:|---:|---:|---:|
| Postcard | 51 | 989.416 | 938.750 | 1,878.054 | 22.913 | 55 | 1.078431 |
| JSON | 131 | 3,638.000 | 2,682.666 | 6,411.436 | 19.383 | 110 | 0.839695 |
| Protobuf | 84 | 1,372.668 | 1,642.082 | 3,008.266 | 26.708 | 86 | 1.023810 |
| Avro | 2,899 | 110,897.666 | 748,011.416 | 859,364.678 | 3.234 | 662 | 0.226132 |

압축을 포함한 두 stage의 median은 다음과 같다.

| mapping | serialize→compress ns/op | serialize→compress MiB/s | decompress→decode ns/op | decompress→decode MiB/s |
|---|---:|---:|---:|---:|
| Postcard | 3,566.810 | 14.581 | 1,978.694 | 22.635 |
| JSON | 12,405.662 | 12.127 | 7,280.214 | 14.027 |
| Protobuf | 8,858.820 | 15.026 | 5,720.234 | 29.627 |
| Avro | 147,427.598 | 18.952 | 765,634.576 | 0.831 |

모든 mapping의 `result.csv` 174개 row는 runner 상태가 `accepted`였다. 그 안에서
27개 `invalid_truncated_input`와 12개 `unknown_field_or_version` row는
correctness-only다. 정상 왕복 162개는 `pass`이며, 호환성 정책을 나타내는
6개 legacy/default row, 3개 명시적 unknown-field reject, 3개
`data_loss=true` unknown-field drop row는 timing winner 계산에서 제외하지 않고
원시 결과에 그대로 보존했다. 따라서 이 보고서는 성능 결과와 정책/손실 caveat를
분리해 읽어야 한다.

## Recommendation matrix

| 사용 사례 | 현재 상태 | 추천 | 근거와 제한 |
|---|---|---|---|
| Rust 내부 cache payload | `accepted`, Rust-only | **Postcard 후보** | 네 mapping 중 최소 payload와 가장 낮은 encode/decode/roundtrip median. cross-language compatibility는 검증하지 않음. |
| 사람이 읽어야 하는 payload | `accepted`, Rust-only | **JSON 후보** | 운영자가 직접 읽을 수 있는 표현. binary 성능 우승이나 default 결정은 아님. |
| typed/schema-first service payload | `accepted`, Rust-only | **Protobuf 후보** | 작은 payload와 높은 roundtrip throughput의 균형. schema evolution/compatibility 정책은 별도 검증 필요. |
| 저장 공간 우선 + 느린 decode 허용 | `accepted`, Rust-only | **Avro 제한적 후보** | 가장 작은 median compressed bytes. decode/roundtrip 비용과 압축 상호작용을 운영 workload에서 재검증해야 함. |
| Rust↔Go↔JVM↔Fory 상호 운용 | `blocked` | **추천 보류** | Go/JVM exact runner와 대상 checkout이 없고 Rust Fory production adapter는 0.5.5 범위가 아님. |
| 모든 서비스의 global serializer default | `not established` | **결정하지 않음** | 단일 Rust 호스트의 짧은 실행 결과이며 allocation/GC와 sibling runtime이 없다. |

이 matrix는 운영 기본값을 바꾸는 변경이 아니다. 특히 #123의 tuning, 반복 횟수
확대, allocator/GC 계측, sibling runner 추가, schema-evolution 검증은 이 이슈의
범위에 포함하지 않는다.

## Blocked sibling evidence

다음 exact command를 실행할 verified sibling checkout이 없어 결과를 만들지
않았다.

```bash
go test ./serialization -run '^TestCrossRepoSerdeContract$' -count=1
./gradlew :serializer-benchmark:test --tests io.bluetape4k.benchmark.serializer.CrossRepoSerdeContractTest
```

각 format artifact의 `blockers.json`에 Go/JVM blocker와 후속 issue `#121`이
기록되어 있다. Rust-Fory는 `0.5.6` 전용 adapter issue로 분리된 상태이므로
이번 report의 unavailable row다. 이 blocked 상태가 해소되기 전에는 본 문서의
Rust 표를 cross-repository ranking으로 해석하지 않는다.

## 재현성과 raw trace

| mapping | batch run id | repetition raw SHA-256 |
|---|---|---|
| Postcard | `rust-1797786356616122000-68294` | `764a0572…70955`, `eb1d07e…bf462`, `e15420c…8275a` |
| JSON | `rust-1797786358596049000-68411` | `49e749d…536c6`, `aaf83d6…8b16`, `cb0f121…638e05` |
| Protobuf | `rust-1797786363115892000-68501` | `317f4a5…aa754`, `11e15a7…fe6d6`, `b1d6612…36bce8` |
| Avro | `rust-1797786369872510000-68133` | `ddaceb6…d436`, `8460085…cf2aa`, `6dec874…39217` |

위 표의 SHA-256은 가독성을 위해 앞·뒤 일부만 표시했다. 전체 값, adapter
selection, repository-relative raw path, commit/runtime fingerprint, redaction
상태는 각 mapping의 `metadata.json`과 `COMPLETED.json`에 있다. 원시 JSONL을
직접 검증하면 보고서 table의 각 row를 추적할 수 있다.

## 범위와 다음 단계

- 이 문서는 Issue #122의 accepted report와 recommendation matrix다.
- Issue #123 tuning은 시작하지 않았다.
- Fory adapter는 0.5.6 전용 issue로 유지한다.
- sibling runner가 추가되고 exact same-condition evidence가 생기면 이 문서를
  새 report로 갱신하되, 현재 raw artifact와 commit provenance는 변경하지 않는다.
