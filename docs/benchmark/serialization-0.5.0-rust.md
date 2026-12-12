# Serialization 0.5.0 Rust 기준선

이 보고서는 `bluetape-rs-serialization`의 Postcard adapter를 고정 fixture로 측정한 로컬 기준선입니다. 다른 형식이나 저장소와의 우열, global default 선택, correctness·security·schema-evolution 검증을 대체하지 않습니다.

## 재현 명령

```text
cargo run -p serialization-benchmark --release --locked -- --output docs/benchmark/serialization-0.5.0-rust.csv --report docs/benchmark/serialization-0.5.0-rust.md --raw-output docs/benchmark/raw/serialization-0.5.0-rust.txt
```

## 실행 조건

| 항목 | 값 |
|---|---|
| source commit | `4f5da95def67f2e499a43aeedd3076d79c01ce44` |
| rustc | `rustc 1.100.0 (0ef1bc386 2026-11-09) binary: rustc commit-hash: 0ef1bc386059596dada8fb65b50425aab2ea637a commit-date: 2026-11-09 host: aarch64-apple-darwin release: 1.100.0 LLVM version: 23.1.5` |
| cargo | `cargo 1.100.0 (3acc79c0c 2026-11-05)` |
| platform | `macos-aarch64` |
| cpu model | `Apple M4 Pro` |
| timestamp (Unix) | `1796564689` |
| fixture manifest | `docs/benchmark/serialization-fixtures-manifest.csv` (serialization-0.5.0-v1) |
| canonical fixture source | `docs/benchmark/serialization-fixtures.tsv` |
| raw output | `docs/benchmark/raw/serialization-0.5.0-rust.txt` |

## 결과

`encoded_bytes`와 `ns_op`는 낮을수록 좋습니다. `throughput_mib_s`는 높을수록 좋습니다. allocation/profiling은 이 harness에서 계측하지 않으며, 모든 행은 `rust-instant-loop`의 짧은 `Instant` 측정입니다.

| fixture | kind | size | direction | encoded bytes | iterations | ns/op | MiB/s |
|---|---|---:|---|---:|---:|---:|---:|
| `small_nested_dto` | `nested_dto` | `small` | `encode` | 26 | 500 | 146.8 | 168.87 |
| `small_nested_dto` | `nested_dto` | `small` | `decode` | 26 | 500 | 143.3 | 172.99 |
| `collection_list` | `collection` | `small` | `encode` | 145 | 500 | 312.3 | 442.74 |
| `collection_list` | `collection` | `small` | `decode` | 145 | 500 | 416.6 | 331.94 |
| `unicode_text_heavy` | `unicode_text` | `medium` | `encode` | 1371 | 80 | 488.0 | 2679.14 |
| `unicode_text_heavy` | `unicode_text` | `medium` | `decode` | 1371 | 80 | 960.9 | 1360.64 |
| `numeric_heavy` | `numeric` | `medium` | `encode` | 88 | 80 | 222.4 | 377.37 |
| `numeric_heavy` | `numeric` | `medium` | `decode` | 88 | 80 | 156.2 | 537.11 |
| `optional_null_like` | `optional` | `small` | `encode` | 36 | 500 | 165.5 | 207.45 |
| `optional_null_like` | `optional` | `small` | `decode` | 36 | 500 | 168.0 | 204.36 |
| `medium_cache_payload` | `cache_payload` | `medium` | `encode` | 5559 | 80 | 1904.2 | 2784.15 |
| `medium_cache_payload` | `cache_payload` | `medium` | `decode` | 5559 | 80 | 6558.3 | 808.36 |

## 후속 cross-format report template

후속 `0.5.x` adapter는 같은 fixture ID와 CSV schema를 사용해 다음 행을 추가합니다. 측정하지 않은 형식은 `n/a`로 채우지 않고 별도 실행 결과로 기록합니다.

| format | adapter | fixture ID | direction | encoded bytes | ns/op | throughput MiB/s | allocation/profiling note |
|---|---|---|---|---:|---:|---:|---|
| `postcard` | `postcard` | current manifest | encode/decode | measured | measured | measured | allocations not instrumented |
| `json` | `serde_json` | same manifest | encode/decode | future 0.5.1 | future 0.5.1 | future 0.5.1 | adapter-specific |
| `protobuf` | `prost` | same manifest | encode/decode | future 0.5.2 | future 0.5.2 | future 0.5.2 | adapter-specific |
| `avro` | `apache-avro` | same manifest | encode/decode | future 0.5.3 | future 0.5.3 | future 0.5.3 | adapter-specific |
| `fory` | `apache-fory` | same manifest | encode/decode | future 0.5.4 | future 0.5.4 | future 0.5.4 | adapter-specific |

## 범위와 주의사항

- 이 baseline은 `0.5.0` Postcard adapter의 내부 cache 우선 계약만 측정합니다.
- local short-window 결과는 운영 환경 순위나 global serializer default의 근거가 아닙니다.
- correctness, compatibility, trust boundary, schema evolution, allocation profiler, GC와 별도 검증을 대체하지 않습니다.
- fixture, machine, toolchain, command가 달라지면 기존 결과를 덮어쓰지 말고 별도 raw/report artifact로 보존합니다.
