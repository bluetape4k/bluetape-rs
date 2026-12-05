# bluetape-rs-serialization

`bluetape-rs`를 위한 Rust-native cache-first serialization contract와 opt-in Postcard binary adapter입니다.

## 사용법

의존성 범위를 작게 유지하려면 focused crate를 직접 사용합니다.

```toml
# 0.5.0 publish 전:
bluetape-rs-serialization = { git = "https://github.com/bluetape4k/bluetape-rs", package = "bluetape-rs-serialization", default-features = false, features = ["postcard"] }

# 0.5.0 publish 후:
bluetape-rs-serialization = { version = "0.5", default-features = false, features = ["postcard"] }
```

Root facade에서는 별도의 `serialization-postcard` feature를 켭니다.

```toml
# 0.5.0 publish 전:
bluetape-rs = { git = "https://github.com/bluetape4k/bluetape-rs", features = ["serialization-postcard"] }

# 0.5.0 publish 후:
bluetape-rs = { version = "0.5", features = ["serialization-postcard"] }
```

Feature mapping으로 crate boundary를 명시적으로 유지합니다.

| 범위 | Focused-crate feature | Root-facade feature | 계약 |
|---|---|---|---|
| Serialization contract와 metadata | *(feature 없음)* | `serialization` | Type과 policy만 제공하며 binary adapter는 선택하지 않습니다. |
| Postcard binary adapter | `postcard` | `serialization-postcard` | Cache-first `postcard` format을 명시적으로 선택합니다. |
| Framework-free test assertion | `test-support` | `serialization-test-support` | Test helper만 제공하며 format이나 cache policy를 선택하지 않습니다. |

`0.5.0` line에서 cache-first binary payload를 사용할 때는 `postcard`를
명시적으로 선택합니다. Adapter는 format 자동 감지, runtime type 선택, 다른
version으로 fallback, cross-language compatibility 주장을 제공하지 않습니다.

```rust
use bluetape_rs_serialization::{Deserializer, PostcardSerializer, Serializer};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Account {
    id: String,
    flags: Vec<u8>,
}

let serializer = PostcardSerializer::<Account>::new_default()?;
let value = Account { id: "acct-111".to_owned(), flags: vec![1, 2] };
let payload = serializer.serialize(&value)?;
assert_eq!(serializer.deserialize(&payload)?, value);
# Ok::<(), bluetape_rs_serialization::SerializationError>(())
```

## Serialization test-support

plain `serde` DTO와 framework 없이 assertion을 재사용하려면 test dependency에
additive `test-support` feature를 켭니다.

```toml
[dev-dependencies]
bluetape-rs-serialization = { version = "0.5", default-features = false, features = ["postcard", "test-support"] }
```

Root facade를 사용하면 `bluetape-rs`에서 `serialization-postcard`와
`serialization-test-support`를 함께 활성화합니다.

```rust
use bluetape_rs_serialization::{
    PostcardSerializer, SerializedPayload,
    test_support::{assert_cache_payload_boundary, assert_malformed, assert_round_trip},
};

let serializer = PostcardSerializer::<Option<String>>::new_default()?;
let value = Some("캐시 값".to_owned());
let payload = assert_round_trip(&serializer, &value);
assert_cache_payload_boundary(&payload, serializer.config().max_payload_size());

let bytes = vec![0x80];
let metadata = serializer.config().metadata_for_size(bytes.len())?;
let malformed = SerializedPayload::new(bytes, metadata)?;
assert_malformed(&serializer, &malformed);
# Ok::<(), bluetape_rs_serialization::SerializationError>(())
```

`assert_error_kind`는 invalid metadata와 typed mismatch 실패를 모두 검증하고,
`assert_deserialize_error`는 format, version, target type에 대한 기대 실패를
명시하게 합니다. `assert_cache_payload_boundary`는 bytes/metadata 크기와
caller가 준 limit만 검사합니다. Cache, eviction, migration, schema-drift
정책은 구현하지 않습니다. Empty bytes는 adapter가 정한 경계이므로 unit-like
값은 허용될 수 있지만 ordinary value는 `MalformedInput`을 반환해야 합니다.
Payload 부재는 serialization 성공이 아니라 cache owner의 정책입니다.

## Contract와 adapter 경계

- `SerializationFormat`, `ContentType`, `AdapterId`, `PayloadVersion`가 stable metadata token을 검증합니다.
- `SerializationConfig`는 `StaticallyTyped`, `application/octet-stream`, envelope version `1`, 16 MiB 결과 크기 제한을 safe default로 유지합니다.
- `PostcardSerializer<T>`는 `postcard` feature에서만 제공되며 `T`는 compile-time에 고정됩니다. payload bytes가 Rust type을 선택하지 않습니다.
- canonical format과 adapter ID는 모두 `postcard`입니다. envelope version `1`은 Postcard wire-version marker가 아닙니다.
- decode 전에 metadata를 검증하고 malformed input과 trailing bytes를 거부하며 payload-free typed error를 반환합니다.
- unit-like 값(`()` 및 unit struct)의 empty encoding은 허용하지만 ordinary value의 empty input은 malformed입니다.

Postcard는 schema-driven이며 self-describing하지 않습니다. caller가 `postcard-v1` cache namespace 또는 key prefix를 소유하고, Rust schema나 envelope contract가 바뀌면 namespace도 바꿔야 합니다. Mixed-version reader, rollback, migration은 명시적인 caller 책임입니다. 이 adapter에는 automatic fallback, dynamic registry, payload가 선택하는 Rust type, cross-language compatibility 주장이 없습니다. Cross-language와 `serde` format 비교는 별도 review issue에서 수행합니다.

16 MiB 제한은 `postcard::to_allocvec`가 최종 byte vector를 만든 뒤 검사합니다. 중간 allocation, custom `Serialize`의 CPU/메모리 사용, decoded object allocation, nesting depth를 제한하는 hard bound가 아닙니다. Untrusted payload는 `TrustedInternal` 경계 밖에서 다루고, caller-supplied target에는 `StaticallyTyped`와 별도 outer resource policy를 사용합니다.

## Cache 실패와 rollout 정책

Metadata mismatch, malformed bytes, trailing bytes는 cache miss로 처리합니다. Cache owner는 entry를 evict하고 source of truth에서 rebuild하며 운영 정책에 따라 alert해야 합니다. Adapter는 다른 format이나 version으로 조용히 재시도하지 않습니다.

`UnsafeLegacyCompatibility`는 migration-only vocabulary로 남아 있으며 이 adapter가 거부합니다. Postcard가 runtime type을 선택하지 않으므로 `AllowListedTypes`도 거부합니다.

## 검증과 범위

Round-trip, malformed input, exact limit, metadata ordering, feature boundary, payload redaction을 위한 집중형 test가 있습니다. Issue #118은 benchmark 설계와 측정을 위한 후속 범위이며, 이 README는 성능 우위를 주장하지 않습니다.

JSON, Protobuf, Avro, Apache Fory, cross-repository benchmark 결과는 별도
`0.5.x` 작업이고, Testcontainers, SQL/SQLx integration, resilience policy,
cache coordination은 이후 milestone에서 다룹니다.
