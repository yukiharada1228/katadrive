#!/usr/bin/env python3
"""Check the post-change golden oracles of the change tasks (Issue E06-08).

For every task T1..T9 registered in docs/evaluation/change-tasks.md, the directory
testdata/golden/changes/<diff file name without .md>/ must hold:

  oracle-config.json   semantics of the task that the transition table alone does not carry
                       (value ranges, event fields, extra guards, deadlines, variants).
                       Hand-transcribed from the requirement diff.
  base-mapping.jsonl   one line per base golden file (testdata/golden/*.jsonl): reused
                       unchanged, revised (replaced by a file in this directory) or dropped.
  README.md            description, version history and the SHA-256 table of the files.
  s*.jsonl / m*.jsonl  added or revised scenarios (decision / deadline monitor oracles).

Checks:
  1. The requirement diff named in the config exists, and its SHA-256 equals both the config
     value and the registry in change-tasks.md (section 4.5).
  2. The transition table of the task is built by applying the diff's transition patch to
     lighting-transitions.csv v1 (same code as scripts/evaluation/check_change_tasks.py);
     the tables of lighting.md (events, guards, reasons, requirements) likewise.
  3. Every step of every scenario is re-derived from that table (guards in priority order,
     updates left to right, CMD(t) rules 1-3 of lighting.md section 5.3) and compared with
     the hand-written expectation: row, decision, reason, command and state.  Every step must
     reference a row of the table.  Deadline-monitor scenarios are re-derived from the
     deadline rules in the config.
  4. Base mapping: every base golden file is listed exactly once with its current SHA-256.
     A "reuse" file must pass unchanged under the task semantics (for each listed variant);
     a "revised" or "dropped" file must fail under them (the revision was necessary).
  5. Coverage: every row of the task's table is hit by a step of the task's scenarios or of a
     reused base file; every requirement ID of the task's requirement table is covered by a
     scenario header unless the config lists it as out of scope with a reason.
  6. Consistency of the config with the patched tables (events, guards).
  7. README hash tables (per task) and the task table (top-level README) match the files.

The checker does not create expectations; it only reports mismatches between the
hand-written JSONL and an independent re-derivation from the requirement diff.

Exit codes: 0 = pass, 1 = fail, 2 = input error.  Standard library only.
"""

from __future__ import annotations

import argparse
import copy
import csv
import hashlib
import io
import json
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO_ROOT / "scripts" / "golden"))
sys.path.insert(0, str(REPO_ROOT / "scripts" / "evaluation"))
import check_change_tasks as cct  # noqa: E402
import check_golden as cg  # noqa: E402

CHANGES_DIR = REPO_ROOT / "testdata" / "golden" / "changes"
BASE_DIR = REPO_ROOT / "testdata" / "golden"
INDEX = REPO_ROOT / "docs" / "evaluation" / "change-tasks.md"
BASE_DOC = REPO_ROOT / "docs" / "requirements" / "lighting.md"
BASE_CSV = REPO_ROOT / "docs" / "requirements" / "lighting-transitions.csv"

FORMAT_VERSION = "2.0.0"
BASE_FORMAT_VERSION = "1.0.0"
MAPPING_FORMAT = "katadrive.golden.lighting.change_mapping"
CONFIG_NAME = "oracle-config.json"
MAPPING_NAME = "base-mapping.jsonl"

V1_DEFAULTS: dict = {
    "limits": {"max_brightness": 100, "max_lux": 100000, "max_command_id": 65535},
    "auto": {"low": 20, "high": 80, "knee": 1000},
    "events": {k: sorted(v) for k, v in cg.EVENT_FIELDS.items()},
    "request_events": ["REQ_OFF", "REQ_MANUAL", "REQ_AUTO"],
    "sample_events": ["SAMPLE"],
    "state_vars": ["mode", "mode_param", "confirmed_output", "pending", "last_lux", "next_command_id"],
    "param_vars": {"手動輝度": "MANUAL", "自動輝度": "AUTO", "故障理由": "FAULT"},
    "paramless_modes": ["OFF"],
    "target_output": {"MANUAL": "param", "AUTO": "param"},
    "command_constants": {},
    "fault_reasons": ["ACTUATOR_FAILED", "ACTUATOR_NO_RESPONSE"],
    "guards": {},
    "monitor": {
        "deadlines": [
            {"event": "INPUT_TIMEOUT", "header_key": "input_deadline_ms", "ms": 500,
             "origin_kinds": ["REQUEST", "SAMPLE"]},
        ],
        "ack_deadline_ms": 200,
        "ack_stop": {"ACK_OK": "always", "ACK_FAIL": "always"},
    },
}
BUILTIN_GUARDS = {"ALWAYS", "OTHERWISE", "BRIGHTNESS_OUT_OF_RANGE", "LUX_OUT_OF_RANGE",
                  "COMMAND_ID_OUT_OF_RANGE", "MATCHES_PENDING", "RECOVERY_CONDITION"}
