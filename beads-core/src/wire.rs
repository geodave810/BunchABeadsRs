//! Wire Links: beads on wire, joined by simple or wrapped loops (rosary-style
//! chain), as a bracelet/necklace or as a pair of earrings.
//!
//! A design is a short list of *links* (each one or more beads on a piece of
//! wire with a loop at each end), repeated to the wanted length like a
//! Bunch-a-Beads pattern. This module works out:
//! - how much wire each link needs and how long the finished piece is,
//! - the material list, cut list and step-by-step instructions,
//! - a drawing: wire strokes (stems, loops, wraps, jump rings, ear wires) plus
//!   the bead and clasp pictures as ordinary [`Placed`] pieces.
//!
//! Units: like the rest of the core, drawings are in 300-dpi pixels; wire
//! sizes are kept in millimetres and converted with [`PX_PER_MM`].

use crate::arc::Catenary;
use crate::catalog::{px_to_inches, BeadCatalog, PX_PER_MM};
use crate::design::{placed, ClaspView, Parts, Piece, Placed};
use crate::render::{Fit, Rgba};
use crate::wire_parts::{Part, PartKind};
use std::f64::consts::{PI, TAU};

/// Most links a pattern can hold, and most beads on one link.
pub const MAX_LINKS: usize = 8;
pub const MAX_BEADS_PER_LINK: usize = 8;

/// Gauges offered in the program (American Wire Gauge).
pub const GAUGE_CHOICES: [u32; 10] = [14, 16, 18, 19, 20, 21, 22, 24, 26, 28];

/// Wire diameter in mm for an AWG gauge (20 ga = 0.81 mm, 22 ga = 0.64 mm).
pub fn gauge_mm(gauge: u32) -> f64 {
    0.127 * 92f64.powf((36.0 - gauge as f64) / 39.0)
}

/// Standard head pin lengths sold, in inches.
pub const HEAD_PIN_INCHES: [f64; 5] = [1.0, 1.5, 2.0, 2.5, 3.0];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Metal {
    #[default]
    Copper,
    Brass,
    Bronze,
    SterlingSilver,
    Argentium,
    FineSilver,
    GoldFilled,
    RoseGoldFilled,
    SilverPlated,
    StainlessSteel,
}

impl Metal {
    pub const ALL: [Metal; 10] = [
        Metal::Copper,
        Metal::Brass,
        Metal::Bronze,
        Metal::SterlingSilver,
        Metal::Argentium,
        Metal::FineSilver,
        Metal::GoldFilled,
        Metal::RoseGoldFilled,
        Metal::SilverPlated,
        Metal::StainlessSteel,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Metal::Copper => "Copper",
            Metal::Brass => "Brass",
            Metal::Bronze => "Bronze",
            Metal::SterlingSilver => "Sterling silver",
            Metal::Argentium => "Argentium® Silver",
            Metal::FineSilver => "Fine silver",
            Metal::GoldFilled => "Gold-filled",
            Metal::RoseGoldFilled => "Rose gold-filled",
            Metal::SilverPlated => "Silver-plated",
            Metal::StainlessSteel => "Stainless steel",
        }
    }

    /// Short name used in file names and inventory names (no spaces).
    pub fn key(self) -> &'static str {
        match self {
            Metal::Copper => "Copper",
            Metal::Brass => "Brass",
            Metal::Bronze => "Bronze",
            Metal::SterlingSilver => "Sterling",
            Metal::Argentium => "ArgentiumSilver",
            Metal::FineSilver => "FineSilver",
            Metal::GoldFilled => "GoldFilled",
            Metal::RoseGoldFilled => "RoseGoldFilled",
            Metal::SilverPlated => "SilverPlated",
            Metal::StainlessSteel => "Stainless",
        }
    }

    /// The name inside a sentence: lower case, except trademarks keep their capitals.
    pub fn in_text(self) -> String {
        match self {
            Metal::Argentium => self.label().to_string(),
            _ => self.label().to_lowercase(),
        }
    }

    /// Main colour used to draw the wire.
    pub fn rgb(self) -> [u8; 3] {
        match self {
            Metal::Copper => [190, 112, 62],
            Metal::Brass => [200, 165, 85],
            Metal::Bronze => [165, 118, 62],
            Metal::SterlingSilver => [190, 192, 198],
            Metal::Argentium => [206, 208, 214],
            Metal::FineSilver => [214, 214, 218],
            Metal::GoldFilled => [214, 172, 72],
            Metal::RoseGoldFilled => [212, 146, 122],
            Metal::SilverPlated => [186, 188, 194],
            Metal::StainlessSteel => [160, 165, 170],
        }
    }

    pub(crate) fn parse(s: &str) -> Option<Metal> {
        let t = norm(s);
        if t == "argentium" {
            return Some(Metal::Argentium); // files from 0.19.0-0.19.5
        }
        Metal::ALL
            .into_iter()
            .find(|m| norm(m.key()) == t || norm(m.label()) == t)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Temper {
    DeadSoft,
    #[default]
    HalfHard,
    FullHard,
}

impl Temper {
    pub const ALL: [Temper; 3] = [Temper::DeadSoft, Temper::HalfHard, Temper::FullHard];
    pub fn label(self) -> &'static str {
        match self {
            Temper::DeadSoft => "dead soft",
            Temper::HalfHard => "half hard",
            Temper::FullHard => "full hard",
        }
    }
    fn parse(s: &str) -> Option<Temper> {
        let t = norm(s);
        Temper::ALL.into_iter().find(|x| norm(x.label()) == t)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoopStyle {
    /// A plain round loop, opened sideways to join (quick, not as strong).
    Simple,
    /// A loop closed by wrapping the tail round the stem (strong, can't open).
    #[default]
    Wrapped,
}

impl LoopStyle {
    pub fn label(self) -> &'static str {
        match self {
            LoopStyle::Simple => "simple",
            LoopStyle::Wrapped => "wrapped",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Connector {
    /// Each link's loop goes straight through the next link's loop.
    #[default]
    Direct,
    /// A jump ring between links (and to the clasp).
    JumpRing,
    /// A hand-made figure-8 link between links (Wire Parts).
    Figure8,
}

impl Connector {
    pub fn label(self) -> &'static str {
        match self {
            Connector::Direct => "direct",
            Connector::JumpRing => "jump ring",
            Connector::Figure8 => "figure-8",
        }
    }
}

/// The clasp of a bracelet or necklace.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ClaspKind {
    /// A bought clasp, chosen on the Options tab.
    #[default]
    Bought,
    /// A hand-made S-hook (Wire Parts).
    SHook,
    /// A hand-made hook and eye (Wire Parts).
    HookEye,
    /// A hand-made hook with a spiral tip, and an eye.
    SpiralHook,
    /// A hand-made hook with a bead on it, and an eye.
    BeadHook,
    /// A hand-made hook of doubled wire, and an eye.
    DoubleHook,
    /// A hand-made toggle: a bar and a ring.
    Toggle,
}

impl ClaspKind {
    pub const ALL: [ClaspKind; 7] = [
        ClaspKind::Bought,
        ClaspKind::SHook,
        ClaspKind::HookEye,
        ClaspKind::SpiralHook,
        ClaspKind::BeadHook,
        ClaspKind::DoubleHook,
        ClaspKind::Toggle,
    ];
    pub fn label(self) -> &'static str {
        match self {
            ClaspKind::Bought => "Bought (Options tab)",
            ClaspKind::SHook => "S-hook (hand-made)",
            ClaspKind::HookEye => "Hook and eye (hand-made)",
            ClaspKind::SpiralHook => "Spiral hook and eye (hand-made)",
            ClaspKind::BeadHook => "Bead hook and eye (hand-made)",
            ClaspKind::DoubleHook => "Double-wire hook and eye (hand-made)",
            ClaspKind::Toggle => "Toggle: bar and ring (hand-made)",
        }
    }
    fn key(self) -> &'static str {
        match self {
            ClaspKind::Bought => "bought",
            ClaspKind::SHook => "s-hook",
            ClaspKind::HookEye => "hook-eye",
            ClaspKind::SpiralHook => "spiral-hook",
            ClaspKind::BeadHook => "bead-hook",
            ClaspKind::DoubleHook => "double-hook",
            ClaspKind::Toggle => "toggle",
        }
    }
    /// The hook of a hook-and-eye clasp.
    pub fn hook(self) -> Option<PartKind> {
        match self {
            ClaspKind::HookEye => Some(PartKind::Hook),
            ClaspKind::SpiralHook => Some(PartKind::SpiralHook),
            ClaspKind::BeadHook => Some(PartKind::BeadHook),
            ClaspKind::DoubleHook => Some(PartKind::DoubleHook),
            _ => None,
        }
    }
    /// The hand-made clasp that uses this part, if it is a hook or toggle part.
    pub fn using(kind: PartKind) -> Option<ClaspKind> {
        match kind {
            PartKind::SHook => Some(ClaspKind::SHook),
            PartKind::Hook => Some(ClaspKind::HookEye),
            PartKind::SpiralHook => Some(ClaspKind::SpiralHook),
            PartKind::BeadHook => Some(ClaspKind::BeadHook),
            PartKind::DoubleHook => Some(ClaspKind::DoubleHook),
            PartKind::ToggleBar | PartKind::ToggleRing => Some(ClaspKind::Toggle),
            _ => None,
        }
    }
}

/// The eye a hook clasp catches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EyeKind {
    #[default]
    Figure8,
    Ring,
    Spiral,
}

impl EyeKind {
    pub const ALL: [EyeKind; 3] = [EyeKind::Figure8, EyeKind::Ring, EyeKind::Spiral];
    pub fn label(self) -> &'static str {
        match self {
            EyeKind::Figure8 => "Figure-8 eye",
            EyeKind::Ring => "Ring eye",
            EyeKind::Spiral => "Spiral eye",
        }
    }
    fn key(self) -> &'static str {
        match self {
            EyeKind::Figure8 => "figure-8",
            EyeKind::Ring => "ring",
            EyeKind::Spiral => "spiral",
        }
    }
    /// The eye made from this part, if it is one.
    pub fn of(kind: PartKind) -> Option<EyeKind> {
        match kind {
            PartKind::RingEye => Some(EyeKind::Ring),
            PartKind::SpiralEye => Some(EyeKind::Spiral),
            _ => None,
        }
    }
}

/// Earrings: bought ear wires, or hand-made French hooks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EarWireKind {
    #[default]
    Bought,
    Handmade,
}

/// Earrings: the bottom link on a bought head pin or a hand-made spiral one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeadPinKind {
    #[default]
    Bought,
    Spiral,
}

/// Gauge of hand-made ear wires (bought ones are drawn at 21 ga).
pub const EAR_WIRE_GAUGE: u32 = 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WireMode {
    /// Links repeated to a length, with the clasp at the ends.
    #[default]
    Chain,
    /// The links once, hanging from an ear wire; made as a pair.
    Earrings,
    /// Hoop earrings: the links' beads on a wire hoop that goes through the
    /// ear, closed with an eye and a catch; made as a pair.
    Hoops,
}

/// Hoop earrings: beads threaded on the hoop, or bound to its outside with thin wire.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HoopStyle {
    #[default]
    Beaded,
    Wrapped,
}

impl HoopStyle {
    pub fn label(self) -> &'static str {
        match self {
            HoopStyle::Beaded => "Beaded (beads on the hoop)",
            HoopStyle::Wrapped => "Wrapped (beads bound on with thin wire)",
        }
    }
}

/// The dangle's place in `WireDesign`'s bead lists (beside the links' 0, 1, 2…).
pub const DANGLE: usize = 99;
/// Most dangles in a cluster (earrings) or on a hoop.
pub const MAX_DANGLES: u32 = 5;

/// One link: beads on one piece of wire, in order (left to right, or top to bottom).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WireLink {
    pub beads: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WireDesign {
    pub mode: WireMode,
    /// The link pattern (links with no beads are skipped).
    pub links: Vec<WireLink>,
    pub gauge: u32,
    pub metal: Metal,
    pub temper: Temper,
    pub loop_style: LoopStyle,
    /// Inside diameter of each loop, mm.
    pub loop_mm: f64,
    /// Wraps round the stem for each wrapped loop.
    pub wraps: u32,
    /// Extra wire per wrapped loop to hold while wrapping (trimmed off), mm.
    pub grip_mm: f64,
    pub connector: Connector,
    /// Jump ring inside diameter (mm) and gauge.
    pub ring_mm: f64,
    pub ring_gauge: u32,
    /// Chain: wanted finished length, and links added (+) or taken off (-).
    pub target_length_inches: f64,
    pub length_adjust: i32,
    pub use_clasp: bool,
    pub clasp_kind: ClaspKind,
    /// Earrings: the last link is made on a head pin (one loop, at the top).
    pub headpin: bool,
    pub headpin_kind: HeadPinKind,
    pub ear_wires: EarWireKind,
    /// Wire Parts sizes, mm: figure-8 loop inside, S-hook length, hook length,
    /// spiral across; and the spiral's turns.
    pub figure8_mm: f64,
    pub shook_mm: f64,
    pub hook_mm: f64,
    pub spiral_mm: f64,
    pub spiral_turns: f64,
    /// The eye of a hook clasp, and its inside size, mm.
    pub eye_kind: EyeKind,
    pub eye_mm: f64,
    /// Toggle ring inside size, mm (the bar's length follows it).
    pub toggle_mm: f64,
    /// Stone Wraps: the cabochon and its frame.
    pub stone: crate::stone::StoneWrap,
    /// A pendant hanging from the middle of the chain (its name in the
    /// pendant list), or none. Chains only.
    pub pendant: Option<String>,
    /// Bead dangles: beads on a head pin with a loop at the top. On a chain
    /// one hangs at every `dangle_every`-th join (0: none), counted out from
    /// the middle; on earrings and hoops `dangle_count` hang at the bottom.
    pub dangle: WireLink,
    /// The Rings & Bangles tab's ring.
    pub ring: crate::ring::WireRing,
    pub dangle_every: u32,
    pub dangle_count: u32,
    /// Hoops: across (inside), the hoop wire's gauge, beaded or wrapped, and
    /// the thin wrapping wire's gauge and turns between beads.
    pub hoop_mm: f64,
    pub hoop_gauge: u32,
    pub hoop_style: HoopStyle,
    pub wrap_gauge: u32,
    pub wrap_turns: u32,
}

impl Default for WireDesign {
    fn default() -> Self {
        WireDesign {
            mode: WireMode::Chain,
            links: Vec::new(),
            gauge: 20,
            metal: Metal::Copper,
            temper: Temper::HalfHard,
            loop_style: LoopStyle::Wrapped,
            loop_mm: 3.0,
            wraps: 3,
            grip_mm: 12.0,
            connector: Connector::Direct,
            ring_mm: 4.0,
            ring_gauge: 18,
            target_length_inches: 7.5,
            length_adjust: 0,
            use_clasp: true,
            clasp_kind: ClaspKind::Bought,
            headpin: true,
            headpin_kind: HeadPinKind::Bought,
            ear_wires: EarWireKind::Bought,
            figure8_mm: 3.0,
            shook_mm: 16.0,
            hook_mm: 20.0,
            spiral_mm: 6.0,
            spiral_turns: 2.5,
            eye_kind: EyeKind::Figure8,
            eye_mm: 5.0,
            toggle_mm: 12.0,
            stone: crate::stone::StoneWrap::default(),
            pendant: None,
            dangle: WireLink::default(),
            ring: crate::ring::WireRing::default(),
            dangle_every: 0,
            dangle_count: 3,
            hoop_mm: 30.0,
            hoop_gauge: 20,
            hoop_style: HoopStyle::Beaded,
            wrap_gauge: 26,
            wrap_turns: 4,
        }
    }
}

/// Sizes of one link, worked out from the beads and the wire settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinkSize {
    /// Room the beads take on the wire, px.
    pub beads_px: f64,
    /// Outside end to outside end (loop to loop, or loop to head pin), px.
    pub length_px: f64,
    /// Wire to cut for the link (or head pin length needed), mm.
    pub wire_mm: f64,
}

impl WireDesign {
    /// Wire diameter, mm.
    pub fn d_mm(&self) -> f64 {
        gauge_mm(self.gauge)
    }
    fn d(&self) -> f64 {
        self.d_mm() * PX_PER_MM
    }
    fn ring_d(&self) -> f64 {
        gauge_mm(self.ring_gauge) * PX_PER_MM
    }
    /// Loop outside diameter, px.
    fn loop_od(&self) -> f64 {
        self.loop_mm * PX_PER_MM + 2.0 * self.d()
    }
    fn ring_od(&self) -> f64 {
        self.ring_mm * PX_PER_MM + 2.0 * self.ring_d()
    }
    /// Gauge for hand-made clasps: two sizes thicker than the links (firmer).
    pub fn clasp_gauge(&self) -> u32 {
        self.gauge.saturating_sub(2).clamp(14, 20)
    }

