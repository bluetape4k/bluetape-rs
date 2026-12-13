# Serialization 0.5.2 Rust cross-format report

이 보고서는 같은 six-fixture matrix를 Postcard, JSON, Protobuf adapter에 적용한 local short-window 관측값입니다. `protobuf-any`는 dynamic registry가 아니며 비교 table에서 제외합니다. 이 결과는 global default, production ranking, correctness·security·schema-evolution 검증을 대체하지 않습니다.

## 재현 명령

```text
cargo run -p serialization-benchmark --release --locked --no-default-features --features postcard,json,protobuf -- --output docs/benchmark/serialization-0.5.2-rust.csv --report docs/benchmark/serialization-0.5.2-rust.md --raw-output docs/benchmark/raw/serialization-0.5.2-rust.txt
```

## 실행 조건

| 항목 | 값 |
|---|---|
| source commit | `c6c9f4c901a92089c473e692369f1f3e999191d7` |
| rustc | `rustc 1.100.0 (0ef1bc386 2026-11-09) binary: rustc commit-hash: 0ef1bc386059596dada8fb65b50425aab2ea637a commit-date: 2026-11-09 host: aarch64-apple-darwin release: 1.100.0 LLVM version: 23.1.5` |
| cargo | `cargo 1.100.0 (3acc79c0c 2026-11-05)` |
| platform | `macos-aarch64` |
| cpu model | `Apple M4 Pro` |
| timestamp (Unix) | `1797165470` |
| fixture manifest | `docs/benchmark/serialization-fixtures-manifest.csv` (serialization-0.5.0-v1) |
| canonical fixture source | `docs/benchmark/serialization-fixtures.tsv` |
| raw output | `docs/benchmark/raw/serialization-0.5.2-rust.txt` |

## 결과

`encoded_bytes`와 `ns_op`는 낮을수록 좋습니다. `throughput_mib_s`는 높을수록 좋습니다. allocation/profiling은 이 harness에서 계측하지 않으며, 모든 행은 `rust-instant-loop`의 짧은 `Instant` 측정입니다.

| format | adapter | fixture | kind | size | direction | encoded bytes | iterations | ns/op | MiB/s |
|---|---|---|---|---:|---|---:|---:|---:|---:|
| `postcard` | `postcard` | `small_nested_dto` | `nested_dto` | `small` | `encode` | 26 | 500 | 155.5 | 159.46 |
| `postcard` | `postcard` | `small_nested_dto` | `nested_dto` | `small` | `decode` | 26 | 500 | 160.9 | 154.09 |
| `postcard` | `postcard` | `collection_list` | `collection` | `small` | `encode` | 145 | 500 | 333.2 | 415.05 |
| `postcard` | `postcard` | `collection_list` | `collection` | `small` | `decode` | 145 | 500 | 446.0 | 310.05 |
| `postcard` | `postcard` | `unicode_text_heavy` | `unicode_text` | `medium` | `encode` | 1371 | 80 | 477.6 | 2737.55 |
| `postcard` | `postcard` | `unicode_text_heavy` | `unicode_text` | `medium` | `decode` | 1371 | 80 | 1099.0 | 1189.75 |
| `postcard` | `postcard` | `numeric_heavy` | `numeric` | `medium` | `encode` | 88 | 80 | 231.2 | 362.91 |
| `postcard` | `postcard` | `numeric_heavy` | `numeric` | `medium` | `decode` | 88 | 80 | 155.2 | 540.70 |
| `postcard` | `postcard` | `optional_null_like` | `optional` | `small` | `encode` | 36 | 500 | 169.7 | 202.35 |
| `postcard` | `postcard` | `optional_null_like` | `optional` | `small` | `decode` | 36 | 500 | 160.7 | 213.69 |
| `postcard` | `postcard` | `medium_cache_payload` | `cache_payload` | `medium` | `encode` | 5559 | 80 | 1845.8 | 2872.14 |
| `postcard` | `postcard` | `medium_cache_payload` | `cache_payload` | `medium` | `decode` | 5559 | 80 | 6350.0 | 834.88 |
| `json` | `serde_json` | `small_nested_dto` | `nested_dto` | `small` | `encode` | 79 | 500 | 132.3 | 569.33 |
| `json` | `serde_json` | `small_nested_dto` | `nested_dto` | `small` | `decode` | 79 | 500 | 251.9 | 299.07 |
| `json` | `serde_json` | `collection_list` | `collection` | `small` | `encode` | 449 | 500 | 491.0 | 872.10 |
| `json` | `serde_json` | `collection_list` | `collection` | `small` | `decode` | 449 | 500 | 1105.1 | 387.48 |
| `json` | `serde_json` | `unicode_text_heavy` | `unicode_text` | `medium` | `encode` | 1420 | 80 | 714.6 | 1895.14 |
| `json` | `serde_json` | `unicode_text_heavy` | `unicode_text` | `medium` | `decode` | 1420 | 80 | 2176.6 | 622.18 |
| `json` | `serde_json` | `numeric_heavy` | `numeric` | `medium` | `encode` | 151 | 80 | 258.9 | 556.30 |
| `json` | `serde_json` | `numeric_heavy` | `numeric` | `medium` | `decode` | 151 | 80 | 423.9 | 339.67 |
| `json` | `serde_json` | `optional_null_like` | `optional` | `small` | `encode` | 114 | 500 | 145.2 | 748.93 |
| `json` | `serde_json` | `optional_null_like` | `optional` | `small` | `decode` | 114 | 500 | 269.0 | 404.16 |
| `json` | `serde_json` | `medium_cache_payload` | `cache_payload` | `medium` | `encode` | 9580 | 80 | 5716.7 | 1598.17 |
| `json` | `serde_json` | `medium_cache_payload` | `cache_payload` | `medium` | `decode` | 9580 | 80 | 12437.5 | 734.57 |
| `protobuf` | `prost` | `small_nested_dto` | `nested_dto` | `small` | `encode` | 32 | 500 | 90.4 | 337.52 |
| `protobuf` | `prost` | `small_nested_dto` | `nested_dto` | `small` | `decode` | 32 | 500 | 183.6 | 166.23 |
| `protobuf` | `prost` | `collection_list` | `collection` | `small` | `encode` | 206 | 500 | 238.0 | 825.45 |
| `protobuf` | `prost` | `collection_list` | `collection` | `small` | `decode` | 206 | 500 | 891.3 | 220.41 |
| `protobuf` | `prost` | `unicode_text_heavy` | `unicode_text` | `medium` | `encode` | 1383 | 80 | 155.2 | 8497.59 |
| `protobuf` | `prost` | `unicode_text_heavy` | `unicode_text` | `medium` | `decode` | 1383 | 80 | 1123.4 | 1174.01 |
| `protobuf` | `prost` | `numeric_heavy` | `numeric` | `medium` | `encode` | 110 | 80 | 151.6 | 692.15 |
| `protobuf` | `prost` | `numeric_heavy` | `numeric` | `medium` | `decode` | 110 | 80 | 239.6 | 437.88 |
| `protobuf` | `prost` | `optional_null_like` | `optional` | `small` | `encode` | 39 | 500 | 98.2 | 378.88 |
| `protobuf` | `prost` | `optional_null_like` | `optional` | `small` | `decode` | 39 | 500 | 214.4 | 173.46 |
| `protobuf` | `prost` | `medium_cache_payload` | `cache_payload` | `medium` | `encode` | 6201 | 80 | 1783.9 | 3315.13 |
| `protobuf` | `prost` | `medium_cache_payload` | `cache_payload` | `medium` | `decode` | 6201 | 80 | 10220.8 | 578.60 |

