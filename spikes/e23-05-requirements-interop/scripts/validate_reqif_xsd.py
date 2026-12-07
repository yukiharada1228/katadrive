#!/usr/bin/env python3
"""Validate ReqIF files against a local mirror of the ReqIF XSD (see mirror_reqif_xsd.py).

E23-05 spike helper. Requires lxml (installed with StrictDoc).
Usage: validate_reqif_xsd.py <root xsd> <file.reqif>...
Exit code 0 when every file is valid, 1 otherwise.
"""

import sys

from lxml import etree


def main() -> int:
    parser = etree.XMLParser(no_network=True, load_dtd=False)
    schema = etree.XMLSchema(etree.parse(sys.argv[1], parser))
    rc = 0
    for path in sys.argv[2:]:
        ok = schema.validate(etree.parse(path))
        print(path.split("/")[-1], "valid" if ok else "INVALID")
        if not ok:
            rc = 1
            for err in list(schema.error_log)[:5]:
                print("   line", err.line, err.message[:200])
    return rc


if __name__ == "__main__":
    sys.exit(main())
