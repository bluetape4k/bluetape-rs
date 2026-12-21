# Issue #122 benchmark provenance

이 문서는 [0.5.5 cross-repository SerDe 수용 보고서](serde-cross-repo-0.5.5-report.md)의
재현 조건과 durable raw artifact 위치를 빠르게 확인하기 위한 provenance index다.

## 공통 입력

- commit: `289a6a513a5506115a1ae2456b058ac7b78ac79f`
- dirty tree: `false`
- OS/arch: `macos` / `aarch64`
- CPU 식별자: `Mac16,11`
- toolchain: `rustc 1.100.0 (0ef1bc386 2026-11-09)`
- fixture set: `serialization-cross-repo-0.5.5-v1`
- manifest SHA-256: `1d307af6d7108e764a5e3f2fa87eb1d038e558a36648fe5a7c885f82edca928e`
- fixture source SHA-256: `3d6b2ca9af171b9898fde66dd335b1e67030f8dc8f0520065dad604c4fca7527`
- compressor: zstd `0.13.3`, level `3`
- repetition: 3회, mapping별 58 logical row/repetition 및 174 physical row
- allocation/GC: `not-instrumented`

## Mapping index

| feature | adapter selection | batch run id | 실행 시각(UTC) | artifact |
|---|---|---|---|---|
| `postcard` | `PostcardSerializer<TaggedFixture>` | `rust-1797786356616122000-68294` | `2026-12-20T17:05:57Z` | [postcard](serde-cross-repo-0.5.5/postcard/) |
| `json` | `JsonSerializer<TaggedFixture>` | `rust-1797786358596049000-68411` | `2026-12-20T17:05:59Z` | [json](serde-cross-repo-0.5.5/json/) |
| `protobuf` | `ProtobufSerializer<ProtobufFixtureEnvelope>` | `rust-1797786363115892000-68501` | `2026-12-20T17:06:03Z` | [protobuf](serde-cross-repo-0.5.5/protobuf/) |
| `avro` | `AvroSerializer<AvroFixtureEnvelope>` | `rust-1797786369872510000-68133` | `2026-12-20T17:06:41Z` | [avro](serde-cross-repo-0.5.5/avro/) |

각 directory에는 `result.csv`, `report.md`, `conformance.json`, batch 및
repetition별 `metadata.json`/`COMPLETED.json`, 3개의 raw JSONL,
`blockers.json`가 있다. `metadata.json`의 `raw_output_path`는 모두 이 저장소의
`docs/benchmark/serde-cross-repo-0.5.5/<feature>/raw/` 아래를 가리킨다.

## Blocked matrix

Go와 JVM은 다음 command를 실행할 verified sibling checkout이 없어 `blocked`다.
Rust-Fory production adapter는 0.5.5 범위에 포함되지 않아 `blocked`다.

```text
Go:  go test ./serialization -run '^TestCrossRepoSerdeContract$' -count=1
JVM: ./gradlew :serializer-benchmark:test --tests io.bluetape4k.benchmark.serializer.CrossRepoSerdeContractTest
Fory: not-applicable (0.5.6 adapter issue)
```

이 상태는 성공으로 대체하지 않으며, report의 cross-language recommendation을
보류하는 근거다.
