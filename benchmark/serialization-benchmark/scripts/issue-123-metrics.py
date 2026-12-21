#!/usr/bin/env python3
"""Parse Issue #123 Postcard contract-smoke CSVs into comparable medians."""

from __future__ import annotations

import csv
import json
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
SCENARIO_METRICS = {
    "encode": ("ns_op", "encode_ns_op"),
    "decode": ("ns_op", "decode_ns_op"),
    "roundtrip": ("ns_op", "encode_ns_op", "decode_ns_op"),
    "serialize_then_compress": ("ns_op", "encode_ns_op", "compression_ns_op"),
    "decompress_then_decode": ("ns_op", "decode_ns_op", "decompression_ns_op"),
}
TIMED_SCENARIOS = set(SCENARIO_METRICS)
TOTAL_SCENARIOS = tuple(SCENARIO_METRICS)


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
