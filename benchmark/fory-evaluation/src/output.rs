use crate::MatrixRow;

/// 후속 Fory benchmark output이 공유할 CSV header입니다.
pub const CSV_HEADER: &str =
    "ecosystem,format,adapter,mode,fixture_id,fixture_kind,fixture_size,direction,encoded_bytes";

/// typed row를 deterministic CSV 한 행으로 렌더링합니다.
pub fn render_matrix_row(row: &MatrixRow) -> String {
    format!(
        "{},{},{},{},{},{},{},{},{}",
        row.ecosystem,
        row.format,
        row.adapter,
        row.mode,
        row.fixture_id,
        row.fixture_kind,
        row.fixture_size,
        row.direction,
        row.encoded_bytes
            .map_or_else(|| "".to_owned(), |bytes| bytes.to_string())
    )
}
