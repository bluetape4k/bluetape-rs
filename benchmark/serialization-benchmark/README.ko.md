# Serialization benchmark

`serialization-benchmark`는 `0.5.0` Postcard adapter를 측정하는 게시하지
않는 실행 전용 harness입니다. benchmark 의존성은 production crate 밖에
두며 global serializer default를 선택하지 않습니다.

## 실행

저장소 루트에서 실행합니다.

```bash
cargo run -p serialization-benchmark --release --locked -- \
  --output docs/benchmark/serialization-0.5.0-rust.csv \
  --report docs/benchmark/serialization-0.5.0-rust.md \
  --raw-output docs/benchmark/raw/serialization-0.5.0-rust.txt
```

명령은 CSV 결과, 한국어 보고서, raw metadata/CSV 캡처를 생성합니다. raw
캡처에는 source commit, toolchain, platform, CPU model, fixture manifest,
canonical fixture source, command, timestamp, run setting을 기록합니다.
필수 provenance 명령이 실패하면 artifact를 쓰기 전에 실행이 실패합니다.

## Fixture와 metric 계약

고정 manifest는
`docs/benchmark/serialization-fixtures-manifest.csv`이며 canonical 값은
`docs/benchmark/serialization-fixtures.tsv`에 둡니다. fixture별 `fnv1a64`
checksum으로 두 파일의 계약을 확인하고, 후속 adapter도 이 source를
사용해야 합니다. manifest에는 small/nested
DTO, collection/list, Unicode text-heavy, numeric-heavy, optional/null-like,
medium cache payload를 포함합니다. 모든 fixture는 측정 전에 Postcard
왕복을 통과해야 합니다.

공유 CSV schema는 다음과 같습니다.

```text
ecosystem,format,adapter,fixture_id,fixture_kind,fixture_size,direction,
encoded_bytes,iterations,total_ns,ns_op,throughput_mib_s,allocation_note,
timing_provenance
```

`encoded_bytes`와 `ns_op`는 낮을수록 좋고 `throughput_mib_s`는 높을수록
좋습니다. allocation/profiling은 계측하지 않았음을 명시하며, timing
provenance는 Rust `Instant` loop입니다.

이 보고서는 짧은 local 실행의 snapshot입니다. production 순위, global
default, cross-language compatibility, correctness·security·schema-evolution
검증을 주장하거나 대체하지 않습니다.
