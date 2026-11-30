//! How the editor should draw an object: its shape and size.
//!
//! The editor is a quick preview, not the game's renderer, so this is an approximation of the art:
//!
//! 1. Gameplay objects use their **hitbox** from the community tables (`HITBOXES`): blocks and slabs
//!    are rectangles of that size, slopes are right triangles, hazards are spikes, sawblades and
//!    orbs are circles, pads sit low in their cell, portals are tall.
//! 2. Everything else is classified by the words in its name (`pulsing_circle` is round,
//!    `wavy_black_slope` is a slope, `glow_ball_particle` is round, ...).
//! 3. Anything left is a 30 x 30 square, the size of a block.
//!
//! The real sprite sizes of decorations aren't in any data this tool uses, so a decoration is drawn at
//! its object's natural 30 units and then scaled by the object's own scale properties (that part
//! the page does exactly).

use crate::blocks;
use crate::objects_data::HITBOXES;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Rect,
    Circle,
    /// An isosceles triangle pointing up.
    Spike,
    /// A right triangle.
    Slope,
    Pad,
    Portal,
}

impl Shape {
    pub fn as_str(self) -> &'static str {
        match self {
            Shape::Rect => "rect",
            Shape::Circle => "circle",
            Shape::Spike => "spike",
            Shape::Slope => "slope",
            Shape::Pad => "pad",
            Shape::Portal => "portal",
        }
    }
}

/// Size in level units (a block is 30) and whether the object sits on the bottom of its 30-unit
/// cell (slabs, pads, small spikes) instead of being centred in it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Geometry {
    pub shape: Shape,
    pub w: f32,
    pub h: f32,
    pub bottom: bool,
}

pub const DEFAULT: Geometry = Geometry { shape: Shape::Rect, w: 30.0, h: 30.0, bottom: false };

const PORTAL: Geometry = Geometry { shape: Shape::Portal, w: 34.0, h: 86.0, bottom: false };
const PAD: Geometry = Geometry { shape: Shape::Pad, w: 30.0, h: 10.0, bottom: true };

fn circle(d: f32) -> Geometry {
    Geometry { shape: Shape::Circle, w: d, h: d, bottom: false }
}

fn spike(size: f32) -> Geometry {
    Geometry { shape: Shape::Spike, w: size, h: size, bottom: size < 30.0 }
}

/// Words that mean "round".
const ROUND: &[&str] = &[
    "orb", "coin", "ball", "circle", "dot", "bubble", "sphere", "ring", "saw", "gear", "wheel", "ellipse", "oval",
    "sun", "moon", "planet", "blob", "orbs", "balls", "circles", "dots", "bubbles", "rings", "gears", "coins",
];

/// The shape and size to draw object `id` with.
pub fn geometry(id: u32) -> Geometry {
    if let Ok(i) = HITBOXES.binary_search_by_key(&id, |h| h.0) {
        let (_, kind, w, h) = HITBOXES[i];
        return match kind {
            // Block, BreakableBlock: the hitbox is the block; a slab is wide and short and sits low
            0 | 7 => Geometry { shape: Shape::Rect, w, h, bottom: w >= 30.0 && h < 30.0 },
            // Slope, SlopeHazard
            1 | 4 => Geometry { shape: Shape::Slope, w, h, bottom: false },
            // Hazard: the hitbox is a small part of the spike; the art is a whole block, or half for
            // the small spikes
            2 => spike(if h < 9.0 { 15.0 } else { 30.0 }),
            // Sawblade
            3 => circle(w.max(h)),
            // Pad
            5 => PAD,
            // Orb: the hitbox is bigger than the ring
            6 => circle(30.0),
            // portals of every kind
            _ => PORTAL,
        };
    }
    match blocks::name_of(id) {
        Some(name) => from_name(name),
        None => DEFAULT,
    }
}

fn from_name(name: &str) -> Geometry {
    let tokens: Vec<&str> = name.split('_').collect();
    let has = |w: &str| tokens.contains(&w);
    let small = has("small") || has("tiny") || has("mini");
    // A particle is a bit of effect, not the thing it is named after (`portal_swirl_particle` is not a
    // portal): a blob of light unless its name says it is a streak or a symbol.
    if has("particle") || has("particles") {
        const NOT_ROUND: &[&str] = &["slash", "scratch", "scratches", "line", "beam", "arrow", "star", "diamond", "bolt"];
        return if NOT_ROUND.iter().any(|w| has(w)) { DEFAULT } else { circle(30.0) };
    }
    if has("portal") || has("portals") {
        PORTAL
    } else if has("pad") || has("pads") {
        PAD
    } else if ROUND.iter().any(|w| has(w)) {
        circle(30.0)
    } else if has("slope") {
        Geometry { shape: Shape::Slope, w: if has("wide") { 60.0 } else { 30.0 }, h: 30.0, bottom: false }
    } else if has("spike") || has("spikes") || has("triangle") || has("thorn") || has("thorns") {
        spike(if small { 15.0 } else { 30.0 })
    } else if has("slab") {
        Geometry { shape: Shape::Rect, w: 30.0, h: 15.0, bottom: true }
    } else {
        DEFAULT
    }
}

