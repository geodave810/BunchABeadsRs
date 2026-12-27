//! Stone Wraps: a cabochon held in a wire frame (the classic frame wrap), a
//! cage or a freeform wrap; or a drilled stone hung on a wrapped loop (see
//! briolette.rs).
//!
//! Several square frame wires are bound together at a few points with thin
//! half-round wire, bent round the edge of the stone, and their ends gathered
//! and bound above it. The two middle ends make the bail; the others curl into
//! spirals beside it. Prongs (short loops of frame wire lifted over the front
//! and back) hold the stone in.
//!
//! Everything is worked out from one geometry, in millimetres (y down, the
//! stone's centre at 0, 0): the drawing, the wire to cut, the steps and the
//! Show Me How animation. Drawings come out in 300-dpi pixels like the rest.

use crate::beadmaker::{self, BeadSpec, PRESETS};
use crate::catalog::PX_PER_MM;
use crate::render::{Fit, Rgba};
use crate::rng::Rng;
use crate::wire::{gauge_mm, Metal, WireReport, WireStroke};
use crate::wire_anim::{frames_bounds, wire as shaded_wire, AnimBead, AnimFrame};
use crate::wire_parts::{path_len, point_at, prefix};
use std::f64::consts::{PI, TAU};

#[path = "briolette.rs"]
mod briolette;
#[path = "tree.rs"]
mod tree;
#[path = "donut.rs"]
mod donut;
use donut::DonutProgress;
use tree::BTreeProgress;
#[path = "stone3d.rs"]
mod stone3d;
use briolette::BrioProgress;
pub(crate) use stone3d::{coil3, norm3, Body};
pub use stone3d::{render3d, seg_edge, Item3d, Scene3d, StoneMesh, Tube, View3d};

/// How the stone is held.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WrapStyle {
    /// Square wires bound side by side round the stone's edge.
    #[default]
    Frame,
    /// Wires crossed into a star under the stone, their ribs brought up over
    /// the front and back, with belts round the middle.
    Cage,
    /// Wires laid across the back and wrapped round the stone in loose,
    /// curving crossings, a different pattern each time.
    Freeform,
    /// A stone drilled side to side across its top, hung on a wrapped loop.
    Briolette,
    /// A stone drilled front to back near its top, hung on a wrapped loop.
    Drop,
    /// The tree of life: a wire tree in a ring, with bead chips for leaves.
    Tree,
    /// A donut (pi stone): one wire through the hole, its ends meeting above
    /// the top in a wrapped loop.
    DonutBail,
    /// A donut with 3 to 7 wires round it like spokes, gathered into the loop.
    DonutSpokes,
    /// A donut's simple bail, its tail going on into a spiral on the front.
    DonutSpiral,
    /// A donut with a bead in the middle of its hole, on a wire across it
    /// whose ends wrap round the donut at the sides and meet above it.
    DonutHoleBead,
}

impl WrapStyle {
    pub const ALL: [WrapStyle; 10] = [
        WrapStyle::Frame,
        WrapStyle::Cage,
        WrapStyle::Freeform,
        WrapStyle::Briolette,
        WrapStyle::Drop,
        WrapStyle::Tree,
        WrapStyle::DonutBail,
        WrapStyle::DonutSpokes,
        WrapStyle::DonutSpiral,
        WrapStyle::DonutHoleBead,
    ];
    pub fn label(self) -> &'static str {
        match self {
            WrapStyle::Frame => "Frame wrap",
            WrapStyle::Cage => "Cage",
            WrapStyle::Freeform => "Freeform wrap",
            WrapStyle::Briolette => "Briolette (drilled side to side)",
            WrapStyle::Drop => "Top-drilled drop (front to back)",
            WrapStyle::Tree => "Tree of life",
            WrapStyle::DonutBail => "Donut: simple bail",
            WrapStyle::DonutSpokes => "Donut: wrapped spokes",
            WrapStyle::DonutSpiral => "Donut: spiral front",
            WrapStyle::DonutHoleBead => "Donut: bead in the hole",
        }
    }
    fn key(self) -> &'static str {
        match self {
            WrapStyle::Frame => "frame",
            WrapStyle::Cage => "cage",
            WrapStyle::Freeform => "freeform",
            WrapStyle::Briolette => "briolette",
            WrapStyle::Drop => "drop",
            WrapStyle::Tree => "tree",
            WrapStyle::DonutBail => "donut",
            WrapStyle::DonutSpokes => "donut-spokes",
            WrapStyle::DonutSpiral => "donut-spiral",
            WrapStyle::DonutHoleBead => "donut-hole-bead",
        }
    }
    /// A drilled stone on a wrapped loop (no cabochon).
    pub fn drilled(self) -> bool {
        matches!(self, WrapStyle::Briolette | WrapStyle::Drop)
    }
    /// A donut (pi stone), held by wire through its hole.
    pub fn donut(self) -> bool {
        matches!(
            self,
            WrapStyle::DonutBail | WrapStyle::DonutSpokes | WrapStyle::DonutSpiral | WrapStyle::DonutHoleBead
        )
    }
    /// No stone at all (the tree of life).
    pub fn stoneless(self) -> bool {
        self == WrapStyle::Tree
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StoneShape {
    #[default]
    Oval,
    Teardrop,
    TeardropDown,
    Rectangle,
    Marquise,
    Arrowhead,
    Pebble,
}

impl StoneShape {
    pub const ALL: [StoneShape; 7] = [
        StoneShape::Oval,
        StoneShape::Teardrop,
        StoneShape::TeardropDown,
        StoneShape::Rectangle,
        StoneShape::Marquise,
        StoneShape::Arrowhead,
        StoneShape::Pebble,
    ];
    pub fn label(self) -> &'static str {
        match self {
            StoneShape::Oval => "Oval or round",
            StoneShape::Teardrop => "Teardrop, point up",
            StoneShape::TeardropDown => "Teardrop, point down",
            StoneShape::Rectangle => "Rectangle",
            StoneShape::Marquise => "Marquise (pointed oval)",
            StoneShape::Arrowhead => "Arrowhead (point down)",
            StoneShape::Pebble => "Pebble (tumbled stone)",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            StoneShape::Oval => "oval",
            StoneShape::Teardrop => "teardrop",
            StoneShape::TeardropDown => "teardrop-down",
            StoneShape::Rectangle => "rectangle",
            StoneShape::Marquise => "marquise",
            StoneShape::Arrowhead => "arrowhead",
            StoneShape::Pebble => "pebble",
        }
    }
}

/// A cabochon in a frame wrap.
#[derive(Clone, Debug, PartialEq)]
pub struct StoneWrap {
    /// Frame wrap or cage.
    pub style: WrapStyle,
    pub shape: StoneShape,
    /// Stone size, mm: across, top to bottom, and how high the dome is.
    pub width_mm: f64,
    pub height_mm: f64,
    pub thick_mm: f64,
    /// The stone's look: a Bead Maker colour (index into PRESETS) and pattern.
    pub look: usize,
    pub seed: u64,
    /// Frame wires (2-4), their gauge (square wire), and the binding wire's gauge (half-round).
    pub frame_wires: u32,
    pub frame_gauge: u32,
    pub bind_gauge: u32,
    /// Bindings round the stone (3, 5 or 7) and the turns in each.
    pub bindings: u32,
    pub wraps: u32,
    /// Prongs on each side, holding the stone.
    pub prongs: u32,
    /// Bail inside size, mm.
    pub bail_mm: f64,
    /// Split bail: the two bail wires go up apart, one each side of the
    /// necklace's centre bead (`bail_bead_mm` across); otherwise side by side.
    pub bail_split: bool,
    pub bail_bead_mm: f64,
    /// Cage: belts of thin wire round the middle (0-2), looped round each rib.
    pub belts: u32,
    /// Freeform: back crossings per wire (1-3), a spiral on the front, and the
    /// pattern of the wrap (changed by "New wrap pattern").
    pub loops: u32,
    pub front_spiral: bool,
    pub wrap_seed: u64,
    /// Drilled stones: how far below the top the hole is, mm; a wrapped cap
    /// down over the top; the wire's gauge (round); facets on the stone.
    pub drill_mm: f64,
    pub cap: bool,
    pub drop_gauge: u32,
    pub faceted: bool,
    /// Tree of life: the ring's wire, the tree's thin wire, how many thin
    /// wires (each makes two branch ends), and chips on each end (0-3).
    /// The ring's size is `width_mm`, the leaves' colour `look`.
    pub ring_gauge: u32,
    pub tree_gauge: u32,
    pub tree_wires: u32,
    pub leaves: u32,
    /// Donuts: the hole across, mm (the outside is `width_mm`), and how many
    /// spokes (wrapped spokes).
    pub hole_mm: f64,
    pub spokes: u32,
    /// Donut beads: on the long end above the donut (0-3), one on each
    /// spoke's front (wrapped spokes), and their Bead Maker colour (index
    /// into PRESETS) and size, mm. (The bead in the hole is the same bead.)
    pub bail_beads: u32,
    pub spoke_beads: bool,
    pub bead_look: usize,
    pub bead_mm: f64,
}

impl Default for StoneWrap {
    fn default() -> Self {
        StoneWrap {
            style: WrapStyle::Frame,
            shape: StoneShape::Oval,
            width_mm: 22.0,
            height_mm: 30.0,
            thick_mm: 6.0,
            look: PRESETS.iter().position(|p| p.name == "Turquoise").unwrap_or(0),
            seed: 1,
            frame_wires: 3,
            frame_gauge: 21,
            bind_gauge: 24,
            bindings: 5,
            wraps: 4,
            prongs: 2,
            bail_mm: 4.0,
            bail_split: true,
            bail_bead_mm: 8.0,
            belts: 1,
            loops: 2,
            front_spiral: true,
            wrap_seed: 1,
            drill_mm: 2.5,
            cap: false,
            drop_gauge: 24,
            faceted: true,
            ring_gauge: 18,
            tree_gauge: 26,
            tree_wires: 8,
            leaves: 1,
            hole_mm: 10.0,
            spokes: 5,
            bail_beads: 0,
            spoke_beads: false,
            bead_look: PRESETS.iter().position(|p| p.name == "Carnelian").unwrap_or(0),
            bead_mm: 6.0,
        }
    }
}

/// Where the bindings sit, as a fraction of the way round from the bottom
/// (each also on the other side).
fn binding_fractions(n: u32) -> &'static [f64] {
    match n {
        0..=3 => &[0.3],
        4 | 5 => &[0.17, 0.33],
        _ => &[0.12, 0.24, 0.36],
    }
}

/// One end of a frame wire, above the stone.
#[derive(Clone, Debug)]
struct End {
    /// Its path from where it leaves the frame at the top.
    path: Vec<(f64, f64)>,
    /// How far along `path` it is still part of the bundle (straight up).
    bundle: f64,
    bail: bool,
    /// A bail end: the wire that goes over the top and down behind (hidden
    /// from the front), and the part of it that runs straight down the back.
    back: f64,
    back_down: f64,
}

/// A front spiral: its path, out to where its tail meets a wire, and that wire's direction there.
type Deco = (Vec<(f64, f64)>, (f64, f64), (f64, f64));

/// The finished wrap's geometry.
#[derive(Clone, Debug)]
struct Geo {
    /// Each frame wire round the stone, innermost first, from the top round
    /// the left side and back to the top.
    wires: Vec<Vec<(f64, f64)>>,
    /// The middle of the frame (bindings sit on it).
    mid: Vec<(f64, f64)>,
    /// Two ends per wire: (wire, its start end?, the end).
    ends: Vec<(usize, bool, End)>,
    bind_s: Vec<f64>,
    prong_s: Vec<f64>,
    /// The bundle above the stone: bottom, top of its binding, and its half-width.
    bundle: (f64, f64, f64),
    /// Cage: the part of each wire (from, to, along it) that runs up the
    /// back of the stone, hidden from the front.
    hidden: Vec<Vec<(f64, f64)>>,
    /// Freeform: wire each one takes over the dome and round the edges beyond
    /// its drawn length, and where along it the wrapping starts (the middle of
    /// its first back crossing).
    extra: Vec<f64>,
    grow_from: Vec<f64>,
    /// Freeform: the front spiral (its path, out to where its tail meets a
    /// wire), and that wire's direction there.
    deco: Option<Deco>,
    /// Cage: the angle of each wire in the flat star the cage starts as.
    star: Option<Vec<f64>>,
    /// Cage: each belt's height, its half-width, and where it crosses each rib seen from the front.
    belts: Vec<(f64, f64, Vec<f64>)>,
}

impl StoneWrap {
    fn df(&self) -> f64 {
        gauge_mm(self.frame_gauge)
    }
    fn db(&self) -> f64 {
        gauge_mm(self.bind_gauge)
    }
    fn n(&self) -> usize {
        match self.style {
            WrapStyle::Freeform => self.frame_wires.clamp(1, 3) as usize,
            _ => self.frame_wires.clamp(2, 4) as usize,
        }
    }
    /// Distance between frame wire centres in the drawing.
    fn sp(&self) -> f64 {
        self.df() * 1.05
    }
    /// From the stone's edge to the innermost wire's centre.
    fn gap(&self) -> f64 {
        0.15 + self.df() / 2.0
    }

