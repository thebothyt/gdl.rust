//! Decompiler: turn level objects back into readable gdl code.
//!
//! `gdl convert Level.gdlvl` uses this so the `%%% script` section of the project holds code such
//! as `block("brick", 300, 15)` and `move(150, 75, 5, 0, 180, 1.5, easing = EASE_IN_OUT)`
//! instead of raw `1,901,2,150,...` records.
//!
//! **Exactness comes first.** Every object is turned into code and then *run through the real
//! interpreter*; the code is only kept if it reproduces the original object's properties
//! exactly. Each object goes down a ladder until one rung does:
//!
//! 1. a specific call: `block("name", x, y)` or a wrapped trigger such as `move(...)`
//! 2. a generic call: `trigger(ID_X, x, y)` or `obj(ID, x, y)`, then `set(...)` for the rest
//! 3. a fully raw `obj(1, 0, 0)` followed by `set(...)` for every key
//!
//! Properties the game left out (it omits anything at its default) are written as `nil`, which the
//! interpreter treats as "leave this property unset", so nothing is invented. Finally the whole
//! script is run once more and compared with the original object list; [`Report::verified`] says
//! whether it matched. Callers should fall back to keeping the raw objects if it did not.
//!
//! Runs of plain objects that sit on a 30-unit grid become one `rect(...)` call.
//!
//! **What counts as "exactly".** Real levels are not tidy, so objects are compared as property maps
//! with these rules, which the game applies itself when it reads a level:
//!
//! * a number is a number: `180.0` and `180` are the same value (only for properties known to hold
//!   plain numbers; text such as group lists is compared character for character);
//! * a property written twice in one record keeps its last value (counted in [`Report::repeated`]);
//! * the text keys `kA2`, `kA9`, ... on start positions are ordinary properties.
//!
//! Key order inside a record is not preserved (records are written with ascending keys).

use crate::blocks;
use crate::interp::{IDS, PROPS};
use crate::level::{fmt_num, key_string, parse_key, KA_BASE};
use crate::objects_data::{NUMERIC_KEYS, PROP_NAMES};
use crate::triggers::{Arg, Def, COMMON, CONSTS, K};
use std::collections::{BTreeMap, BTreeSet};

type Props = BTreeMap<u32, String>;

/// What the decompiler did, for the CLI to print.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Report {
    /// Objects given to the decompiler.
    pub objects: usize,
    /// Objects written as `block(...)`, a wrapped trigger, or part of a `rect(...)`.
    pub readable: usize,
    /// Objects written as `trigger(id, ..)` / `obj(id, ..)` plus `set(...)` lines.
    pub generic: usize,
    /// Objects written as `obj(1, 0, 0)` plus `set(...)` for every key.
    pub raw: usize,
    /// Records that could not be turned into code at all (should be 0).
    pub skipped: usize,
    /// Number of `rect(...)` statements.
    pub rects: usize,
    /// Records that wrote the same property more than once (the last value is kept, as the game does).
    pub repeated: usize,
    /// True when running the script reproduces every original object exactly.
    pub verified: bool,
}

impl Report {
    /// One line for humans, e.g. "29 object(s) written as code: 26 readable (incl. 2 rect() grid(s)); ...".
    pub fn summary(&self) -> String {
        let mut s = format!("{} object(s) written as code: {} readable", self.objects, self.readable);
        if self.rects > 0 {
            s.push_str(&format!(" (incl. {} rect() grid(s))", self.rects));
        }
        if self.generic > 0 {
            s.push_str(&format!(", {} via obj()/trigger() + set()", self.generic));
        }
        if self.raw > 0 {
            s.push_str(&format!(", {} fully raw", self.raw));
        }
        s.push_str("; checked by rebuilding the level from the code.");
        if self.repeated > 0 {
            s.push_str(&format!(
                " {} record(s) repeated a property; the last value was kept, as the game does.",
                self.repeated
            ));
        }
        s
    }
}

#[derive(Debug, Clone)]
pub struct Decompiled {
    pub script: String,
    pub report: Report,
}