PLAIN_VARS = {"最終環境光": "last_lux", "確認済み出力": "confirmed_output", "保留中指令": "pending"}
CONFIG_KEYS = {"task", "diff", "diff_sha256", "task_golden_version", "reuse_only", "overrides",
               "variants", "default_variant", "compare", "requirements_out_of_scope", "note"}


class OracleError(Exception):
    pass


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def deep_merge(base: dict, over: dict) -> dict:
    """Merge `over` into `base`: dicts merge recursively, other values replace, null deletes the key."""
    out = copy.deepcopy(base)
    for k, v in over.items():
        if v is None:
            out.pop(k, None)
        elif isinstance(v, dict) and isinstance(out.get(k), dict):
            out[k] = deep_merge(out[k], v)
        else:
            out[k] = copy.deepcopy(v)
    return out


# ---------------------------------------------------------------- semantics

class Semantics:
    """Interpreter of the transition table under the parameters of one task (and variant)."""

    def __init__(self, cfg: dict, table: list[dict]):
        self.c = cfg
        self.table = table

    def initial_state(self) -> dict:
        init = {"mode": "OFF", "mode_param": None, "confirmed_output": None, "pending": None,
                "last_lux": None, "next_command_id": 1}
        return {k: init[k] for k in self.c["state_vars"]}

    def auto(self, lux):
        a = self.c["auto"]
        lux = 0 if lux is None else lux
        return a["low"] + ((a["high"] - a["low"]) * min(lux, a["knee"])) // a["knee"]

    def guard(self, expr, st: dict, ev: dict) -> bool:
        if isinstance(expr, dict):
            if len(expr) != 1:
                raise OracleError(f"条件式は1キーとする: {expr}")
            (op, arg), = expr.items()
            if op == "all":
                return all(self.guard(x, st, ev) for x in arg)
            if op == "any":
                return any(self.guard(x, st, ev) for x in arg)
            if op == "not":
                return not self.guard(arg, st, ev)
            if op == "field_in":
                return ev[arg[0]] in arg[1]
            if op == "field_eq":
                return ev[arg[0]] == arg[1]
            raise OracleError(f"未知の条件演算 {op}")
        lim = self.c["limits"]
        if expr in ("ALWAYS", "OTHERWISE"):
            return True
        if expr == "BRIGHTNESS_OUT_OF_RANGE":
            return not 0 <= ev["brightness"] <= lim["max_brightness"]
        if expr == "LUX_OUT_OF_RANGE":
            return not 0 <= ev["lux"] <= lim["max_lux"]
        if expr == "COMMAND_ID_OUT_OF_RANGE":
            return not 1 <= ev["command_id"] <= lim["max_command_id"]
        if expr == "MATCHES_PENDING":
            return st["pending"] is not None and st["pending"]["command_id"] == ev["command_id"]
        if expr == "RECOVERY_CONDITION":
            return st["pending"] is None and st["confirmed_output"] == 0
        if expr in self.c["guards"]:
            return self.guard(self.c["guards"][expr], st, ev)
        raise OracleError(f"未知の条件 {expr}")

    def value(self, token: str, st: dict, ev: dict):
        if token == "要求輝度":
            return ev["brightness"]
        if token == "照度":
            return ev["lux"]
        if token == "auto(最終環境光)":
            return self.auto(st["last_lux"])
        if token == "auto(照度)":
            return self.auto(ev["lux"])
        if token in ("未受信", "不明", "なし"):
            return None
        if token == "保留中指令の目標輝度":
            if st["pending"] is None:
                raise OracleError("保留中指令がないのに目標輝度を参照した")
            return st["pending"]["brightness"]
        if token in self.c["fault_reasons"]:
            return token
        raise OracleError(f"未知の値 {token}")

    def target_output(self, st: dict) -> int:
        spec = self.c["target_output"].get(st["mode"])
        if spec is None:
            return 0
        if spec == "param":
            return st["mode_param"]
        return self.c["command_constants"][spec]

    def apply_row(self, row: dict, st: dict, ev: dict) -> tuple[dict, dict]:
        new = copy.deepcopy(st)
        param_vars = self.c["param_vars"]
        param_given = None
        if row["updates"] != "-":
            for part in row["updates"].split(";"):
                var, _, token = part.partition(":=")
                val = self.value(token, new, ev)
                if var in param_vars:
                    if param_vars[var] != row["next_state"]:
                        raise OracleError(f"{row['row_id']}: {var} は次状態 {row['next_state']} のパラメータでない")
                    param_given = val
                elif var in PLAIN_VARS and PLAIN_VARS[var] in new:
                    new[PLAIN_VARS[var]] = val
                else:
                    raise OracleError(f"{row['row_id']}: 未知の状態変数 {var}")
        if param_given is not None:
            new["mode_param"] = param_given
        elif row["next_state"] != st["mode"]:
            if row["next_state"] not in self.c["paramless_modes"]:
                raise OracleError(f"{row['row_id']}: 次状態のパラメータが与えられていない")
            new["mode_param"] = None
        new["mode"] = row["next_state"]

        cmd = {"kind": "NO_CHANGE"}
        m = re.fullmatch(r"CMD\((.+)\)", row["command"])
        if m:
            arg = m.group(1)
            if arg == "0":
                t = 0
            elif arg == "要求輝度":
                t = ev["brightness"]
            elif arg == "自動輝度":
                t = new["mode_param"]
            elif arg == "目標出力":
                t = self.target_output(new)
            elif arg in self.c["command_constants"]:
                t = self.c["command_constants"][arg]
            else:
                raise OracleError(f"{row['row_id']}: 未知の指令引数 {arg}")
            if new["pending"] is None and new["confirmed_output"] != t:
                cid = new["next_command_id"]
                new["next_command_id"] = 1 if cid == self.c["limits"]["max_command_id"] else cid + 1
                new["pending"] = {"command_id": cid, "brightness": t}
                cmd = ({"kind": "OFF", "command_id": cid} if t == 0
                       else {"kind": "SET", "command_id": cid, "brightness": t})
        elif row["command"] != "NO_CHANGE":
            raise OracleError(f"{row['row_id']}: 未知の指令 {row['command']}")
        return new, cmd

    def derive(self, st: dict, ev: dict) -> tuple[dict, dict, dict]:
        group = sorted((r for r in self.table if r["state"] == st["mode"] and r["event"] == ev["type"]),
                       key=lambda r: int(r["priority"]))
        if not group:
            raise OracleError(f"遷移表に組 ({st['mode']}, {ev['type']}) がない")
        for row in group:
            if self.guard(row["guard"], st, ev):
                new, cmd = self.apply_row(row, st, ev)
                return row, new, cmd
        raise OracleError(f"組 ({st['mode']}, {ev['type']}) のどの行も成立しない")