    /// A Wire Parts component with this design's sizes. (A bead hook is drawn
    /// with a 6 mm bead: `part_in` gives it the design's bead.)
    pub fn part(&self, kind: PartKind) -> Part {
        let cg = self.clasp_gauge();
        match kind {
            PartKind::Figure8 => Part::new(kind, self.gauge, self.figure8_mm, 1.0),
            PartKind::SHook => Part::new(kind, cg, self.shook_mm, 1.0),
            PartKind::Hook | PartKind::SpiralHook | PartKind::BeadHook | PartKind::DoubleHook => {
                Part::new(kind, cg, self.hook_mm, 1.0)
            }
            PartKind::EarWire => Part::new(kind, EAR_WIRE_GAUGE, 0.0, 1.0),
            PartKind::SpiralHeadPin => Part::new(kind, self.gauge, self.spiral_mm, self.spiral_turns),
            PartKind::ToggleRing => Part::new(kind, cg, self.toggle_mm, 1.0),
            // Long enough to lie across the ring without slipping through.
            PartKind::ToggleBar => Part::new(kind, cg, self.toggle_mm + 2.0 * gauge_mm(cg) + 8.0, 1.0),
            PartKind::RingEye | PartKind::SpiralEye => Part::new(kind, cg, self.eye_mm, 1.0),
        }
    }

    /// Like `part`, with the bead hook's bead taken from the design.
    pub fn part_in(&self, kind: PartKind, cat: &BeadCatalog) -> Part {
        let p = self.part(kind);
        match self.hook_bead() {
            Some(b) if kind == PartKind::BeadHook => p.with_bead(cat.width_of(b) / PX_PER_MM),
            _ => p,
        }
    }

    /// The bead on a bead hook: the first bead of the first link.
    pub fn hook_bead(&self) -> Option<usize> {
        self.used_links()
            .first()
            .and_then(|&i| self.links[i].beads.first().copied())
    }

    /// The eye of a hook clasp.
    pub fn eye(&self) -> Part {
        let kind = match self.eye_kind {
            EyeKind::Figure8 => PartKind::Figure8,
            EyeKind::Ring => PartKind::RingEye,
            EyeKind::Spiral => PartKind::SpiralEye,
        };
        Part::new(kind, self.clasp_gauge(), self.eye_mm, 1.0)
    }

    /// The parts of a hand-made clasp: at the start of the chain, and at its end.
    fn clasp_parts(&self, cat: &BeadCatalog) -> Option<(Part, Option<Part>)> {
        let kind = self.handmade_clasp()?;
        Some(match kind {
            ClaspKind::SHook => (self.part(PartKind::SHook), None),
            ClaspKind::Toggle => (self.part(PartKind::ToggleBar), Some(self.part(PartKind::ToggleRing))),
            _ => (self.part_in(kind.hook()?, cat), Some(self.eye())),
        })
    }

    /// The ear wire drawn (hand-made: 20 ga; bought: 21 ga).
    fn ear_part(&self) -> Part {
        let g = if self.ear_wires == EarWireKind::Handmade {
            EAR_WIRE_GAUGE
        } else {
            21
        };
        Part::new(PartKind::EarWire, g, 0.0, 1.0)
    }

    /// The hand-made clasp in use, if any.
    pub fn handmade_clasp(&self) -> Option<ClaspKind> {
        (self.mode == WireMode::Chain && self.use_clasp && self.clasp_kind != ClaspKind::Bought)
            .then_some(self.clasp_kind)
    }

    fn spiral_pin(&self) -> bool {
        self.headpin_kind == HeadPinKind::Spiral
    }

    /// The piece between links (jump ring or figure-8): outside size and wire, px.
    fn conn_od(&self) -> f64 {
        match self.connector {
            Connector::Figure8 => self.part(PartKind::Figure8).extent() * PX_PER_MM,
            _ => self.ring_od(),
        }
    }
    fn conn_d(&self) -> f64 {
        match self.connector {
            Connector::Figure8 => self.d(),
            _ => self.ring_d(),
        }
    }

    /// Stem between the beads and a loop (covered by the wraps), px.
    fn neck(&self) -> f64 {
        match self.loop_style {
            LoopStyle::Wrapped => (self.wraps.max(1) as f64 + 0.5) * self.d(),
            LoopStyle::Simple => self.d(),
        }
    }

    /// Wire used by one loop, including its wraps and holding allowance, mm.
    pub fn loop_wire_mm(&self) -> f64 {
        let d = self.d_mm();
        // The loop's centre line goes once round, plus the bend into the stem.
        let ring = PI * (self.loop_mm + d);
        match self.loop_style {
            LoopStyle::Simple => ring + d + 2.0, // a little extra to trim neatly
            LoopStyle::Wrapped => {
                // Each wrap goes round the stem: centre-line diameter = 2 wire diameters.
                let wraps = self.wraps.max(1) as f64 * PI * 2.0 * d;
                ring + (self.wraps.max(1) as f64 + 0.5) * d + wraps + self.grip_mm.max(0.0)
            }
        }
    }

    /// Moves bead `from_idx` of link `from_link` so it sits before position
    /// `to_idx` of link `to_link` (positions counted before the move; `to_idx`
    /// = the link's length puts it at the end). Returns false if nothing moved
    /// (the same place, out of range, or the target link is full).
    pub fn move_bead(&mut self, from_link: usize, from_idx: usize, to_link: usize, to_idx: usize) -> bool {
        let (Some(from), Some(to)) = (self.beads_of(from_link), self.beads_of(to_link)) else {
            return false;
        };
        if from_idx >= from.len() || to_idx > to.len() {
            return false;
        }
        if from_link == to_link {
            if to_idx == from_idx || to_idx == from_idx + 1 {
                return false; // already there
            }
            let Some(v) = self.beads_mut(from_link) else {
                return false;
            };
            let b = v.remove(from_idx);
            let at = if to_idx > from_idx { to_idx - 1 } else { to_idx };
            v.insert(at, b);
            return true;
        }
        if to.len() >= MAX_BEADS_PER_LINK {
            return false;
        }
        let Some(b) = self.beads_mut(from_link).map(|v| v.remove(from_idx)) else {
            return false;
        };
        if let Some(v) = self.beads_mut(to_link) {
            v.insert(to_idx, b);
        }
        true
    }

    /// The beads of link `i`, or of the dangle (`DANGLE`).
    pub fn beads_of(&self, i: usize) -> Option<&Vec<usize>> {
        if i == DANGLE {
            Some(&self.dangle.beads)
        } else {
            self.links.get(i).map(|l| &l.beads)
        }
    }
    pub fn beads_mut(&mut self, i: usize) -> Option<&mut Vec<usize>> {
        if i == DANGLE {
            Some(&mut self.dangle.beads)
        } else {
            self.links.get_mut(i).map(|l| &mut l.beads)
        }
    }

    /// Dangles in a cluster at the bottom of each earring, or on each hoop.
    pub fn cluster(&self) -> usize {
        if self.mode == WireMode::Chain || self.dangle.beads.is_empty() {
            0
        } else {
            self.dangle_count.min(MAX_DANGLES) as usize
        }
    }

    /// Which joins of a chain of `n_links` links get a dangle: every
    /// `dangle_every`-th, counted out both ways from the middle join (not the
    /// middle one itself when a pendant hangs there).
    pub fn dangle_joins(&self, n_links: usize, pendant: bool) -> Vec<usize> {
        if self.mode != WireMode::Chain || self.dangle_every == 0 || self.dangle.beads.is_empty() || n_links < 2 {
            return Vec::new();
        }
        let n = n_links - 1;
        let mid = (n_links / 2).saturating_sub(1) as i64;
        let every = self.dangle_every as i64;
        (0..n)
            .filter(|&j| {
                let k = j as i64 - mid;
                k % every == 0 && !(pendant && k == 0)
            })
            .collect()
    }

    /// A short name for the change from `before` to `self`, for the undo History.
    pub fn describe_change(&self, before: &WireDesign) -> String {
        let (a, b) = (before, self);
        if a.stone != b.stone {
            return b.stone.describe_change(&a.stone).to_string();
        }
        if a.ring != b.ring {
            return b.ring.describe_change(&a.ring).to_string();
        }
        if a.pendant != b.pendant {
            return match &b.pendant {
                Some(_) => "Wire: pendant".into(),
                None => "Wire: no pendant".into(),
            };
        }
        if a.dangle != b.dangle {
            let (n0, n1) = (a.dangle.beads.len(), b.dangle.beads.len());
            return format!(
                "Wire: {} the dangle",
                if n1 > n0 {
                    "bead added to"
                } else if n1 < n0 {
                    "bead taken off"
                } else {
                    "changed"
                }
            );
        }
        if a.links != b.links {
            if a.links.len() != b.links.len() {
                return format!("Wire: {} links", b.links.len());
            }
            if let Some(i) = (0..b.links.len()).find(|&i| a.links[i] != b.links[i]) {
                let (n0, n1) = (a.links[i].beads.len(), b.links[i].beads.len());
                let what = if n1 > n0 {
                    "bead added to"
                } else if n1 < n0 {
                    "bead taken off"
                } else {
                    "changed"
                };
                return format!("Wire: {what} Link {}", link_letter(i));
            }
        }
        let name = if a.mode != b.mode {
            "chain / earrings / hoops"
        } else if a.dangle_every != b.dangle_every || a.dangle_count != b.dangle_count {
            "dangles"
        } else if a.hoop_mm != b.hoop_mm
            || a.hoop_gauge != b.hoop_gauge
            || a.hoop_style != b.hoop_style
            || a.wrap_gauge != b.wrap_gauge
            || a.wrap_turns != b.wrap_turns
        {
            "hoops"
        } else if a.target_length_inches != b.target_length_inches || a.length_adjust != b.length_adjust {
            "length"
        } else if a.metal != b.metal {
            "metal"
        } else if a.gauge != b.gauge {
            "gauge"
        } else if a.temper != b.temper {
            "temper"
        } else if a.loop_style != b.loop_style || a.loop_mm != b.loop_mm || a.wraps != b.wraps || a.grip_mm != b.grip_mm
        {
            "loops"
        } else if a.connector != b.connector || a.ring_mm != b.ring_mm || a.ring_gauge != b.ring_gauge {
            "joins"
        } else if a.use_clasp != b.use_clasp || a.clasp_kind != b.clasp_kind || a.eye_kind != b.eye_kind {
            "clasp"
        } else if a.headpin != b.headpin || a.headpin_kind != b.headpin_kind {
            "head pin"
        } else if a.ear_wires != b.ear_wires {
            "ear wires"
        } else if a.figure8_mm != b.figure8_mm
            || a.shook_mm != b.shook_mm
            || a.hook_mm != b.hook_mm
            || a.spiral_mm != b.spiral_mm
            || a.spiral_turns != b.spiral_turns
            || a.eye_mm != b.eye_mm
            || a.toggle_mm != b.toggle_mm
        {
            "part sizes"
        } else {
            "change"
        };
        format!("Wire: {name}")
    }

    /// Removes links with no beads, except link `keep` (the one being filled in).
    /// Returns where link `keep` is afterwards.
    pub fn remove_empty_links(&mut self, keep: usize) -> usize {
        let mut new_keep = 0;
        let mut i = 0;
        let old = std::mem::take(&mut self.links);
        for (k, l) in old.into_iter().enumerate() {
            if k == keep {
                new_keep = i;
            }
            if !l.beads.is_empty() || k == keep {
                self.links.push(l);
                i += 1;
            }
        }
        new_keep.min(self.links.len().saturating_sub(1))
    }

    /// The links actually used in the pattern (those with beads).
    pub fn used_links(&self) -> Vec<usize> {
        (0..self.links.len())
            .filter(|&i| !self.links[i].beads.is_empty())
            .collect()
    }

    /// Size of link `i`. `headpin`: made on a head pin (one loop at the top).
    pub fn link_size(&self, i: usize, cat: &BeadCatalog, headpin: bool) -> LinkSize {
        let beads_px: f64 = self
            .beads_of(i)
            .map_or(0.0, |v| v.iter().map(|&b| cat.width_of(b)).sum());
        let end = self.neck() + self.loop_od();
        let beads_mm = beads_px / PX_PER_MM;
        if headpin && self.spiral_pin() {
            let sp = self.part(PartKind::SpiralHeadPin);
            LinkSize {
                beads_px,
                length_px: end + beads_px + sp.extent() * PX_PER_MM,
                wire_mm: beads_mm + self.loop_wire_mm() + sp.path_len(),
            }
        } else if headpin {
            let head = self.d() * 1.2;
            LinkSize {
                beads_px,
                length_px: end + beads_px + head,
                wire_mm: beads_mm + self.loop_wire_mm() + head / PX_PER_MM,
            }
        } else {
            LinkSize {
                beads_px,
                length_px: 2.0 * end + beads_px,
                wire_mm: beads_mm + 2.0 * self.loop_wire_mm(),
            }
        }
    }

    /// Change in length at each join between two links: negative when the loops
    /// overlap (two loops hooked together sit one wire inside each other).
    pub fn joint_px(&self) -> f64 {
        match self.connector {
            Connector::Direct => -2.0 * self.d(),
            _ => self.conn_od() - 2.0 * (self.d() + self.conn_d()),
        }
    }

    /// Extra length at each end of a chain between the last link and the clasp
    /// (only when there is a clasp).
    fn end_joint_px(&self) -> f64 {
        match self.connector {
            Connector::Direct => -self.d(),
            _ => self.conn_od() - (self.d() + self.conn_d()) - self.conn_d(),
        }
    }

    /// The clasp used (index into `parts.clasps`), if any.
    fn clasp(&self, clasp: Option<usize>, parts: &Parts) -> Option<usize> {
        clasp.filter(|&c| {
            self.use_clasp
                && self.clasp_kind == ClaspKind::Bought
                && self.mode == WireMode::Chain
                && c < parts.clasps.len()
        })
    }

    /// What a hand-made clasp adds to a chain's length, px.
    fn handmade_clasp_px(&self, parts: &Parts) -> f64 {
        let Some(&first) = self.used_links().first() else {
            return 0.0;
        };
        self.length_px(&[first], parts, None) - self.link_size(first, parts.beads, false).length_px
    }

    /// How much shorter a chain with a hand-made clasp is when closed: the hook
    /// sits over the loop (or eye) at the other end, px.
    fn worn_overlap_px(&self) -> f64 {
        match self.handmade_clasp() {
            Some(ClaspKind::SHook) => self.loop_od() + self.part(PartKind::SHook).d() * PX_PER_MM,
            Some(ClaspKind::Toggle) => {
                // Closed, the bar lies across the middle of the ring.
                let ring = self.part(PartKind::ToggleRing);
                self.part(PartKind::ToggleBar).extent() * PX_PER_MM + (ring.size / 2.0 + ring.d()) * PX_PER_MM
            }
            Some(k) => {
                let e = self.eye();
                let hook = self.part(k.hook().unwrap_or(PartKind::Hook));
                (e.size + 2.0 * e.d()) * PX_PER_MM + hook.d() * PX_PER_MM
            }
            None => 0.0,
        }
    }

    /// The order of links on the piece (indices into `links`).
    /// Chain: the pattern repeated to the wanted length, then the adjustment.
    /// Earrings: the pattern once, top to bottom.
    pub fn build(&self, parts: &Parts, clasp: Option<usize>) -> Vec<usize> {
        let cat = parts.beads;
        let used = self.used_links();
        if used.is_empty() {
            return Vec::new();
        }
        if self.mode != WireMode::Chain {
            return used;
        }
        let clasp_px = match self.clasp(clasp, parts) {
            Some(c) => parts.clasps[c].width_px() + 2.0 * self.end_joint_px(),
            None if self.handmade_clasp().is_some() => self.handmade_clasp_px(parts),
            None => 0.0,
        };
        let room = self.target_length_inches.clamp(1.0, 40.0) * crate::catalog::PX_PER_INCH - clasp_px;
        let sizes: Vec<f64> = used.iter().map(|&i| self.link_size(i, cat, false).length_px).collect();
        let mut out = Vec::new();
        let mut total = 0.0;
        for k in 0..2000 {
            let add = sizes[k % used.len()] + if k == 0 { 0.0 } else { self.joint_px() };
            // Stop when the next link would go further past the length than stopping short.
            if k > 0 && total + add / 2.0 > room {
                break;
            }
            total += add;
            out.push(used[k % used.len()]);
        }
        if self.length_adjust > 0 {
            for _ in 0..self.length_adjust as usize {
                out.push(used[out.len() % used.len()]);
            }
        } else if self.length_adjust < 0 {
            let n = (self.length_adjust.unsigned_abs() as usize).min(out.len().saturating_sub(1));
            out.truncate(out.len() - n);
        }
        out
    }

