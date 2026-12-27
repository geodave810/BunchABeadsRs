//! Wire rings: a band of wire made round a ring mandrel, in five
//! traditional forms:
//!
//! * **Bead ring**: a bead on top, each end of the wire going round the
//!   mandrel the opposite way, then coiled round the band beside the bead.
//! * **Spiral top**: the same band without a bead; each end coiled twice
//!   beside the top, then rolled into a flat spiral lying on top.
//! * **Wrapped stone**: a cabochon on top of the band, held by the two ends
//!   crossing over its ends (front and back), then coiled beside it.
//! * **Twisted band**: two wires twisted together, bent round, the ends
//!   overlapping at the top and each coiled round the band on the other side.
//! * **Coiled band**: a core of one or more turns, bound all the way round
//!   with thin wire.
//!
//! Bangles and cuffs (see `bangle.rs`) are made on the same tab and share
//! these settings, sized from the wrist instead of a ring size.
//!
//! Everything is drawn in 3D (the same model and drawing as Stone Wraps'
//! Turn it in 3D), so the picture and Show Me How can be turned round.
//! Millimetres; the finger runs along z (towards you), y is down, the top of
//! the ring is at the top (-y).

use crate::beadmaker::PRESETS;
use crate::stone::{coil3, norm3, Body, Scene3d, StoneMesh, StoneShape, StoneWrap, Tube, View3d};
use crate::wire::{gauge_mm, Metal, WireReport};
use std::f64::consts::{PI, TAU};

/// The five kinds of wire ring, four bangles and four cuffs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RingStyle {
    #[default]
    Bead,
    Spiral,
    Stone,
    Twisted,
    Coiled,
    Triquetra,
    CelticWeave,
    BraidedRing,
    BundledBangle,
    TwistedBangle,
    BeadedBangle,
    SlidingBangle,
    WovenCuff,
    StoneCuff,
    ScrollCuff,
    BeadedCuff,
    BraidedCuff,
    CelticCuff,
}

impl RingStyle {
    pub const RINGS: [RingStyle; 8] = [
        RingStyle::Bead,
        RingStyle::Spiral,
        RingStyle::Stone,
        RingStyle::Twisted,
        RingStyle::Coiled,
        RingStyle::Triquetra,
        RingStyle::CelticWeave,
        RingStyle::BraidedRing,
    ];
    pub const BANGLES: [RingStyle; 4] = [
        RingStyle::BundledBangle,
        RingStyle::TwistedBangle,
        RingStyle::BeadedBangle,
        RingStyle::SlidingBangle,
    ];
    pub const CUFFS: [RingStyle; 6] = [
        RingStyle::WovenCuff,
        RingStyle::StoneCuff,
        RingStyle::ScrollCuff,
        RingStyle::BeadedCuff,
        RingStyle::BraidedCuff,
        RingStyle::CelticCuff,
    ];
    pub const ALL: [RingStyle; 18] = [
        RingStyle::Bead,
        RingStyle::Spiral,
        RingStyle::Stone,
        RingStyle::Twisted,
        RingStyle::Coiled,
        RingStyle::Triquetra,
        RingStyle::CelticWeave,
        RingStyle::BraidedRing,
        RingStyle::BundledBangle,
        RingStyle::TwistedBangle,
        RingStyle::BeadedBangle,
        RingStyle::SlidingBangle,
        RingStyle::WovenCuff,
        RingStyle::StoneCuff,
        RingStyle::ScrollCuff,
        RingStyle::BeadedCuff,
        RingStyle::BraidedCuff,
        RingStyle::CelticCuff,
    ];
    pub fn is_bangle(self) -> bool {
        RingStyle::BANGLES.contains(&self)
    }
    pub fn is_cuff(self) -> bool {
        RingStyle::CUFFS.contains(&self)
    }
    /// A bangle or a cuff (sized from the wrist), not a ring.
    /// Made of parts that can each be a different metal: the braids and
    /// Celtic weaves.
    pub fn can_mix(self) -> bool {
        matches!(
            self,
            RingStyle::BraidedRing | RingStyle::BraidedCuff | RingStyle::CelticWeave | RingStyle::CelticCuff
        )
    }
    /// What the parts are called, when each can be its own metal: the
    /// first (in the shared metal), second and third.
    pub fn mix_parts(self) -> [&'static str; 3] {
        match self {
            RingStyle::CelticWeave | RingStyle::CelticCuff => ["First wave wire", "Second wave wire", "Edges"],
            _ => ["First strand", "Second strand", "Third strand"],
        }
    }
    pub fn is_bracelet(self) -> bool {
        self.is_bangle() || self.is_cuff()
    }
    /// Made by the bangle and cuff code (`bangle.rs`): the bracelets, and the
    /// Celtic weave ring, woven flat like a cuff.
    pub(crate) fn uses_strip(self) -> bool {
        self.is_bracelet() || matches!(self, RingStyle::CelticWeave | RingStyle::BraidedRing)
    }
    pub fn label(self) -> &'static str {
        match self {
            RingStyle::Bead => "Bead ring",
            RingStyle::Spiral => "Spiral top ring",
            RingStyle::Stone => "Wrapped stone ring",
            RingStyle::Twisted => "Twisted band",
            RingStyle::Coiled => "Coiled band",
            RingStyle::Triquetra => "Triquetra knot ring",
            RingStyle::CelticWeave => "Celtic weave ring",
            RingStyle::BraidedRing => "Braided ring",
            RingStyle::BundledBangle => "Bundled bangle",
            RingStyle::TwistedBangle => "Twisted bangle",
            RingStyle::BeadedBangle => "Beaded bangle",
            RingStyle::SlidingBangle => "Adjustable sliding bangle",
            RingStyle::WovenCuff => "Woven cuff",
            RingStyle::StoneCuff => "Stone cuff",
            RingStyle::ScrollCuff => "Scroll-end cuff",
            RingStyle::BeadedCuff => "Beaded cuff",
            RingStyle::BraidedCuff => "Braided cuff",
            RingStyle::CelticCuff => "Celtic weave cuff",
        }
    }
    fn key(self) -> &'static str {
        match self {
            RingStyle::Bead => "bead",
            RingStyle::Spiral => "spiral",
            RingStyle::Stone => "stone",
            RingStyle::Twisted => "twisted",
            RingStyle::Coiled => "coiled",
            RingStyle::Triquetra => "triquetra",
            RingStyle::CelticWeave => "celtic_weave",
            RingStyle::BraidedRing => "braided_ring",
            RingStyle::BundledBangle => "bundled_bangle",
            RingStyle::TwistedBangle => "twisted_bangle",
            RingStyle::BeadedBangle => "beaded_bangle",
            RingStyle::SlidingBangle => "sliding_bangle",
            RingStyle::WovenCuff => "woven_cuff",
            RingStyle::StoneCuff => "stone_cuff",
            RingStyle::ScrollCuff => "scroll_cuff",
            RingStyle::BeadedCuff => "beaded_cuff",
            RingStyle::BraidedCuff => "braided_cuff",
            RingStyle::CelticCuff => "celtic_cuff",
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            RingStyle::Bead => "A bead on top. Each end of the wire goes round the mandrel the opposite way, then is coiled round the band beside the bead.",
            RingStyle::Spiral => "No bead: each end is coiled twice beside the top, then rolled into a flat spiral lying on top of the ring.",
            RingStyle::Stone => "A cabochon on top of the band, held by the two ends crossing over its far and near ends, then coiled round the band beside it.",
            RingStyle::Twisted => "Two wires twisted together and bent round the mandrel; the ends overlap at the top and each is coiled round the band on the other side.",
            RingStyle::Coiled => "A core of wire round the mandrel, bound all the way round with thin wire coiled tightly side by side.",
            RingStyle::Triquetra => "A wrapped band with a trinity knot on top: one wire bent into three interlaced loops, held down by the band's ends coiled round it.",
            RingStyle::BraidedRing => "Three strands of wire plaited over and under each other, bent round so the ends meet underneath, the join covered with a coil of thin wire.",
            RingStyle::CelticWeave => "Two wires crossing over and under each other in a wave, their loops tucked under twisted wire edges. Woven flat, then bent round.",
            RingStyle::BundledBangle => "Several heavy wires side by side, bent round together and held with bands of thin wire coiled round them; the widest band covers the join.",
            RingStyle::TwistedBangle => "Two heavy wires twisted together and bent round the mandrel; the ends overlap at the top and each is coiled round the band on the other side.",
            RingStyle::BeadedBangle => "Beads on one heavy wire, closed at the top with a doubled hook through a wrapped loop.",
            RingStyle::SlidingBangle => "One wire bent round one and a bit times; each end is coiled round the other wire, so the coils slide and it opens to go over the hand.",
            RingStyle::WovenCuff => "A frame wire bent back and forth into rows, with thin wire woven round each row in turn all along it, then bent to shape.",
            RingStyle::StoneCuff => "A cabochon in the middle of a bundle of wires: the outer wires go round its edge, thin wire over its ends holds it, and coils bind the bundle.",
            RingStyle::ScrollCuff => "A bundle of heavy wires bound with thin wire; at each end the wires spread apart and roll into open spirals lying flat.",
            RingStyle::BraidedCuff => "Three strands of wires plaited over and under each other, gathered and bound with thin wire at the ends.",
            RingStyle::CelticCuff => "Two heavy wires crossing over and under each other in a wave, their loops tucked under twisted wire edges, bound at the ends.",
            RingStyle::BeadedCuff => "A row of beads between the two sides of a long wire frame, held by thin wire through each bead and coiled along the sides.",
        }
    }
}

