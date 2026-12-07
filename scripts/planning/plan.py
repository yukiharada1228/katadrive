#!/usr/bin/env python3
"""KataDrive planning tool.

Source of truth: docs/planning/issue-manifest.json and docs/planning/requirements.json.

  plan.py validate   static checks (schema, duplicates, requirement coverage, DAG, milestones)
  plan.py docs       regenerate docs/{roadmap,requirements,issue-map,dependency-graph}.md
  plan.py docs --check   fail if generated docs are stale (writes nothing)
  plan.py sync       idempotently register labels/milestones/issues/sub-issues/dependencies on GitHub
  plan.py verify     re-fetch GitHub state and compare with the manifest (exit 1 on any mismatch)

Requires Python 3.9+ and, for sync/verify, an authenticated `gh` CLI.
"""
import json
import os
import re
import subprocess
import sys
import time
from collections import defaultdict

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PLAN = os.path.join(ROOT, "docs", "planning")
MANIFEST = os.path.join(PLAN, "issue-manifest.json")
REQUIREMENTS = os.path.join(PLAN, "requirements.json")
REGISTRATION = os.path.join(PLAN, "github-registration.json")
REQUIRED_TEXT = ["background", "objective"]
REQUIRED_LIST = ["requirement_ids", "scope", "non_goals", "deliverables", "acceptance", "verification", "risks"]
EVAL_TYPES = {"benchmark", "review"}


def load():
    m = json.load(open(MANIFEST, encoding="utf-8"))
    r = json.load(open(REQUIREMENTS, encoding="utf-8"))
    reg = json.load(open(REGISTRATION, encoding="utf-8")) if os.path.exists(REGISTRATION) else {"issues": {}}
    return m, r, reg


# --------------------------------------------------------------------------- graph helpers
def ms_index(m):
    return {x["key"]: i for i, x in enumerate(m["milestones"])}


def tasks_of(m):
    return [i for i in m["issues"] if i["kind"] == "task"]


def topo_order(m):
    """Kahn's algorithm over leaf issues; returns (order, leftover). leftover != [] means a cycle."""
    idx = ms_index(m)
    tasks = {t["key"]: t for t in tasks_of(m)}
    indeg = {k: len(t["depends_on"]) for k, t in tasks.items()}
    rev = defaultdict(list)
    for k, t in tasks.items():
        for d in t["depends_on"]:
            rev[d].append(k)
    sortkey = lambda k: (idx[tasks[k]["milestone"]], k)
    ready = sorted([k for k, d in indeg.items() if d == 0], key=sortkey)
    order = []
    while ready:
        k = ready.pop(0)
        order.append(k)
        for n in rev[k]:
            indeg[n] -= 1
            if indeg[n] == 0:
                ready.append(n)
        ready.sort(key=sortkey)
    return order, sorted(set(tasks) - set(order))


def levels(m):
    tasks = {t["key"]: t for t in tasks_of(m)}
    order, _ = topo_order(m)
    lv = {}
    for k in order:
        lv[k] = 1 + max([lv[d] for d in tasks[k]["depends_on"]], default=-1)
    return lv


def critical_path(m):
    tasks = {t["key"]: t for t in tasks_of(m)}
    order, _ = topo_order(m)
    best, prev = {}, {}
    for k in order:
        cands = [(best[d], d) for d in tasks[k]["depends_on"]]
        if cands:
            b, p = max(cands)
            best[k], prev[k] = b + 1, p
        else:
            best[k], prev[k] = 1, None
    end = max(best, key=lambda k: (best[k], k))
    path = []
    while end:
        path.append(end)
        end = prev[end]
    return path[::-1]


def ancestors(m):
    tasks = {t["key"]: t for t in tasks_of(m)}
    order, _ = topo_order(m)
    anc = {}
    for k in order:
        s = set()
        for d in tasks[k]["depends_on"]:
            s.add(d)
            s |= anc[d]
        anc[k] = s
    return anc