/// Decompile level object records (one `key,value,key,value` string each, no trailing `;`).
/// `name` is only used in the header comment.
pub fn decompile(records: &[String], name: &str) -> Decompiled {
    let mut rep = Report { objects: records.len(), ..Report::default() };
    let parsed: Vec<Option<Props>> = records
        .iter()
        .map(|r| {
            parse_record(r).map(|(p, repeated)| {
                rep.repeated += repeated as usize;
                p
            })
        })
        .collect();
    let mut body: Vec<String> = Vec::new();
    // which lines of `body` rebuild which objects, so the check can run in bounded pieces
    let mut groups: Vec<Group> = Vec::new();
    let mut prev_trigger: Option<bool> = None;
    let mut i = 0;
    while i < parsed.len() {
        let Some(p) = &parsed[i] else {
            rep.skipped += 1;
            body.push(format!("// could not read record: {}", records[i]));
            i += 1;
            continue;
        };
        if let Some((n, line)) = rect_at(&parsed, i) {
            separate(&mut body, &mut prev_trigger, false);
            groups.push(Group { line_from: body.len(), line_to: body.len() + 1, obj_from: i, obj_n: n });
            body.push(line);
            rep.rects += 1;
            rep.readable += n;
            i += n;
            continue;
        }
        separate(&mut body, &mut prev_trigger, p.get(&36).map(|v| v == "1").unwrap_or(false));
        let lines = code_for(p, &records[i], i, &mut rep);
        let from = body.len();
        body.extend(lines);
        groups.push(Group { line_from: from, line_to: body.len(), obj_from: i, obj_n: 1 });
        i += 1;
    }
    rep.verified = rep.skipped == 0 && verify_all(&body, &groups, &parsed);

    let mut script = format!(
        "// Decompiled from {} ({} objects).\n// Edit freely, then `gdl compile` writes the level back out.\n",
        if name.is_empty() { "a level" } else { name },
        records.len()
    );
    if !body.is_empty() {
        script.push('\n');
        script.push_str(&body.join("\n"));
        script.push('\n');
    }
    Decompiled { script, report: rep }
}

/// Blank line between a run of blocks and a run of triggers, so the output reads in paragraphs.
fn separate(body: &mut Vec<String>, prev: &mut Option<bool>, is_trigger: bool) {
    if prev.is_some() && *prev != Some(is_trigger) {
        body.push(String::new());
    }
    *prev = Some(is_trigger);
}

// ------------------------------------------------------------------ parsing / formatting

/// Parse one record into a property map and say whether any property was repeated (the last value
/// wins, as it does when the game reads the level).
fn parse_record(rec: &str) -> Option<(Props, bool)> {
    let parts: Vec<&str> = rec.trim().split(',').collect();
    if parts.len() < 2 || parts.len() % 2 != 0 {
        return None;
    }
    let mut p = Props::new();
    let mut repeated = false;
    for kv in parts.chunks(2) {
        let k = parse_key(kv[0])?;
        repeated |= p.insert(k, kv[1].to_string()).is_some();
    }
    Some((p, repeated))
}

/// Properties known to hold plain numbers.
fn numeric_key(k: u32) -> bool {
    NUMERIC_KEYS.binary_search(&k).is_ok()
}

/// The canonical text of a number value (`180.0` -> `180`), if gdl can write it back unchanged.
fn canon(v: &str) -> Option<String> {
    let n: f64 = v.trim().parse().ok()?;
    if !n.is_finite() {
        return None;
    }
    let s = fmt_num(n);
    if s.parse::<f64>().ok() == Some(n) {
        Some(s)
    } else {
        None
    }
}

/// `canon`, but only where the exact text of a value is allowed to change: properties known to
/// hold numbers, or a value that is already written the way gdl writes it.
fn canon_for(k: u32, v: &str) -> Option<String> {
    let c = canon(v)?;
    if numeric_key(k) || c == v {
        Some(c)
    } else {
        None
    }
}

/// Do two values of property `k` mean the same thing?
fn same_value(k: u32, a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    if !numeric_key(k) {
        return false;
    }
    match (a.trim().parse::<f64>(), b.trim().parse::<f64>()) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

fn props_equiv(a: &Props, b: &Props) -> bool {
    a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).map_or(false, |w| same_value(*k, v, w)))
}

