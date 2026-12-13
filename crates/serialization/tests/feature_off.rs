#![allow(unexpected_cfgs)]

#[cfg(bluetape_feature_off_probe)]
use bluetape_rs_serialization::PostcardSerializer;

#[cfg(bluetape_json_feature_off_probe)]
use bluetape_rs_serialization::JsonSerializer;

#[cfg(bluetape_protobuf_feature_off_probe)]
use bluetape_rs_serialization::ProtobufSerializer;

#[cfg(bluetape_protobuf_any_feature_off_probe)]
use bluetape_rs_serialization::ProtobufAnySerializer;

#[cfg(bluetape_avro_feature_off_probe)]
use bluetape_rs_serialization::AvroSerializer;
