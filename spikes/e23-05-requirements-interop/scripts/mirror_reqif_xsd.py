#!/usr/bin/env python3
"""Download the OMG ReqIF 1.2 XSD and its transitive imports into a local directory.

E23-05 spike helper. The XSD files are NOT committed to the repository
(docs/legal/standards-usage-rules.md: do not redistribute specification
material); keep the mirror outside the working tree, e.g. in a temp dir.
schemaLocation attributes are rewritten to the local file names so that lxml
can validate without network access afterwards.

Usage: mirror_reqif_xsd.py <out dir>   -> prints the root schema file name
"""

import os
import re
import sys
import urllib.parse
import urllib.request

ROOT = "https://www.omg.org/spec/ReqIF/20110401/reqif.xsd"


def local_name(url: str) -> str:
    p = urllib.parse.urlparse(url)
    return (p.netloc + p.path).replace("/", "_")


def main() -> int:
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    seen: set[str] = set()
    queue = [ROOT]
    while queue:
        url = queue.pop()
        if url in seen:
            continue
        seen.add(url)
        req = urllib.request.Request(url, headers={"User-Agent": "xsd-mirror"})
        data = urllib.request.urlopen(req, timeout=60).read().decode("utf-8")  # noqa: S310 - fixed https hosts

        def repl(m: re.Match, base: str = url) -> str:
            target = urllib.parse.urljoin(base, m.group(1)).replace("http://www.w3.org", "https://www.w3.org")
            queue.append(target)
            return f'schemaLocation="{local_name(target)}"'

        data = re.sub(r'schemaLocation="([^"]+)"', repl, data)
        with open(os.path.join(out, local_name(url)), "w", encoding="utf-8") as f:
            f.write(data)
    print(f"{len(seen)} files; root: {local_name(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
