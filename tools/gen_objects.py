#!/usr/bin/env python3
"""Generate core/src/objects_data.rs: names for every Geometry Dash object and a wrapper for every
trigger the hand-written tables don't cover.

    python3 tools/gen_objects.py --gmdkit /path/to/gmdkit [--corpus /path/to/corpus_stats.json]

Source: the data tables of gmdkit (https://github.com/UHDanke/gmdkit, MIT, (c) 2025 HDanke):
data/csv/object_table.csv (object id -> community name, class, editor tab) and
data/csv/prop_table.csv (property key -> name, type, grouped per trigger) and
data/csv/hitbox_table.csv (gameplay objects -> hitbox type and size, used to draw them in the editor).

Nothing the hand-written tables (core/src/triggers.rs, blocks.rs, interp.rs) already define is
overridden: their names and ids win, and generated names are made unique around them.

--corpus is optional: a JSON file {"ids": {id: count}, "keys": {id: {key: count}}} counted from real
levels. It is only used to (a) leave out "triggers" that never carry the interactive flag (key 36) in
real levels, and (b) pick properties for triggers whose namespace the data doesn't have.
"""
import argparse, csv, collections, json, os, re, sys

ap = argparse.ArgumentParser()
ap.add_argument("--gmdkit", required=True)
ap.add_argument("--corpus")
ap.add_argument("--out", default=os.path.join(os.path.dirname(__file__), "..", "core", "src", "objects_data.rs"))
args = ap.parse_args()
ROOT = os.path.join(os.path.dirname(__file__), "..")

objs = list(csv.DictReader(open(os.path.join(args.gmdkit, "data/csv/object_table.csv"), encoding="utf-8")))
props = list(csv.DictReader(open(os.path.join(args.gmdkit, "data/csv/prop_table.csv"), encoding="utf-8")))
hitboxes = list(csv.DictReader(open(os.path.join(args.gmdkit, "data/csv/hitbox_table.csv"), encoding="utf-8")))
corpus = json.load(open(args.corpus)) if args.corpus else {"ids": {}, "keys": {}}

# ------------------------------------------------------------------ what the repo already defines
def read(p): return open(os.path.join(ROOT, p), encoding="utf-8").read()
trig_src, blk_src, int_src = read("core/src/triggers.rs"), read("core/src/blocks.rs"), read("core/src/interp.rs")
cur_trig = {int(i): n for n, i in re.findall(r'Def \{ name: "([a-z_0-9]+)", id: (\d+)', trig_src)}
cur_blocks = {int(i): n for n, i in re.findall(r'\bb\("([a-z_0-9]+)", (\d+)', blk_src)}
props_block = int_src.split("pub const PROPS", 1)[1].split("];", 1)[0]
cur_props = {int(k): n for n, k in re.findall(r'\("([A-Z_0-9]+)", (\d+)\)', props_block)}
builtins = set(re.findall(r'"([a-z_]+)"', int_src.split("pub const BUILTINS", 1)[1].split("];", 1)[0]))
keywords = {"let", "fn", "if", "else", "for", "in", "step", "while", "return", "true", "false", "nil", "x", "y"}
reserved = builtins | keywords | set(cur_trig.values())

def snake(s):
    s = s.encode("ascii", "ignore").decode().lower()
    s = re.sub(r"[^a-z0-9]+", "_", s).strip("_")
    return s

def esc(s): return s.replace("\\", "\\\\").replace('"', '\\"')

# ------------------------------------------------------------------ object names
used_names = set(cur_blocks.values())
names = []  # (id, name)
for o in sorted(objs, key=lambda r: int(r["object id"])):
    oid = int(o["object id"])
    if oid in cur_blocks or oid == 0:
        continue
    base = snake(o["community alias"]) or snake(o["gmdkit alias"].replace("trigger.", ""))
    if not base:
        continue
    name = base
    if name in used_names:
        name = f"{base}_{oid}"
    used_names.add(name)
    names.append((oid, name))

