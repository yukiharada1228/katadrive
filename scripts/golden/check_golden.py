#!/usr/bin/env python3
"""ゴールデン入力列と期待値オラクルの検査（Issue E06-02）．

検査内容:
  1. testdata/golden/*.jsonl の形式（見出し行，連番，必須キー，版）
  2. 判断オラクル（s*.jsonl）: 遷移表 docs/requirements/lighting-transitions.csv の
     文字列（条件・状態更新・指令）だけを解釈して各ステップの判断を再導出し，
     手書きの期待値（参照行・判断種別・理由コード・指令・次状態）と全項目を比較する
  3. 期限監視オラクル（m*.jsonl）: lighting.md §5.4・§7.4 の期限監視を再導出して比較する
  4. 網羅: 遷移表の全行が1回以上踏まれ，仕様書§8の全LGT要求IDに1つ以上のシナリオが対応する
  5. README の網羅表・ハッシュ表が実際の内容と一致する（凍結の確認）

この検査器は期待値を作らない．期待値はJSONLに手書きで記録し，本検査器は別の経路
（遷移表の解釈）で再導出した結果との不一致を報告するだけである．

終了コード: 0 = 合格，1 = 不合格，2 = 入力ファイルの読み込み失敗．
標準ライブラリのみを使う．
"""

from __future__ import annotations

import argparse
import copy
import csv
import hashlib
import json
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
DEFAULT_CSV = REPO_ROOT / "docs" / "requirements" / "lighting-transitions.csv"
DEFAULT_DOC = REPO_ROOT / "docs" / "requirements" / "lighting.md"
DEFAULT_DIR = REPO_ROOT / "testdata" / "golden"

DECISION_FORMAT = "katadrive.golden.lighting.decision"
MONITOR_FORMAT = "katadrive.golden.lighting.deadline_monitor"
FORMAT_VERSION = "1.0.0"

MAX_BRIGHTNESS = 100
MAX_LUX = 100000
MAX_COMMAND_ID = 65535
INPUT_DEADLINE_MS = 500
ACK_DEADLINE_MS = 200

EVENT_FIELDS = {
    "REQ_OFF": set(), "REQ_MANUAL": {"brightness"}, "REQ_AUTO": set(),
    "SAMPLE": {"lux"}, "INPUT_TIMEOUT": set(), "ACK_OK": {"command_id"},
    "ACK_FAIL": {"command_id"}, "ACK_TIMEOUT": {"command_id"}, "RESET": set(),
}
STATE_KEYS = {"mode", "mode_param", "confirmed_output", "pending", "last_lux", "next_command_id"}


class OracleError(Exception):
    pass


# ---------------------------------------------------------------- transition table

