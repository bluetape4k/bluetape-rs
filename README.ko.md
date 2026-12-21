# bluetape-rs

[English](README.md) | [한국어](README.ko.md)

bluetape 생태계를 위한 Rust 백엔드 primitive 라이브러리입니다.

![bluetape-rs workspace overview](docs/images/readme-diagrams/bluetape-rs-workspace-overview.png)

`bluetape-rs`는 새 WIP repository입니다. Kotlin/JVM 기반 `bluetape4k`의
포팅도 아니고, `bluetape-go`의 재작성도 아닙니다. 목표는 컴파일타임 계약, 작은
native binary, 명시적 오류 처리, 재현 가능한 integration test가 중요한 backend
서비스를 위해 Rust다운 building block을 제공하는 것입니다.

## 현재 상태

현재 stable package scope는 `0.5.5` cumulative workspace release입니다. Root facade와
foundation, collections, async, codec, compression, serialization focused crate
전체를 같은 version으로 정렬합니다. 이 release는 `0.5.0`의 cache-first binary
serialization line과 `0.5.1` milestone의 opt-in typed JSON adapter,
`0.5.2` milestone의 typed Protobuf와 `google.protobuf.Any` variant,
`0.5.3` milestone의 schema-first Avro adapter, `0.5.4` benchmark-only Fory
평가, `0.5.5` cross-repository SerDe benchmark/report/tuning evidence를
누적해서 포함합니다.

완료된 foundation, `0.2.0`, `0.3.0`, `0.4.0` 및 현재 `0.5.5` 작업 범위는
작게 유지합니다.

- workspace layout과 release policy 정의
- typed validation error, string, 작은 numeric check를 위한 일반 helper 함수 추가
- library code에서 global subscriber를 강제하지 않는 logging/tracing 지원과 scoped
  test capture helper 추가
- async assertion, `MultithreadingTester`, `SuspendedJobTester`, temporary resource
  cleanup을 위한 재사용 test helper 추가
- `0.2.0` line을 위한 focused collection helper와 Tokio-first bounded task helper 추가
- `0.3.0` codec line을 위한 strict hex, Base64, Base58, Base62, UTF-8 text
  boundary helper 추가
- `0.4.0` line에서 gzip, zlib, deflate, zstd, lz4, snappy를 위한 첫 opt-in
  compression crate 추가
- `0.5.0` line에서 cache-first binary serialization contract, typed Postcard
  adapter, framework-free test support 추가
- `0.5.1` line의 opt-in typed JSON adapter 추가
- `0.5.2` line의 opt-in typed Protobuf와 exact-type-URL
  `google.protobuf.Any` adapter 추가
- `0.5.3` line의 opt-in schema-first Apache Avro adapter 추가
- `0.5.4` line에서 Apache Fory를 benchmark-only 평가 evidence로 유지
- `0.5.5` line의 cross-repository SerDe benchmark/report/tuning evidence를
  production serializer default 변경 없이 게시
- Kotlin extension API나 Go package shape를 복사하지 않는 Rust-native API 유지

`0.4.0` line은 이전 stable workspace입니다. Codec scope는 hex, Base64, Base58,
Base62, URL-safe encoding, UTF-8 text/byte boundary helper를 위한 명시적
`bluetape-rs-codec` boundary를 유지합니다. Compression scope는 algorithm
dependency를 명시적 feature flag 뒤에 두고 release publication 전에 동일 조건
benchmark 결과를 기록합니다. `0.5.0`의 cache-first Postcard binary adapter와
`0.5.1`의 JSON, `0.5.2`의 Protobuf, `0.5.3`의 Avro adapter, `0.5.4`의
Fory 평가 evidence와 `0.5.5`의 benchmark/report/tuning evidence를 이번 stable
release에 포함합니다. Production Fory adapter는 별도 `0.5.6` Issue #148
범위입니다.

## 계획 패키지군

