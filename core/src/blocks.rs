//! A catalog of named building blocks and gameplay objects.
//!
//! Scripts can use them three ways:
//!   block("spike", x, y)        by name
//!   obj(B_SPIKE, x, y)          by constant (every entry is available as B_<NAME>)
//!   rect(B_BASIC, x, y, 4, 3)   fill a grid of them
//!
//! IDs were checked against the GD Info Explorer object list. `gdl blocks` prints this table.

pub struct Block {
    pub name: &'static str,
    pub id: u32,
    pub category: &'static str,
}

const fn b(name: &'static str, id: u32, category: &'static str) -> Block {
    Block { name, id, category }
}

pub static BLOCKS: &[Block] = &[
    // ---- solid blocks: one full set per theme (square, edge, corners, fill, pillars)
    b("basic", 1, "block"),
    b("grid_top", 2, "block"),
    b("grid_outer_corner", 3, "block"),
    b("grid_inner_corner", 4, "block"),
    b("grid_inner", 5, "block"),
    b("grid_top_pillar", 6, "block"),
    b("grid_pillar", 7, "block"),
    b("grid", 83, "block"),
    b("cross", 69, "block"),
    b("bevel", 70, "block"),
    b("bevel_outer_corner", 71, "block"),
    b("bevel_inner_corner", 72, "block"),
    b("bevel_inner", 73, "block"),
    b("bevel_top_pillar", 74, "block"),
    b("bevel_pillar", 75, "block"),
    b("mech", 76, "block"),
    b("mech_top", 77, "block"),
    b("mech_outer_corner", 78, "block"),
    b("mech_inner", 80, "block"),
    b("mech_top_pillar", 81, "block"),
    b("mech_pillar", 82, "block"),
    b("black", 90, "block"),
    b("black_top", 91, "block"),
    b("black_outer_corner", 92, "block"),
    b("black_inner_corner", 93, "block"),
    b("black_inner", 94, "block"),
    b("black_top_pillar", 95, "block"),
    b("black_pillar", 96, "block"),
    b("brick", 116, "block"),
    b("brick_top", 117, "block"),
    b("brick_outer_corner", 118, "block"),
    b("brick_inner_corner", 119, "block"),
    b("brick_inner", 120, "block"),
    b("brick_top_pillar", 121, "block"),
    b("brick_pillar", 122, "block"),
    b("breakable_brick", 143, "block"),
    b("invisible", 146, "block"),
    // ---- slabs
    b("slab", 40, "slab"),
    b("wavy_slab", 62, "slab"),
    b("wavy_slab_outer_corner", 63, "slab"),
    b("wavy_slab_inner_corner", 64, "slab"),
    b("wavy_slab_right_edge", 65, "slab"),
    b("wavy_slab_left_edge", 66, "slab"),
    b("wavy_single_slab", 68, "slab"),
    b("invisible_slab", 147, "slab"),
    // ---- hazards
    b("spike", 8, "hazard"),
    b("half_spike", 39, "hazard"),
    b("small_spike", 103, "hazard"),
    b("invisible_spike", 144, "hazard"),
    b("small_invisible_spike", 145, "hazard"),
    b("pit", 9, "hazard"),
    b("wavy_pit", 61, "hazard"),
    b("thorn_pit", 135, "hazard"),
    b("saw_large", 88, "hazard"),
    b("saw_medium", 89, "hazard"),
    b("saw_small", 98, "hazard"),
    // ---- pads and orbs
    b("yellow_pad", 35, "pad"),
    b("pink_pad", 140, "pad"),
    b("blue_pad", 67, "pad"),
    b("yellow_orb", 36, "orb"),
    b("pink_orb", 141, "orb"),
    b("blue_orb", 84, "orb"),
    // ---- portals
    b("gravity_down_portal", 10, "portal"),
    b("gravity_up_portal", 11, "portal"),
    b("cube_portal", 12, "portal"),
    b("ship_portal", 13, "portal"),
    b("ball_portal", 47, "portal"),
    b("ufo_portal", 111, "portal"),
    b("mirror_on_portal", 45, "portal"),
    b("mirror_off_portal", 46, "portal"),
    b("normal_size_portal", 99, "portal"),
    b("mini_size_portal", 101, "portal"),
    b("wave_portal", 660, "portal"),
    b("robot_portal", 745, "portal"),
    b("spider_portal", 1331, "portal"),
    b("dual_portal", 286, "portal"),
    b("exit_dual_portal", 287, "portal"),
    b("speed_slow", 200, "portal"),
    b("speed_normal", 201, "portal"),
    b("speed_fast", 202, "portal"),
    b("speed_faster", 203, "portal"),
    b("speed_fastest", 1334, "portal"),
    b("user_coin", 1329, "misc"),
    // ---- decoration
    b("chain_tall", 41, "decor"),
    b("chain_small", 110, "decor"),
    b("gear_large", 85, "decor"),
    b("gear_medium", 86, "decor"),
    b("gear_small", 87, "decor"),
    b("cloud_large", 130, "decor"),
    b("cloud_medium", 129, "decor"),
    b("cloud_small", 131, "decor"),
    b("start_pos", 31, "misc"),
];

