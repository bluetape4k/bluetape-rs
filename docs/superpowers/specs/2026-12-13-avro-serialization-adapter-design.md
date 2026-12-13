# schema-first Avro 직렬화 어댑터 설계

날짜: 2026-12-13 KST  
상태: 구현 완료, PR·release gate 검증 대기  
범위: 이슈 #117, 마일스톤 `0.5.3`, `crates/serialization`

## 결정 요약

`apache-avro`를 Rust 내부 cache용 schema-first Avro backend로 채택한다. 현재
workspace MSRV는 Rust `1.85`이므로 `apache-avro 0.21.0`을 선택한다. 현재
확인한 `cargo info`에서 이 버전은 `rust-version = 1.85.0`이며 `derive`,
`snappy`, `zstandard`, `bzip`, `xz`를 선택 feature로 제공한다. 최신
`0.22.x`/`0.23.x`는 MSRV가 맞지 않으므로 이번 범위에서 채택하지 않는다.

어댑터는 Avro Object Container File(OCF)을 사용한다. writer schema가 payload
header에 들어가고, reader schema는 호출자가 명시적으로 제공한다. 따라서
schema evolution과 Avro codec을 같은 payload 경계에서 검증할 수 있다. Kafka
Confluent schema-id framing이나 schema registry는 제공하지 않는다.

`AvroSerializer<Writer, Reader = Writer>`는 writer/reader Rust type을 compile
time에 고정한다. 기본 생성자는 동일 type/schema round-trip을 제공하고,
`with_schemas`는 진화된 reader type을 별도로 받는다. payload bytes가 Rust
type, schema registry, fallback adapter를 선택하지 않는다.

## 문제와 목표

이슈 #117은 명시적인 writer/reader schema, schema evolution fixture, typed
error와 cache-first 운영 경계를 요구한다. 기존 crate의 `SerializedPayload`,
`SerializationConfig`, `PayloadMetadataPolicy`, `SerializationError`를
재사용하여 새 adapter가 기존 metadata 검증·크기 제한·trust profile 정책을
우회하지 않도록 한다.

### 목표

- schema-bound OCF encode/decode와 explicit writer/reader schema를 제공한다.
- v1→v2 및 v2→v1 evolution을 Avro schema resolution으로 검증한다.
- `Codec::Null`과 `Codec::Deflate` interaction을 테스트하고, native codec
  feature는 실제 요구가 생길 때만 별도 opt-in으로 확장할 수 있게 한다.
- malformed/truncated/corrupted payload, incompatible schema, wrong metadata,
  oversized payload를 payload-free typed error로 반환한다.
- root facade, focused crate, Rustdoc, README, WIP, benchmark report의 feature
  이름과 비목표를 일치시킨다.

### 비목표

