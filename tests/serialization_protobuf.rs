#![cfg(feature = "serialization-protobuf")]

#[test]
fn root_facade_exposes_protobuf_serializer() {
    let _ = bluetape_rs::serialization::ProtobufSerializer::<u32>::new_default();
}