    /// Finished length in px: chain end to end with the clasp, or one earring's
    /// drop from the top of the ear wire's loop.
    pub fn length_px(&self, seq: &[usize], parts: &Parts, clasp: Option<usize>) -> f64 {
        if seq.is_empty() {
            return 0.0;
        }
        if self.mode == WireMode::Hoops {
            let mut scratch = WireDrawing::default();
            return self.draw_hoop(&mut scratch, parts, seq, 0.0);
        }
        if self.mode == WireMode::Earrings || self.handmade_clasp().is_some() {
            // Walk the drawing, so the length always matches what is shown.
            let mut scratch = WireDrawing::default();
            let mut pen = Pen {
                map: PathMap::Straight,
                dr: &mut scratch,
                metal: self.metal,
            };
            if self.mode == WireMode::Earrings {
                return self.draw_earring(&mut pen, seq, parts);
            }
            return self.draw_chain(&mut pen, seq, parts, clasp) - self.worn_overlap_px();
        }
        let cat = parts.beads;
        let links: f64 = seq
            .iter()
            .enumerate()
            .map(|(k, &i)| self.link_size(i, cat, self.is_headpin(k, seq.len())).length_px)
            .sum();
        let joins = (seq.len() - 1) as f64 * self.joint_px();
        let clasp_px = self
            .clasp(clasp, parts)
            .map_or(0.0, |c| parts.clasps[c].width_px() + 2.0 * self.end_joint_px());
        links + joins + clasp_px
    }

    fn is_headpin(&self, k: usize, len: usize) -> bool {
        self.mode == WireMode::Earrings && self.headpin && self.cluster() == 0 && k + 1 == len
    }

    /// Number of jump rings or figure-8s for one piece: between links, plus one
    /// to each end of a chain with a clasp (the S-hook only at its fixed end),
    /// or one above each link (earrings, the first to the ear wire).
    fn conn_count(&self, n_links: usize, has_clasp: bool) -> usize {
        if self.connector == Connector::Direct || n_links == 0 {
            return 0;
        }
        match (self.mode, self.handmade_clasp()) {
            (WireMode::Earrings, _) => n_links,
            (WireMode::Hoops, _) => 0,
            (WireMode::Chain, Some(ClaspKind::SHook)) => n_links,
            (WireMode::Chain, Some(_)) => n_links + 1,
            (WireMode::Chain, _) => n_links - 1 + if has_clasp { 2 } else { 0 },
        }
    }

    fn wire_name(&self, gauge: u32) -> String {
        format!(
            "Wire {}ga {} {}",
            gauge,
            self.metal.key(),
            self.temper.label().replace(' ', "-")
        )
    }

    /// Everything needed to make the piece.
    pub fn report(&self, parts: &Parts, clasp: Option<usize>) -> WireReport {
        let cat = parts.beads;
        let seq = self.build(parts, clasp);
        let mut r = WireReport::default();
        if seq.is_empty() {
            return r;
        }
        if self.mode == WireMode::Hoops {
            return self.hoop_report(parts, &seq);
        }
        let pieces = if self.mode == WireMode::Earrings { 2 } else { 1 };
        let length_in = px_to_inches(self.length_px(&seq, parts, clasp));
        r.length_inches = length_in;

        // Beads, in order of first appearance.
        for &li in &seq {
            for &b in &self.links[li].beads {
                let Some(info) = cat.get(b) else { continue };
                match r.items.iter_mut().find(|(_, n)| *n == info.name) {
                    Some(e) => e.0 += pieces,
                    None => r.items.push((pieces, info.name.clone())),
                }
            }
        }

        // Wire, kept per gauge (links, and any hand-made parts).
        let mut wire: Vec<(u32, f64)> = vec![(self.gauge, 0.0)];
        let mut add_wire = |g: u32, mm: f64| match wire.iter_mut().find(|w| w.0 == g) {
            Some(w) => w.1 += mm,
            None => wire.push((g, mm)),
        };
        // One cut length per kind of link.
        let mut cuts: Vec<(usize, usize, f64)> = Vec::new(); // (link, count, mm each)
        let mut headpin: Option<(usize, f64)> = None;
        for (k, &li) in seq.iter().enumerate() {
            let hp = self.is_headpin(k, seq.len());
            let size = self.link_size(li, cat, hp);
            if hp {
                headpin = Some((li, size.wire_mm));
                if self.spiral_pin() {
                    add_wire(self.gauge, size.wire_mm * pieces as f64);
                }
                continue;
            }
            add_wire(self.gauge, size.wire_mm * pieces as f64);
            match cuts.iter_mut().find(|c| c.0 == li) {
                Some(c) => c.1 += pieces,
                None => cuts.push((li, pieces, size.wire_mm)),
            }
        }
        // Hand-made parts: (what, count, the part).
        let n_conn = self.conn_count(seq.len(), self.clasp(clasp, parts).is_some()) * pieces;
        let mut made: Vec<(&str, usize, Part)> = Vec::new();
        if self.connector == Connector::Figure8 && n_conn > 0 {
            made.push(("Figure-8 links", n_conn, self.part(PartKind::Figure8)));
        }
        if let Some((first, last)) = self.clasp_parts(cat) {
            let name = |p: &Part| match p.kind {
                PartKind::Figure8 => "Figure-8 eye",
                k => k.label(),
            };
            made.push((name(&first), 1, first));
            if let Some(p) = last {
                made.push((name(&p), 1, p));
            }
            if first.kind == PartKind::BeadHook {
                if let Some(info) = self.hook_bead().and_then(|b| cat.get(b)) {
                    match r.items.iter_mut().find(|(_, n)| *n == info.name) {
                        Some(e) => e.0 += 1,
                        None => r.items.push((1, info.name.clone())),
                    }
                }
            }
        }
        if self.mode == WireMode::Earrings && self.ear_wires == EarWireKind::Handmade {
            made.push(("Ear wires", 2, self.ear_part()));
        }
        for (_, n, part) in &made {
            add_wire(part.gauge, part.wire_mm() * *n as f64);
        }
        // Dangles: their beads, and a head pin each (or wire for a spiral one).
        let has_pendant = self.pendant_index(parts).is_some() && seq.len() >= 2;
        let n_dangles = match self.mode {
            WireMode::Chain => self.dangle_joins(seq.len(), has_pendant).len(),
            _ => self.cluster() * pieces,
        };
        let dangle_need = self.link_size(DANGLE, cat, true).wire_mm;
        if n_dangles > 0 {
            if self.spiral_pin() {
                add_wire(self.gauge, dangle_need * n_dangles as f64);
            }
            self.add_dangle_items(&mut r, cat, n_dangles, dangle_need);
        }
        let rings = if self.connector == Connector::JumpRing {
            n_conn
        } else {
            0
        };
        let wire_in: f64 = wire.iter().map(|w| w.1).sum::<f64>() / 25.4;
        let main_in = wire[0].1 / 25.4;
        r.wire_inches = wire_in;
        for &(g, mm) in &wire {
            if mm > 0.0 {
                r.items
                    .push(((mm / 25.4).ceil() as usize, format!("{} (inches)", self.wire_name(g))));
            }
        }
        if rings > 0 {
            r.items.push((
                rings,
                format!(
                    "JumpRing {}mm {}ga {}",
                    fmt_num(self.ring_mm),
                    self.ring_gauge,
                    self.metal.key()
                ),
            ));
        }
        let mut headpin_text = None;
        if let (Some((li, need_mm)), true) = (headpin, self.spiral_pin()) {
            headpin_text = Some((li, need_mm / 25.4, String::new()));
        } else if let Some((li, need_mm)) = headpin {
            let need_in = need_mm / 25.4;
            let name = match HEAD_PIN_INCHES.iter().find(|&&l| l >= need_in) {
                Some(l) => format!("HeadPin {}in {}ga {}", fmt_num(*l), self.gauge, self.metal.key()),
                None => format!(
                    "HeadPin {}ga {} (make from {:.1} in of wire)",
                    self.gauge,
                    self.metal.key(),
                    need_in
                ),
            };
            r.items.push((pieces, name.clone()));
            headpin_text = Some((li, need_in, name));
        }
        if self.mode == WireMode::Earrings && self.ear_wires == EarWireKind::Bought {
            r.items.push((2, format!("EarWire {}", self.metal.key())));
        }
        if let Some(c) = self.clasp(clasp, parts) {
            r.items.push((1, format!("{} (clasp)", parts.clasps[c].name)));
        }
        let pendant = self.pendant_index(parts).filter(|_| seq.len() >= 2);
        if let Some(p) = pendant {
            r.items.push((
                1,
                format!("{} (pendant)", parts.pendants.get(p).map_or("", |b| b.name.as_str())),
            ));
        }

        // Summary lines.
        let what = match self.mode {
            WireMode::Chain => "Finished length",
            WireMode::Earrings | WireMode::Hoops => "Drop (each earring)",
        };
        r.summary
            .push(format!("{what}: {:.2} in ({:.1} cm)", length_in, length_in * 2.54));
        r.summary.push(format!(
            "Wire: {:.1} in of {} ga ({:.2} mm) {} {}",
            main_in,
            self.gauge,
            self.d_mm(),
            self.temper.label(),
            self.metal.in_text()
        ));
        for &(g, mm) in wire.iter().skip(1) {
            r.summary.push(format!(
                "  and {:.1} in of {} ga ({:.2} mm) for the hand-made parts",
                mm / 25.4,
                g,
                gauge_mm(g)
            ));
        }
        r.summary.push(format!(
            "Links: {}{}, {} loops, {} ({} mm inside)",
            seq.len(),
            if pieces == 2 { " per earring" } else { "" },
            self.loop_style.label(),
            self.connector.label(),
            fmt_num(self.loop_mm)
        ));

        // Cut list.
        for &(li, count, mm) in &cuts {
            r.cut_list.push(format!(
                "Link {}: cut {} x {:.2} in ({:.0} mm)",
                link_letter(li),
                count,
                mm / 25.4,
                mm
            ));
        }
        if let Some((li, need_in, name)) = &headpin_text {
            if self.spiral_pin() {
                r.cut_list.push(format!(
                    "Link {} (bottom, spiral head pin): cut {} x {:.2} in ({:.0} mm)",
                    link_letter(*li),
                    pieces,
                    need_in,
                    need_in * 25.4
                ));
            } else {
                r.cut_list.push(format!(
                    "Link {} (bottom): {} x {} - needs {:.2} in",
                    link_letter(*li),
                    pieces,
                    name,
                    need_in
                ));
            }
        }
        for (what, n, part) in &made {
            r.cut_list.push(format!(
                "{what}: cut {n} x {:.2} in ({:.0} mm) of {} ga",
                part.wire_mm() / 25.4,
                part.wire_mm(),
                part.gauge
            ));
        }

        if n_dangles > 0 {
            r.cut_list.push(self.dangle_cut(n_dangles, dangle_need));
        }

        // Instructions.
        let mut step = 0;
        let mut s = |r: &mut WireReport, t: String| {
            step += 1;
            r.steps.push(format!("{step}. {t}"));
        };
        let loop_how = match self.loop_style {
            LoopStyle::Wrapped => format!(
                "a wrapped loop: bend the wire 90 degrees, form a {} mm loop round the round-nose pliers, then wrap the tail {} times down the stem and trim it",
                fmt_num(self.loop_mm),
                self.wraps.max(1)
            ),
            LoopStyle::Simple => format!(
                "a simple loop: bend the wire 90 degrees about {:.0} mm above the bead, then roll a {} mm loop with round-nose pliers",
                (PI * (self.loop_mm + self.d_mm()) * 0.8).round(),
                fmt_num(self.loop_mm)
            ),
        };
        let pieces_to_cut = cuts.iter().map(|c| c.1).sum::<usize>()
            + made.iter().map(|m| m.1).sum::<usize>()
            + if headpin_text.is_some() && self.spiral_pin() {
                pieces
            } else {
                0
            };
        if pieces_to_cut > 0 {
            s(
                &mut r,
                format!("Cut the wire as in the cut list ({pieces_to_cut} pieces)."),
            );
        }
        if !made.is_empty() || (headpin_text.is_some() && self.spiral_pin()) {
            // In a sentence: "figure-8 links", "hook clasp", but "S-hook clasp".
            let lower = |t: &str| match t.chars().nth(1) {
                Some('-') => t.to_string(),
                _ => t[..1].to_lowercase() + &t[1..],
            };
            let mut names: Vec<String> = made.iter().map(|m| lower(m.0)).collect();
            if headpin_text.is_some() && self.spiral_pin() {
                names.push("spiral head pins".into());
            }
            s(
                &mut r,
                format!("Make the {} (the Wire Parts tab shows how).", join_words(&names)),
            );
        }
        s(&mut r, format!("For each link, make {loop_how}."));
        s(&mut r, "Slide the link's beads on, snug against the first loop.".into());
        match (self.loop_style, self.connector) {
            (LoopStyle::Wrapped, Connector::Direct) => s(
                &mut r,
                "Form the second loop, hook it through the loop of the previous link (or the clasp), THEN wrap it closed - wrapped loops can't be opened afterwards.".into(),
            ),
            (LoopStyle::Simple, Connector::Direct) => s(
                &mut r,
                "Make the second loop. To join links, open a loop sideways (twist, don't pull apart), hook the next link on and twist it closed.".into(),
            ),
            (_, Connector::Figure8) => {
                s(&mut r, "Make the second loop to finish the link.".into());
                s(
                    &mut r,
                    "Join the links with the figure-8 links: open a loop of the figure-8 sideways, hook it on and close it flush.".into(),
                );
            }
            (_, Connector::JumpRing) => {
                s(&mut r, "Make the second loop to finish the link.".into());
                s(
                    &mut r,
                    format!(
                        "Join the links with {} mm jump rings: open each ring sideways with two pairs of pliers, hook both loops on, close it flush.",
                        fmt_num(self.ring_mm)
                    ),
                );
            }
        }
        if n_dangles > 0 {
            let pin = if self.spiral_pin() {
                "a spiral head pin"
            } else {
                "a head pin"
            };
            let how = match self.loop_style {
                LoopStyle::Wrapped => "a wrapped loop at the top, hooked on before you wrap it closed",
                LoopStyle::Simple => "a simple loop at the top, opened sideways to hook it on",
            };
            let place = match self.mode {
                WireMode::Chain => {
                    let at = if self.dangle_every == 1 {
                        "at every join".to_string()
                    } else {
                        format!(
                            "at every {} join, counting out from the middle",
                            ordinal(self.dangle_every as usize)
                        )
                    };
                    let on = match self.connector {
                        Connector::Direct => "round the two loops where the links meet",
                        Connector::JumpRing => "on the jump ring",
                        Connector::Figure8 => "on the figure-8",
                    };
                    format!(
                        "{at}, {on}{}",
                        if has_pendant {
                            " (the middle one has the pendant)"
                        } else {
                            ""
                        }
                    )
                }
                _ => format!(
                    "{} on the bottom loop of each earring, before you close it",
                    self.cluster()
                ),
            };
            s(
                &mut r,
                format!("Dangles: make {n_dangles}. Thread the dangle's beads onto {pin} and make {how}. Hang them {place}."),
            );
        }
        match self.mode {
            WireMode::Chain if self.clasp(clasp, parts).is_some() => {
                s(&mut r, "Attach the clasp halves to the end loops.".into())
            }
            WireMode::Chain => match self.handmade_clasp() {
                Some(ClaspKind::SHook) => s(
                    &mut r,
                    "Squeeze one hook of the S-hook shut onto the first link; the other hook catches the loop at the far end.".into(),
                ),
                Some(ClaspKind::Toggle) => s(
                    &mut r,
                    "Fix the toggle bar's loop to the first link and the ring's small loop to the last link. The bar end must pass through the ring: if a bulky link stops it, add a jump ring or two by the bar.".into(),
                ),
                Some(_) => s(
                    &mut r,
                    format!(
                        "Fix the hook's loop to the first link and the {} to the last link (open their loops sideways).",
                        self.eye_kind.label().to_lowercase()
                    ),
                ),
                None => {}
            },
            WireMode::Earrings => {
                if headpin_text.is_some() {
                    let pin = if self.spiral_pin() { "spiral head pin" } else { "head pin" };
                    s(&mut r, format!("Bottom link: thread the beads onto the {pin} and make one loop at the top."));
                }
                s(&mut r, "Open the ear wire's loop sideways, hook the top link on and close it. Make the second earring the same way.".into());
            }
            WireMode::Hoops => {}
        }
        if pendant.is_some() {
            let k = seq.len() / 2;
            s(
                &mut r,
                format!(
                    "Pendant: before closing the chain, thread it through the pendant's bail and slide the pendant to the middle, where the {} and {} links meet (counting from one end){}.",
                    ordinal(k),
                    ordinal(k + 1),
                    if seq.len() % 2 == 1 { " (with an odd number of links it hangs a little to one side: add or take off a link to centre it)" } else { "" }
                ),
            );
        }
        if self.temper == Temper::DeadSoft {
            s(
                &mut r,
                "Dead-soft wire: tumble or gently hammer the loops to work-harden them.".into(),
            );
        }
        r
    }

