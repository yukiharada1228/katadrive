"""plan.py の正例・負例テスト（Issue E00-02，要求 PLN-01 / OPS-01）．

実行: python3 -m unittest discover -s scripts/planning -p 'test_*.py' -v

validate / docs --check の負例は，マニフェスト等を一時ディレクトリへ複製して改変し，
CIと同じコマンド `python3 scripts/planning/plan.py <cmd>` の終了コードを確かめる．
verify の負例は GitHub 呼び出しをモックし，マニフェストと一致する状態から親子関係を1件外す．
"""

from __future__ import annotations

import copy
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))
import plan  # noqa: E402

MANIFEST = json.loads((ROOT / "docs/planning/issue-manifest.json").read_text(encoding="utf-8"))
REQUIREMENTS = json.loads((ROOT / "docs/planning/requirements.json").read_text(encoding="utf-8"))
REGISTRATION = json.loads((ROOT / "docs/planning/github-registration.json").read_text(encoding="utf-8"))
GENERATED = ["roadmap.md", "requirements.md", "issue-map.md", "dependency-graph.md"]


def run_cli(cmd: list[str], manifest: dict = MANIFEST, requirements: dict = REQUIREMENTS) -> subprocess.CompletedProcess:
    """Run plan.py in a scratch copy of the repository layout with the given planning data."""
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        (root / "scripts/planning").mkdir(parents=True)
        (root / "docs/planning").mkdir(parents=True)
        shutil.copy(HERE / "plan.py", root / "scripts/planning/plan.py")
        shutil.copy(ROOT / "docs/planning/github-registration.json", root / "docs/planning/github-registration.json")
        for name in GENERATED:
            shutil.copy(ROOT / "docs" / name, root / "docs" / name)
        (root / "docs/planning/issue-manifest.json").write_text(json.dumps(manifest, ensure_ascii=False), encoding="utf-8")
        (root / "docs/planning/requirements.json").write_text(json.dumps(requirements, ensure_ascii=False), encoding="utf-8")
        return subprocess.run([sys.executable, "scripts/planning/plan.py"] + cmd, cwd=root, capture_output=True, text=True)


def tasks(m: dict) -> dict:
    return {i["key"]: i for i in m["issues"] if i["kind"] == "task"}


class ValidateTest(unittest.TestCase):
    def assert_cli_fails(self, needle: str, cmd: list[str], **kw) -> None:
        p = run_cli(cmd, **kw)
        self.assertEqual(p.returncode, 1, p.stdout + p.stderr)
        self.assertIn(needle, p.stdout)

    def test_repository_manifest_passes(self) -> None:
        self.assertEqual(plan.validate(MANIFEST, REQUIREMENTS), [])
        p = run_cli(["validate"])
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)

    def test_unknown_dependency_key_fails(self) -> None:
        m = copy.deepcopy(MANIFEST)
        tasks(m)["E00-02"]["depends_on"].append("E99-99")
        self.assert_cli_fails("E00-02: unknown dependency E99-99", ["validate"], manifest=m)

    def test_dependency_cycle_fails(self) -> None:
        m = copy.deepcopy(MANIFEST)
        ts = tasks(m)
        # Pick an existing edge a -> b (b blocked by a) with equal milestone and priority, then add the
        # reverse edge so that only the cycle check can reject it.
        pair = next((a, b) for b, t in sorted(ts.items()) for a in t["depends_on"]
                    if ts[a]["milestone"] == t["milestone"] and ts[a]["priority"] == t["priority"])
        a, b = pair
        ts[a]["depends_on"].append(b)
        self.assertEqual(plan.validate(m, REQUIREMENTS)[:1], ["dependency cycle among: %s" % plan.topo_order(m)[1]])
        self.assert_cli_fails("dependency cycle among:", ["validate"], manifest=m)

    def test_uncovered_requirement_fails(self) -> None:
        m = copy.deepcopy(MANIFEST)
        ts = tasks(m)
        # Choose a requirement whose referencing sub-issues all keep at least one other requirement ID.
        refs: dict = {}
        for t in ts.values():
            for q in t["requirement_ids"]:
                refs.setdefault(q, []).append(t)
        kinds = {x["id"]: x["kind"] for x in REQUIREMENTS["requirements"]}
        q = next(q for q, lst in sorted(refs.items())
                 if kinds[q] != "hypothesis" and all(len(t["requirement_ids"]) > 1 for t in lst))
        for t in refs[q]:
            t["requirement_ids"].remove(q)
        for e in m["issues"]:  # epics are not counted for coverage, but keep them consistent
            if e["kind"] == "epic" and q in e["requirement_ids"] and len(e["requirement_ids"]) > 1:
                e["requirement_ids"].remove(q)
        self.assert_cli_fails("requirement %s is not covered by any sub-issue" % q, ["validate"], manifest=m)

    def test_docs_check_detects_stale_generated_docs(self) -> None:
        p = run_cli(["docs", "--check"])
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
        m = copy.deepcopy(MANIFEST)
        tasks(m)["E00-02"]["title"] += "（改題）"
        self.assert_cli_fails("STALE:", ["docs", "--check"], manifest=m)


