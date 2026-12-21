#!/usr/bin/env python3
"""Parse Issue #123 Postcard contract-smoke CSVs into comparable medians."""

from __future__ import annotations

import csv
import json
import re
import statistics
import sys
from pathlib import Path


EXPECTED_FIXTURES = {
    "serde-small-nested-v1",
    "serde-collection-list-v1",
    "serde-unicode-text-v1",
    "serde-numeric-heavy-v1",
    "serde-optional-null-v1-absent",
    "serde-optional-null-v1-null",
    "serde-medium-cache-v1",
    "serde-schema-evolution-v1",
    "serde-schema-evolution-v2",
}
EXPECTED_REPETITIONS = {"1", "2", "3"}
SCENARIO_METRICS = {
    "encode": ("ns_op", "encode_ns_op"),
    "decode": ("ns_op", "decode_ns_op"),
    "roundtrip": ("ns_op", "encode_ns_op", "decode_ns_op"),
    "serialize_then_compress": ("ns_op", "encode_ns_op", "compression_ns_op"),
    "decompress_then_decode": ("ns_op", "decode_ns_op", "decompression_ns_op"),
}
TIMED_SCENARIOS = set(SCENARIO_METRICS)
TOTAL_SCENARIOS = tuple(SCENARIO_METRICS)
BYTE_COUNT_PATTERN = re.compile(r"[0-9]+\Z")
SCHEMA_EVOLUTION_RESULTS = {
    "serde-schema-evolution-v1": {
        ("v1-to-v2", "strict"): ("strict-accept", False, "not-applicable"),
        ("v1-to-v2", "lenient"): ("lenient-accept", False, "not-applicable"),
    },
    "serde-schema-evolution-v2": {
        ("v2-to-v1", "strict"): ("strict-reject", False, "unknown_field"),
        ("v2-to-v1", "lenient"): ("lenient-accept", True, "not-applicable"),
    },
}