# --------------------------------------------------------------------------- validate
def validate(m, r):
    errs = []
    idx = ms_index(m)
    labels = {l["name"] for l in m["labels"]}
    reqs = {x["id"]: x for x in r["requirements"]}
    keys = [i["key"] for i in m["issues"]]
    by = {i["key"]: i for i in m["issues"]}
    if len(keys) != len(set(keys)):
        errs.append("duplicate issue keys: %s" % sorted({k for k in keys if keys.count(k) > 1}))
    titles = [i["title"] for i in m["issues"]]
    if len(titles) != len(set(titles)):
        errs.append("duplicate titles: %s" % sorted({t for t in titles if titles.count(t) > 1}))
    if len(reqs) != len(r["requirements"]):
        errs.append("duplicate requirement IDs")
    for i in m["issues"]:
        k = i["key"]
        if not re.fullmatch(r"E\d\d(-\d\d)?", k):
            errs.append("%s: malformed key" % k)
        if i["milestone"] not in idx:
            errs.append("%s: unknown milestone %s" % (k, i["milestone"]))
        for f in REQUIRED_TEXT:
            if not i.get(f, "").strip():
                errs.append("%s: empty %s" % (k, f))
        for f in REQUIRED_LIST:
            if not i.get(f):
                errs.append("%s: empty %s" % (k, f))
        for q in i["requirement_ids"]:
            if q not in reqs:
                errs.append("%s: unknown requirement %s" % (k, q))
        for l in issue_labels(i):
            if l not in labels:
                errs.append("%s: unknown label %s" % (k, l))
        if i["kind"] == "task":
            p = by.get(i["parent"])
            if not p or p["kind"] != "epic":
                errs.append("%s: parent %s is not an epic" % (k, i["parent"]))
            elif idx[i["milestone"]] > idx[p["milestone"]]:
                errs.append("%s: milestone later than parent epic" % k)
            for d in i["depends_on"]:
                if d == k:
                    errs.append("%s: depends on itself" % k)
                elif d not in by:
                    errs.append("%s: unknown dependency %s" % (k, d))
                elif by[d]["kind"] != "task":
                    errs.append("%s: dependency %s is an epic (use leaf issues)" % (k, d))
                elif idx[by[d]["milestone"]] > idx[i["milestone"]]:
                    errs.append("%s (%s) depends on %s in a later milestone (%s)" % (k, i["milestone"], d, by[d]["milestone"]))
                if d in by and by[d]["kind"] == "task" and by[d]["priority"] > i["priority"]:
                    errs.append("%s (%s) depends on lower-priority %s (%s)" % (k, i["priority"], d, by[d]["priority"]))
            if "needs:human" in i.get("labels", []) and not i.get("human_action"):
                errs.append("%s: needs:human without human_action" % k)
            if len(i["depends_on"]) != len(set(i["depends_on"])):
                errs.append("%s: duplicate dependencies" % k)
        else:
            kids = [t for t in tasks_of(m) if t["parent"] == k]
            if not kids:
                errs.append("%s: epic without sub-issues" % k)
            elif max(idx[t["milestone"]] for t in kids) != idx[i["milestone"]]:
                errs.append("%s: epic milestone must equal its latest sub-issue milestone" % k)
            if i["depends_on"]:
                errs.append("%s: epics must not carry dependencies" % k)
    if errs:
        return errs
    order, leftover = topo_order(m)
    if leftover:
        errs.append("dependency cycle among: %s" % leftover)
        return errs
    # requirement coverage
    cover = defaultdict(list)
    for t in tasks_of(m):
        for q in t["requirement_ids"]:
            cover[q].append(t["key"])
    for q in reqs:
        if not cover[q]:
            errs.append("requirement %s is not covered by any sub-issue" % q)
    for q, x in reqs.items():
        if x["kind"] == "hypothesis":
            if not [k for k in cover[q] if by[k]["type"] in EVAL_TYPES]:
                errs.append("hypothesis %s is not linked to an evaluation issue" % q)
    # epic-level edges required by spec §15.3 (checked transitively on leaf issues)
    anc = ancestors(m)
    for a, b in m.get("spec_required_epic_edges", []):
        ok = any(any(by[x]["parent"] == a for x in anc[t["key"]]) for t in tasks_of(m) if t["parent"] == b)
        if not ok:
            errs.append("spec-required epic dependency %s -> %s is not realised by leaf dependencies" % (a, b))
    for a in m.get("area_coverage", []):
        for e in a["epics"]:
            if e not in by:
                errs.append("area '%s' maps to unknown epic %s" % (a["area"], e))
    return errs


# --------------------------------------------------------------------------- rendering
def issue_labels(i):
    return ["priority:" + i["priority"], "type:" + i["type"]] + ["area:" + a for a in i["areas"]] + list(i.get("labels", []))


def issue_title(i):
    return "[%s] %s%s" % (i["key"], "Epic: " if i["kind"] == "epic" else "", i["title"])


def spec_refs(i, reqs, spec):
    secs = []
    for q in i["requirement_ids"]:
        for s in reqs[q]["spec_section"].split(","):
            if s not in secs:
                secs.append(s)
    secs.sort(key=lambda s: [int(x) for x in re.findall(r"\d+", s)])
    return "%s %s" % (spec, ", ".join(secs))


def ref(k, by, reg):
    n = reg["issues"].get(k, {}).get("number")
    return ("#%d `%s` %s" % (n, k, by[k]["title"])) if n else ("`%s` %s" % (k, by[k]["title"]))


