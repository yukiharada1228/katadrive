#!/usr/bin/env python3
"""Summarise an agent session log for the effort record (Issue E05-04;
docs/evaluation/measurement-protocol.md §6.2, §6.4).

  python3 session_summary.py <session log .jsonl> [--until <ISO time>]

Prints the first and last timestamps, the token usage summed over unique
assistant messages (input, output, cache read, cache write), the number of
tool calls, and the timeline of tool calls (time, tool, description) used to
reconstruct the intervals by hand. The session log itself is not copied into
the repository (it contains absolute paths of the local machine).
"""

from __future__ import annotations

import json
import sys


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    until = sys.argv[3] if len(sys.argv) > 3 and sys.argv[2] == "--until" else None
    seen: set[str] = set()
    tokens = {"input_tokens": 0, "output_tokens": 0, "cache_read_input_tokens": 0,
              "cache_creation_input_tokens": 0}
    calls = 0
    first = last = None
    timeline = []
    with open(sys.argv[1], encoding="utf-8") as f:
        for line in f:
            d = json.loads(line)
            ts = d.get("timestamp")
            if ts is None or (until and ts > until):
                continue
            first = first or ts
            last = ts
            m = d.get("message") or {}
            if d.get("type") != "assistant" or not isinstance(m.get("content"), list):
                continue
            for c in m["content"]:
                if c.get("type") == "tool_use":
                    calls += 1
                    inp = c.get("input") or {}
                    desc = inp.get("description") or inp.get("file_path") or ""
                    desc = desc.split("/wf_a2cd1b56-dde-30/")[-1]
                    timeline.append(f"{ts} {c['name']} {desc[:70]}")
            if m.get("id") in seen:
                continue
            seen.add(m.get("id"))
            for k in tokens:
                tokens[k] += (m.get("usage") or {}).get(k) or 0
    print(f"first {first}\nlast {last}\nassistant messages {len(seen)}\ntool calls {calls}")
    print("tokens " + json.dumps(tokens))
    print("\n".join(timeline))
    return 0


if __name__ == "__main__":
    sys.exit(main())
