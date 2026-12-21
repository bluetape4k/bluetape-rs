use fory_evaluation::{
    BudgetViolation, EvaluationError, FixtureCatalog, MAX_CANONICAL_SOURCE_BYTES,
    MAX_FIXTURE_MANIFEST_BYTES, ResourceBudget, fnv1a64, validate_canonical_shape,
};

#[test]
fn canonical_catalog_is_complete_and_manifest_backed() {
    let catalog = FixtureCatalog::load().expect("checked-in fixture catalog");
    assert_eq!(catalog.manifest_version(), "serialization-0.5.0-v1");
    assert_eq!(
        catalog.source_path(),
        "docs/benchmark/serialization-fixtures.tsv"
    );
    assert_eq!(catalog.fixtures().len(), 6);
    assert_eq!(
        catalog
            .fixtures()
            .iter()
            .map(|fixture| fixture.id.as_str())
            .collect::<Vec<_>>(),
        vec![
            "small_nested_dto",
            "collection_list",
            "unicode_text_heavy",
            "numeric_heavy",
            "optional_null_like",
            "medium_cache_payload",
        ]
    );
    assert_eq!(
        fnv1a64(&catalog.fixtures()[0].canonical_payload),
        0x8e5f5b205dca8512
    );
    assert!(catalog.fixture("unknown").is_err());
    assert!(catalog.source_digest().starts_with("fnv1a64:"));
    assert!(catalog.manifest_digest().starts_with("fnv1a64:"));
    assert_ne!(catalog.source_digest(), catalog.manifest_digest());
}

#[test]
fn oversized_inputs_are_rejected_before_parsing() {
    let source = format!("{}{}", "x".repeat(MAX_CANONICAL_SOURCE_BYTES), "\n");
    let manifest = "manifest_version,fixture_id,fixture_kind,fixture_size,description,iterations,canonical_source,canonical_checksum";
    assert_eq!(
        FixtureCatalog::from_sources(&source, manifest),
        Err(EvaluationError::FixtureSourceTooLarge)
    );

    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/benchmark/serialization-fixtures.tsv"
    ));
    let manifest = format!(
        "{}{}",
        "manifest_version,fixture_id,fixture_kind,fixture_size,description,iterations,canonical_source,canonical_checksum\n",
        "x".repeat(MAX_FIXTURE_MANIFEST_BYTES)
    );
    assert_eq!(
        FixtureCatalog::from_sources(source, &manifest),
        Err(EvaluationError::ManifestTooLarge)
    );
}

#[test]
fn parser_ingress_uses_the_configured_budget() {
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/benchmark/serialization-fixtures.tsv"
    ));
    let manifest = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/benchmark/serialization-fixtures-manifest.csv"
    ));
    let budget = ResourceBudget {
        max_input_bytes: source.len() as u64 - 1,
        ..ResourceBudget::default()
    };
    assert_eq!(
        FixtureCatalog::from_sources_with_budget(source, manifest, budget),
        Err(EvaluationError::BudgetExceeded(BudgetViolation::InputBytes))
    );
    let budget = ResourceBudget {
        max_input_bytes: source.len() as u64,
        max_schema_bytes: manifest.len() as u64 - 1,
        ..ResourceBudget::default()
    };
    assert_eq!(
        FixtureCatalog::from_sources_with_budget(source, manifest, budget),
        Err(EvaluationError::BudgetExceeded(
            BudgetViolation::SchemaBytes
        ))
    );
}

#[test]
fn typed_fixture_fields_are_checked_against_canonical_payload() {
    let catalog = FixtureCatalog::load().expect("canonical catalog");
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/benchmark/serialization-fixtures.tsv"
    ));
    let manifest = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/benchmark/serialization-fixtures-manifest.csv"
    ));
    let mutated_source = source.replacen("name=cache-entry", "name=drifted-entry", 1);
    let mutated_payload = "id=42;name=drifted-entry;child.enabled=true;child.tags=cache|v0.5";
    let mutated_checksum = format!("fnv1a64:{:016x}", fnv1a64(mutated_payload));
    let mutated_manifest = manifest.replacen(
        &catalog.fixtures()[0].canonical_checksum,
        &mutated_checksum,
        1,
    );
    let mutated = FixtureCatalog::from_sources(&mutated_source, &mutated_manifest)
        .expect("checksum-adjusted fixture should parse");
    assert_eq!(
        validate_canonical_shape(&mutated),
        Err(EvaluationError::InvalidFixtureField)
    );
}

#[test]
fn source_header_and_checksum_mismatch_are_rejected() {
    let catalog = FixtureCatalog::load().expect("checked-in fixture catalog");
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/benchmark/serialization-fixtures.tsv"
    ));
    let manifest = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/benchmark/serialization-fixtures-manifest.csv"
    ));
    let malformed = source.replacen("fixture_id", "fixture", 1);
    assert_eq!(
        FixtureCatalog::from_sources(&malformed, manifest),
        Err(EvaluationError::FixtureSourceMalformed)
    );

    let checksum_mismatch = manifest.replacen(
        &catalog.fixtures()[0].canonical_checksum,
        "fnv1a64:0000000000000000",
        1,
    );
    assert_eq!(
        FixtureCatalog::from_sources(source, &checksum_mismatch),
        Err(EvaluationError::FixtureChecksumMismatch)
    );
}