def render_body(i, m, r, reg):
    by = {x["key"]: x for x in m["issues"]}
    reqs = {x["id"]: x for x in r["requirements"]}
    o = [m["key_marker"].format(key=i["key"]),
         "<!-- 正本は docs/planning/issue-manifest.json．本文を直接編集せず，マニフェストを更新して `scripts/planning/plan.py sync` を実行する -->", ""]
    head = "> **Key** `%s` · **Milestone** %s · **Priority** %s · **Type** %s" % (i["key"], i["milestone"], i["priority"], i["type"])
    if i["kind"] == "task":
        head += " · **Parent** " + ref(i["parent"], by, reg)
    o += [head, "", "## Background", i["background"], "", "## Objective", i["objective"], "", "## Requirement IDs"]
    for q in i["requirement_ids"]:
        x = reqs[q]
        tag = x["priority"] if x["priority"] != "-" else x["kind"]
        o.append("- `%s` (%s%s) — %s" % (q, tag, "，派生ID" if x["origin"] == "derived" else "", x["text"]))
    o += ["", "## Scope"] + ["- " + s for s in i["scope"]]
    o += ["", "## Non-goals"] + ["- " + s for s in i["non_goals"]]
    o += ["", "## Deliverables"] + ["- " + s for s in i["deliverables"]]
    o += ["", "## Dependencies"]
    if i["kind"] == "epic":
        kids = [t for t in tasks_of(m) if t["parent"] == i["key"]]
        up = sorted({by[d]["parent"] for t in kids for d in t["depends_on"]} - {i["key"]})
        o.append("Epic自体はブロッカーとして登録しない．依存はSub-issue間で管理する（docs/dependency-graph.md）．")
        o.append("- 配下のSub-issueが依存するEpic: " + ("，".join(ref(e, by, reg) for e in up) if up else "なし"))
        o += ["", "### Sub-issues（ネイティブSub-issueとして登録．以下は参照用）"]
        o += ["- %s （%s, %s）" % (ref(t["key"], by, reg), t["milestone"], t["priority"]) for t in kids]
    else:
        if i["depends_on"]:
            o += ["- Blocked by " + ref(d, by, reg) for d in i["depends_on"]]
        else:
            o.append("- 先行Issueなし（着手可能）")
        o += ["- 外部依存: " + e for e in i.get("external_deps", [])]
        if i.get("human_action"):
            o.append("- 人間が行うこと（`needs:human`）: " + i["human_action"])
    o += ["", "## Acceptance Criteria"] + ["- [ ] " + s for s in i["acceptance"]]
    o += ["", "## Verification Plan"] + ["- " + s for s in i["verification"]]
    if i["kind"] == "task":
        o.append("- 実装担当と別のレビュー担当がAcceptance Criteriaを1項目ずつ判定し，実行コマンド・結果・証拠パスをPRに記録する（未実行を成功としない）")
    o += ["", "## Risks and Assumptions"] + ["- " + s for s in i["risks"]]
    o += ["", "## References", "- " + spec_refs(i, reqs, m["spec"])] + ["- " + s for s in i["references"]]
    return "\n".join(o).strip() + "\n"


