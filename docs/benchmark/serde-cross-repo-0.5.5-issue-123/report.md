# Issue #123 SerDe 성능 개선 측정 보고서

이 문서는 Milestone `0.5.5` Issue [#123](https://github.com/bluetape4k/bluetape-rs/issues/123)의
Postcard 내부 cache payload tuning 결과다. Issue #122의 Rust-only benchmark
contract와 fixture를 그대로 사용했으며, Go/JVM/Fory 실행 결과나 global serializer
default를 추가하지 않는다.

## 결론

- `PostcardSerializer`가 생성 시 고정한 `PayloadMetadataPolicy`를 deserialize
  경로에서 재사용하도록 변경했다.
- 동일한 pre-tuning commit `b4aa079a9bf3c36a5ab4dae1e7135a9176b01fb6`의
  안정적인 3회 baseline median과 exact head `77ab2aaffb54e263b37ba069c5c403e9c6f74bd4`
  의 3회 candidate median을 비교했다.
- 주 metric인 `roundtrip ns/op`는 `460.128`에서 `402.684`로 감소해
  `12.484%` 개선됐다. 최소 요구치 `5%`를 넘는다.
- `encoded_bytes=51`, `compressed_bytes=55`, conformance, correctness는
  모든 run에서 동일하게 통과했다.
- encode와 `serialize_then_compress`는 각각 `0.908%`, `2.501%` 느려졌지만
  허용 guard `5%` 이내다. decode와 `decompress_then_decode`는 각각
  `24.890%`, `10.599%` 개선됐다.

## 변경 경계

`PostcardSerializer<T>`에 불변 `PayloadMetadataPolicy` 기준값을 저장하고,
`deserialize`에서 매 호출마다 `SerializationConfig::metadata_policy()`를
재구성하지 않고 기준값을 검증에 사용한다. public API, format/adapter ID,
payload size limit, trust profile, malformed-input 및 trailing-byte 거부 동작은
변경하지 않았다. `expected_metadata()`의 반환 계약은 유지하되 기준값을
clone을 반환한다.

## 실행 조건과 명령

| 항목 | 값 |
|---|---|
| baseline commit | `b4aa079a9bf3c36a5ab4dae1e7135a9176b01fb6` |
| candidate exact head | `77ab2aaffb54e263b37ba069c5c403e9c6f74bd4` |
| fixture set | `serialization-cross-repo-0.5.5-v1` |
| manifest SHA-256 | `1d307af6d7108e764a5e3f2fa87eb1d038e558a36648fe5a7c885f82edca928e` |
| fixture source SHA-256 | `3d6b2ca9af171b9898fde66dd335b1e67030f8dc8f0520065dad604c4fca7527` |
| host | macOS `aarch64`, `Mac16,11`, 12 CPU |
| Rust/Cargo | `rustc 1.100.0`, `cargo 1.100.0` |
| repetition | run별 174 physical rows, 3 run median |

각 run은 다음 명령으로 독립 output directory에 생성했다.

```bash
cargo run -p serialization-benchmark --release --locked --features postcard -- \
  --contract-smoke --output-dir target/issue-123-serde-tuning/<run-dir>/postcard
python3 benchmark/serialization-benchmark/scripts/issue-123-metrics.py \
  target/issue-123-serde-tuning/<run-dir>/postcard/result.csv
```

초기 baseline 3회에는 host scheduling 변동(`466.262 / 587.332 / 434.788
ns/op`)이 관측됐다. 개선 주장을 그 값에 고정하지 않고, 동일한 pre-tuning
commit에서 위 명령을 다시 3회 실행한 `baseline-recheck`를 before evidence로
선택했다. recheck 값은 `465.186 / 460.128 / 457.180 ns/op`로 median 주변의
차이가 작고, candidate exact head도 별도 3회 실행했다.

## Before / after

| metric (`ns/op`, 낮을수록 좋음) | baseline run | baseline median | candidate run | candidate median | 변화율 | guard |
|---|---:|---:|---:|---:|---:|---|
| `roundtrip` | `465.186 / 460.128 / 457.180` | `460.128` | `418.840 / 400.634 / 402.684` | `402.684` | `+12.484%` | PASS |
| `encode` | `293.918 / 294.334 / 293.000` | `293.918` | `318.500 / 291.250 / 289.084` | `291.250` | `+0.908%` | PASS |
| `decode` | `206.668 / 207.250 / 212.000` | `207.250` | `155.666 / 153.750 / 156.250` | `155.666` | `+24.890%` | PASS |
| `serialize_then_compress` | `980.074 / 1006.014 / 975.068` | `980.074` | `1024.842 / 1004.588 / 988.096` | `1004.588` | `-2.501%` | PASS |
| `decompress_then_decode` | `632.168 / 622.306 / 633.840` | `632.168` | `650.900 / 565.162 / 558.182` | `565.162` | `+10.599%` | PASS |

`변화율`은 `(baseline median - candidate median) / baseline median`이다. 따라서
음수는 해당 stage의 regression이며, 이 작업의 secondary guard는 `5%` 초과
regression만 거부한다.

| invariant | baseline | candidate | 판정 |
|---|---:|---:|---|
| `encoded_bytes` | `51` | `51` | PASS |
| `compressed_bytes` | `55` | `55` | PASS |
| contract smoke / conformance | `pass` | `pass` | PASS |
| timed correctness | `pass` | `pass` | PASS |

## 검증

- `cargo fmt --all -- --check` — PASS
- `cargo test --workspace --locked` — PASS
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` — PASS
- targeted `postcard`/`contracts` integration tests — PASS
- `cargo doc --workspace --all-features --no-deps` — PASS
- `git diff --check` — PASS

## Raw evidence

- [baseline-recheck run 1](baseline-recheck/1/), [run 2](baseline-recheck/2/), [run 3](baseline-recheck/3/)
- [candidate exact-head run 1](candidate/1/), [run 2](candidate/2/), [run 3](candidate/3/)
- 초기 변동 관측은 [baseline run 1](baseline/1/), [run 2](baseline/2/), [run 3](baseline/3/)에 보존했다.

각 artifact의 `result.csv`, `metadata.json`, `COMPLETED.json`, conformance marker와
세 repetition raw JSONL은 repository-relative path로 보존했으며 raw SHA-256을
재검증했다. 이 결과는 단일 macOS host의 Rust 내부 cache tuning 증거다. 다른
언어의 compatibility, production workload ranking, release 또는 global default를
의미하지 않는다.