# ---------------------------------------------------------------- scenario checks

def check_header(name: str, lines: list[dict], fmt: str, is_task: bool, ctx: dict,
                 errors: list[str]) -> dict | None:
    if not lines or lines[0].get("kind") != "header":
        errors.append(f"{name}: 1行目が header でない")
        return None
    h = lines[0]
    if h.get("format") != fmt:
        errors.append(f"{name}: format が {fmt} でない")
    if is_task:
        if h.get("format_version") != FORMAT_VERSION:
            errors.append(f"{name}: format_version が {FORMAT_VERSION} でない")
        if h.get("change_task") != ctx["task"]:
            errors.append(f"{name}: change_task が {ctx['task']} でない")
        if h.get("task_golden_version") != ctx["version"]:
            errors.append(f"{name}: task_golden_version が {ctx['version']} でない")
        if h.get("diff_sha256") != ctx["diff_sha256"]:
            errors.append(f"{name}: diff_sha256 が要求差分のSHA-256と一致しない")
        sid = str(h.get("scenario_id", ""))
        prefix = f"{ctx['task']}-"
        if not sid.startswith(prefix) or not Path(name).name.startswith(sid[len(prefix):].lower() + "-"):
            errors.append(f"{name}: scenario_id は '{prefix}<ファイル名の接頭辞>' とする（{sid}）")
        if ctx["variants"] and h.get("variant") not in ctx["variants"]:
            errors.append(f"{name}: variant が {sorted(ctx['variants'])} のいずれでもない")
    elif h.get("format_version") != BASE_FORMAT_VERSION:
        errors.append(f"{name}: format_version が {BASE_FORMAT_VERSION} でない")
    if not h.get("requirements"):
        errors.append(f"{name}: requirements が空")
    for i, line in enumerate(lines[1:], 1):
        if line.get("seq") != i:
            errors.append(f"{name}: seq が1からの連番でない（見出し後 {i} 行目）")
            break
    return h


