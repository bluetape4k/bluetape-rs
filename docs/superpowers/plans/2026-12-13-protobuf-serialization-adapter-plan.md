# Protobuf Serialization Adapter Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Issue #116에 prost 기반 typed Protobuf adapter와 선택형 google.protobuf.Any 경계를 추가하고, 기존 cache-first serialization contract와 #118 benchmark provenance를 보존한다.

**Architecture:** 기존 bluetape-rs-serialization crate 안에 feature-gated ProtobufSerializer<T>를 추가한다. T: prost::Message를 compile-time target으로 고정하고, 기존 SerializationConfig, metadata policy, SerializedPayload, SerializationError를 재사용한다. protobuf-any는 ProtobufAnySerializer<T>로 분리해 T: prost::Name과 exact type URL 검사를 요구하며, 기존 Serde 기반 공통 trait에는 새 super-bound를 추가하지 않는다.

**Tech Stack:** Rust 2024, MSRV 1.85, prost 0.14.6, optional prost-types 0.14.6, existing serde/serde_json/postcard contracts, Cargo feature gating, checked-in prost::Message fixtures, Rustdoc, six-fixture benchmark harness.

---

## 1. 기준선, 권한, 범위

이 계획은 승인된 설계 문서 docs/superpowers/specs/2026-12-13-protobuf-serialization-adapter-design.md와 Step 2-R report docs/reviews/issue-116-spec-2r.md를 기준으로 한다.

| 항목 | 현재 값 |
|---|---|
| issue | #116 typed Protobuf serializer/deserializer adapter 추가 |
| milestone | 0.5.2 |
| repository | bluetape4k/bluetape-rs |
| worktree | .worktrees/feat-issue-116-protobuf-adapter |
| branch | feat/issue-116-protobuf-adapter |
| base | origin/develop at cf44e230da0432f09f31ad8c83e6c8cae3867711 |
| plan 작성 시 HEAD | 40ffcceb29eede1ebe17720582e3886fdc6adfe9 |
| Step 2-R receipt | 20261213T091603Z-82380f2b |
| Step 2-R final checksum | 8db9fb0f6e4effe70c671df3c0274e82439d870b3df64206f4e8791c13d178a8 |
| user-facing language | 한국어. 코드, API, 명령, URL, identifier는 원문 보존 |
| external side effect | 이 계획에는 PR, merge, publish, tag, release dispatch가 포함되지 않음 |

기존 docs/benchmark/serialization-0.5.0-* 산출물과 serialization-0.5.0-v1 fixture manifest는 수정하거나 덮어쓰지 않는다. 이번 plan의 구현 결과는 0.5.2 경로에 별도 생성한다.

## 2. 파일 소유권과 변경 경계

| 변경 단위 | 생성/수정 파일 | 소유 범위 |
|---|---|---|
| dependency와 feature graph | Cargo.toml, Cargo.lock, src/lib.rs, crates/serialization/Cargo.toml, crates/serialization/src/lib.rs, benchmark/serialization-benchmark/Cargo.toml | optional edge와 public feature 이름만 변경. 기존 default 의미 유지 |
| core adapter | crates/serialization/src/protobuf.rs, crates/serialization/tests/protobuf.rs | 일반 typed Protobuf metadata, encode/decode, error, size/security tests |
| Any adapter | crates/serialization/src/protobuf.rs, crates/serialization/tests/protobuf_any.rs, crates/serialization/tests/feature_off.rs | protobuf-any와 prost-types를 opt-in으로만 노출. dynamic registry 금지 |
| root facade | tests/serialization_protobuf.rs, src/lib.rs, Cargo.toml | serialization-protobuf* additive facade와 Rustdoc call path |
| benchmark | benchmark/serialization-benchmark/src/lib.rs, benchmark/serialization-benchmark/src/protobuf_fixtures.rs, 두 benchmark README | six-fixture mapping, format selection, report/raw provenance |
| public docs | README.md, README.ko.md, crates/serialization/README.md, crates/serialization/README.ko.md, WIP.md, CHANGELOG.md, Rustdoc files | feature/API/non-goal/rollout/validation parity |
| generated evidence | docs/benchmark/serialization-0.5.2-rust.csv, docs/benchmark/serialization-0.5.2-rust.md, docs/benchmark/raw/serialization-0.5.2-rust.txt | 0.5.0 baseline과 분리된 실행 결과와 checksum/read-back |

각 구현 task는 위 표의 쓰기 소유권을 벗어나지 않는다. 기존 공통 trait 파일과 fixture source of truth는 불필요하게 재구성하지 않는다.

## 3. 요구사항 추적표

| 설계 acceptance criterion | 계획 task | 검증 증거 |
|---|---|---|
| typed message round-trip과 Rustdoc example | 3, 7 | protobuf tests, root/focused Rustdoc, targeted cargo test/doc |
| malformed/truncated/oversized/wrong metadata의 typed payload-free error | 2, 3 | SerializationErrorKind, operation, redaction assertions |
| static target, no dynamic registry/type loading | 2, 3, 7 | incompatible target test, API surface inspection, non-goal docs |
| Any feature-off surface와 prost-types isolation | 1, 4, 5 | cfg compile probes, cargo tree --no-default-features, feature-specific tests |
| exact Name/type URL mismatch rejection | 4, 5 | static MalformedInput and URL/payload/source absence assertions |
| existing Serde/Postcard/JSON source compatibility | 2, 3, 8 | existing contract suite plus no-Serde Protobuf fixture and workspace tests |
| root/focused feature and README/Rustdoc naming parity | 1, 3, 7 | root probe, locale parity audit, git diff --check |
| six-fixture 0.5.2 comparison and setup-cost evidence | 6 | CSV/Markdown/raw output, cold/warm commands, cargo tree, checksums |
| rollout runbook and namespace/rollback contract | 7 | WIP.md, report provenance, writer→reader→miss/rebuild→rollback sequence |
| gRPC/tonic, Avro/Fory, dynamic registry 범위 제외 | 3, 5, 7 | dependency graph, diff scope, explicit docs non-goals |

## Task 1: 의존성·feature graph와 compile surface 고정

Files:

- Modify: Cargo.toml
- Modify: Cargo.lock
- Modify: src/lib.rs
- Modify: crates/serialization/Cargo.toml
- Modify: crates/serialization/src/lib.rs
- Modify: crates/serialization/tests/feature_off.rs
- Modify: benchmark/serialization-benchmark/Cargo.toml