| 영역 | 작업명 | 목적 |
|---|---|---|
| Core | `bluetape-rs-core` | Typed validation error, validation helper, string helper, 작은 numeric check. |
| Logging | `bluetape-rs-logging` | Tracing setup helper, structured field, bounded correlation ID, scoped test capture. |
| Testing | `bluetape-rs-test` | Async assertion, `MultithreadingTester`, `SuspendedJobTester`, temporary resource, 향후 Testcontainers 경계. |
| Collections | `bluetape-rs-collections` | Iterator, slice, map, grouping, chunking, error-aware transform helper. |
| Async | `bluetape-rs-async` | Tokio-first bounded task execution, timeout/deadline, cancellation, shutdown helper. |
| Encoding | `bluetape-rs-codec` | Base encoder, hex, URL-safe codec, 작은 binary/text codec helper. |
| Compression | `bluetape-rs-compression` | Opt-in gzip, zlib, deflate, zstd, lz4, snappy helper와 registry-style selection. |
| Serialization | `bluetape-rs-serialization` | Rust-native serialization contract, additive feature 뒤의 opt-in typed Postcard, JSON, Protobuf, Avro, exact-type-URL `google.protobuf.Any` adapter와 framework-free test assertion을 제공합니다. |
| Testcontainers | `bluetape-rs-testcontainers` | PostgreSQL, Redis, MySQL, NATS, Kafka, emulator fixture helper를 명시적 feature 뒤에 둡니다. |
| Leader | `bluetape-rs-leader` | Redis, SQL, etcd, Kubernetes Lease 기반 leader election. |
| SQL | `bluetape-rs-sql` | SQL AST, dialect rendering, bind collection, typed query construction. |
| SQLx | `bluetape-rs-sqlx` | SQLx executor, pool, transaction, migration, repository adapter. |
| Resilience | `bluetape-rs-resilience` | Retry, timeout, circuit breaker, bulkhead, backoff, service policy. |
| AWS | `bluetape-rs-aws` | 공식 AWS SDK for Rust 위의 얇은 helper. |
| Audit | `bluetape-rs-audit` | Audit workload를 위한 상태 기록, diff, outbox, event-stream primitive. |
| Graph | `bluetape-rs-graph` | Graph model, bulk I/O, Rust driver가 성숙한 backend adapter. |
| Text | `bluetape-rs-text` | Aho-Corasick search, blockword masking, tokenizer wrapper, language detection. |
| Workshop | `bluetape-rs-workshop` | axum, Tokio, SQLx, Redis, AWS, graph, text runnable example. |

`0.5.5` serialization line은 누적된 binary-first, cache-oriented 범위입니다.

- `bluetape-rs-serialization`은 기본 adapter 없이 contract layer를 제공하며,
  Postcard binary adapter에는 `postcard`, framework-free test assertion에는
  `test-support`를 명시적으로 켭니다.
- Root facade는 이 선택을 `serialization`, `serialization-postcard`,
  `serialization-test-support` feature로 매핑합니다. Test support는 additive
  기능이며 binary format을 대신 선택하지 않습니다.
- `0.5.0`에서 선택할 수 있는 binary format인 Postcard를 이번 release에서
  유지합니다. Automatic
  format detection, dynamic type registry, fallback, cross-language
  compatibility 주장은 제공하지 않습니다.
- Protobuf는 opt-in `0.5.2` adapter입니다. `serialization-protobuf`는
  `prost::Message` target을 compile-time에 고정하고,
  `serialization-protobuf-any`는 exact `prost::Name::type_url()`을
  확인합니다. 두 adapter 모두 gRPC/tonic transport, dynamic registry,
  automatic fallback을 제공하지 않습니다.
- Avro는 opt-in `0.5.3` schema-first adapter입니다.
  `serialization-avro`는 construction 시 writer/reader schema를 고정하고
  Avro Object Container File header에 writer schema를 기록하며, decode 전에
  reader compatibility를 검증합니다. Schema registry, dynamic type discovery,
  automatic fallback은 제공하지 않습니다.