/// Number literal for a property value (best effort; callers verify the result).
fn num_lit(v: &str) -> String {
    canon(v).unwrap_or_else(|| "0".to_string())
}

/// The object id of a record, if it is a whole number.
fn obj_id(p: &Props) -> Option<u32> {
    canon(p.get(&1)?)?.parse().ok()
}

fn str_lit(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\t' => o.push_str("\\t"),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn key_name(k: u32) -> String {
    if k >= KA_BASE {
        return str_lit(&key_string(k));
    }
    PROPS
        .iter()
        .find(|(_, n)| *n == k)
        .map(|(name, _)| format!("P_{name}"))
        .or_else(|| PROP_NAMES.iter().find(|(_, n)| *n == k).map(|(name, _)| format!("P_{name}")))
        .unwrap_or_else(|| k.to_string())
}

/// How to write an object id: `ID_TELEPORT`, `B_SOME_NAME`, or the number.
fn id_expr(id: u32) -> String {
    if let Some((n, _)) = IDS.iter().find(|(_, v)| *v == id) {
        return format!("ID_{n}");
    }
    match blocks::name_of(id) {
        Some(n) => format!("B_{}", n.to_uppercase()),
        None => id.to_string(),
    }
}

/// The name of a script constant for an argument value, e.g. easing 1 -> `EASE_IN_OUT`.
fn const_name(def: &str, arg: &str, v: &str) -> Option<&'static str> {
    let n: f64 = canon(v)?.parse().ok()?;
    if n.fract() != 0.0 {
        return None;
    }
    let prefixes: &[&str] = match (def, arg) {
        (_, "easing") => &["EASE_", "ELASTIC_", "BOUNCE_", "EXP_", "SINE_", "BACK_"],
        ("pickup", "mode") => &["PICKUP_"],
        ("stop", "mode") => &["STOP_"],
        ("instant_count", "comparison") => &["INSTANT_"],
        ("item_edit", "op" | "item_op" | "mod_op") => &["OP_"],
        ("item_edit" | "item_compare", "type1" | "type2" | "target_type") => &["ITEM_"],
        ("item_edit" | "item_compare", "round1" | "round2") => &["ROUND_"],
        ("item_edit" | "item_compare", "sign1" | "sign2") => &["SIGN_"],
        ("item_compare", "compare") => &["CMP_"],
        ("camera_offset", "xy_only") => &["XY_"],
        ("camera_edge", "edge") => &["EDGE_"],
        ("gradient", "layer") => &["LAYER_"],
        ("gradient", "blending") => &["BLEND_"],
        ("color_trigger", "channel") => &["CH_"],
        _ => return None,
    };
    CONSTS
        .iter()
        .find(|(name, val)| *val == n && prefixes.iter().any(|p| name.starts_with(p)))
        .map(|(name, _)| *name)
}

fn arg_literal(def: &Def, a: &Arg, v: &str) -> String {
    match a.kind {
        K::Num => const_name(def.name, a.name, v)
            .map(String::from)
            .unwrap_or_else(|| num_lit(v)),
        K::Bool => if v == "1" { "true" } else { "false" }.to_string(),
        K::Str => str_lit(v),
    }
}

// ------------------------------------------------------------------ running code

fn run_props(src: &str) -> Option<Vec<Props>> {
    let out = crate::run(src).ok()?;
    Some(out.objects.into_iter().map(|o| o.props).collect())
}

fn run_single(src: &str) -> Option<Props> {
    let mut v = run_props(src)?;
    if v.len() == 1 {
        v.pop()
    } else {
        None
    }
}

/// A run of script lines and the objects they must rebuild.
struct Group {
    line_from: usize,
    line_to: usize,
    obj_from: usize,
    obj_n: usize,
}

