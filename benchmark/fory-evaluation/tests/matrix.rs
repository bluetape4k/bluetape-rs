use fory_evaluation::{
    CSV_HEADER, EvaluationMode, FixtureCatalog, FixtureDirection, MatrixRow, render_matrix_csv,
    render_matrix_row,
};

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
