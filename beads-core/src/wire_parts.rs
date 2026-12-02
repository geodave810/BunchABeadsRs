//! Wire Parts: hand-made wire components (the component library).
//!
//! Each part is described once, as the centre line of its wire in the order
//! it is formed (starting from the end you begin bending), plus the steps
//! that form it. Everything else follows from that one description:
//! - the wire to cut (the path's length plus a little to hold and trim),
//! - the finished drawing (used on the Wire Parts tab and in Wire Links designs),
//! - the written steps,
//! - the "Show Me How" animation (wire_anim::PathAnimation).
//!
//! Units are millimetres, in picture coordinates (x right, y down). Parts
//! that join along a chain (figure-8, S-hook, hook clasp) lie along x;
//! parts that hang (ear wire, spiral head pin) lie along y.

use crate::wire::gauge_mm;
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartKind {
    /// Two loops in opposite directions: a link between links, or a clasp's eye.
    Figure8,
    /// An S of two hooks: one closed onto the chain, one catches the other end.
    SHook,
    /// A shepherd's hook with a loop at one end (used with a figure-8 eye).
    Hook,
    /// A French hook ear wire.
    EarWire,
    /// A head pin with a flat spiral instead of a head.
    SpiralHeadPin,
    /// The bar of a toggle clasp, with a loop in the middle.
    ToggleBar,
    /// The ring of a toggle clasp, closed with wraps beside a small loop.
    ToggleRing,
    /// A hook whose tip curls into a small spiral.
    SpiralHook,
    /// A hook with a bead on its shank.
    BeadHook,
    /// A hook made of wire folded double, for strength.
    DoubleHook,
    /// A small wrapped ring for a hook to catch.
    RingEye,
    /// An eye with a flat spiral beside it.
    SpiralEye,
}

impl PartKind {
    pub const ALL: [PartKind; 12] = [
        PartKind::Figure8,
        PartKind::SHook,
        PartKind::Hook,
        PartKind::SpiralHook,
        PartKind::BeadHook,
        PartKind::DoubleHook,
        PartKind::ToggleBar,
        PartKind::ToggleRing,
        PartKind::RingEye,
        PartKind::SpiralEye,
        PartKind::EarWire,
        PartKind::SpiralHeadPin,
    ];

    /// Which group it is listed under on the Wire Parts tab.
    pub fn group(self) -> &'static str {
        match self {
            PartKind::Figure8 => "Joins",
            PartKind::SHook
            | PartKind::Hook
            | PartKind::SpiralHook
            | PartKind::BeadHook
            | PartKind::DoubleHook
            | PartKind::ToggleBar
            | PartKind::ToggleRing => "Clasps",
            PartKind::RingEye | PartKind::SpiralEye => "Eyes (for hooks)",
            PartKind::EarWire | PartKind::SpiralHeadPin => "Earrings",
        }
    }

    /// The size a new design starts with, mm.
    pub fn default_size(self) -> f64 {
        match self {
            PartKind::Figure8 => 3.0,
            PartKind::SHook => 16.0,
            PartKind::Hook | PartKind::SpiralHook | PartKind::BeadHook | PartKind::DoubleHook => 20.0,
            PartKind::EarWire => 0.0,
            PartKind::SpiralHeadPin => 6.0,
            PartKind::ToggleBar => 24.0,
            PartKind::ToggleRing => 12.0,
            PartKind::RingEye | PartKind::SpiralEye => 5.0,
        }
    }

    /// Is it a hook that needs an eye at the other end?
    pub fn is_hook(self) -> bool {
        matches!(self, PartKind::Hook | PartKind::SpiralHook | PartKind::BeadHook | PartKind::DoubleHook)
    }

    pub fn label(self) -> &'static str {
        match self {
            PartKind::Figure8 => "Figure-8 link",
            PartKind::SHook => "S-hook clasp",
            PartKind::Hook => "Hook clasp",
            PartKind::EarWire => "Ear wire (French hook)",
            PartKind::SpiralHeadPin => "Spiral head pin",
            PartKind::ToggleBar => "Toggle bar",
            PartKind::ToggleRing => "Toggle ring",
            PartKind::SpiralHook => "Spiral hook clasp",
            PartKind::BeadHook => "Bead hook clasp",
            PartKind::DoubleHook => "Double-wire hook clasp",
            PartKind::RingEye => "Ring eye",
            PartKind::SpiralEye => "Spiral eye",
        }
    }

    /// One line on what it is for.
    pub fn about(self) -> &'static str {
        match self {
            PartKind::Figure8 => {
                "Two loops turned opposite ways. Use it to join links instead of jump rings, or as the eye of a hook clasp."
            }
            PartKind::SHook => {
                "A clasp in one piece: one hook is squeezed shut on the chain, the other catches the loop at the far end."
            }
            PartKind::Hook => "A shepherd's hook with a loop to fix it to the chain. It catches a figure-8 eye at the other end.",
            PartKind::EarWire => "A hand-made French hook for earrings, in place of bought ear wires.",
            PartKind::SpiralHeadPin => "A head pin ending in a flat spiral, for the bottom of an earring or dangle.",
            PartKind::ToggleBar => {
                "The bar of a toggle clasp: it goes sideways through the toggle ring and lies across it. Its length follows the ring."
            }
            PartKind::ToggleRing => "The ring of a toggle clasp, closed with wraps beside a small loop that fixes it to the chain.",
            PartKind::SpiralHook => "A hook whose tip curls into a small spiral: decorative, and the tip can't catch on clothes.",
            PartKind::BeadHook => "A hook with a bead on its shank, so the clasp matches the design (it uses the first bead of Link A).",
            PartKind::DoubleHook => "A hook made from wire folded in half: much stiffer, for heavier necklaces.",
            PartKind::RingEye => "A small ring closed with wraps, for a hook to catch. Use it in place of a figure-8 eye.",
            PartKind::SpiralEye => "An eye with a flat spiral beside it, for a hook to catch. Use it in place of a figure-8 eye.",
        }
    }

    /// Lies along the chain (x) or hangs (y)?
    pub fn hangs(self) -> bool {
        matches!(self, PartKind::EarWire | PartKind::SpiralHeadPin)
    }
}