Apache Fory는 `0.5.4` Issue #115 평가 line에서 benchmark 전용으로 유지하며,
이번 release의 production dependency에는 포함하지 않습니다.
격리된 `fory-evaluation` package는 Fory 1.7.8 Rust probe와 checked-in 다섯 언어
IDL source contract를 확인하지만 production serialization graph에는 Fory를
추가하지 않습니다. Locked/offline Go·Kotlin·Java·Python runner, generated-output
hash, canonical round-trip evidence가 모두 준비될 때까지 cross-language row는
`BLOCKED`로 남습니다.

crate-level 문서는 `bluetape-rs-serialization`을 직접 사용하고, root facade가
필요하면 `bluetape-rs`에서 `features = ["serialization-postcard"]`를 활성화하세요.
Issue #111은 Issue #109의 contract 위에 feature-gated Postcard adapter를 추가하고,
Issue #112는 재사용 가능한 serialization test support를 추가했습니다.
JSON adapter는 Issue #110의 `0.5.1` 작업으로 이번 stable release에 포함합니다.
Focused crate의 `json`과 root facade의 `serialization-json`은 opt-in feature이며
기본으로 켜지지 않습니다. Avro는 focused crate의 `avro`와 root facade의
`serialization-avro`를 선택해야 하며 기본으로 켜지지 않습니다.

## 설계 포지션

Rust는 기존 라이브러리와 다른 가치를 제공해야 합니다.

- SQL, nullability, transaction scope, dialect capability를 더 강하게 타입으로 표현
- `Result`/`Option` 기반의 명시적 실패/없음 처리
- `Send`/`Sync`를 고려한 동시성 경계
- 낮은 runtime overhead와 작은 배포 binary
- infrastructure package는 Testcontainers 기반 실제 smoke test로 검증

첫 release는 의도적으로 지루하고 넓게 재사용 가능한 helper, logging, test
support에 집중합니다. Codec, compression, serialization, Testcontainers, leader
election은 별도 milestone으로 나누어 진행합니다. Relational SQL은 Testcontainers 뒤,
resilience 앞에 구현합니다. Leader election은 Redis, RDB, etcd, Kubernetes Lease
등 backend matrix가 큰 작업이므로 SQL과 resilience 뒤에 배치합니다. SQL을
시작할 때도 초기 형태는 full ORM이 아니라 inspect 가능한 SQL AST와 SQLx
execution adapter가 되어야 합니다.

### 0.5.5 benchmark 계약 (Issue #120)