/// Run the finished script and compare what it builds with the original objects. Every statement
/// group is independent of the others, so the script is run in pieces of about a megabyte: the
/// same check as running it in one go, without holding a whole level's syntax tree in memory.
fn verify_all(body: &[String], groups: &[Group], parsed: &[Option<Props>]) -> bool {
    const PIECE: usize = 1 << 20;
    let mut gi = 0;
    while gi < groups.len() {
        let obj_from = groups[gi].obj_from;
        let mut src = String::new();
        let mut n = 0;
        while gi < groups.len() && (src.len() < PIECE || n == 0) {
            let g = &groups[gi];
            for line in &body[g.line_from..g.line_to] {
                src.push_str(line);
                src.push('\n');
            }
            n += g.obj_n;
            gi += 1;
        }
        // a level can be far bigger than the limits that protect a hand-written script
        let Ok(out) = crate::run_with_limits(&src, 1, 1, n + 16, 500_000_000) else {
            return false;
        };
        if out.objects.len() != n {
            return false;
        }
        for (o, want) in out.objects.iter().zip(&parsed[obj_from..obj_from + n]) {
            match want {
                Some(p) if props_equiv(&o.props, p) => {}
                _ => return false,
            }
        }
    }
    true
}

// ------------------------------------------------------------------ one object

fn code_for(p: &Props, record: &str, index: usize, rep: &mut Report) -> Vec<String> {
    let var = format!("o{index}");
    for tier in 0..3 {
        let candidate = match tier {
            0 => specific(p),
            1 => generic(p),
            _ => raw_base(),
        };
        let Some((call, base)) = candidate else { continue };
        let left = leftover_lines(&var, p, &base);
        let lines = if left.is_empty() {
            vec![call]
        } else {
            let mut v = vec![format!("let {var} = {call}")];
            v.extend(left);
            v
        };
        if run_single(&lines.join("\n")).map_or(false, |r| props_equiv(&r, p)) {
            match tier {
                0 => rep.readable += 1,
                1 => rep.generic += 1,
                _ => rep.raw += 1,
            }
            return lines;
        }
    }
    rep.skipped += 1;
    vec![format!("// could not decompile: {record}")]
}

/// `block("name", x, y)` or a wrapped trigger call. Returns the call and what it produces.
fn specific(p: &Props) -> Option<(String, Props)> {
    let id = obj_id(p)?;
    if let Some(def) = crate::triggers::find_id(id) {
        return trigger_call(def, p);
    }
    if let Some(name) = blocks::name_of(id) {
        // portals, pickups and the like carry the "interactive" flag: that is what trigger() adds
        let call = if p.get(&36).map_or(false, |v| v == "1") {
            format!("trigger({}, {}, {})", id_expr(id), num_lit(p.get(&2)?), num_lit(p.get(&3)?))
        } else {
            format!("block({}, {}, {})", str_lit(name), num_lit(p.get(&2)?), num_lit(p.get(&3)?))
        };
        let made = run_single(&call)?;
        return Some((call, made));
    }
    None
}

/// `trigger(ID, x, y)` (when the object is an active trigger) or `obj(ID, x, y)`.
fn generic(p: &Props) -> Option<(String, Props)> {
    let id = obj_id(p)?;
    let f = if p.get(&36).map(|v| v == "1").unwrap_or(false) { "trigger" } else { "obj" };
    let call = format!("{f}({}, {}, {})", id_expr(id), num_lit(p.get(&2)?), num_lit(p.get(&3)?));
    let made = run_single(&call)?;
    Some((call, made))
}

fn raw_base() -> Option<(String, Props)> {
    let call = "obj(1, 0, 0)".to_string();
    let made = run_single(&call)?;
    Some((call, made))
}

/// Build the call for a wrapped trigger. Properties the call would add but the object does not
/// have are switched off with `nil`.
fn trigger_call(def: &'static Def, p: &Props) -> Option<(String, Props)> {
    let mut nil: Vec<usize> = Vec::new();
    for _ in 0..4 {
        let call = build_trigger_call(def, p, &nil);
        let made = run_single(&call)?;
        let extras: Vec<u32> = made.keys().filter(|k| !p.contains_key(k)).copied().collect();
        if extras.is_empty() {
            return Some((call, made));
        }
        let mut changed = false;
        for k in extras {
            if let Some(i) = def.args.iter().position(|a| a.key == k) {
                if !nil.contains(&i) {
                    nil.push(i);
                    changed = true;
                }
            }
        }
        if !changed {
            return None;
        }
    }
    None
}

