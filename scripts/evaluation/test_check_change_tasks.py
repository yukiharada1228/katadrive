"""Self-tests for check_change_tasks.py (Issue E06-04)."""

from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_change_tasks as cct  # noqa: E402

T1 = cct.CHANGES_DIR / "t1-welcome-mode.md"
T3 = cct.CHANGES_DIR / "eval-t3-timeout.md"
T4 = cct.CHANGES_DIR / "eval-t4-error-kind.md"
T1_REG = {"category": "開発用", "base": "eval-base"}
T3_REG = {"category": "評価用", "base": "eval-base"}


def check_text(task: str, name: str, text: str, reg: dict) -> list[str]:
    errors: list[str] = []
    with tempfile.TemporaryDirectory() as tmp:
        p = Path(tmp) / name
        p.write_text(text, encoding="utf-8")
        cct.check_task(task, p, reg, errors)
    return errors


class RepositoryTest(unittest.TestCase):
    def test_repository_passes(self) -> None:
        errors, report = cct.run(cct.INDEX, cct.CHANGES_DIR)
        self.assertEqual(errors, [])
        self.assertEqual(len(report), 9)

    def test_t1_patched_table_covers_50_pairs(self) -> None:
        errors: list[str] = []
        stats = cct.check_task("T1", T1, T1_REG, errors)
        self.assertEqual(errors, [])
        self.assertEqual((stats["pairs"], stats["pairs_covered"], stats["rows"]), (50, 50, 91))


class NegativeTest(unittest.TestCase):
    def test_missing_transition_row_is_detected(self) -> None:
        text = T1.read_text(encoding="utf-8")
        lines = [ln for ln in text.splitlines() if not ln.startswith("add,T-122,")]
        errors = check_text("T1", T1.name, "\n".join(lines) + "\n", T1_REG)
        self.assertTrue(any("（FAULT, REQ_WELCOME）がない" in e for e in errors), errors)

    def test_row_id_outside_task_range_is_detected(self) -> None:
        text = T1.read_text(encoding="utf-8").replace("add,T-122,", "add,T-322,")
        errors = check_text("T1", T1.name, text, T1_REG)
        self.assertTrue(any("outside T-101..T-199" in e for e in errors), errors)

    def test_fault_auto_command_is_detected(self) -> None:
        bad = "add,T-122,FAULT,REQ_WELCOME,1,ALWAYS,ACCEPTED,FAULT,-,CMD(Welcome輝度),OK,LGT-003.5"
        text = T1.read_text(encoding="utf-8")
        text = "\n".join(bad if ln.startswith("add,T-122,") else ln for ln in text.splitlines()) + "\n"
        errors = check_text("T1", T1.name, text, T1_REG)
        self.assertTrue(any("REQ_OFF のみ" in e for e in errors), errors)

    def test_eval_task_without_banner_is_detected(self) -> None:
        text = T3.read_text(encoding="utf-8").replace(cct.BANNER, "")
        errors = check_text("T3", T3.name, text, T3_REG)
        self.assertTrue(any("restricted-access banner" in e for e in errors), errors)

    def test_category_mismatch_is_detected(self) -> None:
        errors = check_text("T3", T3.name, T3.read_text(encoding="utf-8"), T1_REG)
        self.assertTrue(any("differs from change-tasks.md" in e for e in errors), errors)

    def test_code_fragment_is_detected(self) -> None:
        text = T1.read_text(encoding="utf-8") + "\n輝度は u8 で表す．\n"
        errors = check_text("T1", T1.name, text, T1_REG)
        self.assertTrue(any("Rust の数値型名" in e for e in errors), errors)

    def test_unresolved_pending_command_is_detected(self) -> None:
        # change-tasks-v1 of T4: an out-of-range failure kind matching the pending command
        # was an ERROR that stopped the response deadline, so the command was never resolved.
        text = T4.read_text(encoding="utf-8").replace("<!-- deadline:keep-running: INVALID_FAILURE_KIND -->", "")
        errors = check_text("T4", T4.name, text, T3_REG)
        hits = [e for e in errors if "never resolved" in e]
        self.assertEqual(len(hits), 4, errors)
        self.assertTrue(any("T-401" in e for e in hits), errors)

    def test_unresolving_ack_timeout_row_is_detected(self) -> None:
        # Sorted after T-014 (same priority, earlier row) and before T-015 (MATCHES_PENDING).
        bad = "add,T-409,OFF,ACK_TIMEOUT,1,FAILURE_KIND_OUT_OF_RANGE,ERROR,OFF,-,NO_CHANGE,INVALID_FAILURE_KIND,LGT-005.8"
        text = T4.read_text(encoding="utf-8").replace("```\n<!-- patch:transitions:end -->", bad + "\n```\n<!-- patch:transitions:end -->")
        errors = check_text("T4", T4.name, text, T3_REG)
        self.assertTrue(any("T-409" in e and "generated once" in e for e in errors), errors)

    def test_hash_mismatch_is_detected(self) -> None:
        index = cct.INDEX.read_text(encoding="utf-8")
        h = cct.sha256(T3)
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / "change-tasks.md"
            p.write_text(index.replace(h, "0" * 64), encoding="utf-8")
            errors, _ = cct.run(p, cct.CHANGES_DIR)
        self.assertTrue(any("SHA-256 mismatch" in e and "eval-t3" in e for e in errors), errors)


if __name__ == "__main__":
    unittest.main()