# --------------------------------------------------------------------------- docs
def gen_docs(m, r, reg):
    by = {x["key"]: x for x in m["issues"]}
    idx = ms_index(m)
    epics = [i for i in m["issues"] if i["kind"] == "epic"]
    tasks = tasks_of(m)
    repo = m["repository"]

    def link(k):
        n = reg["issues"].get(k, {}).get("number")
        return "[#%d](https://github.com/%s/issues/%d)" % (n, repo, n) if n else "未登録"

    hdr = "<!-- GENERATED by scripts/planning/plan.py docs — do not edit by hand. Source: docs/planning/issue-manifest.json -->\n\n"
    out = {}

    # ---- roadmap
    o = [hdr + "# KataDrive 研究開発ロードマップ", "",
         "状態: 計画（未実装・未認証）．期間は見積もらず，順序とゲートで管理する．各Milestoneの完了は，そのMilestoneに属するSub-issueが全てcloseし，完了条件を満たしたことを独立レビューで確認した時点とする．", "",
         "| Milestone | 仕様書のPhase | 概要 | Epic | Sub-issue数 |", "|---|---|---|---|---|"]
    for ms in m["milestones"]:
        es = [e["key"] for e in epics if e["milestone"] == ms["key"]]
        n = len([t for t in tasks if t["milestone"] == ms["key"]])
        o.append("| %s | %s | %s | %s | %d |" % (ms["title"], ms["phase"], ms["summary"], " ".join(es) or "—", n))
    o += ["", "EpicのMilestoneは配下Sub-issueの最も遅いMilestoneである．Sub-issueは親Epicより早いMilestoneに属し得る（例: E25機能安全のSub-issueはM1から始まる）．", ""]
    for ms in m["milestones"]:
        o += ["## " + ms["title"], "", ms["summary"], "", "**開始条件**"] + ["- " + s for s in ms["entry"]]
        o += ["", "**完了条件**"] + ["- " + s for s in ms["exit"]]
        o += ["", "**成果物**"] + ["- " + s for s in ms["deliverables"]]
        o += ["", "**依存するMilestone**: " + ("，".join(ms["depends_on"]) or "なし"), "", "**このMilestoneに属するSub-issue**", "",
              "| Issue | Key | タイトル | 優先度 | 外部ゲート |", "|---|---|---|---|---|"]
        for t in sorted([t for t in tasks if t["milestone"] == ms["key"]], key=lambda t: t["key"]):
            g = " ".join(l for l in t["labels"])
            o.append("| %s | `%s` | %s | %s | %s |" % (link(t["key"]), t["key"], t["title"], t["priority"], g or "—"))
        o.append("")
    o += ["## 仕様書v0.2のロードマップからの変更点と理由", ""] + ["- " + s for s in m["roadmap_changes"]]
    o += ["", "## 仕様書§15.2のEpic候補との対応", "", "| 仕様書 | 本計画 | 備考 |", "|---|---|---|"]
    o += ["| %s | %s | %s |" % (x["spec"], x["plan"], x["note"]) for x in m["spec_epic_map"]]
    out["roadmap.md"] = "\n".join(o) + "\n"

    # ---- requirements
    cover = defaultdict(list)
    for t in tasks:
        for q in t["requirement_ids"]:
            cover[q].append(t["key"])
    kinds = [("technical", "技術要件（仕様書§4）"), ("usecase", "ユースケース要求（仕様書§5）"), ("hypothesis", "研究仮説（仕様書§1）"),
             ("nongoal", "非目標（仕様書§1．本計画がIDを付与）"), ("adoption-gate", "採用ゲート（仕様書§2．本計画がIDを付与）"),
             ("derived", "派生要求（仕様書にIDのない規範的記述に本計画がIDを付与）")]
    o = [hdr + "# KataDrive 要求一覧とIssue対応", "",
         "正本: `docs/planning/requirements.json`（要求）と `docs/planning/issue-manifest.json`（Issue）．",
         "仕様書v0.2が明示するIDは35件の技術要件，6件のLGT要求，H1〜H8である．非目標・採用ゲート・安全/実験/運営に関する規範的記述にはIDがないため，本計画が派生ID（NG/AG/RES/ABS/AUT/SAF/SEC/EXP/MVP/GOV/PLN/PRC）を付与した．正式採番の可否はE00-03で判断する．",
         "仕様書に対する批判的レビューは `docs/reviews/spec-v0.2-critical-review.md` を参照．", "",
         "カバレッジ: %d / %d 要求が1件以上のSub-issueに対応（未対応 0 件は `plan.py validate` が保証）．" % (len([q for q in r["requirements"] if cover[q["id"]]]), len(r["requirements"])), ""]
    for kind, title in kinds:
        o += ["## " + title, "", "| ID | 優先度 | 仕様書 | 要求 | 対応Sub-issue |", "|---|---|---|---|---|"]
        for q in r["requirements"]:
            if q["kind"] != kind:
                continue
            ks = sorted(cover[q["id"]])
            o.append("| `%s` | %s | %s | %s | %s |" % (q["id"], q["priority"], q["spec_section"], q["text"],
                                                   " ".join("`%s`%s" % (k, ("(" + link(k) + ")")) for k in ks)))
        o.append("")
    o += ["## 研究仮説と評価Issueの対応", "", "| 仮説 | 評価Issue（type: benchmark / review） |", "|---|---|"]
    for q in r["requirements"]:
        if q["kind"] == "hypothesis":
            ks = [k for k in sorted(cover[q["id"]]) if by[k]["type"] in EVAL_TYPES]
            o.append("| `%s` %s | %s |" % (q["id"], q["text"], " ".join("`%s`(%s)" % (k, link(k)) for k in ks)))
    out["requirements.md"] = "\n".join(o) + "\n"

    # ---- issue map
    o = [hdr + "# KataDrive Issueマップ", "",
         "Parent Issue（Epic）%d件，Sub-issue %d件．親子関係はGitHubのネイティブSub-issue，依存関係はネイティブのIssue dependencies（blocked by）として登録している．登録結果は `docs/planning/github-registration.json`．" % (len(epics), len(tasks)), "",
         "## 領域とEpicの対応", "", "| 領域 | Epic |", "|---|---|"]
    for a in m["area_coverage"]:
        o.append("| %s | %s |" % (a["area"], "，".join("`%s` %s (%s)" % (e, by[e]["title"], link(e)) for e in a["epics"])))
    o += ["", "`E00` 計画基盤・プロジェクト運営 (%s) は全領域に共通する基盤である．" % link("E00"), ""]
    for e in epics:
        kids = sorted([t for t in tasks if t["parent"] == e["key"]], key=lambda t: t["key"])
        o += ["## `%s` %s — %s" % (e["key"], e["title"], link(e["key"])), "",
              "Milestone %s · %s · 要求: %s" % (e["milestone"], e["priority"], " ".join("`%s`" % q for q in e["requirement_ids"])), "",
              e["objective"], "", "| Issue | Key | タイトル | MS | 優先度 | 種別 | 要求ID | Blocked by |", "|---|---|---|---|---|---|---|---|"]
        for t in kids:
            o.append("| %s | `%s` | %s | %s | %s | %s | %s | %s |" % (
                link(t["key"]), t["key"], t["title"], t["milestone"], t["priority"], t["type"],
                " ".join(t["requirement_ids"]), " ".join("`%s`" % d for d in t["depends_on"]) or "—"))
        o.append("")
    out["issue-map.md"] = "\n".join(o) + "\n"

    # ---- dependency graph
    lv = levels(m)
    cp = critical_path(m)
    order, _ = topo_order(m)
    edges = sum(len(t["depends_on"]) for t in tasks)
    o = [hdr + "# KataDrive 依存関係グラフ", "",
         "依存関係はSub-issue（葉）同士の間にのみ定義し，Epicはブロッカーにしない．Sub-issue %d件，依存辺 %d本．" % (len(tasks), edges),
         "循環がないことは `python3 scripts/planning/plan.py validate`（Kahnのアルゴリズムによる位相整列）で検査している．同コマンドは，後のMilestoneのIssueへの逆依存がないこと，仕様書§15.3が要求するEpic間依存が葉の依存で実現されていることも検査する．", "",
         "## Epic間の依存（葉の依存から導出）", "", "```mermaid", "flowchart LR"]
    for ms in m["milestones"]:
        o.append("  subgraph %s" % ms["key"])
        o += ["    %s[\"%s %s\"]" % (e["key"], e["key"], e["title"].split("（")[0]) for e in epics if e["milestone"] == ms["key"]]
        o.append("  end")
    ee = sorted({(by[d]["parent"], t["parent"]) for t in tasks for d in t["depends_on"] if by[d]["parent"] != t["parent"]})
    o += ["  %s --> %s" % e for e in ee]
    o += ["```", "", "## クリティカルパス", "",
          "工数見積もりを置いていないため，依存の連鎖が最も長い経路（%d段）をクリティカルパスとする．工数見積もりが得られた時点で重み付きに置き換える．" % len(cp), ""]
    o += ["%d. %s `%s` %s （%s）" % (n + 1, link(k), k, by[k]["title"], by[k]["milestone"]) for n, k in enumerate(cp)]
    o += ["", "このうち `needs:human` または `gate:external` を持つIssueは，人間の判断や外部資源の待ちが発生し得る: " +
          ("，".join("`%s`" % k for k in cp if by[k]["labels"]) or "なし") + "．", "",
          "## 最初に着手できるIssue（先行Issueなし）", "", "| Issue | Key | タイトル | MS | 優先度 | 直接ブロックする件数 |", "|---|---|---|---|---|---|"]
    blocks = defaultdict(list)
    for t in tasks:
        for d in t["depends_on"]:
            blocks[d].append(t["key"])
    for k in sorted([k for k in order if lv[k] == 0], key=lambda k: (by[k]["priority"], -len(blocks[k]), k)):
        o.append("| %s | `%s` | %s | %s | %s | %d |" % (link(k), k, by[k]["title"], by[k]["milestone"], by[k]["priority"], len(blocks[k])))
    o += ["", "## 並列実行できる作業（依存の深さ別）", "",
          "同じ波に属するIssueは互いに依存しないため，別々のエージェント・開発者が並行して進められる．波Nは波N-1までの完了を必要とするIssueを含む（全てではない．個々の着手条件は各IssueのBlocked byを参照）．", "",
          "| 波 | 件数 | Issue |", "|---|---|---|"]
    for n in range(max(lv.values()) + 1):
        ks = sorted([k for k in lv if lv[k] == n])
        o.append("| %d | %d | %s |" % (n, len(ks), " ".join("`%s`" % k for k in ks)))
    o += ["", "## 調査結果に依存する実装", "", "次の実装・設計Issueは，type:research のIssueを直接の前提とする．調査結果によって範囲が変わり得る．", "",
          "| Issue | Key | タイトル | 前提となる調査 |", "|---|---|---|---|"]
    for t in sorted(tasks, key=lambda t: t["key"]):
        rs = [d for d in t["depends_on"] if by[d]["type"] == "research"]
        if rs and t["type"] != "research":
            o.append("| %s | `%s` | %s | %s |" % (link(t["key"]), t["key"], t["title"], " ".join("`%s`" % d for d in rs)))
    o += ["", "## 外部ツール・ライセンス・人間に依存する作業", "", "| Issue | Key | タイトル | MS | ラベル | 外部依存 |", "|---|---|---|---|---|---|"]
    for t in sorted(tasks, key=lambda t: t["key"]):
        if t["labels"]:
            o.append("| %s | `%s` | %s | %s | %s | %s |" % (link(t["key"]), t["key"], t["title"], t["milestone"], " ".join(t["labels"]), "；".join(t.get("external_deps", [])) or "—"))
    o += ["", "## Milestoneの完了を妨げ得るブロッカー", "",
          "各Milestoneについて，(a) 外部資源に依存するIssue（`gate:external`），(b) 他のIssueを最も多く直接ブロックするIssue上位3件を示す．", "",
          "| Milestone | 外部ゲート | 最も多くをブロックするIssue |", "|---|---|---|"]
    for ms in m["milestones"]:
        ts = [t for t in tasks if t["milestone"] == ms["key"]]
        g = [t["key"] for t in ts if "gate:external" in t["labels"]]
        top = sorted(ts, key=lambda t: (-len(blocks[t["key"]]), t["key"]))[:3]
        o.append("| %s | %s | %s |" % (ms["key"], " ".join("`%s`" % k for k in g) or "—",
                                       " ".join("`%s`(%d)" % (t["key"], len(blocks[t["key"]])) for t in top if blocks[t["key"]])))
    o += ["", "`gate:external` のIssueが解消できない場合，当該Issueは理由と入手条件を記録してBLOCKEDとし，Milestoneの完了判定では「未実証」として扱う（仕様書§6，§9）．ホスト側の価値検証（M2〜M3）はこれらに依存しない．", "",
          "## 全依存辺", "", "| Issue | Blocked by |", "|---|---|"]
    for t in sorted(tasks, key=lambda t: t["key"]):
        if t["depends_on"]:
            o.append("| `%s` | %s |" % (t["key"], " ".join("`%s`" % d for d in t["depends_on"])))
    out["dependency-graph.md"] = "\n".join(o) + "\n"
    return out


