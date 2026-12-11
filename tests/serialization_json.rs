#![cfg(feature = "serialization-json")]

use bluetape_rs::serialization::{Deserializer, JsonSerializer, Serializer};

#[test]
fn root_facade_exposes_json_serializer() {
    let serializer = JsonSerializer::<u32>::new_default().unwrap();
    let payload = serializer.serialize(&42).unwrap();

    assert_eq!(serializer.deserialize(&payload).unwrap(), 42);
}