- [ ] Step 1: workspace dependency와 focused feature를 추가한다.

Cargo.toml의 workspace dependency는 다음 edge를 사용한다.

~~~toml
[workspace.dependencies]
prost = { version = "0.14.6", default-features = false, features = ["std"] }
prost-types = { version = "0.14.6", default-features = false, features = ["std"] }
~~~

crates/serialization/Cargo.toml에는 다음 feature와 optional dependency를 추가한다.

~~~toml
[features]
default = []
json = ["dep:serde_json"]
postcard = ["dep:postcard"]
protobuf = ["dep:prost"]
protobuf-any = ["protobuf", "dep:prost-types"]
test-support = []

[dependencies]
prost = { workspace = true, optional = true }
prost-types = { workspace = true, optional = true }
~~~

root facade는 기존 feature를 바꾸지 않고 다음 additive mapping을 추가한다.

~~~toml
serialization-protobuf = ["serialization", "bluetape-rs-serialization?/protobuf"]
serialization-protobuf-any = [
  "serialization-protobuf",
  "bluetape-rs-serialization?/protobuf-any",
]
~~~

benchmark crate는 adapter가 실수로 함께 활성화되지 않도록 default=[]와 명시적 feature를 사용한다. checked-in Message derive를 위해 prost는 benchmark의 protobuf feature에서만 optional로 활성화한다.

~~~toml
[features]
default = []
postcard = ["bluetape-rs-serialization/postcard"]
json = ["bluetape-rs-serialization/json"]
protobuf = ["dep:prost", "bluetape-rs-serialization/protobuf"]
protobuf-any = ["protobuf", "bluetape-rs-serialization/protobuf-any"]

[dependencies]
prost = { workspace = true, optional = true, features = ["derive"] }
~~~

이 단계에서는 runtime 구현을 추가하지 않는다.

- [ ] Step 2: feature-off compile probe를 먼저 추가한다.

crates/serialization/tests/feature_off.rs에 다음 probe를 추가한다. unexpected_cfgs 허용은 기존 방식으로 유지한다.

~~~rust
#[cfg(bluetape_protobuf_feature_off_probe)]
use bluetape_rs_serialization::ProtobufSerializer;

#[cfg(bluetape_protobuf_any_feature_off_probe)]
use bluetape_rs_serialization::ProtobufAnySerializer;
~~~

root integration test tests/serialization_protobuf.rs에는 compile-time facade 경계를 확인할 최소 test skeleton을 추가한다. 구현 전에는 unresolved import 또는 missing type으로 실패해야 한다.

~~~rust
#![cfg(feature = "serialization-protobuf")]

#[test]
fn root_facade_exposes_protobuf_serializer() {
    let _ = bluetape_rs::serialization::ProtobufSerializer::<u32>::new_default();
}
~~~

- [ ] Step 3: dependency graph와 lockfile을 검증한다.

Run:

~~~bash
cargo metadata --locked --format-version 1
cargo tree -p bluetape-rs-serialization --no-default-features
cargo tree -p bluetape-rs-serialization --no-default-features --features protobuf
cargo tree -p bluetape-rs-serialization --no-default-features --features protobuf-any
cargo check -p bluetape-rs-serialization --no-default-features --locked
cargo check -p bluetape-rs-serialization --no-default-features --features protobuf --locked
RUSTFLAGS='--cfg bluetape_protobuf_feature_off_probe' cargo check -p bluetape-rs-serialization --no-default-features --locked
~~~

Expected evidence: no prost edge in the no-feature graph, prost only in protobuf, prost-types only in protobuf-any, and the ordinary feature-off check succeeds before the adapter tests are compiled. The explicit RUSTFLAGS probe must fail with an unavailable import, proving that the public type is not accidentally exposed without its feature.

- [ ] Step 4: task boundary commit을 만든다.

~~~bash
git add Cargo.toml Cargo.lock src/lib.rs crates/serialization/Cargo.toml crates/serialization/src/lib.rs crates/serialization/tests/feature_off.rs benchmark/serialization-benchmark/Cargo.toml
git commit -m $'protobuf feature graph를 additive 경계로 고정\n\nConstraint: 기존 default와 Postcard/JSON feature contract를 변경하지 않는다.\nRejected: prost를 normal dependency로 항상 포함하는 방식 | feature-off compile surface가 넓어진다.\nConfidence: high\nScope-risk: moderate\nDirective: protobuf-any는 prost-types와 함께 opt-in 상태를 유지한다.\nTested: cargo metadata --locked; cargo tree feature edge inspection\nNot-tested: runtime adapter behavior'
~~~

Expected: commit succeeds and no production Protobuf implementation is present yet.

## Task 2: 일반 Protobuf adapter의 RED 테스트 작성

Files:

- Create: crates/serialization/tests/protobuf.rs
- Modify: tests/serialization_protobuf.rs

- [ ] Step 1: Serde derive가 없는 AccountProfile fixture와 canonical config helper를 작성한다.

~~~rust
#[derive(Clone, PartialEq, prost::Message)]
struct AccountProfile {
    #[prost(uint64, tag = "1")]
    id: u64,
    #[prost(string, tag = "2")]
    name: String,
}

fn canonical_config() -> SerializationConfig {
    SerializationConfig::new(
        SerializationFormat::new("protobuf").unwrap(),
        AdapterId::new("prost").unwrap(),
    )
    .unwrap()
    .with_content_type(ContentType::new("application/protobuf").unwrap())
}

#[derive(Clone, PartialEq, prost::Message)]
struct OtherTarget {
    #[prost(bool, tag = "1")]
    marker: bool,
}

fn payload_for<T>(serializer: &ProtobufSerializer<T>, bytes: Vec<u8>) -> SerializedPayload {
    let metadata = serializer.config().metadata_for_size(bytes.len()).unwrap();
    SerializedPayload::new(bytes, metadata).unwrap()
}

fn metadata_with_format<T>(
    serializer: &ProtobufSerializer<T>,
    format: &str,
    payload_size: usize,
) -> PayloadMetadata {
    PayloadMetadata::new(
        SerializationFormat::new(format).unwrap(),
        serializer.config().content_type().clone(),
        serializer.config().version(),
        serializer.config().trust_profile(),
        serializer.config().adapter_id().clone(),
        payload_size,
    )
}
~~~

The fixture must not derive or implement serde::Serialize/serde::Deserialize.