fn build_trigger_call(def: &'static Def, p: &Props, nil: &[usize]) -> String {
    let get = |k: u32| p.get(&k).map(String::as_str).unwrap_or("0");
    let mut pos = vec![num_lit(get(2)), num_lit(get(3))];
    let mut named: Vec<String> = Vec::new();
    for (i, a) in def.args.iter().enumerate() {
        let forced_nil = nil.contains(&i);
        let val = p.get(&a.key);
        if !a.optional {
            pos.push(match (forced_nil, val) {
                (false, Some(v)) => arg_literal(def, a, v),
                _ => "nil".to_string(),
            });
        } else if forced_nil {
            named.push(format!("{} = nil", a.name));
        } else if let Some(v) = val {
            named.push(format!("{} = {}", a.name, arg_literal(def, a, v)));
        }
    }
    for c in COMMON {
        let claimed = def.args.iter().any(|a| a.key == c.key);
        if !claimed && p.get(&c.key).map(|v| v == "1").unwrap_or(false) {
            named.push(format!("{} = true", c.name));
        }
    }
    pos.extend(named);
    format!("{}({})", def.name, pos.join(", "))
}

/// Statements that bring `made` (what the base call produced) up to `want`.
fn leftover_lines(var: &str, want: &Props, made: &Props) -> Vec<String> {
    let mut out = Vec::new();
    let mut done: BTreeSet<u32> = BTreeSet::new();
    // the number a property holds, if gdl can write it back unchanged
    let exact = |k: u32| want.get(&k).and_then(|v| canon_for(k, v));
    for (k, v) in want {
        if made.get(k).map_or(false, |m| same_value(*k, m, v)) || done.contains(k) {
            continue;
        }
        let k = *k;
        let line = match k {
            57 if !made.contains_key(&57) && groups_ok(v) => {
                for g in v.split('.') {
                    out.push(format!("add_group({var}, {g})"));
                }
                continue;
            }
            6 if exact(6).is_some() => format!("set_rotation({var}, {})", exact(6).unwrap()),
            32 if exact(32).is_some() => format!("set_scale({var}, {})", exact(32).unwrap()),
            21 if exact(21).is_some() => format!("set_color({var}, {})", exact(21).unwrap()),
            22 if exact(22).is_some() => format!("set_detail_color({var}, {})", exact(22).unwrap()),
            4 if v == "1" => format!("flip_x({var})"),
            5 if v == "1" => format!("flip_y({var})"),
            24 | 25 if exact(24).is_some() && exact(25).is_some() => {
                done.insert(24);
                done.insert(25);
                format!("set_z({var}, {}, {})", exact(24).unwrap(), exact(25).unwrap())
            }
            _ => {
                let val = canon_for(k, v).unwrap_or_else(|| str_lit(v));
                format!("set({var}, {}, {val})", key_name(k))
            }
        };
        out.push(line);
    }
    out
}

/// A groups value like `5.12.300`: every part a plain whole number.
fn groups_ok(v: &str) -> bool {
    !v.is_empty()
        && v.split('.').all(|g| {
            !g.is_empty() && g.len() < 10 && g.chars().all(|c| c.is_ascii_digit()) && g.parse::<u32>().map(|n| n.to_string() == g).unwrap_or(false)
        })
}

// ------------------------------------------------------------------ grids -> rect()

/// (id, x, y) if the object has exactly the keys 1, 2, 3 and they print back unchanged.
fn plain(p: &Option<Props>) -> Option<(u32, f64, f64)> {
    let p = p.as_ref()?;
    if p.len() != 3 {
        return None;
    }
    let id: u32 = obj_id(p)?;
    let x = canon_for(2, p.get(&2)?)?;
    let y = canon_for(3, p.get(&3)?)?;
    Some((id, x.parse().ok()?, y.parse().ok()?))
}

