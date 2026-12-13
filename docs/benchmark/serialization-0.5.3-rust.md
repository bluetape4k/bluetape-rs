# Serialization 0.5.3 Rust cross-format report

이 보고서는 같은 six-fixture matrix를 Postcard, JSON, Protobuf, Avro adapter에 적용한 local short-window 관측값입니다. `protobuf-any`와 Avro codec 변형은 comparable table에서 별도 검증 대상으로 둡니다. 이 결과는 global default, production ranking, correctness·security·schema-evolution 검증을 대체하지 않습니다.

## 재현 명령

```text
cargo run -p serialization-benchmark --release --locked --no-default-features --features avro -- --output docs/benchmark/serialization-0.5.3-rust.csv --report docs/benchmark/serialization-0.5.3-rust.md --raw-output docs/benchmark/raw/serialization-0.5.3-rust.txt
```

## 실행 조건

| 항목 | 값 |
|---|---|
| source commit | `91ce3033680a08b7a78193b556fd59a19d06b400` |
| rustc | `rustc 1.100.0 (0ef1bc386 2026-11-09) binary: rustc commit-hash: 0ef1bc386059596dada8fb65b50425aab2ea637a commit-date: 2026-11-09 host: aarch64-apple-darwin release: 1.100.0 LLVM version: 23.1.5` |
| cargo | `cargo 1.100.0 (3acc79c0c 2026-11-05)` |
| platform | `macos-aarch64` |
| cpu model | `Apple M4 Pro` |
| timestamp (Unix) | `1797175287` |
| fixture manifest | `docs/benchmark/serialization-fixtures-manifest.csv` (serialization-0.5.0-v1) |
| canonical fixture source | `docs/benchmark/serialization-fixtures.tsv` |
| raw output | `docs/benchmark/raw/serialization-0.5.3-rust.txt` |

## 결과

`encoded_bytes`와 `ns_op`는 낮을수록 좋습니다. `throughput_mib_s`는 높을수록 좋습니다. allocation/profiling은 이 harness에서 계측하지 않으며, 모든 행은 `rust-instant-loop`의 짧은 `Instant` 측정입니다.

| format | adapter | fixture | kind | size | direction | encoded bytes | iterations | ns/op | MiB/s |
|---|---|---|---|---:|---|---:|---:|---:|---:|
| `avro` | `apache_avro` | `small_nested_dto` | `nested_dto` | `small` | `encode` | 376 | 500 | 1810.3 | 198.07 |
| `avro` | `apache_avro` | `small_nested_dto` | `nested_dto` | `small` | `decode` | 376 | 500 | 9713.7 | 36.92 |
| `avro` | `apache_avro` | `collection_list` | `collection` | `small` | `encode` | 435 | 500 | 2456.8 | 168.86 |
| `avro` | `apache_avro` | `collection_list` | `collection` | `small` | `decode` | 435 | 500 | 11088.4 | 37.41 |
| `avro` | `apache_avro` | `unicode_text_heavy` | `unicode_text` | `medium` | `encode` | 1603 | 80 | 1939.6 | 788.18 |
| `avro` | `apache_avro` | `unicode_text_heavy` | `unicode_text` | `medium` | `decode` | 1603 | 80 | 6683.9 | 228.72 |
| `avro` | `apache_avro` | `numeric_heavy` | `numeric` | `medium` | `encode` | 390 | 80 | 2012.5 | 184.81 |
| `avro` | `apache_avro` | `numeric_heavy` | `numeric` | `medium` | `decode` | 390 | 80 | 6697.4 | 55.53 |
| `avro` | `apache_avro` | `optional_null_like` | `optional` | `small` | `encode` | 497 | 500 | 2257.4 | 209.96 |
| `avro` | `apache_avro` | `optional_null_like` | `optional` | `small` | `decode` | 497 | 500 | 12456.7 | 38.05 |
| `avro` | `apache_avro` | `medium_cache_payload` | `cache_payload` | `medium` | `encode` | 6017 | 80 | 10938.0 | 524.62 |
| `avro` | `apache_avro` | `medium_cache_payload` | `cache_payload` | `medium` | `decode` | 6017 | 80 | 47599.5 | 120.55 |

## Avro schema/setup 관측

schema parse와 adapter construction은 encode/decode loop와 분리해 한 번 측정했습니다. 이 값은 process startup 전체 비용이나 allocation profiler가 아니며, fixture 간 상대적인 setup 관측값으로만 사용합니다.

| fixture | schema bytes | schema/setup ns | codec |
|---|---:|---:|---|
| `small_nested_dto` | 279 | 296875 | `null` |
| `collection_list` | 218 | 10958 | `null` |
| `unicode_text_heavy` | 148 | 6583 | `null` |
| `numeric_heavy` | 227 | 6708 | `null` |
| `optional_null_like` | 390 | 17375 | `null` |
| `medium_cache_payload` | 385 | 13583 | `null` |

## setup cost와 해석 범위

- 비교 행은 metadata envelope 생성·검증을 포함하며 raw backend encode만 측정하지 않습니다.
- `protobuf-any`와 Avro의 `deflate` codec은 별도 contract/interaction test로 검증하고 comparable table의 `null` codec 행과 섞지 않습니다.
- cold/warm build setup cost는 별도 bounded `CARGO_TARGET_DIR` 실행의 raw observation과 median을 이 artifact에 추가해 보존해야 합니다.
- allocation/profiling은 계측하지 않았고, 짧은 local window의 관측값만 기록합니다.

## 범위와 주의사항

- 이 cross-format 결과는 `serialization-0.5.0-v1` fixture manifest를 공유하는 현재 adapter 관측값입니다.
- local short-window 결과는 운영 환경 순위나 global serializer default의 근거가 아닙니다.
- correctness, compatibility, trust boundary, schema evolution, allocation profiler, GC와 별도 검증을 대체하지 않습니다.
- fixture, machine, toolchain, command가 달라지면 기존 결과를 덮어쓰지 말고 별도 raw/report artifact로 보존합니다.