# --------------------------------------------------------------------------- GitHub
def operational(m, it):
    """Labels added during execution (e.g. ci:unverified). They are not part of the plan:
    verify ignores them and sync keeps them."""
    allowed = set(m.get("operational_labels", []))
    return {l["name"] for l in it["labels"]["nodes"] if l["name"] in allowed}


def gh(args, data=None, ok_fail=False):
    for attempt in range(8):
        p = subprocess.run(["gh"] + args, input=(json.dumps(data) if data is not None else None), capture_output=True, text=True)
        if p.returncode == 0:
            return p.stdout
        msg = p.stderr + p.stdout
        if re.search(r"rate limit|abuse|HTTP 429|HTTP 502|HTTP 503|timeout", msg, re.I):
            wait = 60 * (attempt + 1)
            print("  rate-limited/transient; sleeping %ds" % wait, flush=True)
            time.sleep(wait)
            continue
        if ok_fail:
            return None
        raise RuntimeError("gh %s failed: %s" % (" ".join(args), msg.strip()))
    raise RuntimeError("gh %s: retries exhausted" % " ".join(args))


def api(method, path, data=None, ok_fail=False):
    args = ["api", "-X", method, path]
    if data is not None:
        args += ["--input", "-"]
    out = gh(args, data, ok_fail)
    return json.loads(out) if out and out.strip() else None


