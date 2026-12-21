#!/usr/bin/env python3
"""Regression tests for the Issue #123 fail-closed benchmark parser."""

from __future__ import annotations

import csv
import importlib.util
import json
import shutil
import tempfile
import unittest
from pathlib import Path


SCRIPT = Path(__file__).with_name("issue-123-metrics.py")
FIXTURE = (
    Path(__file__).parents[3]
    / "docs/benchmark/serde-cross-repo-0.5.5-issue-123/candidate/1"
)
spec = importlib.util.spec_from_file_location("issue_123_metrics", SCRIPT)
assert spec and spec.loader
metrics = importlib.util.module_from_spec(spec)
spec.loader.exec_module(metrics)


class Issue123MetricsTest(unittest.TestCase):
    def copy_fixture(self) -> tuple[tempfile.TemporaryDirectory[str], Path]:
        temporary = tempfile.TemporaryDirectory()
        target = Path(temporary.name) / "candidate"
        shutil.copytree(FIXTURE, target)
        return temporary, target

    def test_rejects_duplicate_schema_policy_keys(self) -> None:
        temporary, target = self.copy_fixture()
        self.addCleanup(temporary.cleanup)
        conformance = target / "conformance.json"
        document = json.loads(conformance.read_text(encoding="utf-8"))
        fixture = next(
            item
            for item in document["fixtures"]
            if item["fixture_id"] == "serde-schema-evolution-v1"
        )
        fixture["schema_policy_results"].append(
            dict(fixture["schema_policy_results"][0])
        )
        conformance.write_text(
            json.dumps(document, ensure_ascii=False), encoding="utf-8"
        )
        with self.assertRaises(ValueError):
            metrics.parse(target / "result.csv")

    def test_rejects_invalid_byte_counts(self) -> None:
        for invalid in ("nan", "-1", "1.5"):
            with self.subTest(invalid=invalid):
                temporary, target = self.copy_fixture()
                self.addCleanup(temporary.cleanup)
                result = target / "result.csv"
                with result.open(newline="", encoding="utf-8") as handle:
                    rows = list(csv.DictReader(handle))
                rows[0]["encoded_bytes"] = invalid
                with result.open("w", newline="", encoding="utf-8") as handle:
                    writer = csv.DictWriter(handle, fieldnames=rows[0].keys())
                    writer.writeheader()
                    writer.writerows(rows)
                with self.assertRaises(ValueError):
                    metrics.parse(result)


if __name__ == "__main__":
    unittest.main()