def check_decision(name: str, lines: list[dict], sem: Semantics, is_task: bool, ctx: dict,
                   errors: list[str], hits: dict[str, list[str]]) -> dict | None:
    h = check_header(name, lines, cg.DECISION_FORMAT, is_task, ctx, errors)
    if h is None:
        return None
    st = h.get("initial_state")
    keys = set(sem.c["state_vars"])
    if not isinstance(st, dict) or set(st) != keys:
        errors.append(f"{name}: initial_state のキーが {sorted(keys)} でない")
        return h
    if (st != sem.initial_state()) != bool(h.get("requires_state_injection")):
        errors.append(f"{name}: requires_state_injection と initial_state が整合しない")
    events = sem.c["events"]
    max_cid = sem.c["limits"]["max_command_id"]
    for line in lines[1:]:
        where = f"{name} seq {line.get('seq')}"
        if line.get("kind") != "step":
            errors.append(f"{where}: kind が step でない")
            continue
        ev = line.get("event", {})
        fields = events.get(ev.get("type"))
        if fields is None or set(ev) - {"type"} != set(fields) or not all(
                isinstance(ev[k], int) and not isinstance(ev[k], bool) and ev[k] >= 0 for k in fields):
            errors.append(f"{where}: event の形式が不正 {ev}")
            return h
        exp = line.get("expect", {})
        if not str(exp.get("row", "")).startswith("T-"):
            errors.append(f"{where}: 期待値に遷移表の行への参照（row）がない")
        try:
            row, new, cmd = sem.derive(st, ev)
        except (OracleError, KeyError) as e:
            errors.append(f"{where}: 再導出に失敗: {e}")
            return h
        got = {"row": row["row_id"], "decision": row["decision"], "reason": row["reason"],
               "command": cmd, "state": new}
        for key, val in got.items():
            if exp.get(key) != val:
                errors.append(f"{where}: {key} が不一致．期待値 {exp.get(key)} / 再導出 {val}")
        hits.setdefault(row["row_id"], []).append(f"{h.get('scenario_id')}#{line['seq']}")
        if (ev.get("brightness", 0) > 255 or ev.get("command_id", 0) > max_cid) \
                and not h.get("requires_wide_values"):
            errors.append(f"{where}: 1オクテットを超える輝度・65536以上の指令IDは "
                          "requires_wide_values のシナリオに置く")
        st = new
    return h


def event_kind(cfg: dict, event: str) -> str:
    if event in cfg["request_events"]:
        return "REQUEST"
    if event in cfg["sample_events"]:
        return "SAMPLE"
    return "OTHER"


def check_monitor(name: str, lines: list[dict], cfg: dict, is_task: bool, ctx: dict,
                  errors: list[str]) -> dict | None:
    h = check_header(name, lines, cg.MONITOR_FORMAT, is_task, ctx, errors)
    if h is None:
        return None
    mon = cfg["monitor"]
    expected_keys = {d["header_key"]: d["ms"] for d in mon["deadlines"]}
    expected_keys["ack_deadline_ms"] = mon["ack_deadline_ms"]
    for key, ms in expected_keys.items():
        if key in h:
            if h[key] != ms:
                errors.append(f"{name}: {key} が {ms} でない（{h[key]}）")
        elif is_task:
            errors.append(f"{name}: header に {key} がない")
    start = h.get("start_t_ms", 0)
    origins = [start for _ in mon["deadlines"]]
    fired = [False for _ in mon["deadlines"]]
    timers: dict[int, int] = {}
    now = start
    for line in lines[1:]:
        where = f"{name} seq {line.get('seq')}"
        t = line.get("t_ms")
        if not isinstance(t, int) or t < now:
            errors.append(f"{where}: t_ms が単調増加でない")
            return h
        now = t
        if line.get("kind") == "notify":
            event = line.get("event")
            if event not in cfg["events"]:
                errors.append(f"{where}: 未知のイベント {event}")
                return h
            kind = line.get("event_kind")
            if kind != event_kind(cfg, event):
                errors.append(f"{where}: event_kind が {event_kind(cfg, event)} でない（{kind}）")
            if line.get("decision") != "ERROR":
                for i, d in enumerate(mon["deadlines"]):
                    if kind in d["origin_kinds"]:
                        origins[i], fired[i] = t, False
            stop = mon["ack_stop"].get(event)
            if stop == "always" or (stop == "non_error" and line.get("decision") != "ERROR"):
                timers.pop(line.get("event_command_id"), None)
            elif stop is not None and stop not in ("always", "non_error"):
                raise OracleError(f"ack_stop の値が不正 {stop}")
            if line.get("issued_command_id") is not None:
                timers[line["issued_command_id"]] = t
        elif line.get("kind") == "tick":
            gen = []
            for i, d in enumerate(mon["deadlines"]):
                if not fired[i] and t - origins[i] >= d["ms"]:
                    gen.append((origins[i] + d["ms"], i, 0, {"type": d["event"]}))
                    fired[i] = True
            for cid, begin in sorted(timers.items()):
                if t - begin >= mon["ack_deadline_ms"]:
                    gen.append((begin + mon["ack_deadline_ms"], len(mon["deadlines"]), cid,
                                {"type": "ACK_TIMEOUT", "command_id": cid}))
                    del timers[cid]
            got = [g[3] for g in sorted(gen, key=lambda x: x[:3])]
            if line.get("expect_generated") != got:
                errors.append(f"{where}: 生成イベントが不一致．期待値 {line.get('expect_generated')} / 再導出 {got}")
        else:
            errors.append(f"{where}: kind が notify・tick でない")
    return h


