use fory_evaluation::{
    BLOCKED_DECODE_BUDGET_UNENFORCED, EvaluationMode, FixtureCatalog, ProbeError, ProbeStatus,
    RegistryManifest, ResourceBudget, XLANG_ROOT_LOGICAL_NAMES, XLANG_SUPPORT_LOGICAL_NAMES,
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
fn decode_guard_rejects_encoded_input_before_fory_deserialize() {
    let probe = native_fory().expect("native probe should compile");
    let payload = probe
        .encode_fixture("small_nested_dto")
        .expect("fixture encode should pass");
    let exact_budget = ResourceBudget {
        max_input_bytes: payload.len() as u64,
        ..ResourceBudget::default()
    };
    probe
        .decode_fixture_payload_with_budget("small_nested_dto", &payload, &exact_budget)
        .expect("exact encoded input boundary should pass");

    let plus_one_budget = ResourceBudget {
        max_input_bytes: payload.len() as u64 - 1,
        ..ResourceBudget::default()
    };
    assert_eq!(
        probe.decode_fixture_payload_with_budget("small_nested_dto", &payload, &plus_one_budget),
        Err(ProbeError::InputBytesExceeded {
            actual: payload.len() as u64,
            max: plus_one_budget.max_input_bytes,
        })
    );
}

#[test]
fn supported_fory_guards_are_read_back_without_lifting_decode_blocker() {
    let budget = ResourceBudget::default();
    for probe in [
        native_fory().expect("native probe should compile"),
        xlang_fory().expect("xlang probe should compile"),
    ] {
        let guards = probe.decode_guard_configuration();
        assert_eq!(guards.max_graph_memory_bytes, budget.max_decoded_bytes);
        assert_eq!(guards.max_unbacked_container_items, budget.max_records);
        assert_eq!(guards.max_dyn_depth, budget.max_depth);
    }
    assert_eq!(
        decode_budget_status(),
        ProbeStatus::BlockedDecodeBudgetUnenforced
    );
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