# ------------------------------------------------------------------ property names (object-wide, not per trigger)
prop_names = []
taken = set(cur_props.values())
for p in props:
    a = p["alias"]
    if "." in a or not a or not p["id"].isdigit():
        continue
    k = int(p["id"])
    if k in cur_props or any(k == kk for kk, _ in prop_names):
        continue
    n = a.upper()
    if n in taken:
        continue
    taken.add(n)
    prop_names.append((k, n))

# keys whose values are plain numbers (so 180.0 and 180 are the same value)
types = collections.defaultdict(set)
for p in props:
    if p["id"].isdigit():
        types[int(p["id"])].add(p["type"])
numeric_keys = sorted(k for k, t in types.items() if t and t <= {"int", "float", "bool"})

# ------------------------------------------------------------------ trigger wrappers
ns_props = collections.defaultdict(list)
for p in props:
    parts = p["alias"].split(".")
    if len(parts) >= 2 and p["id"].isdigit():
        ns_props[".".join(parts[:-1])].append(p)

cand = [o for o in objs if o["gmdkit alias"].startswith("trigger.") and int(o["object id"]) not in cur_trig]
subs_by_ns = collections.defaultdict(list)
def ns_and_sub(alias):
    parts = alias.split(".")
    if len(parts) == 2:
        return "trigger." + parts[1].lower(), None
    return ".".join(parts[:-1]).lower(), parts[-1].lower()
for o in cand:
    ns, sub = ns_and_sub(o["gmdkit alias"])
    if sub: subs_by_ns[ns].append(sub)

SKIP_KEYS = {1, 2, 3, 11, 36, 57, 62, 87}
def arg_list(o):
    oid = int(o["object id"])
    ns, sub = ns_and_sub(o["gmdkit alias"])
    chosen = []
    if ns in ns_props:
        for p in ns_props[ns]:
            suffix = p["alias"].split(".")[-1].lower()
            strip = None
            if sub:
                owners = [s for s in subs_by_ns[ns] if suffix.startswith(s + "_")]
                if owners:
                    best = max(owners, key=len)
                    if best != sub:
                        continue
                    strip = best + "_"
            chosen.append((p, suffix[len(strip):] if strip else suffix))
    else:
        used_keys = {int(k) for k in corpus["keys"].get(str(oid), {})}
        for p in ns_props.get("trigger.effect", []):
            if int(p["id"]) in used_keys:
                chosen.append((p, p["alias"].split(".")[-1].lower()))
    out, seen_keys, seen_names = [], set(), set()
    for p, nm in chosen:
        k = int(p["id"])
        if k in SKIP_KEYS or k in seen_keys:
            continue
        nm = re.sub(r"[^a-z0-9_]", "_", nm).strip("_") or f"p{k}"
        if nm[0].isdigit() or nm in keywords:
            nm = f"p_{nm}"
        if nm in seen_names:
            nm = f"{nm}_{k}"
        seen_keys.add(k); seen_names.add(nm)
        t = p["type"]
        kind = "flag" if t == "bool" else "txt" if t == "string" else "opt"
        doc = p["comment"] or (p["format"] if p["format"] not in ("", "#N/A") else "") or f"property {k}"
        out.append((kind, nm, k, doc))
    return out

triggers = []
used_tnames = set(reserved)
for o in sorted(cand, key=lambda r: int(r["object id"])):
    oid = int(o["object id"])
    seen = corpus["ids"].get(str(oid), 0)
    if seen and not corpus["keys"].get(str(oid), {}).get("36"):
        continue  # never carries the interactive flag in real levels: not a trigger
    name = snake(o["gmdkit alias"].replace("trigger.", "").replace(".", "_"))
    if not name:
        continue
    if name in used_tnames:
        name = f"{name}_trigger"
    if name in used_tnames:
        name = f"{name}_{oid}"
    used_tnames.add(name)
    doc = (o["community alias"] or name.replace("_", " ").title()).rstrip(".") + "."
    triggers.append((name, oid, doc, arg_list(o)))

