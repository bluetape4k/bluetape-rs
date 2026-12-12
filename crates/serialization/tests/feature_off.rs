#![allow(unexpected_cfgs)]

#[cfg(bluetape_feature_off_probe)]
use bluetape_rs_serialization::PostcardSerializer;

#[cfg(bluetape_json_feature_off_probe)]
use bluetape_rs_serialization::JsonSerializer;