    // ----- drawing ---------------------------------------------------------------

    /// The piece laid out for drawing. `view`: how a chain is shown.
    pub fn layout(&self, parts: &Parts, clasp: Option<usize>, view: WireView) -> WireDrawing {
        let cat = parts.beads;
        let seq = self.build(parts, clasp);
        let mut dr = WireDrawing::default();
        if seq.is_empty() {
            return dr;
        }
        match self.mode {
            WireMode::Chain => {
                let total = self.length_px(&seq, parts, clasp);
                let map = match view {
                    WireView::Straight => PathMap::Straight,
                    WireView::Hanging(spread) => {
                        let half = total * spread.clamp(0.1, 1.0) / 2.0;
                        PathMap::Hanging(Catenary::new((-half, 0.0), (half, 0.0), total))
                    }
                    WireView::Held(l, r) => PathMap::Hanging(Catenary::new(
                        (l.0 * total, l.1 * total),
                        (r.0 * total, r.1 * total),
                        total,
                    )),
                    WireView::Arc(deg) => {
                        let theta = deg.clamp(1.0, 360.0).to_radians();
                        PathMap::Arc {
                            radius: total / theta,
                            theta,
                            cx: 0.0,
                            cy: 0.0,
                        }
                    }
                };
                let mut pen = Pen {
                    map,
                    dr: &mut dr,
                    metal: self.metal,
                };
                let (_, joins) = self.draw_chain_joins(&mut pen, &seq, parts, clasp);
                // The pendant hangs upright from where the middle two links meet.
                let middle = (seq.len() / 2).checked_sub(1).and_then(|k| joins.get(k));
                let pendant = self.pendant_index(parts).filter(|_| middle.is_some());
                // Dangles hang straight down from their joins.
                for j in self.dangle_joins(seq.len(), pendant.is_some()) {
                    if let Some(&at) = joins.get(j) {
                        let (x, y, _) = map.at(at, 0.0);
                        self.draw_dangle(&mut dr, cat, x, y, 90.0);
                    }
                }
                if let (Some(p), Some(&at)) = (pendant, middle) {
                    let (x, y, _) = map.at(at, 0.0);
                    if let Some(pl) = placed(Piece::Pendant(p), parts, x, y, 0.0) {
                        dr.pieces.push(pl);
                    }
                }
            }
            WireMode::Hoops => {
                let gap = self.hoop_mm.clamp(10.0, 80.0) * PX_PER_MM + 14.0 * PX_PER_MM;
                for e in 0..2 {
                    self.draw_hoop(&mut dr, parts, &seq, e as f64 * gap);
                }
            }
            WireMode::Earrings => {
                let widest = seq
                    .iter()
                    .flat_map(|&i| self.links[i].beads.iter())
                    .filter_map(|&b| cat.get(b))
                    .map(|b| b.height_px as f64)
                    .fold(EAR_WIRE_WIDTH * PX_PER_MM, f64::max);
                // A cluster of dangles fans out: leave room for it.
                let fan = if self.cluster() > 1 {
                    2.0 * self.link_size(DANGLE, cat, true).length_px
                        * (self.fan_step(cat) / 2.0 * (self.cluster() - 1) as f64)
                            .to_radians()
                            .sin()
                } else {
                    0.0
                };
                let gap = widest.max(fan) + 12.0 * PX_PER_MM;
                for e in 0..2 {
                    let mut pen = Pen {
                        map: PathMap::Vertical(e as f64 * gap),
                        dr: &mut dr,
                        metal: self.metal,
                    };
                    self.draw_earring(&mut pen, &seq, parts);
                }
            }
        }
        dr
    }

    /// The dangles' beads and head pins in the material list.
    fn add_dangle_items(&self, r: &mut WireReport, cat: &BeadCatalog, n: usize, need_mm: f64) {
        for &b in &self.dangle.beads {
            let Some(info) = cat.get(b) else { continue };
            match r.items.iter_mut().find(|(_, x)| *x == info.name) {
                Some(e) => e.0 += n,
                None => r.items.push((n, info.name.clone())),
            }
        }
        if !self.spiral_pin() {
            r.items.push((n, self.headpin_name(need_mm / 25.4)));
        }
    }

    /// A bought head pin long enough for `need_in` inches.
    fn headpin_name(&self, need_in: f64) -> String {
        match HEAD_PIN_INCHES.iter().find(|&&l| l >= need_in) {
            Some(l) => format!("HeadPin {}in {}ga {}", fmt_num(*l), self.gauge, self.metal.key()),
            None => format!(
                "HeadPin {}ga {} (make from {:.1} in of wire)",
                self.gauge,
                self.metal.key(),
                need_in
            ),
        }
    }

    fn dangle_cut(&self, n: usize, need_mm: f64) -> String {
        if self.spiral_pin() {
            format!(
                "Dangles (spiral head pins): cut {n} x {:.2} in ({:.0} mm)",
                need_mm / 25.4,
                need_mm
            )
        } else {
            format!(
                "Dangles: {n} x {} - needs {:.2} in",
                self.headpin_name(need_mm / 25.4),
                need_mm / 25.4
            )
        }
    }

    /// Draws a dangle hanging from (x, y) towards `angle` degrees (90 = straight
    /// down), its loop round that point. Returns its lowest point's y.
    fn draw_dangle(&self, dr: &mut WireDrawing, cat: &BeadCatalog, x: f64, y: f64, angle: f64) -> f64 {
        let mut pen = Pen {
            map: PathMap::Ray { x, y, a: angle },
            dr,
            metal: self.metal,
        };
        let start = -1.5 * self.d();
        let end = self.link(&mut pen, DANGLE, cat, start, false, true);
        y + end * angle.to_radians().sin()
    }

    /// Degrees between neighbouring dangles in a cluster: enough for their
    /// first beads to sit side by side, within reason.
    fn fan_step(&self, cat: &BeadCatalog) -> f64 {
        let first = self.dangle.beads.first().copied();
        let h = self
            .dangle
            .beads
            .iter()
            .filter_map(|&b| cat.get(b))
            .map(|b| b.height_px as f64)
            .fold(0.0, f64::max);
        let reach = self.loop_od() + self.neck() + first.map_or(0.0, |b| cat.width_of(b) / 2.0);
        (h * 0.85 / reach.max(1.0))
            .clamp(0.0, 1.0)
            .asin()
            .to_degrees()
            .clamp(12.0, 30.0)
    }

    /// A cluster of `n` dangles fanned out below (x, y); returns the lowest point.
    fn draw_cluster(&self, dr: &mut WireDrawing, cat: &BeadCatalog, x: f64, y: f64, n: usize) -> f64 {
        let step = self.fan_step(cat);
        let mut low = y;
        // The outer ones first, so the middle one is in front.
        let mut order: Vec<usize> = (0..n).collect();
        let mid = (n as f64 - 1.0) / 2.0;
        order.sort_by(|&a, &b| (b as f64 - mid).abs().total_cmp(&(a as f64 - mid).abs()));
        for k in order {
            let a = 90.0 + (k as f64 - mid) * step;
            low = low.max(self.draw_dangle(dr, cat, x, y, a));
        }
        low
    }

    fn hoop_d(&self) -> f64 {
        gauge_mm(self.hoop_gauge) * PX_PER_MM
    }

    /// Draws one hoop earring, its top at y = 0 and centred on x = `cx`.
    /// Returns its lowest point (the drop).
    fn draw_hoop(&self, dr: &mut WireDrawing, parts: &Parts, seq: &[usize], cx: f64) -> f64 {
        let cat = parts.beads;
        let hd = self.hoop_d();
        let wd = gauge_mm(self.wrap_gauge) * PX_PER_MM;
        let r = (self.hoop_mm.clamp(10.0, 80.0) * PX_PER_MM + hd) / 2.0;
        let map = PathMap::Arc {
            radius: r,
            theta: TAU,
            cx,
            cy: r,
        };
        let total = TAU * r;
        let wrapped = self.hoop_style == HoopStyle::Wrapped;
        // The eye: a small loop rolled at the left end, at the top; the right
        // end runs past the top and turns up through it (the catch).
        let re = (2.0 * PX_PER_MM + hd) / 2.0;
        let eye = (cx - 1.3 * re, -0.6 * re);
        let s0 = (2.4 * re / r).min(0.5) * r;
        let s1 = total - 0.3 * re;
        {
            let mut pen = Pen {
                map,
                dr: &mut *dr,
                metal: self.metal,
            };
            let n = 180;
            let pts: Vec<(f64, f64)> = (0..=n).map(|k| (s0 + (s1 - s0) * k as f64 / n as f64, 0.0)).collect();
            pen.wire(pts, false, hd, true);
        }
        {
            let mut flat = Pen {
                map: PathMap::Straight,
                dr: &mut *dr,
                metal: self.metal,
            };
            let ring: Vec<(f64, f64)> = (0..32)
                .map(|k| {
                    let a = TAU * k as f64 / 32.0;
                    (eye.0 + re * a.cos(), eye.1 + re * a.sin())
                })
                .collect();
            flat.wire(ring, true, hd, false);
            let (ex, ey, _) = map.at(s1, 0.0);
            flat.wire(vec![(ex, ey), (eye.0, ey), (eye.0, eye.1 - 1.9 * re)], false, hd, false);
        }

        // What goes along the bottom: beads, dangles' loops, and (wrapped) the turns between.
        #[derive(Clone, Copy)]
        enum It {
            Bead(usize),
            Dangle,
            Turns,
        }
        let beads: Vec<usize> = seq.iter().flat_map(|&i| self.links[i].beads.iter().copied()).collect();
        let m = beads.len();
        let nd = self.cluster();
        // Each dangle goes in the slot (before bead k, k = 0..=m) nearest the middle.
        let mut slots: Vec<usize> = (0..=m).collect();
        slots.sort_by(|&a, &b| {
            let c = m as f64 / 2.0;
            (a as f64 - c).abs().total_cmp(&(b as f64 - c).abs()).then(a.cmp(&b))
        });
        let mut per_slot = vec![0usize; m + 1];
        for k in 0..nd {
            per_slot[slots[k % slots.len()]] += 1;
        }
        let mut items = Vec::new();
        if wrapped && m > 0 {
            items.push(It::Turns);
        }
        for k in 0..=m {
            for _ in 0..per_slot[k] {
                items.push(It::Dangle);
            }
            if k < m {
                items.push(It::Bead(beads[k]));
                if wrapped {
                    items.push(It::Turns);
                }
            }
        }
        let turns_len = self.wrap_turns.max(1) as f64 * 1.1 * wd;
        let dangle_len = self.loop_od() + 0.5 * PX_PER_MM;
        let len = |it: &It| match *it {
            It::Bead(b) => cat.width_of(b),
            It::Dangle => dangle_len,
            It::Turns => turns_len,
        };
        let span: f64 = items.iter().map(len).sum();
        let mut s = total / 2.0 - span / 2.0;
        let mut low = map.at(total / 2.0, hd / 2.0).1;
        let (first, last) = (s, s + span);
        let mut pen = Pen {
            map,
            dr: &mut *dr,
            metal: self.metal,
        };
        let mut hangs = Vec::new();
        for it in &items {
            let l = len(it);
            match *it {
                It::Bead(b) => {
                    // Threaded: on the hoop. Wrapped: sitting on its outside.
                    let t = if wrapped {
                        hd / 2.0 + cat.get(b).map_or(0.0, |i| i.height_px as f64) / 2.0 * 0.75
                    } else {
                        0.0
                    };
                    let (x, y, a) = map.at(s + l / 2.0, t);
                    if let Some(p) = placed(Piece::Bead(b), parts, x, y, a) {
                        low = low.max(y + cat.get(b).map_or(0.0, |i| i.height_px as f64) / 2.0);
                        pen.dr.pieces.push(p);
                    }
                }
                It::Dangle => hangs.push(map.at(s + l / 2.0, hd / 2.0)),
                It::Turns => {
                    let n = self.wrap_turns.max(1);
                    for k in 0..n {
                        let c = s + (k as f64 + 0.5) * 1.1 * wd;
                        pen.wire(
                            vec![
                                (c - 0.45 * wd, -hd / 2.0 - wd / 2.0),
                                (c + 0.45 * wd, hd / 2.0 + wd / 2.0),
                            ],
                            false,
                            wd,
                            false,
                        );
                    }
                }
            }
            s += l;
        }
        if wrapped && m > 0 {
            // The thin wire runs through the beads, along the outside of the hoop.
            let t = hd / 2.0 + wd / 2.0;
            let n = 60;
            let pts = (0..=n)
                .map(|k| (first + (last - first) * k as f64 / n as f64, t))
                .collect();
            pen.wire(pts, false, wd, true);
        }
        for (x, y, _) in hangs {
            low = low.max(self.draw_dangle(dr, cat, x, y, 90.0));
        }
        low
    }

    /// Hoop earrings: what to buy, cut and do.
    fn hoop_report(&self, parts: &Parts, seq: &[usize]) -> WireReport {
        let cat = parts.beads;
        let mut r = WireReport::default();
        let pieces = 2;
        let hd = gauge_mm(self.hoop_gauge);
        let wd = gauge_mm(self.wrap_gauge);
        let beads: Vec<usize> = seq.iter().flat_map(|&i| self.links[i].beads.iter().copied()).collect();
        let mut scratch = WireDrawing::default();
        let drop_in = px_to_inches(self.draw_hoop(&mut scratch, parts, seq, 0.0));
        r.length_inches = drop_in;
        for &b in &beads {
            let Some(info) = cat.get(b) else { continue };
            match r.items.iter_mut().find(|(_, n)| *n == info.name) {
                Some(e) => e.0 += pieces,
                None => r.items.push((pieces, info.name.clone())),
            }
        }
        let wrapped = self.hoop_style == HoopStyle::Wrapped;
        // The hoop: once round, the eye, the catch, and a little to trim.
        let hoop_mm = PI * (self.hoop_mm + hd) + PI * (2.0 + hd) + 4.0 + 10.0;
        let beads_mm: f64 = beads.iter().map(|&b| cat.width_of(b)).sum::<f64>() / PX_PER_MM;
        let blocks = if beads.is_empty() { 0 } else { beads.len() + 1 };
        let wrap_mm = if wrapped && blocks > 0 {
            blocks as f64 * self.wrap_turns.max(1) as f64 * PI * (hd + wd) + beads_mm + 2.0 * 25.0
        } else {
            0.0
        };
        let n_dangles = self.cluster() * pieces;
        let dangle_need = self.link_size(DANGLE, cat, true).wire_mm;
        let mut wire: Vec<(u32, f64)> = vec![(self.hoop_gauge, hoop_mm * pieces as f64)];
        let mut add_wire = |g: u32, mm: f64| match wire.iter_mut().find(|w| w.0 == g) {
            Some(w) => w.1 += mm,
            None => wire.push((g, mm)),
        };
        if wrap_mm > 0.0 {
            add_wire(self.wrap_gauge, wrap_mm * pieces as f64);
        }
        if n_dangles > 0 && self.spiral_pin() {
            add_wire(self.gauge, dangle_need * n_dangles as f64);
        }
        r.wire_inches = wire.iter().map(|w| w.1).sum::<f64>() / 25.4;
        for &(g, mm) in &wire {
            let kind = if g == self.hoop_gauge && mm > 0.0 && g != self.wrap_gauge {
                "Half-hard".to_string()
            } else if wrapped && g == self.wrap_gauge {
                "Dead-soft".to_string()
            } else {
                self.temper.label().replace(' ', "-")
            };
            r.items.push((
                (mm / 25.4).ceil() as usize,
                format!("Wire {}ga {} {} (inches)", g, self.metal.key(), kind),
            ));
        }
        if n_dangles > 0 {
            self.add_dangle_items(&mut r, cat, n_dangles, dangle_need);
        }
        r.summary.push(format!(
            "Drop (each earring): {:.2} in ({:.1} cm)",
            drop_in,
            drop_in * 2.54
        ));
        r.summary.push(format!(
            "Hoops: {} mm across, {} ga ({:.2} mm) half hard {}, {}",
            fmt_num(self.hoop_mm),
            self.hoop_gauge,
            hd,
            self.metal.in_text(),
            if wrapped { "beads bound on" } else { "beads threaded on" }
        ));
        if wrapped {
            r.summary.push(format!(
                "Wrapping wire: {} ga ({:.2} mm) dead soft, {} turns between beads",
                self.wrap_gauge, wd, self.wrap_turns
            ));
        }
        r.cut_list.push(format!(
            "Hoops: cut {pieces} x {:.2} in ({:.0} mm) of {} ga",
            hoop_mm / 25.4,
            hoop_mm,
            self.hoop_gauge
        ));
        if wrap_mm > 0.0 {
            r.cut_list.push(format!(
                "Wrapping wire: cut {pieces} x {:.2} in ({:.0} mm) of {} ga",
                wrap_mm / 25.4,
                wrap_mm,
                self.wrap_gauge
            ));
        }
        if n_dangles > 0 {
            r.cut_list.push(self.dangle_cut(n_dangles, dangle_need));
        }
        let mut step = 0;
        let mut s = |t: String| {
            step += 1;
            r.steps.push(format!("{step}. {t}"));
        };
        s("Cut the wire as in the cut list and straighten it.".into());
        s(format!(
            "At one end of a hoop wire, roll a small loop about 2 mm across: the eye. Bend the wire round something {} mm across (a jar, a marker, a ring mandrel) into a circle, the eye at the top.",
            fmt_num(self.hoop_mm)
        ));
        if n_dangles > 0 {
            let pin = if self.spiral_pin() {
                "a spiral head pin"
            } else {
                "a head pin"
            };
            s(format!(
                "Make {} dangles for each hoop: the dangle's beads on {pin}, with a {} loop at the top{}.",
                self.cluster(),
                if self.loop_style == LoopStyle::Wrapped {
                    "wrapped"
                } else {
                    "simple"
                },
                if wrapped {
                    ", made round the hoop between the beads before you wrap it closed"
                } else {
                    " (threaded on the hoop with the beads)"
                }
            ));
        }
        if wrapped {
            s(format!(
                "Anchor the thin wire with {} tight turns where the beads start. Thread a bead on it, lay the bead against the outside of the hoop and wrap {} turns after it. Repeat for each bead, the bead row centred at the bottom; trim the ends on the inside and press them flat.",
                self.wrap_turns, self.wrap_turns
            ));
        } else if !beads.is_empty() {
            s(format!(
                "Thread the beads on{} and slide them to the bottom of the hoop.",
                if n_dangles > 0 {
                    " (the dangles' loops between them, in the middle)"
                } else {
                    ""
                }
            ));
        }
        s("Bend the last 3 mm of the other end up at a right angle: it goes through your ear and hooks into the eye to close. File the end smooth.".into());
        s("Squeeze the hoop round the mandrel again (or tumble it) to harden it and keep it round. Make the second hoop the same way.".into());
        r
    }

