#!/usr/bin/env python3
"""check_golden.py の自己テスト（正例と負例）．"""

from __future__ import annotations

import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_golden as cg  # noqa: E402


class GoldenCheckTest(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = Path(tempfile.mkdtemp())
        self.dir = self.tmp / "golden"
        shutil.copytree(cg.DEFAULT_DIR, self.dir)
        self.csv = self.tmp / "t.csv"
        shutil.copy(cg.DEFAULT_CSV, self.csv)

    def tearDown(self) -> None:
        shutil.rmtree(self.tmp)

    def run_check(self) -> list[str]:
        errors, _ = cg.check(self.csv, cg.DEFAULT_DOC, self.dir)
        return errors

    def mutate(self, name: str, seq: int, fn) -> None:
        p = self.dir / name
        lines = [json.loads(x) for x in p.read_text(encoding="utf-8").splitlines()]
        fn(lines[seq])
        p.write_text("".join(json.dumps(x, ensure_ascii=False) + "\n" for x in lines), encoding="utf-8")

    def assert_error(self, errors: list[str], needle: str) -> None:
        self.assertTrue(any(needle in e for e in errors), f"'{needle}' がない: {errors}")

    def test_repository_data_passes(self) -> None:
        errors, info = cg.check(cg.DEFAULT_CSV, cg.DEFAULT_DOC, cg.DEFAULT_DIR)
        self.assertEqual(errors, [])
        self.assertEqual(info["stats"]["rows_hit"], info["stats"]["rows"])

    def test_wrong_command_id_detected(self) -> None:
        self.mutate("s01-manual-basic.jsonl", 1, lambda x: x["expect"]["command"].update(command_id=2))
        self.assert_error(self.run_check(), "command が不一致")

    def test_wrong_row_detected(self) -> None:
        self.mutate("s01-manual-basic.jsonl", 1, lambda x: x["expect"].update(row="T-020"))
        self.assert_error(self.run_check(), "row が不一致")

    def test_wrong_state_detected(self) -> None:
        self.mutate("s03-auto-conversion-boundaries.jsonl", 5,
                    lambda x: x["expect"]["state"].update(mode_param=22))
        self.assert_error(self.run_check(), "state が不一致")

    def test_missing_row_reference_detected(self) -> None:
        self.mutate("s01-manual-basic.jsonl", 1, lambda x: x["expect"].pop("row"))
        self.assert_error(self.run_check(), "行への参照（row）がない")

    def test_uncovered_row_detected(self) -> None:
        (self.dir / "s12-command-id-wrap.jsonl").unlink()
        (self.dir / "s07-fault-off-retry.jsonl").unlink()
        self.assert_error(self.run_check(), "T-066 を踏むシナリオがない")

    def test_monitor_mismatch_detected(self) -> None:
        self.mutate("m01-input-deadline-boundary.jsonl", 1,
                    lambda x: x.update(expect_generated=[{"type": "INPUT_TIMEOUT"}]))
        self.assert_error(self.run_check(), "生成イベントが不一致")

    def test_hash_change_detected(self) -> None:
        self.mutate("s01-manual-basic.jsonl", 1, lambda x: x.update(why="changed"))
        self.assert_error(self.run_check(), "表 'hashes' が実際の内容と一致しない")

    def test_wide_value_outside_wide_scenario_detected(self) -> None:
        self.mutate("s02-brightness-boundaries.jsonl", 1, lambda x: x["event"].update(brightness=256))
        self.assert_error(self.run_check(), "requires_wide_values")


if __name__ == "__main__":
    unittest.main()