def fake_remote(m: dict, r: dict, reg: dict) -> list:
    """GitHub issue nodes exactly matching the manifest (the shape fetch_issues returns)."""
    num = {k: v["number"] for k, v in reg["issues"].items()}
    ms_title = {x["key"]: x["title"] for x in m["milestones"]}
    nodes = []
    for i in m["issues"]:
        k = i["key"]
        nodes.append({
            "number": num[k], "title": plan.issue_title(i), "body": plan.render_body(i, m, r, reg),
            "databaseId": reg["issues"][k]["id"], "id": reg["issues"][k]["node_id"], "url": reg["issues"][k]["url"],
            "state": "OPEN", "milestone": {"title": ms_title[i["milestone"]]},
            "labels": {"nodes": [{"name": n} for n in plan.issue_labels(i)]},
            "parent": {"number": num[i["parent"]]} if i["kind"] == "task" else None,
            "blockedBy": {"nodes": [{"number": num[d]} for d in i["depends_on"]]},
        })
    return nodes


class VerifyTest(unittest.TestCase):
    def run_verify(self, nodes: list) -> list:
        milestones = [{"title": x["title"]} for x in MANIFEST["milestones"]]
        labels = json.dumps([{"name": x["name"]} for x in MANIFEST["labels"]])
        with mock.patch.object(plan, "fetch_issues", return_value=nodes), \
             mock.patch.object(plan, "api", return_value=milestones), \
             mock.patch.object(plan, "gh", return_value=labels), \
             mock.patch("builtins.print"):
            return plan.verify(MANIFEST, REQUIREMENTS, REGISTRATION)

    def test_matching_state_passes(self) -> None:
        self.assertEqual(self.run_verify(fake_remote(MANIFEST, REQUIREMENTS, REGISTRATION)), [])

    def test_removed_parent_link_fails(self) -> None:
        nodes = fake_remote(MANIFEST, REQUIREMENTS, REGISTRATION)
        n = REGISTRATION["issues"]["E00-02"]["number"]
        next(x for x in nodes if x["number"] == n)["parent"] = None
        errs = self.run_verify(nodes)
        self.assertEqual(len(errs), 1, errs)
        self.assertIn("E00-02: native parent is None", errs[0])

    def test_removed_dependency_fails(self) -> None:
        nodes = fake_remote(MANIFEST, REQUIREMENTS, REGISTRATION)
        n = REGISTRATION["issues"]["E00-02"]["number"]
        next(x for x in nodes if x["number"] == n)["blockedBy"]["nodes"] = []
        errs = self.run_verify(nodes)
        self.assertTrue(any("E00-02: blocked_by differs" in e for e in errs), errs)

    def test_verify_cli_exit_code_on_mismatch(self) -> None:
        nodes = fake_remote(MANIFEST, REQUIREMENTS, REGISTRATION)
        next(x for x in nodes if x["parent"])["parent"] = None
        with mock.patch.object(plan, "fetch_issues", return_value=nodes), \
             mock.patch.object(plan, "api", return_value=[{"title": x["title"]} for x in MANIFEST["milestones"]]), \
             mock.patch.object(plan, "gh", return_value=json.dumps([{"name": x["name"]} for x in MANIFEST["labels"]])), \
             mock.patch.object(sys, "argv", ["plan.py", "verify"]), \
             mock.patch("builtins.print"):
            with self.assertRaises(SystemExit) as cm:
                plan.main()
        self.assertEqual(cm.exception.code, 1)


if __name__ == "__main__":
    os.chdir(ROOT)
    unittest.main()
