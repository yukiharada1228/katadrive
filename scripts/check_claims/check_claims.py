#!/usr/bin/env python3
"""KataDrive 主張ガイドラインの語句検査．

docs/claims-guideline.md が定める禁止表現・条件つき表現を，公開文書（README・docs・
リリースノート・Issue本文）から語句（正規表現）で検出する．文脈の理解はしない．
否定・禁止の文脈と例外マーカーだけを考慮し，残りはレビューで判断する．

使い方:
  check_claims.py                     既定の対象（README・CHANGELOG・docs/**/*.md 等）を検査
  check_claims.py PATH...             指定したファイル・ディレクトリを検査
  check_claims.py - --label NAME      標準入力（Issue本文やリリースノート）を検査
  check_claims.py --gh-issues OWNER/REPO   gh CLI で全Issueのタイトルと本文を取得して検査
  check_claims.py --list-rules        ルール一覧を表示

終了コード: 0 = 違反なし，1 = 違反あり，2 = 設定・マーカー・引数の誤り．
Python 3.9以降，標準ライブラリのみ．
"""
import argparse
import fnmatch
import json
import os
import re
import subprocess
import sys
from dataclasses import dataclass, field
from typing import Dict, List, Optional, Sequence, Tuple

HERE = os.path.dirname(os.path.abspath(__file__))
DEFAULT_RULES = os.path.join(HERE, "rules.json")
DEFAULT_EXCEPTIONS = os.path.join(HERE, "exceptions.json")
REPO_ROOT = os.path.abspath(os.path.join(HERE, os.pardir, os.pardir))

# 既定の検査対象（リポジトリルートからの相対glob）．
DEFAULT_INCLUDE = [
    "README*",
    "CHANGELOG*",
    "RELEASE*",
    "CONTRIBUTING*",
    "SECURITY*",
    "docs/**/*.md",
    "release-notes/**/*.md",
    ".github/ISSUE_TEMPLATE/**",
    ".github/PULL_REQUEST_TEMPLATE*",
    ".github/pull_request_template*",
]
# 検査器自身の負例・正例は対象外（tests 側で別に検査する）．
DEFAULT_EXCLUDE = [
    "scripts/check_claims/tests/**",
]
TEXT_SUFFIXES = (".md", ".markdown", ".txt", ".rst", ".yml", ".yaml", "")

ALLOW_LINE = re.compile(r"<!--\s*claims-allow:\s*(?P<ids>[A-Z0-9,\s-]+?)\s+(?:理由|reason)\s*[:：]\s*(?P<reason>[^>]*?)\s*-->")
ALLOW_LINE_LOOSE = re.compile(r"<!--\s*claims-allow:")
ALLOW_BEGIN = re.compile(r"<!--\s*claims-allow-begin\s*[:：]\s*(?P<reason>[^>]*?)\s*-->")
ALLOW_BEGIN_LOOSE = re.compile(r"<!--\s*claims-allow-begin")
ALLOW_END = re.compile(r"<!--\s*claims-allow-end\s*-->")
MARKER_ANY = re.compile(r"<!--\s*claims-allow[^>]*-->")
INLINE_CODE = re.compile(r"`[^`]*`")
FENCE = re.compile(r"^\s{0,3}(```|~~~)")
HEADING = re.compile(r"^\s{0,3}(#{1,6})\s+(.*)$")
SENTENCE_END = re.compile(r"[。．！？!?]|\.(?=\s|$)")


@dataclass
class Rule:
    id: str
    category: str
    kind: str
    pattern: "re.Pattern[str]"
    message: str
    suggestion: str
    condition: Optional["re.Pattern[str]"] = None


@dataclass
class Finding:
    source: str
    line: int
    col: int
    rule: Rule
    text: str
    sentence: str
    exempt: Optional[str] = None  # None = 違反．文字列 = 免除の理由


@dataclass
class Config:
    rules: List[Rule]
    # 同じ文のどこにあっても否定・禁止の文脈とみなす語（「非目標」「NG例」，表の「| 禁止 |」，英語の not 等）
    negation: "re.Pattern[str]"
    # 同じ文の一致箇所より後にあるときだけ否定・禁止の文脈とみなす語（「しない」「せず」「誤り」「未達」等）
    negation_after: Optional["re.Pattern[str]"] = None
    # 見出しがこれに一致する節（Non-goals 等）の中は否定・禁止の文脈とみなす
    negation_heading: Optional["re.Pattern[str]"] = None
    categories: Dict[str, str] = field(default_factory=dict)
    # 文書を編集できない場合（生成文書・仕様書の正本など）の例外: {path, rule, contains, reason}
    exceptions: List[Dict[str, str]] = field(default_factory=list)


class ConfigError(Exception):
    pass


