use fory_evaluation::{
    BLOCKED_DECODE_BUDGET_UNENFORCED, EvaluationMode, FixtureCatalog, ProbeError, ProbeStatus,
    RegistryManifest, XLANG_ROOT_LOGICAL_NAMES, XLANG_SUPPORT_LOGICAL_NAMES,
    circular_reference_probe, decode_budget_status, native_fory, native_roundtrip, probe_status,
    registration_freeze_probe, validate_canonical_shape, xlang_fory, xlang_roundtrip,
};

#[test]
fn native_and_xlang_builder_contracts_are_explicit() {
    let native = native_fory().expect("native registration should compile");
    assert!(!native.is_xlang());
    assert!(!native.is_compatible());
    assert!(native.tracks_references());

    let xlang = xlang_fory().expect("xlang registration should compile");
    assert!(xlang.is_xlang());
    assert!(xlang.is_compatible());
    assert!(!xlang.tracks_references());
}

#[test]
fn typed_native_and_xlang_roundtrips_pass() {
    native_roundtrip().expect("native typed roundtrip should pass");
    xlang_roundtrip().expect("xlang typed roundtrip should pass");
    assert_eq!(probe_status(EvaluationMode::NativeRust), ProbeStatus::Pass);
    assert_eq!(probe_status(EvaluationMode::XlangObject), ProbeStatus::Pass);
    assert_eq!(probe_status(EvaluationMode::ForyIdl), ProbeStatus::Deferred);
}

#[test]
fn per_fixture_probe_exposes_only_typed_payload_boundaries() {
    let probe = native_fory().expect("native probe should compile");
    for fixture_id in [
        "small_nested_dto",
        "collection_list",
        "unicode_text_heavy",
        "numeric_heavy",
        "optional_null_like",
        "medium_cache_payload",
    ] {
        let payload = probe
            .encode_fixture(fixture_id)
            .expect("fixture encode should pass");
        assert!(!payload.is_empty());
        probe
            .decode_fixture(fixture_id, &payload)
            .expect("fixture decode should preserve typed value");
    }
}

#[test]
fn registration_freezes_after_first_root_operation() {
    assert_eq!(
        registration_freeze_probe(),
        Err(ProbeError::RegistrationFrozen)
    );
}

#[test]
fn canonical_catalog_shape_is_bound_to_typed_probe() {
    let catalog = FixtureCatalog::load().expect("canonical catalog should load");
    validate_canonical_shape(&catalog).expect("six canonical IDs should be present");
}

#[test]
fn xlang_support_names_preserve_canonical_registry_roots() {
    let catalog = FixtureCatalog::load().expect("canonical catalog should load");
    let registry = RegistryManifest::load(&catalog).expect("registry manifest should load");
    let registry_names: Vec<_> = registry
        .entries()
        .iter()
        .map(|entry| entry.logical_name.as_str())
        .collect();
    assert_eq!(registry_names, XLANG_ROOT_LOGICAL_NAMES);
    assert_eq!(XLANG_SUPPORT_LOGICAL_NAMES.len(), 10);
    for name in XLANG_ROOT_LOGICAL_NAMES {
        assert!(XLANG_SUPPORT_LOGICAL_NAMES.contains(&name));
    }
}

#[test]
fn circular_reference_and_decode_budget_are_fail_closed() {
    assert_eq!(circular_reference_probe(), Ok(ProbeStatus::Pass));
    assert_eq!(
        decode_budget_status(),
        ProbeStatus::BlockedDecodeBudgetUnenforced
    );
    assert_eq!(
        decode_budget_status().to_string(),
        BLOCKED_DECODE_BUDGET_UNENFORCED
    );
    assert_eq!(ProbeStatus::Failed.to_string(), "FAILED");
}