- [ ] Step 2: constructor and metadata tests를 작성한다.

Required test names and assertions:

~~~rust
#[test]
fn new_default_uses_protobuf_v1_safe_defaults() {
    let serializer = ProtobufSerializer::<AccountProfile>::new_default().unwrap();
    assert_eq!(serializer.config().format().as_str(), "protobuf");
    assert_eq!(serializer.config().content_type().as_str(), "application/protobuf");
    assert_eq!(serializer.config().adapter_id().as_str(), "prost");
    assert_eq!(serializer.config().version().get(), 1);
    assert_eq!(serializer.config().max_payload_size(), DEFAULT_MAX_PAYLOAD_SIZE);
}

#[test]
fn new_accepts_trusted_internal_and_statically_typed() {
    for profile in [SerializationTrustProfile::TrustedInternal, SerializationTrustProfile::StaticallyTyped] {
        let config = canonical_config().with_trust_profile(profile).unwrap();
        assert!(ProtobufSerializer::<AccountProfile>::new(config).is_ok());
    }
}

#[test]
fn new_rejects_wrong_format_content_adapter_version_and_trust_profile() {
    let wrong_format = SerializationConfig::new(
        SerializationFormat::new("binary").unwrap(),
        AdapterId::new("prost").unwrap(),
    ).unwrap().with_content_type(ContentType::new("application/protobuf").unwrap());
    assert_eq!(ProtobufSerializer::<AccountProfile>::new(wrong_format).unwrap_err().kind(), SerializationErrorKind::InvalidConfig);
}

#[test]
fn constructor_does_not_require_serde_traits() {
    let _: ProtobufSerializer<AccountProfile> = ProtobufSerializer::new_default().unwrap();
}
~~~

format, content_type, adapter_id, version, trust_profile, and max_payload_size values must be asserted individually rather than only checking that construction succeeds.

- [ ] Step 3: success and wire-compatibility RED tests를 작성한다.

~~~rust
#[test]
fn round_trips_account_profile_without_serde() {
    let serializer = ProtobufSerializer::<AccountProfile>::new_default().unwrap();
    let value = AccountProfile { id: 42, name: "cache-entry".to_owned() };
    let payload = serializer.serialize_message(&value).unwrap();
    assert_eq!(serializer.deserialize_message(&payload).unwrap(), value);
}

#[test]
fn decodes_known_wire_fixture_and_reencodes_without_unknown_fields() {
    let serializer = ProtobufSerializer::<AccountProfile>::new_default().unwrap();
    let bytes = vec![0x08, 0x2a, 0x12, 0x0b, b'c', b'a', b'c', b'h', b'e', b'-', b'e', b'n', b't', b'r', b'y'];
    let payload = payload_for(&serializer, bytes);
    let decoded = serializer.deserialize_message(&payload).unwrap();
    assert_eq!(decoded.name, "cache-entry");
    assert_eq!(serializer.serialize_message(&decoded).unwrap().bytes(), payload.bytes());
}

#[test]
fn unknown_fields_are_skipped_and_dropped_on_reencode() {
    let serializer = ProtobufSerializer::<AccountProfile>::new_default().unwrap();
    let mut bytes = serializer.serialize_message(&AccountProfile { id: 42, name: "cache-entry".to_owned() }).unwrap().bytes().to_vec();
    bytes.extend_from_slice(&[0x18, 0x01]);
    let decoded = serializer.deserialize_message(&payload_for(&serializer, bytes)).unwrap();
    let reencoded = serializer.serialize_message(&decoded).unwrap();
    assert_eq!(reencoded.bytes(), &[0x08, 0x2a, 0x12, 0x0b, b'c', b'a', b'c', b'h', b'e', b'-', b'e', b'n', b't', b'r', b'y']);
}

#[test]
fn incompatible_target_is_static_and_never_dynamic_dispatch() {
    let source = ProtobufSerializer::<AccountProfile>::new_default().unwrap();
    let payload = source.serialize_message(&AccountProfile { id: 42, name: "cache-entry".to_owned() }).unwrap();
    let target = ProtobufSerializer::<OtherTarget>::new_default().unwrap();
    assert_eq!(target.deserialize_message(&payload).unwrap_err().kind(), SerializationErrorKind::MalformedInput);
}
~~~

The unknown-field test must assert the decoded value and the re-encoded bytes separately. It must not claim that a wire-compatible target is detected at runtime.

- [ ] Step 4: failure, metadata ordering, size, and redaction RED tests를 작성한다.

~~~rust
#[test]
fn decode_rejects_truncated_and_invalid_wire_as_payload_free_malformed_input() {
    let serializer = ProtobufSerializer::<AccountProfile>::new_default().unwrap();
    for bytes in [vec![0x08], vec![0xff], vec![0x12, 0x05, b'x']] {
        let error = serializer.deserialize_message(&payload_for(&serializer, bytes)).unwrap_err();
        assert_eq!(error.kind(), SerializationErrorKind::MalformedInput);
        assert_eq!(error.operation(), Some(SerializationOperation::Deserialize));
        assert!(!error.to_string().contains("payload"));
    }
}

#[test]
fn decode_validates_metadata_and_size_before_prost_parser() {
    let serializer = ProtobufSerializer::<AccountProfile>::new_default().unwrap();
    let wrong_metadata = metadata_with_format(&serializer, "binary", 1);
    let wrong_payload = SerializedPayload::new(vec![0xff], wrong_metadata).unwrap();
    assert_eq!(serializer.deserialize_message(&wrong_payload).unwrap_err().kind(), SerializationErrorKind::FormatMismatch);
    let limited = ProtobufSerializer::<AccountProfile>::new(canonical_config().with_max_payload_size(1).unwrap()).unwrap();
    let oversized = payload_for(&limited, vec![0xff, 0xff]);
    assert_eq!(limited.deserialize_message(&oversized).unwrap_err().kind(), SerializationErrorKind::PayloadSizeLimitExceeded);
}

#[test]
fn oversized_encode_is_rejected_after_message_encoding() {
    let serializer = ProtobufSerializer::<AccountProfile>::new(canonical_config().with_max_payload_size(1).unwrap()).unwrap();
    let error = serializer.serialize_message(&AccountProfile { id: 42, name: "cache-entry".to_owned() }).unwrap_err();
    assert_eq!(error.kind(), SerializationErrorKind::PayloadSizeLimitExceeded);
    assert_eq!(error.operation(), Some(SerializationOperation::Serialize));
}