/// What the hands are doing in a forming step (drawn in the animation).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormTool {
    None,
    /// Round-nose pliers (or a round former): drawn at the centre of the curve
    /// being made, the size of that curve.
    RoundNose,
    /// Chain-nose pliers holding what has been made so far.
    ChainNose,
    /// Cutters trimming the spare wire at the end.
    Cutters,
}

/// One step of making a part.
#[derive(Clone, Debug, PartialEq)]
pub struct FormStep {
    pub caption: String,
    pub secs: f64,
    /// How much of the path (mm from its start) is formed by the end of the step.
    pub until: f64,
    pub tool: FormTool,
    /// The spare wire at the end is cut off during this step.
    pub trim: bool,
}

/// A part with its sizes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub kind: PartKind,
    pub gauge: u32,
    /// The main size, mm: figure-8 loop, ring or eye inside diameter; hook
    /// length; toggle bar length; spiral outside diameter. (The ear wire has a
    /// fixed shape.)
    pub size: f64,
    /// Spiral head pin: turns of the spiral.
    pub turns: f64,
    /// Bead hook: the bead's length along the wire, mm.
    pub bead_mm: f64,
}

/// Builds a path, noting where each stage of the forming ends.
struct PathBuild {
    p: Vec<(f64, f64)>,
    marks: Vec<f64>,
}

impl PathBuild {
    fn new() -> Self {
        PathBuild { p: Vec::new(), marks: Vec::new() }
    }
    fn to(&mut self, x: f64, y: f64) {
        self.p.push((x, y));
    }
    /// Points of `f(a)` for a from a0 to a1 (r: the radius, for spacing).
    fn arc(&mut self, f: impl Fn(f64) -> (f64, f64), a0: f64, a1: f64, r: f64) {
        let n = (((a1 - a0).abs() * r.max(0.2) / 0.25).ceil() as usize).max(4);
        for k in 0..=n {
            self.p.push(f(a0 + (a1 - a0) * k as f64 / n as f64));
        }
    }
    /// Turns of wire wrapped round a straight stem along y = 0 from x0 to x1,
    /// seen from the front: a slanted stroke across the stem for each turn,
    /// with the part behind the stem nearly upright.
    fn coil(&mut self, x0: f64, x1: f64, d: f64, turns: u32) {
        let pitch = (x1 - x0) / turns.max(1) as f64;
        for k in 0..turns.max(1) {
            let xa = x0 + pitch * k as f64;
            self.to(xa + 0.2 * pitch, -1.45 * d);
            self.to(xa + 0.95 * pitch, 1.45 * d);
        }
    }
    /// A flat spiral round (cx, cy) from radius r0 to r1, turning from angle
    /// a0 to a1 (y down, so increasing angles turn clockwise on screen).
    fn spiral(&mut self, (cx, cy): (f64, f64), r0: f64, r1: f64, a0: f64, a1: f64) {
        let n = (((a1 - a0).abs() / 0.08).ceil() as usize).max(8);
        for k in 0..=n {
            let t = k as f64 / n as f64;
            let a = a0 + (a1 - a0) * t;
            let r = r0 + (r1 - r0) * t;
            self.p.push((cx + r * a.cos(), cy + r * a.sin()));
        }
    }
    fn mark(&mut self) {
        self.marks.push(path_len(&self.p));
    }
}