    /// The pendant hanging from the chain (its number in the pendant list), if
    /// one is chosen, it's in the list, and this is a chain.
    pub fn pendant_index(&self, parts: &Parts) -> Option<usize> {
        if self.mode != WireMode::Chain {
            return None;
        }
        self.pendant.as_deref().and_then(|n| parts.pendants.find_by_name(n))
    }

    /// Draws the chain from s = 0; returns where it ends.
    fn draw_chain(&self, pen: &mut Pen, seq: &[usize], parts: &Parts, clasp: Option<usize>) -> f64 {
        self.draw_chain_joins(pen, seq, parts, clasp).0
    }

    /// Draws the chain from s = 0; returns where it ends, and where each pair
    /// of links meets (in order).
    fn draw_chain_joins(&self, pen: &mut Pen, seq: &[usize], parts: &Parts, clasp: Option<usize>) -> (f64, Vec<f64>) {
        let mut joins = Vec::new();
        let d = self.d();
        let cd = self.conn_d();
        let conn = self.connector != Connector::Direct;
        let clasp = self.clasp(clasp, parts);
        let half_width = |view| {
            let c = clasp.unwrap_or(0);
            parts
                .info(Piece::Clasp(c, view))
                .map_or(parts.clasps[c].width_px() / 2.0, |i| i.strand_width)
        };
        let mut s = 0.0;
        if let Some(c) = clasp {
            let w = half_width(ClaspView::Left);
            pen.piece(Piece::Clasp(c, ClaspView::Left), parts, s + w / 2.0);
            s += w;
            // The first link hooks into the clasp's eye (through a jump ring or figure-8 if used).
            s = if conn { self.conn(pen, s - cd) - (d + cd) } else { s - d };
        } else if let Some((p, _)) = self.clasp_parts(parts.beads) {
            let start = s;
            // A bead hook's wire goes behind its bead.
            s = pen.part_on(&p, s, p.kind == PartKind::BeadHook);
            if let (Some(((bx, _), _)), Some(b)) = (p.bead_at(), self.hook_bead()) {
                pen.bead(b, parts.beads, start + (bx - p.span().0) * PX_PER_MM);
            }
            s = self.join(pen, s, p.d() * PX_PER_MM, d);
        }
        for (k, &li) in seq.iter().enumerate() {
            if k > 0 {
                let end = s;
                s = self.join(pen, s, d, d);
                joins.push((end + s) / 2.0);
            }
            let face = conn || k % 2 == 0;
            s = self.link(pen, li, parts.beads, s, face, false);
        }
        if let Some(c) = clasp {
            s = if conn { self.conn(pen, s - (d + cd)) - cd } else { s - d };
            let w = half_width(ClaspView::Right);
            pen.piece(Piece::Clasp(c, ClaspView::Right), parts, s + w / 2.0);
            s += w;
        } else if let Some((_, Some(p))) = self.clasp_parts(parts.beads) {
            s = self.join(pen, s, d, p.d() * PX_PER_MM);
            s = pen.part(&p, s);
        }
        (s, joins)
    }

    /// From the end of one piece (its wire `prev_d` thick) to the start of the
    /// next (`next_d` thick): hooked straight on, or through a jump ring or
    /// figure-8, which is drawn. Returns where the next piece starts.
    fn join(&self, pen: &mut Pen, s: f64, prev_d: f64, next_d: f64) -> f64 {
        if self.connector == Connector::Direct {
            return s - (prev_d + next_d);
        }
        let cd = self.conn_d();
        self.conn(pen, s - (prev_d + cd)) - (cd + next_d)
    }

    /// Draws the piece between links (jump ring or figure-8) starting at `s`;
    /// returns where it ends.
    fn conn(&self, pen: &mut Pen, s: f64) -> f64 {
        match self.connector {
            Connector::Figure8 => pen.part(&self.part(PartKind::Figure8), s),
            _ => self.ring(pen, s),
        }
    }

    /// Draws one earring hanging down from s = 0 (the top of the ear wire's
    /// loop); returns where its bottom is.
    fn draw_earring(&self, pen: &mut Pen, seq: &[usize], parts: &Parts) -> f64 {
        let ear = self.ear_part();
        // Placed so its loop's top is at s = 0.
        pen.part(&ear, ear.span().0 * PX_PER_MM);
        let ed = ear.d() * PX_PER_MM;
        let mut s = (2.5 + 2.0 * ear.d()) * PX_PER_MM; // the bottom of its loop
        let mut prev_d = ed;
        for (k, &li) in seq.iter().enumerate() {
            s = self.join(pen, s, prev_d, self.d());
            // The ear wire's loop is face-on, so with direct joins the first link is turned.
            let face = self.connector != Connector::Direct || k % 2 == 1;
            s = self.link(pen, li, parts.beads, s, face, self.is_headpin(k, seq.len()));
            prev_d = self.d();
        }
        let n = self.cluster();
        if n > 0 {
            // From the bottom loop of the last link.
            let (x, y, _) = pen.map.at(s - self.d(), 0.0);
            let low = self.draw_cluster(pen.dr, parts.beads, x, y, n);
            return s.max(s + (low - y));
        }
        s
    }

    /// Draws a jump ring starting at `s`; returns where it ends.
    fn ring(&self, pen: &mut Pen, s: f64) -> f64 {
        let od = self.ring_od();
        let rd = self.ring_d();
        pen.loop_at(s + od / 2.0, (od - rd) / 2.0, rd, false);
        s + od
    }

    /// Draws link `li` starting at `s` (outer edge of its first loop); returns
    /// where it ends. `face`: loops seen face-on (else edge-on, turned 90°).
    fn link(&self, pen: &mut Pen, li: usize, cat: &BeadCatalog, s: f64, face: bool, headpin: bool) -> f64 {
        let d = self.d();
        let od = self.loop_od();
        let neck = self.neck();
        let size = self.link_size(li, cat, headpin);
        let r = (od - d) / 2.0;
        // First loop and its neck.
        pen.loop_at(s + od / 2.0, r, d, face);
        let b0 = s + od + neck;
        let b1 = b0 + size.beads_px;
        let stem_end = if headpin { b1 + d / 2.0 } else { b1 + neck + d / 2.0 };
        pen.wire(vec![(s + od - d / 2.0, 0.0), (stem_end, 0.0)], false, d, true);
        self.wraps(pen, s + od, face);
        // Beads.
        let mut at = b0;
        for &b in self.beads_of(li).map(|v| v.as_slice()).unwrap_or(&[]) {
            let w = cat.width_of(b);
            pen.bead(b, cat, at + w / 2.0);
            at += w;
        }
        if headpin && self.spiral_pin() {
            // The stem carries on into the spiral below the beads.
            return pen.part(&self.part(PartKind::SpiralHeadPin), b1);
        }
        if headpin {
            // The head: a little flat disc across the end of the pin.
            pen.wire(
                vec![(b1 + d * 0.6, -1.4 * d), (b1 + d * 0.6, 1.4 * d)],
                false,
                d * 1.2,
                false,
            );
            return b1 + d * 1.2;
        }
        // Second neck and loop.
        if self.loop_style == LoopStyle::Wrapped {
            self.wraps(pen, b1, face);
        }
        pen.loop_at(b1 + neck + od / 2.0, r, d, face);
        b1 + neck + od
    }

    /// The wraps of a wrapped loop, from `s` towards the beads.
    fn wraps(&self, pen: &mut Pen, s: f64, face: bool) {
        if self.loop_style != LoopStyle::Wrapped {
            return;
        }
        let d = self.d();
        let tilt = if face { 0.45 } else { -0.45 };
        for i in 0..self.wraps.max(1) {
            let c = s + (i as f64 + 0.75) * d;
            pen.wire(
                vec![(c - tilt * d, -1.45 * d), (c + tilt * d, 1.45 * d)],
                false,
                d,
                false,
            );
        }
    }
}

/// Room allowed for an ear wire beside the beads when laying out a pair, mm.
const EAR_WIRE_WIDTH: f64 = 16.0;

/// How a chain is shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WireView {
    Straight,
    /// Hanging from its two ends; the ends are this fraction of the length apart.
    Hanging(f64),
    /// Hanging from two hands, placed as on the Arc Design tab: (x, y) as
    /// fractions of the chain's length, y down.
    Held((f64, f64), (f64, f64)),
    /// On part of a circle, this many degrees, open at the top (the Arc
    /// Design tab's 2013 view); 360 is a full circle (the Circular Design tab).
    Arc(f64),
}

/// Wire to draw: a polyline in 300-dpi pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct WireStroke {
    pub points: Vec<(f64, f64)>,
    pub closed: bool,
    pub width: f64,
    pub rgb: [u8; 3],
}

/// A drawn wire piece: strokes behind the beads, the bead and clasp pictures,
/// then strokes in front.
#[derive(Clone, Debug, Default)]
pub struct WireDrawing {
    pub back: Vec<WireStroke>,
    pub pieces: Vec<Placed>,
    pub front: Vec<WireStroke>,
}

impl WireDrawing {
    pub fn is_empty(&self) -> bool {
        self.pieces.is_empty() && self.back.is_empty() && self.front.is_empty()
    }

    /// Bounding box of everything drawn.
    pub fn bounds(&self) -> Option<(f64, f64, f64, f64)> {
        let mut b = crate::render::bounds(&self.pieces).unwrap_or((f64::MAX, f64::MAX, f64::MIN, f64::MIN));
        for s in self.back.iter().chain(&self.front) {
            for &(x, y) in &s.points {
                let r = s.width / 2.0;
                b = (b.0.min(x - r), b.1.min(y - r), b.2.max(x + r), b.3.max(y + r));
            }
        }
        (b.2 > b.0 && b.3 > b.1).then_some(b)
    }
}

/// Maps "distance along the piece" `s` and "sideways" `t` to the picture.
#[derive(Clone, Copy)]
enum PathMap {
    Straight,
    /// Hanging down from (x, 0): s goes down the picture.
    Vertical(f64),
    Hanging(Catenary),
    /// On part of a circle centred at (0, 0), open at the top: s runs from
    /// the left end round the bottom to the right end.
    Arc {
        radius: f64,
        theta: f64,
        cx: f64,
        cy: f64,
    },
    /// A straight line from (x, y) at `a` degrees (90 = straight down).
    Ray {
        x: f64,
        y: f64,
        a: f64,
    },
}

impl PathMap {
    /// (x, y, angle in degrees of the strand at that point).
    fn at(&self, s: f64, t: f64) -> (f64, f64, f64) {
        match self {
            PathMap::Straight => (s, t, 0.0),
            PathMap::Vertical(x) => (x - t, s, 90.0),
            PathMap::Arc { radius, theta, cx, cy } => {
                let phi = std::f64::consts::FRAC_PI_2 + theta / 2.0 - s / radius;
                let a = phi.to_degrees() - 90.0;
                let (sin, cos) = a.to_radians().sin_cos();
                let (x, y) = (cx + radius * phi.cos(), cy + radius * phi.sin());
                (x - t * sin, y + t * cos, a)
            }
            PathMap::Ray { x, y, a } => {
                let (sin, cos) = a.to_radians().sin_cos();
                (x + s * cos - t * sin, y + s * sin + t * cos, *a)
            }
            PathMap::Hanging(c) => {
                let (x, y, a) = c.at(s);
                let (sin, cos) = a.to_radians().sin_cos();
                (x - t * sin, y + t * cos, a)
            }
        }
    }
}

struct Pen<'a> {
    map: PathMap,
    dr: &'a mut WireDrawing,
    metal: Metal,
}

impl Pen<'_> {
    fn bead(&mut self, b: usize, cat: &BeadCatalog, s: f64) {
        let none = BeadCatalog::new();
        let parts = Parts {
            beads: cat,
            crimps: &none,
            clasps: &[],
            pendants: &none,
        };
        self.piece(Piece::Bead(b), &parts, s);
    }

    fn piece(&mut self, piece: Piece, parts: &Parts, s: f64) {
        let (x, y, a) = self.map.at(s, 0.0);
        if let Some(p) = placed(piece, parts, x, y, a) {
            self.dr.pieces.push(p);
        }
    }

    /// A shaded wire along `pts` (given as (s, t)), `d` thick.
    fn wire(&mut self, pts: Vec<(f64, f64)>, closed: bool, d: f64, back: bool) {
        let [r, g, b] = self.metal.rgb();
        let shade = |k: f64| [(r as f64 * k) as u8, (g as f64 * k) as u8, (b as f64 * k) as u8];
        let light = |k: f64| {
            let f = |c: u8| (c as f64 + (255.0 - c as f64) * k) as u8;
            [f(r), f(g), f(b)]
        };
        let map = self.map;
        let mapped = |dt: f64| -> Vec<(f64, f64)> {
            pts.iter()
                .map(|&(s, t)| {
                    let (x, y, _) = map.at(s, t + dt);
                    (x, y)
                })
                .collect()
        };
        let list = if back { &mut self.dr.back } else { &mut self.dr.front };
        list.push(WireStroke {
            points: mapped(0.0),
            closed,
            width: d,
            rgb: shade(0.55),
        });
        list.push(WireStroke {
            points: mapped(0.0),
            closed,
            width: d * 0.72,
            rgb: [r, g, b],
        });
        list.push(WireStroke {
            points: mapped(-d * 0.16),
            closed,
            width: d * 0.24,
            rgb: light(0.65),
        });
    }

    /// Draws a Wire Parts component with its start (the low end of its span)
    /// at `s`; returns where it ends.
    fn part(&mut self, p: &Part, s: f64) -> f64 {
        self.part_on(p, s, false)
    }

    /// `part`, drawn behind the beads when `back`.
    fn part_on(&mut self, p: &Part, s: f64, back: bool) -> f64 {
        let (lo, hi) = p.span();
        let pts = p
            .path()
            .into_iter()
            .map(|(x, y)| {
                let (along, side) = if p.kind.hangs() { (y, x) } else { (x, y) };
                (s + (along - lo) * PX_PER_MM, side * PX_PER_MM)
            })
            .collect();
        self.wire(pts, false, p.d() * PX_PER_MM, back);
        s + (hi - lo) * PX_PER_MM
    }

    /// A loop centred at `s`: radius `r` to the wire's centre line.
    fn loop_at(&mut self, s: f64, r: f64, d: f64, face: bool) {
        let squash = if face { 1.0 } else { 0.3 };
        let pts = (0..32)
            .map(|i| {
                let a = 2.0 * PI * i as f64 / 32.0;
                (s + r * a.cos(), r * squash * a.sin())
            })
            .collect();
        self.wire(pts, true, d, false);
    }
}