    /// The stone's outline: `n` points evenly round it, starting at the top
    /// centre and going down the left side.
    pub fn outline(&self, n: usize) -> Vec<(f64, f64)> {
        let (w, h) = (self.width_mm.clamp(8.0, 80.0), self.height_mm.clamp(8.0, 80.0));
        let m = 1440;
        let raw: Vec<(f64, f64)> = match self.shape {
            StoneShape::Rectangle => rect_path(-w / 2.0, -h / 2.0, w / 2.0, h / 2.0, 0.18 * w.min(h)),
            // Wide at the top with sloping shoulders, then straight sides to the point.
            StoneShape::Arrowhead => vec![
                (0.0, -h / 2.0),
                (-0.36 * w, -h / 2.0 + 0.04 * h),
                (-0.5 * w, -h / 2.0 + 0.22 * h),
                (0.0, h / 2.0),
                (0.5 * w, -h / 2.0 + 0.22 * h),
                (0.36 * w, -h / 2.0 + 0.04 * h),
                (0.0, -h / 2.0),
            ],
            // A lumpy oval, the same both sides, that changes with the stone's pattern.
            StoneShape::Pebble => {
                let mut rng = Rng::new(self.seed.wrapping_mul(0x2545_F491_4F6C_DD1D) ^ 0x5EB1);
                let k2 = 0.05 * rand01(&mut rng);
                let k3 = 0.08 * rand01(&mut rng) - 0.04;
                let k4 = 0.04 * rand01(&mut rng) - 0.02;
                let mut pts: Vec<(f64, f64)> = (0..m)
                    .map(|k| {
                        let a = TAU * k as f64 / m as f64;
                        let r = 1.0 + k2 * (2.0 * a).cos() + k3 * (3.0 * a).cos() + k4 * (4.0 * a).cos();
                        (-a.sin() * r, -a.cos() * r)
                    })
                    .collect();
                let (x0, y0, x1, y1) = pts.iter().fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |b, q| {
                    (b.0.min(q.0), b.1.min(q.1), b.2.max(q.0), b.3.max(q.1))
                });
                for q in &mut pts {
                    q.0 = q.0 / (x1 - x0) * w;
                    q.1 = ((q.1 - y0) / (y1 - y0) - 0.5) * h;
                }
                pts.push(pts[0]);
                pts
            }
            _ => {
                let mut pts: Vec<(f64, f64)> = (0..m)
                    .map(|k| {
                        let a = TAU * k as f64 / m as f64;
                        let x = match self.shape {
                            StoneShape::Teardrop => -a.sin() * (a / 2.0).sin().abs(),
                            StoneShape::TeardropDown => -a.sin() * (a / 2.0).cos().abs(),
                            StoneShape::Marquise => -a.sin() * a.sin().abs(),
                            _ => -a.sin(),
                        };
                        (x, -h / 2.0 * a.cos())
                    })
                    .collect();
                let widest = pts.iter().map(|p| p.0.abs()).fold(0.0, f64::max).max(1e-9);
                for p in &mut pts {
                    p.0 *= w / 2.0 / widest;
                }
                pts.push(pts[0]);
                pts
            }
        };
        resample_closed(&raw, n)
    }

    /// The stone as a picture (domed, in its Bead Maker look), w x h mm at 300 dpi.
    pub fn stone_picture(&self) -> Rgba {
        if self.is_donut() {
            return self.donut_picture();
        }
        let preset = PRESETS.get(self.look).unwrap_or(&PRESETS[0]);
        let spec = BeadSpec {
            material: preset.material,
            colour: preset.colour,
            colour2: preset.colour2,
            width_mm: self.width_mm.clamp(8.0, 80.0),
            height_mm: self.height_mm.clamp(8.0, 80.0),
            seed: self.seed,
            ..BeadSpec::default()
        };
        let dome = (self.thick_mm / self.width_mm.min(self.height_mm)).clamp(0.12, 0.6);
        if self.is_drilled() && self.faceted {
            beadmaker::render_faceted(&spec, &self.outline(160), dome.max(0.25))
        } else {
            beadmaker::render_cabochon(&spec, &self.outline(160), dome)
        }
    }

    /// Where the stone picture goes, px (x0, y0, x1, y1).
    pub fn stone_rect(&self) -> (f64, f64, f64, f64) {
        let (w, h) = if self.is_donut() {
            let w = self.width_mm.clamp(15.0, 80.0);
            (w, w)
        } else {
            (self.width_mm.clamp(8.0, 80.0), self.height_mm.clamp(8.0, 80.0))
        };
        (
            -w / 2.0 * PX_PER_MM,
            -h / 2.0 * PX_PER_MM,
            w / 2.0 * PX_PER_MM,
            h / 2.0 * PX_PER_MM,
        )
    }

    /// The look's name (a Bead Maker colour).
    pub fn look_name(&self) -> &'static str {
        PRESETS.get(self.look).map_or("", |p| p.name)
    }

    fn geo(&self) -> Geo {
        let (n, df, db, sp, g) = (self.n(), self.df(), self.db(), self.sp(), self.gap());
        let base = self.outline(360);
        let close = |mut p: Vec<(f64, f64)>| {
            p.push(p[0]);
            p
        };
        let cage = self.style == WrapStyle::Cage;
        // Cage: the left side of the stone, top to bottom, just outside it.
        let ribs_at = |c: f64| -> Vec<(f64, f64)> {
            let o = offset_closed(&base, g);
            let m = o.len() / 2;
            let left: Vec<(f64, f64)> = o[..=m].to_vec();
            // Down the front at this rib's place, then up the back at the opposite one.
            let mut p: Vec<(f64, f64)> = left.iter().map(|&(x, y)| (x * c, y)).collect();
            p.extend(left.iter().rev().skip(1).map(|&(x, y)| (-x * c, y)));
            p
        };
        let (wires, mid, hidden, star) = if cage {
            let mut wires = Vec::new();
            let mut hidden = Vec::new();
            for i in 0..n {
                let c = (PI * i as f64 / n as f64).cos();
                let w = ribs_at(c);
                let half_len = path_len(&w) / 2.0;
                hidden.push(if i > 0 { vec![(half_len, path_len(&w))] } else { vec![] });
                wires.push(w);
            }
            let mid = wires[0].clone();
            let star = (0..n).map(|i| PI * i as f64 / n as f64).collect();
            (wires, mid, hidden, Some(star))
        } else {
            let wires: Vec<Vec<(f64, f64)>> = (0..n).map(|i| close(offset_closed(&base, g + i as f64 * sp))).collect();
            let mid = close(offset_closed(&base, g + (n as f64 - 1.0) / 2.0 * sp));
            (wires, mid, vec![vec![]; n], None)
        };
        let freeform = self.style == WrapStyle::Freeform;
        let (wires, mid, hidden, star, extra, grow_from) = if freeform {
            let (w, h, e, gf) = self.freeform_wires(&base);
            let mid = w[0].clone();
            (w, mid, h, None, e, gf)
        } else {
            (wires, mid, hidden, star, vec![0.0; n], vec![0.0; n])
        };
        let pf = path_len(&mid);

        // The bundle of ends above the stone, and its binding.
        let y0 = wires[n - 1][0].1 - df / 2.0 - 0.2;
        let y1 = y0 - (self.wraps.max(1) as f64 * db * 1.1 + 0.6);
        let xs: Vec<f64> = (0..2 * n)
            .map(|j| (j as f64 - (2 * n) as f64 / 2.0 + 0.5) * sp * 0.95)
            .collect();
        let half = xs[2 * n - 1] + df / 2.0;
        let rb = (self.bail_mm.clamp(2.0, 12.0) + df) / 2.0;
        let (bead_r, cord_y) = self.bail_cord(y1);
        let mut ends = Vec::new();
        for (i, wire) in wires.iter().enumerate() {
            for start in [true, false] {
                // The start end of each wire goes to the left half of the bundle,
                // the other end to the right; inner wires nearest the middle.
                let (j, side) = if start { (n - 1 - i, -1.0) } else { (n + i, 1.0) };
                let x = xs[j];
                let from = wire[0];
                let mut p = vec![from, (x, y0), (x, y1)];
                let bundle = path_len(&p);
                let bail = i == 0;
                let (mut back, mut back_down) = (0.0, 0.0);
                if bail {
                    // A folded bail: the two middle ends go up side by side,
                    // over a rod held across the back, and down behind, so the
                    // necklace goes through from side to side. From the front
                    // only the strip going up shows.
                    let top = cord_y - rb;
                    let mut ux = x;
                    if bead_r > 0.0 {
                        // Split: each wire out to its side of the centre bead.
                        ux = side * (bead_r + df / 2.0 + 0.4);
                        p.push((x, y1 - 0.8));
                        p.push((ux, y1 - 0.8 - (ux - x).abs() * 0.9));
                    }
                    p.push((ux, top));
                    // Down the back, behind the way it came up, to the bundle.
                    back_down = path_len(&p[1..]);
                    let wrap = 2.0 * (4.0 * half + PI * df);
                    back = PI * rb + back_down + wrap;
                } else {
                    // Out to the side and curled into a small flat spiral.
                    let k = (i - 1) as f64;
                    let ro = (2.0 - 0.15 * k).max(1.2);
                    let cx = side * (bead_r + df * 1.9 + 1.6 + ro + k * 3.9 + if bead_r > 0.0 { 0.6 } else { 0.0 });
                    let cy = y1 - 1.6 + k * 1.4;
                    p.push((x, y1 - 0.8));
                    let a0 = if side < 0.0 { 0.0 } else { PI };
                    let turn = -side * TAU * 1.6;
                    let steps = 90;
                    for q in 0..=steps {
                        let t = q as f64 / steps as f64;
                        let a = a0 - turn * t;
                        let r = ro * (1.0 - 0.7 * t);
                        p.push((cx + r * a.cos(), cy + r * a.sin()));
                    }
                }
                ends.push((
                    i,
                    start,
                    End {
                        path: p,
                        bundle,
                        bail,
                        back,
                        back_down,
                    },
                ));
            }
        }

        // Bindings round the stone: bottom, then pairs going up the sides.
        // A cage has one, where the wires cross under the stone.
        let mut bind_s = vec![pf / 2.0];
        let fractions: &[f64] = if cage || freeform {
            &[]
        } else {
            binding_fractions(self.bindings)
        };
        if freeform {
            bind_s.clear();
        }
        for f in fractions {
            bind_s.push(pf / 2.0 - f * pf);
            bind_s.push(pf / 2.0 + f * pf);
        }
        // Prongs: in the gaps between the bindings up each side.
        let mut left: Vec<f64> = bind_s.iter().copied().filter(|&s| s < pf / 2.0).collect();
        left.push(0.1 * pf);
        left.push(pf / 2.0);
        left.sort_by(f64::total_cmp);
        let gaps: Vec<f64> = left.windows(2).map(|w| (w[0] + w[1]) / 2.0).collect();
        let want = if cage || freeform {
            0
        } else {
            (self.prongs as usize).min(gaps.len())
        };
        let mut prong_s = Vec::new();
        for k in 0..want {
            let idx = ((k as f64 + 0.5) * gaps.len() as f64 / want as f64 - 0.5).round() as usize;
            let s = gaps[idx.min(gaps.len() - 1)];
            prong_s.push(s);
            prong_s.push(pf - s);
        }
        let belts = if cage { self.belt_lines(&base, n) } else { Vec::new() };
        let deco = if freeform && self.front_spiral {
            self.front_spiral_path(&wires[0], &hidden[0])
        } else {
            None
        };
        Geo {
            wires,
            mid,
            ends,
            bind_s,
            prong_s,
            bundle: (y0, y1, half),
            hidden,
            star,
            belts,
            extra,
            grow_from,
            deco,
        }
    }

    /// Freeform wires: each from the top, round the stone in crossings that
    /// take turns over the front and the back (starting and ending over the
    /// front, so the top of the stone is held too), and back to the top. Returns the paths, their back parts, the extra
    /// wire each needs, and where each starts being wrapped.
    #[allow(clippy::type_complexity)]
    fn freeform_wires(&self, base: &[(f64, f64)]) -> (Vec<Vec<(f64, f64)>>, Vec<Vec<(f64, f64)>>, Vec<f64>, Vec<f64>) {
        let n = self.n();
        let mut o = offset_closed(base, self.gap());
        o.push(o[0]);
        let per = path_len(&o);
        let at = |f: f64| point_at(&o, f.rem_euclid(1.0) * per).0;
        let circ = |a: f64, b: f64| {
            let d = (a - b).rem_euclid(1.0);
            d.min(1.0 - d)
        };
        let l = self.loops.clamp(1, 3) as usize;
        // From the top down one face and back up the other: crossings take turns
        // over the front and the back, half of them each.
        let segs = 2 * l;
        let (mut wires, mut hidden, mut extra, mut grow) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for i in 0..n {
            let mut rng = Rng::new(self.wrap_seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ ((i as u64 + 1) * 0x2545_F491));
            // Where each crossing meets the edge, as a fraction of the way round from the top.
            let mut fs = vec![0.0];
            let half_h = self.height_mm.clamp(8.0, 80.0) / 2.0;
            let half_w = self.width_mm.clamp(8.0, 80.0) / 2.0;
            for _ in 1..segs {
                // Of a few random places across the stone from the last one,
                // the one furthest from every place used so far, so the wire
                // spreads all the way round and holds the stone. Crossings over
                // the back (odd ones) go from the top half to the bottom half,
                // corner to corner, so the back is held at the top as well as
                // the bottom.
                let j = fs.len();
                let prev = *fs.last().unwrap_or(&0.0);
                let yp = at(prev).1;
                let mut best = (f64::MIN, 0.5);
                for _ in 0..60 {
                    let f = 0.1 + 0.8 * rand01(&mut rng);
                    let y = at(f).1;
                    let spread = fs.iter().map(|&u| circ(u, f)).fold(f64::MAX, f64::min);
                    let across = circ(f, prev);
                    let ends_back = (j - 1) % 2 == 1;
                    let starts_back = j % 2 == 1;
                    // Ending a back crossing: in the other half from where it began.
                    let other_half = if yp > 0.0 { y < -0.2 * half_h } else { y > 0.2 * half_h };
                    let diagonal = match (ends_back, other_half) {
                        (false, _) => 0.0,
                        (true, true) => 0.35,
                        (true, false) => -0.8,
                    };
                    let decided = if starts_back && y.abs() > 0.35 * half_h {
                        0.15
                    } else {
                        0.0
                    };
                    // The first crossing comes down from the top across the front,
                    // diagonally to a side below the middle (not to the tip), the
                    // wires taking turns left and right; the last crossing goes back
                    // up to the top over the back from a side too, so the top is
                    // held corner to corner front and back.
                    let x = at(f).0;
                    let at_side = x.abs() > 0.3 * half_w;
                    let first = if j == 1 {
                        let low = if y > 0.1 * half_h && y < 0.75 * half_h {
                            0.0
                        } else {
                            -0.8
                        };
                        let side = if at_side && (i % 2 == 0) == (x < 0.0) { 0.3 } else { 0.0 };
                        low + side
                    } else if j == segs - 1 {
                        if at_side {
                            0.3
                        } else {
                            -0.3
                        }
                    } else {
                        0.0
                    };
                    let score = spread
                        + diagonal
                        + decided
                        + first
                        + if across >= 0.28 { 0.0 } else { -1.0 }
                        + 0.05 * rand01(&mut rng);
                    if score > best.0 {
                        best = (score, f);
                    }
                }
                fs.push(best.1);
            }
            fs.push(0.0);
            let mut p = vec![at(0.0)];
            let mut back_parts = Vec::new();
            let mut front_len = 0.0;
            let mut middle = 0.0;
            for k in 0..segs {
                let (a, b) = (at(fs[k]), at(fs[k + 1]));
                let start = path_len(&p);
                if k == l {
                    middle = start;
                }
                if k % 2 == 1 {
                    // Across the back: straight, hidden behind the stone.
                    p.push(((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0));
                    p.push(b);
                    back_parts.push((start, path_len(&p)));
                } else {
                    // Across the front: a gentle curve, pulled towards the middle.
                    let d = (b.0 - a.0, b.1 - a.1);
                    let len = d.0.hypot(d.1).max(1e-9);
                    let sway = (2.0 * rand01(&mut rng) - 1.0) * 0.25 * len;
                    let c = (
                        (a.0 + b.0) / 2.0 * 0.7 - d.1 / len * sway,
                        (a.1 + b.1) / 2.0 * 0.7 + d.0 / len * sway,
                    );
                    for q in 1..=32 {
                        let t = q as f64 / 32.0;
                        let u = 1.0 - t;
                        p.push((
                            u * u * a.0 + 2.0 * u * t * c.0 + t * t * b.0,
                            u * u * a.1 + 2.0 * u * t * c.1 + t * t * b.1,
                        ));
                    }
                    front_len += path_len(&p) - start;
                }
            }
            // Wrapping starts from the middle of the wire, against the edge: one
            // half goes up over the front, the other over the back.
            grow.push(middle);
            // Over the dome the front crossings are a little longer than drawn,
            // and every crossing goes round the stone's edge.
            extra.push(front_len * 0.08 + segs as f64 * self.thick_mm.clamp(1.0, 20.0) * 0.9);
            wires.push(p);
            hidden.push(back_parts);
        }
        (wires, hidden, extra, grow)
    }

    /// Freeform: a flat spiral on the front of the stone, its tail running to
    /// the nearest front crossing of the first wire.
    fn front_spiral_path(&self, wire: &[(f64, f64)], hidden: &[(f64, f64)]) -> Option<Deco> {
        let mut rng = Rng::new(self.wrap_seed.wrapping_mul(0xD6E8_FEB8_6659_FD93) ^ 0x51A1);
        let (w, h) = (self.width_mm.clamp(8.0, 80.0), self.height_mm.clamp(8.0, 80.0));
        let rs = 0.13 * w.min(h);
        let c = (
            (2.0 * rand01(&mut rng) - 1.0) * 0.18 * w,
            (2.0 * rand01(&mut rng) - 1.0) * 0.18 * h - 0.05 * h,
        );
        let a0 = TAU * rand01(&mut rng);
        let mut p: Vec<(f64, f64)> = (0..=90)
            .map(|q| {
                let t = q as f64 / 90.0;
                let r = rs * (0.12 + 0.88 * t);
                let a = a0 + t * 2.5 * TAU;
                (c.0 + r * a.cos(), c.1 + r * a.sin())
            })
            .collect();
        let end = *p.last()?;
        // The nearest point on a front crossing.
        let mut s = 0.0;
        #[allow(clippy::type_complexity)]
        let mut best: Option<(f64, (f64, f64), (f64, f64))> = None; // distance, point, direction
        for k in 1..wire.len() {
            let (a, b) = (wire[k - 1], wire[k]);
            let seg = (b.0 - a.0).hypot(b.1 - a.1);
            let mid = s + seg / 2.0;
            s += seg;
            if hidden.iter().any(|&(h0, h1)| mid >= h0 && mid <= h1) || seg < 1e-9 {
                continue;
            }
            let d = (b.0 - end.0).hypot(b.1 - end.1);
            if !matches!(best, Some(x) if d >= x.0) {
                best = Some((d, b, ((b.0 - a.0) / seg, (b.1 - a.1) / seg)));
            }
        }
        let (_, anchor, t) = best?;
        p.push(anchor);
        Some((p, anchor, t))
    }

    /// Cage belts: each one's height, half-width and where it crosses each rib
    /// seen from the front (the edges and the front ribs).
    fn belt_lines(&self, base: &[(f64, f64)], n: usize) -> Vec<(f64, f64, Vec<f64>)> {
        let o = offset_closed(base, self.gap());
        let m = o.len() / 2;
        let left = &o[..=m];
        let (top, bottom) = (left[0].1, left[m].1);
        // Half-width of the stone at height y.
        let width_at = |y: f64| -> f64 {
            left.windows(2)
                .find(|w| (w[0].1 <= y && y <= w[1].1) || (w[1].1 <= y && y <= w[0].1))
                .map_or(0.0, |w| {
                    let t = if (w[1].1 - w[0].1).abs() < 1e-9 {
                        0.0
                    } else {
                        (y - w[0].1) / (w[1].1 - w[0].1)
                    };
                    -(w[0].0 + (w[1].0 - w[0].0) * t)
                })
        };
        let widest = left
            .iter()
            .fold((0.0, 0.0), |b, p| if -p.0 > b.0 { (-p.0, p.1) } else { b })
            .1;
        let h = bottom - top;
        let ys: Vec<f64> = match self.belts {
            0 => vec![],
            1 => vec![widest],
            _ => vec![
                (widest - 0.2 * h).max(top + 0.2 * h),
                (widest + 0.2 * h).min(bottom - 0.2 * h),
            ],
        };
        ys.into_iter()
            .map(|y| {
                let wl = width_at(y);
                let mut xs = vec![-wl, wl];
                for i in 1..n {
                    xs.push(-wl * (PI * i as f64 / n as f64).cos());
                }
                (y, wl, xs)
            })
            .collect()
    }

    /// Wire for one belt, mm: once round the stone's middle, a loop round each rib, and some to hold.
    fn belt_mm(&self) -> f64 {
        let geo = self.geo();
        let (a, b) = (
            geo.belts.iter().map(|x| x.1).fold(0.0, f64::max),
            self.thick_mm.clamp(1.0, 20.0) / 2.0 + self.gap(),
        );
        let round = PI * (3.0 * (a + b) - ((3.0 * a + b) * (a + 3.0 * b)).sqrt());
        round + 2.0 * self.n() as f64 * 2.0 * PI * (self.df() + self.db()) + 40.0
    }

    /// The finished piece, as a drawing.
    pub fn drawing(&self, metal: Metal) -> AnimFrame {
        if self.is_tree() {
            return self.tree_draw(&BTreeProgress::done(), metal);
        }
        if self.is_drilled() {
            return self.brio_draw(&BrioProgress::done(), metal);
        }
        if self.is_donut() {
            return self.donut_draw(&DonutProgress::done(), metal);
        }
        self.draw(&Progress::done(self), metal)
    }

    fn draw(&self, st: &Progress, metal: Metal) -> AnimFrame {
        let geo = self.geo();
        let (n, df, db, sp) = (self.n(), self.df(), self.db(), self.sp());
        let rgb = metal.rgb();
        let mut f = AnimFrame::default();
        let morph = st.morph;

        // Each loop of frame wire, from straight (lying across the bottom of
        // the stone, where the bending starts) to round the stone.
        let yb = point_at(&geo.mid, path_len(&geo.mid) / 2.0).0 .1;

        let shape = |path: &[(f64, f64)], i: f64| -> Vec<(f64, f64)> {
            let total = path_len(path);
            let mut s = 0.0;
            let mut out = Vec::with_capacity(path.len());
            for (k, &p) in path.iter().enumerate() {
                if k > 0 {
                    s += (p.0 - path[k - 1].0).hypot(p.1 - path[k - 1].1);
                }
                let flat = match &geo.star {
                    // Cage: a flat star, the wires crossed at their middles.
                    Some(angles) => {
                        // Lying under the stone, seen from above; the spokes
                        // start bunched and are spread out evenly.
                        let a = angles[i as usize] * (0.35 + 0.65 * st.spread);
                        (a.cos() * (s - total / 2.0), a.sin() * (s - total / 2.0))
                    }
                    None => (s - total / 2.0, yb + (i - (n as f64 - 1.0) / 2.0) * sp),
                };
                out.push((flat.0 + (p.0 - flat.0) * morph, flat.1 + (p.1 - flat.1) * morph));
            }
            out
        };
        let freeform = self.style == WrapStyle::Freeform;
        let loops: Vec<Vec<(f64, f64)>> = if freeform {
            geo.wires.clone()
        } else {
            geo.wires.iter().enumerate().map(|(i, w)| shape(w, i as f64)).collect()
        };
        let mid = if freeform {
            geo.mid.clone()
        } else {
            shape(&geo.mid, (n as f64 - 1.0) / 2.0)
        };
        let mut back = Vec::new();
        let mut front = Vec::new();
        // In Show Me How, wire behind the stone shows through as dashes.
        let mut ghost = Vec::new();
        for (idx, (l, hid)) in loops.iter().zip(&geo.hidden).enumerate() {
            if freeform {
                // Wrapped so far: from where it started, out both ways; the rest of
                // the wire still sticks out straight. Back crossings go behind the stone.
                let total = path_len(l);
                let m = geo.grow_from[idx];
                let (a, b) = (m * (1.0 - morph), m + (total - m) * morph);
                let mut cuts = vec![a, b];
                for &(h0, h1) in hid {
                    cuts.extend([h0, h1].into_iter().filter(|&c| c > a && c < b));
                }
                cuts.sort_by(f64::total_cmp);
                for w in cuts.windows(2) {
                    if w[1] - w[0] < 1e-6 {
                        continue;
                    }
                    let c = (w[0] + w[1]) / 2.0;
                    let part = sub_path(l, w[0], w[1]);
                    if hid.iter().any(|&(h0, h1)| c >= h0 && c <= h1) {
                        shaded_wire(&mut back, &part, false, df, rgb, 1.0);
                        if st.ghost {
                            dashed(&mut ghost, &part, df, rgb);
                        }
                    } else {
                        shaded_wire(&mut front, &part, false, df, rgb, 1.0);
                    }
                }
                if morph < 1.0 {
                    let (pa, da) = point_at(l, a);
                    let (pb, db_) = point_at(l, b);
                    let (ra, rb_) = (a + 30.0, total - b + 30.0);
                    shaded_wire(
                        &mut front,
                        &[pa, (pa.0 - da.0 * ra, pa.1 - da.1 * ra)],
                        false,
                        df,
                        rgb,
                        1.0,
                    );
                    shaded_wire(
                        &mut front,
                        &[pb, (pb.0 + db_.0 * rb_, pb.1 + db_.1 * rb_)],
                        false,
                        df,
                        rgb,
                        1.0,
                    );
                }
                continue;
            }
            match hid.first() {
                // Cage rib: down the front in front of the stone, up the back behind it.
                Some(&(a, b)) => {
                    let k = path_len(l) / path_len(&geo.wires[idx]).max(1e-9);
                    let total = path_len(l);
                    let (a, b) = ((a * k).min(total), (b * k).min(total));
                    let part = sub_path(l, a, b);
                    shaded_wire(&mut back, &part, false, df, rgb, 1.0);
                    if st.ghost && st.stone {
                        dashed(&mut ghost, &part, df, rgb);
                    }
                    shaded_wire(&mut front, &sub_path(l, 0.0, a), false, df, rgb, 1.0);
                }
                // The stone sits on the wires behind it; the frame's edge shows over it.
                None => {
                    shaded_wire(&mut back, l, false, df, rgb, 1.0);
                    shaded_wire(&mut front, l, false, df, rgb, 1.0);
                }
            }
        }
        f.back = back;
        if st.stone {
            f.stone = Some(self.stone_rect());
        }
        ghost.extend(front);
        f.front = ghost;

        // Ends (a freeform wrap's only once it is wrapped).
        for (i, start, end) in &geo.ends {
            if freeform && morph < 1.0 {
                continue;
            }
            let lp = &loops[*i];
            let (from, dir) = if *start {
                let a = lp[0];
                let b = lp
                    .iter()
                    .copied()
                    .find(|q| (q.0 - a.0).hypot(q.1 - a.1) > 0.5)
                    .unwrap_or(lp[1]);
                (a, unit((a.0 - b.0, a.1 - b.1)))
            } else {
                let a = lp[lp.len() - 1];
                let b = lp
                    .iter()
                    .rev()
                    .copied()
                    .find(|q| (q.0 - a.0).hypot(q.1 - a.1) > 0.5)
                    .unwrap_or(lp[0]);
                (a, unit((a.0 - b.0, a.1 - b.1)))
            };
            let len = path_len(&end.path);
            let mut back_pts: Vec<(f64, f64)> = Vec::new();
            let mut fold: Option<(f64, f64)> = None;
            let pts = if st.lift < 1.0 {
                let len = len + end.back;
                // Swinging up from where the frame left them.
                let up: (f64, f64) = (0.0, -1.0);
                let a0 = dir.1.atan2(dir.0);
                let mut a1 = up.1.atan2(up.0);
                while a1 - a0 > PI {
                    a1 -= TAU;
                }
                while a0 - a1 > PI {
                    a1 += TAU;
                }
                let a = a0 + (a1 - a0) * st.lift;
                vec![from, (from.0 + a.cos() * len, from.1 + a.sin() * len)]
            } else if end.bail {
                // Straight up, then folded over the rod a little at a time:
                // what has gone over runs down the back.
                let g = st.bail;
                let mut pts = end.path.clone();
                let top = pts[pts.len() - 1];
                let up = end.back * (1.0 - g);
                if up > 1e-6 {
                    pts.push((top.0, top.1 - up));
                }
                let down = (end.back * g - PI * self.bail_mm.clamp(2.0, 12.0) / 2.0).clamp(0.0, end.back_down);
                if down > 1e-6 {
                    let rev: Vec<(f64, f64)> = end.path[1..].iter().rev().copied().collect();
                    back_pts = prefix(&rev, down);
                }
                if g > 0.5 {
                    fold = Some(top);
                }
                pts
            } else {
                // Formed along its path as far as the bail or spiral has got.
                let grow = if end.bail { st.bail } else { st.spirals };
                let s = end.bundle + (len - end.bundle) * grow;
                let mut pts = prefix(&end.path, s);
                let (p, d) = point_at(&end.path, s);
                let rest = len - s;
                if rest > 1e-6 {
                    pts.push((p.0 + d.0 * rest, p.1 + d.1 * rest));
                }
                pts
            };
            shaded_wire(&mut f.front, &pts, false, df, rgb, 1.0);
            if !back_pts.is_empty() {
                shaded_wire(&mut f.back, &back_pts, false, df, rgb, 0.7);
            }
            if let Some(t) = fold {
                // The top of the bail turning away over the rod: a little darker.
                shaded_wire(&mut f.front, &[(t.0, t.1 + 0.9), t], false, df, rgb, 0.8);
            }
        }

        // Once the bail is made, a short piece of necklace cord through it
        // (between the front and back of the fold) shows which way it hangs.
        if st.necklace && st.bail >= 1.0 && st.lift >= 1.0 {
            if let Some((_, _, e)) = geo.ends.iter().find(|e| e.2.bail) {
                let top = e.path[e.path.len() - 1];
                let y = top.1 + (self.bail_mm.clamp(2.0, 12.0) + df) / 2.0;
                let (bead_r, _) = self.bail_cord(geo.bundle.1);
                let reach = (geo.bundle.2 + 7.0).max(bead_r + 7.0);
                if bead_r > 0.0 {
                    f.bead = Some(AnimBead {
                        x: 0.0,
                        y: y * PX_PER_MM,
                        r: bead_r * PX_PER_MM,
                        rgb: [40, 38, 44],
                    });
                }
                shaded_wire(
                    &mut f.back,
                    &[(-reach, y), (reach, y)],
                    false,
                    1.5,
                    [150, 146, 140],
                    1.0,
                );
            }
        }

        // Bindings round the frame.
        let hw = if geo.star.is_some() {
            df * 1.3
        } else {
            (n as f64 - 1.0) / 2.0 * sp + df / 2.0
        };
        for &s in geo.bind_s.iter().take(st.bindings) {
            let s = s * path_len(&mid) / path_len(&geo.mid);
            let (p, t) = point_at(&mid, s);
            let nrm = (-t.1, t.0);
            coil(&mut f.front, p, t, nrm, hw, db, self.wraps, rgb);
        }
        // The binding round the bundle above the stone.
        if st.top_bind {
            let (y0, y1, half) = geo.bundle;
            let turns = self.wraps.max(1);
            for k in 0..turns {
                let y = y0 - 0.3 - (k as f64 + 0.5) * (y0 - 0.3 - y1) / turns as f64;
                shaded_wire(
                    &mut f.front,
                    &[(-half - db, y + 0.45 * db), (half + db, y - 0.45 * db)],
                    false,
                    db,
                    rgb,
                    1.0,
                );
            }
        }
        // Freeform: the spiral on the front, its tail wrapped twice round a wire.
        if let Some((path, anchor, t)) = &geo.deco {
            if st.prongs >= 1 {
                shaded_wire(&mut f.front, path, false, df, rgb, 1.0);
                coil(&mut f.front, *anchor, *t, (-t.1, t.0), df / 2.0, df, 2, rgb);
            }
        }
        // Cage belts: across the front, with a loop round each rib it meets.
        for (y, wl, xs) in geo.belts.iter().take(st.prongs) {
            shaded_wire(
                &mut f.front,
                &[(-wl - db / 2.0, *y), (wl + db / 2.0, *y)],
                false,
                db,
                rgb,
                1.0,
            );
            for &x in xs {
                coil(&mut f.front, (x, *y), (1.0, 0.0), (0.0, 1.0), df / 2.0, db, 2, rgb);
            }
        }
        // Prongs: little loops of the front wire folded over the stone.
        let inner = &loops[0];
        for &s in geo.prong_s.iter().take(st.prongs) {
            let s = s * path_len(inner) / path_len(&geo.mid);
            let (p, t) = point_at(inner, s);
            let inw = (t.1, -t.0);
            let w = 0.75;
            let depth = 1.9;
            let mut u = vec![(p.0 - t.0 * w, p.1 - t.1 * w)];
            let tip = (p.0 + inw.0 * depth, p.1 + inw.1 * depth);
            for k in 0..=12 {
                let a = PI * k as f64 / 12.0;
                let (c, sn) = (a.cos(), a.sin());
                u.push((
                    tip.0 - t.0 * w * c + inw.0 * w * sn,
                    tip.1 - t.1 * w * c + inw.1 * w * sn,
                ));
            }
            u.push((p.0 + t.0 * w, p.1 + t.1 * w));
            shaded_wire(&mut f.front, &u, false, df, rgb, 1.0);
        }
        f
    }

    /// The finished piece as a picture `width` pixels wide, on `bg`.
    pub fn picture(&self, metal: Metal, width: u32, bg: [u8; 3]) -> Option<Rgba> {
        let dr = self.drawing(metal);
        let b = frames_bounds(std::iter::once(dr.clone()));
        let margin = width as f64 / 30.0;
        let height = (((b.3 - b.1) / (b.2 - b.0)) * (width as f64 - 2.0 * margin) + 2.0 * margin)
            .ceil()
            .max(1.0) as u32;
        let fit = Fit::for_box(b, width as f64, height as f64, margin)?;
        let mut canvas = Rgba::filled(width, height, [bg[0], bg[1], bg[2], 255]);
        self.paint(&mut canvas, &dr, &self.stone_picture(), fit);
        Some(canvas)
    }

    /// The finished piece as a pendant for the Pendants tab: a see-through
    /// picture at 300 dpi (life size), without the necklace, and where the
    /// necklace goes through the bail, in pixels from the top of the picture.
    pub fn pendant_picture(&self, metal: Metal) -> (Rgba, f64) {
        let dr = if self.is_tree() {
            self.tree_draw(
                &BTreeProgress {
                    necklace: false,
                    ..BTreeProgress::done()
                },
                metal,
            )
        } else if self.is_drilled() {
            self.brio_draw(
                &BrioProgress {
                    necklace: false,
                    ..BrioProgress::done()
                },
                metal,
            )
        } else if self.is_donut() {
            self.donut_draw(
                &DonutProgress {
                    necklace: false,
                    ..DonutProgress::done()
                },
                metal,
            )
        } else {
            self.draw(
                &Progress {
                    necklace: false,
                    ..Progress::done(self)
                },
                metal,
            )
        };
        let b = frames_bounds(std::iter::once(dr.clone()));
        let margin = 4.0;
        let (w, h) = (
            (b.2 - b.0 + 2.0 * margin).ceil() as u32,
            (b.3 - b.1 + 2.0 * margin).ceil() as u32,
        );
        let fit = Fit {
            scale: 1.0,
            off_x: margin - b.0,
            off_y: margin - b.1,
        };
        let mut canvas = Rgba::filled(w.max(1), h.max(1), [0, 0, 0, 0]);
        self.paint(&mut canvas, &dr, &self.stone_picture(), fit);
        let cord_y = if self.is_tree() {
            self.tree_cord_y()
        } else if self.is_drilled() {
            self.brio_cord_y()
        } else if self.is_donut() {
            self.donut_cord_y()
        } else {
            self.bail_cord(self.geo().bundle.1).1
        };
        (canvas, cord_y * PX_PER_MM + fit.off_y)
    }

    /// A file name for the pendant picture, e.g. "FrameWrapTurquoise22x30mmPendant".
    pub fn pendant_name(&self) -> String {
        let style = match self.style {
            WrapStyle::Frame => "FrameWrap",
            WrapStyle::Cage => "Cage",
            WrapStyle::Freeform => "Freeform",
            WrapStyle::Briolette => "Briolette",
            WrapStyle::Drop => "TopDrilledDrop",
            WrapStyle::Tree => "TreeOfLife",
            WrapStyle::DonutBail => "DonutBail",
            WrapStyle::DonutSpokes => "DonutSpokes",
            WrapStyle::DonutSpiral => "DonutSpiral",
            WrapStyle::DonutHoleBead => "DonutHoleBead",
        };
        let look: String = self.look_name().chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        let mm = |v: f64| {
            let s = format!("{v:.1}");
            s.trim_end_matches(".0").replace('.', "_")
        };
        format!("{style}{look}{}x{}mmPendant", mm(self.width_mm), mm(self.height_mm))
    }

    /// Draws one frame (wire behind, the stone picture, wire in front) on a canvas.
    pub fn paint(&self, canvas: &mut Rgba, f: &AnimFrame, stone: &Rgba, fit: Fit) {
        crate::wire::draw_strokes(canvas, &f.back, fit);
        if let Some(r) = f.stone {
            blit(canvas, stone, r, fit);
        }
        if let Some(b) = f.bead {
            disc(canvas, b, fit);
        }
        crate::wire::draw_strokes(canvas, &f.front, fit);
    }

    /// Wire to cut for each frame wire, and for each binding, mm.
    fn wire_needed(&self) -> (f64, f64) {
        let geo = self.geo();
        let (n, df, db) = (self.n(), self.df(), self.db());
        let frame = (0..n)
            .map(|i| {
                let ends: f64 = geo
                    .ends
                    .iter()
                    .filter(|e| e.0 == i)
                    .map(|e| path_len(&e.2.path) + e.2.back)
                    .sum();
                path_len(&geo.wires[i]) + geo.extra[i] + ends + 20.0
            })
            .fold(0.0, f64::max);
        let turns = self.wraps.max(1) as f64;
        let round_frame = if self.style == WrapStyle::Freeform {
            0.0
        } else if self.style == WrapStyle::Cage {
            // Round the crossing of the star.
            4.0 * (n as f64 * df) + PI * db
        } else {
            2.0 * (n as f64 * df + df) + PI * db
        };
        let round_bundle = 2.0 * (n as f64 * df + 2.0 * df) + PI * db;
        let bind = (turns * round_frame).max(turns * round_bundle) + 16.0;
        (frame, bind)
    }

    /// The centre bead's radius (0 when the bail isn't split) and the height
    /// of the necklace through the bail, mm, given the top of the top binding.
    fn bail_cord(&self, y1: f64) -> (f64, f64) {
        let rb = (self.bail_mm.clamp(2.0, 12.0) + self.df()) / 2.0;
        let together = y1 - 1.0 - rb;
        if self.bail_split {
            let r = self.bail_bead_mm.clamp(3.0, 20.0) / 2.0;
            (r, (y1 - 1.5 - r).min(together))
        } else {
            (0.0, together)
        }
    }

    /// Pendant size: drop from the top of the bail to the bottom, and width, mm.
    pub fn size_mm(&self) -> (f64, f64) {
        let dr = if self.is_tree() {
            self.tree_draw(
                &BTreeProgress {
                    necklace: false,
                    ..BTreeProgress::done()
                },
                Metal::Copper,
            )
        } else if self.is_drilled() {
            // Without the necklace through the loop.
            self.brio_draw(
                &BrioProgress {
                    necklace: false,
                    ..BrioProgress::done()
                },
                Metal::Copper,
            )
        } else if self.is_donut() {
            self.donut_draw(
                &DonutProgress {
                    necklace: false,
                    ..DonutProgress::done()
                },
                Metal::Copper,
            )
        } else {
            self.drawing(Metal::Copper)
        };
        let b = frames_bounds(std::iter::once(dr));
        ((b.3 - b.1) / PX_PER_MM, (b.2 - b.0) / PX_PER_MM)
    }

    /// What to buy, cut and do.
    pub fn report(&self, metal: Metal) -> WireReport {
        match self.style {
            WrapStyle::Cage => return self.cage_report(metal),
            WrapStyle::Freeform => return self.freeform_report(metal),
            WrapStyle::Briolette | WrapStyle::Drop => return self.brio_report(metal),
            WrapStyle::Tree => return self.tree_report(metal),
            WrapStyle::DonutBail | WrapStyle::DonutSpokes | WrapStyle::DonutSpiral | WrapStyle::DonutHoleBead => {
                return self.donut_report(metal)
            }
            WrapStyle::Frame => {}
        }
        let mut r = WireReport::default();
        let (frame, bind) = self.wire_needed();
        let n = self.n();
        let nb = binding_fractions(self.bindings).len() * 2 + 1 + 1; // round the stone, plus the top
        let geo = self.geo();
        let (drop, width) = self.size_mm();
        let (w, h) = (self.width_mm, self.height_mm);
        let mm = |v: f64| {
            let s = format!("{v:.1}");
            s.trim_end_matches(".0").to_string()
        };
        r.summary.push(format!(
            "Stone: {} x {} mm {}, about {} mm thick",
            mm(w),
            mm(h),
            self.shape.label().to_lowercase(),
            mm(self.thick_mm)
        ));
        r.summary.push(format!(
            "Pendant: {:.1} cm from the top of the bail, {:.1} cm across",
            drop / 10.0,
            width / 10.0
        ));
        r.length_inches = drop / 25.4;
        let frame_total = frame * n as f64;
        let bind_total = bind * nb as f64;
        r.wire_inches = (frame_total + bind_total) / 25.4;
        r.summary.push(format!(
            "Wire: {:.1} in of {} ga square (half hard) and {:.1} in of {} ga half-round (dead soft), {}",
            frame_total / 25.4,
            self.frame_gauge,
            bind_total / 25.4,
            self.bind_gauge,
            metal.in_text()
        ));
        r.items.push((
            1,
            format!(
                "Cabochon {} {}x{}mm {}",
                self.shape.key(),
                mm(w),
                mm(h),
                self.look_name()
            ),
        ));
        r.items.push((
            (frame_total / 25.4).ceil() as usize,
            format!("Wire {}ga {} half-hard square (inches)", self.frame_gauge, metal.key()),
        ));
        r.items.push((
            (bind_total / 25.4).ceil() as usize,
            format!(
                "Wire {}ga {} dead-soft half-round (inches)",
                self.bind_gauge,
                metal.key()
            ),
        ));
        r.cut_list.push(format!(
            "Frame wires: cut {n} x {:.2} in ({:.0} mm) of {} ga square",
            frame / 25.4,
            frame,
            self.frame_gauge
        ));
        r.cut_list.push(format!(
            "Bindings: cut {nb} x {:.2} in ({:.0} mm) of {} ga half-round",
            bind / 25.4,
            bind,
            self.bind_gauge
        ));

        let pf = path_len(&geo.mid);
        let gaps: Vec<f64> = {
            let mut v = geo.bind_s.clone();
            v.sort_by(f64::total_cmp);
            v.windows(2).map(|w| w[1] - w[0]).collect()
        };
        let apart = gaps.first().copied().unwrap_or(0.0);
        let mut step = 0;
        let mut s = |t: String| {
            step += 1;
            r.steps.push(format!("{step}. {t}"));
        };
        s(format!(
            "Cut the frame and binding wires as in the cut list. Straighten the {n} frame wires, lay them side by side and tape them together."
        ));
        s(format!(
            "Find the middle and bind it with {} tight turns of binding wire. Bind {} more places either side, about {:.0} mm apart (the frame is {:.0} mm round).",
            self.wraps,
            binding_fractions(self.bindings).len(),
            apart,
            pf
        ));
        s("Take off the tape. Bend the bundle round the stone from the bottom binding up, so it hugs the stone's edge.".into());
        s(format!(
            "Bring the ends up and cross them at the top, then bind them together above the stone with {} turns.",
            self.wraps
        ));
        if self.prongs > 0 {
            s(format!(
                "Hold the stone in: at {} place{} on each side, lift the front wire up over the stone with chain-nose pliers into a small loop, and do the same with the back wire over the back.",
                self.prongs,
                if self.prongs == 1 { "" } else { "s" }
            ));
        }
        for t in self.finish_steps() {
            s(t);
        }
        r
    }

    /// The last steps, the same for every style: the bail, the spirals, hardening.
    fn finish_steps(&self) -> Vec<String> {
        let n = self.n();
        let mm = |v: f64| {
            let s = format!("{v:.1}");
            s.trim_end_matches(".0").to_string()
        };
        let mut v = Vec::new();
        if self.bail_split {
            v.push(format!(
                "Bail: take the two middle ends up apart, one each side of where the necklace's {} mm centre bead will sit. Hold a {} mm rod across the back and fold each end over it and down the back, so the necklace goes through both loops from side to side with the bead between them. Wrap the ends twice round the bundle behind the top binding and trim.",
                mm(self.bail_bead_mm),
                mm(self.bail_mm)
            ));
        } else {
            v.push(format!(
                "Bail: take the two middle ends straight up together. Hold a {} mm rod across the back, just above the top binding, and fold the two ends over it and down the back, so the necklace will go through from side to side. Wrap them twice round the bundle behind the top binding and trim.",
                mm(self.bail_mm)
            ));
        }
        if n < 2 {
            v.push("Tumble the piece, or tap the wire (never the stone) with a nylon hammer, to harden it.".into());
            return v;
        }
        let against = if self.style != WrapStyle::Frame {
            "the stone's shoulders"
        } else {
            "the frame"
        };
        v.push(format!(
            "Curl the other {} ends out into small flat spirals beside the bail, and press them flat against {against}.",
            2 * n - 2
        ));
        v.push("Tumble the piece, or tap the wire (never the stone) with a nylon hammer, to harden it.".into());
        v
    }

    /// Wire for the front spiral, mm: the spiral, its tail, two turns round the wire, and some to hold.
    fn spiral_mm(&self) -> f64 {
        self.geo()
            .deco
            .map_or(0.0, |(p, _, _)| path_len(&p) + 2.0 * PI * 2.0 * self.df() + 15.0)
    }

    /// What to buy, cut and do for a freeform wrap.
    fn freeform_report(&self, metal: Metal) -> WireReport {
        let mut r = WireReport::default();
        let (wire, bind) = self.wire_needed();
        let n = self.n();
        let spiral = self.spiral_mm();
        let (drop, width) = self.size_mm();
        let (w, h) = (self.width_mm, self.height_mm);
        let mm = |v: f64| {
            let s = format!("{v:.1}");
            s.trim_end_matches(".0").to_string()
        };
        r.summary.push(format!(
            "Stone: {} x {} mm {}, about {} mm thick",
            mm(w),
            mm(h),
            self.shape.label().to_lowercase(),
            mm(self.thick_mm)
        ));
        r.summary.push(format!(
            "Pendant: {:.1} cm from the top of the bail, {:.1} cm across",
            drop / 10.0,
            width / 10.0
        ));
        r.length_inches = drop / 25.4;
        let main_total = wire * n as f64 + spiral;
        r.wire_inches = (main_total + bind) / 25.4;
        r.summary.push(format!(
            "Wire: {:.1} in of {} ga round (half hard) and {:.1} in of {} ga round (dead soft), {}",
            main_total / 25.4,
            self.frame_gauge,
            bind / 25.4,
            self.bind_gauge,
            metal.in_text()
        ));
        r.items.push((
            1,
            format!(
                "Cabochon {} {}x{}mm {}",
                self.shape.key(),
                mm(w),
                mm(h),
                self.look_name()
            ),
        ));
        r.items.push((
            (main_total / 25.4).ceil() as usize,
            format!("Wire {}ga {} half-hard round (inches)", self.frame_gauge, metal.key()),
        ));
        r.items.push((
            (bind / 25.4).ceil() as usize,
            format!("Wire {}ga {} dead-soft round (inches)", self.bind_gauge, metal.key()),
        ));
        r.cut_list.push(format!(
            "Wrapping wire{}: cut {n} x {:.2} in ({:.0} mm) of {} ga round",
            if n == 1 { "" } else { "s" },
            wire / 25.4,
            wire,
            self.frame_gauge
        ));
        r.cut_list.push(format!(
            "Binding: cut 1 x {:.2} in ({:.0} mm) of {} ga round",
            bind / 25.4,
            bind,
            self.bind_gauge
        ));
        if spiral > 0.0 {
            r.cut_list.push(format!(
                "Front spiral: cut 1 x {:.2} in ({:.0} mm) of {} ga round",
                spiral / 25.4,
                spiral,
                self.frame_gauge
            ));
        }
        let wires = if n == 1 {
            "the wire".to_string()
        } else {
            format!("the {n} wires")
        };
        let each = self.loops.clamp(1, 3);
        let mut step = 0;
        let mut s = |t: String| {
            step += 1;
            r.steps.push(format!("{step}. {t}"));
        };
        s(format!(
            "Cut the wire as in the cut list and straighten {wires}. Find the middle of each."
        ));
        s(format!(
            "Put the middle of {wires} against the edge of the stone{}, as in the drawing.",
            if n == 1 { "" } else { ", each in a different place" }
        ));
        s(format!(
            "Take one half up across the front and the other half up across the back, going round the edge and crossing the stone in a different direction each time ({each} crossing{} each way for each wire), and bring both ends to the top. Curve the crossings gently with your fingers rather than pulling them straight, and keep the wire snug against the stone. The drawing shows one way; every freeform piece is different, and New wrap pattern shows others.",
            if each == 1 { "" } else { "s" }
        ));
        s(format!(
            "Bring the ends up to the top of the stone and bind them together with {} turns.",
            self.wraps
        ));
        if spiral > 0.0 {
            s("Front spiral: roll a flat spiral of about 2½ turns on one end of the short wire, set it on the front of the stone, and wrap its tail twice round the nearest wire to hold it.".into());
        }
        for t in self.finish_steps() {
            s(t);
        }
        r
    }

    /// What to buy, cut and do for a cage.
    fn cage_report(&self, metal: Metal) -> WireReport {
        let mut r = WireReport::default();
        let (rib, bind) = self.wire_needed();
        let n = self.n();
        let belt = self.belt_mm();
        let nbelts = self.belts.min(2) as usize;
        let (drop, width) = self.size_mm();
        let (w, h) = (self.width_mm, self.height_mm);
        let mm = |v: f64| {
            let s = format!("{v:.1}");
            s.trim_end_matches(".0").to_string()
        };
        r.summary.push(format!(
            "Stone: {} x {} mm {}, about {} mm thick",
            mm(w),
            mm(h),
            self.shape.label().to_lowercase(),
            mm(self.thick_mm)
        ));
        r.summary.push(format!(
            "Pendant: {:.1} cm from the top of the bail, {:.1} cm across",
            drop / 10.0,
            width / 10.0
        ));
        r.length_inches = drop / 25.4;
        let rib_total = rib * n as f64;
        let thin_total = bind * 2.0 + belt * nbelts as f64;
        r.wire_inches = (rib_total + thin_total) / 25.4;
        r.summary.push(format!(
            "Wire: {:.1} in of {} ga round (half hard) and {:.1} in of {} ga round (dead soft), {}",
            rib_total / 25.4,
            self.frame_gauge,
            thin_total / 25.4,
            self.bind_gauge,
            metal.in_text()
        ));
        r.items.push((
            1,
            format!(
                "Cabochon {} {}x{}mm {}",
                self.shape.key(),
                mm(w),
                mm(h),
                self.look_name()
            ),
        ));
        r.items.push((
            (rib_total / 25.4).ceil() as usize,
            format!("Wire {}ga {} half-hard round (inches)", self.frame_gauge, metal.key()),
        ));
        r.items.push((
            (thin_total / 25.4).ceil() as usize,
            format!("Wire {}ga {} dead-soft round (inches)", self.bind_gauge, metal.key()),
        ));
        r.cut_list.push(format!(
            "Cage wires: cut {n} x {:.2} in ({:.0} mm) of {} ga round",
            rib / 25.4,
            rib,
            self.frame_gauge
        ));
        r.cut_list.push(format!(
            "Bindings: cut 2 x {:.2} in ({:.0} mm) of {} ga round",
            bind / 25.4,
            bind,
            self.bind_gauge
        ));
        if nbelts > 0 {
            r.cut_list.push(format!(
                "Belt{}: cut {nbelts} x {:.2} in ({:.0} mm) of {} ga round",
                if nbelts == 1 { "" } else { "s" },
                belt / 25.4,
                belt,
                self.bind_gauge
            ));
        }
        let mut step = 0;
        let mut s = |t: String| {
            step += 1;
            r.steps.push(format!("{step}. {t}"));
        };
        s(format!(
            "Cut the cage, binding and belt wires as in the cut list. Straighten the {n} cage wires and find the middle of each."
        ));
        s(format!(
            "Cross the {n} wires at their middles, like the spokes of a wheel, and bind the crossing with {} tight turns of binding wire.",
            self.wraps
        ));
        s(format!(
            "Spread the {} spokes (the ribs) out evenly, so they are the same distance apart all the way round.",
            2 * n
        ));
        s(format!(
            "Set the stone, back down, on the middle of the star. Bring the ribs up over its edge, {} over the front and {} over the back, and press each one flat against the stone.",
            n,
            n
        ));
        s(format!(
            "Gather the ends above the top of the stone and bind them together with {} turns.",
            self.wraps
        ));
        if nbelts > 0 {
            s(format!(
                "Belt{}: starting at the back, take a thin wire round the stone's {}, wrapping it once round each rib as you reach it and pulling it snug so the ribs can't slide. Twist the ends together at the back, trim and tuck them in.",
                if nbelts == 1 { "" } else { "s" },
                if nbelts == 1 { "widest part" } else { "upper and lower parts in turn" }
            ));
        }
        for t in self.finish_steps() {
            s(t);
        }
        r
    }

    /// After the style changes from `from`: a stone still at the usual
    /// cabochon size and shape becomes a usual drilled stone (and back), so
    /// each style starts at a size it suits.
    pub fn suit_style(&mut self, from: WrapStyle) {
        let cab = StoneWrap::default();
        // Donuts: a usual donut and wire on the way in, the usual stone on the way out.
        let (was_donut, now_donut) = (from.donut(), self.style.donut());
        if now_donut {
            if !was_donut {
                (self.width_mm, self.height_mm, self.thick_mm) = (40.0, 40.0, 6.0);
                self.hole_mm = 10.0;
                self.bail_mm = 4.0;
                self.wraps = 4;
            }
            // A bead in the hole wants room round it.
            if self.style == WrapStyle::DonutHoleBead && self.hole_mm < 14.0 {
                self.hole_mm = 14.0;
            }
            self.drop_gauge = if self.style == WrapStyle::DonutSpokes { 22 } else { 20 };
            return;
        }
        if was_donut {
            if self.width_mm == 40.0 && self.height_mm == 40.0 && self.thick_mm == 6.0 {
                (self.width_mm, self.height_mm, self.thick_mm) = (cab.width_mm, cab.height_mm, cab.thick_mm);
            }
            self.drop_gauge = cab.drop_gauge;
            self.bail_mm = cab.bail_mm;
            self.wraps = cab.wraps;
        }
        let (was, now) = (from.drilled(), self.style.drilled());
        let at = |w: &StoneWrap, s: StoneShape, a: f64, b: f64, c: f64| {
            w.shape == s && w.width_mm == a && w.height_mm == b && w.thick_mm == c
        };
        let (was_tree, now_tree) = (from == WrapStyle::Tree, self.style == WrapStyle::Tree);
        if now_tree && !was_tree && self.width_mm == cab.width_mm {
            self.width_mm = 40.0;
            return;
        }
        if was_tree && !now_tree && self.width_mm == 40.0 {
            self.width_mm = cab.width_mm;
        }
        if !was && now && at(self, cab.shape, cab.width_mm, cab.height_mm, cab.thick_mm) {
            (self.shape, self.width_mm, self.height_mm, self.thick_mm) = (StoneShape::Teardrop, 12.0, 18.0, 8.0);
            self.bail_mm = 3.0;
            self.wraps = 3;
        } else if was && !now && at(self, StoneShape::Teardrop, 12.0, 18.0, 8.0) {
            (self.shape, self.width_mm, self.height_mm, self.thick_mm) =
                (cab.shape, cab.width_mm, cab.height_mm, cab.thick_mm);
            self.bail_mm = cab.bail_mm;
            self.wraps = cab.wraps;
        }
    }

    /// A short name for the change from `before`, for the undo History.
    pub fn describe_change(&self, before: &StoneWrap) -> &'static str {
        let (a, b) = (before, self);
        if a.style != b.style {
            "Stone: wrap style"
        } else if a.drill_mm != b.drill_mm || a.cap != b.cap || a.drop_gauge != b.drop_gauge || a.faceted != b.faceted {
            "Stone: drilled stone wrap"
        } else if a.ring_gauge != b.ring_gauge
            || a.tree_gauge != b.tree_gauge
            || a.tree_wires != b.tree_wires
            || a.leaves != b.leaves
        {
            "Stone: tree of life"
        } else if a.bail_beads != b.bail_beads
            || a.spoke_beads != b.spoke_beads
            || a.bead_look != b.bead_look
            || a.bead_mm != b.bead_mm
        {
            "Stone: donut beads"
        } else if a.hole_mm != b.hole_mm || a.spokes != b.spokes {
            "Stone: donut"
        } else if a.belts != b.belts {
            "Stone: belts"
        } else if a.loops != b.loops || a.front_spiral != b.front_spiral || a.wrap_seed != b.wrap_seed {
            "Stone: freeform wrap"
        } else if a.shape != b.shape
            || a.width_mm != b.width_mm
            || a.height_mm != b.height_mm
            || a.thick_mm != b.thick_mm
        {
            "Stone: size and shape"
        } else if a.look != b.look || a.seed != b.seed {
            "Stone: look"
        } else if a.frame_wires != b.frame_wires || a.frame_gauge != b.frame_gauge || a.bind_gauge != b.bind_gauge {
            "Stone: frame wires"
        } else if a.bindings != b.bindings || a.wraps != b.wraps {
            "Stone: bindings"
        } else if a.prongs != b.prongs {
            "Stone: prongs"
        } else {
            "Stone: bail"
        }
    }

    /// The [Stone] section of a wire design file.
    pub fn write(&self) -> String {
        let mm = |v: f64| {
            let s = format!("{v:.2}");
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        };
        format!(
            "[Stone]\n; frame, cage, freeform, briolette, drop, tree, donut, donut-spokes, donut-spiral or donut-hole-bead\nstyle = {}\nbelts = {}\nloops = {}\nfront_spiral = {}\nwrap_seed = {}\n; oval, teardrop, teardrop-down, rectangle or marquise\nshape = {}\nwidth_mm = {}\nheight_mm = {}\nthick_mm = {}\n\
             ; a Bead Maker colour\nlook = {}\nseed = {}\nframe_wires = {}\nframe_gauge = {}\nbind_gauge = {}\n\
             bindings = {}\nwraps = {}\nprongs = {}\nbail_mm = {}\n; split (around the necklace's centre bead) or together\nbail = {}\nbail_bead_mm = {}\n\
             ; drilled stones (briolette, drop): the hole below the top, a wrapped cap, the wire, facets\n\
             drill_mm = {}\ncap = {}\ndrop_gauge = {}\nfaceted = {}\n\
             ; tree of life: the ring's wire, the tree's wire, how many tree wires, chips on each end\n\
             ring_gauge = {}\ntree_gauge = {}\ntree_wires = {}\nleaves = {}\n\
             ; donuts: the hole across, how many spokes\n\
             hole_mm = {}\nspokes = {}\n\
             ; donut beads: how many above the donut, one on each spoke, their Bead Maker colour and size\n\
             bail_beads = {}\nspoke_beads = {}\nbead_look = {}\nbead_mm = {}\n",
            self.style.key(),
            self.belts,
            self.loops,
            self.front_spiral,
            self.wrap_seed,
            self.shape.key(),
            mm(self.width_mm),
            mm(self.height_mm),
            mm(self.thick_mm),
            self.look_name(),
            self.seed,
            self.frame_wires,
            self.frame_gauge,
            self.bind_gauge,
            self.bindings,
            self.wraps,
            self.prongs,
            mm(self.bail_mm),
            if self.bail_split { "split" } else { "together" },
            mm(self.bail_bead_mm),
            mm(self.drill_mm),
            self.cap,
            self.drop_gauge,
            self.faceted,
            self.ring_gauge,
            self.tree_gauge,
            self.tree_wires,
            self.leaves,
            mm(self.hole_mm),
            self.spokes,
            self.bail_beads,
            self.spoke_beads,
            PRESETS.get(self.bead_look).map_or("", |p| p.name),
            mm(self.bead_mm)
        )
    }

    /// One `key = value` line of the [Stone] section.
    pub fn set(&mut self, key: &str, v: &str) {
        let num = |d: f64| v.parse::<f64>().ok().filter(|x| x.is_finite()).unwrap_or(d);
        let int = |d: u32| v.parse::<u32>().unwrap_or(d);
        match key {
            "shape" => {
                self.shape = StoneShape::ALL
                    .into_iter()
                    .find(|s| s.key() == v.trim().to_lowercase())
                    .unwrap_or_default()
            }
            "style" => {
                self.style = WrapStyle::ALL
                    .into_iter()
                    .find(|s| s.key() == v.trim().to_lowercase())
                    .unwrap_or_default()
            }
            "belts" => self.belts = int(self.belts).clamp(0, 2),
            "loops" => self.loops = int(self.loops).clamp(1, 3),
            "front_spiral" => self.front_spiral = v.trim().eq_ignore_ascii_case("true"),
            "wrap_seed" => self.wrap_seed = v.parse().unwrap_or(self.wrap_seed),
            "width_mm" => self.width_mm = num(self.width_mm).clamp(8.0, 80.0),
            "height_mm" => self.height_mm = num(self.height_mm).clamp(8.0, 80.0),
            "thick_mm" => self.thick_mm = num(self.thick_mm).clamp(1.0, 20.0),
            "look" => {
                if let Some(i) = PRESETS.iter().position(|p| p.name.eq_ignore_ascii_case(v.trim())) {
                    self.look = i;
                }
            }
            "seed" => self.seed = v.parse().unwrap_or(self.seed),
            "frame_wires" => self.frame_wires = int(self.frame_wires).clamp(2, 4),
            "frame_gauge" => self.frame_gauge = int(self.frame_gauge).clamp(14, 26),
            "bind_gauge" => self.bind_gauge = int(self.bind_gauge).clamp(18, 30),
            "bindings" => self.bindings = int(self.bindings).clamp(3, 7),
            "wraps" => self.wraps = int(self.wraps).clamp(2, 8),
            "prongs" => self.prongs = int(self.prongs).clamp(0, 4),
            "bail_mm" => self.bail_mm = num(self.bail_mm).clamp(2.0, 12.0),
            "bail" => self.bail_split = v.trim().to_lowercase() != "together",
            "bail_bead_mm" => self.bail_bead_mm = num(self.bail_bead_mm).clamp(3.0, 20.0),
            "drill_mm" => self.drill_mm = num(self.drill_mm).clamp(1.0, 8.0),
            "cap" => self.cap = v.trim().eq_ignore_ascii_case("true"),
            "drop_gauge" => self.drop_gauge = int(self.drop_gauge).clamp(18, 28),
            "faceted" => self.faceted = v.trim().eq_ignore_ascii_case("true"),
            "ring_gauge" => self.ring_gauge = int(self.ring_gauge).clamp(14, 22),
            "tree_gauge" => self.tree_gauge = int(self.tree_gauge).clamp(22, 30),
            "tree_wires" => self.tree_wires = int(self.tree_wires).clamp(3, 16),
            "leaves" => self.leaves = int(self.leaves).min(3),
            "hole_mm" => self.hole_mm = num(self.hole_mm).clamp(3.0, 40.0),
            "spokes" => self.spokes = int(self.spokes).clamp(3, 7),
            "bail_beads" => self.bail_beads = int(self.bail_beads).min(3),
            "spoke_beads" => self.spoke_beads = v.trim().eq_ignore_ascii_case("true"),
            "bead_look" => {
                if let Some(i) = PRESETS.iter().position(|p| p.name.eq_ignore_ascii_case(v.trim())) {
                    self.bead_look = i;
                }
            }
            "bead_mm" => self.bead_mm = num(self.bead_mm).clamp(2.0, 14.0),
            _ => {}
        }
    }
}

