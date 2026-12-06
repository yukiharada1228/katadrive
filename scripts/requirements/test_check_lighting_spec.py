"""check_lighting_spec.py の正例・負例テスト．

実行: python3 -m unittest discover -s scripts/requirements -p 'test_*.py'
"""

from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_lighting_spec as chk  # noqa: E402

DOC = chk.DEFAULT_DOC.read_text(encoding="utf-8")
CSV = chk.DEFAULT_CSV.read_text(encoding="utf-8")


class CheckLightingSpecTest(unittest.TestCase):
    def run_check(self, doc: str = DOC, csv_text: str = CSV) -> list[str]:
        with tempfile.TemporaryDirectory() as d:
            dp, cp = Path(d) / "lighting.md", Path(d) / "lighting-transitions.csv"
            dp.write_text(doc, encoding="utf-8")
            cp.write_text(csv_text, encoding="utf-8")
            errors, _ = chk.check(dp, cp)
            rc = chk.main(["--doc", str(dp), "--csv", str(cp)])
        self.assertEqual(rc, 1 if errors else 0)
        return errors

    def assert_fails(self, needle: str, **kw: str) -> None:
        errors = self.run_check(**kw)
        self.assertTrue(errors, "負例が合格してしまった")
        self.assertTrue(any(needle in e for e in errors), f"'{needle}' を含むエラーがない: {errors}")

    def test_repository_files_pass(self) -> None:
        self.assertEqual(self.run_check(), [])

    def test_missing_pair_fails(self) -> None:
        lines = [l for l in CSV.splitlines() if not l.startswith("T-001,")]
        self.assert_fails("組（OFF, REQ_OFF）がない", csv_text="\n".join(lines) + "\n")

    def test_new_event_without_rows_fails(self) -> None:
        doc = DOC.replace("| RESET | 故障からの復帰要求 | なし |",
                          "| RESET | 故障からの復帰要求 | なし |\n| WELCOME | 追加イベント | なし |")
        self.assert_fails("組（FAULT, WELCOME）がない", doc=doc)

    def test_incomplete_guards_fail(self) -> None:
        csv_text = CSV.replace("T-003,OFF,REQ_MANUAL,2,OTHERWISE", "T-003,OFF,REQ_MANUAL,2,MATCHES_PENDING")
        self.assert_fails("OTHERWISE でない", csv_text=csv_text)

    def test_error_row_changing_state_fails(self) -> None:
        csv_text = CSV.replace("T-002,OFF,REQ_MANUAL,1,BRIGHTNESS_OUT_OF_RANGE,ERROR,OFF",
                               "T-002,OFF,REQ_MANUAL,1,BRIGHTNESS_OUT_OF_RANGE,ERROR,FAULT")
        self.assert_fails("状態・指令を変えてはならない", csv_text=csv_text)

    def test_undefined_reason_fails(self) -> None:
        csv_text = CSV.replace(",INVALID_SAMPLE,", ",UNKNOWN_REASON,", 1)
        self.assert_fails("未定義の理由コード", csv_text=csv_text)

    def test_unknown_requirement_id_fails(self) -> None:
        csv_text = CSV.replace(",LGT-005.3\n", ",LGT-005.9\n", 1)
        self.assert_fails("仕様書にない要求ID", csv_text=csv_text)

    def test_missing_verification_method_fails(self) -> None:
        doc = DOC.replace("| 境界値テスト（0，100000，100001） |", "|  |")
        self.assert_fails("検証方法がない", doc=doc)

    def test_language_type_name_fails(self) -> None:
        self.assert_fails("Rust の数値型名", doc=DOC + "\n輝度は u8 で表す．\n")
        self.assert_fails("C の型名", doc=DOC + "\n輝度は uint8_t で表す．\n")
        self.assert_fails("Rust の型名", csv_text=CSV + "T-999,OFF,RESET,9,ALWAYS,IGNORED,OFF,-,NO_CHANGE,NOT_IN_FAULT,Option\n")
        for word in ("int x", "float y", "double z", "long n", "short s", "const c", "static v"):
            with self.subTest(word=word):
                self.assert_fails("C の型名", doc=DOC + f"\n輝度は {word} で表す．\n")
        for word in ("&str", "Self"):
            with self.subTest(word=word):
                self.assert_fails("Rust の型名", doc=DOC + f"\n型は{word}とする．\n")

    def test_forbidden_word_adjacent_to_japanese_fails(self) -> None:
        self.assert_fails("コード片の記法", doc=DOC + "\n指令がなければNULLを返す．\n")
        self.assert_fails("C の型名", doc=DOC + "\n輝度はintで表す．\n")

    def test_fault_automatic_command_fails(self) -> None:
        csv_text = CSV.replace("T-058,FAULT,INPUT_TIMEOUT,1,ALWAYS,SAFE_SIDE,FAULT,最終環境光:=未受信,NO_CHANGE",
                               "T-058,FAULT,INPUT_TIMEOUT,1,ALWAYS,SAFE_SIDE,FAULT,最終環境光:=未受信,CMD(0)")
        self.assertNotEqual(csv_text, CSV)
        self.assert_fails("FAULT 中に指令を出せるのは REQ_OFF のみ", csv_text=csv_text)

    def test_code_block_fails(self) -> None:
        self.assert_fails("コードブロック", doc=DOC + "\n```rust\nlet x = 1;\n```\n")
        self.assert_fails("コード片の記法", doc=DOC + "\nState::Off\n")


if __name__ == "__main__":
    unittest.main()