/// What to buy, cut and do.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WireReport {
    /// (count, name) for the material list and the inventory.
    pub items: Vec<(usize, String)>,
    pub summary: Vec<String>,
    pub cut_list: Vec<String>,
    pub steps: Vec<String>,
    pub length_inches: f64,
    pub wire_inches: f64,
}

impl WireReport {
    /// Everything as plain text, for the screen and the clipboard.
    pub fn text(&self) -> String {
        let mut t = String::new();
        for l in &self.summary {
            t += l;
            t.push('\n');
        }
        if !self.items.is_empty() {
            t += "\nMaterials:\n";
            for (c, n) in &self.items {
                t += &format!("{c:>4}  {n}\n");
            }
        }
        if !self.cut_list.is_empty() {
            t += "\nCut list:\n";
            for l in &self.cut_list {
                t += &format!("  {l}\n");
            }
        }
        if !self.steps.is_empty() {
            t += "\nSteps:\n";
            for l in &self.steps {
                t += l;
                t.push('\n');
            }
        }
        t
    }
}

/// 1st, 2nd, 3rd, 4th ...
fn ordinal(n: usize) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

/// "a", "a and b", "a, b and c".
fn join_words(w: &[String]) -> String {
    match w {
        [] => String::new(),
        [a] => a.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// "A", "B", ... for link numbers.
pub fn link_letter(i: usize) -> char {
    (b'A' + (i % 26) as u8) as char
}

fn fmt_num(v: f64) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase().replace([' ', '_', '-'], "")
}

// ----- automatic patterns ------------------------------------------------------------

/// Largest bead (mm along the wire) used by automatic patterns: bigger pieces
/// are usually pendants or focals that need their own setting.
pub const AUTO_MAX_BEAD_MM: f64 = 16.0;

/// Makes a starting link pattern from `chosen` beads (already picked for colour).
/// Larger beads become focal beads, smaller ones the accents either side of
/// them, in one of the classic wire-link styles:
/// - chain: a focal link (accent, focal, accent) alternating with a small link,
///   or two or three single-bead links in turn (rosary style);
/// - earrings: a small top link and a focal drop, or one stacked link.
pub fn auto_links(chosen: &[usize], cat: &BeadCatalog, mode: WireMode, rng: &mut crate::rng::Rng) -> Vec<WireLink> {
    let mut beads: Vec<usize> = chosen
        .iter()
        .copied()
        .filter(|&b| cat.get(b).is_some() && cat.width_of(b) > 0.0)
        .collect();
    beads.dedup();
    if beads.is_empty() {
        return Vec::new();
    }
    // Largest first: by the bigger of width and height.
    let size = |b: usize| cat.get(b).map_or(0.0, |i| i.width_px.max(i.height_px) as f64);
    beads.sort_by(|&a, &b| size(b).total_cmp(&size(a)));
    let focal = beads[0];
    let accent = *beads.last().unwrap();
    let middle = if beads.len() > 2 { beads[1] } else { accent };
    let link = |v: &[usize]| WireLink { beads: v.to_vec() };
    let style = rng.between(0, 2);
    match mode {
        WireMode::Chain => match (beads.len(), style) {
            (1, _) => vec![link(&[focal])],
            (_, 0) => vec![link(&[accent, focal, accent]), link(&[middle])],
            (_, 1) => {
                // Rosary: single beads in turn.
                let mut v: Vec<WireLink> = beads.iter().take(3).map(|&b| link(&[b])).collect();
                rng.shuffle(&mut v);
                v
            }
            _ => vec![link(&[accent, focal, accent]), link(&[middle, accent, middle])],
        },
        WireMode::Hoops => match beads.len() {
            1 => vec![link(&[focal])],
            2 => vec![link(&[accent, focal, accent])],
            _ => vec![link(&[accent, middle, focal, middle, accent])],
        },
        WireMode::Earrings => match (beads.len(), style) {
            (1, _) => vec![link(&[focal])],
            (_, 0) => vec![link(&[accent]), link(&[accent, focal])],
            (_, 1) => vec![link(&[accent, middle, accent]), link(&[focal])],
            _ => vec![link(&[accent, focal, accent])],
        },
    }
}

// ----- files -----------------------------------------------------------------------

/// First line of a wire design file.
pub const FILE_HEADER: &str = "; Bunch-a-Beads wire design";

impl WireDesign {
    /// Plain-text file (INI style); beads are stored by name.
    pub fn to_text(&self, cat: &BeadCatalog) -> String {
        let b = |v: bool| if v { "true" } else { "false" };
        let mut t = format!(
            "{FILE_HEADER}\n[Wire]\nversion = 1\n; chain, earrings or hoops\nmode = {}\ngauge = {}\nmetal = {}\ntemper = {}\n\
             ; simple or wrapped\nloops = {}\nloop_mm = {}\nwraps = {}\ngrip_mm = {}\n; direct, jump ring or figure-8\n\
             connector = {}\nring_mm = {}\nring_gauge = {}\nlength_inches = {}\nlength_adjust = {}\nuse_clasp = {}\n\
             ; bought, s-hook, hook-eye, spiral-hook, bead-hook, double-hook or toggle\nclasp = {}\n\
             ; the eye of a hook clasp: figure-8, ring or spiral\neye = {}\n; a pendant from the middle of the chain (its name; empty for none)\npendant = {}\nheadpin = {}\n; bought or spiral\nheadpin_type = {}\n\
             ; bought or handmade\near_wires = {}\n             ; dangles: at every n-th join of a chain (0 for none); how many on each earring or hoop\n             dangle_every = {}\ndangle_count = {}\n             ; hoops: across (mm), wire gauge, beaded or wrapped, the wrapping wire's gauge and turns\n             hoop_mm = {}\nhoop_gauge = {}\nhoop_style = {}\nwrap_gauge = {}\nwrap_turns = {}\n\n[Parts]\nfigure8_mm = {}\ns_hook_mm = {}\nhook_mm = {}\n\
             spiral_mm = {}\nspiral_turns = {}\neye_mm = {}\ntoggle_mm = {}\n\n[Links]\n",
            match self.mode {
                WireMode::Chain => "chain",
                WireMode::Earrings => "earrings",
                WireMode::Hoops => "hoops",
            },
            self.gauge,
            self.metal.key(),
            self.temper.label(),
            self.loop_style.label(),
            fmt_num(self.loop_mm),
            self.wraps,
            fmt_num(self.grip_mm),
            self.connector.label(),
            fmt_num(self.ring_mm),
            self.ring_gauge,
            fmt_num(self.target_length_inches),
            self.length_adjust,
            b(self.use_clasp),
            self.clasp_kind.key(),
            self.eye_kind.key(),
            self.pendant.as_deref().unwrap_or(""),
            b(self.headpin),
            match self.headpin_kind {
                HeadPinKind::Bought => "bought",
                HeadPinKind::Spiral => "spiral",
            },
            match self.ear_wires {
                EarWireKind::Bought => "bought",
                EarWireKind::Handmade => "handmade",
            },
            self.dangle_every,
            self.dangle_count,
            fmt_num(self.hoop_mm),
            self.hoop_gauge,
            match self.hoop_style {
                HoopStyle::Beaded => "beaded",
                HoopStyle::Wrapped => "wrapped",
            },
            self.wrap_gauge,
            self.wrap_turns,
            fmt_num(self.figure8_mm),
            fmt_num(self.shook_mm),
            fmt_num(self.hook_mm),
            fmt_num(self.spiral_mm),
            fmt_num(self.spiral_turns),
            fmt_num(self.eye_mm),
            fmt_num(self.toggle_mm),
        );
        for l in &self.links {
            let names: Vec<&str> = l
                .beads
                .iter()
                .filter_map(|&i| cat.get(i))
                .map(|b| b.name.as_str())
                .collect();
            t += &format!("link = {}\n", names.join(" | "));
        }
        if !self.dangle.beads.is_empty() {
            let names: Vec<&str> = self
                .dangle
                .beads
                .iter()
                .filter_map(|&i| cat.get(i))
                .map(|b| b.name.as_str())
                .collect();
            t += &format!("dangle = {}\n", names.join(" | "));
        }
        t += "\n";
        t += &self.stone.write();
        t += "\n";
        t += &self.ring.write();
        t
    }

    pub fn is_wire_file(text: &str) -> bool {
        text.trim_start().starts_with(FILE_HEADER)
    }

    /// Reads a file written by `to_text`. Returns the design and the names of
    /// beads that weren't found in `cat`.
    pub fn from_text(text: &str, cat: &BeadCatalog) -> (WireDesign, Vec<String>) {
        let mut w = WireDesign::default();
        let mut missing = Vec::new();
        let mut section = String::new();
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if let Some(s) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                section = s.trim().to_lowercase();
                continue;
            }
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim().to_lowercase(), v.trim());
            let num = |d: f64| v.parse::<f64>().ok().filter(|x| x.is_finite()).unwrap_or(d);
            match (section.as_str(), k.as_str()) {
                ("wire", "mode") => {
                    w.mode = match norm(v).as_str() {
                        "earrings" => WireMode::Earrings,
                        "hoops" => WireMode::Hoops,
                        _ => WireMode::Chain,
                    }
                }
                ("wire", "gauge") => w.gauge = v.parse().map_or(w.gauge, |g: u32| g.clamp(10, 30)),
                ("wire", "metal") => w.metal = Metal::parse(v).unwrap_or(w.metal),
                ("wire", "temper") => w.temper = Temper::parse(v).unwrap_or(w.temper),
                ("wire", "loops") => {
                    w.loop_style = if norm(v) == "simple" {
                        LoopStyle::Simple
                    } else {
                        LoopStyle::Wrapped
                    }
                }
                ("wire", "loop_mm") => w.loop_mm = num(w.loop_mm).clamp(1.0, 15.0),
                ("wire", "wraps") => w.wraps = v.parse().map_or(w.wraps, |n: u32| n.clamp(1, 10)),
                ("wire", "grip_mm") => w.grip_mm = num(w.grip_mm).clamp(0.0, 60.0),
                ("wire", "connector") => {
                    w.connector = match norm(v).as_str() {
                        "jumpring" => Connector::JumpRing,
                        "figure8" => Connector::Figure8,
                        _ => Connector::Direct,
                    }
                }
                ("wire", "clasp") => {
                    w.clasp_kind = ClaspKind::ALL
                        .into_iter()
                        .find(|k| norm(k.key()) == norm(v))
                        .unwrap_or_default()
                }
                ("wire", "headpin_type") => {
                    w.headpin_kind = if norm(v) == "spiral" {
                        HeadPinKind::Spiral
                    } else {
                        HeadPinKind::Bought
                    }
                }
                ("wire", "ear_wires") => {
                    w.ear_wires = if norm(v) == "handmade" {
                        EarWireKind::Handmade
                    } else {
                        EarWireKind::Bought
                    }
                }
                ("stone", k) => w.stone.set(k, v),
                ("ring", k) => w.ring.set(k, v),
                ("parts", "figure8_mm") => w.figure8_mm = num(w.figure8_mm).clamp(1.5, 12.0),
                ("parts", "s_hook_mm") => w.shook_mm = num(w.shook_mm).clamp(8.0, 40.0),
                ("parts", "hook_mm") => w.hook_mm = num(w.hook_mm).clamp(10.0, 40.0),
                ("parts", "spiral_mm") => w.spiral_mm = num(w.spiral_mm).clamp(3.0, 20.0),
                ("parts", "spiral_turns") => w.spiral_turns = num(w.spiral_turns).clamp(1.0, 6.0),
                ("parts", "eye_mm") => w.eye_mm = num(w.eye_mm).clamp(3.0, 15.0),
                ("parts", "toggle_mm") => w.toggle_mm = num(w.toggle_mm).clamp(6.0, 30.0),
                ("wire", "pendant") => w.pendant = (!v.trim().is_empty()).then(|| v.trim().to_string()),
                ("wire", "eye") => {
                    w.eye_kind = EyeKind::ALL
                        .into_iter()
                        .find(|k| norm(k.key()) == norm(v))
                        .unwrap_or_default()
                }
                ("wire", "ring_mm") => w.ring_mm = num(w.ring_mm).clamp(1.0, 20.0),
                ("wire", "ring_gauge") => w.ring_gauge = v.parse().map_or(w.ring_gauge, |g: u32| g.clamp(10, 30)),
                ("wire", "length_inches") => w.target_length_inches = num(w.target_length_inches).clamp(1.0, 40.0),
                ("wire", "length_adjust") => w.length_adjust = v.parse().unwrap_or(0),
                ("wire", "use_clasp") => w.use_clasp = !matches!(norm(v).as_str(), "false" | "no" | "0"),
                ("wire", "headpin") => w.headpin = !matches!(norm(v).as_str(), "false" | "no" | "0"),
                ("wire", "dangle_every") => w.dangle_every = v.parse().map_or(w.dangle_every, |n: u32| n.min(8)),
                ("wire", "dangle_count") => {
                    w.dangle_count = v.parse().map_or(w.dangle_count, |n: u32| n.min(MAX_DANGLES))
                }
                ("wire", "hoop_mm") => w.hoop_mm = num(w.hoop_mm).clamp(10.0, 80.0),
                ("wire", "hoop_gauge") => w.hoop_gauge = v.parse().map_or(w.hoop_gauge, |g: u32| g.clamp(14, 24)),
                ("wire", "hoop_style") => {
                    w.hoop_style = if norm(v) == "wrapped" {
                        HoopStyle::Wrapped
                    } else {
                        HoopStyle::Beaded
                    }
                }
                ("wire", "wrap_gauge") => w.wrap_gauge = v.parse().map_or(w.wrap_gauge, |g: u32| g.clamp(22, 32)),
                ("wire", "wrap_turns") => w.wrap_turns = v.parse().map_or(w.wrap_turns, |n: u32| n.clamp(1, 12)),
                ("links", "dangle") => {
                    for name in v.split('|').map(str::trim).filter(|n| !n.is_empty()) {
                        match cat.find_by_name(name) {
                            Some(i) if w.dangle.beads.len() < MAX_BEADS_PER_LINK => w.dangle.beads.push(i),
                            Some(_) => {}
                            None => missing.push(name.to_string()),
                        }
                    }
                }
                ("links", "link") if w.links.len() < MAX_LINKS => {
                    let mut link = WireLink::default();
                    for name in v.split('|').map(str::trim).filter(|n| !n.is_empty()) {
                        match cat.find_by_name(name) {
                            Some(i) if link.beads.len() < MAX_BEADS_PER_LINK => link.beads.push(i),
                            Some(_) => {}
                            None => missing.push(name.to_string()),
                        }
                    }
                    w.links.push(link);
                }
                _ => {}
            }
        }
        (w, missing)
    }
}

// ----- saved pictures ----------------------------------------------------------------

