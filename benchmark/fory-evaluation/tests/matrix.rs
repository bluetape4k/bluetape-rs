use fory_evaluation::{
    CSV_HEADER, CrossLanguageMatrix, EvaluationMode, FixtureCatalog, FixtureDirection, MatrixMode,
    MatrixRow, render_matrix_csv, render_matrix_row,
};
use serde_json::Value;

#[test]
fn matrix_has_three_modes_and_two_directions_for_each_fixture() {
    let catalog = FixtureCatalog::load().expect("fixture catalog");
    let mut rows = Vec::new();
    for mode in EvaluationMode::all() {
        for fixture in catalog.fixtures() {
            for direction in [FixtureDirection::Encode, FixtureDirection::Decode] {
                rows.push(MatrixRow::new(fixture, mode, direction));
            }
        }
    }
    assert_eq!(rows.len(), 36);
    assert_eq!(rows[0].fixture_id, "small_nested_dto");
    assert_eq!(rows[0].direction, FixtureDirection::Encode);
    assert_eq!(rows[1].direction, FixtureDirection::Decode);
    assert!(render_matrix_row(&rows[0]).starts_with("bluetape-rs,fory,native_rust"));
    assert!(CSV_HEADER.contains("iterations,total_ns,ns_op,throughput_mib_s,setup_ns"));
    let csv = render_matrix_csv(&rows);
    assert_eq!(csv.lines().count(), 37);
}

#[test]
fn xlang_and_idl_inventory_materialize_exact_blocked_cardinality() {
    let catalog = FixtureCatalog::load().expect("fixture catalog");
    let matrix = CrossLanguageMatrix::blocked(&catalog).expect("cross-language matrix");
    assert_eq!(matrix.rows.len(), 600);
    assert_eq!(
        matrix
            .rows
            .iter()
            .filter(|row| row.mode == MatrixMode::XlangObject)
            .count(),
        300
    );
    assert_eq!(
        matrix
            .rows
            .iter()
            .filter(|row| row.mode == MatrixMode::ForyIdl)
            .count(),
        300
    );
    assert!(matrix.rows.iter().all(|row| row.blocker_code.is_some()));
    assert!(matrix.rows.iter().all(|row| {
        row.row_key.starts_with("row-v1|7|")
            && row
                .evidence_ref
                .starts_with("benchmark/evidence.json#/rows/")
            && row.evidence_ref.contains("%7C")
            && row.evidence_sha256.len() == 64
    }));
    assert!(
        matrix
            .capabilities
            .iter()
            .all(|capability| !capability.available)
    );
    assert!(matrix.idl_compiler.available);
    assert!(matrix.idl_compiler.resolved_path.is_none());
    assert_eq!(matrix.render_csv().lines().count(), 601);
}

#[test]
fn evidence_document_materializes_canonical_metric_and_non_metric_union() {
    let catalog = FixtureCatalog::load().expect("fixture catalog");
    let matrix = CrossLanguageMatrix::blocked(&catalog).expect("cross-language matrix");
    let document = matrix
        .render_evidence_json()
        .expect("canonical evidence document");
    let value: Value = serde_json::from_str(&document).expect("valid evidence JSON");
    assert_eq!(value["schema_version"], "evidence-v1");
    assert_eq!(value["rows"].as_object().unwrap().len(), 973);
    assert_eq!(value["sources"].as_object().unwrap().len(), 973);
    assert!(!document.ends_with("}\n"));
    matrix
        .validate_evidence_json(&document)
        .expect("generated evidence must satisfy its own contract");
}

#[test]
fn evidence_mutations_are_rejected_after_outer_canonicalization() {
    let catalog = FixtureCatalog::load().expect("fixture catalog");
    let matrix = CrossLanguageMatrix::blocked(&catalog).expect("cross-language matrix");
    let document = matrix
        .render_evidence_json()
        .expect("canonical evidence document");
    let mut value: Value = serde_json::from_str(&document).expect("valid evidence JSON");
    let key = value["rows"]
        .as_object()
        .unwrap()
        .keys()
        .next()
        .unwrap()
        .to_owned();
    value["rows"][&key]["blocker_code"] = Value::Null;
    let mutated = serde_json::to_string(&value).expect("mutated JSON");
    assert!(matrix.validate_evidence_json(&mutated).is_err());
}