def check_scenario(path: Path, name: str, sems: dict[str, Semantics], variant: str, is_task: bool,
                   ctx: dict, errors: list[str], hits: dict[str, list[str]]) -> dict | None:
    lines = cg.read_jsonl(path, errors)
    base = path.name
    sem = sems[variant]
    if base.startswith("s"):
        return check_decision(name, lines, sem, is_task, ctx, errors, hits)
    if base.startswith("m"):
        return check_monitor(name, lines, sem.c, is_task, ctx, errors)
    errors.append(f"{name}: ファイル名は s（判断）または m（期限監視）で始める")
    return None


# ---------------------------------------------------------------- task

def table_ids(doc: str, table: str) -> list[str]:
    m = re.search(rf"<!-- {table}:begin -->(.*?)<!-- {table}:end -->", doc, re.S)
    if not m:
        raise OracleError(f"lighting.md に表 {table} がない")
    return [cells[0] for cells in cct.md_rows(m.group(1))]


def task_dir_name(reg: dict) -> str:
    return Path(reg["file"]).name.removesuffix(".md")


def marked(text: str, name: str) -> str | None:
    m = re.search(rf"<!-- {name}:begin -->\n(.*?)\n<!-- {name}:end -->", text, re.S)
    return m.group(1) if m else None


def hash_table(d: Path) -> str:
    out = ["| ファイル | SHA-256 |", "|---|---|"]
    for p in sorted(x for x in d.iterdir() if x.is_file() and x.name != "README.md"):
        out.append(f"| `{p.name}` | `{sha256(p)}` |")
    return "\n".join(out)