/// Draws wire strokes onto `canvas` with `fit` (anti-aliased thick lines).
pub fn draw_strokes(canvas: &mut Rgba, strokes: &[WireStroke], fit: Fit) {
    let (cw, ch) = (canvas.width as i64, canvas.height as i64);
    for st in strokes {
        if st.points.len() < 2 {
            continue;
        }
        let pts: Vec<(f64, f64)> = st.points.iter().map(|&(x, y)| fit.apply(x, y)).collect();
        let half = (st.width * fit.scale / 2.0).max(0.5);
        let mut segs: Vec<((f64, f64), (f64, f64))> = pts.windows(2).map(|w| (w[0], w[1])).collect();
        if st.closed {
            segs.push((pts[pts.len() - 1], pts[0]));
        }
        let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for &(x, y) in &pts {
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
        let xa = ((x0 - half - 1.0).floor() as i64).max(0);
        let xb = ((x1 + half + 1.0).ceil() as i64).min(cw);
        let ya = ((y0 - half - 1.0).floor() as i64).max(0);
        let yb = ((y1 + half + 1.0).ceil() as i64).min(ch);
        if xa >= xb || ya >= yb {
            continue;
        }
        let bw = (xb - xa) as usize;
        let mut cover = vec![0f32; bw * (yb - ya) as usize];
        for &((ax, ay), (bx, by)) in &segs {
            let sx0 = ((ax.min(bx) - half - 1.0).floor() as i64).max(xa);
            let sx1 = ((ax.max(bx) + half + 1.0).ceil() as i64).min(xb);
            let sy0 = ((ay.min(by) - half - 1.0).floor() as i64).max(ya);
            let sy1 = ((ay.max(by) + half + 1.0).ceil() as i64).min(yb);
            let (dx, dy) = (bx - ax, by - ay);
            let len2 = dx * dx + dy * dy;
            for y in sy0..sy1 {
                for x in sx0..sx1 {
                    let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                    let t = if len2 > 0.0 {
                        (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let dist = (px - ax - t * dx).hypot(py - ay - t * dy);
                    let c = (half + 0.5 - dist).clamp(0.0, 1.0) as f32;
                    let i = (y - ya) as usize * bw + (x - xa) as usize;
                    if c > cover[i] {
                        cover[i] = c;
                    }
                }
            }
        }
        for y in ya..yb {
            for x in xa..xb {
                let a = cover[(y - ya) as usize * bw + (x - xa) as usize] as f64;
                if a <= 0.0 {
                    continue;
                }
                let i = ((y * cw + x) * 4) as usize;
                let dst = &mut canvas.pixels[i..i + 4];
                // "Over": on a see-through picture the edges blend with
                // nothing, not with black.
                let da = dst[3] as f64 / 255.0;
                let out_a = a + da * (1.0 - a);
                for (d, &c) in dst.iter_mut().zip(&st.rgb) {
                    *d = ((c as f64 * a + *d as f64 * da * (1.0 - a)) / out_a.max(1e-9)).round() as u8;
                }
                dst[3] = (out_a * 255.0).round() as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{BeadAdjust, BeadInfo, ClaspInfo, ImageInfo};

    fn bead(name: &str, mm: f64) -> BeadInfo {
        let px = (mm * PX_PER_MM).round() as u32;
        BeadInfo {
            name: name.into(),
            folder: "t".into(),
            image_path: None,
            width_px: px,
            height_px: px,
            adjust: BeadAdjust::default(),
        }
    }

    fn catalog() -> BeadCatalog {
        let mut c = BeadCatalog::new();
        c.push(bead("Amethyst8mmRD", 8.0)); // 0
        c.push(bead("Gold4mmRD", 4.0)); // 1
        c.push(bead("Pearl6mmRD", 6.0)); // 2
        c
    }

    fn clasps() -> Vec<ClaspInfo> {
        let img = |w, h| ImageInfo {
            path: None,
            width_px: w,
            height_px: h,
        };
        vec![ClaspInfo {
            name: "Toggle".into(),
            folder: "Copper".into(),
            both: img(237, 120),
            left: Some(img(120, 120)),
            right: Some(img(125, 60)),
        }]
    }

    fn design() -> WireDesign {
        WireDesign {
            links: vec![WireLink { beads: vec![1, 0, 1] }, WireLink { beads: vec![2] }],
            ..WireDesign::default()
        }
    }

    #[test]
    fn chain_follows_the_arc_and_circle_views() {
        let cat = catalog();
        let cl = clasps();
        let none = BeadCatalog::new();
        let parts = Parts {
            beads: &cat,
            crimps: &none,
            clasps: &cl,
            pendants: &none,
        };
        let w = design();
        let seq = w.build(&parts, Some(0));
        let total = w.length_px(&seq, &parts, Some(0));
        // A full circle: the chain goes all the way round, so the drawing is
        // about as wide as it is tall, and the circle's size matches the length.
        let dr = w.layout(&parts, Some(0), WireView::Arc(360.0));
        let (x0, y0, x1, y1) = dr.bounds().unwrap();
        let (wd, ht) = (x1 - x0, y1 - y0);
        assert!((wd / ht - 1.0).abs() < 0.15, "{wd} x {ht}");
        let across = total / PI;
        assert!(wd > across * 0.9 && wd < across * 1.4, "{wd} vs {across}");
        // Part of a circle, open at the top: centred, lowest in the middle.
        let dr = w.layout(&parts, Some(0), WireView::Arc(180.0));
        let (x0, _, x1, y1) = dr.bounds().unwrap();
        assert!((x0 + x1).abs() < total * 0.05, "{x0} {x1}");
        assert!(y1 > 0.0);
        // Held by two hands: it hangs below them, between them.
        let dr = w.layout(&parts, Some(0), WireView::Held((-0.3, 0.0), (0.3, 0.1)));
        let (x0, y0, x1, y1) = dr.bounds().unwrap();
        assert!(x0 < -0.25 * total && x1 > 0.25 * total, "{x0} {x1}");
        assert!(y0 < 0.05 * total && y1 > 0.3 * total, "{y0} {y1}");
    }

    #[test]
    fn pendant_hangs_from_the_middle_of_the_chain() {
        let cat = catalog();
        let cl = clasps();
        let none = BeadCatalog::new();
        let mut pendants = BeadCatalog::new();
        let mut p = bead("StoneWrapsTabPendant", 30.0);
        p.height_px = (45.0 * PX_PER_MM) as u32;
        p.adjust.y_offset_px = 200; // hang point 200 px above the middle of the picture
        pendants.push(p);
        let parts = Parts {
            beads: &cat,
            crimps: &none,
            clasps: &cl,
            pendants: &pendants,
        };
        let mut w = design();
        w.pendant = Some("StoneWrapsTabPendant".into());
        let seq = w.build(&parts, Some(0));
        assert!(seq.len() >= 2);
        // Drawn once, hanging upright below the chain, about half way along it.
        for view in [WireView::Straight, WireView::Hanging(0.6)] {
            let dr = w.layout(&parts, Some(0), view);
            let ps: Vec<&Placed> = dr
                .pieces
                .iter()
                .filter(|p| matches!(p.piece, Piece::Pendant(0)))
                .collect();
            assert_eq!(ps.len(), 1, "{view:?}");
            assert_eq!(ps[0].angle_deg, 0.0);
            let (x0, _, x1, _) = dr.bounds().unwrap();
            let chain_mid = match view {
                WireView::Straight => (x0 + x1) / 2.0,
                _ => 0.0,
            };
            assert!(
                (ps[0].cx - chain_mid).abs() < 0.12 * (x1 - x0),
                "{view:?} {} vs {chain_mid}",
                ps[0].cx
            );
        }
        // In the material list and the steps.
        let r = w.report(&parts, Some(0));
        assert!(r.items.iter().any(|i| i.1 == "StoneWrapsTabPendant (pendant)"));
        assert!(r.steps.iter().any(|t| t.contains("pendant's bail")), "{:?}", r.steps);
        // Saved with the design, and named in the undo History.
        let (back, _) = WireDesign::from_text(&w.to_text(&cat), &cat);
        assert_eq!(back.pendant, w.pendant);
        assert_eq!(w.describe_change(&design()), "Wire: pendant");
        // Not for earrings, and not if it isn't in the pendant list.
        let ear = WireDesign {
            mode: WireMode::Earrings,
            ..w.clone()
        };
        assert!(!ear
            .layout(&parts, None, WireView::Straight)
            .pieces
            .iter()
            .any(|p| matches!(p.piece, Piece::Pendant(_))));
        let gone = WireDesign {
            pendant: Some("Nope".into()),
            ..w.clone()
        };
        assert!(gone.pendant_index(&parts).is_none());
        assert!(!gone
            .report(&parts, Some(0))
            .items
            .iter()
            .any(|i| i.1.ends_with("(pendant)")));
        assert_eq!(ordinal(1), "1st");
        assert_eq!(ordinal(12), "12th");
        assert_eq!(ordinal(23), "23rd");
    }

    #[test]
    fn gauges_match_the_tables() {
        assert!((gauge_mm(20) - 0.812).abs() < 0.005);
        assert!((gauge_mm(22) - 0.644).abs() < 0.005);
        assert!((gauge_mm(18) - 1.024).abs() < 0.005);
        assert!((gauge_mm(24) - 0.511).abs() < 0.005);
    }

    #[test]
    fn wire_per_link_is_realistic() {
        let cat = catalog();
        let mut w = WireDesign {
            links: vec![WireLink { beads: vec![0] }],
            ..WireDesign::default()
        };
        // One 8 mm bead, 20 ga wrapped loops: jewellers cut about 3-4 inches.
        let wrapped = w.link_size(0, &cat, false).wire_mm / 25.4;
        assert!(wrapped > 2.8 && wrapped < 4.2, "{wrapped}");
        // Simple loops: about 1-1.6 inches.
        w.loop_style = LoopStyle::Simple;
        let simple = w.link_size(0, &cat, false).wire_mm / 25.4;
        assert!(simple > 1.0 && simple < 1.6, "{simple}");
        // The link itself: bead + two necks + two loops.
        let len = w.link_size(0, &cat, false).length_px;
        let want = 8.0 * PX_PER_MM + 2.0 * (w.neck() + w.loop_od());
        assert!((len - want).abs() < 1.0);
    }

    #[test]
    fn chain_fills_to_length_with_overlapping_loops() {
        let (cat, cl) = (catalog(), clasps());
        let none = BeadCatalog::new();
        let parts = Parts {
            beads: &cat,
            crimps: &none,
            clasps: &cl,
            pendants: &none,
        };
        let mut w = design();
        let seq = w.build(&parts, Some(0));
        assert!(seq.len() > 4);
        assert_eq!(&seq[..4], &[0, 1, 0, 1]); // the pattern repeats
        let len = px_to_inches(w.length_px(&seq, &parts, Some(0)));
        assert!((len - 7.5).abs() < 0.6, "{len}");

        // Direct joins: each join takes off two wire thicknesses.
        let two = vec![0, 1];
        let raw = w.link_size(0, &cat, false).length_px + w.link_size(1, &cat, false).length_px;
        w.use_clasp = false;
        let got = w.length_px(&two, &parts, None);
        assert!((got - (raw - 2.0 * w.d())).abs() < 1e-6);

        // Add/Sub links.
        w.use_clasp = true;
        w.length_adjust = 2;
        assert_eq!(w.build(&parts, Some(0)).len(), seq.len() + 2);
        w.length_adjust = -1;
        assert_eq!(w.build(&parts, Some(0)).len(), seq.len() - 1);
        // Jump rings make it longer per join, so fewer links fit.
        w.length_adjust = 0;
        w.connector = Connector::JumpRing;
        assert!(w.build(&parts, Some(0)).len() < seq.len());
    }

    #[test]
    fn report_counts_materials() {
        let (cat, cl) = (catalog(), clasps());
        let none = BeadCatalog::new();
        let parts = Parts {
            beads: &cat,
            crimps: &none,
            clasps: &cl,
            pendants: &none,
        };
        let mut w = design();
        w.connector = Connector::JumpRing;
        let seq = w.build(&parts, Some(0));
        let r = w.report(&parts, Some(0));
        let count = |name: &str| r.items.iter().find(|i| i.1.starts_with(name)).map(|i| i.0);
        let a = seq.iter().filter(|&&l| l == 0).count();
        assert_eq!(count("Gold4mmRD"), Some(2 * a));
        assert_eq!(count("JumpRing 4mm 18ga Copper"), Some(seq.len() + 1)); // between links + one to each clasp half
        assert_eq!(count("Toggle (clasp)"), Some(1));
        assert_eq!(
            count("Wire 20ga Copper half-hard (inches)"),
            Some(r.wire_inches.ceil() as usize)
        );
        assert_eq!(r.cut_list.len(), 2);
        assert!(r.steps.iter().any(|s| s.contains("jump rings")));
        assert!(r.text().contains("Cut list:"));

        // Wrapped + direct: the warning about joining before wrapping.
        w.connector = Connector::Direct;
        let r = w.report(&parts, Some(0));
        assert!(r.steps.iter().any(|s| s.contains("THEN wrap")));
    }

    #[test]
    fn earrings_are_a_pair_with_a_head_pin() {
        let cat = catalog();
        let none = BeadCatalog::new();
        let parts = Parts {
            beads: &cat,
            crimps: &none,
            clasps: &[],
            pendants: &none,
        };
        let mut w = design();
        w.mode = WireMode::Earrings;
        w.gauge = 22;
        assert_eq!(w.build(&parts, None), vec![0, 1]);
        let r = w.report(&parts, None);
        let count = |name: &str| r.items.iter().find(|i| i.1.starts_with(name)).map(|i| i.0);
        assert_eq!(count("Pearl6mmRD"), Some(2));
        assert_eq!(count("Gold4mmRD"), Some(4));
        assert_eq!(count("EarWire Copper"), Some(2));
        assert_eq!(count("HeadPin 2in 22ga"), Some(2), "{:?}", r.items);
        assert_eq!(r.cut_list.len(), 2); // link A wire + head pin line

        let dr = w.layout(&parts, None, WireView::Straight);
        let beads: Vec<&Placed> = dr.pieces.iter().filter(|p| matches!(p.piece, Piece::Bead(_))).collect();
        assert_eq!(beads.len(), 8);
        // Hanging straight down, beads turned to follow the wire.
        assert!(beads.iter().all(|p| p.angle_deg == 90.0));
        let first: Vec<f64> = beads[..4].iter().map(|p| p.cy).collect();
        assert!(first.windows(2).all(|w| w[1] > w[0]));
        assert!(beads[4].cx > beads[0].cx + 100.0); // the second earring beside the first
    }

    #[test]
    fn layout_follows_the_strand() {
        let (cat, cl) = (catalog(), clasps());
        let none = BeadCatalog::new();
        let parts = Parts {
            beads: &cat,
            crimps: &none,
            clasps: &cl,
            pendants: &none,
        };
        let w = design();
        let dr = w.layout(&parts, Some(0), WireView::Straight);
        assert_eq!(dr.pieces.first().unwrap().piece, Piece::Clasp(0, ClaspView::Left));
        assert_eq!(dr.pieces.last().unwrap().piece, Piece::Clasp(0, ClaspView::Right));
        let xs: Vec<f64> = dr.pieces.iter().map(|p| p.cx).collect();
        assert!(xs.windows(2).all(|w| w[1] > w[0]));
        // The drawn length matches the calculated one (within a wire thickness or two).
        let seq = w.build(&parts, Some(0));
        let want = w.length_px(&seq, &parts, Some(0));
        let first = dr.pieces.first().unwrap();
        let last = dr.pieces.last().unwrap();
        let drawn = (last.cx + last.width / 2.0) - (first.cx - first.width / 2.0);
        let clasp_diff = 237.0 - 245.0; // pictures: both = 237 px, halves = 120 + 125
        assert!((drawn + clasp_diff - want).abs() < 3.0 * w.d(), "{drawn} vs {want}");

        // Hanging: the middle is lower than the ends.
        let hang = w.layout(&parts, Some(0), WireView::Hanging(0.5));
        let mid = &hang.pieces[hang.pieces.len() / 2];
        assert!(mid.cy > hang.pieces[0].cy + 100.0);
        assert!(hang.bounds().is_some());
    }

    #[test]
    fn file_round_trip() {
        let cat = catalog();
        let mut w = design();
        w.metal = Metal::SterlingSilver;
        w.temper = Temper::DeadSoft;
        w.loop_style = LoopStyle::Simple;
        w.connector = Connector::JumpRing;
        w.mode = WireMode::Earrings;
        w.loop_mm = 2.5;
        w.length_adjust = -2;
        w.clasp_kind = ClaspKind::Toggle;
        w.eye_kind = EyeKind::Spiral;
        w.eye_mm = 6.5;
        w.toggle_mm = 14.0;
        w.headpin_kind = HeadPinKind::Spiral;
        w.ear_wires = EarWireKind::Handmade;
        w.figure8_mm = 3.5;
        w.shook_mm = 18.0;
        w.hook_mm = 22.0;
        w.spiral_mm = 7.0;
        w.spiral_turns = 3.0;
        w.dangle = WireLink { beads: vec![1, 2] };
        w.dangle_every = 2;
        w.dangle_count = 4;
        w.hoop_mm = 25.0;
        w.hoop_gauge = 18;
        w.hoop_style = HoopStyle::Wrapped;
        w.wrap_gauge = 28;
        w.wrap_turns = 6;
        let text = w.to_text(&cat);
        assert!(WireDesign::is_wire_file(&text));
        let (back, missing) = WireDesign::from_text(&text, &cat);
        assert!(missing.is_empty());
        assert_eq!(back, w);

        let (old, _) = WireDesign::from_text("[Wire]\nmetal = Argentium\n", &cat);
        assert_eq!(old.metal, Metal::Argentium);
        assert_eq!(Metal::parse(Metal::Argentium.key()), Some(Metal::Argentium));
        let (_, missing) = WireDesign::from_text("[Links]\nlink = Gold4mmRD | Nope\n", &cat);
        assert_eq!(missing, vec!["Nope".to_string()]);
    }

    #[test]
    fn dangles_hang_from_chains_and_earrings() {
        let cat = catalog();
        let cl = clasps();
        let none = BeadCatalog::new();
        let parts = Parts {
            beads: &cat,
            crimps: &none,
            clasps: &cl,
            pendants: &none,
        };
        let mut w = design();
        w.dangle = WireLink { beads: vec![2, 1] };
        // Chain: none until a spacing is set; then at every other join, from the middle.
        assert!(w.dangle_joins(9, false).is_empty());
        w.dangle_every = 2;
        assert_eq!(w.dangle_joins(9, false), vec![1, 3, 5, 7]);
        assert_eq!(w.dangle_joins(9, true), vec![1, 5, 7]);
        w.dangle_every = 1;
        let seq = w.build(&parts, Some(0));
        let before = design().layout(&parts, Some(0), WireView::Straight);
        let dr = w.layout(&parts, Some(0), WireView::Straight);
        let pearls = |d: &WireDrawing| d.pieces.iter().filter(|p| matches!(p.piece, Piece::Bead(2))).count();
        assert_eq!(pearls(&dr) - pearls(&before), seq.len() - 1);
        // They hang below the chain, upright.
        let (_, _, _, y1) = dr.bounds().unwrap();
        assert!(y1 > before.bounds().unwrap().3 + 5.0 * PX_PER_MM);
        let r = w.report(&parts, Some(0));
        let n = seq.len() - 1;
        assert!(
            r.items.iter().any(|i| i.0 == n && i.1.starts_with("HeadPin")),
            "{:?}",
            r.items
        );
        assert!(r.steps.iter().any(|t| t.contains("Dangles: make")), "{:?}", r.steps);
        assert!(r.cut_list.iter().any(|t| t.starts_with("Dangles")));
        // Earrings: a cluster at the bottom instead of the head-pin link, fanned out.
        w.mode = WireMode::Earrings;
        w.dangle_count = 3;
        let seq = w.build(&parts, None);
        assert!(!w.is_headpin(seq.len() - 1, seq.len()));
        let plain = WireDesign {
            dangle_count: 0,
            ..w.clone()
        };
        assert!(w.length_px(&seq, &parts, None) > plain.length_px(&seq, &parts, None) + 5.0 * PX_PER_MM);
        let dr = w.layout(&parts, None, WireView::Straight);
        let angles: Vec<f64> = dr
            .pieces
            .iter()
            .filter(|p| matches!(p.piece, Piece::Bead(2)))
            .map(|p| p.angle_deg)
            .collect();
        assert!(
            angles.iter().any(|&a| a < 85.0) && angles.iter().any(|&a| a > 95.0),
            "{angles:?}"
        );
        let r = w.report(&parts, None);
        assert!(
            r.items.iter().any(|i| i.0 == 6 && i.1.starts_with("HeadPin")),
            "{:?}",
            r.items
        );
        assert_eq!(w.describe_change(&plain), "Wire: dangles");
    }

    #[test]
    fn hoop_earrings_beaded_and_wrapped() {
        let cat = catalog();
        let none = BeadCatalog::new();
        let parts = Parts {
            beads: &cat,
            crimps: &none,
            clasps: &[],
            pendants: &none,
        };
        let mut w = design();
        w.mode = WireMode::Hoops;
        w.dangle = WireLink { beads: vec![1] };
        for style in [HoopStyle::Beaded, HoopStyle::Wrapped] {
            for n in [0, 3] {
                w.hoop_style = style;
                w.dangle_count = n;
                let seq = w.build(&parts, None);
                let dr = w.layout(&parts, None, WireView::Straight);
                let (x0, y0, x1, y1) = dr.bounds().unwrap();
                // A pair, side by side, each about as tall as it is across (plus dangles).
                let across = w.hoop_mm * PX_PER_MM;
                assert!(x1 - x0 > 2.0 * across, "{style:?}");
                let most = across * 1.5 + if n > 0 { 25.0 * PX_PER_MM } else { 0.0 };
                assert!(
                    y1 - y0 > across && y1 - y0 < most,
                    "{style:?} {n}: {} of {across}",
                    y1 - y0
                );
                // The beads sit at the bottom.
                let ys: Vec<f64> = dr
                    .pieces
                    .iter()
                    .filter(|p| matches!(p.piece, Piece::Bead(0)))
                    .map(|p| p.cy)
                    .collect();
                assert_eq!(ys.len(), 2);
                assert!(ys.iter().all(|&y| y > across * 0.8), "{ys:?}");
                let r = w.report(&parts, None);
                assert!(r.cut_list[0].starts_with("Hoops: cut 2 x"));
                assert_eq!(r.items.iter().any(|i| i.1.starts_with("HeadPin")), n > 0);
                assert_eq!(
                    r.cut_list.iter().any(|t| t.starts_with("Wrapping wire")),
                    style == HoopStyle::Wrapped
                );
                assert!((r.length_inches - px_to_inches(w.length_px(&seq, &parts, None))).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn automatic_links_use_big_beads_as_focals() {
        let cat = catalog();
        let mut rng = crate::rng::Rng::new(7);
        for seed in 0..30 {
            rng = crate::rng::Rng::new(seed);
            for mode in [WireMode::Chain, WireMode::Earrings] {
                let links = auto_links(&[1, 0, 2], &cat, mode, &mut rng);
                assert!(!links.is_empty() && links.len() <= MAX_LINKS);
                assert!(links
                    .iter()
                    .all(|l| !l.beads.is_empty() && l.beads.len() <= MAX_BEADS_PER_LINK));
                // The 8 mm bead is used, and never as the accent beside a bigger bead.
                assert!(links.iter().any(|l| l.beads.contains(&0)), "{seed} {links:?}");
                for l in &links {
                    if l.beads.len() == 3 {
                        assert_eq!(l.beads[0], l.beads[2], "symmetrical");
                    }
                }
            }
        }
        let _ = rng.next_u64();
        assert_eq!(
            auto_links(&[2], &cat, WireMode::Chain, &mut rng),
            vec![WireLink { beads: vec![2] }]
        );
        assert!(auto_links(&[], &cat, WireMode::Chain, &mut rng).is_empty());
    }

    #[test]
    fn changes_are_named_for_the_history() {
        let a = design();
        let mut b = a.clone();
        b.links[1].beads.push(0);
        assert_eq!(b.describe_change(&a), "Wire: bead added to Link B");
        let mut c = a.clone();
        c.links[0].beads.pop();
        assert_eq!(c.describe_change(&a), "Wire: bead taken off Link A");
        let mut d = a.clone();
        d.links.push(WireLink::default());
        assert_eq!(d.describe_change(&a), "Wire: 3 links");
        let mut e = a.clone();
        e.gauge = 22;
        assert_eq!(e.describe_change(&a), "Wire: gauge");
        let mut f = a.clone();
        f.length_adjust = 1;
        assert_eq!(f.describe_change(&a), "Wire: length");
    }

    #[test]
    fn beads_move_within_and_between_links() {
        let mut w = WireDesign {
            links: vec![WireLink { beads: vec![0, 1, 2] }, WireLink { beads: vec![2] }],
            ..WireDesign::default()
        };
        assert!(w.move_bead(0, 0, 0, 3)); // first to the end
        assert_eq!(w.links[0].beads, vec![1, 2, 0]);
        assert!(w.move_bead(0, 2, 0, 0)); // last to the front
        assert_eq!(w.links[0].beads, vec![0, 1, 2]);
        assert!(!w.move_bead(0, 1, 0, 1) && !w.move_bead(0, 1, 0, 2)); // dropped where it was
        assert!(w.move_bead(0, 1, 1, 0)); // to the front of the other link
        assert_eq!(
            (w.links[0].beads.clone(), w.links[1].beads.clone()),
            (vec![0, 2], vec![1, 2])
        );
        assert!(!w.move_bead(0, 5, 1, 0) && !w.move_bead(0, 0, 1, 9) && !w.move_bead(3, 0, 0, 0));
        w.links[1].beads = vec![1; MAX_BEADS_PER_LINK];
        assert!(!w.move_bead(0, 0, 1, 0), "the target link is full");
    }

    #[test]
    fn empty_links_are_tidied_away() {
        let e = WireLink::default;
        let b = |x| WireLink { beads: vec![x] };
        let mut w = WireDesign {
            links: vec![e(), e(), b(0), b(1), e()],
            ..WireDesign::default()
        };
        // Keep the empty link being filled in (index 4); it moves to index 2.
        assert_eq!(w.remove_empty_links(4), 2);
        assert_eq!(w.links, vec![b(0), b(1), e()]);
        // Keep a full link: the empty one goes.
        assert_eq!(w.remove_empty_links(1), 1);
        assert_eq!(w.links, vec![b(0), b(1)]);
        let mut none = WireDesign::default();
        assert_eq!(none.remove_empty_links(0), 0);
    }

    fn walk(w: &WireDesign, parts: &Parts) -> (f64, WireDrawing) {
        let seq = w.build(parts, Some(0));
        (
            w.length_px(&seq, parts, Some(0)),
            w.layout(parts, Some(0), WireView::Straight),
        )
    }

    #[test]
    fn figure8_links_join_the_chain() {
        let (cat, cl) = (catalog(), clasps());
        let none = BeadCatalog::new();
        let parts = Parts {
            beads: &cat,
            crimps: &none,
            clasps: &cl,
            pendants: &none,
        };
        let mut w = design();
        w.connector = Connector::Figure8;
        let seq = w.build(&parts, Some(0));
        let len = px_to_inches(w.length_px(&seq, &parts, Some(0)));
        assert!((len - 7.5).abs() < 0.6, "{len}");
        let r = w.report(&parts, Some(0));
        // One figure-8 between links and one to each clasp half; no jump rings.
        let cut = r.cut_list.iter().find(|l| l.starts_with("Figure-8 links")).unwrap();
        assert!(cut.contains(&format!("cut {} x", seq.len() + 1)), "{cut}");
        assert!(!r.items.iter().any(|i| i.1.starts_with("JumpRing")));
        assert!(r.steps.iter().any(|s| s.contains("figure-8 links")));
        // Drawn end to end as calculated.
        let dr = w.layout(&parts, Some(0), WireView::Straight);
        let first = dr.pieces.first().unwrap();
        let last = dr.pieces.last().unwrap();
        let drawn = (last.cx + last.width / 2.0) - (first.cx - first.width / 2.0);
        assert!(
            (drawn - 8.0 - w.length_px(&seq, &parts, Some(0))).abs() < 3.0 * w.d(),
            "{drawn}"
        );
    }

    #[test]
    fn handmade_clasps() {
        let (cat, cl) = (catalog(), clasps());
        let none = BeadCatalog::new();
        let parts = Parts {
            beads: &cat,
            crimps: &none,
            clasps: &cl,
            pendants: &none,
        };
        for kind in [ClaspKind::SHook, ClaspKind::HookEye, ClaspKind::Toggle] {
            let mut w = design();
            w.clasp_kind = kind;
            let (len, dr) = walk(&w, &parts);
            assert!((px_to_inches(len) - 7.5).abs() < 0.6, "{kind:?} {}", px_to_inches(len));
            // No bought clasp pictures; the clasp is wire.
            assert!(dr.pieces.iter().all(|p| matches!(p.piece, Piece::Bead(_))));
            let r = w.report(&parts, Some(0));
            assert!(!r.items.iter().any(|i| i.1.ends_with("(clasp)")), "{kind:?}");
            // Wire for the links (20 ga) and for the clasp (18 ga).
            assert!(
                r.items.iter().any(|i| i.1 == "Wire 18ga Copper half-hard (inches)"),
                "{:?}",
                r.items
            );
            assert!(r.items.iter().any(|i| i.1 == "Wire 20ga Copper half-hard (inches)"));
            assert!(r.summary.iter().any(|l| l.contains("of 18 ga")));
            let want = match kind {
                ClaspKind::SHook => vec!["S-hook clasp: cut 1 x"],
                ClaspKind::Toggle => vec!["Toggle bar: cut 1 x", "Toggle ring: cut 1 x"],
                _ => vec!["Hook clasp: cut 1 x", "Figure-8 eye: cut 1 x"],
            };
            for wnt in want {
                assert!(
                    r.cut_list.iter().any(|l| l.starts_with(wnt) && l.ends_with("of 18 ga")),
                    "{:?}",
                    r.cut_list
                );
            }
            assert!(r.steps.iter().any(|s| s.contains("Wire Parts tab")));
            // Worn length is a little shorter than laid out.
            let laid = dr.bounds().unwrap();
            assert!(len < laid.2 - laid.0);
        }
    }

    #[test]
    fn every_hook_with_every_eye() {
        let (cat, cl) = (catalog(), clasps());
        let none = BeadCatalog::new();
        let parts = Parts {
            beads: &cat,
            crimps: &none,
            clasps: &cl,
            pendants: &none,
        };
        for kind in [
            ClaspKind::HookEye,
            ClaspKind::SpiralHook,
            ClaspKind::BeadHook,
            ClaspKind::DoubleHook,
        ] {
            for eye in EyeKind::ALL {
                let mut w = design();
                w.clasp_kind = kind;
                w.eye_kind = eye;
                let (len, dr) = walk(&w, &parts);
                assert!(
                    (px_to_inches(len) - 7.5).abs() < 0.6,
                    "{kind:?} {eye:?} {}",
                    px_to_inches(len)
                );
                assert!(dr.bounds().is_some());
                let r = w.report(&parts, Some(0));
                let hook = kind.hook().unwrap().label();
                assert!(
                    r.cut_list.iter().any(|l| l.starts_with(&format!("{hook}: cut 1 x"))),
                    "{:?}",
                    r.cut_list
                );
                let eye_name = if eye == EyeKind::Figure8 {
                    "Figure-8 eye"
                } else {
                    eye.label()
                };
                assert!(
                    r.cut_list
                        .iter()
                        .any(|l| l.starts_with(&format!("{eye_name}: cut 1 x"))),
                    "{:?}",
                    r.cut_list
                );
                assert!(r.steps.iter().any(|s| s.contains(&eye.label().to_lowercase())));
                if kind == ClaspKind::BeadHook {
                    // The bead on the hook is Link A's first bead (Gold4mmRD), drawn and counted.
                    let seq = w.build(&parts, Some(0));
                    let in_links = seq.iter().filter(|&&l| l == 0).count() * 2;
                    let gold = r.items.iter().find(|i| i.1 == "Gold4mmRD").unwrap().0;
                    assert_eq!(gold, in_links + 1);
                    let beads = dr.pieces.iter().filter(|p| p.piece == Piece::Bead(1)).count();
                    assert_eq!(beads, in_links + 1);
                    assert!((w.part_in(PartKind::BeadHook, &cat).bead_mm - 4.0).abs() < 0.1);
                }
            }
        }
    }

    #[test]
    fn handmade_earring_parts() {
        let cat = catalog();
        let none = BeadCatalog::new();
        let parts = Parts {
            beads: &cat,
            crimps: &none,
            clasps: &[],
            pendants: &none,
        };
        let mut w = design();
        w.mode = WireMode::Earrings;
        let bought = w.length_px(&w.build(&parts, None), &parts, None);
        w.ear_wires = EarWireKind::Handmade;
        w.headpin_kind = HeadPinKind::Spiral;
        let r = w.report(&parts, None);
        assert!(
            !r.items
                .iter()
                .any(|i| i.1.starts_with("EarWire") || i.1.starts_with("HeadPin")),
            "{:?}",
            r.items
        );
        assert!(r.cut_list.iter().any(|l| l.starts_with("Ear wires: cut 2 x")));
        assert!(r.cut_list.iter().any(|l| l.contains("spiral head pin): cut 2 x")));
        assert!(r.steps.iter().any(|s| s.contains("ear wires and spiral head pins")));
        // A spiral is longer than a head pin's head.
        let spiral = w.length_px(&w.build(&parts, None), &parts, None);
        assert!(spiral > bought + 4.0 * PX_PER_MM, "{spiral} {bought}");
        let dr = w.layout(&parts, None, WireView::Straight);
        let b = dr.bounds().unwrap();
        // The ear wire's hook rises about 13 mm above its loop (which is at y = 0).
        assert!((b.1 / PX_PER_MM + 13.4).abs() < 1.0, "{}", b.1 / PX_PER_MM);
        assert!(r.steps.iter().any(|s| s.contains("(6 pieces)")), "{:?}", r.steps);
        // Figure-8s above each link.
        w.connector = Connector::Figure8;
        let r = w.report(&parts, None);
        assert!(
            r.cut_list.iter().any(|l| l.starts_with("Figure-8 links: cut 4 x")),
            "{:?}",
            r.cut_list
        );
    }

    #[test]
    fn strokes_are_drawn_into_pictures() {
        let mut canvas = Rgba::filled(100, 100, [255, 255, 255, 255]);
        let fit = Fit {
            scale: 1.0,
            off_x: 0.0,
            off_y: 0.0,
        };
        let st = WireStroke {
            points: vec![(10.0, 50.0), (90.0, 50.0)],
            closed: false,
            width: 6.0,
            rgb: [200, 100, 50],
        };
        draw_strokes(&mut canvas, &[st], fit);
        let px = |x: u32, y: u32| canvas.pixels[((y * 100 + x) * 4) as usize];
        assert_eq!(px(50, 50), 200);
        assert_eq!(px(50, 10), 255);
    }
}
