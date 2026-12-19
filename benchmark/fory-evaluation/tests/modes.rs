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

#[test]
fn idl_source_is_checked_in_and_matches_compiler_field_contract() {
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/schema/fory-fixtures.fdl"
    ));
    assert!(source.contains("package bluetape.fory.evaluation.idl.v1;"));
    for message in [
        "CollectionItem",
        "NestedChild",
        "SmallNestedDto",
        "CollectionList",
        "UnicodeTextHeavy",
        "NumericHeavy",
        "OptionalValue",
        "OptionalNullLike",
        "CacheRecord",
        "MediumCachePayload",
    ] {
        assert!(source.contains(&format!("message {message}")));
    }
    for field_type in [
        "uint32 id = 1",
        "string value = 1",
        "uint64 absent = 2",
        "list<OptionalValue> mixed = 3",
        "NestedChild nested = 4",
        "uint32 version = 3",
    ] {
        assert!(
            source.contains(field_type),
            "missing FDL contract token: {field_type}"
        );
    }
    assert!(!source.contains("import "));
}

#[test]
fn idl_and_security_vectors_have_authoritative_cardinality() {
    let evolution = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/schema/evolution-v1-v2.tsv"
    ));
    let reference = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/schema/reference-vectors.tsv"
    ));
    let malformed = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/schema/malformed-vectors.tsv"
    ));
    let security = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/schema/security-probes.tsv"
    ));
    assert_eq!(
        evolution.lines().count(),
        49,
        "six fixtures x four changes x two directions"
    );
    assert_eq!(
        reference.lines().count(),
        13,
        "three modes x two reference cases x two operations"
    );
    assert_eq!(
        malformed.lines().count(),
        33,
        "32 malformed oracle rows plus header"
    );
    assert_eq!(
        security.lines().count(),
        6,
        "five sandbox probes plus header"
    );
    assert!(evolution.contains("BLOCKED_IDL_COMPILER_UNAVAILABLE"));
    assert!(reference.contains("PASS_REQUIRED"));
    assert!(malformed.contains("symlink-input"));
    assert_eq!(
        security
            .lines()
            .skip(1)
            .map(|line| line.split('\t').next().unwrap_or_default())
            .collect::<Vec<_>>(),
        vec![
            "network-egress",
            "memory-limit-plus-one",
            "process-count-exact",
            "process-count-plus-one",
            "process-tree-containment",
        ]
    );
}