def load_exceptions(path: Optional[str]) -> List[Dict[str, str]]:
    if not path or not os.path.exists(path):
        return []
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
    out = []
    for i, e in enumerate(data.get("exceptions", [])):
        for k in ("path", "rule", "contains", "reason"):
            if not str(e.get(k, "")).strip():
                raise ConfigError(f"exceptions[{i}]: {k} が空")
        out.append(dict(e))
    return out


def load_config(path: str = DEFAULT_RULES, exceptions: Optional[str] = None) -> Config:
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
    categories = data.get("categories", {})
    rules: List[Rule] = []
    seen = set()
    for r in data["rules"]:
        if r["id"] in seen:
            raise ConfigError(f"duplicate rule id {r['id']}")
        seen.add(r["id"])
        if r["category"] not in categories:
            raise ConfigError(f"{r['id']}: unknown category {r['category']}")
        if r["kind"] not in ("forbid", "conditional"):
            raise ConfigError(f"{r['id']}: unknown kind {r['kind']}")
        if r["kind"] == "conditional" and not r.get("condition"):
            raise ConfigError(f"{r['id']}: conditional rule needs condition")
        rules.append(Rule(
            id=r["id"], category=r["category"], kind=r["kind"],
            pattern=re.compile(r["pattern"], re.IGNORECASE),
            message=r["message"], suggestion=r["suggestion"],
            condition=re.compile(r["condition"], re.IGNORECASE) if r.get("condition") else None,
        ))
    negation = re.compile("|".join(f"(?:{c})" for c in data["negation_cues"]), re.IGNORECASE)
    after = data.get("negation_cues_after", [])
    negation_after = re.compile("|".join(f"(?:{c})" for c in after), re.IGNORECASE) if after else None
    heads = data.get("negation_headings", [])
    negation_heading = re.compile("|".join(f"(?:{h})" for h in heads), re.IGNORECASE) if heads else None
    exc = load_exceptions(exceptions)
    for i, e in enumerate(exc):
        if e["rule"] not in seen:
            raise ConfigError(f"exceptions[{i}]: 未知の規則ID {e['rule']}")
    return Config(rules=rules, negation=negation, negation_after=negation_after,
                  negation_heading=negation_heading,
                  categories=categories, exceptions=exc)


def sentence_bounds(line: str, start: int, end: int) -> Tuple[int, int]:
    """行の中で [start, end) を含む文の範囲を返す（句点・終止符で区切る）．"""
    s = 0
    for m in SENTENCE_END.finditer(line, 0, start):
        s = m.end()
    m = SENTENCE_END.search(line, end)
    e = m.end() if m else len(line)
    return s, e


