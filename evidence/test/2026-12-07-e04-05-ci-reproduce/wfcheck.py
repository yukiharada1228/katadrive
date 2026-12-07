"""Ad-hoc check of the E04-05 workflows (not committed)."""
import pathlib, re, sys, yaml

root = pathlib.Path(sys.argv[1]) / ".github" / "workflows"
bad = 0
for f in sorted(root.glob("*.yml")):
    doc = yaml.safe_load(f.read_text())
    for line in f.read_text().splitlines():
        m = re.search(r"uses:\s*(\S+)", line)
        if not m:
            continue
        ref = m.group(1)
        if ref.startswith("./"):
            continue
        ok = re.fullmatch(r"[\w.-]+/[\w./-]+@[0-9a-f]{40}", ref) is not None
        print(f"{f.name}: {ref} pinned={ok}")
        bad += not ok
    if f.name.startswith("ci"):
        jobs = list(doc["jobs"])
        print(f"{f.name}: jobs={jobs}")
        text = f.read_text()
        if "--workspace" in text and "thumbv7em" in text:
            print(f"{f.name}: HS-5 violation"); bad += 1
print("violations:", bad)
sys.exit(1 if bad else 0)