pub fn find(name: &str) -> Option<&'static Block> {
    BLOCKS.iter().find(|b| b.name == name)
}

struct Index {
    by_name: std::collections::HashMap<&'static str, u32>,
    by_const: std::collections::HashMap<String, u32>,
    by_id: std::collections::HashMap<u32, &'static str>,
}

fn index() -> &'static Index {
    static INDEX: std::sync::OnceLock<Index> = std::sync::OnceLock::new();
    INDEX.get_or_init(|| {
        let mut ix = Index { by_name: Default::default(), by_const: Default::default(), by_id: Default::default() };
        // hand-written names first, so they win over generated ones
        let all = BLOCKS
            .iter()
            .map(|b| (b.id, b.name))
            .chain(crate::objects_data::OBJECT_NAMES.iter().copied());
        for (id, name) in all {
            ix.by_name.entry(name).or_insert(id);
            ix.by_const.entry(name.to_uppercase()).or_insert(id);
            ix.by_id.entry(id).or_insert(name);
        }
        ix
    })
}

/// The object id for a name given to `block("name", x, y)`: the hand-written catalog first, then
/// every object the community tables name.
pub fn id_by_name(name: &str) -> Option<u32> {
    index().by_name.get(name).copied()
}

/// The object id for the upper-case form of a name (the part after `B_`).
pub fn id_for_constant(upper: &str) -> Option<u32> {
    index().by_const.get(upper).copied()
}

/// A script name for an object id, if one is known.
pub fn name_of(id: u32) -> Option<&'static str> {
    index().by_id.get(&id).copied()
}