def check_text(text: str, source: str, cfg: Config) -> Tuple[List[Finding], List[str]]:
    """テキストを検査し，(検出結果, マーカーの誤り) を返す．"""
    findings: List[Finding] = []
    errors: List[str] = []
    lines = text.splitlines()
    block_reason: Optional[str] = None
    block_start = 0
    pending: Optional[Tuple[set, str, int]] = None  # 次の非空行に適用する行マーカー
    neg_section: Optional[Tuple[int, str]] = None  # (見出しレベル, 見出し) — 否定・禁止の節の中
    in_fence = False

    for no, raw in enumerate(lines, start=1):
        line_allow: Optional[Tuple[set, str]] = None
        # インラインコード中のマーカー（書式の説明）は無視する．長さは保つ．
        mk = INLINE_CODE.sub(lambda mm: " " * len(mm.group(0)), raw)
        if ALLOW_BEGIN_LOOSE.search(mk):
            m = ALLOW_BEGIN.search(mk)
            if not m or not m.group("reason").strip():
                errors.append(f"{source}:{no}: claims-allow-begin には理由が必要（<!-- claims-allow-begin: 理由 -->）")
            elif block_reason is not None:
                errors.append(f"{source}:{no}: claims-allow-begin が入れ子になっている（{block_start}行目のブロックが未終了）")
            else:
                block_reason, block_start = m.group("reason").strip(), no
        if ALLOW_END.search(mk):
            if block_reason is None:
                errors.append(f"{source}:{no}: 対応する claims-allow-begin のない claims-allow-end")
            block_reason = None
            continue
        if ALLOW_LINE_LOOSE.search(mk):
            m = ALLOW_LINE.search(mk)
            ids = set(x.strip() for x in m.group("ids").split(",") if x.strip()) if m else set()
            if not m or not m.group("reason").strip() or not ids:
                errors.append(f"{source}:{no}: claims-allow には規則IDと理由が必要（<!-- claims-allow: CLM-XXX-01 理由: ... -->）")
            else:
                known = {r.id for r in cfg.rules}
                unknown = ids - known
                if unknown:
                    errors.append(f"{source}:{no}: claims-allow に未知の規則ID {sorted(unknown)}")
                body_without_marker = MARKER_ANY.sub("", mk).strip()
                if body_without_marker:
                    line_allow = (ids, m.group("reason").strip())
                else:
                    pending = (ids, m.group("reason").strip(), no)
                    continue
        elif pending is not None and raw.strip():
            line_allow = (pending[0], pending[1])
            pending = None

        if FENCE.match(raw):
            in_fence = not in_fence
        hm = None if in_fence else HEADING.match(raw)
        if hm:
            level = len(hm.group(1))
            if neg_section is not None and level <= neg_section[0]:
                neg_section = None
            if cfg.negation_heading is not None and cfg.negation_heading.search(hm.group(2)):
                neg_section = (level, hm.group(2).strip())

        scan = raw
        for mm in reversed(list(MARKER_ANY.finditer(mk))):
            scan = scan[:mm.start()] + " " * (mm.end() - mm.start()) + scan[mm.end():]
        for rule in cfg.rules:
            for m in rule.pattern.finditer(scan):
                s, e = sentence_bounds(scan, m.start(), m.end())
                sentence = scan[s:e].strip()
                exempt = None
                if block_reason is not None:
                    exempt = f"例外ブロック（{block_start}行目）: {block_reason}"
                elif line_allow is not None and rule.id in line_allow[0]:
                    exempt = f"例外マーカー: {line_allow[1]}"
                elif any(match_exception(x, source, rule.id, scan) for x in cfg.exceptions):
                    exc = next(x for x in cfg.exceptions if match_exception(x, source, rule.id, scan))
                    exc["_used"] = "1"
                    exempt = f"例外ファイル: {exc['reason']}"
                elif rule.kind == "conditional" and rule.condition.search(sentence):
                    exempt = "条件つき表現の条件を満たす"
                elif cfg.negation.search(sentence) or (
                        cfg.negation_after is not None and cfg.negation_after.search(scan, m.end(), e)):
                    exempt = "否定・禁止の文脈"
                elif neg_section is not None and not hm:
                    exempt = f"否定・禁止の節（見出し「{neg_section[1]}」）"
                findings.append(Finding(source, no, m.start() + 1, rule, m.group(0), sentence, exempt))

    if block_reason is not None:
        errors.append(f"{source}:{block_start}: claims-allow-begin が claims-allow-end で閉じられていない")
    if pending is not None:
        errors.append(f"{source}:{pending[2]}: claims-allow の後に検査対象の行がない")
    return findings, errors


def match_exception(e: Dict[str, str], source: str, rule_id: str, line: str) -> bool:
    return e["rule"] == rule_id and fnmatch.fnmatchcase(source, e["path"]) and e["contains"] in line


def iter_default_files(root: str) -> List[str]:
    out = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = [d for d in dirnames if d not in (".git", "node_modules", "target", ".claude")]
        for fn in filenames:
            rel = os.path.relpath(os.path.join(dirpath, fn), root).replace(os.sep, "/")
            if any(match_glob(rel, g) for g in DEFAULT_EXCLUDE):
                continue
            if any(match_glob(rel, g) for g in DEFAULT_INCLUDE):
                out.append(rel)
    return sorted(out)


def match_glob(rel: str, pattern: str) -> bool:
    if "**" in pattern:
        prefix, rest = pattern.split("**", 1)
        rest = rest.lstrip("/")
        if not rel.startswith(prefix):
            return False
        tail = rel[len(prefix):]
        parts = tail.split("/")
        return any(fnmatch.fnmatchcase("/".join(parts[i:]), rest or "*") for i in range(len(parts)))
    return fnmatch.fnmatchcase(rel, pattern)


def expand_paths(paths: Sequence[str]) -> List[str]:
    out: List[str] = []
    for p in paths:
        if os.path.isdir(p):
            for dirpath, dirnames, filenames in os.walk(p):
                dirnames[:] = [d for d in dirnames if d != ".git"]
                for fn in sorted(filenames):
                    if fn.endswith(TEXT_SUFFIXES[:-1]):
                        out.append(os.path.join(dirpath, fn))
        else:
            out.append(p)
    return sorted(out)


def fetch_gh_issues(repo: str) -> List[Tuple[str, str]]:
    cmd = ["gh", "issue", "list", "-R", repo, "--state", "all", "--limit", "1000",
           "--json", "number,title,body"]
    res = subprocess.run(cmd, check=True, capture_output=True, text=True)
    items = json.loads(res.stdout)
    return [(f"{repo}#{it['number']}", f"{it['title']}\n{it.get('body') or ''}") for it in items]