#[test]
fn adapter_errors_do_not_expose_payload_or_decode_source() {
    let serializer = ProtobufSerializer::<AccountProfile>::new_default().unwrap();
    let error = serializer.deserialize_message(&payload_for(&serializer, b"SECRET_PROTOBUF_PAYLOAD".to_vec())).unwrap_err();
    let rendered = format!("{error}\\n{error:?}");
    assert!(!rendered.contains("SECRET_PROTOBUF_PAYLOAD"));
    assert!(!error.source().map(ToString::to_string).unwrap_or_default().contains("SECRET_PROTOBUF_PAYLOAD"));
}
~~~

Each failure assertion must check SerializationErrorKind, the expected SerializationOperation, and that error Debug/Display/source do not contain raw payload bytes, field snippets, or a secret sentinel.

- [ ] Step 5: focused RED run을 실행한다.

~~~bash
cargo test -p bluetape-rs-serialization --no-default-features --features protobuf --test protobuf --locked
cargo test -p bluetape-rs --no-default-features --features serialization-protobuf --test serialization_protobuf --locked
~~~

Expected: FAIL because ProtobufSerializer and its methods are not implemented; the test code itself must compile far enough to prove the failure is at the missing adapter boundary.

## Task 3: 일반 ProtobufSerializer<T> 최소 구현과 GREEN

Files:

- Create: crates/serialization/src/protobuf.rs
- Modify: crates/serialization/src/lib.rs
- Modify: crates/serialization/tests/protobuf.rs

- [ ] Step 1: module registration, public type, and canonical configuration을 구현한다.

crates/serialization/src/lib.rs는 다음 registration/re-export 형태를 사용한다.

~~~rust
#[cfg(feature = "protobuf")]
mod protobuf;

#[cfg(feature = "protobuf")]
pub use protobuf::ProtobufSerializer;

#[cfg(feature = "protobuf-any")]
pub use protobuf::ProtobufAnySerializer;
~~~

The core type and constructors have these exact signatures:

~~~rust
#[cfg(feature = "protobuf")]
pub struct ProtobufSerializer<T> {
    config: SerializationConfig,
    marker: PhantomData<fn() -> T>,
}

impl<T> ProtobufSerializer<T> {
    pub fn new_default() -> Result<Self, SerializationError>;
    pub fn new(config: SerializationConfig) -> Result<Self, SerializationError>;
    pub fn config(&self) -> &SerializationConfig;
}

impl<T: prost::Message> ProtobufSerializer<T> {
    pub fn serialize_message(&self, value: &T) -> Result<SerializedPayload, SerializationError>;
}

impl<T: prost::Message + Default> ProtobufSerializer<T> {
    pub fn deserialize_message(&self, payload: &SerializedPayload) -> Result<T, SerializationError>;
}
~~~

new must accept only canonical format/content/adapter/version and TrustedInternal or StaticallyTyped; it must reject AllowListedTypes and UnsafeLegacyCompatibility.

- [ ] Step 2: metadata-first encode/decode와 static error mapping을 구현한다.

The implementation follows this order:

~~~rust
let bytes = value.encode_to_vec();
let metadata = self.config.metadata_for_size(bytes.len())?;
SerializedPayload::new(bytes, metadata)
~~~

~~~rust
self.expected_metadata().validate(payload.metadata(), payload.bytes().len())?;
T::decode(payload.bytes()).map_err(|_| static_malformed())
~~~

The actual repository error constructor and PayloadMetadataPolicy signature must be used after reading src/error.rs and src/metadata.rs; no new error enum variant is introduced. Any adapter source is redacted or replaced by a static reason, and max_payload_size is checked before T::decode.

- [ ] Step 3: targeted GREEN run과 public Rustdoc을 확인한다.

~~~bash
cargo fmt --all
cargo test -p bluetape-rs-serialization --no-default-features --features protobuf --test protobuf --locked
cargo test -p bluetape-rs --no-default-features --features serialization-protobuf --test serialization_protobuf --locked
cargo doc -p bluetape-rs-serialization --no-default-features --features protobuf --no-deps
~~~

Expected: all Task 2 tests PASS; Rustdoc contains a compile-ready AccountProfile call example and explains that the 16 MiB cap is a byte pre-parser cap, not an object/CPU/depth bound.

- [ ] Step 4: core task boundary commit을 만든다.

~~~bash
git add crates/serialization/src/protobuf.rs crates/serialization/src/lib.rs crates/serialization/tests/protobuf.rs tests/serialization_protobuf.rs
git commit -m $'typed Protobuf adapter를 static target contract로 구현\n\nConstraint: 기존 Serde trait와 metadata/error contract를 보존한다.\nRejected: BinarySerializer blanket 구현 | 기존 generic caller의 bound와 API 의미를 바꾼다.\nConfidence: high\nScope-risk: moderate\nDirective: payload는 Rust type을 선택하지 않으며 namespace와 schema policy는 caller가 소유한다.\nTested: protobuf focused tests; root facade test; protobuf Rustdoc\nNot-tested: protobuf-any and cross-format benchmark'
~~~

## Task 4: protobuf-any RED 테스트와 exact type URL 계약

Files:

- Create: crates/serialization/tests/protobuf_any.rs
- Modify: crates/serialization/tests/feature_off.rs
- Modify: tests/serialization_protobuf.rs

- [ ] Step 1: Name fixture와 Any metadata helper를 작성한다.

Use a checked-in fixture with an explicit, deterministic prost::Name implementation or the generated-style Name contract. The test must pin the exact URL used by both encoder and decoder.

~~~rust
#[derive(Clone, PartialEq, prost::Message)]
struct AccountProfile {
    #[prost(uint64, tag = "1")]
    id: u64,
    #[prost(string, tag = "2")]
    name: String,
}

impl prost::Name for AccountProfile {
    const NAME: &'static str = "bluetape.cache.AccountProfile";
    const PACKAGE: &'static str = "bluetape.cache";
    fn type_url() -> String {
        "type.googleapis.com/bluetape.cache.AccountProfile".to_owned()
    }
}

#[derive(Clone, PartialEq, prost::Message)]
struct OtherNamedTarget {
    #[prost(uint64, tag = "1")]
    id: u64,
}

impl prost::Name for OtherNamedTarget {
    const NAME: &'static str = "bluetape.cache.OtherNamedTarget";
    const PACKAGE: &'static str = "bluetape.cache";
    fn type_url() -> String {
        "type.googleapis.com/bluetape.cache.OtherNamedTarget".to_owned()
    }
}