/// Wires lying side by side in the band, centre to centre, in wire
/// thicknesses (pressed together, as they are on the mandrel).
pub(crate) const LANE: f64 = 0.95;

/// Smooths a path (corner cutting, a few times), keeping its ends.
pub(crate) fn smooth3(p: &[[f64; 3]], times: usize) -> Vec<[f64; 3]> {
    let mut v = p.to_vec();
    for _ in 0..times {
        if v.len() < 3 {
            break;
        }
        let mut out = vec![v[0]];
        for w in v.windows(2) {
            let (a, b) = (w[0], w[1]);
            out.push([
                0.75 * a[0] + 0.25 * b[0],
                0.75 * a[1] + 0.25 * b[1],
                0.75 * a[2] + 0.25 * b[2],
            ]);
            out.push([
                0.25 * a[0] + 0.75 * b[0],
                0.25 * a[1] + 0.75 * b[1],
                0.25 * a[2] + 0.75 * b[2],
            ]);
        }
        out.push(*v.last().unwrap());
        v = out;
    }
    v
}

/// US ring size to the inside diameter, mm (size 7 is 17.3 mm).
pub fn size_mm(us: f64) -> f64 {
    11.63 + 0.8128 * us
}

/// A wire ring's settings. The metal is shared with Wire Links.
#[derive(Clone, Debug, PartialEq)]
pub struct WireRing {
    pub style: RingStyle,
    /// US ring size (3 to 15, in quarter sizes).
    pub size: f64,
    /// The band wire (round, half hard), and turns of it each way round.
    pub gauge: u32,
    pub turns: u32,
    /// Turns of each coil beside the top.
    pub coil_turns: u32,
    /// The thin wire of a coiled band.
    pub coil_gauge: u32,
    /// The bead on a bead ring: size and colour (a Bead Maker look).
    pub bead_mm: f64,
    pub look: usize,
    /// Spiral top: each spiral's size.
    pub spiral_mm: f64,
    /// Twisted band: one twist every this many mm.
    pub twist_mm: f64,
    /// Wrapped stone: its shape, size (across, and along the finger),
    /// thickness and look, as on the Stone Wraps tab.
    pub stone: StoneWrap,
    /// Bangles and cuffs: the wrist measurement, inches.
    pub wrist_in: f64,
    /// Bangles and cuffs: how many heavy wires side by side (or rows of a
    /// woven cuff's frame).
    pub wires: u32,
    /// Bundled bangle: how many bands of thin wire.
    pub bands: u32,
    /// Triquetra: the knot's size across, mm.
    pub knot_mm: f64,
    /// Celtic weave: the band's width, mm.
    pub weave_mm: f64,
    /// Celtic weave: how many loops (times the wires cross in the middle);
    /// 0 picks them to suit the width. Even on a ring.
    pub loops: u32,
    /// Braids and Celtic weaves: each part its own metal (a braid's second
    /// and third strands; a weave's second wave wire, and its edges).
    pub mixed: bool,
    pub metal2: Metal,
    pub metal3: Metal,
}

impl Default for WireRing {
    fn default() -> Self {
        WireRing {
            style: RingStyle::Bead,
            size: 7.0,
            gauge: 20,
            turns: 2,
            coil_turns: 5,
            coil_gauge: 26,
            bead_mm: 8.0,
            look: 5,
            spiral_mm: 7.0,
            twist_mm: 3.0,
            stone: StoneWrap {
                shape: StoneShape::Oval,
                width_mm: 10.0,
                height_mm: 14.0,
                thick_mm: 5.0,
                look: 8,
                ..StoneWrap::default()
            },
            wrist_in: 6.5,
            wires: 5,
            bands: 4,
            knot_mm: 11.0,
            weave_mm: 7.0,
            loops: 0,
            mixed: false,
            metal2: Metal::SterlingSilver,
            metal3: Metal::GoldFilled,
        }
    }
}

/// How far each part of the work has got (Show Me How).
#[derive(Clone, Copy, Debug)]
pub struct RingProgress {
    /// The mandrel shows (while it's being made).
    pub mandrel: bool,
    /// Keep one size for the view (an animation).
    pub fixed: bool,
    /// Twisted band: the twist (0-1) before it's bent round.
    pub twist: f64,
    /// The band going round the mandrel, 0-1.
    pub band: f64,
    /// The bead or stone in place, the ends over the stone, 0-1.
    pub top: f64,
    /// Coils beside the top (or along a coiled band), 0-1.
    pub coils: f64,
    /// Spirals rolled, 0-1.
    pub spiral: f64,
    /// Cuffs: bent from flat (0) round the mandrel (1).
    pub bend: f64,
    /// More coil bands after the first (bundled bangle), 0-1.
    pub more: f64,
    /// A woven or braided ring turned round on the mandrel, bringing its
    /// join from underneath to the top, 0-1.
    pub roll: f64,
}

impl RingProgress {
    pub fn done() -> Self {
        RingProgress {
            mandrel: false,
            fixed: false,
            twist: 1.0,
            band: 1.0,
            top: 1.0,
            coils: 1.0,
            spiral: 1.0,
            bend: 1.0,
            more: 1.0,
            roll: 0.0,
        }
    }
}

/// A point on a circle of radius `r` round the finger, `a` radians
/// clockwise from the top, `z` along the finger.
pub(crate) fn at(a: f64, r: f64, z: f64) -> [f64; 3] {
    [r * a.sin(), -r * a.cos(), z]
}
/// Which way the circle runs there (clockwise), and straight out.
pub(crate) fn along(a: f64) -> [f64; 3] {
    [a.cos(), a.sin(), 0.0]
}
pub(crate) fn out(a: f64) -> [f64; 3] {
    [a.sin(), -a.cos(), 0.0]
}

/// The first `frac` of a path (by length).
pub(crate) fn prefix3(p: &[[f64; 3]], frac: f64) -> Vec<[f64; 3]> {
    if frac >= 1.0 || p.len() < 2 {
        return p.to_vec();
    }
    let lens: Vec<f64> = p
        .windows(2)
        .map(|w| ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2) + (w[1][2] - w[0][2]).powi(2)).sqrt())
        .collect();
    let total: f64 = lens.iter().sum();
    let want = total * frac.max(0.0);
    let mut out = vec![p[0]];
    let mut s = 0.0;
    for (i, &l) in lens.iter().enumerate() {
        if s + l >= want {
            let t = if l > 0.0 { (want - s) / l } else { 0.0 };
            let (a, b) = (p[i], p[i + 1]);
            out.push([
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
            ]);
            return out;
        }
        s += l;
        out.push(p[i + 1]);
    }
    out
}

