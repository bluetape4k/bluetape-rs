#![cfg(feature = "serialization-protobuf")]

#[test]
fn root_facade_exposes_protobuf_serializer() {
    let _ = bluetape_rs::serialization::ProtobufSerializer::<u32>::new_default();
}

#[cfg(feature = "serialization-protobuf-any")]
#[test]
fn root_facade_exposes_protobuf_any_serializer() {
    let serializer =
        bluetape_rs::serialization::ProtobufAnySerializer::<u32>::new_default().unwrap();
    let payload = serializer.serialize_message(&42).unwrap();
    assert_eq!(serializer.deserialize_message(&payload).unwrap(), 42);
}