def load_table(csv_path: Path) -> list[dict]:
    with csv_path.open(encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def auto_brightness(lux):
    lux = 0 if lux is None else lux
    return 20 + (60 * min(lux, 1000)) // 1000


def eval_guard(guard: str, st: dict, ev: dict) -> bool:
    if guard in ("ALWAYS", "OTHERWISE"):
        return True
    if guard == "BRIGHTNESS_OUT_OF_RANGE":
        return not 0 <= ev["brightness"] <= MAX_BRIGHTNESS
    if guard == "LUX_OUT_OF_RANGE":
        return not 0 <= ev["lux"] <= MAX_LUX
    if guard == "COMMAND_ID_OUT_OF_RANGE":
        return not 1 <= ev["command_id"] <= MAX_COMMAND_ID
    if guard == "MATCHES_PENDING":
        return st["pending"] is not None and st["pending"]["command_id"] == ev["command_id"]
    if guard == "RECOVERY_CONDITION":
        return st["pending"] is None and st["confirmed_output"] == 0
    raise OracleError(f"未知の条件 {guard}")


def eval_value(token: str, st: dict, ev: dict):
    if token == "要求輝度":
        return ev["brightness"]
    if token == "照度":
        return ev["lux"]
    if token == "auto(最終環境光)":
        return auto_brightness(st["last_lux"])
    if token == "auto(照度)":
        return auto_brightness(ev["lux"])
    if token in ("未受信", "不明", "なし"):
        return None
    if token == "保留中指令の目標輝度":
        if st["pending"] is None:
            raise OracleError("保留中指令がないのに目標輝度を参照した")
        return st["pending"]["brightness"]
    if token in ("ACTUATOR_FAILED", "ACTUATOR_NO_RESPONSE"):
        return token
    raise OracleError(f"未知の値 {token}")


PARAM_VARS = {"手動輝度": "MANUAL", "自動輝度": "AUTO", "故障理由": "FAULT"}
PLAIN_VARS = {"最終環境光": "last_lux", "確認済み出力": "confirmed_output", "保留中指令": "pending"}


def target_output(st: dict) -> int:
    return st["mode_param"] if st["mode"] in ("MANUAL", "AUTO") else 0


def apply_row(row: dict, st: dict, ev: dict) -> tuple[dict, dict]:
    new = copy.deepcopy(st)
    param_given = None
    if row["updates"] != "-":
        for part in row["updates"].split(";"):
            var, _, token = part.partition(":=")
            value = eval_value(token, new, ev)
            if var in PARAM_VARS:
                if PARAM_VARS[var] != row["next_state"]:
                    raise OracleError(f"{row['row_id']}: {var} は次状態 {row['next_state']} のパラメータでない")
                param_given = value
            elif var in PLAIN_VARS:
                new[PLAIN_VARS[var]] = value
            else:
                raise OracleError(f"{row['row_id']}: 未知の状態変数 {var}")
    if param_given is not None:
        new["mode_param"] = param_given
    elif row["next_state"] != st["mode"]:
        if row["next_state"] != "OFF":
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
            t = target_output(new)
        else:
            raise OracleError(f"{row['row_id']}: 未知の指令引数 {arg}")
        if new["pending"] is None and new["confirmed_output"] != t:
            cid = new["next_command_id"]
            new["next_command_id"] = 1 if cid == MAX_COMMAND_ID else cid + 1
            new["pending"] = {"command_id": cid, "brightness": t}
            cmd = ({"kind": "OFF", "command_id": cid} if t == 0
                   else {"kind": "SET", "command_id": cid, "brightness": t})
    elif row["command"] != "NO_CHANGE":
        raise OracleError(f"{row['row_id']}: 未知の指令 {row['command']}")
    return new, cmd


def derive(table: list[dict], st: dict, ev: dict) -> tuple[dict, dict, dict]:
    group = sorted((r for r in table if r["state"] == st["mode"] and r["event"] == ev["type"]),
                   key=lambda r: int(r["priority"]))
    if not group:
        raise OracleError(f"遷移表に組 ({st['mode']}, {ev['type']}) がない")
    for row in group:
        if eval_guard(row["guard"], st, ev):
            new, cmd = apply_row(row, st, ev)
            return row, new, cmd
    raise OracleError(f"組 ({st['mode']}, {ev['type']}) のどの行も成立しない")


# ---------------------------------------------------------------- files

def read_jsonl(path: Path, errors: list[str]) -> list[dict]:
    lines = []
    raw = path.read_bytes()
    if b"\r" in raw:
        errors.append(f"{path.name}: 改行はLFのみとする")
    for lineno, text in enumerate(raw.decode("utf-8").split("\n"), 1):
        if text == "":
            continue
        try:
            obj = json.loads(text)
        except json.JSONDecodeError as e:
            errors.append(f"{path.name}:{lineno}: JSONとして読めない: {e}")
            continue
        if not isinstance(obj, dict):
            errors.append(f"{path.name}:{lineno}: 1行は1つのJSONオブジェクトとする")
            continue
        lines.append(obj)
    return lines


def check_header(path: Path, lines: list[dict], fmt: str, errors: list[str]) -> dict | None:
    if not lines or lines[0].get("kind") != "header":
        errors.append(f"{path.name}: 1行目が header でない")
        return None
    h = lines[0]
    if h.get("format") != fmt:
        errors.append(f"{path.name}: format が {fmt} でない")
    if h.get("format_version") != FORMAT_VERSION:
        errors.append(f"{path.name}: format_version が {FORMAT_VERSION} でない")
    sid = h.get("scenario_id", "")
    if not path.name.startswith(sid.lower() + "-"):
        errors.append(f"{path.name}: ファイル名が scenario_id {sid} で始まらない")
    if not h.get("requirements"):
        errors.append(f"{path.name}: requirements が空")
    for i, line in enumerate(lines[1:], 1):
        if line.get("seq") != i:
            errors.append(f"{path.name}: seq が1からの連番でない（{i}行目の見出し後）")
            break
    return h


def check_decision_file(path: Path, table: list[dict], errors: list[str],
                        hits: dict[str, list[str]]) -> dict | None:
    lines = read_jsonl(path, errors)
    h = check_header(path, lines, DECISION_FORMAT, errors)
    if h is None:
        return None
    st = h.get("initial_state")
    if not isinstance(st, dict) or set(st) != STATE_KEYS:
        errors.append(f"{path.name}: initial_state のキーが不正")
        return h
    injected = st != {"mode": "OFF", "mode_param": None, "confirmed_output": None,
                      "pending": None, "last_lux": None, "next_command_id": 1}
    if injected != bool(h.get("requires_state_injection")):
        errors.append(f"{path.name}: requires_state_injection と initial_state が整合しない")
    for line in lines[1:]:
        where = f"{path.name} seq {line.get('seq')}"
        if line.get("kind") != "step":
            errors.append(f"{where}: kind が step でない")
            continue
        ev = line.get("event", {})
        fields = EVENT_FIELDS.get(ev.get("type"))
        if fields is None or set(ev) - {"type"} != fields or not all(
                isinstance(ev[k], int) and ev[k] >= 0 for k in fields):
            errors.append(f"{where}: event の形式が不正 {ev}")
            continue
        exp = line.get("expect", {})
        if not str(exp.get("row", "")).startswith("T-"):
            errors.append(f"{where}: 期待値に遷移表の行への参照（row）がない")
        try:
            row, new, cmd = derive(table, st, ev)
        except OracleError as e:
            errors.append(f"{where}: 再導出に失敗: {e}")
            return h
        got = {"row": row["row_id"], "decision": row["decision"], "reason": row["reason"],
               "command": cmd, "state": new}
        for key, val in got.items():
            if exp.get(key) != val:
                errors.append(f"{where}: {key} が不一致．期待値 {exp.get(key)} / 再導出 {val}")
        hits.setdefault(row["row_id"], []).append(f"{h['scenario_id']}#{line['seq']}")
        if (ev.get("brightness", 0) > 255 or ev.get("command_id", 0) > MAX_COMMAND_ID) \
                and not h.get("requires_wide_values"):
            errors.append(f"{where}: 1オクテットを超える輝度・65536以上の指令IDは "
                          "requires_wide_values のシナリオに置く")
        st = new
    return h


def check_monitor_file(path: Path, errors: list[str]) -> dict | None:
    lines = read_jsonl(path, errors)
    h = check_header(path, lines, MONITOR_FORMAT, errors)
    if h is None:
        return None
    if (h.get("input_deadline_ms"), h.get("ack_deadline_ms")) != (INPUT_DEADLINE_MS, ACK_DEADLINE_MS):
        errors.append(f"{path.name}: 期限の値が仕様（500 ms・200 ms）と異なる")
    origin = h.get("start_t_ms", 0)
    fired = False
    timers: dict[int, int] = {}
    now = origin
    for line in lines[1:]:
        where = f"{path.name} seq {line.get('seq')}"
        t = line.get("t_ms")
        if not isinstance(t, int) or t < now:
            errors.append(f"{where}: t_ms が単調増加でない")
            return h
        now = t
        if line.get("kind") == "notify":
            if line.get("event") not in EVENT_FIELDS:
                errors.append(f"{where}: 未知のイベント")
            kind = line.get("event_kind")
            if kind in ("REQUEST", "SAMPLE") and line.get("decision") != "ERROR":
                origin, fired = t, False
            if line.get("event") in ("ACK_OK", "ACK_FAIL"):
                timers.pop(line.get("event_command_id"), None)
            if line.get("issued_command_id") is not None:
                timers[line["issued_command_id"]] = t
        elif line.get("kind") == "tick":
            gen = []
            if not fired and t - origin >= INPUT_DEADLINE_MS:
                gen.append((origin + INPUT_DEADLINE_MS, {"type": "INPUT_TIMEOUT"}))
                fired = True
            for cid, start in sorted(timers.items()):
                if t - start >= ACK_DEADLINE_MS:
                    gen.append((start + ACK_DEADLINE_MS, {"type": "ACK_TIMEOUT", "command_id": cid}))
                    del timers[cid]
            gen = [g for _, g in sorted(gen, key=lambda x: x[0])]
            if line.get("expect_generated") != gen:
                errors.append(f"{where}: 生成イベントが不一致．期待値 {line.get('expect_generated')} / 再導出 {gen}")
        else:
            errors.append(f"{where}: kind が notify・tick でない")
    return h


# ---------------------------------------------------------------- coverage & README

def lgt_requirement_ids(doc_path: Path) -> list[str]:
    text = doc_path.read_text(encoding="utf-8")
    m = re.search(r"<!-- requirements:begin -->(.*?)<!-- requirements:end -->", text, re.S)
    if not m:
        raise OracleError("仕様書に requirements 表がない")
    return re.findall(r"^\|\s*(LGT-\d{3}\.\d+)\s*\|", m.group(1), re.M)


def coverage_table(table: list[dict], hits: dict[str, list[str]]) -> str:
    out = ["| 行 | 状態 | イベント | 判断種別 | 理由コード | 踏んだステップ（シナリオ#seq） |",
           "|---|---|---|---|---|---|"]
    for r in table:
        steps = hits.get(r["row_id"], [])
        shown = "，".join(steps[:4]) + ("，…" if len(steps) > 4 else "")
        out.append(f"| {r['row_id']} | {r['state']} | {r['event']} | {r['decision']} | {r['reason']} "
                   f"| {len(steps)}回: {shown} |")
    return "\n".join(out)


def requirement_table(req_ids: list[str], headers: list[dict]) -> str:
    out = ["| 要求ID | シナリオ |", "|---|---|"]
    for rid in req_ids:
        sids = [h["scenario_id"] for h in headers if rid in h.get("requirements", [])]
        out.append(f"| {rid} | {'，'.join(sids)} |")
    return "\n".join(out)


def hash_table(files: list[Path]) -> str:
    out = ["| ファイル | SHA-256 |", "|---|---|"]
    for p in files:
        out.append(f"| `{p.name}` | `{hashlib.sha256(p.read_bytes()).hexdigest()}` |")
    return "\n".join(out)


def marked(text: str, name: str) -> str | None:
    m = re.search(rf"<!-- {name}:begin -->\n(.*?)\n<!-- {name}:end -->", text, re.S)
    return m.group(1) if m else None


def check(csv_path: Path, doc_path: Path, golden_dir: Path) -> tuple[list[str], dict]:
    errors: list[str] = []
    table = load_table(csv_path)
    hits: dict[str, list[str]] = {}
    headers = []
    files = sorted(golden_dir.glob("*.jsonl"))
    if not files:
        errors.append(f"{golden_dir} に *.jsonl がない")
    for p in files:
        if p.name.startswith("s"):
            h = check_decision_file(p, table, errors, hits)
        elif p.name.startswith("m"):
            h = check_monitor_file(p, errors)
        else:
            errors.append(f"{p.name}: ファイル名は s（判断）または m（期限監視）で始める")
            h = None
        if h:
            headers.append(h)
    ids = [h.get("scenario_id") for h in headers]
    for sid in sorted({i for i in ids if ids.count(i) > 1}):
        errors.append(f"scenario_id {sid} が重複している")

    for r in table:
        if r["row_id"] not in hits:
            errors.append(f"遷移表の行 {r['row_id']} を踏むシナリオがない")
    req_ids = lgt_requirement_ids(doc_path)
    known = set(req_ids)
    for h in headers:
        for rid in h.get("requirements", []):
            if rid not in known:
                errors.append(f"{h.get('scenario_id')}: 仕様書にない要求ID {rid}")
    covered = {rid for h in headers for rid in h.get("requirements", [])}
    for rid in req_ids:
        if rid not in covered:
            errors.append(f"要求ID {rid} に対応するシナリオがない")

    generated = {
        "coverage": coverage_table(table, hits),
        "requirements": requirement_table(req_ids, headers),
        "hashes": hash_table(files),
    }
    readme = golden_dir / "README.md"
    if readme.exists():
        text = readme.read_text(encoding="utf-8")
        for name, body in generated.items():
            cur = marked(text, name)
            if cur is None:
                errors.append(f"README.md に表マーカー '{name}' がない")
            elif cur.strip() != body.strip():
                errors.append(f"README.md の表 '{name}' が実際の内容と一致しない（--print で再生成）")
    else:
        errors.append("testdata/golden/README.md がない")
    stats = {"files": len(files), "steps": sum(len(v) for v in hits.values()),
             "rows": len(table), "rows_hit": len(hits), "lgt_ids": len(req_ids)}
    return errors, {"generated": generated, "stats": stats}


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--csv", type=Path, default=DEFAULT_CSV)
    ap.add_argument("--doc", type=Path, default=DEFAULT_DOC)
    ap.add_argument("--dir", type=Path, default=DEFAULT_DIR)
    ap.add_argument("--print", dest="print_table", choices=["coverage", "requirements", "hashes"],
                    help="README に貼る表を標準出力へ出す")
    args = ap.parse_args(argv)
    try:
        errors, info = check(args.csv, args.doc, args.dir)
    except (OSError, UnicodeDecodeError, OracleError) as e:
        print(f"読み込み失敗: {e}", file=sys.stderr)
        return 2
    if args.print_table:
        print(info["generated"][args.print_table])
        return 0
    for e in errors:
        print(f"NG: {e}")
    s = info["stats"]
    print(f"files={s['files']} steps={s['steps']} rows_hit={s['rows_hit']}/{s['rows']} "
          f"lgt_requirement_ids={s['lgt_ids']} errors={len(errors)}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