/// A loose end carried on from the tip of a part-made path, straight on.
pub(crate) fn tail(p: &[[f64; 3]], len: f64) -> Vec<[f64; 3]> {
    let n = p.len();
    if n < 2 || len <= 0.0 {
        return vec![];
    }
    let (a, b) = (p[n - 2], p[n - 1]);
    let d = norm3([b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
    vec![b, [b[0] + d[0] * len, b[1] + d[1] * len, b[2] + d[2] * len]]
}

/// Turns of thin wire round a curved band: from angle `a0` to `a1` (clockwise
/// from the top) round a bundle centred at radius `r`, reaching `ra` in and
/// out and `rb` along the finger.
fn coil_round(r: f64, a0: f64, a1: f64, ra: f64, rb: f64, d: f64) -> (Vec<[f64; 3]>, u32) {
    let arc = (a1 - a0).abs() * r;
    let turns = (arc / (1.1 * d)).floor().max(1.0) as u32;
    let n = turns as usize * 20;
    let pts = (0..=n)
        .map(|k| {
            let f = k as f64 / n as f64;
            let a = a0 + (a1 - a0) * f;
            let phi = f * turns as f64 * TAU;
            let rr = r + ra * phi.cos();
            let p = at(a, rr, rb * phi.sin());
            [p[0], p[1], p[2]]
        })
        .collect();
    (pts, turns)
}

/// The finished ring's measurements.
struct Geo {
    d: f64,
    /// The band's middle radius, and how far its wires spread along the finger (half).
    r: f64,
    half_w: f64,
    /// Where the coils beside the top start (angle from the top), each side.
    coil_a: f64,
}

impl WireRing {
    pub(crate) fn d(&self) -> f64 {
        gauge_mm(self.gauge)
    }
    pub fn inside_mm(&self) -> f64 {
        size_mm(self.size.clamp(3.0, 15.0))
    }

    /// Picks a style; moving between rings and bracelets, or between
    /// bracelet styles, also picks that style's usual wires.
    pub fn set_style(&mut self, style: RingStyle) {
        let was = self.style;
        self.style = style;
        if style == was {
            return;
        }
        // (gauge, thin gauge, coil turns, wires, bead mm)
        let (gauge, coil_gauge, coil_turns, wires, bead) = match style {
            RingStyle::Coiled => (20, 26, 5, 5, 8.0),
            RingStyle::Triquetra => (20, 26, 4, 5, 8.0),
            RingStyle::CelticWeave => (20, 24, 5, 5, 8.0),
            RingStyle::BraidedRing => (22, 26, 6, 2, 8.0),
            RingStyle::BundledBangle => (16, 22, 6, 5, 8.0),
            RingStyle::TwistedBangle => (16, 22, 5, 2, 8.0),
            RingStyle::BeadedBangle => (16, 22, 3, 1, 8.0),
            RingStyle::SlidingBangle => (16, 22, 3, 1, 8.0),
            RingStyle::WovenCuff => (18, 26, 4, 4, 8.0),
            RingStyle::StoneCuff => (18, 22, 6, 4, 8.0),
            RingStyle::ScrollCuff => (16, 22, 6, 3, 8.0),
            RingStyle::BeadedCuff => (18, 24, 2, 2, 6.0),
            RingStyle::BraidedCuff => (20, 22, 6, 3, 8.0),
            RingStyle::CelticCuff => (18, 22, 6, 2, 8.0),
            _ => (20, 26, 5, 5, 8.0),
        };
        self.gauge = gauge;
        self.coil_gauge = coil_gauge;
        self.coil_turns = coil_turns;
        self.wires = wires;
        self.bead_mm = bead;
        let d = WireRing::default();
        self.spiral_mm = if style == RingStyle::ScrollCuff { 8.0 } else { d.spiral_mm };
        self.twist_mm = match style {
            RingStyle::CelticWeave => 2.0,
            RingStyle::CelticCuff => 2.5,
            // 16 ga doesn't twist evenly much tighter.
            RingStyle::TwistedBangle => 4.0,
            _ => d.twist_mm,
        };
        self.weave_mm = if style == RingStyle::CelticCuff { 22.0 } else { d.weave_mm };
        self.loops = 0;
    }

    /// The size in words: a ring size, or the wrist and what that makes.
    pub fn size_text(&self) -> String {
        if self.style.is_bracelet() {
            self.bracelet_size_text()
        } else {
            let inside = self.inside_mm();
            format!("US size {} ({:.1} mm inside)", fmt_size(self.size), inside)
        }
    }
    fn geo(&self) -> Geo {
        let d = self.d();
        // A twisted pair is two wires thick.
        let r = self.inside_mm() / 2.0
            + if self.style == RingStyle::Twisted {
                1.05 * d
            } else {
                d / 2.0
            };
        let lanes = match self.style {
            RingStyle::Twisted => 2,
            RingStyle::Coiled => self.turns.clamp(1, 3),
            _ => 2 * self.turns.clamp(1, 3),
        } as f64;
        let half_w = (lanes - 1.0) / 2.0 * LANE * d;
        let top_half = match self.style {
            RingStyle::Bead => self.bead_mm.clamp(3.0, 14.0) / 2.0 + 0.6 + d,
            RingStyle::Stone => self.stone.width_mm.clamp(6.0, 25.0) / 2.0 + d,
            RingStyle::Spiral => 1.5 * d,
            // The coils hold the knot down where it crosses the band.
            RingStyle::Triquetra => {
                (self.knot_cross() - self.coil_turns.clamp(2, 12) as f64 * 1.1 * d / 2.0).max(1.5 * d)
            }
            _ => 0.0,
        };
        let coil_a = (top_half / r).clamp(0.05, 1.2).asin().max(0.05);
        Geo { d, r, half_w, coil_a }
    }

    fn bead_r(&self) -> f64 {
        self.bead_mm.clamp(3.0, 14.0) / 2.0
    }
    /// How far above the band's middle line the bead's hole is: the bead
    /// sits on the band, the wire through its middle.
    fn bead_lift(&self) -> f64 {
        self.bead_r() + self.d() * 0.4
    }

    /// Lane `k` of `n` across the band, along the finger.
    fn lane(&self, k: usize, n: usize) -> f64 {
        (k as f64 - (n as f64 - 1.0) / 2.0) * LANE * self.d()
    }

    /// The band: each end's path round the mandrel, from the top. For a
    /// bead or stone ring, end 0 goes clockwise (down the right) and end 1
    /// the other way; each ends where its coil begins, on the other side.
    fn band_paths(&self, g: &Geo) -> Vec<Vec<[f64; 3]>> {
        let n = self.turns.clamp(1, 3) as usize;
        let lanes = 2 * n;
        let mut out = Vec::new();
        for e in 0..2 {
            let sign = if e == 0 { 1.0 } else { -1.0 };
            let lane0 = if e == 0 { n } else { n - 1 };
            let mut pts = Vec::new();
            // A bead ring's wire leaves the bead's hole and curves down to
            // the band, beside the bead: that's what holds the bead up.
            let start = match self.style {
                RingStyle::Bead => (self.bead_r() * 1.05 / g.r).clamp(0.05, 0.95).asin(),
                _ => 0.04,
            };
            let total = TAU * n as f64 - start - g.coil_a;
            let steps = (total * 40.0) as usize;
            for k in 0..=steps {
                let f = k as f64 / steps as f64;
                let a = start + total * f;
                // Each turn lies in its own lane, side by side; it steps
                // across to the next lane only near the top, under the coils.
                let lane_f: f64 = (1..n)
                    .map(|j| {
                        let u = ((a - j as f64 * TAU) / 0.7 + 0.5).clamp(0.0, 1.0);
                        u * u * (3.0 - 2.0 * u)
                    })
                    .sum();
                let lane = if e == 0 {
                    lane0 as f64 + lane_f
                } else {
                    lane0 as f64 - lane_f
                };
                let z = (lane - (lanes as f64 - 1.0) / 2.0) * LANE * g.d;
                let z = z * ((a - start) / 0.6).clamp(0.0, 1.0);
                pts.push(at(sign * a, g.r, z));
            }
            if self.style == RingStyle::Bead {
                let br = self.bead_r();
                let y = -(g.r + self.bead_lift());
                let hole = [sign * br, y, 0.0];
                let land = at(sign * start, g.r, 0.0);
                let t = along(sign * start);
                let k = 1.2 * g.d.max(0.6);
                let c1 = [hole[0] + sign * k, y, 0.0];
                let c2 = [land[0] - sign * t[0] * k, land[1] - sign * t[1] * k, 0.0];
                let mut lead: Vec<[f64; 3]> = (0..12)
                    .map(|i| {
                        let u = i as f64 / 12.0;
                        let v = 1.0 - u;
                        let f = |j: usize| {
                            v * v * v * hole[j]
                                + 3.0 * v * v * u * c1[j]
                                + 3.0 * v * u * u * c2[j]
                                + u * u * u * land[j]
                        };
                        [f(0), f(1), f(2)]
                    })
                    .collect();
                lead.extend(pts);
                pts = lead;
            }
            out.push(pts);
        }
        out
    }

    /// Each end's coil beside the top: round the band bundle, from where the
    /// band ends outwards. (Which side: end 0 ends on the left, end 1 on the right.)
    fn side_coils(&self, g: &Geo, turns: u32) -> Vec<Vec<[f64; 3]>> {
        // Round the knot's wire as well, where it lies on the band.
        let (ra, rb, up) = if self.style == RingStyle::Triquetra {
            (1.5 * g.d, g.half_w + g.d, 0.5 * g.d)
        } else {
            (g.d, g.half_w + g.d, 0.0)
        };
        (0..2)
            .map(|e| {
                let sign = if e == 0 { -1.0 } else { 1.0 };
                let a0 = g.coil_a;
                let arc = turns as f64 * 1.1 * g.d / g.r;
                let a1 = a0 + arc;
                let n = turns as usize * 24;
                (0..=n)
                    .map(|k| {
                        let f = k as f64 / n as f64;
                        let a = a0 + (a1 - a0) * f;
                        let phi = f * turns as f64 * TAU;
                        at(sign * a, g.r + up + ra * phi.cos(), rb * phi.sin())
                    })
                    .collect()
            })
            .collect()
    }

    /// The model at `p`, in `metal`.
    pub fn scene(&self, p: &RingProgress, metal: Metal) -> Scene3d {
        let stone = self.stone_mesh_for_style();
        self.scene_with(p, metal, stone.as_ref())
    }

    /// The model, with the stone's mesh made already (an animation makes it once).
    pub(crate) fn scene_with(&self, p: &RingProgress, metal: Metal, stone_mesh: Option<&StoneMesh>) -> Scene3d {
        if self.style.uses_strip() {
            return self.bracelet_scene(p, metal, stone_mesh);
        }
        let g = self.geo();
        let d = g.d;
        let rgb = metal.rgb();
        let mut tubes: Vec<Tube> = Vec::new();
        let mut stone = StoneMesh::default();
        let mut bead = None;
        let push = |tubes: &mut Vec<Tube>, pts: Vec<[f64; 3]>, d: f64, rgb: [u8; 3], face: Option<[f64; 3]>| {
            if pts.len() > 1 {
                tubes.push(Tube {
                    faces: vec![face; pts.len()],
                    pts,
                    d,
                    rgb,
                });
            }
        };
        let face = None;
        let ease = |u: f64| {
            let u = u.clamp(0.0, 1.0);
            u * u * (3.0 - 2.0 * u)
        };
        let loose = 14.0;

        match self.style {
            RingStyle::Bead | RingStyle::Spiral | RingStyle::Stone | RingStyle::Triquetra => {
                let paths = self.band_paths(&g);
                // The wire's middle, over the top: through the bead, under the stone, or bare.
                let mid_a = match self.style {
                    RingStyle::Bead => g.coil_a * 0.5,
                    _ => 0.04,
                };
                let lift = if self.style == RingStyle::Bead {
                    self.bead_lift()
                } else {
                    0.0
                };
                let top: Vec<[f64; 3]> = (0..=20)
                    .map(|k| {
                        let a = -mid_a + 2.0 * mid_a * k as f64 / 20.0;
                        let bump = lift * (1.0 - (a / mid_a.max(1e-6)).powi(2)).max(0.0).sqrt();
                        at(a, g.r + bump, 0.0)
                    })
                    .collect();
                if self.style != RingStyle::Bead {
                    push(&mut tubes, top, d, rgb, face);
                }
                let u = ease(p.band);
                for path in &paths {
                    let part = prefix3(path, u);
                    let t = if p.band < 1.0 { tail(&part, loose) } else { vec![] };
                    push(&mut tubes, part, d, rgb, face);
                    push(&mut tubes, t, d, rgb, face);
                }
                if self.style == RingStyle::Bead && p.top > 0.0 {
                    let br = self.bead_mm.clamp(3.0, 14.0) / 2.0;
                    let preset = PRESETS.get(self.look).unwrap_or(&PRESETS[0]);
                    bead = Some((at(0.0, g.r + lift, 0.0), br, preset.colour));
                }
                if self.style == RingStyle::Stone && p.top > 0.0 {
                    stone = stone_mesh.cloned().unwrap_or_default();
                    // The ends over the stone's far and near ends.
                    for e in 0..2 {
                        let bar = self.stone_bar(&g, e);
                        let part = prefix3(&bar, ease(p.top));
                        let t = if p.top < 1.0 { tail(&part, loose * 0.6) } else { vec![] };
                        push(&mut tubes, part, d, rgb, None);
                        push(&mut tubes, t, d, rgb, None);
                    }
                }
                if self.style == RingStyle::Triquetra && p.top > 0.0 {
                    let knot = self.knot_path(&g);
                    push(&mut tubes, prefix3(&knot, ease(p.top)), d, rgb, None);
                }
                let ct = if self.style == RingStyle::Spiral {
                    2
                } else {
                    self.coil_turns.clamp(2, 12)
                };
                if p.coils > 0.0 {
                    for c in self.side_coils(&g, ct) {
                        let part = prefix3(&c, p.coils);
                        let t = if p.coils < 1.0 {
                            tail(&part, loose * 0.7)
                        } else {
                            vec![]
                        };
                        push(&mut tubes, part, d, rgb, face);
                        push(&mut tubes, t, d, rgb, face);
                    }
                }
                if self.style == RingStyle::Spiral && p.spiral > 0.0 {
                    for e in 0..2 {
                        let sp = self.spiral_path(&g, e, ct);
                        // Rolled from the outside in: what's rolled so far, the rest straight.
                        let part = prefix3(&sp, ease(p.spiral));
                        let t = if p.spiral < 1.0 {
                            tail(&part, 6.0 * (1.0 - p.spiral))
                        } else {
                            vec![]
                        };
                        push(&mut tubes, part, d, rgb, None);
                        push(&mut tubes, t, d, rgb, None);
                    }
                }
            }
            RingStyle::Twisted => tubes.extend(self.twisted_pair(g.r, p, rgb)),
            RingStyle::Coiled => {
                let n = self.turns.clamp(1, 3) as usize;
                let u = ease(p.band);
                for k in 0..n {
                    let z = self.lane(k, n);
                    let pts: Vec<[f64; 3]> = (0..=240)
                        .map(|i| {
                            let a = 0.03 + (TAU - 0.06) * i as f64 / 240.0;
                            at(a, g.r, z)
                        })
                        .collect();
                    let part = prefix3(&pts, u);
                    let t = if p.band < 1.0 { tail(&part, loose) } else { vec![] };
                    push(&mut tubes, part, d, rgb, None);
                    push(&mut tubes, t, d, rgb, None);
                }
                if p.coils > 0.0 {
                    let dc = gauge_mm(self.coil_gauge);
                    let (pts, _) = coil_round(
                        g.r,
                        0.12,
                        TAU - 0.12,
                        d / 2.0 + dc / 2.0,
                        g.half_w + d / 2.0 + dc / 2.0,
                        dc,
                    );
                    let part = prefix3(&pts, p.coils);
                    let t = if p.coils < 1.0 { tail(&part, loose) } else { vec![] };
                    push(&mut tubes, part, dc, rgb, None);
                    push(&mut tubes, t, dc, rgb, None);
                }
            }
            _ => {}
        }

        if p.mandrel {
            // A steel ring mandrel through the ring (a plain rod here).
            let mr = self.inside_mm() / 2.0 - 0.1;
            add_mandrel(&mut stone, mr, mr, 22.0);
        }
        // How far the finished ring reaches from its middle (for an
        // animation's fixed view).
        let top = match self.style {
            RingStyle::Bead => self.bead_mm.clamp(3.0, 14.0) * 1.1,
            RingStyle::Stone => self.stone.thick_mm.clamp(1.0, 12.0) + g.d,
            RingStyle::Spiral => 2.0 * g.d,
            RingStyle::Triquetra => 3.0 * g.d,
            _ => g.d,
        };
        let reach = g.r + top + 2.0;
        Scene3d {
            stone,
            tubes,
            bead,
            centre: [0.0, -1.5, 0.0],
            shell: [g.r, g.r, g.half_w + 4.0, 0.0],
            fit_radius: p.fixed.then_some(reach.max(22.0)),
            // Wire, stone and mandrel all simply farthest first.
            depth_only: true,
            beads: Vec::new(),
        }
    }

    /// A twisted pair of wires bent round at radius `r` (twisted ring and
    /// bangle): two strands round each other along a middle line, the ends
    /// overlapping at the top and each coiled round the band on the other side.
    pub(crate) fn twisted_pair(&self, r: f64, p: &RingProgress, rgb: [u8; 3]) -> Vec<Tube> {
        let d = self.d();
        let mut tubes: Vec<Tube> = Vec::new();
        let mut push = |pts: Vec<[f64; 3]>| {
            if pts.len() > 1 {
                tubes.push(Tube {
                    faces: vec![None; pts.len()],
                    pts,
                    d,
                    rgb,
                });
            }
        };
        let ease = |u: f64| {
            let u = u.clamp(0.0, 1.0);
            u * u * (3.0 - 2.0 * u)
        };
        // Two strands round each other along a middle line. Before
        // it's bent, the pair lies straight across the top of the
        // mandrel while it's twisted; then it's bent round from one
        // end, the rest still straight.
        // Angles for a ring; a bangle's overlap is about as long in mm.
        let ks = (12.0 / r).min(1.0);
        let a0 = -0.25 * ks;
        let a_end = TAU + 0.5 * ks;
        let total = (a_end) * r;
        let n = ((total / 0.12) as usize).max(900);
        let amp = d * 0.55;
        let u = ease(p.band);
        let bent = total * u;
        // Unbent, the pair is centred over the top.
        // (Then it's moved along so the bend starts at its end.)
        let slide = if u > 0.0 { 0.0 } else { total / 2.0 };
        let (b_pt, b_dir, b_out) = {
            let ab = a0 + bent / r;
            (at(ab, r, 0.0), along(ab), out(ab))
        };
        for st in 0..2 {
            let ph0 = st as f64 * PI;
            let mut pts = Vec::with_capacity(n + 1);
            for k in 0..=n {
                let sm = total * k as f64 / n as f64;
                let (c, o) = if bent > 0.0 && sm <= bent {
                    let a = a0 + sm / r;
                    (at(a, r, 0.0), out(a))
                } else {
                    let e = sm - bent - slide;
                    ([b_pt[0] + b_dir[0] * e, b_pt[1] + b_dir[1] * e, 0.0], b_out)
                };
                let ph = ph0 + sm / self.twist_mm.clamp(1.5, 8.0) * TAU * p.twist;
                // The ends overlap at the top, side by side along the finger.
                let z_shift = 2.2 * d * ((sm / r + a0 - TAU + 0.25 * ks) / (0.3 * ks)).clamp(0.0, 1.0);
                pts.push([
                    c[0] + o[0] * amp * ph.cos(),
                    c[1] + o[1] * amp * ph.cos(),
                    amp * ph.sin() + if p.band >= 1.0 { z_shift } else { 0.0 },
                ]);
            }
            push(pts);
        }
        if p.coils > 0.0 {
            let ct = self.coil_turns.clamp(2, 12);
            for e in 0..2 {
                // Each end coiled round the band on the other side of the joint.
                let sign = if e == 0 { 1.0 } else { -1.0 };
                let a0 = 0.35 * ks * sign;
                let c = coil3(
                    at(a0 + sign * ct as f64 * 0.55 * d / r, r, 0.0),
                    along(a0),
                    out(a0),
                    [0.0, 0.0, 1.0],
                    d * 1.6,
                    d * 1.6,
                    d,
                    ct,
                );
                let part = prefix3(&c, p.coils);
                push(part);
            }
        }
        tubes
    }

    /// The trinity knot: one wire in three interlaced loops (the trefoil),
    /// each crossing over, then under. In the knot's own plane: across the
    /// finger, along it, and up and down at the crossings.
    fn knot_flat(&self, n: usize) -> Vec<(f64, f64, f64)> {
        let rk = self.knot_mm.clamp(8.0, 22.0) / 2.0;
        (0..=n)
            .map(|i| {
                let t = TAU * i as f64 / n as f64;
                (
                    rk * (t.sin() + 2.0 * (2.0 * t).sin()) / 3.0,
                    rk * (t.cos() - 2.0 * (2.0 * t).cos()) / 3.0,
                    (3.0 * t).sin(),
                )
            })
            .collect()
    }

    /// How far from the top, round the band, the knot's wire crosses the
    /// band's middle line farthest out: where the coils hold it.
    fn knot_cross(&self) -> f64 {
        let k = self.knot_flat(720);
        k.windows(2)
            .filter(|w| w[0].1 * w[1].1 <= 0.0)
            .map(|w| ((w[0].0 + w[1].0) / 2.0).abs())
            .fold(0.0, f64::max)
    }

    /// The knot lying on top of the band, curved round it.
    fn knot_path(&self, g: &Geo) -> Vec<[f64; 3]> {
        let base = g.r + g.d;
        self.knot_flat(480)
            .into_iter()
            .map(|(u, v, h)| at(u / base, base + 0.5 * g.d * h, v))
            .collect()
    }

    /// The knot's wire, mm (to cut).
    fn knot_len(&self) -> f64 {
        let k = self.knot_flat(480);
        k.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum::<f64>() + 12.0
    }

    /// The stone's mesh, made once (wrapped stone ring, stone cuff).
    fn stone_mesh_for_style(&self) -> Option<StoneMesh> {
        match self.style {
            RingStyle::Stone => Some(self.ring_stone_mesh(&self.geo())),
            RingStyle::StoneCuff => Some(self.stone_mesh_at(self.cuff_stone_base())),
            _ => None,
        }
    }

    /// Where the stone sits: its back on the band's top.
    fn stone_base(&self, g: &Geo) -> f64 {
        -(g.r + g.d / 2.0 + 0.2)
    }

    /// The stone, turned to lie on top of the ring: its picture facing up,
    /// its length along the finger.
    fn ring_stone_mesh(&self, g: &Geo) -> StoneMesh {
        self.stone_mesh_at(self.stone_base(g))
    }

    /// The stone lying on top with its back at height `base` (y).
    pub(crate) fn stone_mesh_at(&self, base: f64) -> StoneMesh {
        let body = Body::new(&self.stone);
        let mut m = self.stone.stone_mesh(&body);
        for v in &mut m.verts {
            *v = [v[0], base - v[2], v[1]];
        }
        for n in &mut m.normals {
            *n = [n[0], -n[2], n[1]];
        }
        m
    }

    /// An end over the stone: up from the band on one side, across the
    /// stone's far (end 0) or near (end 1) end, down to the band on the other.
    fn stone_bar(&self, g: &Geo, e: usize) -> Vec<[f64; 3]> {
        let body = Body::new(&self.stone);
        let base = self.stone_base(g);
        let r = g.d / 2.0;
        let sh = self.stone.height_mm.clamp(6.0, 30.0);
        let z = if e == 0 { sh / 2.0 - 1.6 } else { -(sh / 2.0 - 1.6) };
        let sw = self.stone.width_mm.clamp(6.0, 25.0);
        let half = sw / 2.0 + r;
        let (from, to) = if e == 0 { (half, -half) } else { (-half, half) };
        // Up from the band beside the stone, round its side, over it, and
        // down the other side to the band.
        let a_side = if from > 0.0 { g.coil_a } else { -g.coil_a };
        let side = |x: f64| -> Vec<[f64; 3]> {
            let s = x.signum();
            let edge = self.stone.thick_mm.clamp(1.0, 12.0) * 0.3;
            vec![[x + s * 0.4, base - edge * 0.5, z * 0.8], [x, base - edge - r, z]]
        };
        let mut pts = vec![at(a_side, g.r + g.d, z * 0.4)];
        pts.extend(side(from));
        let n = 40;
        for k in 1..n {
            let x = from + (to - from) * k as f64 / n as f64;
            if let Some(h) = body.dome(x, z) {
                pts.push([x, base - h - r, z]);
            }
        }
        let mut back = side(to);
        back.reverse();
        pts.extend(back);
        pts.push(at(-a_side, g.r + g.d, z * 0.4));
        smooth3(&pts, 3)
    }

    /// A flat spiral on top, rolled from the end that comes off its coil.
    fn spiral_path(&self, g: &Geo, e: usize, coil_turns: u32) -> Vec<[f64; 3]> {
        let d = g.d;
        let sign = if e == 0 { -1.0 } else { 1.0 };
        let ro = self.spiral_mm.clamp(4.0, 14.0) / 2.0 - d / 2.0;
        let ri = d * 0.8;
        let turns = ((ro - ri) / (1.15 * d)).max(1.0);
        let y = -(g.r + d);
        let cx = sign * (ro + d * 0.3);
        // From the end of the coil, up onto the top.
        let a_end = g.coil_a + coil_turns as f64 * 1.1 * d / g.r;
        let mut pts = vec![at(sign * a_end, g.r + g.d, 0.0)];
        let n = (turns * 48.0) as usize;
        for k in 0..=n {
            let f = k as f64 / n as f64;
            let rr = ro - (ro - ri) * f;
            // Start on the outside, nearest the coil, and wind inwards.
            let ang = f * turns * TAU;
            let x = cx + sign * rr * ang.cos();
            let zz = rr * ang.sin() * if e == 0 { 1.0 } else { -1.0 };
            pts.push([x, y, zz]);
        }
        pts
    }

    /// The finished ring in 3D (no mandrel).
    pub fn finished(&self, metal: Metal) -> Scene3d {
        self.scene(&RingProgress::done(), metal)
    }

    /// The stone's picture (wrapped stone ring), for the textured mesh.
    pub fn stone_picture(&self) -> crate::render::Rgba {
        self.stone.stone_picture()
    }

    /// Wire to cut: (band wire mm, thin coil wire mm).
    fn wire_needed(&self) -> (f64, f64) {
        let g = self.geo();
        let d = g.d;
        let round = TAU * g.r;
        let n = self.turns.clamp(1, 3) as f64;
        let coil_round = |ra: f64, rb: f64| TAU * ((ra * ra + rb * rb) / 2.0).sqrt();
        let ct = self.coil_turns.clamp(2, 12) as f64;
        let hold = 25.0;
        match self.style {
            RingStyle::Bead => {
                let per_end = n * round + ct * coil_round(d * 1.5, g.half_w + d * 1.5) + hold;
                (2.0 * per_end + self.bead_mm, 0.0)
            }
            RingStyle::Spiral => {
                let ro = self.spiral_mm.clamp(4.0, 14.0) / 2.0;
                let spiral = PI * (ro + d) * ((ro - d) / (1.15 * d)).max(1.0) + 6.0;
                let per_end = n * round + 2.0 * coil_round(d * 1.5, g.half_w + d * 1.5) + spiral + 10.0;
                (2.0 * per_end, 0.0)
            }
            RingStyle::Stone => {
                let bar = self.stone.width_mm + 2.0 * self.stone.thick_mm + 6.0;
                let per_end = n * round + bar + ct * coil_round(d * 1.5, g.half_w + d * 1.5) + hold;
                (2.0 * per_end, 0.0)
            }
            RingStyle::Triquetra => {
                let per_end = n * round + ct * coil_round(d * 1.6, g.half_w + d * 1.6) + hold;
                (2.0 * per_end + self.knot_len(), 0.0)
            }
            RingStyle::Twisted => {
                let each = (round + 0.5 * g.r + ct * coil_round(d * 1.6, d * 1.6)) * twist_factor(d, self.twist_mm) + hold;
                (2.0 * each, 0.0)
            }
            RingStyle::Coiled => {
                let core = n * (round + 8.0) + 20.0;
                let dc = gauge_mm(self.coil_gauge);
                let turns = (TAU - 0.24) * g.r / (1.1 * dc);
                let thin = turns * coil_round(d / 2.0 + dc / 2.0, g.half_w + d / 2.0 + dc / 2.0) + 40.0;
                (core, thin)
            }
            _ => self.bracelet_wire(),
        }
    }

    /// What to buy, cut and do; one step per part of Show Me How.
    pub fn report(&self, metal: Metal) -> WireReport {
        if self.style.uses_strip() {
            return self.bracelet_report(metal);
        }
        let mut r = WireReport::default();
        let (band, thin) = self.wire_needed();
        let inside = self.inside_mm();
        let mm = |v: f64| {
            let s = format!("{v:.1}");
            s.trim_end_matches(".0").to_string()
        };
        r.summary.push(format!(
            "{}: US size {} ({} mm across inside, EU {})",
            self.style.label(),
            fmt_size(self.size),
            mm(inside),
            (inside * PI).round()
        ));
        r.summary.push(format!(
            "Wire: {:.1} in of {} ga round (half hard){}, {}",
            band / 25.4,
            self.gauge,
            if thin > 0.0 {
                format!(" and {:.1} in of {} ga (dead soft)", thin / 25.4, self.coil_gauge)
            } else {
                String::new()
            },
            metal.in_text()
        ));
        r.summary.push(
            "The coils go round the inside of the band too, so they make it a little tighter: for a snug fit, make it a quarter size bigger."
                .into(),
        );
        r.wire_inches = (band + thin) / 25.4;
        r.items.push((
            (band / 25.4).ceil() as usize,
            format!("Wire {}ga {} half-hard round (inches)", self.gauge, metal.key()),
        ));
        if thin > 0.0 {
            r.items.push((
                (thin / 25.4).ceil() as usize,
                format!("Wire {}ga {} dead-soft round (inches)", self.coil_gauge, metal.key()),
            ));
        }
        match self.style {
            RingStyle::Bead => {
                let p = PRESETS.get(self.look).unwrap_or(&PRESETS[0]);
                r.items
                    .push((1, format!("{} {}mm round bead", p.name, mm(self.bead_mm))));
            }
            RingStyle::Stone => r.items.push((
                1,
                format!(
                    "Cabochon {} {}x{}mm {}",
                    self.stone.shape.key(),
                    mm(self.stone.width_mm),
                    mm(self.stone.height_mm),
                    self.stone.look_name()
                ),
            )),
            _ => {}
        }
        if self.style == RingStyle::Triquetra {
            let k = self.knot_len();
            r.cut_list.push(format!(
                "Cut 1 x {:.2} in ({:.0} mm) of {} ga for the knot",
                k / 25.4,
                k,
                self.gauge
            ));
        }
        r.cut_list.push(match self.style {
            RingStyle::Triquetra => {
                let b = band - self.knot_len();
                format!("Cut 1 x {:.2} in ({:.0} mm) of {} ga for the band", b / 25.4, b, self.gauge)
            }
            RingStyle::Twisted => format!(
                "Cut 2 x {:.2} in ({:.0} mm) of {} ga",
                band / 50.8,
                band / 2.0,
                self.gauge
            ),
            _ => format!("Cut 1 x {:.2} in ({:.0} mm) of {} ga", band / 25.4, band, self.gauge),
        });
        if thin > 0.0 {
            r.cut_list.push(format!(
                "Cut 1 x {:.2} in ({:.0} mm) of {} ga",
                thin / 25.4,
                thin,
                self.coil_gauge
            ));
        }
        let size = fmt_size(self.size);
        let n = self.turns.clamp(1, 3);
        let ct = self.coil_turns.clamp(2, 12);
        for (_, text) in self.stages() {
            let t = text
                .replace("{size}", &size)
                .replace("{n}", &n.to_string())
                .replace("{ct}", &ct.to_string())
                .replace("{tw}", &mm(self.twist_mm))
                .replace("{tw_note}", &twist_note(self.d(), self.twist_mm));
            let k = r.steps.len() + 1;
            r.steps.push(format!("{k}. {t}"));
        }
        r
    }

    /// Show Me How's steps: how long each lasts, and its words.
    pub fn stages(&self) -> Vec<(f64, &'static str)> {
        if self.style.uses_strip() {
            return self.bracelet_stages().into_iter().map(|(s, t, _)| (s, t)).collect();
        }
        let cut = (2.5, "Cut the wire as in the cut list and straighten it.");
        let done = (
            5.0,
            "Slide it off the mandrel, press the coil ends flat with chain-nose pliers, and file any sharp ends. Put it back on the mandrel and tap the band (not the bead or stone) with a rawhide or nylon mallet to harden it and make it round.",
        );
        match self.style {
            RingStyle::Bead => vec![
                cut,
                (3.0, "Thread the bead on and slide it to the middle of the wire."),
                (6.0, "Hold the bead on top of the mandrel at size {size}. Take one end round the mandrel one way and the other end round the other way, {n} times each, side by side."),
                (1.5, "The bead sits on top, with the wire through it."),
                (6.0, "Coil each end {ct} times round the band beside the bead, on the opposite side to where it started. Trim the ends on the inside and press them in."),
                done,
            ],
            RingStyle::Spiral => vec![
                cut,
                (6.0, "Hold the middle of the wire on top of the mandrel at size {size}. Take one end round one way and the other end round the other way, {n} times each, side by side."),
                (1.0, "Both ends are back at the top."),
                (4.0, "Coil each end twice round the band beside the top."),
                (6.0, "Roll each end into a flat spiral with round-nose pliers, then press it down on top of the ring, one each side."),
                done,
            ],
            RingStyle::Stone => vec![
                cut,
                (6.0, "Hold the middle of the wire on top of the mandrel at size {size}. Take one end round one way and the other end round the other way, {n} times each, side by side."),
                (5.0, "Set the stone on top. Bring each end up and over the stone, one across its far end and one across its near end, pressing the wire down so the stone can't move."),
                (6.0, "Coil each end {ct} times round the band beside the stone. Trim the ends on the inside and press them in."),
                (1.5, "Check that the stone is held firmly at both ends."),
                done,
            ],
            RingStyle::Twisted => vec![
                cut,
                (5.0, "Hold the two wires together at one end (in a vise or pin vise) and twist them evenly, about one twist every {tw} mm.{tw_note}"),
                (6.0, "Bend the twisted wire round the mandrel at size {size}, so the ends overlap at the top."),
                (6.0, "Coil each end {ct} times round the band on the other side of the overlap. Trim the ends on the inside and press them in."),
                (1.5, "The join sits at the top of the ring."),
                done,
            ],
            RingStyle::Triquetra => vec![
                (2.5, "Cut the band wire and the knot wire as in the cut list and straighten them."),
                (6.0, "Hold the middle of the band wire on top of the mandrel at size {size}. Take one end round one way and the other end round the other way, {n} times each, side by side."),
                (7.0, "Bend the knot wire into a trinity knot with round-nose pliers: three loops, each crossing over the next wire and then under the one after. Join its ends under a crossing, and curve it to fit the band."),
                (6.0, "Lay the knot on top of the ring. Coil each end of the band {ct} times round the band and the knot's wire, where the knot crosses the band, so it's held down. Trim the ends on the inside and press them in."),
                done,
            ],
            RingStyle::Coiled => vec![
                cut,
                (6.0, "Bend the thick wire round the mandrel at size {size}, {n} times, side by side, the ends meeting at the top."),
                (1.5, "Leave it on the mandrel."),
                (10.0, "Anchor the thin wire round the band beside the ends, then coil it round and round the band, the turns tight and side by side, all the way round and over the ends. Trim and press the ends in."),
                (1.5, "The coil covers the band all the way round."),
                done,
            ],
            _ => vec![],
        }
    }

    /// The step texts with the numbers filled in (for captions).
    pub fn captions(&self) -> Vec<String> {
        self.report(Metal::Copper)
            .steps
            .iter()
            .map(|s| match s.split_once(". ") {
                Some((_, t)) => t.to_string(),
                None => s.clone(),
            })
            .collect()
    }

    /// Show Me How at time `t`: the progress and which step.
    pub fn progress(&self, t: f64) -> (RingProgress, usize) {
        if self.style.uses_strip() {
            return self.bracelet_progress(t);
        }
        let mut p = RingProgress {
            mandrel: true,
            fixed: true,
            twist: if self.style == RingStyle::Twisted { 0.0 } else { 1.0 },
            band: 0.0,
            top: 0.0,
            coils: 0.0,
            spiral: 0.0,
            bend: 1.0,
            more: 1.0,
            roll: 0.0,
        };
        let stages = self.stages();
        let mut start = 0.0;
        let mut at = 0;
        let last = stages.len() - 1;
        for (i, (secs, _)) in stages.iter().enumerate() {
            if t < start {
                break;
            }
            at = i;
            let u = ((t - start) / secs).min(1.0);
            match (self.style, i) {
                (_, 0) => {}
                (_, i) if i == last => p.mandrel = u < 0.15,
                (RingStyle::Bead, 1) => p.top = u,
                (RingStyle::Bead, 2) => p.band = u,
                (RingStyle::Bead, 4) => p.coils = u,
                (RingStyle::Spiral, 1) => p.band = u,
                (RingStyle::Spiral, 3) => p.coils = u,
                (RingStyle::Spiral, 4) => p.spiral = u,
                (RingStyle::Stone, 1) => p.band = u,
                (RingStyle::Stone, 2) => p.top = u,
                (RingStyle::Stone, 3) => p.coils = u,
                (RingStyle::Twisted, 1) => p.twist = u,
                (RingStyle::Twisted, 2) => p.band = u,
                (RingStyle::Twisted, 3) => p.coils = u,
                (RingStyle::Triquetra, 1) => p.band = u,
                (RingStyle::Triquetra, 2) => p.top = u,
                (RingStyle::Triquetra, 3) => p.coils = u,
                (RingStyle::Coiled, 1) => p.band = u,
                (RingStyle::Coiled, 3) => p.coils = u,
                _ => {}
            }
            start += secs;
        }
        (p, at)
    }

    pub fn duration(&self) -> f64 {
        self.stages().iter().map(|s| s.0).sum()
    }

    /// The view Show Me How uses at time `t`: from above and to one side,
    /// turning once round during the last step.
    pub fn anim_view(&self, t: f64) -> View3d {
        let total = self.duration();
        let last = self.stages().last().map_or(1.0, |s| s.0);
        let spin = ((t - (total - last)) / last).clamp(0.0, 1.0);
        View3d {
            yaw: 0.55 + spin * TAU,
            pitch: -0.5,
        }
    }

    // ----- saving -----

    /// The [Ring] section of a design file.
    pub fn write(&self) -> String {
        format!(
            "[Ring]\n\
             ; bead, spiral, stone, twisted, coiled, triquetra, celtic_weave, braided_ring, bundled_bangle,\n\
             ; twisted_bangle, beaded_bangle, sliding_bangle, woven_cuff, stone_cuff,\n\
             ; scroll_cuff, beaded_cuff, braided_cuff or celtic_cuff\n\
             style = {}\n\
             ; US ring size\n\
             size = {}\n\
             gauge = {}\nturns = {}\ncoil_turns = {}\ncoil_gauge = {}\n\
             bead_mm = {}\nlook = {}\nspiral_mm = {}\ntwist_mm = {}\n\
             ; the stone (wrapped stone ring)\n\
             stone_shape = {}\nstone_width = {}\nstone_height = {}\nstone_thick = {}\nstone_look = {}\nstone_seed = {}\n\
             ; bangles and cuffs: wrist (inches), heavy wires side by side, bands of thin wire\n\
             wrist = {}\nwires = {}\nbands = {}\n\
             ; triquetra knot size and Celtic weave width, mm\n\
             knot_mm = {}\nweave_mm = {}\n\
             ; Celtic weave loops (0: to suit the width)\n\
             loops = {}\n\
             ; braids and Celtic weaves: each part its own metal\n\
             mixed = {}\nmetal2 = {}\nmetal3 = {}\n",
            self.style.key(),
            fmt_size(self.size),
            self.gauge,
            self.turns,
            self.coil_turns,
            self.coil_gauge,
            self.bead_mm,
            self.look,
            self.spiral_mm,
            self.twist_mm,
            self.stone.shape.key(),
            self.stone.width_mm,
            self.stone.height_mm,
            self.stone.thick_mm,
            self.stone.look,
            self.stone.seed,
            self.wrist_in,
            self.wires,
            self.bands,
            self.knot_mm,
            self.weave_mm,
            self.loops,
            self.mixed,
            self.metal2.key(),
            self.metal3.key()
        )
    }

    /// One `key = value` line of the [Ring] section.
    pub fn set(&mut self, key: &str, v: &str) {
        let v = v.trim();
        let num = |d: f64| v.parse::<f64>().ok().filter(|x| x.is_finite()).unwrap_or(d);
        let int = |d: u32| v.parse::<u32>().unwrap_or(d);
        match key {
            "style" => {
                if let Some(s) = RingStyle::ALL.into_iter().find(|s| s.key() == v.to_lowercase()) {
                    self.style = s;
                }
            }
            "size" => self.size = (num(self.size) * 4.0).round().clamp(12.0, 60.0) / 4.0,
            "gauge" => self.gauge = int(self.gauge).clamp(12, 24),
            "turns" => self.turns = int(self.turns).clamp(1, 3),
            "coil_turns" => self.coil_turns = int(self.coil_turns).clamp(2, 12),
            "coil_gauge" => self.coil_gauge = int(self.coil_gauge).clamp(20, 30),
            "bead_mm" => self.bead_mm = num(self.bead_mm).clamp(3.0, 14.0),
            "look" => self.look = int(self.look as u32) as usize % PRESETS.len(),
            "spiral_mm" => self.spiral_mm = num(self.spiral_mm).clamp(4.0, 14.0),
            "twist_mm" => self.twist_mm = num(self.twist_mm).clamp(1.5, 8.0),
            "stone_shape" => self.stone.set("shape", v),
            "stone_width" => self.stone.width_mm = num(self.stone.width_mm).clamp(6.0, 25.0),
            "stone_height" => self.stone.height_mm = num(self.stone.height_mm).clamp(6.0, 30.0),
            "stone_thick" => self.stone.thick_mm = num(self.stone.thick_mm).clamp(1.0, 12.0),
            "stone_look" => self.stone.look = int(self.stone.look as u32) as usize % PRESETS.len(),
            "stone_seed" => self.stone.seed = v.parse().unwrap_or(self.stone.seed),
            "wrist" => self.wrist_in = (num(self.wrist_in) * 8.0).round().clamp(40.0, 72.0) / 8.0,
            "wires" => self.wires = int(self.wires).clamp(1, 7),
            "bands" => self.bands = int(self.bands).clamp(2, 8),
            "knot_mm" => self.knot_mm = num(self.knot_mm).clamp(8.0, 22.0),
            "weave_mm" => self.weave_mm = num(self.weave_mm).clamp(4.0, 40.0),
            "loops" => self.loops = int(self.loops).min(60),
            "mixed" => self.mixed = v.eq_ignore_ascii_case("true"),
            "metal2" => self.metal2 = Metal::parse(v).unwrap_or(self.metal2),
            "metal3" => self.metal3 = Metal::parse(v).unwrap_or(self.metal3),
            _ => {}
        }
    }

    /// A short name for the change from `before`, for the undo History.
    pub fn describe_change(&self, before: &WireRing) -> &'static str {
        if self.style != before.style {
            "Ring: style"
        } else if self.size != before.size || self.wrist_in != before.wrist_in {
            "Ring: size"
        } else if (self.mixed, self.metal2, self.metal3) != (before.mixed, before.metal2, before.metal3) {
            "Ring: metals"
        } else if self.stone != before.stone {
            "Ring: stone"
        } else {
            "Ring: settings"
        }
    }
}

/// Show Me How for a ring: drawn in 3D, from above and to one side.
#[derive(Clone, Debug)]
pub struct RingAnimation {
    pub ring: WireRing,
    pub metal: Metal,
    pub captions: Vec<String>,
    stone: Option<StoneMesh>,
}

impl RingAnimation {
    pub fn new(ring: &WireRing, metal: Metal) -> Self {
        RingAnimation {
            ring: ring.clone(),
            metal,
            captions: ring.captions(),
            stone: ring.stone_mesh_for_style(),
        }
    }
    pub fn secs(&self) -> Vec<f64> {
        self.ring.stages().iter().map(|s| s.0).collect()
    }
    pub fn frame(&self, t: f64) -> crate::wire_anim::AnimFrame {
        let t = t.clamp(0.0, self.ring.duration());
        let (p, step) = self.ring.progress(t);
        crate::wire_anim::AnimFrame {
            step,
            scene: Some(Box::new((
                self.ring.scene_with(&p, self.metal, self.stone.as_ref()),
                self.ring.anim_view(t),
            ))),
            ..Default::default()
        }
    }
    /// A square round the model, px (the view keeps one size).
    pub fn bounds(&self) -> (f64, f64, f64, f64) {
        let (p, _) = self.ring.progress(0.0);
        let r = self.ring.scene_with(&p, self.metal, self.stone.as_ref()).radius() * crate::catalog::PX_PER_MM;
        (-r, -r, r, r)
    }
}

/// A steel mandrel along z through the middle (round, or oval for cuffs):
/// half-sizes `rx` and `ry`, reaching `half` each way, added to the mesh as
/// plain triangles in its own colour.
pub(crate) fn add_mandrel(stone: &mut StoneMesh, rx: f64, ry: f64, half: f64) {
    let from = stone.tris.len();
    let base = stone.verts.len();
    let (around, along_n) = (40usize, 10usize);
    for i in 0..=along_n {
        let z = -half + 2.0 * half * i as f64 / along_n as f64;
        for j in 0..around {
            let a = TAU * j as f64 / around as f64;
            stone.verts.push([rx * a.cos(), ry * a.sin(), z]);
            stone.normals.push(norm3([a.cos() / rx, a.sin() / ry, 0.0]));
            stone.uv.push([0.0, 0.0]);
        }
    }
    for i in 0..along_n {
        for j in 0..around {
            let (j2, r0, r1) = ((j + 1) % around, base + i * around, base + (i + 1) * around);
            stone.tris.push(([r0 + j, r0 + j2, r1 + j], false));
            stone.tris.push(([r0 + j2, r1 + j2, r1 + j], false));
        }
    }
    // Its two ends.
    for (i, zn) in [(0usize, -1.0), (along_n, 1.0)] {
        let c = stone.verts.len();
        stone.verts.push([0.0, 0.0, -half + 2.0 * half * i as f64 / along_n as f64]);
        stone.normals.push([0.0, 0.0, zn]);
        stone.uv.push([0.0, 0.0]);
        let row = base + i * around;
        for j in 0..around {
            stone.tris.push(([c, row + j, row + (j + 1) % around], false));
        }
    }
    // Every triangle facing outwards (the way its corners' normals point).
    for (t, _) in stone.tris[from..].iter_mut() {
        let (a, b, c) = (stone.verts[t[0]], stone.verts[t[1]], stone.verts[t[2]]);
        let (e1, e2) = (
            [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
            [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
        );
        let n = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        let w = stone.normals[t[0]];
        if n[0] * w[0] + n[1] * w[1] + n[2] * w[2] < 0.0 {
            t.swap(1, 2);
        }
    }
    stone.other = Some((from, [176, 178, 184]));
}

pub fn fmt_size(s: f64) -> String {
    let t = format!("{s:.2}");
    t.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// How much longer each wire of a twisted pair is than the twisted length:
/// each wire goes round a circle a wire wide (pi x wire) in each twist, so
/// it's the long side of a triangle with the twist length.
pub(crate) fn twist_factor(d: f64, twist_mm: f64) -> f64 {
    let p = twist_mm.clamp(1.5, 8.0);
    (p * p + (PI * d).powi(2)).sqrt() / p
}

/// About as tight as a pair of this wire twists evenly, mm per twist.
pub(crate) fn tightest_twist(d: f64) -> f64 {
    (3.0 * d * 2.0).ceil() / 2.0
}

/// Twist step: a warning when the twist is tighter than the wire takes.
pub(crate) fn twist_note(d: f64, twist_mm: f64) -> String {
    let most = tightest_twist(d);
    if twist_mm < most - 1e-9 {
        format!(" That is very tight for this wire: about one twist every {most:.1} mm is as tight as it twists evenly.")
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn norm(v: [f64; 3]) -> f64 {
        (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
    }

    #[test]
    fn twisted_wire_long_enough() {
        // 20 ga (0.81 mm) at one twist every 3 mm takes about 31% more wire.
        assert!((twist_factor(gauge_mm(20), 3.0) - 1.31).abs() < 0.01);
        assert_eq!(twist_note(gauge_mm(20), 3.0), "");
        assert!(!twist_note(gauge_mm(16), 3.0).is_empty(), "16 ga at 3 mm is too tight");
        for style in [RingStyle::Twisted, RingStyle::TwistedBangle] {
            let mut r = WireRing::default();
            r.set_style(style);
            if style == RingStyle::TwistedBangle {
                assert_eq!(r.twist_mm, 4.0);
            }
            for tw in [2.0, 3.0, 5.0, 8.0] {
                r.twist_mm = tw;
                let d = r.d();
                // The twisted wire as drawn, against what the cut list gives.
                let drawn: f64 = r
                    .scene(&RingProgress::done(), Metal::Copper)
                    .tubes
                    .iter()
                    .filter(|t| (t.d - d).abs() < 1e-9)
                    .map(|t| t.pts.windows(2).map(|w| norm([w[1][0] - w[0][0], w[1][1] - w[0][1], w[1][2] - w[0][2]])).sum::<f64>())
                    .sum();
                let cut = r.wire_needed().0;
                assert!(cut > drawn, "{style:?} at {tw} mm: cut {cut:.0} mm, drawn {drawn:.0} mm");
            }
        }
    }

    #[test]
    fn sizes() {
        assert!((size_mm(7.0) - 17.32).abs() < 0.05);
        assert!((size_mm(10.0) - 19.76).abs() < 0.05);
        assert_eq!(fmt_size(7.5), "7.5");
        assert_eq!(fmt_size(8.0), "8");
        assert_eq!(fmt_size(6.25), "6.25");
    }

    #[test]
    fn every_ring_style() {
        for style in RingStyle::RINGS {
            let r = WireRing {
                style,
                ..WireRing::default()
            };
            let s = r.finished(Metal::SterlingSilver);
            assert!(!s.tubes.is_empty(), "{style:?}");
            // The band goes round the finger: wire all round the inside size.
            let inside = r.inside_mm() / 2.0;
            for a in [0.5, PI / 2.0, PI, 1.5 * PI] {
                let near = s.tubes.iter().flat_map(|t| t.pts.iter()).any(|p| {
                    let (x, y) = (p[0], p[1]);
                    let ang = x.atan2(-y).rem_euclid(TAU);
                    (ang - a).abs() < 0.2 && (x.hypot(y) - inside).abs() < 3.0
                });
                assert!(near, "{style:?} at {a}");
            }
            // Nothing inside the finger hole but the coils' turns, which go
            // round the band (a wire's thickness inside it).
            let d = gauge_mm(r.gauge);
            for t in &s.tubes {
                for p in &t.pts {
                    assert!(p[0].hypot(p[1]) > inside - d - 0.01, "{style:?}: {p:?}");
                }
            }
            let rep = r.report(Metal::Copper);
            assert_eq!(rep.steps.len(), r.stages().len());
            assert!(
                rep.wire_inches > 3.0 && rep.wire_inches < 60.0,
                "{style:?} {}",
                rep.wire_inches
            );
            assert!(rep.summary[0].contains("US size 7"));
            // The animation grows, and the mandrel goes at the end.
            let (p0, _) = r.progress(0.0);
            let (p1, step) = r.progress(r.duration());
            assert!(p0.mandrel && !p1.mandrel);
            assert_eq!(step, r.stages().len() - 1);
            let count = |p: &RingProgress| {
                r.scene(p, Metal::Copper)
                    .tubes
                    .iter()
                    .map(|t| t.pts.len())
                    .sum::<usize>()
            };
            let (mid, _) = r.progress(r.duration() * 0.5);
            assert!(count(&p1) > 0 && count(&mid) > 0);
            // While it's being made, no wire doubles back on itself (a stray
            // straight piece drawn back over the rest).
            for k in 0..=40 {
                let (pp, _) = r.progress(r.duration() * k as f64 / 40.0);
                for t in &r.scene(&pp, Metal::Copper).tubes {
                    for w in t.pts.windows(3) {
                        let a = [w[1][0] - w[0][0], w[1][1] - w[0][1], w[1][2] - w[0][2]];
                        let b = [w[2][0] - w[1][0], w[2][1] - w[1][1], w[2][2] - w[1][2]];
                        let (la, lb) = (norm(a), norm(b));
                        if la > 1.0 || lb > 1.0 {
                            let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) / (la * lb);
                            assert!(dot > -0.5, "{style:?} at step {k}: wire doubles back");
                        }
                    }
                }
            }
            // Saved and read back.
            let mut back = WireRing {
                style: RingStyle::Coiled,
                ..WireRing::default()
            };
            for line in r.write().lines().skip(1) {
                if let Some((k, v)) = line.split_once('=') {
                    back.set(k.trim(), v.trim());
                }
            }
            assert_eq!(back, r);
        }
    }
}