fn payload_for_any<T>(
    serializer: &ProtobufAnySerializer<T>,
    bytes: Vec<u8>,
) -> SerializedPayload {
    let metadata = serializer.config().metadata_for_size(bytes.len()).unwrap();
    SerializedPayload::new(bytes, metadata).unwrap()
}
~~~

If the installed prost::Name trait signature differs, use the exact 0.14.6 source signature and keep the same fully qualified URL; record the source-backed adjustment in the implementation evidence.

- [ ] Step 2: Any success and negative tests를 작성한다.

~~~rust
#[test]
fn any_round_trip_checks_exact_target_url() {
    let serializer = ProtobufAnySerializer::<AccountProfile>::new_default().unwrap();
    let value = AccountProfile { id: 42, name: "cache-entry".to_owned() };
    let payload = serializer.serialize_message(&value).unwrap();
    assert_eq!(serializer.deserialize_message(&payload).unwrap(), value);
    assert_eq!(AccountProfile::type_url(), "type.googleapis.com/bluetape.cache.AccountProfile");
}

#[test]
fn any_rejects_wrong_type_url_without_payload_or_url_leak() {
    let serializer = ProtobufAnySerializer::<AccountProfile>::new_default().unwrap();
    let wrong = prost_types::Any { type_url: "type.googleapis.com/other.Type".to_owned(), value: vec![0x08, 0x2a] };
    let payload = payload_for_any(&serializer, wrong.encode_to_vec());
    let error = serializer.deserialize_message(&payload).unwrap_err();
    assert_eq!(error.kind(), SerializationErrorKind::MalformedInput);
    assert!(error.to_string().contains("protobuf Any type URL mismatch"));
    assert!(!format!("{error:?}").contains("other.Type"));
}

#[test]
fn any_rejects_other_name_target_even_when_wire_bytes_decode() {
    let serializer = ProtobufAnySerializer::<AccountProfile>::new_default().unwrap();
    let other = prost_types::Any { type_url: OtherNamedTarget::type_url(), value: vec![0x08, 0x2a] };
    let error = serializer.deserialize_message(&payload_for_any(&serializer, other.encode_to_vec())).unwrap_err();
    assert_eq!(error.kind(), SerializationErrorKind::MalformedInput);
}

#[test]
fn any_constructor_uses_distinct_prost_any_adapter_id() {
    let serializer = ProtobufAnySerializer::<AccountProfile>::new_default().unwrap();
    assert_eq!(serializer.config().adapter_id().as_str(), "prost-any");
}
~~~

The mismatch reason must be exactly protobuf Any type URL mismatch, and the error must not contain the actual URL, Any bytes, serialized value, or prost source chain.

- [ ] Step 3: feature-off and feature-on commands를 실행한다.

~~~bash
cargo test -p bluetape-rs-serialization --no-default-features --features protobuf-any --test protobuf_any --locked
cargo test -p bluetape-rs-serialization --no-default-features --locked
cargo tree -p bluetape-rs-serialization --no-default-features
~~~

Expected RED result: Any tests fail until the implementation exists; no-feature tree contains neither prost nor prost-types, and the feature-off compile probe cannot import the Any API under the probe cfg.

## Task 5: ProtobufAnySerializer<T> 구현과 GREEN

Files:

- Modify: crates/serialization/src/protobuf.rs
- Modify: crates/serialization/tests/protobuf_any.rs
- Modify: crates/serialization/tests/feature_off.rs
- Modify: tests/serialization_protobuf.rs

- [ ] Step 1: Any type와 constructor를 추가한다.

~~~rust
#[cfg(feature = "protobuf-any")]
pub struct ProtobufAnySerializer<T> {
    config: SerializationConfig,
    marker: PhantomData<fn() -> T>,
}

impl<T> ProtobufAnySerializer<T> {
    pub fn new_default() -> Result<Self, SerializationError>;
    pub fn new(config: SerializationConfig) -> Result<Self, SerializationError>;
    pub fn config(&self) -> &SerializationConfig;
}

impl<T: prost::Message + prost::Name> ProtobufAnySerializer<T> {
    pub fn serialize_message(&self, value: &T) -> Result<SerializedPayload, SerializationError>;
}

impl<T: prost::Message + prost::Name + Default> ProtobufAnySerializer<T> {
    pub fn deserialize_message(&self, payload: &SerializedPayload) -> Result<T, SerializationError>;
}
~~~

Any canonical adapter ID is prost-any; format, content type, version, trust profile, metadata-first ordering, and byte cap follow the core adapter.

- [ ] Step 2: Any encode/decode 순서를 구현한다.

~~~rust
let any = prost_types::Any::from_msg(value)?;
let bytes = any.encode_to_vec();
let metadata = self.config.metadata_for_size(bytes.len())?;
SerializedPayload::new(bytes, metadata)
~~~

~~~rust
self.expected_metadata().validate(payload.metadata(), payload.bytes().len())?;
let any = prost_types::Any::decode(payload.bytes()).map_err(|_| static_malformed())?;
if any.type_url != T::type_url() {
    return Err(static_malformed_with_reason("protobuf Any type URL mismatch"));
}
any.to_msg::<T>().map_err(|_| static_malformed())
~~~

The exact 0.14.6 Any::from_msg/Any::to_msg return types must be checked against the locked dependency before implementation. Error mapping must never preserve the URL or source.

- [ ] Step 3: Any GREEN and feature isolation을 검증한다.

~~~bash
cargo fmt --all
cargo test -p bluetape-rs-serialization --no-default-features --features protobuf-any --test protobuf_any --locked
cargo test -p bluetape-rs --no-default-features --features serialization-protobuf-any --test serialization_protobuf --locked
cargo check -p bluetape-rs-serialization --no-default-features --locked
cargo tree -p bluetape-rs-serialization --no-default-features --features protobuf-any
~~~

Expected: Any tests PASS, root facade compiles, no-feature graph excludes prost-types, and protobuf-any graph contains prost-types only through the optional edge.

- [ ] Step 4: Any task boundary commit을 만든다.

