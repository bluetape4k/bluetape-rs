use fory_evaluation::{
    EvaluationMode, FixtureCatalog, Registration, RegistrationKind, RegistryManifest,
    validate_logical_name, validate_namespace, validate_registrations,
};

#[test]
fn mode_contracts_are_explicit_and_distinct() {
    let native = EvaluationMode::NativeRust.contract();
    assert!(!native.compatible);
    assert!(native.reference_tracking);
    assert_eq!(native.registration, RegistrationKind::StaticRust);
    assert_eq!(native.idl_revision, None);

    let xlang = EvaluationMode::XlangObject.contract();
    assert!(xlang.compatible);
    assert!(!xlang.reference_tracking);
    assert_eq!(xlang.registration, RegistrationKind::ExplicitNameAllowlist);

    let idl = EvaluationMode::ForyIdl.contract();
    assert!(idl.compatible);
    assert_eq!(idl.registration, RegistrationKind::GeneratedStatic);
    assert_eq!(idl.idl_revision, Some("idl-v1"));
    assert_ne!(native.namespace, xlang.namespace);
    assert_ne!(xlang.namespace, idl.namespace);
}

#[test]
fn registry_mapping_and_registration_allowlist_are_validated() {
    let catalog = FixtureCatalog::load().expect("fixture catalog");
    let registry = RegistryManifest::load(&catalog).expect("registry manifest");
    assert_eq!(registry.entries().len(), 6);

    let registrations = EvaluationMode::all()
        .into_iter()
        .map(|mode| Registration {
            mode,
            namespace: mode.contract().namespace.to_owned(),
            logical_name: "SmallNestedDto".to_owned(),
        })
        .collect::<Vec<_>>();
    validate_registrations(&registrations).expect("distinct mode namespaces");

    let mut duplicate = registrations.clone();
    duplicate.push(registrations[0].clone());
    assert!(validate_registrations(&duplicate).is_err());

    let wrong_namespace = vec![Registration {
        mode: EvaluationMode::XlangObject,
        namespace: EvaluationMode::NativeRust.contract().namespace.to_owned(),
        logical_name: "SmallNestedDto".to_owned(),
    }];
    assert!(validate_registrations(&wrong_namespace).is_err());
}

#[test]
fn identifier_validation_rejects_unsafe_names() {
    assert!(validate_logical_name("SmallNestedDto"));
    assert!(validate_namespace("bluetape.fory.evaluation.native.v1"));
    assert!(!validate_logical_name(""));
    assert!(!validate_logical_name("1StartsWithDigit"));
    assert!(!validate_logical_name("contains whitespace"));
    assert!(!validate_namespace("postcard-v1"));
    assert!(!validate_namespace("bluetape.fory.evaluation/postcard-v1"));
}