## setup cost와 해석 범위

- 비교 행은 metadata envelope 생성·검증을 포함하며 raw `prost::Message::encode_to_vec`만 측정하지 않습니다.
- `protobuf-any`는 exact type URL을 요구하는 진단용 opt-in adapter이므로 comparable table에 포함하지 않습니다.
- setup cost는 별도 bounded `CARGO_TARGET_DIR` build의 wall-clock 관측값이며 steady-state row와 분리합니다.
- cold command: `CARGO_TARGET_DIR=target/issue-116-bench-cold-{4,5,6} cargo build -p serialization-benchmark --release --locked --no-default-features --features protobuf`
- cold observations: `3.09s`, `3.09s`, `3.12s`; median `3.09s`.
- warm command: `CARGO_TARGET_DIR=target/issue-116-bench-warm-2 cargo build -p serialization-benchmark --release --locked --no-default-features --features protobuf`.
- warm target priming: `3.25s`; subsequent observations: `0.02s`, `0.02s`; steady-state median `0.02s`.
- allocation/profiling은 계측하지 않았고, 짧은 local window의 관측값만 기록합니다.

## artifact SHA-256 read-back

| artifact | SHA-256 |
|---|---|
| `docs/benchmark/serialization-0.5.2-rust.csv` | `84b5882313562fed2100c81cbdf6979f1fee29eb2389e8c70272da1f5d64faa3` |
| `docs/benchmark/raw/serialization-0.5.2-rust.txt` | `5d0edff81900ee161570cba03752ddd13eea1309764c799170ca0a59968a35db` |

## 범위와 주의사항

- 이 cross-format 결과는 `serialization-0.5.0-v1` fixture manifest를 공유하는 현재 adapter 관측값입니다.
- local short-window 결과는 운영 환경 순위나 global serializer default의 근거가 아닙니다.
- correctness, compatibility, trust boundary, schema evolution, allocation profiler, GC와 별도 검증을 대체하지 않습니다.
- fixture, machine, toolchain, command가 달라지면 기존 결과를 덮어쓰지 말고 별도 raw/report artifact로 보존합니다.