/// The same polyline moved sideways by `o` (to the left of its direction).
fn offset(p: &[(f64, f64)], o: f64) -> Vec<(f64, f64)> {
    let n = p.len();
    (0..n)
        .map(|i| {
            let (a, b) = (p[i.saturating_sub(1)], p[(i + 1).min(n - 1)]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let l = dx.hypot(dy).max(1e-9);
            (p[i].0 - dy / l * o, p[i].1 + dx / l * o)
        })
        .collect()
}

/// Turns wrapped round a stem by the closing of rings and hooks.
const WRAPS: u32 = 2;

/// Inside diameter of an ear wire's loop and a hook clasp's loop, mm.
const SMALL_LOOP: f64 = 2.5;
/// Straight stem drawn above a spiral head pin while it is being made, mm.
pub const SPIRAL_STEM: f64 = 14.0;

impl Part {
    pub fn new(kind: PartKind, gauge: u32, size: f64, turns: f64) -> Self {
        let size = match kind {
            PartKind::Figure8 => size.clamp(1.5, 12.0),
            PartKind::SHook => size.clamp(8.0, 40.0),
            PartKind::Hook => size.clamp(10.0, 40.0),
            PartKind::EarWire => 0.0,
            PartKind::SpiralHeadPin => size.clamp(3.0, 20.0),
            PartKind::ToggleBar => size.clamp(10.0, 50.0),
            PartKind::ToggleRing => size.clamp(6.0, 30.0),
            PartKind::SpiralHook | PartKind::BeadHook | PartKind::DoubleHook => size.clamp(10.0, 40.0),
            PartKind::RingEye | PartKind::SpiralEye => size.clamp(3.0, 15.0),
        };
        Part {
            kind,
            gauge: gauge.clamp(12, 28),
            size,
            turns: turns.clamp(1.0, 6.0),
            bead_mm: if kind == PartKind::BeadHook { 6.0 } else { 0.0 },
        }
    }

    /// The bead hook's bead, mm long.
    pub fn with_bead(mut self, mm: f64) -> Self {
        if self.kind == PartKind::BeadHook {
            self.bead_mm = mm.clamp(2.0, 20.0);
        }
        self
    }

    /// Wire diameter, mm.
    pub fn d(&self) -> f64 {
        gauge_mm(self.gauge)
    }

    /// The wire's centre line in the order it is formed, mm.
    pub fn path(&self) -> Vec<(f64, f64)> {
        if let Some(b) = self.built() {
            return b.p;
        }
        let d = self.d();
        let mut p = Vec::new();
        let arc = |p: &mut Vec<(f64, f64)>, f: &dyn Fn(f64) -> (f64, f64), a0: f64, a1: f64, r: f64| {
            let n = (((a1 - a0).abs() * r / 0.25).ceil() as usize).max(4);
            for k in 0..=n {
                p.push(f(a0 + (a1 - a0) * k as f64 / n as f64));
            }
        };
        match self.kind {
            PartKind::Figure8 => {
                // Loop A anticlockwise from its inner side, then loop B the other way.
                let r = (self.size + d) / 2.0;
                let (ax, bx) = (r + d / 2.0, 3.0 * r + 1.5 * d);
                arc(&mut p, &|a| (ax + r * a.cos(), -r * a.sin()), 0.0, TAU, r);
                arc(&mut p, &|a| (bx + r * a.cos(), -r * a.sin()), PI, -PI, r);
            }
            PartKind::SHook => {
                // Two hooks of radius R, drawn as a letter S lying along x.
                let r = (self.size - d) / 4.0;
                // In "letter" coordinates (y up), then turned to lie along x.
                let put = |x: f64, y: f64| (2.0 * r - y, x);
                arc(&mut p, &|a| put(r * a.cos(), r + r * a.sin()), -PI / 6.0, 1.5 * PI, r);
                arc(&mut p, &|a| put(r * a.cos(), -r + r * a.sin()), PI / 2.0, -7.0 * PI / 6.0, r);
            }
            PartKind::Hook => {
                // Loop at the chain end (right), shank, the hook (left), tip flared out.
                let l = self.size;
                let rl = (SMALL_LOOP + d) / 2.0;
                let r = 0.2 * l;
                let cx = l - rl - d / 2.0;
                arc(&mut p, &|a| (cx - rl * a.cos(), -rl * a.sin()), 0.0, TAU, rl);
                arc(&mut p, &|a| (r - r * a.sin(), -r + r * a.cos()), 0.0, PI, r);
                p.push((r + 0.42 * l, -2.0 * r));
                p.push((r + 0.52 * l, -2.0 * r - 0.45 * r));
            }
            PartKind::EarWire => {
                // Small loop at the bottom (its top at y = 0), up the front,
                // over a 12 mm curve, down the back, end flared.
                let rl = (SMALL_LOOP + d) / 2.0;
                let cy = SMALL_LOOP / 2.0 + d;
                arc(&mut p, &|a| (rl * a.sin(), cy - rl * a.cos()), 0.0, TAU, rl);
                p.push((0.0, -7.0));
                arc(&mut p, &|a| (6.0 - 6.0 * a.cos(), -7.0 - 6.0 * a.sin()), 0.0, PI, 6.0);
                p.push((12.4, 6.0));
                p.push((13.6, 9.0));
            }
            PartKind::SpiralHeadPin => {
                // From the middle of the spiral outwards; the outer end comes out
                // at the top and is bent straight up as the stem.
                let ro = self.size / 2.0 - d / 2.0;
                let r0 = (1.2 * d).min(ro / 2.0);
                let total = TAU * self.turns;
                let turn0 = -PI / 2.0 - total; // so the outer end is at the top
                let cy = ro + d / 2.0 + 2.5;
                let n = (total / 0.08).ceil() as usize;
                for k in 0..=n {
                    let a = total * k as f64 / n as f64;
                    let r = r0 + (ro - r0) * a / total;
                    p.push((r * (a + turn0).cos(), cy + r * (a + turn0).sin()));
                }
                p.push((0.0, 0.0));
            }
            _ => unreachable!("built() draws the other parts"),
        }
        p
    }

    /// The newer parts, built with the stages of forming marked.
    fn built(&self) -> Option<PathBuild> {
        let d = self.d();
        let rl = (SMALL_LOOP + d) / 2.0;
        let mut b = PathBuild::new();
        let coil_len = WRAPS as f64 * 1.1 * d + 0.4;
        match self.kind {
            PartKind::ToggleRing | PartKind::RingEye => {
                // Left to right: small loop, the wrapped neck, the ring.
                let r = (self.size + d) / 2.0;
                let xs = rl + d / 2.0;
                let xr = xs + rl;
                let xn = xr + coil_len;
                let xc = xn + r;
                b.arc(|a| (xc - r * a.cos(), -r * a.sin()), 0.0, TAU, r);
                b.mark();
                b.to(xr, 0.0);
                b.arc(|a| (xs + rl * a.cos(), -rl * a.sin()), 0.0, TAU, rl);
                b.mark();
                b.coil(xr, xn, d, WRAPS);
                b.mark();
            }
            PartKind::ToggleBar => {
                // A bar across the chain, with a loop in its middle pointing along it.
                let h = self.size / 2.0;
                b.to(0.0, -h);
                b.to(0.0, 0.0);
                b.arc(|a| (rl - rl * a.cos(), -rl * a.sin()), 0.0, TAU, rl);
                b.mark();
                b.to(0.0, h);
                b.mark();
            }
            PartKind::Hook | PartKind::SpiralHook | PartKind::BeadHook => {
                let l = self.size;
                let le = l + self.bead_mm + if self.kind == PartKind::BeadHook { 1.0 } else { 0.0 };
                let r = 0.2 * l;
                let cx = le - rl - d / 2.0;
                b.arc(|a| (cx - rl * a.cos(), -rl * a.sin()), 0.0, TAU, rl);
                b.mark();
                if self.kind == PartKind::BeadHook {
                    b.to(cx - rl - 0.8 - self.bead_mm, 0.0);
                    b.mark();
                }
                b.arc(|a| (r - r * a.sin(), -r + r * a.cos()), 0.0, PI, r);
                b.to(r + 0.42 * l, -2.0 * r);
                b.mark();
                if self.kind == PartKind::SpiralHook {
                    // The tip curls down into a spiral, towards the shank.
                    let r0 = (0.1 * l).clamp(1.5, 3.0);
                    let tip = (r + 0.42 * l, -2.0 * r);
                    b.spiral((tip.0, tip.1 + r0), r0, 0.35 * r0, -PI / 2.0, -PI / 2.0 + TAU * 1.6);
                } else {
                    b.to(r + 0.52 * l, -2.0 * r - 0.45 * r);
                }
                b.mark();
            }
            PartKind::DoubleHook => {
                // The hook's centre line, then the wire folded double along it.
                let l = self.size;
                let r = 0.2 * l;
                let xl = l - 2.0 * rl - d / 2.0;
                let x0 = xl - (3.0 * 1.1 * d + 0.4);
                let mut h = PathBuild::new();
                h.to(x0, 0.0);
                h.arc(|a| (r - r * a.sin(), -r + r * a.cos()), 0.0, PI, r);
                h.to(r + 0.42 * l, -2.0 * r);
                let o = 0.55 * d;
                let a_side = offset(&h.p, o);
                let mut b_side = offset(&h.p, -o);
                b_side.reverse();
                b.p.extend(a_side.iter().copied());
                // The fold at the tip.
                let n = h.p.len();
                let (tip, prev) = (h.p[n - 1], h.p[n - 2]);
                let (tx, ty) = (tip.0 - prev.0, tip.1 - prev.1);
                let tl = tx.hypot(ty).max(1e-9);
                let (tx, ty) = (tx / tl, ty / tl);
                let (nx, ny) = (-ty, tx);
                b.arc(
                    |a| (tip.0 + o * (nx * a.cos() + tx * a.sin()), tip.1 + o * (ny * a.cos() + ty * a.sin())),
                    0.0,
                    PI,
                    o,
                );
                b.p.extend(b_side.iter().copied());
                b.mark();
                // One end makes the loop, the other wraps round the doubled shank.
                b.to(xl, 0.0);
                b.arc(|a| (xl + rl - rl * a.cos(), -rl * a.sin()), 0.0, TAU, rl);
                b.mark();
                b.coil(xl, x0, d, 3);
                b.mark();
            }
            PartKind::SpiralEye => {
                // Left to right: small loop, the eye, a flat spiral.
                let r = (self.size + d) / 2.0;
                let xs = rl + d / 2.0;
                let xe0 = 2.0 * rl + d + 1.0;
                let xe = xe0 + r;
                let ro = (0.45 * self.size).clamp(1.5, 3.5);
                let total = TAU * 1.75;
                let c = (xe + r + 0.6 + ro, 0.0);
                b.spiral(c, 1.2 * d, ro, PI - total, PI);
                b.mark();
                b.to(xe + r, 0.0);
                b.arc(|a| (xe + r * a.cos(), -r * a.sin()), 0.0, PI, r);
                b.mark();
                b.to(xs + rl, 0.0);
                b.arc(|a| (xs + rl * a.cos(), -rl * a.sin()), 0.0, TAU, rl);
                b.to(xe0, 0.0);
                b.mark();
                b.arc(|a| (xe + r * a.cos(), -r * a.sin()), PI, TAU, r);
                b.mark();
            }
            _ => return None,
        }
        Some(b)
    }

    /// Where the forming stages end, mm along the path.
    fn marks(&self) -> Vec<f64> {
        self.built().map(|b| b.marks).unwrap_or_default()
    }

    /// Bead hook: the bead's centre, mm, and how far along the path it is.
    pub fn bead_at(&self) -> Option<((f64, f64), f64)> {
        if self.kind != PartKind::BeadHook {
            return None;
        }
        let s = self.marks()[0] + 0.4 + self.bead_mm / 2.0;
        let (p, _) = point_at(&self.path(), s);
        Some((p, s))
    }

    /// Length of the path, mm.
    pub fn path_len(&self) -> f64 {
        path_len(&self.path())
    }

    /// Extra wire cut to hold and trim, mm.
    pub fn spare(&self) -> f64 {
        match self.kind {
            PartKind::Figure8 => 6.0,
            PartKind::SHook | PartKind::Hook => 6.0,
            PartKind::EarWire => 4.0,
            PartKind::SpiralHeadPin => 0.0, // the stem carries on: counted with the link
            PartKind::ToggleBar | PartKind::ToggleRing | PartKind::RingEye => 6.0,
            PartKind::BeadHook | PartKind::DoubleHook => 6.0,
            PartKind::SpiralEye => 4.0,
            PartKind::SpiralHook => 0.0, // its end is inside the spiral
        }
    }

    /// Wire to cut for one part, mm (spiral head pin: the spiral and bend only).
    pub fn wire_mm(&self) -> f64 {
        let file = if self.kind == PartKind::SpiralHook { 4.0 } else { 0.0 };
        self.path_len() + self.spare() + file
    }

    /// Size along the chain (x) or the drop (y), outside edge to outside edge, mm.
    pub fn extent(&self) -> f64 {
        let (lo, hi) = self.span();
        hi - lo
    }

    /// Lowest and highest x (or y, for hanging parts) of the wire's outside, mm.
    pub fn span(&self) -> (f64, f64) {
        let d = self.d();
        let p = self.path();
        let v = |q: &(f64, f64)| if self.kind.hangs() { q.1 } else { q.0 };
        let lo = p.iter().map(v).fold(f64::MAX, f64::min);
        let hi = p.iter().map(v).fold(f64::MIN, f64::max);
        match self.kind {
            // The spiral head pin starts at the stem (no half-wire above it).
            PartKind::SpiralHeadPin => (lo, hi + d / 2.0),
            _ => (lo - d / 2.0, hi + d / 2.0),
        }
    }

    /// Radius of a hook's curve, mm (how deep a hook sits over what it catches).
    pub fn hook_radius(&self) -> f64 {
        match self.kind {
            PartKind::SHook => (self.size - self.d()) / 4.0,
            PartKind::Hook | PartKind::SpiralHook | PartKind::BeadHook | PartKind::DoubleHook => 0.2 * self.size,
            _ => 0.0,
        }
    }

    /// How to make it.
    pub fn steps(&self) -> Vec<FormStep> {
        let total = self.path_len();
        let d = self.d();
        let cut = format!("{:.1} in ({:.0} mm) of {} ga wire", self.wire_mm() / 25.4, self.wire_mm(), self.gauge);
        let step = |caption: String, secs: f64, until: f64, tool: FormTool| FormStep {
            caption,
            secs,
            until: until.min(total),
            tool,
            trim: false,
        };
        let trim = |caption: String| FormStep { caption, secs: 2.5, until: total, tool: FormTool::Cutters, trim: true };
        let mm = |v: f64| {
            let s = format!("{v:.1}");
            s.trim_end_matches(".0").to_string()
        };
        match self.kind {
            PartKind::Figure8 => {
                let r = (self.size + d) / 2.0;
                vec![
                    step(format!("Cut {cut} for each link."), 2.5, 0.0, FormTool::None),
                    step(
                        format!("Make a {} mm loop at one end with round-nose pliers, right round.", mm(self.size)),
                        4.0,
                        TAU * r,
                        FormTool::RoundNose,
                    ),
                    step(
                        "Turn it over and roll a second loop the other way, so the two loops meet in the middle.".into(),
                        4.5,
                        total,
                        FormTool::RoundNose,
                    ),
                    trim("Trim the spare wire where the loops meet and press the ends flat.".into()),
                    step(
                        "To join it, open a loop sideways like a jump ring, hook it on and close it.".into(),
                        3.0,
                        total,
                        FormTool::None,
                    ),
                ]
            }
            PartKind::SHook => {
                let r = self.hook_radius();
                let first = (1.5 * PI + PI / 6.0) * r;
                vec![
                    step(format!("Cut {cut}. A clasp needs firm wire: half hard is best."), 2.5, 0.0, FormTool::None),
                    step(
                        format!(
                            "Bend the first hook round the round-nose pliers (or a {} mm rod), most of the way round.",
                            mm(2.0 * r)
                        ),
                        4.5,
                        first,
                        FormTool::RoundNose,
                    ),
                    step(
                        "Turn the piece and bend the second hook the opposite way, to make an S.".into(),
                        4.5,
                        total,
                        FormTool::RoundNose,
                    ),
                    trim("Trim the ends to match and file them smooth.".into()),
                    step(
                        "Tap the curves with a hammer to harden them. Squeeze one hook shut onto the chain; the other catches the far end."
                            .into(),
                        3.5,
                        total,
                        FormTool::None,
                    ),
                ]
            }
            PartKind::Hook => {
                let rl = (SMALL_LOOP + d) / 2.0;
                let r = self.hook_radius();
                let shank = self.size - 2.0 * rl - d - r;
                let after_hook = TAU * rl + shank.max(0.0) + PI * r;
                vec![
                    step(format!("Cut {cut}. A clasp needs firm wire: half hard is best."), 2.5, 0.0, FormTool::None),
                    step(
                        format!("Make a {} mm loop at one end with round-nose pliers.", mm(SMALL_LOOP)),
                        3.5,
                        TAU * rl,
                        FormTool::RoundNose,
                    ),
                    step(
                        format!(
                            "Bend the hook back round a {} mm rod (or the thick part of the round-nose pliers).",
                            mm(2.0 * r)
                        ),
                        4.5,
                        after_hook,
                        FormTool::RoundNose,
                    ),
                    step("Bend the tip out a little so the eye slides on easily.".into(), 2.5, total, FormTool::ChainNose),
                    trim("Trim the tip and file it smooth.".into()),
                    step(
                        "Tap the curve with a hammer to harden it. The hook catches a figure-8 eye at the other end."
                            .into(),
                        3.0,
                        total,
                        FormTool::None,
                    ),
                ]
            }
            PartKind::EarWire => {
                let rl = (SMALL_LOOP + d) / 2.0;
                let up = TAU * rl + 7.0 + d;
                let curve = up + PI * 6.0;
                vec![
                    step(format!("Cut {cut} for each ear wire."), 2.5, 0.0, FormTool::None),
                    step(
                        format!("Make a small {} mm loop at one end with round-nose pliers.", mm(SMALL_LOOP)),
                        3.5,
                        TAU * rl,
                        FormTool::RoundNose,
                    ),
                    step("Bend the wire straight up from the loop, keeping the loop centred.".into(), 2.5, up, FormTool::ChainNose),
                    step(
                        "Bend it over a round former about 12 mm across (a thick marker pen works) to make the curve.".into(),
                        4.0,
                        curve,
                        FormTool::RoundNose,
                    ),
                    step("Bend the very end out a little.".into(), 2.5, total, FormTool::ChainNose),
                    trim("Trim the end and file it smooth so it slides through the ear easily.".into()),
                    step("Tap the curve lightly with a hammer to harden it. Make the second one to match.".into(), 3.0, total, FormTool::None),
                ]
            }
            PartKind::ToggleRing | PartKind::RingEye => {
                let m = self.marks();
                let what = if self.kind == PartKind::ToggleRing { "ring" } else { "eye" };
                vec![
                    step(format!("Cut {cut}."), 2.5, 0.0, FormTool::None),
                    step(
                        if self.size >= 8.0 {
                            format!(
                                "Wrap the wire once round a {} mm round former (a pen, a dowel or a ring mandrel) and cross the ends.",
                                mm(self.size)
                            )
                        } else {
                            format!(
                                "Wrap the wire once round the round-nose pliers (or a {} mm rod) and cross the ends.",
                                mm(self.size)
                            )
                        },
                        4.5,
                        m[0],
                        FormTool::RoundNose,
                    ),
                    step(
                        format!(
                            "Make a small {} mm loop with one end, just beside the {what}: it fixes the {what} to the chain.",
                            mm(SMALL_LOOP)
                        ),
                        4.0,
                        m[1],
                        FormTool::RoundNose,
                    ),
                    step(
                        format!("Wrap the other end {WRAPS} times round the neck between the {what} and the small loop."),
                        3.5,
                        m[2],
                        FormTool::ChainNose,
                    ),
                    trim("Trim the end close and press it flat.".into()),
                    step(
                        if self.kind == PartKind::ToggleRing {
                            "Tap the ring with a hammer to harden it. The bar must go through it sideways but not slip out when lying across it.".into()
                        } else {
                            "Tap the eye with a hammer to harden it.".into()
                        },
                        3.0,
                        total,
                        FormTool::None,
                    ),
                ]
            }
            PartKind::ToggleBar => {
                let m = self.marks();
                vec![
                    step(format!("Cut {cut}. A clasp needs firm wire: half hard is best."), 2.5, 0.0, FormTool::None),
                    step(
                        format!(
                            "Make a small {} mm loop in the middle of the wire with round-nose pliers.",
                            mm(SMALL_LOOP)
                        ),
                        4.5,
                        m[0],
                        FormTool::RoundNose,
                    ),
                    step(
                        "Straighten both halves into one bar, with the loop standing out from its middle.".into(),
                        3.0,
                        m[1],
                        FormTool::ChainNose,
                    ),
                    trim(format!("Trim both ends so the bar is {} mm long, and file them smooth.", mm(self.size))),
                    step(
                        "Hammer the bar flat to stiffen it. Fix it to the chain by its loop.".into(),
                        3.0,
                        total,
                        FormTool::None,
                    ),
                ]
            }
            PartKind::SpiralHook | PartKind::BeadHook => {
                let m = self.marks();
                let r = self.hook_radius();
                let mut v = vec![
                    step(format!("Cut {cut}. A clasp needs firm wire: half hard is best."), 2.5, 0.0, FormTool::None),
                    step(
                        format!("Make a {} mm loop at one end with round-nose pliers.", mm(SMALL_LOOP)),
                        3.5,
                        m[0],
                        FormTool::RoundNose,
                    ),
                ];
                let mut k = 1;
                if self.kind == PartKind::BeadHook {
                    v.push(step("Slide the bead on, up against the loop.".into(), 2.5, m[1], FormTool::None));
                    k = 2;
                }
                v.push(step(
                    format!(
                        "Bend the hook back round a {} mm rod (or the thick part of the round-nose pliers).",
                        mm(2.0 * r)
                    ),
                    4.5,
                    m[k],
                    FormTool::RoundNose,
                ));
                if self.kind == PartKind::SpiralHook {
                    v.push(step(
                        "Curl the tip into a small spiral with the very tip of the round-nose pliers, turning towards the shank."
                            .into(),
                        4.5,
                        total,
                        FormTool::RoundNose,
                    ));
                    v.push(step(
                        "Press the spiral flat with chain-nose pliers and tap the curve with a hammer to harden it.".into(),
                        3.0,
                        total,
                        FormTool::None,
                    ));
                } else {
                    v.push(step("Bend the tip out a little so the eye slides on easily.".into(), 2.5, total, FormTool::ChainNose));
                    v.push(trim("Trim the tip and file it smooth.".into()));
                    v.push(step(
                        "Tap the curve with a hammer to harden it (keep the hammer off the bead).".into(),
                        3.0,
                        total,
                        FormTool::None,
                    ));
                }
                v
            }
            PartKind::DoubleHook => {
                let m = self.marks();
                let r = self.hook_radius();
                vec![
                    step(format!("Cut {cut}."), 2.5, 0.0, FormTool::None),
                    step(
                        format!(
                            "Fold the wire in half, pinch the fold closed, and bend the doubled wire round a {} mm rod into a hook.",
                            mm(2.0 * r)
                        ),
                        6.0,
                        m[0],
                        FormTool::RoundNose,
                    ),
                    step(
                        format!("Bend one end round the round-nose pliers to make a {} mm loop.", mm(SMALL_LOOP)),
                        4.0,
                        m[1],
                        FormTool::RoundNose,
                    ),
                    step("Wrap the other end 3 times round the doubled shank, below the loop.".into(), 3.5, m[2], FormTool::ChainNose),
                    trim("Trim the end close and press it flat.".into()),
                    step("Tap the curve with a hammer to harden it.".into(), 3.0, total, FormTool::None),
                ]
            }
            PartKind::SpiralEye => {
                let m = self.marks();
                vec![
                    step(format!("Cut {cut}."), 2.5, 0.0, FormTool::None),
                    step(
                        "Make a tiny loop at one end with the tip of the round-nose pliers, then hold it flat in chain-nose pliers and coil it into a small flat spiral."
                            .into(),
                        5.5,
                        m[0],
                        FormTool::ChainNose,
                    ),
                    step(
                        format!("Bend the wire half way round a {} mm rod, for the top of the eye.", mm(self.size)),
                        3.5,
                        m[1],
                        FormTool::RoundNose,
                    ),
                    step(
                        format!("Make a small {} mm loop beside the eye: it fixes the eye to the chain.", mm(SMALL_LOOP)),
                        4.0,
                        m[2],
                        FormTool::RoundNose,
                    ),
                    step(
                        "Take the wire on round the rod to close the eye, ending against the spiral.".into(),
                        3.5,
                        m[3],
                        FormTool::RoundNose,
                    ),
                    trim("Trim the end where it meets the spiral and press it flat.".into()),
                    step("Tap the eye with a hammer to harden it.".into(), 3.0, total, FormTool::None),
                ]
            }
            PartKind::SpiralHeadPin => {
                let spiral = total - 2.5;
                let first = (spiral * 0.12).max(2.0);
                vec![
                    step(
                        format!(
                            "Cut the wire for each head pin: {:.1} in for the spiral, plus the beads and the loop at the top.",
                            self.wire_mm() / 25.4
                        ),
                        3.0,
                        0.0,
                        FormTool::None,
                    ),
                    step("Make a tiny loop at one end with the very tip of the round-nose pliers.".into(), 3.0, first, FormTool::RoundNose),
                    step(
                        format!(
                            "Hold the loop flat in chain-nose pliers and push the wire round it, a little at a time, to {} turns.",
                            mm(self.turns)
                        ),
                        6.0,
                        spiral,
                        FormTool::ChainNose,
                    ),
                    step("Bend the wire straight up from the outside of the spiral: this is the stem.".into(), 3.0, total, FormTool::ChainNose),
                    step("Thread the beads on and finish the top with a loop, as for any link.".into(), 3.0, total, FormTool::None),
                ]
            }
        }
    }
}

/// Length of a polyline.
pub fn path_len(p: &[(f64, f64)]) -> f64 {
    p.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum()
}

/// The point `s` mm along a polyline, and the direction there (unit vector).
/// Past the end, carries on straight in the last direction.
pub fn point_at(p: &[(f64, f64)], s: f64) -> ((f64, f64), (f64, f64)) {
    let mut left = s.max(0.0);
    let mut dir = (1.0, 0.0);
    for w in p.windows(2) {
        let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
        let len = dx.hypot(dy);
        if len <= 1e-12 {
            continue;
        }
        dir = (dx / len, dy / len);
        if left <= len {
            return ((w[0].0 + dir.0 * left, w[0].1 + dir.1 * left), dir);
        }
        left -= len;
    }
    let last = *p.last().unwrap_or(&(0.0, 0.0));
    ((last.0 + dir.0 * left, last.1 + dir.1 * left), dir)
}

/// The path up to `s` mm along it.
pub fn prefix(p: &[(f64, f64)], s: f64) -> Vec<(f64, f64)> {
    let mut out = vec![*p.first().unwrap_or(&(0.0, 0.0))];
    let mut left = s.max(0.0);
    for w in p.windows(2) {
        let len = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
        if left >= len {
            out.push(w[1]);
            left -= len;
        } else {
            let f = if len > 0.0 { left / len } else { 0.0 };
            out.push((w[0].0 + (w[1].0 - w[0].0) * f, w[0].1 + (w[1].1 - w[0].1) * f));
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(kind: PartKind) -> Part {
        Part::new(kind, 20, kind.default_size(), 2.5)
    }

    #[test]
    fn sizes_and_wire_are_sensible() {
        let d = gauge_mm(20);
        // Figure-8: two loops' worth of wire, about 4 loop sizes long.
        let f = part(PartKind::Figure8);
        let r = (3.0 + d) / 2.0;
        assert!((f.path_len() - 2.0 * TAU * r).abs() < 2.0 * d, "{}", f.path_len());
        assert!((f.extent() - (4.0 * r + 2.0 * d)).abs() < 0.05, "{}", f.extent());
        // S-hook: as long as asked.
        let s = part(PartKind::SHook);
        assert!((s.extent() - 16.0).abs() < 0.3, "{}", s.extent());
        assert!(s.wire_mm() / 25.4 > 1.0 && s.wire_mm() / 25.4 < 2.5);
        // Hook: about as long as asked.
        let h = part(PartKind::Hook);
        assert!((h.extent() - 20.0).abs() < 1.0, "{}", h.extent());
        // Ear wire: about 2 inches of wire, about 22 mm tall.
        let e = part(PartKind::EarWire);
        assert!(e.wire_mm() / 25.4 > 1.4 && e.wire_mm() / 25.4 < 2.6, "{}", e.wire_mm() / 25.4);
        assert!(e.extent() > 18.0 && e.extent() < 28.0, "{}", e.extent());
        // Spiral: as wide as asked; its stem leaves from the top.
        let p = part(PartKind::SpiralHeadPin);
        let path = p.path();
        let xs: Vec<f64> = path.iter().map(|q| q.0).collect();
        let w = xs.iter().cloned().fold(f64::MIN, f64::max) - xs.iter().cloned().fold(f64::MAX, f64::min) + d;
        assert!((w - 6.0).abs() < 0.8, "{w}");
        assert_eq!(*path.last().unwrap(), (0.0, 0.0));
        assert!(p.span().0.abs() < 1e-9);
    }

    #[test]
    fn the_new_clasps_are_the_right_size() {
        let d = gauge_mm(20);
        // Toggle ring and ring eye: about as wide as asked, plus the small loop.
        for (kind, size) in [(PartKind::ToggleRing, 12.0), (PartKind::RingEye, 5.0)] {
            let p = part(kind);
            // Small loop (2.5 mm + 2 wires), the wrapped neck, then the ring
            // (its wire sits on the end of the neck, so one wire less).
            let want = SMALL_LOOP + 2.0 * d + WRAPS as f64 * 1.1 * d + 0.4 + size + d;
            assert!((p.extent() - want).abs() < 0.3, "{kind:?} {} {want}", p.extent());
            assert_eq!(p.marks().len(), 3);
        }
        // Toggle bar: as long as asked, across the chain.
        let bar = part(PartKind::ToggleBar);
        let ys: Vec<f64> = bar.path().iter().map(|q| q.1).collect();
        let len = ys.iter().cloned().fold(f64::MIN, f64::max) - ys.iter().cloned().fold(f64::MAX, f64::min);
        assert!((len - 24.0).abs() < 0.01, "{len}");
        assert!((bar.extent() - (SMALL_LOOP + 2.0 * d)).abs() < 0.1, "{}", bar.extent());
        // Hooks: about as long as asked; the bead hook longer by its bead.
        for kind in [PartKind::SpiralHook, PartKind::DoubleHook] {
            assert!((part(kind).extent() - 20.0).abs() < 1.5, "{kind:?} {}", part(kind).extent());
        }
        let bh = part(PartKind::BeadHook).with_bead(8.0);
        assert!((bh.extent() - 29.0).abs() < 1.5, "{}", bh.extent());
        let ((bx, by), s) = bh.bead_at().unwrap();
        assert!(by.abs() < 1e-9 && bx > 0.3 * 20.0, "{bx}");
        assert!(s > 0.0 && s < bh.path_len());
        // Double hook: about twice the wire of a plain hook.
        let ratio = part(PartKind::DoubleHook).path_len() / part(PartKind::Hook).path_len();
        assert!(ratio > 1.6 && ratio < 2.4, "{ratio}");
        // Spiral eye: wider than its eye by the spiral.
        let se = part(PartKind::SpiralEye);
        assert!(se.extent() > 5.0 + 2.0 * 1.5 + SMALL_LOOP, "{}", se.extent());
        assert!(PartKind::ALL.iter().filter(|k| k.is_hook()).count() == 4);
    }

    #[test]
    fn steps_cover_the_whole_path() {
        for kind in PartKind::ALL {
            let p = part(kind);
            let steps = p.steps();
            assert!(steps.len() >= 4, "{kind:?}");
            let total = p.path_len();
            assert!((steps.last().unwrap().until - total).abs() < 1e-9, "{kind:?}");
            // Never goes backwards.
            assert!(steps.windows(2).all(|w| w[1].until >= w[0].until - 1e-9), "{kind:?}");
            assert!(steps.iter().all(|s| s.secs > 0.0 && !s.caption.is_empty()));
        }
    }

    #[test]
    fn walking_along_a_path() {
        let p = [(0.0, 0.0), (3.0, 0.0), (3.0, 4.0)];
        assert_eq!(path_len(&p), 7.0);
        assert_eq!(point_at(&p, 1.0), ((1.0, 0.0), (1.0, 0.0)));
        assert_eq!(point_at(&p, 5.0), ((3.0, 2.0), (0.0, 1.0)));
        assert_eq!(point_at(&p, 9.0), ((3.0, 6.0), (0.0, 1.0)));
        assert_eq!(prefix(&p, 5.0), vec![(0.0, 0.0), (3.0, 0.0), (3.0, 2.0)]);
        assert_eq!(prefix(&p, 0.0), vec![(0.0, 0.0), (0.0, 0.0)]);
    }
}