~~~bash
git add crates/serialization/src/protobuf.rs crates/serialization/tests/protobuf_any.rs crates/serialization/tests/feature_off.rs tests/serialization_protobuf.rs
git commit -m $'Protobuf Any를 exact type URL 경계로 분리\n\nConstraint: Any는 opt-in convenience wrapper이며 인증이나 dynamic registry가 아니다.\nRejected: runtime registry와 fallback decode | static target과 payload-free mismatch error를 약화한다.\nConfidence: high\nScope-risk: moderate\nDirective: type URL/package 변경은 caller namespace와 명시적 migration으로 처리한다.\nTested: protobuf-any focused tests; feature-off graph; root Any facade\nNot-tested: benchmark report generation'
~~~

## Task 6: six-fixture compatibility fixture와 0.5.2 benchmark

Files:

- Create: benchmark/serialization-benchmark/src/protobuf_fixtures.rs
- Modify: benchmark/serialization-benchmark/src/lib.rs
- Modify: benchmark/serialization-benchmark/Cargo.toml
- Modify: benchmark/serialization-benchmark/README.md
- Modify: benchmark/serialization-benchmark/README.ko.md
- Create: docs/benchmark/serialization-0.5.2-rust.csv
- Create: docs/benchmark/serialization-0.5.2-rust.md
- Create: docs/benchmark/raw/serialization-0.5.2-rust.txt

- [ ] Step 1: checked-in Protobuf fixture definitions와 canonical mapping test를 작성한다.

protobuf_fixtures.rs에는 prost::Message derive를 사용하는 다음 message를 정의하고, lib.rs에는 cfg(feature = "protobuf") mod protobuf_fixtures;를 등록한다. protoc/prost-build는 benchmark runtime에 포함하지 않는다.

