#!/usr/bin/env python3
"""Check the reports written by tools/harness/selftest.sh (Issue E05-01).

Usage: check_selftest.py <report dir> <golden dir>

For each language (c, rust) it checks that
  - the correct dummy passed every toy fixture,
  - each deliberate defect was reported at the expected scenario, step and
    field with the expected and actual values,
  - the golden run lists every *.jsonl scenario with a status and every step,
and that the C and Rust reports agree scenario by scenario (adapter identity
and adapter stderr excluded). Exit status 0 when every check holds.
"""

import json
import os
import sys

LANGS = ("c", "rust")
STATUSES = {"passed", "failed", "not_run", "error"}
TOY = ("TOY-01", "TOY-02", "TOY-03", "TOY-M1")

# defect -> (scenario that must fail, its expected first difference)
DEFECTS = {
    "wrap": ("TOY-02", {"seq": 1, "field": "state.next_command_id", "expected": 1, "actual": 0}),
    "ack": ("TOY-01", {"seq": 3, "field": "decision", "expected": "IGNORED", "actual": "ACCEPTED"}),
    "tick": (
        "TOY-M1",
        {"seq": 1, "field": "generated", "expected": [], "actual": [{"type": "INPUT_TIMEOUT", "command_id": None}]},
    ),
}

errors = []


def check(cond, msg):
    if not cond:
        errors.append(msg)
    return cond


def load(report_dir, name):
    with open(os.path.join(report_dir, name + ".json"), encoding="utf-8") as f:
        return json.load(f)


def by_id(report):
    return {s["scenario_id"]: s for s in report["scenarios"]}


def first_diff(scenario):
    for step in scenario["steps"]:
        for d in step["diffs"]:
            return {"seq": step["seq"], **d}
    return None


def comparable(report):
    """The report without what legitimately differs between the two dummies."""
    out = []
    for s in report["scenarios"]:
        out.append({k: v for k, v in s.items() if k != "adapter_stderr"})
    return {"overall": report["overall"], "summary": report["summary"], "scenarios": out}


def main(report_dir, golden_dir):
    golden_files = sorted(f for f in os.listdir(golden_dir) if f.endswith(".jsonl"))
    for lang in LANGS:
        ok = load(report_dir, f"{lang}-correct")
        sc = by_id(ok)
        check(ok["overall"] == "passed", f"{lang}-correct: overall {ok['overall']}")
        for sid in TOY:
            check(sc.get(sid, {}).get("status") == "passed", f"{lang}-correct: {sid} not passed")

        for bug, (sid, want) in DEFECTS.items():
            rep = load(report_dir, f"{lang}-bug-{bug}")
            sc = by_id(rep)
            check(rep["overall"] == "failed", f"{lang}-bug-{bug}: overall {rep['overall']}")
            check(sc[sid]["status"] == "failed", f"{lang}-bug-{bug}: {sid} status {sc[sid]['status']}")
            got = first_diff(sc[sid])
            check(got == want, f"{lang}-bug-{bug}: first difference {got}, expected {want}")
            for other in TOY:
                if other != sid:
                    check(sc[other]["status"] == "passed", f"{lang}-bug-{bug}: {other} should pass")

        crash = by_id(load(report_dir, f"{lang}-bug-crash"))
        for sid in ("TOY-01", "TOY-02", "TOY-03"):
            check(crash[sid]["status"] == "error", f"{lang}-bug-crash: {sid} status {crash[sid]['status']}")
            check(crash[sid]["adapter_exit"] == "exit code 3", f"{lang}-bug-crash: {sid} exit {crash[sid]['adapter_exit']}")

        gold = load(report_dir, f"{lang}-golden")
        names = [os.path.basename(s["file"]) for s in gold["scenarios"]]
        check(names == golden_files, f"{lang}-golden: scenarios {names} != files {golden_files}")
        check(gold["summary"]["scenarios"] == len(golden_files), f"{lang}-golden: summary count")
        check(
            sum(gold["summary"][k] for k in STATUSES) == len(golden_files),
            f"{lang}-golden: summary statuses do not add up",
        )
        for s in gold["scenarios"]:
            check(s["status"] in STATUSES, f"{lang}-golden: {s['scenario_id']} status {s['status']}")
            if s["status"] in ("passed", "failed"):
                check(len(s["steps"]) == s["steps_total"], f"{lang}-golden: {s['scenario_id']} steps missing")
        check(gold["overall"] != "passed", f"{lang}-golden: the dummy must not pass the lighting oracle")

    cases = ["correct", "golden"] + [f"bug-{b}" for b in list(DEFECTS) + ["crash"]]
    for case in cases:
        c = comparable(load(report_dir, f"c-{case}"))
        r = comparable(load(report_dir, f"rust-{case}"))
        check(c == r, f"{case}: C and Rust reports differ")

    for e in errors:
        print("check_selftest: " + e)
    print(f"check_selftest: {'passed' if not errors else 'FAILED'} ({len(errors)} problem(s))")
    return 0 if not errors else 1


if __name__ == "__main__":
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(2)
    sys.exit(main(sys.argv[1], sys.argv[2]))
