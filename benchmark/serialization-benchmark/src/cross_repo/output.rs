//! Contract output rendering for CSV, raw JSONL, metadata, and reports.

use super::measurement::{RESULT_HEADER, ResultRow};
use serde_json::Value;
use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) fn render_csv(rows: &[ResultRow]) -> String {
    let mut output = RESULT_HEADER.join(",");
    output.push('\n');
    for row in rows {
        for (index, header) in RESULT_HEADER.iter().enumerate() {
            if index > 0 {
                output.push(',');
            }
            output.push_str(&csv_escape(row.field(header)));
        }
        output.push('\n');
    }
    output
}

/// Render an immutable body without its self-referential path/hash fields.
pub(crate) fn render_raw_body(rows: &[ResultRow]) -> String {
    let mut output = String::new();
    for row in rows {
        let fields = row
            .fields()
            .iter()
            .filter(|(key, _)| key.as_str() != "raw_output_path" && key.as_str() != "raw_sha256")
            .map(|(key, value)| (key.clone(), Value::String(value.clone())))
            .collect::<BTreeMap<_, _>>();
        output.push_str(
            &serde_json::to_string(&fields).expect("BTreeMap<String, String> is JSON serializable"),
        );
        output.push('\n');
    }
    output
}

pub(crate) fn render_json(value: &Value) -> String {
    let mut output =
        serde_json::to_string_pretty(value).expect("contract metadata is serializable");
    output.push('\n');
    output
}

pub(crate) fn render_report(
    adapter_selection: &str,
    manifest_sha256: &str,
    fixture_source_sha256: &str,
    run_id: &str,
) -> String {
    format!(
        "# #121 SerDe contract smoke\n\n- run_id: `{run_id}`\n- adapter_selection: `{adapter_selection}`\n- fixture 수: 9\n- repetition 수: 3\n- logical rows/repetition: 58\n- manifest_sha256: `{manifest_sha256}`\n- fixture_source_sha256: `{fixture_source_sha256}`\n\n이 보고서는 Rust benchmark-only local snapshot이다. Go/JVM/Fory 성공이나 serializer ranking, release 권고를 의미하지 않으며 #122 accepted report가 소비하기 전까지 `local-only` 증적이다.\n"
    )
}

pub(crate) fn csv_escape(value: &str) -> String {
    if value
        .bytes()
        .any(|byte| matches!(byte, b',' | b'"' | b'\n' | b'\r'))
    {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

/// RFC3339 UTC seconds without adding a runtime dependency to the benchmark.
pub(crate) fn timestamp_utc() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs());
    let days = (seconds / 86_400) as i64;
    let day_seconds = seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        day_seconds / 3_600,
        (day_seconds / 60) % 60,
        day_seconds % 60
    )
}

// Howard Hinnant's proleptic Gregorian conversion, specialized to UTC days.
fn civil_from_days(days_since_epoch: i64) -> (i64, i64, i64) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_part = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_part + 2) / 5 + 1;
    let month = month_part + if month_part < 10 { 3 } else { -9 };
    let year = year + i64::from(month <= 2);
    (year, month, day)
}