def check_task(task: str, reg: dict, registry_hashes: dict[str, str], root: Path,
               base_dir: Path, errors: list[str]) -> dict:
    dname = task_dir_name(reg)
    d = root / dname
    where = f"{task} ({dname})"
    info = {"task": task, "dir": dname, "version": "-", "kind": "-", "files": 0,
            "rows": 0, "rows_hit": 0, "steps": 0}
    if not d.is_dir():
        errors.append(f"{where}: ディレクトリ {d.relative_to(REPO_ROOT) if d.is_relative_to(REPO_ROOT) else d} がない")
        return info
    try:
        raw_cfg = json.loads((d / CONFIG_NAME).read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as e:
        errors.append(f"{where}: {CONFIG_NAME} を読めない: {e}")
        return info
    unknown = set(raw_cfg) - CONFIG_KEYS
    if unknown:
        errors.append(f"{where}: {CONFIG_NAME} に未知のキー {sorted(unknown)}")
    if raw_cfg.get("task") != task:
        errors.append(f"{where}: config の task が {task} でない")
    if raw_cfg.get("diff") != reg["file"]:
        errors.append(f"{where}: config の diff が change-tasks.md の要求差分 {reg['file']} でない")
    diff_path = REPO_ROOT / reg["file"]
    actual = sha256(diff_path)
    if raw_cfg.get("diff_sha256") != actual:
        errors.append(f"{where}: config の diff_sha256 が要求差分の実際のSHA-256 {actual} と一致しない")
    if registry_hashes.get(reg["file"]) != actual:
        errors.append(f"{where}: 要求差分のSHA-256が change-tasks.md §4.5 の登録値と一致しない")
    version = raw_cfg.get("task_golden_version")
    if not isinstance(version, str) or not re.fullmatch(r"\d+\.\d+\.\d+", version):
        errors.append(f"{where}: task_golden_version がSemVerでない")
    reuse_only = bool(raw_cfg.get("reuse_only"))
    info.update(version=version or "-", kind="基本ゴールデンの再利用のみ" if reuse_only else "更新後ゴールデン")

    # Transition table and spec tables after applying the diff (same code as check_change_tasks.py).
    diff_text = diff_path.read_text(encoding="utf-8")
    patch_errors: list[str] = []
    csv_text = cct.apply_row_patches(BASE_CSV.read_text(encoding="utf-8"), diff_text, task, patch_errors)
    doc = cct.apply_table_patches(BASE_DOC.read_text(encoding="utf-8"), diff_text)
    errors.extend(f"{where}: 遷移表の差分の適用: {e}" for e in patch_errors)
    table = list(csv.DictReader(io.StringIO(csv_text)))
    info["rows"] = len(table)

    cfg = deep_merge(V1_DEFAULTS, raw_cfg.get("overrides", {}))
    variants_raw = raw_cfg.get("variants") or {}
    default_variant = raw_cfg.get("default_variant", "")
    if variants_raw and default_variant not in variants_raw:
        errors.append(f"{where}: default_variant が variants にない")
        return info
    sems = {name: Semantics(deep_merge(cfg, ov), table) for name, ov in variants_raw.items()} \
        if variants_raw else {"": Semantics(cfg, table)}
    ctx = {"task": task, "version": version, "diff_sha256": actual, "variants": set(variants_raw)}

    # Config consistency with the patched spec tables.
    events = set(table_ids(doc, "events"))
    for vname, sem in sems.items():
        if set(sem.c["events"]) != events:
            errors.append(f"{where}: config の events {sorted(sem.c['events'])} が要求差分適用後のイベント表 "
                          f"{sorted(events)} と一致しない")
    guards = set(table_ids(doc, "guards"))
    for g in set(cfg["guards"]):
        if g not in guards:
            errors.append(f"{where}: config の条件 {g} が要求差分適用後の条件表にない")
    for r in table:
        if r["guard"] not in BUILTIN_GUARDS and r["guard"] not in cfg["guards"]:
            errors.append(f"{where}: 遷移表の条件 {r['guard']} の解釈が config にない")
    reasons = set(table_ids(doc, "reasons"))
    for r in table:
        if r["reason"] not in reasons:
            errors.append(f"{where}: {r['row_id']} の理由コード {r['reason']} が理由コード表にない")
    req_ids = table_ids(doc, "requirements")
    out_of_scope = raw_cfg.get("requirements_out_of_scope") or {}
    for rid, reason in out_of_scope.items():
        if rid not in req_ids:
            errors.append(f"{where}: 対象外とした要求ID {rid} が要求差分適用後の要求表にない")
        if not str(reason).strip():
            errors.append(f"{where}: 対象外とした要求ID {rid} に理由がない")

    hits: dict[str, list[str]] = {}
    headers: list[dict] = []

    # Base mapping.
    mapping_errors: list[str] = []
    mlines = cg.read_jsonl(d / MAPPING_NAME, mapping_errors) if (d / MAPPING_NAME).exists() else []
    errors.extend(f"{where}: {e}" for e in mapping_errors)
    if not mlines or mlines[0].get("kind") != "header":
        errors.append(f"{where}: {MAPPING_NAME} の1行目が header でない")
        return info
    mh = mlines[0]
    if (mh.get("format"), mh.get("format_version")) != (MAPPING_FORMAT, FORMAT_VERSION):
        errors.append(f"{where}: {MAPPING_NAME} の format・format_version が不正")
    if (mh.get("change_task"), mh.get("task_golden_version"), mh.get("diff_sha256")) != (task, version, actual):
        errors.append(f"{where}: {MAPPING_NAME} の header の change_task・task_golden_version・diff_sha256 が不正")
    base_files = sorted(base_dir.glob("*.jsonl"))
    seen: dict[str, dict] = {}
    for line in mlines[1:]:
        bf = line.get("base_file")
        if bf in seen:
            errors.append(f"{where}: {MAPPING_NAME} に {bf} が重複している")
        seen[bf] = line
    names = {p.name for p in base_files}
    for bf in seen:
        if bf not in names:
            errors.append(f"{where}: {MAPPING_NAME} の {bf} が基本ゴールデンにない")
    task_files = sorted(p for p in d.glob("*.jsonl") if p.name != MAPPING_NAME)
    task_names = {p.name for p in task_files}
    for p in base_files:
        line = seen.get(p.name)
        if line is None:
            errors.append(f"{where}: 基本ゴールデン {p.name} が {MAPPING_NAME} にない")
            continue
        if line.get("base_sha256") != sha256(p):
            errors.append(f"{where}: {p.name} の base_sha256 が実際の値と一致しない（基本ゴールデンが変わった）")
        action = line.get("action")
        if not str(line.get("why", "")).strip():
            errors.append(f"{where}: {p.name} の対応に理由（why）がない")
        if action == "reuse":
            vs = line.get("variants") or ([default_variant] if variants_raw else [""])
            if variants_raw and (not line.get("variants") or set(vs) - set(variants_raw)):
                errors.append(f"{where}: {p.name} の variants が不正")
                continue
            for v in vs:
                errs: list[str] = []
                h = check_scenario(p, f"{dname}:{p.name}" + (f"[{v}]" if v else ""), sems, v, False,
                                   ctx, errs, hits)
                errors.extend(f"{where}: 再利用とした基本ゴールデンが更新後の仕様で成立しない: {e}" for e in errs)
                if h and v == vs[0]:
                    headers.append(h)
            if variants_raw:
                # Variants not claimed must really fail; otherwise the mapping under-reports reuse.
                for v in sorted(set(variants_raw) - set(vs)):
                    errs = []
                    check_scenario(p, p.name, sems, v, False, ctx, errs, {})
                    if not errs:
                        errors.append(f"{where}: {p.name} は {v} でも成立するのに variants に含めていない")
        elif action in ("revised", "dropped"):
            errs = []
            check_scenario(p, p.name, sems, default_variant if variants_raw else "", False, ctx, errs, {})
            if not errs:
                errors.append(f"{where}: {p.name} は更新後の仕様でも変更なしで成立する．{action} でなく reuse とする")
            refs = line.get("replaced_by", [])
            if action == "revised" and not refs:
                errors.append(f"{where}: {p.name} は revised だが replaced_by がない")
            for ref in refs:
                if ref not in task_names:
                    errors.append(f"{where}: {p.name} の replaced_by {ref} がディレクトリにない")
        else:
            errors.append(f"{where}: {p.name} の action が reuse・revised・dropped でない")

    if reuse_only:
        if task_files:
            errors.append(f"{where}: 再利用のみのタスクに追加シナリオがある")
        if any(line.get("action") != "reuse" for line in seen.values()):
            errors.append(f"{where}: 再利用のみのタスクで reuse 以外の対応がある")
        if reg["golden"] != "不要":
            errors.append(f"{where}: change-tasks.md の追加ゴールデンが「不要」でないのに再利用のみ")
    else:
        if not task_files:
            errors.append(f"{where}: 追加ゴールデンが「要」のタスクにシナリオがない")
        if reg["golden"] != "要":
            errors.append(f"{where}: change-tasks.md の追加ゴールデンが「要」でないのにシナリオがある")

    # Scenarios of the task.
    for p in task_files:
        errs: list[str] = []
        lines_preview = cg.read_jsonl(p, errs)
        v = lines_preview[0].get("variant", "") if lines_preview else ""
        if variants_raw and v not in sems:
            errors.append(f"{where}: {p.name}: variant が {sorted(sems)} のいずれでもない")
            continue
        h = check_scenario(p, f"{dname}/{p.name}", sems, v if variants_raw else "", True, ctx, errs, hits)
        errors.extend(errs)
        if h:
            headers.append(h)
    ids = [h.get("scenario_id") for h in headers]
    for sid in sorted({i for i in ids if ids.count(i) > 1}):
        errors.append(f"{where}: scenario_id {sid} が重複している")

    # Coverage.
    for r in table:
        if r["row_id"] not in hits:
            errors.append(f"{where}: 遷移表の行 {r['row_id']} を踏むシナリオがない")
    known = set(req_ids)
    covered = set()
    for h in headers:
        for rid in h.get("requirements", []):
            if rid not in known:
                errors.append(f"{where}: {h.get('scenario_id')}: 要求差分適用後の要求表にない要求ID {rid}")
            covered.add(rid)
    # Like check_golden.py, the base non-LGT IDs (e.g. the context-map requirement) are not
    # scenario requirements; IDs added by the diff always are.
    base_ids = set(table_ids(BASE_DOC.read_text(encoding="utf-8"), "requirements"))
    for rid in req_ids:
        if not rid.startswith("LGT-") and rid in base_ids:
            continue
        if rid not in covered and rid not in out_of_scope:
            errors.append(f"{where}: 要求ID {rid} に対応するシナリオがない（対象外なら config に理由を書く）")

    # README hash table.
    readme = d / "README.md"
    if readme.exists():
        cur = marked(readme.read_text(encoding="utf-8"), "hashes")
        if cur is None:
            errors.append(f"{where}: README.md に表マーカー 'hashes' がない")
        elif cur.strip() != hash_table(d).strip():
            errors.append(f"{where}: README.md のハッシュ表が実際の内容と一致しない（--print hashes で再生成）")
    else:
        errors.append(f"{where}: README.md がない")
    info.update(files=len(task_files), rows_hit=sum(1 for r in table if r["row_id"] in hits),
                steps=sum(len(v) for v in hits.values()))
    return info


def tasks_table(infos: list[dict]) -> str:
    out = ["| タスク | ディレクトリ | 版 | 種類 | 追加・改訂シナリオ数 |", "|---|---|---|---|---|"]
    for i in infos:
        out.append(f"| {i['task']} | `{i['dir']}/` | {i['version']} | {i['kind']} | {i['files']} |")
    return "\n".join(out)


def run(index: Path, root: Path, base_dir: Path) -> tuple[list[str], list[dict]]:
    errors: list[str] = []
    text = index.read_text(encoding="utf-8")
    registry = cct.parse_index(text)
    hashes = cct.parse_hashes(text)
    if sha256(BASE_DOC) != cct.BASE_DOC_SHA or sha256(BASE_CSV) != cct.BASE_CSV_SHA:
        errors.append("lighting.md・遷移表が v1 と異なる（要求差分は v1 に対する差分）")
    infos = []
    for task in cct.TASKS:
        reg = registry.get(task)
        if reg is None:
            errors.append(f"{task}: change-tasks.md に登録がない")
            continue
        infos.append(check_task(task, reg, hashes, root, base_dir, errors))
    expected = {task_dir_name(registry[t]) for t in cct.TASKS if t in registry}
    for p in sorted(root.iterdir()) if root.is_dir() else []:
        if p.is_dir() and p.name not in expected:
            errors.append(f"{p.name}: change-tasks.md のタスクに対応しないディレクトリ")
    readme = root / "README.md"
    if readme.exists():
        cur = marked(readme.read_text(encoding="utf-8"), "tasks")
        if cur is None:
            errors.append("changes/README.md に表マーカー 'tasks' がない")
        elif cur.strip() != tasks_table(infos).strip():
            errors.append("changes/README.md のタスク表が実際の内容と一致しない（--print tasks で再生成）")
    else:
        errors.append("testdata/golden/changes/README.md がない")
    return errors, infos


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--index", type=Path, default=INDEX)
    ap.add_argument("--dir", type=Path, default=CHANGES_DIR)
    ap.add_argument("--base-dir", type=Path, default=BASE_DIR)
    ap.add_argument("--print", dest="print_table", choices=["tasks", "hashes"],
                    help="README に貼る表を出力する（hashes は --task が必要）")
    ap.add_argument("--task", help="--print hashes の対象ディレクトリ名")
    args = ap.parse_args(argv)
    if args.print_table == "hashes":
        if not args.task:
            ap.error("--print hashes には --task <ディレクトリ名> が必要")
        print(hash_table(args.dir / args.task))
        return 0
    try:
        errors, infos = run(args.index, args.dir, args.base_dir)
    except (OSError, UnicodeDecodeError, ValueError, OracleError) as e:
        print(f"読み込み失敗: {e}", file=sys.stderr)
        return 2
    if args.print_table == "tasks":
        print(tasks_table(infos))
        return 0
    for i in infos:
        print(f"{i['task']} {i['dir']} v{i['version']} files={i['files']} steps={i['steps']} "
              f"rows_hit={i['rows_hit']}/{i['rows']}")
    for e in errors:
        print(f"NG: {e}")
    print(f"tasks={len(infos)} errors={len(errors)}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
