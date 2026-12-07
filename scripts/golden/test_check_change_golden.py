#!/usr/bin/env python3
"""Self-tests of check_change_golden.py (positive and negative cases).

Only the public (non-evaluation) task directories are mutated here, so that this file
does not reveal the contents of the restricted evaluation tasks (change-tasks.md section 4).
"""

from __future__ import annotations

import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_change_golden as ccg  # noqa: E402

T1 = "t1-welcome-mode"
T2 = "t2-brightness-limit"


class ChangeGoldenCheckTest(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = Path(tempfile.mkdtemp())
        self.root = self.tmp / "changes"
        shutil.copytree(ccg.CHANGES_DIR, self.root)
        self.base = self.tmp / "base"
        self.base.mkdir()
        for p in ccg.BASE_DIR.glob("*.jsonl"):
            shutil.copy(p, self.base / p.name)

    def tearDown(self) -> None:
        shutil.rmtree(self.tmp)

    def run_check(self) -> list[str]:
        errors, _ = ccg.run(ccg.INDEX, self.root, self.base)
        return errors

    def rewrite(self, path: Path, fn) -> None:
        lines = [json.loads(x) for x in path.read_text(encoding="utf-8").splitlines()]
        fn(lines)
        path.write_text("".join(json.dumps(x, ensure_ascii=False) + "\n" for x in lines), encoding="utf-8")

    def assert_error(self, errors: list[str], needle: str) -> None:
        self.assertTrue(any(needle in e for e in errors), f"'{needle}' がない: {errors}")

    def test_repository_data_passes(self) -> None:
        errors, infos = ccg.run(ccg.INDEX, ccg.CHANGES_DIR, ccg.BASE_DIR)
        self.assertEqual(errors, [])
        self.assertEqual(len(infos), 9)
        for i in infos:
            self.assertEqual(i["rows_hit"], i["rows"], i["task"])

    def test_wrong_command_detected(self) -> None:
        self.rewrite(self.root / T1 / "s01-welcome-basic.jsonl",
                     lambda ls: ls[1]["expect"]["command"].update(brightness=31))
        self.assert_error(self.run_check(), "command が不一致")

    def test_wrong_row_detected(self) -> None:
        self.rewrite(self.root / T1 / "s02-welcome-rejections.jsonl",
                     lambda ls: ls[3]["expect"].update(row="T-121"))
        self.assert_error(self.run_check(), "row が不一致")

    def test_missing_row_reference_detected(self) -> None:
        self.rewrite(self.root / T1 / "s01-welcome-basic.jsonl", lambda ls: ls[1]["expect"].pop("row"))
        self.assert_error(self.run_check(), "行への参照（row）がない")

    def test_wrong_state_detected(self) -> None:
        self.rewrite(self.root / T2 / "s01-brightness-limit-boundaries.jsonl",
                     lambda ls: ls[6]["expect"]["state"].update(mode_param=81))
        self.assert_error(self.run_check(), "state が不一致")

    def test_monitor_mismatch_detected(self) -> None:
        self.rewrite(self.root / T1 / "m01-welcome-request-deadline.jsonl",
                     lambda ls: ls[2].update(expect_generated=[{"type": "INPUT_TIMEOUT"}]))
        self.assert_error(self.run_check(), "生成イベントが不一致")

    def test_uncovered_row_detected(self) -> None:
        (self.root / T1 / "s05-welcome-acks.jsonl").unlink()
        self.assert_error(self.run_check(), "T-109 を踏むシナリオがない")

    def test_uncovered_requirement_detected(self) -> None:
        for name in ("s02-welcome-rejections.jsonl", "m01-welcome-request-deadline.jsonl"):
            self.rewrite(self.root / T1 / name, lambda ls: ls[0]["requirements"].remove("LGT-001.4"))
        self.assert_error(self.run_check(), "要求ID LGT-001.4 に対応するシナリオがない")

    def test_false_reuse_claim_detected(self) -> None:
        def to_reuse(ls):
            for x in ls[1:]:
                if x["base_file"] == "s02-brightness-boundaries.jsonl":
                    x.update(action="reuse")
                    x.pop("replaced_by")
        self.rewrite(self.root / T2 / "base-mapping.jsonl", to_reuse)
        self.assert_error(self.run_check(), "再利用とした基本ゴールデンが更新後の仕様で成立しない")

    def test_unnecessary_revision_detected(self) -> None:
        def to_revised(ls):
            for x in ls[1:]:
                if x["base_file"] == "s01-manual-basic.jsonl":
                    x.update(action="revised", replaced_by=["s01-welcome-basic.jsonl"])
        self.rewrite(self.root / T1 / "base-mapping.jsonl", to_revised)
        self.assert_error(self.run_check(), "reuse とする")

    def test_base_golden_change_detected(self) -> None:
        self.rewrite(self.base / "s01-manual-basic.jsonl", lambda ls: ls[1].update(why="changed"))
        self.assert_error(self.run_check(), "base_sha256 が実際の値と一致しない")

    def test_diff_hash_mismatch_detected(self) -> None:
        p = self.root / T1 / "oracle-config.json"
        cfg = json.loads(p.read_text(encoding="utf-8"))
        cfg["diff_sha256"] = "0" * 64
        p.write_text(json.dumps(cfg), encoding="utf-8")
        self.assert_error(self.run_check(), "diff_sha256 が要求差分の実際のSHA-256")

    def test_config_event_mismatch_detected(self) -> None:
        p = self.root / T1 / "oracle-config.json"
        cfg = json.loads(p.read_text(encoding="utf-8"))
        cfg["overrides"]["events"].pop("REQ_WELCOME")
        p.write_text(json.dumps(cfg, ensure_ascii=False), encoding="utf-8")
        self.assert_error(self.run_check(), "イベント表")

    def test_version_mismatch_detected(self) -> None:
        self.rewrite(self.root / T1 / "s03-welcome-sample-auto.jsonl",
                     lambda ls: ls[0].update(task_golden_version="1.0.1"))
        self.assert_error(self.run_check(), "task_golden_version が 1.0.0 でない")

    def test_readme_hash_mismatch_detected(self) -> None:
        self.rewrite(self.root / T1 / "s01-welcome-basic.jsonl", lambda ls: ls[1].update(why="changed"))
        self.assert_error(self.run_check(), "README.md のハッシュ表が実際の内容と一致しない")

    def test_reuse_only_task_with_scenario_detected(self) -> None:
        shutil.copy(self.root / T1 / "s01-welcome-basic.jsonl", self.root / "t8-porting" / "s01-x.jsonl")
        self.assert_error(self.run_check(), "再利用のみのタスクに追加シナリオがある")

    def test_missing_task_directory_detected(self) -> None:
        shutil.rmtree(self.root / "t9-c-integration")
        self.assert_error(self.run_check(), "T9 (t9-c-integration): ディレクトリ")


if __name__ == "__main__":
    unittest.main()