- full schema registry, hidden schema discovery, global/dynamic type registry
- payload가 고른 dynamic Rust type loading 또는 automatic fallback
- Kafka/Confluent wire framing, gRPC/tonic transport
- Protobuf/Fory 구현 또는 cross-repository benchmark runner (#119–#123)

## 후보 비교

| 후보 | Rust 1.85 | schema/reader resolution | codec | 유지보수·범위 | 결정 |
| --- | --- | --- | --- | --- | --- |
| `apache-avro 0.21.0` | 확인됨 | `Schema`, `Writer`, `Reader::with_schema`, `SchemaCompatibility` | Deflate 기본, Snappy/Zstd/Bzip/Xz opt-in | Apache 공식 Rust line, OCF와 Serde 경계가 명확함 | **채택** |
| `apache-avro 0.22.x/0.23.x` | 현재 MSRV와 불일치 | 동일 계열 API | 더 최신 feature | Rust 1.85 baseline을 깨뜨릴 수 있음 | 제외 |
| `apache-avro 0.20.0` | 확인됨 | 필요한 API는 있으나 0.21보다 오래됨 | 동일 계열 | 최신 0.21 수정과 compatibility를 포기할 근거 없음 | 제외 |
| `avro-rs`/legacy fork | 확인 대상 아님 | fork별 계약 분산 | fork별 상이 | 공식 line 대비 유지보수·호환 근거 부족 | 제외 |

직접 dependency feature는 기본값을 끄고 `apache-avro` runtime만 선택한다.
`derive`와 외부 codec feature는 이 adapter의 normal dependency에 넣지 않는다.

## API와 feature 경계

focused crate feature:

```toml
avro = ["dep:apache-avro"]
```

root facade feature:

```toml
serialization-avro = ["serialization", "bluetape-rs-serialization?/avro"]
```

기존 default feature, `serialization`, Postcard/JSON/Protobuf feature의 의미는
바꾸지 않는다. `avro`는 직접 crate 사용자가 선택하고,
`serialization-avro`는 root facade 사용자가 선택한다.

공개 API는 다음 경계를 사용한다.

```rust
pub use apache_avro::Schema as AvroSchema;

pub enum AvroCodec {
    Null,
    Deflate,
}

pub struct AvroSerializer<Writer, Reader = Writer> { /* private state */ }

impl<Writer> AvroSerializer<Writer> {
    pub fn new(writer_schema: AvroSchema) -> Result<Self, SerializationError>;
}

impl<Writer, Reader> AvroSerializer<Writer, Reader> {
    pub fn with_schemas(
        writer_schema: AvroSchema,
        reader_schema: AvroSchema,
    ) -> Result<Self, SerializationError>;
    pub fn with_codec(self, codec: AvroCodec) -> Self;
    pub fn writer_schema(&self) -> &AvroSchema;
    pub fn reader_schema(&self) -> &AvroSchema;
    pub fn codec(&self) -> AvroCodec;
    pub fn config(&self) -> &SerializationConfig;
    pub fn serialize_value(&self, value: &Writer) -> Result<SerializedPayload, SerializationError>
    where Writer: Serialize;
    pub fn deserialize_value(&self, payload: &SerializedPayload) -> Result<Reader, SerializationError>
    where Reader: DeserializeOwned;
}
```

`AvroSerializer<Writer, Reader>`는 `Serializer<Writer>`와
`Deserializer<Reader>`도 구현한다. 따라서 기본 `AvroSerializer<T>`는 기존
`BinarySerializer<T>` blanket contract를 재사용할 수 있고, evolution 경로는
adapter-specific `serialize_value`/`deserialize_value` 또는 trait method로
명확하게 두 type을 구분한다.

canonical metadata는 format `avro`, content type `application/avro`, adapter
ID `apache_avro`, envelope version `1`, 기본 trust profile
`StaticallyTyped`, 최대 payload `16 MiB`이다. `AvroCodec`는 metadata identity가
아니므로 cache namespace와 codec migration은 caller가 관리한다.

## 구현 경계와 오류 매핑

### Encode

1. `Writer::new` 또는 `Writer::with_codec`로 `writer_schema`에 묶인 OCF writer를
   만든다.
2. `append_ser` 한 번으로 단일 record를 쓰고 `into_inner`로 flush한다.
3. 최종 bytes 길이를 `SerializationConfig::metadata_for_size`로 제한한 뒤
   `SerializedPayload`를 만든다.

### Decode

1. 기존 `PayloadMetadataPolicy`를 backend parser보다 먼저 검증한다.
2. `Reader::with_schema(reader_schema, bytes)`로 header의 writer schema와
   reader schema resolution을 수행한다.
3. header writer schema가 구성된 `writer_schema`와 다르면 payload-free
   `MalformedInput`을 반환한다.
4. 정확히 하나의 datum만 읽고 `apache_avro::from_value`로 `Reader` type을
   복원한다. 데이터가 없거나 둘 이상이거나 parser/Serde 변환이 실패하면
   원시 payload를 포함하지 않는 `MalformedInput` 또는 redacted
   `AdapterFailure`로 매핑한다.

생성자에서 `SchemaCompatibility::can_read(writer, reader)`를 확인한다. 호환되지
않는 writer/reader 조합은 `InvalidConfig`로 거부하며, payload decode 중 발생한
schema resolution error는 `MalformedInput`으로 구분한다. backend error의
Display/Debug가 schema/value를 포함할 수 있으므로 외부에 source를 그대로
노출하지 않는다.

## Schema evolution fixture

대표 fixture는 동일한 full name을 유지하는 다음 두 schema다.

- v1: `id: long`, `name: string`
- v2: v1 필드와 `region: string`을 추가하고 default를 `"unknown"`으로 둔다.

v1 writer → v2 reader는 default field가 채워지는 것을 검증하고, v2 writer →
v1 reader는 추가 field가 제거되는 것을 검증한다. `string` ↔ `long`처럼 Avro
resolution으로 읽을 수 없는 조합은 생성자에서 거부한다. Rust struct는 schema
field 이름을 유지하고, default가 Rust type의 `Deserialize`를 만족하는지 별도
fixture로 고정한다.

## Codec와 cache 운영

`Null`과 `Deflate`를 동일 fixture로 round-trip한다. Snappy/Zstandard/Bzip/Xz는
이번 release에서 feature graph와 published metadata에 노출하지 않는다. 외부
codec interoperability 요구가 생기면 해당 crate feature, lockfile, CI toolchain,
cross-language fixture를 별도 issue로 승인한다.

OCF writer schema와 codec header는 payload 내부에 존재하지만 cache key,
namespace, eviction, rollback, rebuild-on-miss 정책은 제공하지 않는다. caller는
예를 들어 `avro-v1-<schema-id>-<codec>`처럼 schema/codec migration을 명시한
namespace를 선택해야 한다. 16 MiB 제한은 최종 bytes와 parser 전 입력 길이에만
적용되며 decoded object, intermediate allocation, CPU, recursion depth의 hard
bound가 아니다.

## Benchmark와 release 근거

기존 `serialization-0.5.0-v1` fixture source와 CSV schema를 덮어쓰지 않는다.
`serialization-benchmark`에 `avro` feature와 동일 six-fixture adapter 행을
추가하고 `docs/benchmark/serialization-0.5.3-rust.{csv,md}` 및 raw artifact를
별도로 생성한다. report에는 encoded bytes, encode/decode short-window time,
schema parse/setup cost, codec, toolchain, commit, manifest checksum을 기록한다.

#118 harness의 Rust 형식 비교는 실행하지만, #119–#123은 milestone `0.5.5`의
cross-repo 범위이므로 이번 PR에서 구현하거나 닫지 않는다. 해당 표에는
`N/A — deferred to milestone 0.5.5`를 명시하고 현재 Rust-only evidence와
혼동하지 않는다.

구현 완료 후 누적 workspace version을 `0.5.3`으로 정렬한다. `0.5.2`의
Protobuf가 아직 crates.io에 게시되지 않았으므로 이를 별도 안정 release로
가정하지 않고 Avro와 함께 누적 배포한다. release-prep에서는 CHANGELOG,
README/WIP, release readiness, package metadata, dry-run, signed tag,
GitHub Release, crates.io publication을 각각 read-back한다.

## Acceptance criteria

- [x] `avro`와 `serialization-avro`가 default-off이고 feature-off import가
      실패한다.
- [x] 대표 record round-trip과 Rustdoc example이 컴파일된다.
- [x] wrong metadata, corrupted/truncated/multiple/empty payload, oversize,
      incompatible schema가 typed payload-free error로 검증된다.
- [x] v1→v2 및 v2→v1 evolution fixture가 통과한다.
- [x] `Null`과 `Deflate` codec round-trip이 통과한다.
- [x] 기존 Postcard/JSON/Protobuf test와 workspace quality gate가 통과한다.
- [x] benchmark/report와 setup/schema-cost 근거가 기존 baseline과 분리된다.
- [x] Step 6-R에서 native lane blocker provenance와 inline 7-Tier verdict를
      남기고 P0=0, P1=0을 확인한다.
- [ ] Step 7-R에서 PR exact-head CI/review/thread evidence와 P0=0, P1=0을
      확인한다.
- [ ] issue #117과 milestone `0.5.3`은 release read-back 뒤에만 닫는다.

## SPW writer DoD

| 항목 | 결과 | 근거 |
|---|---|---|
| SPW-01 audience·purpose·evidence | PASS | Rust maintainer와 reviewer를 독자로 지정하고 live #117, local API evidence, 공식 `apache-avro` 문서를 source ledger로 고정 |
| SPW-02 spec contract | PASS | 경계, API, 오류, compatibility, codec, benchmark, acceptance와 release DoD를 포함 |
| SPW-03 Korean technical register | PASS | KO-01~KO-07 naturalness/terminology pass, code token·version·command 보존 |
| SPW-04 technical traceability | PASS | 후보 비교·MSRV·schema resolution 결정을 plan, implementation, test로 연결 |
| SPW-05 read-back | PASS | 최종 Markdown의 headings, tables, code fences, acceptance checkboxes와 비목표를 다시 읽음 |