def validate_conformance(path: Path, rows: list[dict[str, str]]) -> None:
    conformance_path = path.with_name("conformance.json")
    metadata_path = path.with_name("metadata.json")
    try:
        document = json.loads(conformance_path.read_text(encoding="utf-8"))
        metadata = json.loads(metadata_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ValueError(f"{path}: adjacent conformance.json is missing or invalid") from error
    first = rows[0]
    if document.get("schema_version") != "serialization-cross-repo-conformance-0.5.5-v1":
        raise ValueError(f"{path}: unsupported conformance schema")
    if document.get("manifest_sha256") != first.get("manifest_sha256"):
        raise ValueError(f"{path}: conformance manifest_sha256 mismatch")
    if document.get("fixture_source_sha256") != metadata.get("fixture_source_sha256"):
        raise ValueError(f"{path}: conformance fixture_source_sha256 mismatch")
    fixtures = document.get("fixtures")
    if not isinstance(fixtures, list) or len(fixtures) != len(EXPECTED_FIXTURES):
        raise ValueError(f"{path}: conformance fixture cardinality mismatch")
    by_id = {fixture.get("fixture_id"): fixture for fixture in fixtures}
    if set(by_id) != EXPECTED_FIXTURES:
        raise ValueError(f"{path}: conformance fixture set mismatch")
    for fixture_id, fixture in by_id.items():
        if fixture.get("logical_equality") != "pass":
            raise ValueError(f"{path}: {fixture_id} logical equality failed")
        results = fixture.get("schema_policy_results")
        if not isinstance(results, list):
            raise ValueError(f"{path}: {fixture_id} schema policy results are invalid")
        expected = SCHEMA_EVOLUTION_RESULTS.get(fixture_id)
        if expected is None:
            if results != [
                {
                    "data_loss": "not-applicable",
                    "direction": "not-applicable",
                    "error_category": "not-applicable",
                    "policy": "not-applicable",
                    "result": "not-applicable",
                }
            ]:
                raise ValueError(f"{path}: {fixture_id} schema policy result mismatch")
            continue
        if len(results) != len(expected):
            raise ValueError(f"{path}: {fixture_id} schema policy result cardinality mismatch")
        observed_items = [
            (
                (item.get("direction"), item.get("policy")),
                (
                    item.get("result"),
                    item.get("data_loss"),
                    item.get("error_category"),
                ),
            )
            for item in results
        ]
        observed_keys = [key for key, _ in observed_items]
        if len(set(observed_keys)) != len(observed_keys):
            raise ValueError(f"{path}: {fixture_id} schema policy result contains duplicate keys")
        observed = dict(observed_items)
        if observed != expected:
            raise ValueError(f"{path}: {fixture_id} schema policy truth table mismatch")


def parse_byte_count(path: Path, row: dict[str, str], field: str) -> int:
    value = row.get(field, "")
    if not BYTE_COUNT_PATTERN.fullmatch(value):
        raise ValueError(f"{path}: {field} must be a non-negative integer")
    return int(value)


def validate_byte_invariants(path: Path, rows: list[dict[str, str]]) -> dict[str, dict[str, int]]:
    by_fixture: dict[str, dict[str, set[int]]] = {
        fixture: {"encoded_bytes": set(), "compressed_bytes": set()}
        for fixture in EXPECTED_FIXTURES
    }
    for row in rows:
        fixture_id = row["fixture_id"]
        by_fixture[fixture_id]["encoded_bytes"].add(
            parse_byte_count(path, row, "encoded_bytes")
        )
        if row["scenario"] in {"serialize_then_compress", "decompress_then_decode"}:
            by_fixture[fixture_id]["compressed_bytes"].add(
                parse_byte_count(path, row, "compressed_bytes")
            )
    values: dict[str, dict[str, int]] = {}
    for fixture_id, fields in by_fixture.items():
        for field, observed in fields.items():
            if field == "compressed_bytes" and not observed:
                raise ValueError(f"{path}: {fixture_id} has no compressed byte invariant")
            if len(observed) != 1:
                raise ValueError(f"{path}: {fixture_id} has inconsistent {field}")
        values[fixture_id] = {
            field: next(iter(observed)) for field, observed in fields.items()
        }
    return values


def parse(path: Path) -> list[dict[str, str]]:
    with path.open(newline="", encoding="utf-8") as handle:
        rows = list(csv.DictReader(handle))
    if len(rows) != 174:
        raise ValueError(f"{path}: expected 174 rows, found {len(rows)}")
    if any(row.get("status") != "accepted" for row in rows):
        raise ValueError(f"{path}: every row must be accepted")
    timed = [
        row
        for row in rows
        if row.get("adapter") == "PostcardSerializer"
        and row.get("format") == "cache_binary"
        and row.get("scenario") in TIMED_SCENARIOS
    ]
    if len(timed) != 135:
        raise ValueError(f"{path}: expected 135 timed Postcard rows, found {len(timed)}")
    expected_keys = {
        (fixture, repetition, scenario)
        for fixture in EXPECTED_FIXTURES
        for repetition in EXPECTED_REPETITIONS
        for scenario in TIMED_SCENARIOS
    }
    observed_keys = {
        (row.get("fixture_id"), row.get("repetition_index"), row.get("scenario"))
        for row in timed
    }
    if len(observed_keys) != len(timed) or observed_keys != expected_keys:
        missing = sorted(expected_keys - observed_keys)
        unexpected = sorted(observed_keys - expected_keys)
        raise ValueError(
            f"{path}: duplicate or missing timed row key(s); missing={missing}, unexpected={unexpected}"
        )
    for scenario in TOTAL_SCENARIOS:
        count = sum(row.get("scenario") == scenario for row in timed)
        if count != 27:
            raise ValueError(f"{path}: expected 27 {scenario} rows, found {count}")
    fixtures = {row.get("fixture_id") for row in timed}
    if fixtures != EXPECTED_FIXTURES:
        raise ValueError(f"{path}: fixture set mismatch: {sorted(fixtures)}")
    if any(row.get("correctness_status") != "pass" for row in timed):
        raise ValueError(f"{path}: timed correctness status is not pass")
    for row in timed:
        for metric in SCENARIO_METRICS[row["scenario"]]:
            if not row.get(metric):
                raise ValueError(f"{path}: missing {metric} for {row.get('scenario')}")
            value = float(row[metric])
            if value != value or value in (float("inf"), float("-inf")):
                raise ValueError(f"{path}: non-finite {metric}")
        if not row.get("encoded_bytes"):
            raise ValueError(f"{path}: missing encoded_bytes")
        if row["scenario"] in {"serialize_then_compress", "decompress_then_decode"}:
            if not row.get("compressed_bytes"):
                raise ValueError(f"{path}: missing compressed_bytes")
    validate_conformance(path, rows)
    validate_byte_invariants(path, timed)
    return timed


def median(rows: list[dict[str, str]], metric: str) -> float:
    return statistics.median(float(row[metric]) for row in rows)


def scenario_median(rows: list[dict[str, str]], scenario: str, metric: str = "ns_op") -> float:
    selected = [row for row in rows if row.get("scenario") == scenario and row.get(metric)]
    if not selected:
        raise ValueError(f"no {metric} values for {scenario}")
    return median(selected, metric)


def metrics_for(rows: list[dict[str, str]]) -> dict[str, float]:
    return {
        "roundtrip_ns_op": scenario_median(rows, "roundtrip"),
        "encode_ns_op": scenario_median(rows, "encode"),
        "decode_ns_op": scenario_median(rows, "decode"),
        "serialize_then_compress_ns_op": scenario_median(
            rows, "serialize_then_compress"
        ),
        "decompress_then_decode_ns_op": scenario_median(
            rows, "decompress_then_decode"
        ),
        "encoded_bytes": median(rows, "encoded_bytes"),
        "compressed_bytes": median(
            [row for row in rows if row.get("compressed_bytes")],
            "compressed_bytes",
        ),
        "roundtrip_encode_stage_ns_op": scenario_median(
            rows, "roundtrip", "encode_ns_op"
        ),
        "roundtrip_decode_stage_ns_op": scenario_median(
            rows, "roundtrip", "decode_ns_op"
        ),
    }


def main(argv: list[str]) -> int:
    if not argv:
        raise SystemExit("usage: issue-123-metrics.py <result.csv> [result.csv ...]")
    paths = [Path(value) for value in argv]
    parsed = [(path, parse(path)) for path in paths]
    byte_invariants = [validate_byte_invariants(path, rows) for path, rows in parsed]
    if byte_invariants:
        reference = byte_invariants[0]
        for path, values in zip(paths[1:], byte_invariants[1:]):
            if values != reference:
                raise ValueError(f"{path}: byte invariants differ from the first input")
    rows = [row for _, input_rows in parsed for row in input_rows]
    per_input = [
        {"path": str(path), "metrics": metrics_for(input_rows)}
        for path, input_rows in parsed
    ]
    output = {
        "inputs": [str(path) for path in paths],
        "input_count": len(paths),
        "timed_row_count": len(rows),
        "primary_metric": "roundtrip_ns_op",
        "metrics": {
            metric: statistics.median(entry["metrics"][metric] for entry in per_input)
            for metric in per_input[0]["metrics"]
        },
        "per_input": per_input,
    }
    print(json.dumps(output, ensure_ascii=False, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