Issue #120은 cross-repository SerDe benchmark가 소비할 contract-only 입력을
정의합니다. 버전이 고정된 [canonical JSONL fixture](docs/benchmark/serde-cross-repo-fixtures-v1.jsonl),
[checksum manifest](docs/benchmark/serde-cross-repo-fixtures-manifest.csv),
[scenario matrix](docs/benchmark/serde-cross-repo-scenario-matrix.csv)는 논리
payload, mapping 상태, trust profile, 명시적 unavailable gap을 보존합니다.
[결과 schema와 metric contract](docs/superpowers/specs/2026-12-20-issue-120-serde-fixture-matrix-design.md#62-공통-metric)는
fixture source와 분리합니다.

이 파일들은 runner output, ranking, 기본 serializer 결정을 추가하지 않습니다.
#121은 benchmark-only consumer를, #122는 accepted report와 recommendation을
소유합니다. README에 측정 report를 연결하려면 exact commit, runtime, host,
command, immutable raw hash, 세 repetition 근거가 모두 있어야 합니다. 기존
0.5.0 fixture와 report artifact는 변경하지 않습니다.

## 사용 방법

Root facade는 기본으로 `core`만 활성화합니다. Optional facade module은 feature를
명시적으로 켜거나, 필요한 focused crate에 직접 의존합니다.

```toml
[dependencies]
bluetape-rs = { version = "0.5.5", features = ["logging", "codec"] }

[dev-dependencies]
bluetape-rs = { version = "0.5.5", features = ["test"] }
```

```rust
use bluetape_rs::{codec, core, logging};
```

Focused crate는 import name에서 hyphen 대신 underscore를 사용합니다.

```toml
[dependencies]
bluetape-rs-core = "0.5.5"
bluetape-rs-logging = "0.5.5"
bluetape-rs-collections = "0.5.5"
bluetape-rs-async = "0.5.5"
bluetape-rs-codec = "0.5.5"
bluetape-rs-compression = { version = "0.5.5", default-features = false, features = ["gzip"] }

[dev-dependencies]
bluetape-rs-test = "0.5.5"
```

```rust
use bluetape_rs_core::require_not_blank;
use bluetape_rs_logging::CorrelationId;
use bluetape_rs_collections::{Page, iter};
use bluetape_rs_codec::{decode_hex, encode_hex_lower};
use bluetape_rs_codec::{decode_base64_url_unpadded, encode_base64_url_unpadded};
use bluetape_rs_codec::{decode_base58, encode_base58};
use bluetape_rs_compression::{CompressionAlgorithm, Compressor};
use bluetape_rs_test::TempDir;
```

Cache-first Postcard adapter는 feature를 명시적으로 켜서 사용합니다.

```toml
[dependencies]
bluetape-rs = { version = "0.5", default-features = false, features = ["serialization-postcard"] }
```

```rust
use bluetape_rs::serialization::{Deserializer, PostcardSerializer, Serializer};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let serializer = PostcardSerializer::<u32>::new_default()?;
    let payload = serializer.serialize(&110)?;
    assert_eq!(serializer.deserialize(&payload)?, 110);
    Ok(())
}
```

Issue #110의 opt-in JSON adapter는 root facade에서 `serialization-json`을 켜서
사용합니다.

아래 dependency 선언은 `0.5.5` 버전이 publish된 뒤 사용할 수 있습니다.

```toml
[dependencies]
bluetape-rs = { version = "0.5.5", default-features = false, features = ["serialization-json"] }
```

```rust
use bluetape_rs::serialization::{Deserializer, JsonSerializer, Serializer};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let serializer = JsonSerializer::<u32>::new_default()?;
    let payload = serializer.serialize(&110)?;
    assert_eq!(serializer.deserialize(&payload)?, 110);
    Ok(())
}
```

16 MiB JSON 제한은 최종 직렬화 bytes와 입력 JSON의 byte 길이를 검사합니다.
중간 할당, decode된 값, CPU/시간, parser depth는 제한하지 않으므로 parser의 기본
recursion guard를 유지하세요. Trust metadata는 payload 인증이나 무결성을
제공하지 않습니다. Untrusted data를 처리하는 caller가 별도 입력 크기/시간 제한과
transport 무결성/인증을 담당합니다.

`0.5.2` 작업 line의 opt-in typed Protobuf adapter는 root facade feature와
application DTO용 `prost` derive dependency를 함께 선언해 사용합니다.

```toml
[dependencies]
bluetape-rs = { version = "0.5.5", default-features = false, features = ["serialization-protobuf"] }
prost = { version = "0.14.6", features = ["derive"] }
```

```rust
use bluetape_rs::serialization::ProtobufSerializer;

#[derive(Clone, PartialEq, prost::Message)]
struct AccountProfile {
    #[prost(uint64, tag = "1")]
    id: u64,
    #[prost(string, tag = "2")]
    name: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let adapter = ProtobufSerializer::<AccountProfile>::new_default()?;
    let value = AccountProfile { id: 42, name: "cache-entry".to_owned() };
    let payload = adapter.serialize_message(&value)?;
    assert_eq!(adapter.deserialize_message(&payload)?, value);
    Ok(())
}
```

Cache contract에 `google.protobuf.Any` envelope가 필요하고 target이
`prost::Name`을 구현한 경우에만 `serialization-protobuf-any`를 선택합니다.
Adapter는 target의 exact type URL만 허용합니다. `protobuf-any-v1-<type-schema>`
namespace, migration, rollback, eviction, outer resource limit은 caller가
소유합니다. 16 MiB 제한은 parser 호출 전 payload byte cap이며 intermediate
allocation, decoded size, CPU/시간, parser depth를 제한하지 않습니다. Trust
metadata는 payload 인증이나 무결성을 제공하지 않습니다. Raw Protobuf bytes,
Any value, type URL, schema name은 log에 남기지 않습니다.

`0.5.3` 작업 line의 schema-first Avro adapter는
`serialization-avro`를 활성화하고 writer schema를 명시해 사용합니다.

```toml
[dependencies]
bluetape-rs = { version = "0.5.5", default-features = false, features = ["serialization-avro"] }
```

```rust
use bluetape_rs::serialization::{AvroSchema, AvroSerializer, Deserializer, Serializer};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let schema = AvroSchema::parse_str(r#"{"type":"long"}"#)?;
    let serializer = AvroSerializer::<i64>::new(schema)?;
    let payload = serializer.serialize(&42)?;
    assert_eq!(serializer.deserialize(&payload)?, 42);
    Ok(())
}
```

`AvroSerializer::with_schemas`는 독립적인 writer/reader schema를 고정하고
construction 전에 Apache Avro schema resolution을 확인합니다. Adapter는
Avro Object Container File header에 writer schema를 저장하고 `null`,
`deflate` codec을 지원하지만 registry lookup, dynamic type discovery,
format fallback은 수행하지 않습니다. `avro-v1-<type-schema>` namespace,
schema migration, rollback, eviction, outer resource limit은 caller가
소유합니다.

Test에서 framework-free serialization assertion을 재사용하려면 root facade의
두 feature를 함께 활성화합니다.

```toml
[dev-dependencies]
bluetape-rs = { version = "0.5.5", default-features = false, features = ["serialization-postcard", "serialization-test-support"] }
```

`serialization-test-support`만 켜서는 Postcard나 다른 adapter가 활성화되지
않습니다. Test가 검증할 binary feature를 명시적으로 함께 선택해야 합니다.

README의 dependency snippet은 illustrative example이며, root facade example은
`src/lib.rs`에 있고 workspace doctest로 compile을 검증합니다.

Adapter는 `postcard` format과 adapter ID, envelope version `1`을 사용하고 Rust
target type을 compile-time에 고정합니다. Metadata mismatch, malformed bytes,
trailing bytes를 decode 전에 거부하고 payload-free error를 반환합니다. Unit-like
empty encoding은 유효하지만 ordinary value의 empty input은 malformed입니다. 이
실패들은 cache miss로 처리해 entry를 evict하고 source of truth에서 rebuild한 뒤
caller 정책에 따라 alert해야 합니다. Rollback과 schema 격리를 위해 caller가
`postcard-v1` namespace를 소유합니다. 기본 trust profile은
`StaticallyTyped`이고 internal payload에는 `TrustedInternal`도 사용할 수
있지만, untrusted input은 별도 outer resource policy가 필요합니다.
`UnsafeLegacyCompatibility`와 `AllowListedTypes`는 이 typed adapter에서
허용하지 않습니다. Automatic fallback, dynamic type registry,
cross-language compatibility 주장은 없습니다. 16 MiB 제한은
`postcard::to_allocvec` 이후 최종 serialized result에만 적용되며 intermediate
allocation, CPU, decoded allocation, nesting depth를 제한하지 않습니다. Issue
#118은 `serialization-benchmark` Postcard baseline과 cross-format report
schema를 추가하며, canonical fixture source와 checksum manifest도 함께
기록합니다. local 결과는 성능 우위를 주장하지 않습니다.

### 0.5.5 cross-repository SerDe 계약

Issue #120은 [canonical JSONL](docs/benchmark/serde-cross-repo-fixtures-v1.jsonl),
[checksum manifest](docs/benchmark/serde-cross-repo-fixtures-manifest.csv),
[150행 scenario matrix](docs/benchmark/serde-cross-repo-scenario-matrix.csv)를
contract-only artifact로 고정했습니다. Issue #121은 이를 benchmark-only
runner가 소비하도록 연결하며 production API, 기본 serializer, adapter 순위,
release를 바꾸지 않습니다. 승인된 [metric schema](docs/superpowers/specs/2026-12-20-issue-120-serde-fixture-matrix-design.md#62-공통-metric)는
exact commit/runtime/host/command, 두 source hash, 세 repetition,
repository-relative raw path와 immutable `COMPLETED.json` marker를 요구합니다.

```bash
cargo run -p serialization-benchmark --locked --features postcard -- --contract-smoke --output-dir target/serde-cross-repo-smoke/postcard
cargo run -p serialization-benchmark --locked --features json -- --contract-smoke --output-dir target/serde-cross-repo-smoke/json
cargo run -p serialization-benchmark --locked --features protobuf -- --contract-smoke --output-dir target/serde-cross-repo-smoke/protobuf
cargo run -p serialization-benchmark --locked --features avro -- --contract-smoke --output-dir target/serde-cross-repo-smoke/avro
```

측정 scenario는 `encode`, `decode`, `roundtrip`, `serialize_then_compress`,
`decompress_then_decode`의 다섯 timed stage와 correctness-only인
`invalid_truncated_input`, `unknown_field_or_version`입니다. Accepted mapping은
repetition당 58개 logical row, 세 repetition에 174개 physical row를 만듭니다.
[#122 accepted report](docs/benchmark/serde-cross-repo-0.5.5-report.md)는
Rust-only median, recommendation matrix, provenance와 raw artifact link를
공개합니다. Go/JVM/Fory gap은 명시적인 `unavailable` evidence로 남기므로 이
report는 cross-language ranking이나 global default 결정을 뜻하지 않습니다.

Issue #123은 이 계약을 바꾸지 않고 Postcard 내부 cache payload의 deserialize
metadata policy를 재사용했습니다. [before/after 측정 보고서](docs/benchmark/serde-cross-repo-0.5.5-issue-123/report.md)는
exact head, 세 번의 baseline/candidate median, guard 결과와 raw artifact를
공개합니다. `roundtrip`은 `15.179%` 개선됐지만 이 결과는 Rust 내부 cache
경로에만 해당하며 cross-language compatibility나 global default 결정은 아닙니다.

Collection helper를 사용할 때:

```rust
use bluetape_rs_collections::{Page, iter};

let page = Page::with_meta(vec!["a", "b"], 0, 2, 5).unwrap();
assert_eq!(page.total_pages(), 3);

let chunks: Vec<_> = iter::chunks(1..=5, 2).unwrap().collect();
assert_eq!(chunks, vec![vec![1, 2], vec![3, 4], vec![5]]);
```

Tokio task 및 control helper를 사용할 때:

```toml
[dependencies]
bluetape-rs-async = "0.5.5"
```

```rust
use std::time::Duration;

use bluetape_rs_async::{try_map_bounded, with_timeout};

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let doubled = try_map_bounded([1, 2, 3], 2, |value| async move {
        Ok::<_, &'static str>(value * 2)
    })
    .await?;

    assert_eq!(doubled, vec![2, 4, 6]);

    let value = with_timeout(Duration::from_millis(50), async { 42 }).await?;
    assert_eq!(value, 42);
    Ok(())
}
```

Codec helper를 사용할 때:

```toml
[dependencies]
bluetape-rs-codec = "0.5.5"
```

`bluetape-rs-codec`는 strict hex, Base64, Base58, Base62, URL-safe encoding,
UTF-8 text/byte boundary helper를 위한 `0.5.0` crate boundary입니다.
Compression은 `0.4.0` milestone에서 시작했습니다. `0.5.0` serde-oriented
serialization에는 opt-in cache-first Postcard binary adapter가 있고 JSON
adapter는 cumulative `0.5.5`에 포함되었습니다. Typed Protobuf와 schema-first
Avro도 이번 cumulative release에 포함합니다. Fory production integration은
별도 `0.5.6` 범위입니다.
Testcontainers, SQL/SQLx, resilience, cache coordination은 이후 milestone에서
다룹니다.

```rust
use bluetape_rs_codec::{decode_hex, encode_hex_lower, encode_hex_upper};

let bytes = [0x00, 0xab, 0xff];

assert_eq!(encode_hex_lower(bytes), "00abff");
assert_eq!(encode_hex_upper(bytes), "00ABFF");
assert_eq!(
    decode_hex("00abFF").expect("valid hex"),
    vec![0x00, 0xab, 0xff]
);
```

```rust
use bluetape_rs_codec::{
    decode_base64, decode_base64_url_unpadded, encode_base64, encode_base64_url_unpadded,
};

assert_eq!(encode_base64(b"fo"), "Zm8=");
assert_eq!(decode_base64("Zm8=").expect("valid Base64"), b"fo");

let token = encode_base64_url_unpadded([0xfb, 0xff]);
assert_eq!(token, "-_8");
assert_eq!(
    decode_base64_url_unpadded(token).expect("valid URL-safe Base64"),
    vec![0xfb, 0xff]
);
```

Standard helper는 `+`와 `/` alphabet을 사용하고, URL-safe helper는 `-`와
`_`를 사용합니다. 이름이 `_unpadded`로 끝나는 함수는 decode 시 `=` padding을
거부합니다.

```rust
use bluetape_rs_codec::{decode_base58, decode_base62, encode_base58, encode_base62};

assert_eq!(encode_base58(b"Hello, World!"), "72k1xXWG59fYdzSNoA");
assert_eq!(
    decode_base58("72k1xXWG59fYdzSNoA").expect("valid Base58"),
    b"Hello, World!"
);

assert_eq!(encode_base62(b"Hello, World!"), "1wJfrzvdbtXUOlUjUf");
assert_eq!(
    decode_base62("1wJfrzvdbtXUOlUjUf").expect("valid Base62"),
    b"Hello, World!"
);
```

Base58은 Bitcoin alphabet을 사용하고 leading zero byte를 `1`로 보존합니다.
Base62는 `0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz`를
사용하고 leading zero byte를 `0`으로 보존합니다. 이번 Base62 API는
byte-oriented primitive이며, integer/UUID rendering은 이후 상위 API에서
다룰 수 있습니다.

```rust
use bluetape_rs_codec::{
    decode_base64_url_unpadded, decode_utf8_text, decode_utf8_text_lossy,
    encode_base64_url_unpadded, encode_utf8_text,
};

let token = encode_base64_url_unpadded(encode_utf8_text("blue테이프"));
assert_eq!(token, "Ymx1Ze2FjOydtO2UhA");

let bytes = decode_base64_url_unpadded(token).expect("valid URL-safe Base64");
assert_eq!(decode_utf8_text(bytes).expect("valid UTF-8"), "blue테이프");

assert_eq!(decode_utf8_text_lossy([b'a', 0xff, b'z']), "a\u{fffd}z");
```

`decode_utf8_text`는 invalid UTF-8을 typed byte-position diagnostic으로
거부합니다. 손실 대체는 이름에 `lossy`가 들어간 `decode_utf8_text_lossy`를
명시적으로 호출할 때만 사용합니다. 일반 string utility, normalization,
compression registry, serde-oriented serialization은 codec crate 밖에 둡니다.

Codec public API test는 `crates/codec/tests/` 아래에 두어 downstream user가
호출하는 crate boundary와 같은 경로로 검증합니다. Source-local test는 private
implementation detail에만 남깁니다.

Compression helper를 사용할 때:

```toml
[dependencies]
bluetape-rs-compression = { version = "0.5.5", default-features = false, features = ["gzip"] }
```

`bluetape-rs-compression`은 gzip, zlib, deflate, zstd, lz4, snappy compressor를
additive feature flag 뒤에 제공합니다. Default feature set은 비어 있으므로
필요한 algorithm feature를 명시적으로 선택합니다. `features = ["all"]`은
benchmark 또는 local comparison 용도로만 사용합니다. `zstd` feature는 native
`zstd-sys` build path를 사용합니다. Decode helper는 기본 64 MiB
decompressed-size safety limit를 적용하며, caller는 더 작은 limit를 지정하거나
trusted input에서 명시적으로 해제할 수 있습니다. Stream helper는 `Read`에서
`Write`로 복사하고 encoder를 finish한 뒤 반환합니다. 직접 stream 소유권이
필요하면 `compression_writer` / `decompression_reader` constructor를 사용할 수
있습니다. `lz4`와 snappy one-shot helper는 block/raw payload format을 유지하고,
stream helper는 framed stream format을 사용하므로 matching stream API로
round-trip해야 합니다.

```rust
use bluetape_rs_compression::{CompressionAlgorithm, CompressionConfig};

let algorithm = CompressionAlgorithm::Gzip;
let compressed = algorithm
    .compress_with_config(
        b"{\"service\":\"blue\"}",
        CompressionConfig::new().with_level(bluetape_rs_compression::CompressionLevel::Fast),
    )
    .expect("compress");
let restored = algorithm.decompress(&compressed).expect("decompress");

assert_eq!(restored, br#"{"service":"blue"}"#);
```

```rust
use bluetape_rs_compression::{CompressionAlgorithm, CompressionConfig};

let algorithm = CompressionAlgorithm::Gzip;
let mut compressed = Vec::new();
algorithm
    .compress_stream(
        b"{\"service\":\"blue\"}".as_slice(),
        &mut compressed,
        CompressionConfig::new(),
    )
    .expect("compress stream");

let mut restored = Vec::new();
algorithm
    .decompress_stream(
        &compressed[..],
        &mut restored,
        CompressionConfig::new().with_max_decompressed_size(1024),
    )
    .expect("decompress stream");

assert_eq!(restored, br#"{"service":"blue"}"#);
```

동일 조건 benchmark 결과는 공유 JSON, text, binary, random payload fixture로
`bluetape-rs`, `bluetape-go`, `bluetape4k-io`를 비교합니다. 이 결과는 local
동일 조건 결과 기록이며, production ranking 또는 regression threshold가
아닙니다.

![Compression throughput](docs/images/readme-charts/compression-throughput-large-payloads.png)

![Compression ratio](docs/images/readme-charts/compression-ratio-large-payloads.png)

Raw CSV, 실행 command, large-payload 비교표, 전체 compress/decompress matrix는
[compression benchmark report](docs/benchmark/compression-same-condition-benchmark.md)와
[benchmark metadata](docs/benchmark/compression-same-condition-metadata.md)를
참고하세요.

## 개발

```bash
cargo fmt --all
cargo test --workspace
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

## 프로젝트 관리

- [Current WIP](WIP.md)
- [Release guide](docs/release/release-guide.md)
- [Research index](docs/research/README.md)
- [Backend library feasibility](docs/research/2026-06-08-backend-library-feasibility.md)

## 프로젝트 원칙

- Rust에 자연스러운 API를 우선합니다.
- Kotlin/JVM 또는 Go API를 기계적으로 옮기지 않습니다.
- catch-all utility package보다 목적이 분명한 작은 crate를 선호합니다.
- 인프라 지원을 주장하기 전에 실제 container-backed smoke test를 추가합니다.
- 공개 문서는 영어를 기본으로 하고 Korean README parity를 유지합니다.