QUERY = """query($owner:String!,$name:String!,$cursor:String){repository(owner:$owner,name:$name){
 issues(first:50,after:$cursor,states:[OPEN,CLOSED]){pageInfo{hasNextPage endCursor}
 nodes{number title body databaseId id url state milestone{title} labels(first:40){nodes{name}}
 parent{number} blockedBy(first:100){nodes{number}}}}}}"""


def fetch_issues(repo):
    owner, name = repo.split("/")
    res, cursor = [], None
    while True:
        args = ["api", "graphql", "-f", "query=" + QUERY, "-f", "owner=" + owner, "-f", "name=" + name]
        if cursor:
            args += ["-f", "cursor=" + cursor]
        d = json.loads(gh(args))["data"]["repository"]["issues"]
        res += d["nodes"]
        if not d["pageInfo"]["hasNextPage"]:
            return res
        cursor = d["pageInfo"]["endCursor"]


def key_of(issue):
    mk = re.search(r"<!-- katadrive-key: (E\d\d(?:-\d\d)?) -->", issue.get("body") or "")
    if mk:
        return mk.group(1)
    mt = re.match(r"\[(E\d\d(?:-\d\d)?)\]", issue.get("title") or "")
    return mt.group(1) if mt else None


def norm(s):
    return (s or "").replace("\r\n", "\n").strip()


def save_reg(reg):
    json.dump(reg, open(REGISTRATION, "w", encoding="utf-8"), ensure_ascii=False, indent=1, sort_keys=True)
    open(REGISTRATION, "a").write("\n")