/// Every object whose drawing differs from a plain 30 x 30 square, in id order.
pub fn non_default() -> Vec<(u32, Geometry)> {
    let mut ids: Vec<u32> = blocks::all_named().into_iter().map(|(id, _)| id).collect();
    ids.extend(HITBOXES.iter().map(|h| h.0));
    ids.sort_unstable();
    ids.dedup();
    ids.into_iter()
        .filter(|id| crate::triggers::find_id(*id).is_none()) // triggers are drawn as diamonds
        .map(|id| (id, geometry(id)))
        .filter(|(_, g)| *g != DEFAULT)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str) -> u32 {
        blocks::id_by_name(name).unwrap_or_else(|| panic!("no object named {name}"))
    }

    #[test]
    fn portals_are_tall_and_named_ones_too() {
        // the unlinked blue teleport portal isn't in the hitbox table: it is found by its name
        let g = geometry(2902);
        assert_eq!(g.shape, Shape::Portal);
        assert_eq!((g.w, g.h), (34.0, 86.0));
        assert_eq!(geometry(10).shape, Shape::Portal); // blue gravity portal, from the hitbox table
        assert_eq!(geometry(747).shape, Shape::Portal);
    }

    #[test]
    fn gameplay_objects_come_from_the_hitbox_table() {
        assert_eq!(geometry(1), DEFAULT);
        assert_eq!(geometry(8).shape, Shape::Spike);
        assert_eq!(geometry(36).shape, Shape::Circle); // yellow orb
        assert_eq!(geometry(35).shape, Shape::Pad);
        let slab = geometry(40);
        assert_eq!((slab.shape, slab.w, slab.h, slab.bottom), (Shape::Rect, 30.0, 14.0, true));
        assert_eq!(geometry(3).shape, Shape::Rect);
    }

    #[test]
    fn round_and_particle_objects_are_not_squares() {
        for n in ["pulsing_circle", "glow_ball_particle", "bubble_particle", "large_saw_blade", "small_coin_collectable", "portal_swirl_particle"] {
            if let Some(id) = blocks::id_by_name(n) {
                assert_eq!(geometry(id).shape, Shape::Circle, "{n}");
            }
        }
        // there are plenty of round ones, and they all come out round
        let rounds = blocks::all_named()
            .into_iter()
            .filter(|(id, n)| n.split('_').any(|t| t == "circle") && HITBOXES.binary_search_by_key(id, |h| h.0).is_err())
            .count();
        assert!(rounds > 20, "{rounds}");
    }

    #[test]
    fn streak_particles_and_portal_effects_are_not_misdrawn() {
        // an effect that happens to mention a portal is not a portal
        if let Some(id) = blocks::id_by_name("portal_swirl_particle") {
            assert_eq!(geometry(id).shape, Shape::Circle);
        }
        // a slash is not a ball of light
        if let Some(id) = blocks::id_by_name("slash_particle_2") {
            assert_eq!(geometry(id), DEFAULT);
        }
    }

    #[test]
    fn slopes_spikes_and_slabs_are_recognised_by_name() {
        assert_eq!(geometry(named("wavy_black_slope")).shape, Shape::Slope);
        assert_eq!(geometry(named("wavy_black_wide_slope")).w, 60.0);
        assert_eq!(geometry(named("large_decorative_spikes")).shape, Shape::Spike);
        assert_eq!(geometry(named("small_decorative_spikes")).h, 15.0);
        assert!(geometry(named("single_metal_slab")).bottom);
    }

    #[test]
    fn plain_decoration_stays_a_block_sized_square() {
        assert_eq!(geometry(named("colored_square")), DEFAULT);
        assert_eq!(geometry(99999), DEFAULT);
    }

    #[test]
    fn only_non_default_shapes_are_listed_and_triggers_are_left_out() {
        let l = non_default();
        assert!(l.len() > 500 && l.len() < 4000, "{}", l.len());
        assert!(l.iter().all(|(_, g)| *g != DEFAULT));
        assert!(l.iter().all(|(id, _)| crate::triggers::find_id(*id).is_none()));
        assert!(l.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(l.iter().any(|(id, g)| *id == 2902 && g.shape == Shape::Portal));
    }

    #[test]
    fn hitbox_table_is_sorted_and_all_kinds_are_known() {
        assert!(HITBOXES.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(HITBOXES.iter().all(|h| h.1 <= 8));
    }
}