/// If the objects from `i` on form a w-by-h grid of the same plain object, 30 units apart
/// (row by row, as `rect` places them), return how many there are and the `rect(...)` call.
fn rect_at(objs: &[Option<Props>], i: usize) -> Option<(usize, String)> {
    let (id, x0, y0) = plain(&objs[i])?;
    let at = |idx: usize| objs.get(idx).and_then(plain);
    let same = |a: f64, b: f64| fmt_num(a) == fmt_num(b);
    let mut w = 1usize;
    while let Some((id2, x2, y2)) = at(i + w) {
        if id2 == id && same(y2, y0) && same(x2, x0 + 30.0 * w as f64) {
            w += 1;
        } else {
            break;
        }
    }
    let mut h = 1usize;
    'rows: loop {
        for k in 0..w {
            match at(i + h * w + k) {
                Some((id2, x2, y2))
                    if id2 == id && same(x2, x0 + 30.0 * k as f64) && same(y2, y0 + 30.0 * h as f64) => {}
                _ => break 'rows,
            }
        }
        h += 1;
    }
    let n = w * h;
    if n < 3 {
        return None;
    }
    let idx = blocks::name_of(id)
        .map(|n| format!("B_{}", n.to_uppercase()))
        .unwrap_or_else(|| id.to_string());
    Some((n, format!("rect({idx}, {}, {}, {w}, {h})", fmt_num(x0), fmt_num(y0))))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recs(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn props_of(r: &str) -> Props {
        parse_record(r).unwrap().0
    }

    #[test]
    fn plain_block_and_groups() {
        let d = decompile(&recs(&["1,116,2,300,3,15,57,4.5"]), "t");
        assert!(d.report.verified, "{}", d.script);
        assert!(d.script.contains("let o0 = block(\"brick\", 300, 15)"), "{}", d.script);
        assert!(d.script.contains("add_group(o0, 4)") && d.script.contains("add_group(o0, 5)"), "{}", d.script);
        assert_eq!((d.report.readable, d.report.generic, d.report.raw), (1, 0, 0));
    }

    #[test]
    fn full_move_trigger_reads_like_code() {
        let d = decompile(&recs(&["1,901,2,100,3,15,10,1.5,28,0,29,30,36,1,51,3"]), "t");
        assert!(d.report.verified);
        assert!(d.script.contains("move(100, 15, 3, 0, 30, 1.5)"), "{}", d.script);
    }

    #[test]
    fn easing_and_flags_use_names() {
        let d = decompile(&recs(&["1,901,2,0,3,45,10,2,28,0,29,60,30,1,36,1,51,3,87,1"]), "t");
        assert!(d.report.verified, "{}", d.script);
        assert!(d.script.contains("easing = EASE_IN_OUT"), "{}", d.script);
        assert!(d.script.contains("multi_triggered = true"), "{}", d.script);
    }

    #[test]
    fn omitted_defaults_are_nil_not_invented() {
        // the game leaves out properties at their default, e.g. no 56 on a toggle that turns off
        let d = decompile(&recs(&["1,1049,2,0,3,0,36,1,51,4"]), "t");
        assert!(d.report.verified, "{}", d.script);
        assert!(d.script.contains("toggle(0, 0, 4, nil)"), "{}", d.script);
        // alpha with no opacity key stays without one
        let d = decompile(&recs(&["1,1007,2,0,3,0,10,0.5,36,1,51,2"]), "t");
        assert!(d.report.verified, "{}", d.script);
        assert!(d.script.contains("alpha(0, 0, 2, nil, 0.5)"), "{}", d.script);
    }

    #[test]
    fn grids_become_rect() {
        let mut list = Vec::new();
        for j in 0..3 {
            for i in 0..4 {
                list.push(format!("1,1,2,{},3,{}", 15 + i * 30, 15 + j * 30));
            }
        }
        list.push("1,8,2,500,3,15".to_string());
        let d = decompile(&list, "t");
        assert!(d.report.verified, "{}", d.script);
        assert!(d.script.contains("rect(B_BASIC, 15, 15, 4, 3)"), "{}", d.script);
        assert!(d.script.contains("block(\"spike\", 500, 15)"), "{}", d.script);
        assert_eq!(d.report.rects, 1);
        // a column works too, and two objects are not worth a rect
        let d = decompile(&recs(&["1,1,2,0,3,0", "1,1,2,0,3,30", "1,1,2,0,3,60"]), "t");
        assert!(d.script.contains("rect(B_BASIC, 0, 0, 1, 3)"), "{}", d.script);
        let d = decompile(&recs(&["1,1,2,0,3,0", "1,1,2,30,3,0"]), "t");
        assert_eq!(d.report.rects, 0);
        assert!(d.report.verified);
    }

    #[test]
    fn unknown_objects_use_generic_calls() {
        // not in any table: obj() plus set()
        let d = decompile(&recs(&["1,99999,2,15,3,15,6,90,32,0.5,24,3,25,2,4,1"]), "t");
        assert!(d.report.verified, "{}", d.script);
        assert_eq!(d.report.generic, 1, "{}", d.script);
        assert!(d.script.contains("obj(99999, 15, 15)"), "{}", d.script);
        assert!(d.script.contains("set_rotation(o0, 90)"), "{}", d.script);
        assert!(d.script.contains("set_scale(o0, 0.5)"), "{}", d.script);
        assert!(d.script.contains("set_z(o0, 3, 2)"), "{}", d.script);
        assert!(d.script.contains("flip_x(o0)"), "{}", d.script);
        // a named object with the interactive flag is written with trigger() and its ID_ constant
        let d = decompile(&recs(&["1,747,2,0,3,0,36,1,51,2"]), "t");
        assert!(d.script.contains("trigger(ID_TELEPORT, 0, 0)"), "{}", d.script);
        assert!(d.report.verified);
    }

    #[test]
    fn awkward_values_still_round_trip_exactly() {
        let list = recs(&[
            "1,1,2,15.00001,3,15",                     // more precision than a number prints back
            "1,901,2,0,3,0,10,1.0,28,-0,29,30,36,1,51,3", // 1.0 and -0 are not how gdl prints numbers
            "1,914,2,0,3,0,31,SGVsbG8=,36,1",          // text object
            "1,1268,2,0,3,0,36,1,51,2,442,1.2.3.4",    // remap string
            "1,901,2,0,3,0,51,3",                      // trigger that never had 36
            "1,8,2,45,3,15,57,01.2",                   // group list gdl can't write with add_group
        ]);
        let d = decompile(&list, "t");
        assert!(d.report.verified, "{}", d.script);
        assert_eq!(d.report.skipped, 0, "{}", d.script);
        // and the property maps are identical after running the script
        let out = crate::run(&d.script).unwrap();
        for (o, r) in out.objects.iter().zip(&list) {
            assert!(props_equiv(&o.props, &props_of(r)), "{r}\n{}", d.script);
        }
    }

    #[test]
    fn unreadable_records_are_reported_not_hidden() {
        let d = decompile(&recs(&["1,1,2,15", "not,a,record"]), "t");
        assert_eq!(d.report.skipped, 2);
        assert!(!d.report.verified);
        assert!(d.script.contains("// could not read record"));
    }

    #[test]
    fn string_escaping() {
        assert_eq!(str_lit("a\"b\\c"), "\"a\\\"b\\\\c\"");
        // survives the lexer
        let o = crate::run(&format!("let h = obj(1, 0, 0)\nset(h, 31, {})", str_lit("a\"b\\c"))).unwrap();
        assert_eq!(o.objects[0].props[&31], "a\"b\\c");
    }

    #[test]
    fn every_trigger_decompiles_to_a_readable_call() {
        // Run each wrapped trigger with only its required arguments, decompile the result, and
        // expect exactly the same call back (no obj()/set() fallback).
        for d in crate::triggers::all() {
            let mut args = vec!["0".to_string(), "0".to_string()];
            for a in d.args.iter().filter(|a| !a.optional) {
                args.push(if a.kind == K::Str { "\"1.2\"".into() } else { "1".into() });
            }
            let src = format!("{}({})", d.name, args.join(", "));
            let made = crate::run(&src).unwrap();
            let records: Vec<String> = made.objects.iter().map(|o| o.to_string()).collect();
            let dec = decompile(&records, "t");
            assert!(dec.report.verified, "{src}\n{}", dec.script);
            assert_eq!(dec.report.generic + dec.report.raw + dec.report.skipped, 0, "{src}\n{}", dec.script);
            assert!(dec.script.contains(&format!("{}(", d.name)), "{src}\n{}", dec.script);
        }
    }

    #[test]
    fn every_trigger_with_every_option_round_trips() {
        for d in crate::triggers::all() {
            let mut args = vec!["0".to_string(), "0".to_string()];
            let mut named = Vec::new();
            for a in d.args {
                let v = match a.kind {
                    K::Str => "\"1.2\"",
                    K::Bool => "true",
                    K::Num => "1",
                };
                if a.optional {
                    named.push(format!("{} = {v}", a.name));
                } else {
                    args.push(v.to_string());
                }
            }
            args.extend(named);
            let src = format!("{}({})", d.name, args.join(", "));
            let made = crate::run(&src).unwrap_or_else(|e| panic!("{src}: {e}"));
            let records: Vec<String> = made.objects.iter().map(|o| o.to_string()).collect();
            let dec = decompile(&records, "t");
            assert!(dec.report.verified, "{src}\n{}", dec.script);
            assert_eq!(dec.report.skipped, 0, "{src}\n{}", dec.script);
        }
    }

    #[test]
    fn script_output_is_stable_and_commented() {
        let d = decompile(&recs(&["1,1,2,15,3,15"]), "Sample");
        assert!(d.script.starts_with("// Decompiled from Sample (1 objects)."), "{}", d.script);
        let empty = decompile(&[], "");
        assert!(empty.report.verified);
        assert!(empty.script.contains("a level"));
    }

    #[test]
    fn whole_float_values_are_numbers_not_text() {
        // levels saved by some tools write 180.0 where the game writes 180
        let d = decompile(&recs(&["1,8,2,180.0,3,315.0,6,90.0,128,0.9,129,0.9"]), "t");
        assert!(d.report.verified, "{}", d.script);
        assert!(d.script.contains("block(\"spike\", 180, 315)"), "{}", d.script);
        assert!(d.script.contains("set_rotation(o0, 90)"), "{}", d.script);
        assert!(!d.script.contains("\"180.0\""), "{}", d.script);
        // but group lists are text: 5.10 is groups 5 and 10, never the number 5.1
        let d = decompile(&recs(&["1,8,2,0,3,0,57,5.10"]), "t");
        assert!(d.report.verified && d.script.contains("add_group(o0, 10)"), "{}", d.script);
        assert!(!same_value(57, "5.10", "5.1"));
        assert!(same_value(2, "180.0", "180"));
        assert!(!same_value(2, "180.5", "180"));
    }

    #[test]
    fn start_position_text_keys_round_trip() {
        let rec = "1,31,2,2745,3,75,155,3,36,1,kA2,0,kA3,1,kA9,1,kA14,";
        let d = decompile(&recs(&[rec]), "t");
        assert!(d.report.verified, "{}", d.script);
        assert_eq!(d.report.skipped, 0, "{}", d.script);
        assert!(d.script.contains("\"kA2\""), "{}", d.script);
        let out = crate::run(&d.script).unwrap();
        assert_eq!(out.objects[0].props.get(&(KA_BASE + 3)).map(String::as_str), Some("1"));
        // and the record is written back with the text keys
        assert!(out.objects[0].to_string().contains("kA9,1"), "{}", out.objects[0]);
    }

    #[test]
    fn repeated_properties_keep_the_last_value() {
        let d = decompile(&recs(&["1,901,2,0,3,0,36,1,51,3,394,1,28,5,394,1,512,0.6,512,0"]), "t");
        assert!(d.report.verified, "{}", d.script);
        assert_eq!(d.report.repeated, 1);
        let out = crate::run(&d.script).unwrap();
        assert_eq!(out.objects[0].props.get(&512).map(String::as_str), Some("0"));
        assert!(d.report.summary().contains("repeated a property"));
    }

    #[test]
    fn every_named_object_decompiles_to_block() {
        // any object the community tables name becomes block("name", x, y), not obj(id, ...)
        let (id, name) = blocks::all_named()
            .into_iter()
            .find(|(id, n)| *id > 1000 && crate::triggers::find_id(*id).is_none() && blocks::find(n).is_none())
            .unwrap();
        let d = decompile(&recs(&[&format!("1,{id},2,30,3,45,57,7")]), "t");
        assert!(d.report.verified, "{}", d.script);
        assert!(d.script.contains(&format!("block(\"{name}\", 30, 45)")), "{}", d.script);
        assert_eq!(d.report.generic + d.report.raw, 0, "{}", d.script);
    }
}