def sync(m, r, reg):
    repo = m["repository"]
    by = {x["key"]: x for x in m["issues"]}
    print("labels…", flush=True)
    for l in m["labels"]:
        gh(["label", "create", l["name"], "-R", repo, "--color", l["color"], "--description", l["description"], "--force"])
    print("milestones…", flush=True)
    existing = {x["title"]: x for x in api("GET", "repos/%s/milestones?state=all&per_page=100" % repo)}
    msnum = {}
    for ms in m["milestones"]:
        desc = "%s\n\n完了条件:\n%s\n\n詳細: docs/roadmap.md" % (ms["summary"], "\n".join("- " + s for s in ms["exit"]))
        if ms["title"] in existing:
            x = existing[ms["title"]]
            if norm(x.get("description")) != norm(desc):
                api("PATCH", "repos/%s/milestones/%d" % (repo, x["number"]), {"description": desc})
        else:
            x = api("POST", "repos/%s/milestones" % repo, {"title": ms["title"], "description": desc})
        msnum[ms["key"]] = x["number"]
    reg.setdefault("issues", {})
    reg["repository"] = repo
    reg["milestones"] = {k: {"number": n, "url": "https://github.com/%s/milestone/%d" % (repo, n)} for k, n in msnum.items()}

    def remote_map():
        rm = {}
        for it in fetch_issues(repo):
            k = key_of(it)
            if k:
                if k in rm:
                    raise RuntimeError("duplicate GitHub issues for key %s: #%d and #%d" % (k, rm[k]["number"], it["number"]))
                rm[k] = it
        return rm

    remote = remote_map()
    for k, it in remote.items():
        reg["issues"][k] = {"number": it["number"], "id": it["databaseId"], "node_id": it["id"], "url": it["url"]}
    order, _ = topo_order(m)
    create_order = [i["key"] for i in m["issues"] if i["kind"] == "epic"] + order
    print("issues… (%d existing, %d to create)" % (len(remote), len([k for k in create_order if k not in remote])), flush=True)
    for k in create_order:
        if k in remote:
            continue
        i = by[k]
        x = api("POST", "repos/%s/issues" % repo, {"title": issue_title(i), "body": render_body(i, m, r, reg),
                                                  "labels": issue_labels(i), "milestone": msnum[i["milestone"]]})
        reg["issues"][k] = {"number": x["number"], "id": x["id"], "node_id": x["node_id"], "url": x["html_url"]}
        save_reg(reg)
        print("  created #%d %s" % (x["number"], k), flush=True)
        time.sleep(1.2)
    remote = remote_map()
    print("bodies/labels/milestones…", flush=True)
    for i in m["issues"]:
        it = remote[i["key"]]
        patch = {}
        if norm(it["body"]) != norm(render_body(i, m, r, reg)):
            patch["body"] = render_body(i, m, r, reg)
        if it["title"] != issue_title(i):
            patch["title"] = issue_title(i)
        ops = operational(m, it)
        if sorted(l["name"] for l in it["labels"]["nodes"] if l["name"] not in ops) != sorted(issue_labels(i)):
            patch["labels"] = issue_labels(i) + sorted(ops)
        want_ms = next(x["title"] for x in m["milestones"] if x["key"] == i["milestone"])
        if (it["milestone"] or {}).get("title") != want_ms:
            patch["milestone"] = msnum[i["milestone"]]
        if patch:
            api("PATCH", "repos/%s/issues/%d" % (repo, it["number"]), patch)
            print("  updated #%d %s (%s)" % (it["number"], i["key"], ",".join(patch)), flush=True)
            time.sleep(0.8)
    print("sub-issues…", flush=True)
    num = {k: v["number"] for k, v in reg["issues"].items()}
    for t in tasks_of(m):
        it = remote[t["key"]]
        if (it["parent"] or {}).get("number") == num[t["parent"]]:
            continue
        api("POST", "repos/%s/issues/%d/sub_issues" % (repo, num[t["parent"]]), {"sub_issue_id": reg["issues"][t["key"]]["id"]})
        time.sleep(0.7)
    print("dependencies…", flush=True)
    rnum = {v: k for k, v in num.items()}
    for t in tasks_of(m):
        have = {x["number"] for x in remote[t["key"]]["blockedBy"]["nodes"]}
        for d in t["depends_on"]:
            if num[d] in have:
                continue
            api("POST", "repos/%s/issues/%d/dependencies/blocked_by" % (repo, num[t["key"]]), {"issue_id": reg["issues"][d]["id"]})
            time.sleep(0.7)
        for n in sorted(have - {num[d] for d in t["depends_on"]}):
            if n in rnum:  # only edges between managed issues are removed
                api("DELETE", "repos/%s/issues/%d/dependencies/blocked_by/%d" % (repo, num[t["key"]], reg["issues"][rnum[n]]["id"]))
                print("  removed dependency %s -> %s" % (t["key"], rnum[n]), flush=True)
                time.sleep(0.7)
    save_reg(reg)
    print("sync done", flush=True)


