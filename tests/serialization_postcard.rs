#![cfg(feature = "serialization-postcard")]

#[test]
fn root_facade_exposes_postcard_serializer() {
    let serializer =
        bluetape_rs::serialization::PostcardSerializer::<u32>::new_default().unwrap();
    assert_eq!(serializer.config().adapter_id().as_str(), "postcard");
}