~~~rust
#[derive(Clone, PartialEq, prost::Message)]
pub struct NestedChild {
    #[prost(bool, tag = "1")]
    pub enabled: bool,
    #[prost(string, repeated, tag = "2")]
    pub tags: Vec<String>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct SmallNestedDto {
    #[prost(uint64, tag = "1")]
    pub id: u64,
    #[prost(string, tag = "2")]
    pub name: String,
    #[prost(message, optional, tag = "3")]
    pub child: Option<NestedChild>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct CollectionItem {
    #[prost(uint32, tag = "1")]
    pub id: u32,
    #[prost(string, tag = "2")]
    pub value: String,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct CollectionPayload {
    #[prost(message, repeated, tag = "1")]
    pub items: Vec<CollectionItem>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct UnicodePayload {
    #[prost(string, tag = "1")]
    pub title: String,
    #[prost(string, repeated, tag = "2")]
    pub paragraphs: Vec<String>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct NumericPayload {
    #[prost(int64, repeated, tag = "1")]
    pub signed: Vec<i64>,
    #[prost(uint64, repeated, tag = "2")]
    pub unsigned: Vec<u64>,
    #[prost(double, repeated, tag = "3")]
    pub ratios: Vec<f64>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct OptionalString {
    #[prost(string, optional, tag = "1")]
    pub value: Option<String>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct OptionalPayload {
    #[prost(string, optional, tag = "1")]
    pub present: Option<String>,
    #[prost(uint64, optional, tag = "2")]
    pub absent: Option<u64>,
    #[prost(message, repeated, tag = "3")]
    pub mixed: Vec<OptionalString>,
    #[prost(message, optional, tag = "4")]
    pub nested: Option<NestedChild>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct CacheRecord {
    #[prost(string, tag = "1")]
    pub key: String,
    #[prost(string, tag = "2")]
    pub value: String,
    #[prost(uint32, tag = "3")]
    pub version: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct MediumCachePayload {
    #[prost(string, tag = "1")]
    pub namespace: String,
    #[prost(string, tag = "2")]
    pub cache_key: String,
    #[prost(string, repeated, tag = "3")]
    pub tags: Vec<String>,
    #[prost(message, repeated, tag = "4")]
    pub records: Vec<CacheRecord>,
}
~~~

The exact fields, tags, scalar widths, optional/repeated mapping, Unicode text, and deterministic record values must match the approved spec table and docs/benchmark/serialization-fixtures.tsv. Add unit tests that compare each constructed message against its canonical field mapping and fnv1a64 source checksum.

- [ ] Step 2: format selection과 shared row schema를 구현한다.

benchmark/serialization-benchmark/src/lib.rs는 feature-gated adapters를 같은 BenchmarkRow/CSV schema로 실행한다.

~~~rust
#[cfg(feature = "postcard")]
fn collect_postcard_rows(...) -> Result<Vec<BenchmarkRow>, BenchmarkError>;

#[cfg(feature = "json")]
fn collect_json_rows(...) -> Result<Vec<BenchmarkRow>, BenchmarkError>;

#[cfg(feature = "protobuf")]
fn collect_protobuf_rows(...) -> Result<Vec<BenchmarkRow>, BenchmarkError>;
~~~

Each adapter path must include metadata creation/validation, not only raw encode_to_vec/decode. protobuf-any is diagnostic-only and must not enter the default comparable table.

- [ ] Step 3: baseline preservation과 0.5.2 output 경로를 검증한다.

~~~bash
git diff -- docs/benchmark/serialization-0.5.0-rust.csv docs/benchmark/serialization-0.5.0-rust.md docs/benchmark/raw/serialization-0.5.0-rust.txt docs/benchmark/serialization-fixtures.tsv docs/benchmark/serialization-fixtures-manifest.csv
~~~

Expected: no diff for the 0.5.0 baseline or fixture manifest.

- [ ] Step 4: 0.5.2 benchmark을 실행하고 provenance를 기록한다.

~~~bash
cargo run -p serialization-benchmark --release --locked --no-default-features --features postcard,json,protobuf -- --output docs/benchmark/serialization-0.5.2-rust.csv --report docs/benchmark/serialization-0.5.2-rust.md --raw-output docs/benchmark/raw/serialization-0.5.2-rust.txt
CARGO_TARGET_DIR=target/issue-116-bench-cold-1 cargo build -p serialization-benchmark --release --locked --features protobuf
CARGO_TARGET_DIR=target/issue-116-bench-cold-2 cargo build -p serialization-benchmark --release --locked --features protobuf
CARGO_TARGET_DIR=target/issue-116-bench-cold-3 cargo build -p serialization-benchmark --release --locked --features protobuf
CARGO_TARGET_DIR=target/issue-116-bench-warm cargo build -p serialization-benchmark --release --locked --features protobuf
CARGO_TARGET_DIR=target/issue-116-bench-warm cargo build -p serialization-benchmark --release --locked --features protobuf
CARGO_TARGET_DIR=target/issue-116-bench-warm cargo build -p serialization-benchmark --release --locked --features protobuf
cargo tree -p serialization-benchmark --all-features
shasum -a 256 docs/benchmark/serialization-0.5.2-rust.csv docs/benchmark/serialization-0.5.2-rust.md docs/benchmark/raw/serialization-0.5.2-rust.txt
~~~

The Markdown report must record owner, source commit, exact command, toolchain, platform/CPU, fixture source and manifest version, artifact paths, SHA-256 read-back, cold/warm raw observations and medians, allocations-not-instrumented, and the fact that the result is not a universal performance ranking.

- [ ] Step 5: benchmark docs를 업데이트하고 task commit을 만든다.

The two benchmark READMEs must explain both the preserved 0.5.0 command and the new 0.5.2 cross-format command, feature combinations, output paths, Any exclusion, fixture provenance, and setup-cost caveats.

~~~bash
git add benchmark/serialization-benchmark/Cargo.toml benchmark/serialization-benchmark/src/lib.rs benchmark/serialization-benchmark/src/protobuf_fixtures.rs benchmark/serialization-benchmark/README.md benchmark/serialization-benchmark/README.ko.md docs/benchmark/serialization-0.5.2-rust.csv docs/benchmark/serialization-0.5.2-rust.md docs/benchmark/raw/serialization-0.5.2-rust.txt
git commit -m $'동일 fixture로 Protobuf benchmark provenance를 추가\n\nConstraint: 0.5.0 Postcard baseline과 serialization-0.5.0-v1 manifest를 보존한다.\nRejected: raw wire-only 비교 | metadata envelope와 caller-visible contract 비용을 누락한다.\nConfidence: medium\nScope-risk: broad\nDirective: benchmark 결과는 현재 six-fixture matrix의 관측값으로만 해석한다.\nTested: 0.5.2 benchmark; cold/warm build matrix; cargo tree; baseline diff check\nNot-tested: allocation instrumentation'
~~~

## Task 7: public Rustdoc, README parity, WIP/CHANGELOG, rollout contract

Files:

- Modify: src/lib.rs
- Modify: crates/serialization/src/lib.rs
- Modify: crates/serialization/src/protobuf.rs
- Modify: README.md
- Modify: README.ko.md
- Modify: crates/serialization/README.md
- Modify: crates/serialization/README.ko.md
- Modify: WIP.md
- Modify: CHANGELOG.md

- [ ] Step 1: Rustdoc와 crate/root README 사용 예제를 동기화한다.

The focused crate example must retain the exact adapter-specific call shape:

~~~rust
let adapter = ProtobufSerializer::<AccountProfile>::new_default()?;
let payload = adapter.serialize_message(&value)?;
let decoded = adapter.deserialize_message(&payload)?;
~~~

The root facade example must use features = ["serialization-protobuf"]; Any example must use features = ["serialization-protobuf-any"] and explain the Name requirement. Both locale files must contain the same feature names, API identifiers, scope, and caveats.

- [ ] Step 2: compatibility, trust, and non-goal sections를 작성한다.

Documents must state that:

- existing Serde-based Serializer<T>/Deserializer<T>/BinarySerializer<T> contracts are unchanged;
- Protobuf uses serialize_message/deserialize_message and does not require Serde derives;
- StaticallyTyped fixes the code target but is not authentication, integrity, or hostile-input resource protection;
- the 16 MiB limit is only a pre-parser byte cap;
- protobuf-v1-* and protobuf-any-v1-* namespace, migration, rollback, eviction, encryption, and compression remain caller-owned;
- gRPC/tonic, dynamic registry, Avro/Fory, and automatic fallback are outside Issue #116.

- [ ] Step 3: WIP.md rollout runbook을 추가한다.

The 0.5.2 section must record this exact order with owner and observation command fields:

~~~text
1. 새 writer를 protobuf-v1-* 또는 protobuf-any-v1-* namespace로 전환한다.
2. 검증된 reader를 같은 namespace로 전환한다.
3. 의도적인 cache miss를 관찰하고 typed payload를 rebuild한다.
4. metadata/type URL/fixture checksum 불일치가 발견되면 정해진 rollback trigger를 실행한다.
~~~

The runbook must say that writer/reader simultaneous rollout is never inferred and that raw payload bytes are not logged.

- [ ] Step 4: 한국어 CHANGELOG와 validation commands를 갱신한다.

Use 추가, 변경, 버그 수정, 제거 headings where applicable. Include the focused Protobuf tests, root facade tests, workspace/all-features checks, clippy, Rustdoc, benchmark provenance, and the 0.5.0 baseline preservation caveat.

- [ ] Step 5: docs parity와 writer read-back을 실행한다.

~~~bash
git diff --check
node /Users/debop/.codex/skills/bluetape-writer/scripts/audit-korean-terms.mjs README.ko.md crates/serialization/README.ko.md WIP.md CHANGELOG.md benchmark/serialization-benchmark/README.ko.md
~~~

Expected: no diff-check errors, no terminology audit errors, and a manual file-level parity table in the Step 3 evidence.

## Task 8: 전체 검증, risk rerun, and handoff

Files:

- Verify all files changed by Tasks 1–7
- Do not modify unrelated crates or 0.5.0 baseline artifacts

- [ ] Step 1: targeted and feature-isolation tests를 순서대로 실행한다.

~~~bash
cargo fmt --all --check
cargo test -p bluetape-rs-serialization --no-default-features --features protobuf --locked
cargo test -p bluetape-rs-serialization --no-default-features --features protobuf-any --locked
cargo test -p bluetape-rs-serialization --no-default-features --locked
cargo test -p bluetape-rs --no-default-features --features serialization-protobuf --locked
cargo test -p bluetape-rs --no-default-features --features serialization-protobuf-any --locked
~~~

Expected: focused core, Any, feature-off, root facade and existing no-feature tests all PASS.

- [ ] Step 2: proportional workspace quality checks를 실행한다.

~~~bash
cargo test --workspace --all-features --locked
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --all-features --no-deps
git diff --check
~~~

Expected: all commands exit 0. A retry-green result does not erase an earlier failure; any failure requires raw output diagnosis, repair, and a complete rerun of the affected sequence.

- [ ] Step 3: repository hazards와 scope를 read-back한다.

~~~bash
git diff --stat
git diff --name-only --diff-filter=ACMRT
git status --short --branch
git diff -- docs/benchmark/serialization-0.5.0-rust.csv docs/benchmark/serialization-0.5.0-rust.md docs/benchmark/raw/serialization-0.5.0-rust.txt docs/benchmark/serialization-fixtures.tsv docs/benchmark/serialization-fixtures-manifest.csv
~~~

Expected: changed files are limited to the ownership table; 0.5.0 baseline and fixture manifest are unchanged; no gRPC/tonic, dynamic registry, Avro/Fory, or build-time prost-build production dependency appears.

- [ ] Step 4: concrete N/A hazards를 기록한다.

Testcontainers/real DB/network service, async cancellation, streaming EOF, resource lifecycle, module split, and coverage aggregation are N/A because this issue adds a synchronous pure serialization adapter in an existing crate and a checked-in benchmark fixture. The evidence is the source/module graph and the commands above; no generic skip is accepted.

- [ ] Step 5: implementation handoff을 준비한다.

After all validation passes, create the implementation verifier evidence mapping each acceptance row to a command and artifact path. Do not create a PR or claim merge readiness until Step 6-R and Step 7-R are complete.

## Rollback and rerun matrix

| 위험 | 중단 기준 | 복구/롤백 | 재실행 |
|---|---|---|---|
| prost/prost-types version 또는 lockfile drift | cargo metadata --locked 또는 locked build 실패 | 해당 task commit을 revert하고 Cargo.toml/Cargo.lock 변경을 재검토한다. 기존 0.5.0 dependency graph는 유지한다. | Task 1의 metadata, tree, focused check를 처음부터 실행 |
| feature leakage | no-feature tree에 prost/prost-types가 나타남 | feature edge만 수정하고 runtime code는 진행하지 않는다. Any API가 default에 노출되면 Task 1로 되돌린다. | no-feature/protobuf/protobuf-any tree와 compile probes |
| Protobuf wire/fixture mapping mismatch | canonical field assertion 또는 checksum read-back 실패 | fixture source를 덮어쓰지 말고 fixture mapping task commit을 revert하거나 manifest revision을 명시적으로 올린다. | Task 6 mapping tests와 known-wire tests |
| Any URL 또는 error redaction 회귀 | URL, payload, field fragment, source가 error output에 포함됨 | Any implementation task를 revert하고 static mismatch/redaction path만 다시 구현한다. | Task 4–5 negative tests와 Display/Debug/source inspection |
| benchmark nondeterminism 또는 baseline overwrite | 0.5.0 파일 diff 또는 산출물 provenance 누락 | 새 0.5.2 output path와 bounded target directory를 사용한다. 기존 baseline은 복구 대상으로 취급하고 결과를 덮어쓰지 않는다. | cold/warm matrix, report/raw generation, SHA-256 read-back |
| README/WIP/CHANGELOG locale drift | terminology audit, diff check, manual parity table 실패 | docs task commit을 revert하거나 필요한 파일만 수정한다. 코드와 benchmark 결과는 유지한다. | Task 7 writer audit, Rustdoc, diff check |

## Step 3-R review and Step 3-P gate

After this plan is committed, create a fresh workflow receipt; do not reuse the completed Step 2-R receipt. Run the six independent plan perspectives—performance, stability, security, operator/Ops, developer/API, and user/caller—against this exact plan and its approved spec, followed by main-session integration.

The review must check:

1. every spec acceptance criterion maps to an ordered task and command;
2. no task depends on a later artifact;
3. success, failure, edge, feature-off, compatibility, lifecycle, and benchmark paths are covered or have concrete N/A evidence;
4. README locale parity, Rustdoc, WIP, CHANGELOG, rollout, baseline preservation, and checksum read-back are assigned;
5. dependency, feature leakage, Any URL/error redaction, schema/wire compatibility, benchmark nondeterminism, and rollback risks have signals and rerun points;
6. latest integrated table has P0=0 and P1=0.

Step 3-P is required for this change. Record the risk entries from Task 8 before Step 4 implementation. If a P0/P1 finding changes API, feature scope, fixture mapping, benchmark contract, or rollback semantics, repair this plan, re-run the writer gate, obtain renewed approval for the material change, and rerun affected review lanes.

## Plan self-review checklist

- [x] SPW-01 — evidence and audience: Issue #116, approved spec/report, current repository anchors, exact dependency versions, feature names, paths, commands, and unsupported claims are identified.
- [x] SPW-02 — plan contract: dependency order, exact files, TDD steps, expected failures/pass results, docs, hazards, rollback/rerun, Step 3-R, and Step 3-P are present.
- [x] SPW-03 — Korean technical register: Korean reader-facing prose uses stable Rust/cache/serialization terminology; code, identifiers, commands, URLs, numbers, and exact error strings are preserved.
- [x] SPW-04 — traceability: every acceptance criterion and DoD item maps to a task, test, command, or explicit evidence-backed N/A.
- [x] SPW-05 — read-back: rendered Markdown headings, tables, code fences, checkboxes, and command blocks are valid; remaining gaps are recorded before commit.

Writer gate evidence:

| Gate | Result | Evidence |
|---|---|---|
| SPW-01 | PASS | 승인된 Issue #116, Step 2-R report, 설계 문서, current worktree/base/HEAD와 dependency/feature ledger |
| SPW-02 | PASS | Task 1–8의 exact path, dependency order, RED/GREEN command, docs, hazard, rollback/rerun, Step 3-R/3-P gate |
| SPW-03 | PASS | Korean naturalness checklist read-back과 audit-korean-terms.mjs 결과 findings=0 |
| SPW-04 | PASS | 10개 acceptance criterion traceability table, current API/config/error/benchmark source read-back |
| SPW-05 | PASS | 954-line Markdown read-back, code fence/table/checkbox scan, git diff --check PASS, 미완성 표식 scan 결과 없음 |

## Final plan DoD

- [x] Plan is saved at docs/superpowers/plans/2026-12-13-protobuf-serialization-adapter-plan.md.
- [x] SPW-01 through SPW-05 are PASS for this plan.
- [x] git diff --check is PASS.
- [ ] Plan commit uses the Lore trailer protocol.
- [ ] Step 3-R receipt is fresh, six lanes plus integration are complete, and latest P0=0/P1=0 is recorded.
- [ ] Step 3-P risk prediction is PASS before implementation.
- [ ] No code, PR, merge, publish, tag, or release side effect is claimed by this plan alone.