def verify(m, r, reg):
    repo = m["repository"]
    by = {x["key"]: x for x in m["issues"]}
    errs = []
    remote = {}
    unmanaged = []
    for it in fetch_issues(repo):
        k = key_of(it)
        if k and k in remote:
            errs.append("duplicate GitHub issues for %s" % k)
        elif k:
            remote[k] = it
        else:
            unmanaged.append(it["number"])
    msr = {x["title"]: x for x in api("GET", "repos/%s/milestones?state=all&per_page=100" % repo)}
    for ms in m["milestones"]:
        if ms["title"] not in msr:
            errs.append("milestone missing: %s" % ms["title"])
    lr = {x["name"] for x in json.loads(gh(["label", "list", "-R", repo, "--limit", "200", "--json", "name"]))}
    for l in m["labels"]:
        if l["name"] not in lr:
            errs.append("label missing: %s" % l["name"])
    num = {}
    for k in by:
        if k not in remote:
            errs.append("issue missing on GitHub: %s" % k)
        else:
            num[k] = remote[k]["number"]
    rnum = {v: k for k, v in num.items()}
    nsub = ndep = 0
    for k, it in remote.items():
        if k not in by:
            errs.append("GitHub issue #%d has key %s not in manifest" % (it["number"], k))
            continue
        i = by[k]
        if reg["issues"].get(k, {}).get("number") != it["number"]:
            errs.append("%s: registration file number mismatch" % k)
        if it["title"] != issue_title(i):
            errs.append("%s: title differs" % k)
        if norm(it["body"]) != norm(render_body(i, m, r, reg)):
            errs.append("%s: body differs from manifest rendering" % k)
        want_ms = next(x["title"] for x in m["milestones"] if x["key"] == i["milestone"])
        if (it["milestone"] or {}).get("title") != want_ms:
            errs.append("%s: milestone differs" % k)
        if sorted(l["name"] for l in it["labels"]["nodes"] if l["name"] not in operational(m, it)) != sorted(issue_labels(i)):
            errs.append("%s: labels differ" % k)
        parent = (it["parent"] or {}).get("number")
        if i["kind"] == "task":
            if parent != num.get(i["parent"]):
                errs.append("%s: native parent is %s, expected #%s" % (k, parent, num.get(i["parent"])))
            else:
                nsub += 1
        elif parent:
            errs.append("%s: epic unexpectedly has a parent" % k)
        have = {rnum.get(x["number"], "#%d" % x["number"]) for x in it["blockedBy"]["nodes"]}
        want = set(i["depends_on"])
        if have != want:
            errs.append("%s: blocked_by differs (missing %s, extra %s)" % (k, sorted(want - have), sorted(have - want)))
        else:
            ndep += len(want)
        for sec in ["## Background", "## Objective", "## Requirement IDs", "## Scope", "## Non-goals", "## Deliverables",
                    "## Dependencies", "## Acceptance Criteria", "## Verification Plan", "## Risks and Assumptions", "## References"]:
            if sec not in (it["body"] or ""):
                errs.append("%s: body lacks section %s" % (k, sec))
    print("GitHub: %d managed issues (%d epics, %d sub-issues), %d native parent links OK, %d native dependency edges OK, %d milestones, %d unmanaged issues %s"
          % (len(remote), len([k for k in remote if by.get(k, {}).get("kind") == "epic"]),
             len([k for k in remote if by.get(k, {}).get("kind") == "task"]), nsub, ndep,
             len([ms for ms in m["milestones"] if ms["title"] in msr]), len(unmanaged), unmanaged or ""))
    return errs


def main():
    cmd = sys.argv[1] if len(sys.argv) > 1 else "validate"
    m, r, reg = load()
    errs = validate(m, r)
    if errs:
        print("\n".join("ERROR: " + e for e in errs))
        sys.exit(1)
    tasks = tasks_of(m)
    if cmd == "validate":
        print("OK: %d epics, %d sub-issues, %d dependency edges, %d requirements all covered, no cycles, critical path %d"
              % (len(m["issues"]) - len(tasks), len(tasks), sum(len(t["depends_on"]) for t in tasks), len(r["requirements"]), len(critical_path(m))))
    elif cmd == "docs":
        stale = []
        for name, text in gen_docs(m, r, reg).items():
            p = os.path.join(ROOT, "docs", name)
            cur = open(p, encoding="utf-8").read() if os.path.exists(p) else None
            if cur != text:
                stale.append(name)
                if "--check" not in sys.argv:
                    open(p, "w", encoding="utf-8").write(text)
        if "--check" in sys.argv and stale:
            print("STALE: " + ", ".join(stale))
            sys.exit(1)
        print("docs %s: %s" % ("checked" if "--check" in sys.argv else "written", ", ".join(stale) or "up to date"))
    elif cmd == "sync":
        sync(m, r, reg)
    elif cmd == "verify":
        errs = verify(m, r, reg)
        if errs:
            print("\n".join("MISMATCH: " + e for e in errs))
            sys.exit(1)
        print("VERIFIED: GitHub state matches the manifest")
    else:
        print(__doc__)
        sys.exit(2)


if __name__ == "__main__":
    main()