def format_finding(f: Finding, cfg: Config) -> str:
    cat = cfg.categories.get(f.rule.category, f.rule.category)
    return (f"{f.source}:{f.line}:{f.col}: {f.rule.id} [{cat}] 「{f.text}」: {f.rule.message}\n"
            f"    文: {f.sentence[:160]}\n"
            f"    推奨: {f.rule.suggestion}")


def main(argv: Optional[Sequence[str]] = None) -> int:
    ap = argparse.ArgumentParser(description="KataDrive 主張ガイドラインの語句検査")
    ap.add_argument("paths", nargs="*", help="検査するファイル・ディレクトリ．'-' で標準入力．省略時は既定の対象")
    ap.add_argument("--rules", default=DEFAULT_RULES, help="ルールファイル（既定: rules.json）")
    ap.add_argument("--root", default=REPO_ROOT, help="既定の対象を探すルート（既定: リポジトリルート）")
    ap.add_argument("--exceptions", default=DEFAULT_EXCEPTIONS,
                    help="編集できない文書の例外ファイル（既定: exceptions.json．'' で無効）")
    ap.add_argument("--label", default="<stdin>", help="標準入力を検査するときの表示名")
    ap.add_argument("--gh-issues", metavar="OWNER/REPO", help="gh CLI で全Issueのタイトルと本文を検査")
    ap.add_argument("--show-exempt", action="store_true", help="免除した検出（否定文・条件充足・例外）も表示")
    ap.add_argument("--summary-json", metavar="PATH", help="検査結果の要約をJSONで書き出す")
    ap.add_argument("--list-rules", action="store_true", help="ルール一覧を表示して終了")
    args = ap.parse_args(argv)

    try:
        cfg = load_config(args.rules, args.exceptions)
    except (OSError, ValueError, KeyError, ConfigError, re.error) as e:
        print(f"check_claims: ルールの読み込みに失敗: {e}", file=sys.stderr)
        return 2

    if args.list_rules:
        for r in cfg.rules:
            print(f"{r.id}\t{cfg.categories[r.category]}\t{r.kind}\t{r.message}")
        return 0

    sources: List[Tuple[str, str]] = []
    if args.gh_issues:
        try:
            sources.extend(fetch_gh_issues(args.gh_issues))
        except (OSError, subprocess.CalledProcessError) as e:
            print(f"check_claims: Issueの取得に失敗: {e}", file=sys.stderr)
            return 2
    paths = list(args.paths)
    if not paths and not args.gh_issues:
        paths = [os.path.join(args.root, p) for p in iter_default_files(args.root)]
    for p in [x for x in paths if x == "-"]:
        sources.append((args.label, sys.stdin.read()))
    for p in expand_paths([x for x in paths if x != "-"]):
        try:
            with open(p, encoding="utf-8") as f:
                rel = os.path.relpath(p, args.root) if os.path.isabs(p) else p
                sources.append((rel.replace(os.sep, "/"), f.read()))
        except (OSError, UnicodeDecodeError) as e:
            print(f"check_claims: {p} を読めない: {e}", file=sys.stderr)
            return 2

    violations: List[Finding] = []
    exempted: List[Finding] = []
    errors: List[str] = []
    for name, text in sources:
        fs, errs = check_text(text, name, cfg)
        errors.extend(errs)
        for f in fs:
            (exempted if f.exempt else violations).append(f)

    for f in violations:
        print(format_finding(f, cfg))
    if args.show_exempt:
        for f in exempted:
            print(f"{f.source}:{f.line}:{f.col}: 免除 {f.rule.id} 「{f.text}」 — {f.exempt}")
    for e in cfg.exceptions:
        if not e.get("_used") and any(fnmatch.fnmatchcase(n, e["path"]) for n, _ in sources):
            print(f"警告: 使われていない例外 {e['path']} {e['rule']} 「{e['contains']}」（削除を検討）", file=sys.stderr)
    for e in errors:
        print(f"マーカーの誤り: {e}", file=sys.stderr)

    print(f"check_claims: {len(sources)}件を検査．違反 {len(violations)}件，免除 {len(exempted)}件，"
          f"マーカーの誤り {len(errors)}件", file=sys.stderr)

    if args.summary_json:
        summary = {
            "checked": [n for n, _ in sources],
            "violations": [{"source": f.source, "line": f.line, "rule": f.rule.id, "text": f.text} for f in violations],
            "exempted": [{"source": f.source, "line": f.line, "rule": f.rule.id, "text": f.text, "reason": f.exempt}
                         for f in exempted],
            "marker_errors": errors,
        }
        with open(args.summary_json, "w", encoding="utf-8") as f:
            json.dump(summary, f, ensure_ascii=False, indent=2)
            f.write("\n")

    if errors:
        return 2
    return 1 if violations else 0


if __name__ == "__main__":
    sys.exit(main())