/// A dashed copy of a wire, for wire behind the stone seen "through" it:
/// each dash darker than the wire, with a pale edge so it shows on any stone.
fn dashed(out: &mut Vec<WireStroke>, path: &[(f64, f64)], d: f64, rgb: [u8; 3]) {
    let (dash, gap) = (2.0, 1.3);
    let total = path_len(path);
    let mut s = 0.0;
    while s < total {
        let e = (s + dash).min(total);
        if e - s > 0.3 {
            let part = sub_path(path, s, e);
            out.push(WireStroke {
                points: part.iter().map(|&(x, y)| (x * PX_PER_MM, y * PX_PER_MM)).collect(),
                closed: false,
                width: d * 1.0 * PX_PER_MM,
                rgb: [250, 246, 232],
            });
            shaded_wire(out, &part, false, d * 0.6, rgb, 0.7);
        }
        s += dash + gap;
    }
}

/// A number from 0 to 1.
fn rand01(rng: &mut Rng) -> f64 {
    (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64
}

/// The part of a path from `a` to `b` along it.
fn sub_path(p: &[(f64, f64)], a: f64, b: f64) -> Vec<(f64, f64)> {
    let head = prefix(p, b);
    let (start, _) = point_at(p, a);
    let mut s = 0.0;
    let mut out = vec![start];
    for k in 1..head.len() {
        s += (head[k].0 - head[k - 1].0).hypot(head[k].1 - head[k - 1].1);
        if s > a + 1e-9 {
            out.push(head[k]);
        }
    }
    out
}

fn unit(v: (f64, f64)) -> (f64, f64) {
    let l = v.0.hypot(v.1).max(1e-12);
    (v.0 / l, v.1 / l)
}

/// Turns of binding wire round the frame at `p` (tangent `t`, outward `nrm`),
/// across a band `hw` either side of the frame's middle.
#[allow(clippy::too_many_arguments)]
fn coil(
    out: &mut Vec<WireStroke>,
    p: (f64, f64),
    t: (f64, f64),
    nrm: (f64, f64),
    hw: f64,
    db: f64,
    turns: u32,
    rgb: [u8; 3],
) {
    let turns = turns.max(1);
    for j in 0..turns {
        let along = (j as f64 - (turns as f64 - 1.0) / 2.0) * db * 1.1;
        let c = (p.0 + t.0 * along, p.1 + t.1 * along);
        let r = hw + db;
        let a = (c.0 - nrm.0 * r - t.0 * 0.45 * db, c.1 - nrm.1 * r - t.1 * 0.45 * db);
        let b = (c.0 + nrm.0 * r + t.0 * 0.45 * db, c.1 + nrm.1 * r + t.1 * 0.45 * db);
        shaded_wire(out, &[a, b], false, db, rgb, 1.0);
    }
}

/// A rounded rectangle from the top centre, round the left, bottom and right.
fn rect_path(x0: f64, y0: f64, x1: f64, y1: f64, rc: f64) -> Vec<(f64, f64)> {
    let mut p = vec![(0.0, y0)];
    // Each corner turns a quarter, angles going down (y is down on screen).
    for (cx, cy, a0) in [
        (x0 + rc, y0 + rc, -PI / 2.0),
        (x0 + rc, y1 - rc, PI),
        (x1 - rc, y1 - rc, PI / 2.0),
        (x1 - rc, y0 + rc, 0.0),
    ] {
        for k in 0..=30 {
            let a = a0 - PI / 2.0 * k as f64 / 30.0;
            p.push((cx + rc * a.cos(), cy + rc * a.sin()));
        }
    }
    p.push((0.0, y0));
    p
}

/// `n` points evenly spaced round a closed polygon (whose last point repeats the first).
fn resample_closed(raw: &[(f64, f64)], n: usize) -> Vec<(f64, f64)> {
    let total = path_len(raw);
    (0..n).map(|k| point_at(raw, total * k as f64 / n as f64).0).collect()
}

/// A closed polygon (going anticlockwise on screen) moved outward by `o`.
fn offset_closed(p: &[(f64, f64)], o: f64) -> Vec<(f64, f64)> {
    let n = p.len();
    (0..n)
        .map(|i| {
            let (a, b) = (p[(i + n - 1) % n], p[(i + 1) % n]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let l = dx.hypot(dy).max(1e-12);
            (p[i].0 - dy / l * o, p[i].1 + dx / l * o)
        })
        .collect()
}

/// Lays a colour with coverage `a` over one RGBA pixel (which may be see-through).
fn over(dst: &mut [u8], src: [f64; 3], a: f64) {
    let da = dst[3] as f64 / 255.0;
    let out_a = a + da * (1.0 - a);
    for c in 0..3 {
        dst[c] = ((src[c] * a + dst[c] as f64 * da * (1.0 - a)) / out_a.max(1e-9)).round() as u8;
    }
    dst[3] = (out_a * 255.0).round() as u8;
}

/// A round bead (the necklace's centre bead), lit from the top left.
pub(crate) fn disc(canvas: &mut Rgba, b: AnimBead, fit: Fit) {
    let (cx, cy) = fit.apply(b.x, b.y);
    let r = b.r * fit.scale;
    let (cw, ch) = (canvas.width as i64, canvas.height as i64);
    for y in ((cy - r).floor() as i64).max(0)..((cy + r).ceil() as i64 + 1).min(ch) {
        for x in ((cx - r).floor() as i64).max(0)..((cx + r).ceil() as i64 + 1).min(cw) {
            let (dx, dy) = ((x as f64 + 0.5 - cx) / r, (y as f64 + 0.5 - cy) / r);
            let d2 = dx * dx + dy * dy;
            let a = (r * (1.0 - d2.sqrt())).clamp(0.0, 1.0);
            if a <= 0.0 {
                continue;
            }
            let nz = (1.0 - d2).max(0.0).sqrt();
            let lit = (0.45 + 0.55 * (-0.45 * dx - 0.55 * dy + 0.7 * nz)).clamp(0.2, 1.2);
            let spec = ((-0.45 * dx - 0.55 * dy + 0.7 * nz).max(0.0)).powi(30) * 200.0;
            let i = ((y * cw + x) * 4) as usize;
            let src = [0, 1, 2].map(|c| (b.rgb[c] as f64 * lit + spec).min(255.0));
            over(&mut canvas.pixels[i..i + 4], src, a);
        }
    }
}

/// Draws `img` scaled into `rect` (px, before `fit`) on the canvas.
pub(crate) fn blit(canvas: &mut Rgba, img: &Rgba, rect: (f64, f64, f64, f64), fit: Fit) {
    let (x0, y0) = fit.apply(rect.0, rect.1);
    let (x1, y1) = fit.apply(rect.2, rect.3);
    let (cw, ch) = (canvas.width as i64, canvas.height as i64);
    let (w, h) = (x1 - x0, y1 - y0);
    if w <= 0.0 || h <= 0.0 || img.width == 0 || img.height == 0 {
        return;
    }
    for y in (y0.floor() as i64).max(0)..(y1.ceil() as i64).min(ch) {
        for x in (x0.floor() as i64).max(0)..(x1.ceil() as i64).min(cw) {
            let u = ((x as f64 + 0.5 - x0) / w * img.width as f64) as i64;
            let v = ((y as f64 + 0.5 - y0) / h * img.height as f64) as i64;
            if u < 0 || v < 0 || u >= img.width as i64 || v >= img.height as i64 {
                continue;
            }
            let si = ((v * img.width as i64 + u) * 4) as usize;
            let a = img.pixels[si + 3] as f64 / 255.0;
            if a <= 0.0 {
                continue;
            }
            let di = ((y * cw + x) * 4) as usize;
            let src = [
                img.pixels[si] as f64,
                img.pixels[si + 1] as f64,
                img.pixels[si + 2] as f64,
            ];
            over(&mut canvas.pixels[di..di + 4], src, a);
        }
    }
}

/// How far each part of the work has got (the Show Me How animation).
#[derive(Clone, Copy, Debug)]
struct Progress {
    /// Show the necklace (cord and centre bead) through the bail.
    necklace: bool,
    /// Show wire behind the stone as dashes (Show Me How).
    ghost: bool,
    morph: f64,
    /// Cage: how far the star's spokes have been spread out.
    spread: f64,
    bindings: usize,
    stone: bool,
    lift: f64,
    top_bind: bool,
    prongs: usize,
    bail: f64,
    spirals: f64,
}

impl Progress {
    fn done(w: &StoneWrap) -> Self {
        Progress {
            necklace: true,
            ghost: false,
            morph: 1.0,
            spread: 1.0,
            bindings: usize::MAX,
            stone: true,
            lift: 1.0,
            top_bind: true,
            prongs: usize::MAX,
            bail: 1.0,
            spirals: 1.0,
        }
        .with_counts(w)
    }
    fn with_counts(mut self, w: &StoneWrap) -> Self {
        let geo = w.geo();
        self.bindings = self.bindings.min(geo.bind_s.len());
        self.prongs = self
            .prongs
            .min(geo.prong_s.len().max(geo.belts.len()).max(geo.deco.is_some() as usize));
        self
    }
}

/// Making the frame wrap, as an animation.
#[derive(Clone, Debug)]
pub struct StoneAnimation {
    wrap: StoneWrap,
    metal: Metal,
    pub captions: Vec<String>,
    pub secs: Vec<f64>,
    /// A donut's stone mesh and the animation's size: slow to make, so made
    /// once rather than for every frame.
    donut_cache: Option<Box<(StoneMesh, f64)>>,
}

impl StoneAnimation {
    pub fn new(wrap: &StoneWrap, metal: Metal) -> Self {
        let r = wrap.report(metal);
        // The written steps, without their numbers, in the order the animation shows them.
        let strip = |t: &str| t.split_once(". ").map_or(t.to_string(), |x| x.1.to_string());
        let mut captions: Vec<String> = r.steps.iter().map(|t| strip(t)).collect();
        if wrap.is_tree() {
            let secs = StoneAnimation::tree_secs(wrap);
            captions.truncate(secs.len());
            return StoneAnimation {
                wrap: wrap.clone(),
                metal,
                captions,
                secs,
                donut_cache: None,
            };
        }
        if wrap.is_donut() {
            let secs = StoneAnimation::donut_secs(wrap);
            captions.truncate(secs.len());
            return StoneAnimation {
                wrap: wrap.clone(),
                metal,
                captions,
                secs,
                donut_cache: Some(wrap.donut_cache(metal)),
            };
        }
        if wrap.is_drilled() {
            let secs = vec![2.5, 3.5, 4.0, 4.5, 4.5, if wrap.cap { 8.0 } else { 5.0 }, 3.0];
            captions.truncate(secs.len());
            let secs = secs.into_iter().take(captions.len()).collect();
            return StoneAnimation {
                wrap: wrap.clone(),
                metal,
                captions,
                secs,
                donut_cache: None,
            };
        }
        if wrap.style == WrapStyle::Freeform {
            if !wrap.front_spiral {
                captions.insert(4, "No front spiral: the crossings alone hold the stone.".into());
            }
            if wrap.n() == 1 {
                captions.insert(6, "One wire: both ends make the bail, so there are no spirals.".into());
            }
        } else if wrap.style == WrapStyle::Cage {
            if wrap.belts == 0 {
                captions.insert(
                    5,
                    "No belt: the ribs alone hold the stone, so press them tight against it.".into(),
                );
            }
        } else if captions.len() > 1 {
            // The animation shows binding the middle and the sides as two steps.
            let b = captions.remove(1);
            let (first, rest) = b.split_once(". ").unwrap_or((b.as_str(), ""));
            captions.insert(1, format!("{first}."));
            captions.insert(2, rest.to_string());
        }
        if wrap.style == WrapStyle::Frame && wrap.prongs == 0 {
            captions.insert(5, "No prongs: the frame alone holds the stone.".into());
        }
        let secs = if wrap.style == WrapStyle::Freeform {
            vec![3.5, 3.5, 8.0, 3.5, 4.0, 4.5, 4.5, 3.0]
        } else {
            vec![3.5, 3.0, 4.0, 5.5, 4.5, 4.5, 4.5, 5.0, 3.0]
        };
        let captions = captions.into_iter().take(secs.len()).collect::<Vec<_>>();
        let secs = secs.into_iter().take(captions.len()).collect();
        StoneAnimation {
            wrap: wrap.clone(),
            metal,
            captions,
            secs,
            donut_cache: None,
        }
    }

    pub fn duration(&self) -> f64 {
        self.secs.iter().sum()
    }

    fn progress(&self, t: f64) -> (Progress, usize) {
        let mut p = Progress {
            necklace: true,
            ghost: true,
            morph: 0.0,
            spread: 0.0,
            bindings: 0,
            stone: false,
            lift: 0.0,
            top_bind: false,
            prongs: 0,
            bail: 0.0,
            spirals: 0.0,
        };
        let geo = self.wrap.geo();
        let (nb, np) = (
            geo.bind_s.len(),
            geo.prong_s.len().max(geo.belts.len()).max(geo.deco.is_some() as usize),
        );
        if self.wrap.style == WrapStyle::Freeform {
            return self.freeform_progress(t, &geo, p);
        }
        let ease = |u: f64| {
            let u = u.clamp(0.0, 1.0);
            u * u * (3.0 - 2.0 * u)
        };
        let mut start = 0.0;
        let mut at = 0;
        for (i, &secs) in self.secs.iter().enumerate() {
            if t < start {
                break;
            }
            at = i;
            let u = ((t - start) / secs).min(1.0);
            match i {
                1 => p.bindings = if u > 0.5 { 1 } else { 0 },
                2 => {
                    p.bindings = 1 + ((nb.max(1) - 1) as f64 * u).round() as usize;
                    p.spread = ease(u);
                }
                3 => {
                    p.spread = 1.0;
                    p.stone = true;
                    p.morph = ease(u);
                }
                4 => {
                    p.lift = ease(u);
                    p.top_bind = u > 0.7;
                }
                5 => p.prongs = (np as f64 * u).round() as usize,
                6 => p.bail = ease(u),
                7 => p.spirals = ease(u),
                _ => {}
            }
            start += secs;
        }
        (p, at)
    }

    /// Freeform steps: cut, lay the middle across the back, wrap, bind the top,
    /// the front spiral, the bail, the spirals, harden.
    fn freeform_progress(&self, t: f64, geo: &Geo, mut p: Progress) -> (Progress, usize) {
        let ease = |u: f64| {
            let u = u.clamp(0.0, 1.0);
            u * u * (3.0 - 2.0 * u)
        };
        // How much of the wrapping is the first crossing over the back.
        let first = geo
            .wires
            .first()
            .and_then(|w| {
                let (m, total) = (geo.grow_from[0], path_len(w));
                let (h0, h1) = *geo.hidden[0].iter().find(|&&(h0, h1)| m >= h0 && m <= h1)?;
                Some(((m - h0) / m.max(1e-9)).max((h1 - m) / (total - m).max(1e-9)))
            })
            .unwrap_or(0.2)
            .clamp(0.05, 0.6);
        p.lift = 1.0;
        p.spread = 1.0;
        p.stone = true;
        let mut start = 0.0;
        let mut at = 0;
        for (i, &secs) in self.secs.iter().enumerate() {
            if t < start {
                break;
            }
            at = i;
            let u = ((t - start) / secs).min(1.0);
            match i {
                1 => p.morph = first * ease(u),
                2 => p.morph = first + (1.0 - first) * ease(u),
                3 => p.top_bind = u > 0.5,
                4 => p.prongs = if u > 0.5 { 1 } else { 0 },
                5 => p.bail = ease(u),
                6 => p.spirals = ease(u),
                _ => {}
            }
            start += secs;
        }
        (p, at)
    }

    /// The picture at time `t`.
    pub fn frame(&self, t: f64) -> AnimFrame {
        if self.wrap.is_donut() {
            return self.donut_frame(t);
        }
        if self.wrap.is_tree() {
            let (p, step) = self.tree_progress(t.clamp(0.0, self.duration()));
            let mut f = self.wrap.tree_draw(&p, self.metal);
            f.step = step;
            return f;
        }
        if self.wrap.is_drilled() {
            let (p, step) = self.brio_progress(t.clamp(0.0, self.duration()));
            let mut f = self.wrap.brio_draw(&p, self.metal);
            f.step = step;
            return f;
        }
        let (p, step) = self.progress(t.clamp(0.0, self.duration()));
        let mut f = self.wrap.draw(&p, self.metal);
        f.step = step;
        f
    }

    /// The view: the piece from the moment the ends go up, and a band either
    /// side wide enough for the bindings. The long straight wires at the start
    /// run off the sides, so the stone stays big enough to see.
    pub fn bounds(&self) -> (f64, f64, f64, f64) {
        if self.wrap.is_donut() {
            return self.donut_bounds();
        }
        let total = self.duration();
        let drilled = self.wrap.is_drilled() || self.wrap.is_tree();
        let from: f64 = self.secs.iter().take(if drilled { 3 } else { 4 }).sum();
        let b = frames_bounds((0..=40).map(|k| self.frame(from + (total - from) * k as f64 / 40.0)));
        let half = (self.wrap.width_mm / 2.0 + if drilled { 12.0 } else { 22.0 }) * PX_PER_MM;
        (b.0.min(-half), b.1, b.2.max(half), b.3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bbox(p: &[(f64, f64)]) -> (f64, f64, f64, f64) {
        p.iter().fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |b, q| {
            (b.0.min(q.0), b.1.min(q.1), b.2.max(q.0), b.3.max(q.1))
        })
    }

    #[test]
    fn outlines_are_the_right_size() {
        for shape in StoneShape::ALL {
            let w = StoneWrap {
                shape,
                width_mm: 20.0,
                height_mm: 30.0,
                ..StoneWrap::default()
            };
            let o = w.outline(200);
            assert_eq!(o.len(), 200);
            let b = bbox(&o);
            assert!((b.2 - b.0 - 20.0).abs() < 0.4, "{shape:?} width {}", b.2 - b.0);
            assert!((b.3 - b.1 - 30.0).abs() < 0.4, "{shape:?} height {}", b.3 - b.1);
            // Starts at the top centre and goes down the left side first.
            assert!(
                o[0].0.abs() < 0.3 && (o[0].1 + 15.0).abs() < 0.3,
                "{shape:?} {:?}",
                o[0]
            );
            assert!(o[50].0 < 0.0, "{shape:?}");
        }
    }

    #[test]
    fn frame_parts_and_wire() {
        for n in 2..=4 {
            let w = StoneWrap {
                frame_wires: n,
                ..StoneWrap::default()
            };
            let geo = w.geo();
            assert_eq!(geo.wires.len(), n as usize);
            assert_eq!(geo.ends.len(), 2 * n as usize);
            assert_eq!(geo.ends.iter().filter(|e| e.2.bail).count(), 2);
            assert_eq!(geo.bind_s.len(), 5);
            assert_eq!(geo.prong_s.len(), 4);
            // Every frame wire goes round outside the stone.
            let o = w.outline(360);
            let b = bbox(&o);
            for wire in &geo.wires {
                let wb = bbox(wire);
                assert!(wb.0 < b.0 && wb.2 > b.2 && wb.3 > b.3, "{n}");
            }
        }
        let small = StoneWrap::default();
        let big = StoneWrap {
            width_mm: 30.0,
            height_mm: 40.0,
            ..StoneWrap::default()
        };
        let (fs, _) = small.wire_needed();
        let (fb, _) = big.wire_needed();
        // A 22 x 30 mm stone takes about 6-9 inches per frame wire (the bail
        // wires, which fold over and wrap behind, are the longest).
        assert!(fs / 25.4 > 5.0 && fs / 25.4 < 10.0, "{}", fs / 25.4);
        assert!(fb > fs + 20.0);
        let r = small.report(Metal::Copper);
        assert_eq!(r.items.len(), 3);
        assert!(r.items[0].1.starts_with("Cabochon oval 22x30mm Turquoise"));
        assert_eq!(r.cut_list.len(), 2);
        assert!(r.cut_list[0].starts_with("Frame wires: cut 3 x"));
        assert!(r.cut_list[1].starts_with("Bindings: cut 6 x"));
        assert!(r.steps.len() >= 7);
        let (drop, width) = small.size_mm();
        assert!(drop > 30.0 + 6.0 && drop < 30.0 + 20.0, "{drop}");
        assert!(width > 22.0 && width < 40.0, "{width}");
    }

    #[test]
    fn animation_runs_from_straight_wires_to_the_finished_wrap() {
        let w = StoneWrap::default();
        let a = StoneAnimation::new(&w, Metal::Copper);
        assert_eq!(a.captions.len(), a.secs.len());
        assert!(a.captions.len() >= 8, "{:?}", a.captions);
        let start = a.frame(0.0);
        assert!(start.stone.is_none());
        // At the start the wires lie straight: a flat band.
        let b = frames_bounds(std::iter::once(start));
        assert!((b.3 - b.1) < 0.4 * (b.2 - b.0));
        let end = a.frame(a.duration());
        assert!(end.stone.is_some());
        let done = w.drawing(Metal::Copper);
        assert_eq!(end.front.len(), done.front.len());
        assert!(a.bounds().2 > a.bounds().0);
    }

    #[test]
    fn cabochon_picture_has_the_stone_shape() {
        let w = StoneWrap {
            width_mm: 10.0,
            height_mm: 14.0,
            ..StoneWrap::default()
        };
        let img = w.stone_picture();
        let alpha = |x: u32, y: u32| img.pixels[((y * img.width + x) * 4 + 3) as usize];
        assert_eq!(alpha(img.width / 2, img.height / 2), 255);
        assert_eq!(alpha(1, 1), 0, "corners are outside an oval");
    }

    #[test]
    fn split_bail_goes_round_the_centre_bead() {
        let w = StoneWrap::default();
        assert!(w.bail_split);
        let geo = w.geo();
        let tops: Vec<f64> = geo
            .ends
            .iter()
            .filter(|e| e.2.bail)
            .map(|e| e.2.path.last().unwrap().0)
            .collect();
        assert_eq!(tops.len(), 2);
        assert!((tops[0] - tops[1]).abs() > w.bail_bead_mm, "{tops:?}");
        let b = w.drawing(Metal::Copper).bead.expect("centre bead drawn");
        assert!((b.r / PX_PER_MM - 4.0).abs() < 1e-9);
        let together = StoneWrap {
            bail_split: false,
            ..StoneWrap::default()
        };
        assert!(together.drawing(Metal::Copper).bead.is_none());
        assert!(together
            .report(Metal::Copper)
            .steps
            .iter()
            .any(|t| t.contains("straight up together")));
        assert!(w
            .report(Metal::Copper)
            .steps
            .iter()
            .any(|t| t.contains("8 mm centre bead")));
    }

    #[test]
    fn cage_ribs_belts_and_wire() {
        for n in 2..=4 {
            let w = StoneWrap {
                style: WrapStyle::Cage,
                frame_wires: n,
                belts: 2,
                ..StoneWrap::default()
            };
            let geo = w.geo();
            assert_eq!(geo.wires.len(), n as usize);
            // The first wire runs round the edge; the others are front ribs with a hidden back half.
            assert!(geo.hidden[0].is_empty());
            assert!(geo.hidden[1..].iter().all(|h| h.len() == 1));
            // One binding (the crossing), no prongs, two belts crossing every rib seen from the front.
            assert_eq!(geo.bind_s.len(), 1);
            assert!(geo.prong_s.is_empty());
            assert_eq!(geo.belts.len(), 2);
            assert!(geo.belts.iter().all(|b| b.2.len() == n as usize + 1));
            let r = w.report(Metal::Copper);
            assert!(
                r.cut_list[0].starts_with(&format!("Cage wires: cut {n} x")),
                "{:?}",
                r.cut_list
            );
            assert!(r.cut_list[2].starts_with("Belts: cut 2 x"), "{:?}", r.cut_list);
            assert!(r.items[1].1.contains("half-hard round"));
            let a = StoneAnimation::new(&w, Metal::Copper);
            assert_eq!(a.captions.len(), 9, "{:?}", a.captions);
            assert!(a.captions[5].starts_with("Belts"));
            assert!(a.frame(a.duration()).front.len() >= w.drawing(Metal::Copper).front.len());
        }
        let none = StoneWrap {
            style: WrapStyle::Cage,
            belts: 0,
            ..StoneWrap::default()
        };
        assert_eq!(none.report(Metal::Copper).cut_list.len(), 2);
        assert!(StoneAnimation::new(&none, Metal::Copper).captions[5].starts_with("No belt"));
        // Each cage wire goes down the front and up the back: a bit over the stone's height, twice.
        let (rib, _) = none.wire_needed();
        assert!(rib > 2.0 * 30.0 && rib / 25.4 < 11.0, "{}", rib / 25.4);
    }

    #[test]
    fn pendant_picture_is_life_size_and_hangs_from_the_bail() {
        let w = StoneWrap::default();
        let (img, hang) = w.pendant_picture(Metal::Copper);
        // Life size at 300 dpi: about as tall as the drawing says.
        let (drop, width) = w.size_mm();
        assert!(
            (img.width as f64 / PX_PER_MM - width).abs() < 3.0,
            "{} {width}",
            img.width as f64 / PX_PER_MM
        );
        assert!(img.height as f64 / PX_PER_MM <= drop + 1.5);
        // Corners see-through, the stone's middle solid, the hang point near the top.
        assert_eq!(img.pixels[3], 0);
        let mid = ((img.height / 2 * img.width + img.width / 2) * 4 + 3) as usize;
        assert_eq!(img.pixels[mid], 255);
        assert!(hang > 0.0 && hang < img.height as f64 * 0.3, "{hang}");
        // No necklace in the pendant picture, but there is in the drawing.
        assert!(w.drawing(Metal::Copper).bead.is_some());
        assert_eq!(w.pendant_name(), "FrameWrapTurquoise22x30mmPendant");
        let c = StoneWrap {
            style: WrapStyle::Cage,
            width_mm: 18.5,
            ..StoneWrap::default()
        };
        assert_eq!(c.pendant_name(), "CageTurquoise18_5x30mmPendant");
    }

    #[test]
    fn freeform_backs_are_held_top_and_bottom() {
        // Every wire crosses the back high and low, whatever the shape and pattern.
        for shape in StoneShape::ALL {
            for n in 1..=3 {
                for loops in 1..=3 {
                    for seed in 1..=6 {
                        let w = StoneWrap {
                            style: WrapStyle::Freeform,
                            shape,
                            frame_wires: n,
                            loops,
                            wrap_seed: seed,
                            ..StoneWrap::default()
                        };
                        let geo = w.geo();
                        let hh = w.height_mm / 2.0;
                        for (wire, hid) in geo.wires.iter().zip(&geo.hidden) {
                            let ys: Vec<f64> = hid
                                .iter()
                                .flat_map(|&(a, b)| (0..=10).map(move |k| a + (b - a) * k as f64 / 10.0))
                                .map(|s| point_at(wire, s).0 .1)
                                .collect();
                            let (lo, hi) = (
                                ys.iter().cloned().fold(f64::MAX, f64::min),
                                ys.iter().cloned().fold(f64::MIN, f64::max),
                            );
                            assert!(
                                lo < -0.2 * hh && hi > 0.2 * hh,
                                "{shape:?} n {n} loops {loops} seed {seed}: back only from {lo:.1} to {hi:.1}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn freeform_wraps_hold_the_stone() {
        for n in 1..=3 {
            for loops in 1..=3 {
                for seed in 1..=5 {
                    let w = StoneWrap {
                        style: WrapStyle::Freeform,
                        frame_wires: n,
                        loops,
                        wrap_seed: seed,
                        ..StoneWrap::default()
                    };
                    let geo = w.geo();
                    assert_eq!(geo.wires.len(), n as usize);
                    assert_eq!(geo.ends.len(), 2 * n as usize);
                    for (wire, hid) in geo.wires.iter().zip(&geo.hidden) {
                        // Front and back crossings take turns: down the front from the top,
                        // and back up to the top over the back.
                        assert_eq!(hid.len(), loops as usize);
                        let total = path_len(wire);
                        assert!(hid[0].0 > 0.0 && (hid[hid.len() - 1].1 - total).abs() < 1e-6);
                        // Over the front in the top half and the bottom half of the stone.
                        let front: Vec<(f64, f64)> = {
                            let mut s = 0.0;
                            let mut v = Vec::new();
                            for k in 1..wire.len() {
                                s += (wire[k].0 - wire[k - 1].0).hypot(wire[k].1 - wire[k - 1].1);
                                if !hid.iter().any(|&(a, b)| s > a && s < b) {
                                    v.push(wire[k]);
                                }
                            }
                            v
                        };
                        assert!(
                            front.iter().any(|p| p.1 < -5.0),
                            "top half bare: n {n} loops {loops} seed {seed}"
                        );
                        assert!(
                            front.iter().any(|p| p.1 > 5.0),
                            "bottom half bare: n {n} loops {loops} seed {seed}"
                        );
                    }
                    let a = StoneAnimation::new(&w, Metal::Copper);
                    assert_eq!(a.captions.len(), 8, "{:?}", a.captions);
                    assert!(a.frame(a.duration()).front.len() >= w.drawing(Metal::Copper).front.len());
                }
            }
        }
        let w = StoneWrap {
            style: WrapStyle::Freeform,
            frame_wires: 1,
            front_spiral: false,
            ..StoneWrap::default()
        };
        let r = w.report(Metal::Copper);
        assert_eq!(r.cut_list.len(), 2, "{:?}", r.cut_list);
        assert!(r.steps.iter().all(|t| !t.contains("Curl the other")), "{:?}", r.steps);
        let a = StoneAnimation::new(&w, Metal::Copper);
        assert!(a.captions[4].starts_with("No front spiral"));
        assert!(a.captions[6].starts_with("One wire"));
        // A different pattern is a different wrap; the same seed, the same wrap.
        let b = StoneWrap {
            wrap_seed: 2,
            ..w.clone()
        };
        assert_ne!(w.geo().wires[0], b.geo().wires[0]);
        assert_eq!(w.geo().wires[0], w.clone().geo().wires[0]);
        let spiral = StoneWrap {
            style: WrapStyle::Freeform,
            ..StoneWrap::default()
        };
        assert!(spiral.report(Metal::Copper).cut_list[2].starts_with("Front spiral"));
        // Show Me How shows the wire behind the stone as dashes; the drawing doesn't.
        let a = StoneAnimation::new(&spiral, Metal::Copper);
        let mid = a.frame(a.secs[..2].iter().sum::<f64>() + a.secs[2] * 0.8);
        let done = a.frame(a.duration());
        assert!(
            done.front.len() > spiral.drawing(Metal::Copper).front.len(),
            "dashes in the animation"
        );
        assert!(mid.front.iter().any(|s| s.width < spiral.df() * PX_PER_MM * 0.6));
    }

    #[test]
    fn saved_with_the_wire_design() {
        let cat = crate::catalog::BeadCatalog::default();
        let mut d = crate::wire::WireDesign::default();
        d.stone.shape = StoneShape::Teardrop;
        d.stone.prongs = 1;
        d.stone.style = WrapStyle::Cage;
        d.stone.belts = 2;
        let (back, _) = crate::wire::WireDesign::from_text(&d.to_text(&cat), &cat);
        assert_eq!(back.stone, d.stone);
        assert_eq!(
            d.describe_change(&crate::wire::WireDesign::default()),
            "Stone: wrap style"
        );
    }

    #[test]
    fn tree_wire_long_enough() {
        // Each thin wire: its two twisted ends and three ring wraps (one where
        // it folds over the bottom, one at each end) as drawn in 3D, against
        // the cut list.
        let len = |t: &Tube| -> f64 {
            t.pts
                .windows(2)
                .map(|w| ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2) + (w[1][2] - w[0][2]).powi(2)).sqrt())
                .sum()
        };
        for width in [20.0, 35.0, 50.0, 65.0, 80.0] {
            for gauge in [22, 24, 26, 28, 30] {
                for wires in [3, 5, 8, 12, 16] {
                    let mut w = StoneWrap {
                        style: WrapStyle::Tree,
                        tree_wires: wires,
                        leaves: 0,
                        ..StoneWrap::default()
                    };
                    w.suit_style(WrapStyle::Frame);
                    w.width_mm = width;
                    w.height_mm = width;
                    w.tree_gauge = gauge;
                    let t = w.tree();
                    let n = wires as usize;
                    let s = w.scene3d(Metal::Copper);
                    // The ring, the 2n strands, n root wraps, 2n end wraps.
                    assert!(s.tubes.len() > 5 * n);
                    let (thin, _) = w.tree_wire(&t);
                    for k in 0..n {
                        let drawn = len(&s.tubes[1 + 2 * k])
                            + len(&s.tubes[2 + 2 * k])
                            + len(&s.tubes[1 + 2 * n + k])
                            + len(&s.tubes[1 + 3 * n + 2 * k])
                            + len(&s.tubes[2 + 3 * n + 2 * k]);
                        assert!(
                            thin > drawn,
                            "{width} mm, {gauge} ga, {wires} wires, wire {k}: cut {thin:.0} mm, drawn {drawn:.0} mm"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn tree_of_life_fills_its_ring() {
        for (wires, leaves) in [(4, 0), (8, 1), (14, 3)] {
            let mut w = StoneWrap {
                style: WrapStyle::Tree,
                tree_wires: wires,
                leaves,
                ..StoneWrap::default()
            };
            w.suit_style(WrapStyle::Frame);
            assert_eq!(w.width_mm, 40.0);
            let t = w.tree();
            assert_eq!(t.strands.len(), 2 * wires as usize);
            assert_eq!(t.leaves.len(), (2 * wires * leaves) as usize);
            for st in &t.strands {
                // Each strand starts and ends on the ring, inside it all the way.
                let (a, b) = (st.pts[0], *st.pts.last().unwrap());
                for p in [a, b] {
                    assert!((p.0.hypot(p.1) - (t.r - t.dr / 2.0 - t.dt / 2.0)).abs() < 0.01);
                }
                assert!(a.1 > t.r * 0.5, "roots at the bottom");
                assert!(st.pts.iter().all(|p| p.0.hypot(p.1) < t.r), "inside the ring");
                // Clear of the bail at the top.
                assert!(st.end_angle.sin() > -0.99);
            }
            let f = w.drawing(Metal::Copper);
            assert!(f.stone.is_none() && f.front.len() > 50);
            let (pic, hang) = w.pendant_picture(Metal::Copper);
            assert!(hang > 0.0 && hang < pic.height as f64 * 0.3);
            // Each root: one wire's two ends, twisted round each other (they cross).
            let (a0, a1) = (t.twisted(0, t.strands[0].at[0]), t.twisted(1, t.strands[1].at[0]));
            let crossings = a0
                .windows(2)
                .zip(a1.windows(2))
                .filter(|(p, q)| {
                    let side = |i: usize| (p[i].0 - q[i].0) * (t.strands[0].pts[0].1 - t.strands[0].pts[1].1);
                    side(0).signum() != side(1).signum()
                })
                .count();
            assert!(crossings >= 2, "{crossings}");
            let r = w.report(Metal::Copper);
            assert_eq!(r.steps.len(), if leaves > 0 { 8 } else { 7 });
            assert_eq!(r.items.iter().any(|i| i.1.starts_with("Chip beads")), leaves > 0);
            let a = StoneAnimation::new(&w, Metal::Copper);
            assert_eq!(a.captions.len(), a.secs.len());
            let n = |t: f64| a.frame(t).front.len();
            assert!(n(a.duration()) > n(a.duration() * 0.25));
            let mut back = StoneWrap::default();
            for line in w.write().lines().skip(1) {
                if let Some((k, v)) = line.split_once('=') {
                    back.set(k.trim(), v.trim());
                }
            }
            assert_eq!(back, w);
        }
    }

    #[test]
    fn drilled_stones_hang_from_a_wrapped_loop() {
        for style in [WrapStyle::Briolette, WrapStyle::Drop] {
            for cap in [false, true] {
                let mut w = StoneWrap {
                    style,
                    cap,
                    ..StoneWrap::default()
                };
                w.suit_style(WrapStyle::Frame);
                assert_eq!((w.shape, w.width_mm), (StoneShape::Teardrop, 12.0));
                let b = w.brio();
                // The ends cross above the top, under the turns, the wraps and the loop.
                assert!(
                    b.ya < b.yt && b.y_ac < b.ya && b.y_bot < b.y_ac && b.y_lc < b.y_bot,
                    "{b:?}"
                );
                if style == WrapStyle::Briolette {
                    // The legs clear the stone's shoulders.
                    for k in 1..20 {
                        let y = b.ya + (b.yd - b.ya) * k as f64 / 20.0;
                        if y > b.yt {
                            assert!(b.leg_x(y) + 1e-6 >= b.half_w(y) + b.d / 2.0, "{y}");
                        }
                    }
                }
                assert_eq!(b.cap_turns > 0, cap);
                // The drawing: the loop on top, the stone below; the pendant hangs from the loop.
                let f = w.drawing(Metal::SterlingSilver);
                let (_, y0, _, y1) = frames_bounds(std::iter::once(f.clone()));
                assert!(y0 < (b.y_lc - b.rl + 0.5) * PX_PER_MM && y1 >= w.stone_rect().3 - 1.0);
                let (pic, hang) = w.pendant_picture(Metal::Copper);
                assert!(hang > 0.0 && hang < pic.height as f64 * 0.4, "{hang} of {}", pic.height);
                // The steps, the wire, and the animation's captions match.
                let r = w.report(Metal::Copper);
                assert_eq!(r.steps.len(), 7);
                assert!(r.wire_inches > 2.5 && r.wire_inches < 20.0, "{}", r.wire_inches);
                let a = StoneAnimation::new(&w, Metal::Copper);
                assert_eq!(a.captions.len(), a.secs.len());
                let n = |t: f64| {
                    let f = a.frame(t);
                    f.front.len() + f.back.len()
                };
                assert!(n(a.duration()) > n(a.duration() * 0.3));
                let (bx0, _, bx1, _) = a.bounds();
                assert!(bx1 > bx0);
                // Saved and read back.
                let mut back = StoneWrap::default();
                for line in w.write().lines().skip(1) {
                    if let Some((k, v)) = line.split_once('=') {
                        back.set(k.trim(), v.trim());
                    }
                }
                assert_eq!(back, w);
            }
        }
        // Back to a cabochon style: the usual cabochon again.
        let mut w = StoneWrap {
            style: WrapStyle::Briolette,
            ..StoneWrap::default()
        };
        w.suit_style(WrapStyle::Frame);
        w.style = WrapStyle::Cage;
        w.suit_style(WrapStyle::Briolette);
        assert_eq!(
            w,
            StoneWrap {
                style: WrapStyle::Cage,
                ..StoneWrap::default()
            }
        );
    }

    #[test]
    fn donuts() {
        let styles = [
            WrapStyle::DonutBail,
            WrapStyle::DonutSpokes,
            WrapStyle::DonutSpiral,
            WrapStyle::DonutHoleBead,
        ];
        // Each style plain, then with beads above (and on the spokes).
        for (style, beads) in styles.into_iter().flat_map(|s| [(s, 0), (s, 2)]) {
            let mut w = StoneWrap::default();
            let old = w.style;
            w.style = style;
            w.suit_style(old);
            let hole = if style == WrapStyle::DonutHoleBead { 14.0 } else { 10.0 };
            assert_eq!((w.width_mm, w.hole_mm), (40.0, hole));
            w.bail_beads = beads;
            w.spoke_beads = beads > 0;
            let b = w.donut();
            let s = w.scene3d(Metal::Copper);
            assert!(!s.stone.tris.is_empty() && !s.tubes.is_empty());
            // No wire inside the stone: everything round the ring is outside its section.
            for t in s.tubes.iter().filter(|t| t.d < 1.4) {
                for q in &t.pts {
                    let rho = q[0].hypot(q[1]);
                    if rho > b.ri + 0.3 && rho < b.ro - 0.3 {
                        assert!(q[2].abs() >= b.half_t(rho) - 0.05, "{style:?}: wire in the stone at {q:?}");
                    }
                }
            }
            // The beads: on the spokes, in the hole, above; none in the stone
            // or each other.
            let spoke_beads = if style == WrapStyle::DonutSpokes && beads > 0 { 5 } else { 0 };
            let hole_bead = usize::from(style == WrapStyle::DonutHoleBead);
            assert_eq!(s.beads.len(), beads as usize + spoke_beads + hole_bead, "{style:?}");
            for (i, &(c, r, _)) in s.beads.iter().enumerate() {
                let rho = c[0].hypot(c[1]);
                if rho > b.ri - r && rho < b.ro + r {
                    assert!(c[2].abs() >= b.half_t(rho) + r - 0.2, "{style:?}: bead in the stone at {c:?}");
                }
                for &(c2, r2, _) in &s.beads[i + 1..] {
                    let gap = ((c[0] - c2[0]).powi(2) + (c[1] - c2[1]).powi(2) + (c[2] - c2[2]).powi(2)).sqrt();
                    assert!(gap >= r + r2 - 0.05, "{style:?}: beads overlap at {c:?} {c2:?}");
                }
            }
            if hole_bead == 1 {
                let r = s.beads.iter().find(|x| x.0 == [0.0, 0.0, 0.0]).unwrap().1;
                assert!(r < b.ri - b.d, "the bead fits the hole with wire beside it");
            }
            // The spokes: one wire each, spread over the top.
            let n = if style == WrapStyle::DonutSpokes { 5 } else { 1 };
            assert_eq!(b.spokes.len(), n);
            let bead_items: usize = w
                .report(Metal::Copper)
                .items
                .iter()
                .filter(|x| x.1.starts_with("Bead "))
                .map(|x| x.0)
                .sum();
            assert_eq!(bead_items, s.beads.len(), "{style:?}: beads in the list");
            assert!(b.spokes.iter().all(|a| a.abs() < 1.0));
            // The list and Show Me How line up.
            let r = w.report(Metal::Copper);
            let anim = StoneAnimation::new(&w, Metal::Copper);
            assert_eq!(anim.captions.len(), r.steps.len(), "{style:?}");
            assert_eq!(anim.secs.len(), r.steps.len(), "{style:?}");
            assert_eq!(r.cut_list.len(), if n == 1 { 1 } else { 2 });
            assert!(r.wire_inches > 3.0 && r.wire_inches < 60.0, "{style:?}: {}", r.wire_inches);
            let f = anim.frame(anim.duration() * 0.5);
            assert!(f.scene.is_some());
            let (bx0, _, bx1, _) = anim.bounds();
            assert!(bx1 > bx0);
            // A flat picture, a pendant for the Pendants tab, a size.
            assert!(w.picture(Metal::Copper, 200, [255, 255, 255]).is_some());
            let (pic, cord) = w.pendant_picture(Metal::Copper);
            assert!(pic.width > 0 && cord > 0.0 && cord < pic.height as f64 / 3.0);
            let (drop, across) = w.size_mm();
            let tall = 70.0 + 2.0 * b.br * beads as f64;
            // (Wire round the sides of the bead in the hole adds a little.)
            let wide = if hole_bead == 1 { 3.0 * b.d + 1.0 } else { 1.0 };
            assert!(across > 39.0 && across < 40.0 + wide && drop > 45.0 && drop < tall, "{drop} {across}");
        }
        // Back to a cabochon: the usual stone again.
        let mut w = StoneWrap {
            style: WrapStyle::DonutBail,
            ..StoneWrap::default()
        };
        w.suit_style(WrapStyle::Frame);
        w.style = WrapStyle::Frame;
        w.suit_style(WrapStyle::DonutBail);
        assert_eq!(w.width_mm, StoneWrap::default().width_mm);
    }

    #[test]
    fn file_round_trip() {
        let w = StoneWrap {
            shape: StoneShape::Marquise,
            width_mm: 18.5,
            height_mm: 36.0,
            thick_mm: 5.0,
            look: 3,
            seed: 9,
            frame_wires: 4,
            frame_gauge: 20,
            bind_gauge: 22,
            bindings: 7,
            wraps: 5,
            prongs: 3,
            bail_mm: 5.5,
            bail_split: false,
            bail_bead_mm: 10.0,
            style: WrapStyle::Cage,
            belts: 2,
            loops: 3,
            front_spiral: false,
            wrap_seed: 77,
            drill_mm: 3.5,
            cap: true,
            drop_gauge: 22,
            faceted: false,
            ring_gauge: 16,
            tree_gauge: 28,
            tree_wires: 11,
            leaves: 2,
            hole_mm: 12.5,
            spokes: 6,
            bail_beads: 2,
            spoke_beads: true,
            bead_look: 3,
            bead_mm: 5.5,
        };
        let mut back = StoneWrap::default();
        for line in w.write().lines() {
            if let Some((k, v)) = line.split_once('=') {
                back.set(k.trim(), v.trim());
            }
        }
        assert_eq!(back, w);
    }
}
