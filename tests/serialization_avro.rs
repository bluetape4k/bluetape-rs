#![cfg(feature = "serialization-avro")]

use bluetape_rs::serialization::{AvroCodec, AvroSchema, AvroSerializer};

#[test]
fn root_facade_exposes_avro_serializer() {
    let schema = AvroSchema::parse_str(
        r#"{"type":"record","name":"RootProbe","fields":[{"name":"id","type":"long"}]}"#,
    )
    .unwrap();
    let serializer = AvroSerializer::<i64>::new(schema).unwrap();
    assert_eq!(serializer.codec(), AvroCodec::Null);
}