/// Every named object `(id, name)` in id order: the catalog plus the generated names.
pub fn all_named() -> Vec<(u32, &'static str)> {
    let ix = index();
    let mut v: Vec<(u32, &'static str)> = ix.by_id.iter().map(|(i, n)| (*i, *n)).collect();
    v.sort();
    v
}

/// Plain-text table for `gdl blocks`.
pub fn table() -> String {
    let mut s = format!("{:<26} {:>5}  {}\n", "name (B_<NAME>)", "id", "category");
    for b in BLOCKS {
        s.push_str(&format!("{:<26} {:>5}  {}\n", b.name, b.id, b.category));
    }
    s
}

/// Every object the tool can name: the hand-written catalog plus the community names. `gdl blocks --all`.
pub fn table_all() -> String {
    let mut s = format!("{:<46} {:>5}  {}\n", "name (B_<NAME>)", "id", "");
    for (id, name) in all_named() {
        let note = if find(name).is_some() { "" } else { "generated" };
        s.push_str(&format!("{:<46} {:>5}  {}\n", name, id, note));
    }
    s
}

/// Generates `docs/OBJECTS.md`, the full list of object names. A test keeps the committed file in sync.
pub fn objects_markdown() -> String {
    let named = all_named();
    let mut s = String::from("# Object names\n\n");
    s.push_str("<!-- Generated by `gdl docs objects`. Do not edit by hand. -->\n\n");
    s.push_str(&format!(
        "Every object below can be placed with `block(\"name\", x, y)` or `obj(B_NAME, x, y)`, and the names \
         are what `gdl convert` writes when it turns a level into code. There are {} names: the ones in \
         [BLOCKS.md](BLOCKS.md) are written by hand, the rest come from community data tables (see \
         [NOTICE.md](../NOTICE.md)). Triggers have their own call syntax, see [TRIGGERS.md](TRIGGERS.md). \
         Objects the community data does not name are still available by number: `obj(id, x, y)`.\n\n",
        named.len()
    ));
    s.push_str("| id | name | |\n|---:|---|---|\n");
    for (id, name) in named {
        let note = if find(name).is_some() { "hand-written" } else { "" };
        s.push_str(&format!("| {id} | `{name}` | {note} |\n"));
    }
    s
}

/// Generates `docs/BLOCKS.md`. A test keeps the committed file in sync with the table.
pub fn markdown() -> String {
    let mut s = String::from("# Block reference\n\n");
    s.push_str("<!-- Generated by `gdl docs blocks`. Do not edit by hand. -->\n\n");
    s.push_str(
        "Use a block three ways:\n\n```\nblock(\"spike\", 45, 15)        // by name\nobj(B_SPIKE, 45, 15)          // by constant (every name is also B_<NAME> in capitals)\nrect(B_BASIC, 15, 15, 4, 3)   // fill a 4x3 grid, 30 units apart\n```\n\n",
    );
    s.push_str("This is the hand-written list. **Every object the community data names (about 3,900 of them) also works**: see [OBJECTS.md](OBJECTS.md), or run `gdl blocks --all`. Anything else: `obj(id, x, y)` takes any object id.\n");
    let mut cat = "";
    for b in BLOCKS {
        if b.category != cat {
            cat = b.category;
            s.push_str(&format!("\n## {cat}\n\n| name | constant | id |\n|---|---|---|\n"));
        }
        s.push_str(&format!("| `{}` | `B_{}` | {} |\n", b.name, b.name.to_uppercase(), b.id));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn committed_docs_match_the_table() {
        assert_eq!(
            include_str!("../../docs/BLOCKS.md"),
            markdown(),
            "docs/BLOCKS.md is out of date: run `cargo run -p gdl -- docs blocks > docs/BLOCKS.md`"
        );
    }

    #[test]
    fn names_and_ids_are_unique() {
        for (i, a) in BLOCKS.iter().enumerate() {
            for o in &BLOCKS[..i] {
                assert_ne!(a.name, o.name, "duplicate name");
                assert_ne!(a.id, o.id, "duplicate id {} ({} / {})", a.id, a.name, o.name);
            }
        }
    }

    #[test]
    fn generated_names_are_unique_and_do_not_clash_with_the_catalog() {
        let named = all_named();
        let mut names = std::collections::HashSet::new();
        for (id, n) in &named {
            assert!(names.insert(*n), "name '{n}' (id {id}) is used twice");
            assert_eq!(id_by_name(n), Some(*id));
            assert_eq!(id_for_constant(&n.to_uppercase()), Some(*id));
            assert!(n.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'), "{n}");
        }
        // hand-written names win, and every catalog entry is still reachable
        for b in BLOCKS {
            assert_eq!(id_by_name(b.name), Some(b.id));
            assert_eq!(name_of(b.id), Some(b.name));
        }
        // the generated list is sorted by id and has thousands of entries
        let g = crate::objects_data::OBJECT_NAMES;
        assert!(g.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(named.len() > 3000, "{}", named.len());
    }

    #[test]
    fn committed_object_list_matches() {
        let committed = include_str!("../../docs/OBJECTS.md");
        assert_eq!(
            committed,
            objects_markdown(),
            "docs/OBJECTS.md is out of date: run `cargo run -p gdl -- docs objects > docs/OBJECTS.md`"
        );
    }
}
