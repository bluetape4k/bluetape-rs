use fory_evaluation::{EvaluationError, FixtureCatalog, fnv1a64};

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
