#!/usr/bin/env python3
"""Check that `gdl convert` + `gdl compile` rebuild real levels exactly.

    cargo build --release -p gdl
    python3 tools/check_levels.py level1.gdlvl "Some Level.gmd" ...

For each level: convert it to a .gdlrust project (the level becomes gdl code), compile that back to a
.gdlvl, then compare every object of the two levels. This checker is independent of the Rust code that
does the conversion: it reads both levels with `gdl objects` and compares them in Python.

Two things are treated as equal on purpose, because the game reads them the same way:
  * a property written twice in one record: the last value is the one that counts;
  * the same number written differently (180.0 and 180), except in group lists (key 57).
Key order inside a record is not compared (records are written with ascending keys).
"""
import os, re, subprocess, sys, tempfile, time

GDL = os.environ.get("GDL", os.path.join(os.path.dirname(__file__), "..", "target", "release", "gdl"))
NUM = re.compile(r"^-?\d+(\.\d+)?$")


def level_objects(path):
    out = subprocess.run([GDL, "objects", path], capture_output=True, text=True, check=True).stdout
    header, recs = None, []
    for line in out.splitlines():
        if line.startswith("header:"):
            header = line[7:].strip()
            continue
        m = re.match(r"\s*\d+\s+id\s+\d+\s+(\S+)$", line)
        if m:
            recs.append(m.group(1))
    return header, recs


def props(rec):
    p = rec.split(",")
    return {p[i]: p[i + 1] for i in range(0, len(p), 2)}  # a repeated key keeps its last value


def check(path):
    name = os.path.basename(path)
    with tempfile.TemporaryDirectory() as tmp:
        proj, out = os.path.join(tmp, "p.gdlrust"), os.path.join(tmp, "out.gdlvl")
        t = time.time()
        c = subprocess.run([GDL, "convert", path, "-o", proj, "--force"], capture_output=True, text=True)
        if c.returncode:
            print(f"{name}: CONVERT FAILED {c.stderr.strip()[:200]}")
            return False
        summary = next((l for l in c.stderr.splitlines() if "written as code" in l), c.stderr.strip()[:120])
        c = subprocess.run([GDL, "compile", proj, "-o", out, "--force"], capture_output=True, text=True)
        if c.returncode:
            print(f"{name}: COMPILE FAILED {c.stderr.strip()[:200]}")
            return False
        h1, a = level_objects(path)
        h2, b = level_objects(out)
        if len(a) != len(b):
            print(f"{name}: object count differs ({len(a)} vs {len(b)})")
            return False
        different, canonical = 0, 0
        for ra, rb in zip(a, b):
            da, db = props(ra), props(rb)
            if da.keys() != db.keys():
                different += 1
                continue
            for k in da:
                x, y = da[k], db[k]
                if x == y:
                    continue
                if k != "57" and NUM.match(x) and NUM.match(y) and float(x) == float(y):
                    canonical += 1
                    continue
                different += 1
                break
        ok = different == 0 and h1 == h2
        print(f"{'OK  ' if ok else 'FAIL'} {name}: {len(a)} objects, {different} different, {canonical} numbers rewritten "
              f"(e.g. 180.0 -> 180), header {'same' if h1 == h2 else 'DIFFERENT'}, {time.time() - t:.0f}s")
        print(f"       {summary}")
        return ok


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    results = [check(p) for p in sys.argv[1:]]
    sys.exit(0 if all(results) else 1)
