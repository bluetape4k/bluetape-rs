use std::path::Path;

use fory_evaluation::{
    ArtifactPaths, EvaluationError, FixtureCatalog, MatrixArtifactPaths, ResourceBudget,
    RunMetadata,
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
    let matrix_paths = MatrixArtifactPaths::for_version("target/fory-runs/run-1", "0.5.4")
        .expect("safe matrix version should produce bounded paths");
    assert_eq!(
        matrix_paths.xlang_csv,
        Path::new("target/fory-runs/run-1/fory-0.5.4-xlang.csv")
    );
    assert_eq!(
        matrix_paths.idl_csv,
        Path::new("target/fory-runs/run-1/fory-0.5.4-idl.csv")
    );
}

#[test]
fn artifact_version_rejects_path_traversal() {
    assert_eq!(
        ArtifactPaths::for_version("target/fory-runs/run-1", "../escape"),
        Err(EvaluationError::InvalidArtifactVersion)
    );
    assert_eq!(
        MatrixArtifactPaths::for_version("target/fory-runs/run-1", "../escape"),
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
        "\"name\": \"fory-compiler\"",
        "\"version\": \"1.7.8\"",
        "\"console_script\": \"foryc\"",
        "48fbfcd214ea4d8aa8ea002b94602034c9902d617d82fd4c2d99ca24d01602d1",
        "6f67e5b4978f909d614b990482063e332019f015",
        "benchmark/fory-evaluation/schema/fory-fixtures.fdl",
        "520ed504ffb68c2c2890a86efb9e2a4e8966698e4379bd2288e93f3b2258343a",
        "f01cf9447d8350155474d6bde37b38bfc22bca2b326cdce32cb9727818bb7644",
        "generated-output-v1.json",
        "\"compile_status\": \"pass\"",
    ] {
        assert!(ledger.contains(token), "missing ledger token: {token}");
    }
}
