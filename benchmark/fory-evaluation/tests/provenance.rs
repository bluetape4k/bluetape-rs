use std::path::Path;

use fory_evaluation::{
    ArtifactPaths, EvaluationError, FixtureCatalog, ResourceBudget, RunMetadata,
};

#[test]
fn run_metadata_and_artifact_paths_are_deterministic() {
    let catalog = FixtureCatalog::load().expect("fixture catalog");
    let metadata = RunMetadata::from_catalog(&catalog).expect("required provenance");
    assert_eq!(metadata.fory_version, "1.7.8");
    assert_eq!(metadata.fixture_count, 6);
    assert_eq!(metadata.resource_budget, ResourceBudget::default());
    assert!(metadata.canonical_source_digest.starts_with("fnv1a64:"));
    assert!(metadata.fixture_manifest_digest.starts_with("fnv1a64:"));
    assert_ne!(
        metadata.canonical_source_digest,
        metadata.fixture_manifest_digest
    );

    let paths = ArtifactPaths::for_version("target/fory-runs/run-1", "0.5.4")
        .expect("safe version should produce bounded paths");
    assert_eq!(paths.generation_root, Path::new("target/fory-runs/run-1"));
    assert_eq!(
        paths.csv,
        Path::new("target/fory-runs/run-1/fory-0.5.4-rust.csv")
    );
    assert_eq!(
        paths.raw,
        Path::new("target/fory-runs/run-1/raw/fory-0.5.4-rust.txt")
    );
}

#[test]
fn artifact_version_rejects_path_traversal() {
    assert_eq!(
        ArtifactPaths::for_version("target/fory-runs/run-1", "../escape"),
        Err(EvaluationError::InvalidArtifactVersion)
    );
}

#[test]
fn source_ledger_records_exact_fory_metadata() {
    let ledger = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/provenance/expected-sources.json"
    ));
    for token in [
        "\"name\": \"fory\"",
        "\"version\": \"1.7.8\"",
        "\"rust_version\": \"1.70\"",
        "\"workspace_msrv\": \"1.85\"",
        "0f9a05b3bfe0d011f924068841cec0213172b217c93dec3d4019154603a5f2c3",
        "\"compile_status\": \"pass\"",
    ] {
        assert!(ledger.contains(token), "missing ledger token: {token}");
    }
}