# ------------------------------------------------------------------ hitboxes
HIT_KINDS = ["Block", "Slope", "Hazard", "Sawblade", "SlopeHazard", "Pad", "Orb", "BreakableBlock"]
def hit_kind(t):
    if t in HIT_KINDS:
        return HIT_KINDS.index(t)
    if t.endswith("Portal"):
        return len(HIT_KINDS)          # every portal type draws the same way
    raise SystemExit(f"unknown hitbox type {t!r}: teach tools/gen_objects.py and core/src/geometry.rs")
hit_rows = sorted(((int(r["ID"]), hit_kind(r["Type"]), float(r["Width"]), float(r["Height"])) for r in hitboxes))

# ------------------------------------------------------------------ write
L = []
L.append("//! GENERATED by tools/gen_objects.py. Do not edit by hand.")
L.append("//!")
L.append("//! Names for every object the community data tables know, a wrapper for each trigger that")
L.append("//! `triggers.rs` doesn't hand-write, and a few property names. Source: the data tables of")
L.append("//! gmdkit (https://github.com/UHDanke/gmdkit, MIT license, (c) 2025 HDanke). The hand-written")
L.append("//! tables always win over these.")
L.append("")
L.append("use crate::triggers::{flag, opt, txt, Def};")
L.append("")
L.append("/// (object id, script name) for objects the hand-written block table doesn't name. Sorted by id.")
L.append("pub static OBJECT_NAMES: &[(u32, &str)] = &[")
for oid, n in names:
    L.append(f'    ({oid}, "{n}"),')
L.append("];")
L.append("")
L.append("/// Object-wide property keys, available in scripts as `P_<name>`.")
L.append("pub static PROP_NAMES: &[(&str, u32)] = &[")
for k, n in sorted(prop_names, key=lambda t: t[0]):
    L.append(f'    ("{n}", {k}),')
L.append("];")
L.append("")
L.append("/// Hitboxes of the gameplay objects: (object id, kind, width, height). Kinds, in order: Block, Slope,")
L.append("/// Hazard, Sawblade, SlopeHazard, Pad, Orb, BreakableBlock, and 8 for every kind of portal. Sorted by id.")
L.append("pub static HITBOXES: &[(u32, u8, f32, f32)] = &[")
for oid, k, w, h in hit_rows:
    L.append(f"    ({oid}, {k}, {w!r}, {h!r}),")  # repr keeps ".0" so the literals are floats
L.append("];")
L.append("")
L.append("/// Property keys whose values are plain numbers, so `180.0` and `180` mean the same. Sorted.")
L.append("pub static NUMERIC_KEYS: &[u32] = &[")
row = "    "
for k in numeric_keys:
    item = f"{k}, "
    if len(row) + len(item) > 100:
        L.append(row.rstrip()); row = "    "
    row += item
L.append(row.rstrip()); L.append("];")
L.append("")
L.append("/// Every trigger the hand-written table doesn't cover. All arguments are optional and best")
L.append("/// given by name; anything not listed can still be set with `set(h, key, value)`.")
L.append("pub static AUTO_TRIGGERS: &[Def] = &[")
for name, oid, doc, a in triggers:
    if not a:
        L.append(f'    Def {{ name: "{name}", id: {oid}, doc: "{esc(doc)}", fixed: &[], args: &[] }},')
        continue
    L.append(f'    Def {{ name: "{name}", id: {oid}, doc: "{esc(doc)}", fixed: &[], args: &[')
    for kind, nm, k, d in a:
        L.append(f'        {kind}("{nm}", {k}, "{esc(d)}"),')
    L.append("    ]},")
L.append("];")
open(args.out, "w", encoding="utf-8").write("\n".join(L) + "\n")
print(f"{len(names)} object names, {len(prop_names)} property names, {len(numeric_keys)} numeric keys, {len(triggers)} auto triggers")
skipped = [(int(o['object id']), o['gmdkit alias']) for o in cand if int(o['object id']) not in {t[1] for t in triggers}]
print("not wrapped as triggers:", skipped)
