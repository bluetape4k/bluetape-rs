#![cfg(all(
    feature = "serialization-postcard",
    feature = "serialization-test-support"
))]

use bluetape_rs::serialization::{
    PostcardSerializer,
    test_support::{assert_cache_payload_boundary, assert_round_trip},
};

#[test]
fn root_facade_exposes_serialization_test_support() {
    let serializer = PostcardSerializer::<u32>::new_default().unwrap();
    let value = 42;

    let payload = assert_round_trip(&serializer, &value);
    assert_cache_payload_boundary(&payload, serializer.config().max_payload_size());
}
