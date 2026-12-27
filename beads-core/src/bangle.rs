//! Bangles and cuffs, on the Rings & Bangles tab, in eight traditional forms.
//!
//! Bangles go over the hand and are made round a round bangle mandrel, like
//! the rings:
//!
//! * **Bundled bangle**: heavy wires side by side, bent round together and
//!   held by bands of thin wire coiled round them.
//! * **Twisted bangle**: a twisted pair, like the twisted ring band.
//! * **Beaded bangle**: beads on one heavy wire, closed with a doubled hook
//!   through a wrapped loop.
//! * **Adjustable sliding bangle**: one wire round one and a bit times, each
//!   end coiled round the other wire so the coils slide open.
//!
//! Cuffs are open at the back. They are made flat and then bent round an
//! oval bracelet mandrel:
//!
//! * **Woven cuff**: a frame wire bent into rows, thin wire woven round each
//!   row in turn.
//! * **Stone cuff**: a cabochon in a bundle of wires, the outer ones round
//!   its edge.
//! * **Scroll-end cuff**: a bound bundle whose ends spread into flat spirals.
//! * **Beaded cuff**: a row of beads held between the sides of a wire frame.
//!
//! Sizes come from the wrist measurement. Millimetres; the wrist runs along
//! z, y is down, the top of the piece is at the top (-y). Along a piece,
//! `s` is measured round the inside from the top, `w` across it (along the
//! wrist) and `h` out from the inside.

use crate::beadmaker::PRESETS;
use crate::ring::{
    add_mandrel, along, at, fmt_size, out, prefix3, smooth3, twist_factor, twist_note, RingProgress, RingStyle, WireRing, LANE,
};
use crate::stone::{coil3, norm3, Body, Scene3d, StoneMesh, Tube};
use crate::wire::{gauge_mm, Metal, WireReport};
use std::f64::consts::{PI, TAU};

/// What a step of Show Me How moves on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    Cut,
    Twist,
    Band,
    Top,
    Coils,
    More,
    Spiral,
    Bend,
    Pause,
    /// Turn a ring round on the mandrel, its join to the top.
    Roll,
    Done,
}

/// A cuff's opening at the back, mm (about an inch).
const GAP_MM: f64 = 25.0;

/// How far the mandrel shown reaches each way along the wrist, mm.
const MANDREL_HALF: f64 = 18.0;

fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn len3(p: &[[f64; 3]]) -> f64 {
    p.windows(2).map(|w| dist3(w[0], w[1])).sum()
}

/// A loose straight end carried on from the tip of a part-made path, along
/// its last real step.
fn tail2(p: &[[f64; 3]], len: f64) -> Vec<[f64; 3]> {
    if len <= 0.0 || p.len() < 2 {
        return vec![];
    }
    let b = p[p.len() - 1];
    let a = p.iter().rev().skip(1).find(|q| dist3(**q, b) > 1e-6);
    match a {
        Some(a) => {
            let d = norm3([b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
            vec![b, [b[0] + d[0] * len, b[1] + d[1] * len, b[2] + d[2] * len]]
        }
        None => vec![],
    }
}

/// A cuff's inside line, from the top round each way: an oval (`a` across,
/// `b` deep), or bent only part of the way from straight (`bend` 0 is flat,
/// lying across the top of the mandrel).
pub(crate) struct Line {
    ds: f64,
    mid: usize,
    pts: Vec<[f64; 2]>,
    tans: Vec<[f64; 2]>,
}

impl Line {
    fn new(a: f64, b: f64, half: f64, bend: f64) -> Line {
        let ds = 0.2;
        let mid = (half / ds).ceil() as usize + 2;
        // Which way the oval runs at each step round from the top.
        let mut heads = Vec::with_capacity(mid + 1);
        let (mut t, mut s) = (0.0f64, 0.0f64);
        let dt = 0.0004;
        for k in 0..=mid {
            let want = k as f64 * ds;
            while s < want && t < PI {
                let tm = t + dt / 2.0;
                s += (a * tm.cos()).hypot(b * tm.sin()) * dt;
                t += dt;
            }
            // (Never past the bottom, where the direction would flip from +π to -π.)
            let tt = t.min(PI - 1e-9);
            heads.push((b * tt.sin()).atan2(a * tt.cos()));
        }
        let n = 2 * mid + 1;
        let mut pts = vec![[0.0, 0.0]; n];
        let mut tans = vec![[1.0, 0.0]; n];
        pts[mid] = [0.0, -b];
        for (k, &h) in heads.iter().enumerate() {
            let th = bend * h;
            tans[mid + k] = [th.cos(), th.sin()];
            tans[mid - k] = [th.cos(), -th.sin()];
        }
        for k in 1..=mid {
            let th = bend * (heads[k - 1] + heads[k]) / 2.0;
            let (c, sn) = (th.cos(), th.sin());
            let p = pts[mid + k - 1];
            pts[mid + k] = [p[0] + ds * c, p[1] + ds * sn];
            let q = pts[mid - k + 1];
            pts[mid - k] = [q[0] - ds * c, q[1] + ds * sn];
        }
        Line { ds, mid, pts, tans }
    }

    /// The point `s` round from the top and which way the line runs there
    /// (carried on straight past its ends).
    fn point(&self, s: f64) -> ([f64; 2], [f64; 2]) {
        let n = self.pts.len();
        let f = s / self.ds + self.mid as f64;
        if f <= 0.0 {
            let (p, t) = (self.pts[0], self.tans[0]);
            return ([p[0] + t[0] * f * self.ds, p[1] + t[1] * f * self.ds], t);
        }
        if f >= (n - 1) as f64 {
            let (p, t) = (self.pts[n - 1], self.tans[n - 1]);
            let e = (f - (n - 1) as f64) * self.ds;
            return ([p[0] + t[0] * e, p[1] + t[1] * e], t);
        }
        let i = f.floor() as usize;
        let u = f - i as f64;
        let (p0, p1) = (self.pts[i], self.pts[i + 1]);
        let (t0, t1) = (self.tans[i], self.tans[i + 1]);
        let t = [t0[0] + (t1[0] - t0[0]) * u, t0[1] + (t1[1] - t0[1]) * u];
        let l = t[0].hypot(t[1]).max(1e-9);
        ([p0[0] + (p1[0] - p0[0]) * u, p0[1] + (p1[1] - p0[1]) * u], [t[0] / l, t[1] / l])
    }
}

/// Where a point along a piece is in 3D: round (a bangle, inside radius) or
/// on a cuff's line.
enum Shape {
    Round(f64),
    Oval(Line),
}

impl Shape {
    fn at(&self, s: f64, w: f64, h: f64) -> [f64; 3] {
        match self {
            Shape::Round(r) => at(s / r, r + h, w),
            Shape::Oval(line) => {
                let (p, t) = line.point(s);
                // Out from the inside: the line's direction turned a quarter.
                let o = [t[1], -t[0]];
                [p[0] + o[0] * h, p[1] + o[1] * h, w]
            }
        }
    }
    fn path(&self, sw: &[(f64, f64)], h: f64) -> Vec<[f64; 3]> {
        sw.iter().map(|&(s, w)| self.at(s, w, h)).collect()
    }
}

/// Thin wire coiled round a bundle from `s0` to `s1` (along the piece): the
/// bundle's middle at (`w0`, `h0`), reaching `ra` out and `rb` across.
#[allow(clippy::too_many_arguments)]
fn coil_strip(sh: &Shape, s0: f64, s1: f64, w0: f64, h0: f64, ra: f64, rb: f64, dc: f64) -> Vec<[f64; 3]> {
    let turns = ((s1 - s0).abs() / (1.1 * dc)).round().max(1.0);
    let n = (turns * 14.0) as usize;
    (0..=n)
        .map(|k| {
            let f = k as f64 / n as f64;
            let ph = f * turns * TAU;
            sh.at(s0 + (s1 - s0) * f, w0 + rb * ph.sin(), h0 + ra * ph.cos())
        })
        .collect()
}

/// The pieces of a path outside the beads it goes through (the wire inside
/// a bead is hidden).
fn outside_beads(p: &[[f64; 3]], beads: &[([f64; 3], f64, [u8; 3])]) -> Vec<Vec<[f64; 3]>> {
    let mut out = Vec::new();
    let mut cur: Vec<[f64; 3]> = Vec::new();
    for &q in p {
        if beads.iter().any(|&(c, r, _)| dist3(q, c) < r * 0.92) {
            if cur.len() > 1 {
                out.push(std::mem::take(&mut cur));
            }
            cur.clear();
        } else {
            cur.push(q);
        }
    }
    if cur.len() > 1 {
        out.push(cur);
    }
    out
}

/// How far across (half) the stone is at `x` along its width, from its
/// outline (0 past its ends).
fn half_across(outline: &[(f64, f64)], x: f64) -> f64 {
    let n = outline.len();
    let mut best = 0.0f64;
    for i in 0..n {
        let (a, b) = (outline[i], outline[(i + 1) % n]);
        if (a.0 - x) * (b.0 - x) <= 0.0 && (a.0 - b.0).abs() > 1e-9 {
            let t = (x - a.0) / (b.0 - a.0);
            best = best.max((a.1 + (b.1 - a.1) * t).abs());
        }
    }
    best
}

/// A turn of thin wire's length round a bundle reaching `ra` and `rb`.
fn coil_round(ra: f64, rb: f64) -> f64 {
    TAU * ((ra * ra + rb * rb) / 2.0).sqrt()
}

impl WireRing {
    pub fn wrist_mm(&self) -> f64 {
        self.wrist_in.clamp(5.0, 9.0) * 25.4
    }

    /// A bangle's inside diameter, mm: big enough to go over the hand (a
    /// sliding bangle opens, so it's made smaller).
    pub fn bangle_inside_mm(&self) -> f64 {
        self.wrist_mm() / PI
            + if self.style == RingStyle::SlidingBangle {
                8.0
            } else {
                14.0
            }
    }

    /// A cuff's inside: half its width and depth (an oval, as a wrist is),
    /// its length round and the gap at the back, mm.
    pub fn cuff_size(&self) -> (f64, f64, f64, f64) {
        let round = self.wrist_mm() + 10.0;
        let b = round / (PI * (3.0 * 2.3 - (4.9f64 * 4.3).sqrt()));
        (1.3 * b, b, round - GAP_MM, GAP_MM)
    }

    pub(crate) fn bracelet_size_text(&self) -> String {
        let w = fmt_size(self.wrist_in.clamp(5.0, 9.0));
        if self.style.is_cuff() {
            let (_, _, len, gap) = self.cuff_size();
            format!(
                "for a {w} in wrist: {:.0} mm ({:.1} in) long, a {:.0} mm (1 in) gap at the back",
                len,
                len / 25.4,
                gap
            )
        } else {
            let d = self.bangle_inside_mm();
            format!("for a {w} in wrist: {:.0} mm ({:.2} in) across inside", d, d / 25.4)
        }
    }

    /// Heavy wires side by side (or a woven cuff's rows).
    fn n_wires(&self) -> usize {
        (match self.style {
            RingStyle::BundledBangle => self.wires.clamp(2, 7),
            RingStyle::WovenCuff => self.wires.clamp(3, 6),
            RingStyle::StoneCuff => self.wires.clamp(3, 5),
            RingStyle::ScrollCuff => self.wires.clamp(2, 5),
            RingStyle::BraidedCuff => self.wires.clamp(1, 4),
            RingStyle::BraidedRing => self.wires.clamp(1, 3),
            RingStyle::TwistedBangle | RingStyle::BeadedCuff | RingStyle::CelticWeave | RingStyle::CelticCuff => 2,
            _ => 1,
        }) as usize
    }

    fn ct(&self) -> u32 {
        self.coil_turns.clamp(2, 12)
    }

    /// Where a stone cuff's stone sits: its back on the inner wires, at the top.
    pub(crate) fn cuff_stone_base(&self) -> f64 {
        let (_, b, _, _) = self.cuff_size();
        -(b + self.d() + 0.2)
    }

    fn stone_dims(&self) -> (f64, f64, f64) {
        let st = &self.stone;
        (
            st.width_mm.clamp(8.0, 25.0),
            st.height_mm.clamp(8.0, 30.0),
            st.thick_mm.clamp(1.0, 12.0),
        )
    }

    /// A beaded bangle's beads: how many, and the spacing.
    fn bangle_beads(&self) -> (usize, f64, f64, f64) {
        let br = self.bead_mm.clamp(3.0, 14.0) / 2.0;
        let rr = self.bangle_inside_mm() / 2.0 + br;
        let (a1, a2) = self.bangle_ends(rr);
        let (s0, s1) = (a1 * rr + 0.5, (TAU - a2) * rr - 0.5);
        let n = ((s1 - s0) / (2.0 * br + 0.3)).floor().max(1.0);
        (n as usize, s0, (s1 - s0) / n, br)
    }

    /// A beaded bangle: where the band starts (by the loop, right) and
    /// ends (by the hook, left), angles from the top.
    fn bangle_ends(&self, rr: f64) -> (f64, f64) {
        let d = self.d();
        let rl = 2.5f64.max(d * 1.8);
        let wrap = self.ct().min(8) as f64 * 1.1 * d;
        ((rl + wrap + 0.8) / rr, (rl + 2.4 + wrap + 0.8) / rr)
    }

    /// A beaded cuff's beads: how many and how far apart, and the frame's
    /// half width.
    fn cuff_beads(&self) -> (usize, f64, f64, f64) {
        let d = self.d();
        let br = self.bead_mm.clamp(3.0, 12.0) / 2.0;
        let w2 = br + d / 2.0 + 0.2;
        let (_, _, len, _) = self.cuff_size();
        let s_e = len / 2.0 - w2;
        let pitch = 2.0 * br + 2.5;
        let usable = 2.0 * (s_e - 3.0);
        let n = ((usable - 2.0 * br) / pitch).floor().max(0.0) as usize + 1;
        (n, pitch, br, w2)
    }

    /// The scroll-end cuff's spirals: outer and inner radius, gap per turn, turns.
    fn scrolls(&self) -> (f64, f64, f64, f64) {
        let d = self.d();
        let ro = self.spiral_mm.clamp(4.0, 14.0) / 2.0;
        let ri = d * 1.1;
        let pitch = 1.7 * d;
        (ro, ri, pitch, ((ro - ri) / pitch).max(1.0))
    }

    /// The metal of part `i` (0-2) of a braid or Celtic weave: all the shared
    /// metal unless Mix metals is on.
    pub fn part_metal(&self, metal: Metal, i: usize) -> Metal {
        if self.mixed && self.style.can_mix() {
            [metal, self.metal2, self.metal3][i.min(2)]
        } else {
            metal
        }
    }

    /// How far each twisted edge of a Celtic weave is from its middle.
    fn celtic_half_width(&self) -> f64 {
        let (d, dt) = (self.d(), gauge_mm(self.coil_gauge));
        (self.weave_mm.clamp(4.0, 40.0) / 2.0 - dt).max(1.5 * d)
    }

    /// How many loops a Celtic weave `len` long has: as set, or each loop a
    /// little longer than the weave is wide (a ring's a bit longer still,
    /// so they don't crowd round the finger). Round a ring, an even number,
    /// so each wire meets itself.
    fn loops_for(&self, len: f64, closed: bool) -> u32 {
        let wr = self.celtic_half_width();
        let n = if self.loops > 0 {
            self.loops as f64
        } else {
            (len / (2.0 * wr * if closed { 1.4 } else { 1.1 })).round()
        };
        if closed {
            ((n / 2.0).round() * 2.0).max(4.0) as u32
        } else {
            n.max(2.0) as u32
        }
    }

    /// How many loops this Celtic weave ring or cuff has (as set, or as picked
    /// to suit its width).
    pub fn celtic_loops(&self) -> u32 {
        if self.style == RingStyle::CelticWeave {
            self.loops_for(self.inside_mm() * PI, true)
        } else {
            let (_, _, len, _) = self.cuff_size();
            self.loops_for(len - 2.0, false)
        }
    }

    /// An open Celtic weave from `s0` to `s1` along the piece: the two wave
    /// wires, and the four strands of its two twisted edges, as (along,
    /// across, up). The waves cross over and under each other in turn, and
    /// each loop's tip tucks under an edge. `closed` (round a ring): the
    /// waves join up where the ends meet. `twist`: how far the edges are
    /// twisted (Show Me How), 0-1.
    #[allow(clippy::type_complexity)]
    fn celtic_paths(&self, s0: f64, s1: f64, closed: bool, twist: f64) -> (Vec<Vec<(f64, f64, f64)>>, Vec<Vec<(f64, f64, f64)>>) {
        let (d, dt) = (self.d(), gauge_mm(self.coil_gauge));
        let wr = self.celtic_half_width();
        let len = s1 - s0;
        let k = PI * self.loops_for(len, closed) as f64 / len;
        let c = 0.5 * d;
        let m = (len / 0.25).ceil() as usize;
        let along = |i: usize| s0 + len * i as f64 / m as f64;
        // A cuff's weave is gathered in towards its ends, where it's bound.
        let narrow = |s: f64| {
            if closed {
                1.0
            } else {
                0.15 + 0.85 * ease(((s - s0).min(s1 - s) - 2.0) / 16.0)
            }
        };
        // The edges are raised a wire's thickness, so the loops can pass under them.
        let hr = d + dt;
        // Each loop's tip goes out over an edge, round it and back under it.
        // The wave reaches just past the edge; out there it keeps a wire's
        // width from the edge's middle, on top going out and underneath
        // coming back, so it's half a turn round the edge.
        let over = dt + d / 2.0;
        let waves = [1.0, -1.0]
            .into_iter()
            .map(|sg| {
                (0..=m)
                    .map(|i| {
                        let s = along(i);
                        let x = k * (s - s0);
                        let edge = wr * narrow(s);
                        let w = sg * (edge + over) * x.sin();
                        let base = d / 2.0 + c * (1.0 + sg * x.cos());
                        // Going out towards the edge (+1) or coming back (-1).
                        let going_out = if x.sin() * x.cos() >= 0.0 { 1.0 } else { -1.0 };
                        let past = (w.abs() - edge).clamp(0.0, over);
                        let round = (over * over - past * past).max(0.0).sqrt();
                        let wrap = hr + going_out * round;
                        let near = ease((w.abs() - (edge - 2.5 * over)) / (2.5 * over));
                        (s, w, base + (wrap - base) * near)
                    })
                    .collect()
            })
            .collect();
        let tw = self.twist_mm.clamp(1.5, 8.0);
        let mut rails = Vec::new();
        for side in [1.0, -1.0] {
            for j in 0..2 {
                rails.push(
                    (0..=m)
                        .map(|i| {
                            let s = along(i);
                            let ph = TAU * (s - s0) / tw * twist.clamp(0.0, 1.0) + j as f64 * PI;
                            (s, side * wr * narrow(s) + dt / 2.0 * ph.cos(), hr + dt / 2.0 * ph.sin())
                        })
                        .collect(),
                );
            }
        }
        (waves, rails)
    }

    /// The bangle or cuff at `p`, in `metal`.
    pub(crate) fn bracelet_scene(&self, p: &RingProgress, metal: Metal, stone_mesh: Option<&StoneMesh>) -> Scene3d {
        let d = self.d();
        let dc = gauge_mm(self.coil_gauge);
        let rgb = metal.rgb();
        let mut tubes: Vec<Tube> = Vec::new();
        let mut beads: Vec<([f64; 3], f64, [u8; 3])> = Vec::new();
        let mut stone = StoneMesh::default();
        let push = |tubes: &mut Vec<Tube>, pts: Vec<[f64; 3]>, d: f64| {
            if pts.len() > 1 {
                tubes.push(Tube {
                    faces: vec![None; pts.len()],
                    pts,
                    d,
                    rgb,
                });
            }
        };
        let ct = self.ct() as f64;
        let bead_rgb = PRESETS.get(self.look).unwrap_or(&PRESETS[0]).colour;
        let cuff = self.style.is_cuff();
        // The Celtic weave ring: woven flat, then bent right round a ring mandrel.
        let ringy = matches!(self.style, RingStyle::CelticWeave | RingStyle::BraidedRing);
        let (a_in, b_in, len, _) = if ringy {
            let rr = self.inside_mm() / 2.0;
            (rr, rr, TAU * rr, 0.0)
        } else {
            self.cuff_size()
        };
        let half = len / 2.0;
        let r_in = if ringy { a_in } else { self.bangle_inside_mm() / 2.0 };
        let flat_made = cuff || ringy;
        let shape = if flat_made {
            Shape::Oval(Line::new(a_in, b_in, half + 2.0, p.bend.clamp(0.0, 1.0)))
        } else {
            Shape::Round(r_in)
        };
        let n = self.n_wires();
        let lane = |k: usize, n: usize| (k as f64 - (n as f64 - 1.0) / 2.0) * LANE * d;
        let mut top_extra = d;

        match self.style {
            RingStyle::BundledBangle => {
                let half_w = (n as f64 - 1.0) / 2.0 * LANE * d;
                let c = TAU * r_in;
                let u = ease(p.band);
                for k in 0..n {
                    let w = lane(k, n);
                    let pts: Vec<[f64; 3]> = (0..=720)
                        .map(|i| shape.at(0.4 + (c - 0.8) * i as f64 / 720.0, w, d / 2.0))
                        .collect();
                    let part = prefix3(&pts, u);
                    let t = if p.band < 1.0 { tail2(&part, 18.0) } else { vec![] };
                    push(&mut tubes, part, d);
                    push(&mut tubes, t, d);
                }
                let nb = self.bands.clamp(2, 8) as usize;
                for j in 0..nb {
                    let prog = if j == 0 {
                        p.coils
                    } else {
                        (p.more * (nb - 1) as f64 - (j - 1) as f64).clamp(0.0, 1.0)
                    };
                    if prog <= 0.0 {
                        continue;
                    }
                    let turns = if j == 0 { ct + 4.0 } else { ct };
                    let l = turns * 1.1 * dc;
                    let sc = j as f64 * c / nb as f64;
                    let pts = coil_strip(
                        &shape,
                        sc - l / 2.0,
                        sc + l / 2.0,
                        0.0,
                        d / 2.0,
                        d / 2.0 + dc / 2.0,
                        half_w + d / 2.0 + dc / 2.0,
                        dc,
                    );
                    push(&mut tubes, prefix3(&pts, prog), dc);
                }
            }
            RingStyle::TwistedBangle => {
                tubes.extend(self.twisted_pair(r_in + 1.05 * d, p, rgb));
                top_extra = 2.5 * d;
            }
            RingStyle::BeadedBangle => {
                let (nb, s0, step, br) = self.bangle_beads();
                let rr = r_in + br;
                let (a1, a2) = self.bangle_ends(rr);
                let rl = 2.5f64.max(d * 1.8);
                let cw = self.ct().min(8);
                let wrap = cw as f64 * 1.1 * d;
                let y = -rr;
                top_extra = 2.0 * br;
                // The loop, flat on top, and its end coiled round the wire below it.
                if p.top > 0.0 {
                    let stem0 = at(a1, rr, 0.0);
                    let mut lp: Vec<[f64; 3]> = (0..=8)
                        .map(|i| {
                            let f = i as f64 / 8.0;
                            [stem0[0] + (rl - stem0[0]) * f, stem0[1] + (y - stem0[1]) * f, 0.0]
                        })
                        .collect();
                    lp.extend((1..=48).map(|i| {
                        let t = TAU * i as f64 / 48.0;
                        [rl * t.cos(), y, rl * t.sin()]
                    }));
                    let u = (p.top / 0.5).min(1.0);
                    push(&mut tubes, prefix3(&lp, ease(u)), d);
                    if p.top > 0.5 {
                        let am = (rl + 0.5 + wrap / 2.0) / rr;
                        let c = coil3(at(am, rr, 0.0), along(am), out(am), [0.0, 0.0, 1.0], d, d, d, cw);
                        push(&mut tubes, prefix3(&c, (p.top - 0.5) / 0.5), d);
                    }
                }
                // The beaded band, round from the loop.
                let band: Vec<[f64; 3]> = {
                    let (sa, sb) = (a1 * rr, (TAU - a2) * rr);
                    let m = ((sb - sa) / 0.4) as usize;
                    (0..=m)
                        .map(|i| at((sa + (sb - sa) * i as f64 / m as f64) / rr, rr, 0.0))
                        .collect()
                };
                let u = ease(p.band);
                let part = prefix3(&band, u);
                let done = u * len3(&band);
                for i in 0..nb {
                    let s = s0 + step * (i as f64 + 0.5);
                    if p.band > 0.0 && s - a1 * rr + br <= done + 1e-6 {
                        beads.push((at(s / rr, rr, 0.0), br, bead_rgb));
                    }
                }
                let t = if p.band < 1.0 { tail2(&part, 20.0) } else { vec![] };
                for piece in outside_beads(&part, &beads) {
                    push(&mut tubes, piece, d);
                }
                push(&mut tubes, t, d);
                // The doubled hook, and its end coiled round the wire by the last bead.
                if p.coils > 0.0 {
                    let end = at(-a2, rr, 0.0);
                    let h = at(-(rl + 2.4) / rr, rr, 0.0);
                    let (hx, hy) = (h[0], h[1]);
                    let raw = vec![
                        end,
                        [(end[0] + hx) / 2.0, (end[1] + hy) / 2.0, 0.0],
                        h,
                        [hx - 0.4, hy - 2.2, 0.0],
                        [hx + 0.6, y - 4.0, 0.0],
                        [-0.8, y - 4.4, 0.0],
                        [0.4, y - 3.2, 0.0],
                        [0.3, y - 1.4, 0.0],
                        [0.0, y + 1.0, 0.0],
                    ];
                    let fwd = smooth3(&raw, 3);
                    let tip = *fwd.last().unwrap();
                    let mut hook = fwd.clone();
                    hook.extend((1..=6).map(|i| {
                        let th = PI * i as f64 / 6.0;
                        [tip[0], tip[1] + d / 2.0 * th.sin(), d / 2.0 * (1.0 - th.cos())]
                    }));
                    // Back along the hook beside itself, to its foot.
                    let foot = fwd.iter().position(|q| q[0] >= hx - 1e-9).unwrap_or(0);
                    hook.extend(fwd[foot..].iter().rev().map(|q| [q[0], q[1], d]));
                    let u = (p.coils / 0.6).min(1.0);
                    push(&mut tubes, prefix3(&hook, ease(u)), d);
                    if p.coils > 0.6 {
                        let am = -(a2 + (rl + 2.4) / rr) / 2.0;
                        let c = coil3(at(am, rr, 0.0), along(am), out(am), [0.0, 0.0, 1.0], d, d, d, cw);
                        push(&mut tubes, prefix3(&c, (p.coils - 0.6) / 0.4), d);
                    }
                }
            }
            RingStyle::SlidingBangle => {
                let rr = r_in + d / 2.0;
                let hz = LANE * d / 2.0;
                let ov = 10.0 / rr;
                let cw = self.ct().min(8);
                let cl = cw as f64 * 1.1 * d;
                let (a_s, a_e) = (-ov + cl / rr, TAU + ov - cl / rr);
                let m = ((a_e - a_s) * rr / 0.4) as usize;
                let pts: Vec<[f64; 3]> = (0..=m)
                    .map(|i| {
                        let a = a_s + (a_e - a_s) * i as f64 / m as f64;
                        let f = ((a - ov - 0.3) / (TAU - 2.0 * ov - 0.6)).clamp(0.0, 1.0);
                        at(a, rr, hz * (PI * f).cos())
                    })
                    .collect();
                let u = ease(p.band);
                let part = prefix3(&pts, u);
                let t = if p.band < 1.0 { tail2(&part, 20.0) } else { vec![] };
                push(&mut tubes, part, d);
                push(&mut tubes, t, d);
                if p.coils > 0.0 {
                    // Each end round the other wire: the start round the end's
                    // wire (behind), the end round the start's (in front).
                    for (ac, z) in [(-ov + cl / (2.0 * rr), -hz), (ov - cl / (2.0 * rr), hz)] {
                        let c = coil3(at(ac, rr, z), along(ac), out(ac), [0.0, 0.0, 1.0], d, d, d, cw);
                        push(&mut tubes, prefix3(&c, p.coils), d);
                    }
                }
            }
            RingStyle::WovenCuff => {
                let sp = d + 2.0 * dc + 0.15;
                let ru = sp / 2.0;
                let wk = |k: usize| (k as f64 - (n as f64 - 1.0) / 2.0) * sp;
                let h0 = d / 2.0;
                // The frame: one wire back and forth, U-turns at the ends.
                let mut frame: Vec<(f64, f64)> = Vec::new();
                for k in 0..n {
                    let dir = if k % 2 == 0 { 1.0 } else { -1.0 };
                    let s_end = half - ru;
                    let s_start = if k == 0 { -dir * (s_end + 1.0) } else { -dir * s_end };
                    let m = ((s_end - s_start * dir) / 0.5).ceil() as usize;
                    for i in 0..=m {
                        let s = s_start + dir * (s_end - s_start * dir) * i as f64 / m as f64;
                        frame.push((s, wk(k)));
                    }
                    if k + 1 < n {
                        let cw = (wk(k) + wk(k + 1)) / 2.0;
                        for i in 1..12 {
                            let th = -PI / 2.0 + PI * i as f64 / 12.0;
                            frame.push((dir * s_end + dir * ru * th.cos(), cw + ru * th.sin()));
                        }
                    }
                }
                push(&mut tubes, prefix3(&shape.path(&frame, h0), ease(p.band)), d);
                // The weave: once round each frame wire in turn, across and back.
                if p.coils > 0.0 {
                    let rr = (d + dc) / 2.0;
                    let pitch = dc * 1.15;
                    let (s_a, s_b) = (-(half - ru - 2.5), half - ru - 2.5);
                    let rows = ((s_b - s_a) / pitch) as usize;
                    let mut wv = Vec::with_capacity(rows * n * 11);
                    for r in 0..rows {
                        let sr = s_a + r as f64 * pitch;
                        let fwd = r % 2 == 0;
                        let dir = if fwd { 1.0 } else { -1.0 };
                        for j in 0..n {
                            let k = if fwd { j } else { n - 1 - j };
                            for q in 0..=10 {
                                let ph = q as f64 / 10.0 * TAU;
                                wv.push(shape.at(sr + pitch * q as f64 / 10.0, wk(k) + dir * rr * ph.sin(), h0 + rr * ph.cos()));
                            }
                        }
                    }
                    push(&mut tubes, prefix3(&wv, p.coils), dc);
                }
            }
            RingStyle::StoneCuff => {
                let (sw, _, th) = self.stone_dims();
                let edge = (0.3 * th).max(0.8).min(0.6 * th);
                let hb = d + 0.2;
                let hg = hb + edge * 0.5;
                let outline = self.stone.outline(240);
                let half_w = (n as f64 - 1.0) / 2.0 * LANE * d;
                top_extra = hb + th;
                let ds = 0.4;
                let m = (len / ds).ceil() as usize;
                let ss: Vec<f64> = (0..=m).map(|i| -half + len * i as f64 / m as f64).collect();
                // The outer wires' way round the stone (how far out, and up).
                let w0 = half_w;
                let raw: Vec<f64> = ss
                    .iter()
                    .map(|&s| {
                        let hz = half_across(&outline, s);
                        if hz > 0.0 {
                            w0.max(hz + d / 2.0 + 0.15)
                        } else {
                            w0
                        }
                    })
                    .collect();
                let wide: Vec<f64> = (0..raw.len())
                    .map(|i| {
                        let (a, b) = (i.saturating_sub(2), (i + 2).min(raw.len() - 1));
                        raw[a..=b].iter().cloned().fold(0.0, f64::max)
                    })
                    .collect();
                let mut sm = wide;
                for _ in 0..2 {
                    sm = (0..sm.len())
                        .map(|i| {
                            let (a, b) = (i.saturating_sub(3), (i + 3).min(sm.len() - 1));
                            sm[a..=b].iter().sum::<f64>() / (b - a + 1) as f64
                        })
                        .collect();
                }
                let lift: Vec<f64> = sm.iter().map(|&w| ease((w - w0) / 1.2)).collect();
                // Laid side by side first, then the outer two spread.
                let u = ease(p.band / 0.6);
                let spread = ease((p.band - 0.6) / 0.4);
                for k in 0..n {
                    let wl = lane(k, n);
                    let outer = k == 0 || k == n - 1;
                    let pts: Vec<[f64; 3]> = ss
                        .iter()
                        .enumerate()
                        .map(|(i, &s)| {
                            if outer {
                                let f = spread;
                                let w = wl.signum() * (w0 + (sm[i] - w0) * f);
                                shape.at(s, w, d / 2.0 + (hg - d / 2.0) * lift[i] * f)
                            } else {
                                shape.at(s, wl, d / 2.0)
                            }
                        })
                        .collect();
                    push(&mut tubes, prefix3(&pts, u), d);
                }
                let outer_at = |s: f64| {
                    let f = ((s + half) / ds).clamp(0.0, m as f64);
                    let i = (f as usize).min(m);
                    (sm[i], d / 2.0 + (hg - d / 2.0) * lift[i])
                };
                // Bands of thin wire beside the stone and near the ends.
                if p.coils > 0.0 {
                    let l = ct * 1.1 * dc;
                    let places = [
                        -(half - 3.0 - l / 2.0),
                        -(sw / 2.0 + 3.5 + l / 2.0),
                        sw / 2.0 + 3.5 + l / 2.0,
                        half - 3.0 - l / 2.0,
                    ];
                    for (j, &sc) in places.iter().enumerate() {
                        let prog = (p.coils * 4.0 - j as f64).clamp(0.0, 1.0);
                        if prog > 0.0 {
                            let pts = coil_strip(
                                &shape,
                                sc - l / 2.0,
                                sc + l / 2.0,
                                0.0,
                                d / 2.0,
                                d / 2.0 + dc / 2.0,
                                half_w + d / 2.0 + dc / 2.0,
                                dc,
                            );
                            push(&mut tubes, prefix3(&pts, prog), dc);
                        }
                    }
                }
                // The stone, and thin wire over each end of it.
                if p.top > 0.0 {
                    stone = stone_mesh.cloned().unwrap_or_default();
                    let body = Body::new(&self.stone);
                    for (e, sb) in [(0, sw / 2.0 - 1.6), (1, -(sw / 2.0 - 1.6))] {
                        let (wo, ho) = outer_at(sb);
                        let ra = (d + dc) / 2.0;
                        let mut bar = coil_strip(&shape, sb - 1.6 * dc, sb, -wo, ho, ra, ra, dc);
                        let over: Vec<[f64; 3]> = (0..=40)
                            .map(|j| {
                                let w = -wo + 2.0 * wo * j as f64 / 40.0;
                                let hh = body.dome(sb, w).map_or(ho + ra, |hd| hb + hd + dc / 2.0);
                                shape.at(sb, w, hh.max(ho + ra * 0.8))
                            })
                            .collect();
                        bar.extend(smooth3(&over, 2));
                        bar.extend(coil_strip(&shape, sb, sb + 1.6 * dc, wo, ho, ra, ra, dc).into_iter().skip(1));
                        let prog = (p.top * 2.0 - e as f64).clamp(0.0, 1.0);
                        if prog > 0.0 {
                            push(&mut tubes, prefix3(&bar, prog), dc);
                        }
                    }
                }
            }
            RingStyle::ScrollCuff => {
                let (ro, ri, pitch, turns) = self.scrolls();
                let half_w = (n as f64 - 1.0) / 2.0 * LANE * d;
                let sp_w = 2.0 * ro + 2.5 * d;
                let s_c = half - ro;
                let fan_len = 14.0;
                let s_f = s_c - fan_len;
                let fan = ease(p.spiral / 0.3);
                let roll = ease((p.spiral - 0.3) / 0.7);
                let spiral_len = PI * (ro + ri) * turns + pitch;
                let h0 = d / 2.0;
                let u = ease(p.band);
                for k in 0..n {
                    let wl = lane(k, n);
                    let ck = (k as f64 - (n as f64 - 1.0) / 2.0) * sp_w;
                    // All rolled the same way, so each wire comes in clear of the others.
                    let sg = 1.0;
                    let arrive = ck + sg * ro;
                    // One half, from the middle out to the spiral's middle.
                    let m = (s_c / 0.4).ceil() as usize;
                    let mut right: Vec<[f64; 3]> = (0..=m)
                        .map(|i| {
                            let s = s_c * i as f64 / m as f64;
                            let f = fan * ease((s - s_f) / fan_len);
                            shape.at(s, wl + (arrive - wl) * f, h0)
                        })
                        .collect();
                    let q = (turns * 60.0) as usize;
                    let spiral: Vec<[f64; 3]> = (1..=q)
                        .map(|i| {
                            let t = turns * TAU * i as f64 / q as f64;
                            let r = ro - (ro - ri) * t / (turns * TAU);
                            let psi = sg * (PI / 2.0 - t);
                            shape.at(s_c + r * psi.cos(), ck + r * psi.sin(), h0)
                        })
                        .collect();
                    if roll > 0.0 {
                        let mut sp = vec![*right.last().unwrap()];
                        sp.extend(spiral);
                        right.extend(prefix3(&sp, roll).into_iter().skip(1));
                    }
                    if roll < 1.0 {
                        let t = tail2(&right, spiral_len * (1.0 - roll));
                        right.extend(t.into_iter().skip(1));
                    }
                    // The other half is its mirror image (s turned round).
                    let mirror = |q: [f64; 3]| {
                        // Mirror in the upright plane through the top: x turned round.
                        [-q[0], q[1], q[2]]
                    };
                    let mut whole: Vec<[f64; 3]> = right.iter().rev().map(|&q| mirror(q)).collect();
                    whole.extend(right.into_iter().skip(1));
                    push(&mut tubes, prefix3(&whole, u), d);
                }
                if p.coils > 0.0 {
                    let l = ct * 1.1 * dc;
                    let side = s_f - l / 2.0 - 1.5;
                    for (j, sc) in [0.0, -side, side].into_iter().enumerate() {
                        let prog = (p.coils * 3.0 - j as f64).clamp(0.0, 1.0);
                        if prog > 0.0 {
                            let pts = coil_strip(
                                &shape,
                                sc - l / 2.0,
                                sc + l / 2.0,
                                0.0,
                                h0,
                                d / 2.0 + dc / 2.0,
                                half_w + d / 2.0 + dc / 2.0,
                                dc,
                            );
                            push(&mut tubes, prefix3(&pts, prog), dc);
                        }
                    }
                }
            }
            RingStyle::BeadedCuff => {
                let (nb, bp, br, w2) = self.cuff_beads();
                let hc = br;
                let s_e = half - w2;
                top_extra = 2.0 * br;
                // The frame: a long narrow loop, the ends meeting in the middle of one side.
                let mut frame: Vec<(f64, f64)> = Vec::new();
                let line = |frame: &mut Vec<(f64, f64)>, s0: f64, s1: f64, w: f64| {
                    let m = ((s1 - s0).abs() / 0.5).ceil() as usize;
                    for i in 0..=m {
                        frame.push((s0 + (s1 - s0) * i as f64 / m as f64, w));
                    }
                };
                line(&mut frame, 0.0, s_e, -w2);
                frame.extend((1..18).map(|i| {
                    let th = -PI / 2.0 + PI * i as f64 / 18.0;
                    (s_e + w2 * th.cos(), w2 * th.sin())
                }));
                line(&mut frame, s_e, -s_e, w2);
                frame.extend((1..18).map(|i| {
                    let th = PI / 2.0 + PI * i as f64 / 18.0;
                    (-s_e + w2 * th.cos(), w2 * th.sin())
                }));
                line(&mut frame, -s_e, -0.6, -w2);
                push(&mut tubes, prefix3(&shape.path(&frame, hc), ease(p.band)), d);
                // The beads, and the thin wire through each and along the sides.
                if p.coils > 0.0 {
                    let rr = (d + dc) / 2.0;
                    let s_i = |i: usize| -(nb as f64 - 1.0) / 2.0 * bp + i as f64 * bp;
                    let mut cur = -1.0;
                    let mut wv = coil_strip(&shape, s_i(0) - 3.0, s_i(0), cur * w2, hc, rr, rr, dc);
                    let mut cross = Vec::with_capacity(nb);
                    for i in 0..nb {
                        let s = s_i(i);
                        cross.push(len3(&wv));
                        wv.extend((1..=10).map(|j| shape.at(s, cur * w2 * (1.0 - 2.0 * j as f64 / 10.0), hc + rr)));
                        cur = -cur;
                        let s_next = if i + 1 < nb { s_i(i + 1) } else { s + 3.0 };
                        wv.extend(
                            coil_strip(&shape, s, s_next, cur * w2, hc, rr, rr, dc)
                                .into_iter()
                                .skip(1),
                        );
                    }
                    let total = len3(&wv);
                    let done = total * p.coils;
                    for (i, &c) in cross.iter().enumerate() {
                        if c <= done {
                            beads.push((shape.at(s_i(i), 0.0, hc), br, bead_rgb));
                        }
                    }
                    for piece in outside_beads(&prefix3(&wv, p.coils), &beads) {
                        push(&mut tubes, piece, dc);
                    }
                }
            }
            RingStyle::CelticWeave | RingStyle::CelticCuff => {
                // The weave runs right round a ring; a cuff's stops short of its
                // ends, where it's bound.
                let (s0, s1) = if ringy { (-half, half) } else { (-(half - 1.0), half - 1.0) };
                let (waves, rails) = self.celtic_paths(s0, s1, self.style == RingStyle::CelticWeave, p.twist);
                let dt = gauge_mm(self.coil_gauge);
                top_extra = 1.5 * d + 2.0 * dt;
                let paint = |tubes: &mut Vec<Tube>, pts: Vec<[f64; 3]>, d: f64, part: usize| {
                    if pts.len() > 1 {
                        tubes.push(Tube {
                            faces: vec![None; pts.len()],
                            pts,
                            d,
                            rgb: self.part_metal(metal, part).rgb(),
                        });
                    }
                };
                for r in &rails {
                    let pts: Vec<[f64; 3]> = r.iter().map(|&(s, w, h)| shape.at(s, w, h)).collect();
                    paint(&mut tubes, pts, dt, 2);
                }
                for (i, wv) in waves.iter().enumerate() {
                    let pts: Vec<[f64; 3]> = wv.iter().map(|&(s, w, h)| shape.at(s, w, h)).collect();
                    paint(&mut tubes, prefix3(&pts, p.coils), d, i);
                }
                if self.style == RingStyle::CelticCuff && p.top > 0.0 {
                    let l = ct * 1.1 * dc;
                    let wr = self.celtic_half_width() * (0.15 + 0.85 * ease((l + 1.0 - 2.0) / 16.0));
                    for (j, sc) in [-(half - 2.0 - l / 2.0), half - 2.0 - l / 2.0].into_iter().enumerate() {
                        let prog = (p.top * 2.0 - j as f64).clamp(0.0, 1.0);
                        if prog > 0.0 {
                            let hr = 1.5 * d + dt;
                            let pts = coil_strip(
                                &shape,
                                sc - l / 2.0,
                                sc + l / 2.0,
                                0.0,
                                (hr + d / 2.0) / 2.0 + dt / 2.0,
                                (hr + dt) / 2.0 + dc / 2.0,
                                wr + dt + dc / 2.0,
                                dc,
                            );
                            paint(&mut tubes, prefix3(&pts, prog), dc, 2);
                        }
                    }
                }
            }
            RingStyle::BraidedCuff | RingStyle::BraidedRing => {
                let m = self.n_wires();
                let rw = (m as f64 - 1.0) * LANE * d;
                let amp = (rw + d) * 1.15;
                let bb = 0.65 * d;
                // Round a ring, each strand must come back to meet itself.
                let k = if ringy {
                    TAU * (0.85 / amp * len / TAU).round().max(1.0) / len
                } else {
                    0.85 / amp
                };
                let h0 = d / 2.0 + bb;
                // A cuff's strands are gathered together at the ends, under the bands.
                let gather = |s: f64| {
                    if ringy {
                        1.0
                    } else {
                        0.25 + 0.75 * ease((half - 4.0 - s.abs()) / 12.0)
                    }
                };
                top_extra = h0 + bb + d;
                let steps = (len / 0.3).ceil() as usize;
                let u = ease(p.band);
                for i in 0..3 {
                    for j in 0..m {
                        let o = (j as f64 - (m as f64 - 1.0) / 2.0) * LANE * d;
                        let pts: Vec<[f64; 3]> = (0..=steps)
                            .map(|q| {
                                let s = -half + len * q as f64 / steps as f64;
                                let a = amp * gather(s);
                                let ph = k * s + TAU * i as f64 / 3.0;
                                let (w, dw) = (a * ph.sin(), a * k * ph.cos());
                                let nn = (1.0 + dw * dw).sqrt();
                                shape.at(s - o * dw / nn, w + o / nn, h0 + bb * (2.0 * ph).sin())
                            })
                            .collect();
                        let pts = prefix3(&pts, u);
                        if pts.len() > 1 {
                            tubes.push(Tube {
                                faces: vec![None; pts.len()],
                                pts,
                                d,
                                rgb: self.part_metal(metal, i).rgb(),
                            });
                        }
                    }
                }
                if ringy && p.coils > 0.0 {
                    // One band over the join underneath, half each side of it.
                    let l = ct * 1.1 * dc;
                    let (ra, rb) = (bb + d / 2.0 + dc / 2.0, amp + (rw + d) / 2.0 + dc / 2.0);
                    let mut band = coil_strip(&shape, half - l / 2.0, half, 0.0, h0, ra, rb, dc);
                    let rest = coil_strip(&shape, -half, -half + l / 2.0, 0.0, h0, ra, rb, dc);
                    // (Each half starts on top, where the other stops.)
                    let n1 = band.len();
                    let total = n1 + rest.len();
                    let shown = ((total as f64) * p.coils).round() as usize;
                    band.truncate(shown.min(n1));
                    push(&mut tubes, band, dc);
                    if shown > n1 {
                        push(&mut tubes, rest.into_iter().take(shown - n1).collect(), dc);
                    }
                }
                if !ringy && p.coils > 0.0 {
                    let l = ct * 1.1 * dc;
                    for (j, sc) in [-(half - 2.5 - l / 2.0), half - 2.5 - l / 2.0].into_iter().enumerate() {
                        let prog = (p.coils * 2.0 - j as f64).clamp(0.0, 1.0);
                        if prog > 0.0 {
                            let pts = coil_strip(
                                &shape,
                                sc - l / 2.0,
                                sc + l / 2.0,
                                0.0,
                                h0,
                                bb + d / 2.0 + dc / 2.0,
                                amp * gather(sc) + (rw + d) / 2.0 + dc / 2.0,
                                dc,
                            );
                            push(&mut tubes, prefix3(&pts, prog), dc);
                        }
                    }
                }
            }
            _ => {}
        }

        // A ring turned round on the mandrel: half a turn about its middle.
        if ringy && p.roll > 0.0 {
            let th = PI * ease(p.roll);
            let (c, sn) = (th.cos(), th.sin());
            for t in tubes.iter_mut() {
                for q in t.pts.iter_mut() {
                    *q = [q[0] * c - q[1] * sn, q[0] * sn + q[1] * c, q[2]];
                }
            }
        }
        if p.mandrel {
            if flat_made {
                add_mandrel(&mut stone, a_in - 0.1, b_in - 0.1, MANDREL_HALF);
            } else {
                add_mandrel(&mut stone, r_in - 0.1, r_in - 0.1, MANDREL_HALF);
            }
        }
        // How far it reaches (an animation keeps one size; a cuff's is
        // bigger while it's flat).
        let reach = if flat_made {
            let bent = (a_in.max(b_in + top_extra) + 6.0).max(a_in.hypot(MANDREL_HALF) + 3.0);
            // Show Me How looks at the flat strip from one side, which makes it
            // look shorter (the animation's view turns it 0.55 rad).
            let flat = ((half + 3.0) * 0.55f64.cos() + 3.0).max(b_in + top_extra + 4.0);
            flat + (bent - flat) * ease(p.bend)
        } else {
            (r_in + top_extra + 6.0).max(r_in.hypot(MANDREL_HALF) + 3.0)
        };
        Scene3d {
            stone,
            tubes,
            bead: None,
            beads,
            centre: [0.0, 0.0, 0.0],
            shell: [r_in, r_in, 6.0, 0.0],
            fit_radius: p.fixed.then_some(reach),
            depth_only: true,
        }
    }

    /// Wire to cut: (heavy wire mm in all, how many pieces, thin wire mm).
    pub(crate) fn bracelet_wire(&self) -> (f64, f64) {
        let (h, _, thin) = self.bracelet_cuts();
        (h, thin)
    }

    fn bracelet_cuts(&self) -> (f64, usize, f64) {
        let d = self.d();
        let dc = gauge_mm(self.coil_gauge);
        let n = self.n_wires();
        let ct = self.ct() as f64;
        let r_in = self.bangle_inside_mm() / 2.0;
        let (_, _, len, _) = self.cuff_size();
        match self.style {
            RingStyle::BundledBangle => {
                let half_w = (n as f64 - 1.0) / 2.0 * LANE * d;
                let each = TAU * (r_in + d / 2.0) + 20.0;
                let nb = self.bands.clamp(2, 8) as f64;
                let turn = coil_round(d / 2.0 + dc / 2.0, half_w + d / 2.0 + dc / 2.0);
                let thin = (nb * ct + 4.0) * turn + nb * 40.0;
                (each * n as f64, n, thin)
            }
            RingStyle::TwistedBangle => {
                let r = r_in + 1.05 * d;
                let k = (12.0 / r).min(1.0);
                let each = (TAU * r + 0.75 * k * r + ct * coil_round(d * 1.6, d * 1.6)) * twist_factor(d, self.twist_mm) + 25.0;
                (2.0 * each, 2, 0.0)
            }
            RingStyle::BeadedBangle => {
                let (_, _, _, br) = self.bangle_beads();
                let rr = r_in + br;
                let rl = 2.5f64.max(d * 1.8);
                let cw = self.ct().min(8) as f64;
                let w = TAU * rr + TAU * rl + 2.0 * cw * coil_round(d, d) + 30.0 + 25.0;
                (w, 1, 0.0)
            }
            RingStyle::SlidingBangle => {
                let rr = r_in + d / 2.0;
                let cw = self.ct().min(8) as f64;
                (TAU * rr + 20.0 + 2.0 * cw * coil_round(d, d) + 30.0, 1, 0.0)
            }
            RingStyle::WovenCuff => {
                let sp = d + 2.0 * dc + 0.15;
                let ru = sp / 2.0;
                let frame = n as f64 * (len - 2.0 * ru) + (n as f64 - 1.0) * PI * ru + 25.0;
                let rr = (d + dc) / 2.0;
                let pitch = dc * 1.15;
                let rows = (len - 2.0 * ru - 5.0) / pitch;
                let thin = rows * (n as f64 * TAU * rr + (n as f64 - 1.0) * sp + pitch) + 150.0;
                (frame, 1, thin)
            }
            RingStyle::StoneCuff => {
                let (sw, sh, th) = self.stone_dims();
                let half_w = (n as f64 - 1.0) / 2.0 * LANE * d;
                let each = len + sh * 0.6 + 6.0;
                let turn = coil_round(d / 2.0 + dc / 2.0, half_w + d / 2.0 + dc / 2.0);
                let thin = 4.0 * (ct * turn + 40.0) + 2.0 * (sh + 2.0 * th + 30.0);
                let _ = sw;
                (each * n as f64, n, thin)
            }
            RingStyle::ScrollCuff => {
                let (ro, ri, pitch, turns) = self.scrolls();
                let half_w = (n as f64 - 1.0) / 2.0 * LANE * d;
                let spiral = PI * (ro + ri) * turns + pitch;
                let each = 2.0 * (len / 2.0 - ro + spiral) + 16.0;
                let turn = coil_round(d / 2.0 + dc / 2.0, half_w + d / 2.0 + dc / 2.0);
                (each * n as f64, n, 3.0 * (ct * turn + 40.0))
            }
            RingStyle::BeadedCuff => {
                let (nb, bp, _, w2) = self.cuff_beads();
                let s_e = len / 2.0 - w2;
                let frame = 4.0 * s_e + TAU * w2 + 20.0;
                let rr = (d + dc) / 2.0;
                let along = (nb as f64 - 1.0) * bp + 6.0;
                let thin = nb as f64 * 2.0 * w2 + along / (1.1 * dc) * TAU * rr + 80.0;
                (frame, 1, thin)
            }
            RingStyle::CelticWeave | RingStyle::CelticCuff | RingStyle::BraidedCuff | RingStyle::BraidedRing => {
                // Measured from the finished piece.
                let sc = self.bracelet_scene(&RingProgress::done(), Metal::Copper, None);
                let (mut heavy, mut thin) = (0.0, 0.0);
                for t in &sc.tubes {
                    if (t.d - d).abs() < 1e-9 {
                        heavy += len3(&t.pts);
                    } else {
                        thin += len3(&t.pts);
                    }
                }
                let pieces = if matches!(self.style, RingStyle::BraidedCuff | RingStyle::BraidedRing) {
                    3 * n
                } else {
                    2
                };
                // Something to hold, each piece and each strand of the edges.
                heavy += pieces as f64 * 20.0;
                thin += match self.style {
                    RingStyle::CelticWeave => 4.0 * 15.0,
                    RingStyle::CelticCuff => 4.0 * 15.0 + 2.0 * 30.0,
                    RingStyle::BraidedRing => 30.0,
                    _ => 2.0 * 30.0,
                };
                (heavy, pieces, thin)
            }
            _ => (0.0, 1, 0.0),
        }
    }

    /// How many beads (beaded bangle and cuff).
    pub fn bracelet_bead_count(&self) -> usize {
        match self.style {
            RingStyle::BeadedBangle => self.bangle_beads().0,
            RingStyle::BeadedCuff => self.cuff_beads().0,
            _ => 0,
        }
    }

    /// What to buy, cut and do.
    pub(crate) fn bracelet_report(&self, metal: Metal) -> WireReport {
        let mut r = WireReport::default();
        let (heavy, pieces, thin) = self.bracelet_cuts();
        let mm = |v: f64| {
            let s = format!("{v:.1}");
            s.trim_end_matches(".0").to_string()
        };
        r.summary.push(format!("{}: {}", self.style.label(), self.size_text()));
        // Each part's own metal (Mix metals): the heavy wire shared out between
        // the braid's strands or the two wave wires; a weave's thin wire is its edges'.
        let mix = self.mixed && self.style.can_mix();
        let braid = matches!(self.style, RingStyle::BraidedRing | RingStyle::BraidedCuff);
        let mut heavy_by: Vec<(Metal, f64, usize)> = Vec::new();
        let add = |list: &mut Vec<(Metal, f64, usize)>, m: Metal, mm_: f64, n: usize| match list.iter_mut().find(|e| e.0 == m) {
            Some(e) => {
                e.1 += mm_;
                e.2 += n;
            }
            None => list.push((m, mm_, n)),
        };
        if mix {
            let parts = if braid { 3 } else { 2 };
            for i in 0..parts {
                add(&mut heavy_by, self.part_metal(metal, i), heavy / parts as f64, pieces / parts);
            }
        } else {
            add(&mut heavy_by, metal, heavy, pieces);
        }
        let thin_metal = if mix && !braid { self.metal3 } else { metal };
        let names: Vec<String> = heavy_by.iter().map(|e| format!("{:.1} in of {}", e.1 / 25.4, e.0.in_text())).collect();
        let joined = match names.len() {
            1 => names[0].clone(),
            n => format!("{} and {}", names[..n - 1].join(", "), names[n - 1]),
        };
        r.summary.push(format!(
            "Wire: {} ga round (half hard): {}{}",
            self.gauge,
            joined,
            if thin > 0.0 {
                format!(". {} ga (dead soft): {:.1} in of {}", self.coil_gauge, thin / 25.4, thin_metal.in_text())
            } else {
                String::new()
            }
        ));
        r.summary.push(match self.style {
            RingStyle::CelticWeave | RingStyle::BraidedRing => "A woven band is wider than a plain one, so it fits tighter: for a comfortable fit, make it a quarter to a half size bigger. You need a ring mandrel.".into(),
            RingStyle::SlidingBangle => "It slides open to go over the hand, and closes smaller on the wrist. You need a bangle mandrel (or a round jar the right size).".into(),
            s if s.is_bangle() => format!(
                "A bangle has to go over the hand: fold your thumb in and measure round your hand at the knuckles. This one is {:.0} mm ({:.1} in) round inside; if your hand is bigger, pick a bigger wrist size. You need a bangle mandrel (or a round jar the right size).",
                PI * self.bangle_inside_mm(),
                PI * self.bangle_inside_mm() / 25.4
            ),
            _ => "A cuff goes on sideways, through the gap at the back. Bend it to fit gently, from the sides, and don't open and close it more than you need to. You need an oval bracelet mandrel.".into(),
        });
        if self.style == RingStyle::WovenCuff {
            r.summary.push("Weave with about 1 m (40 in) of thin wire at a time, joining on more as you go.".into());
        }
        r.wire_inches = (heavy + thin) / 25.4;
        for e in &heavy_by {
            r.items.push((
                (e.1 / 25.4).ceil() as usize,
                format!("Wire {}ga {} half-hard round (inches)", self.gauge, e.0.key()),
            ));
        }
        if thin > 0.0 {
            r.items.push((
                (thin / 25.4).ceil() as usize,
                format!("Wire {}ga {} dead-soft round (inches)", self.coil_gauge, thin_metal.key()),
            ));
        }
        let beads = self.bracelet_bead_count();
        if beads > 0 {
            let p = PRESETS.get(self.look).unwrap_or(&PRESETS[0]);
            r.items.push((beads, format!("{} {}mm round bead", p.name, mm(self.bead_mm))));
        }
        if self.style == RingStyle::StoneCuff {
            r.items.push((
                1,
                format!(
                    "Cabochon {} {}x{}mm {}",
                    self.stone.shape.key(),
                    mm(self.stone.width_mm),
                    mm(self.stone.height_mm),
                    self.stone.look_name()
                ),
            ));
        }
        let each = heavy / pieces as f64;
        for e in &heavy_by {
            r.cut_list.push(format!(
                "Cut {} x {:.2} in ({:.0} mm) of {} ga{}",
                e.2,
                each / 25.4,
                each,
                self.gauge,
                if mix { format!(" {}", e.0.in_text()) } else { String::new() }
            ));
        }
        if thin > 0.0 {
            r.cut_list.push(format!(
                "Thin wire: {:.1} in ({:.0} mm) of {} ga{} in all",
                thin / 25.4,
                thin,
                self.coil_gauge,
                if mix { format!(" {}", thin_metal.in_text()) } else { String::new() }
            ));
        }
        let (_, _, len, gap) = self.cuff_size();
        let wid = match self.style {
            RingStyle::BeadedCuff => 2.0 * self.cuff_beads().3,
            _ => 0.0,
        };
        // A braid: three strands, each of one or more wires side by side.
        let nw = self.n_wires();
        let (braid_cut, braid_tape) = if nw == 1 {
            (
                "3 wires, one for each strand of the plait,".to_string(),
                "Tape the three wires together at one end, side by side.".to_string(),
            )
        } else {
            (
                format!("{} wires: three strands of {nw} wires each,", 3 * nw),
                format!(
                    "Tape the {} wires together at one end in three strands of {nw} wires each, each strand's wires lying flat side by side.",
                    3 * nw
                ),
            )
        };
        for (_, text, _) in self.bracelet_stages() {
            let t = text
                .replace("{n}", &self.n_wires().to_string())
                .replace("{size}", &fmt_size(self.size))
                .replace("{width}", &format!("{} mm", mm(self.weave_mm)))
                .replace("{loops}", &self.celtic_loops().to_string())
                .replace("{braid_cut}", &braid_cut)
                .replace("{braid_tape}", &braid_tape)
                .replace("{ct2}", &(self.ct() + 4).to_string())
                .replace("{ct}", &self.ct().min(if self.style.is_bangle() && self.style != RingStyle::BundledBangle && self.style != RingStyle::TwistedBangle { 8 } else { 12 }).to_string())
                .replace("{more}", &(self.bands.clamp(2, 8) - 1).to_string())
                .replace("{tw}", &mm(self.twist_mm))
                .replace("{tw_note}", &twist_note(self.d(), self.twist_mm))
                .replace("{beads}", &beads.to_string())
                .replace("{len}", &format!("{:.0} mm ({:.1} in)", len, len / 25.4))
                .replace("{gap}", &format!("{:.0} mm (1 in)", gap))
                .replace("{wid}", &format!("{:.0} mm", wid));
            let k = r.steps.len() + 1;
            r.steps.push(format!("{k}. {t}"));
        }
        r
    }

    /// Show Me How's steps: how long, the words, and what moves on.
    pub(crate) fn bracelet_stages(&self) -> Vec<(f64, &'static str, Part)> {
        let cut = (2.5, "Cut the wire as in the cut list and straighten it.", Part::Cut);
        let cut_n = (
            2.5,
            "Cut {n} pieces of the heavy wire as in the cut list and straighten them.",
            Part::Cut,
        );
        let bangle_done = (
            5.0,
            "Slide it off the mandrel. Put it back and tap it all round with a rawhide or nylon mallet to harden it and make it round. File any sharp ends and press the coil ends in.",
            Part::Done,
        );
        let cuff_done = (
            5.0,
            "Slide it off the mandrel and tap the wire (not the stone or beads) with a rawhide or nylon mallet to harden it. Leave the gap of about {gap} at the back: to put it on, turn it sideways and slip the wrist through the gap, then squeeze it gently to fit.",
            Part::Done,
        );
        match self.style {
            RingStyle::BundledBangle => vec![
                cut_n,
                (6.0, "Tape the {n} wires together side by side at one end. Bend them round the bangle mandrel together, so the ends meet at the top, and tape them there.", Part::Band),
                (5.0, "Take the tape off the join and coil thin wire tightly round all the wires over it, {ct2} turns, covering the ends. Trim the thin wire on the inside and press its ends in.", Part::Coils),
                (6.0, "Add {more} more bands of {ct} turns, spaced evenly round the bangle.", Part::More),
                bangle_done,
            ],
            RingStyle::TwistedBangle => vec![
                (2.5, "Cut two pieces of wire as in the cut list and straighten them.", Part::Cut),
                (5.0, "Hold the two wires together at one end (in a vise or pin vise) and twist them evenly, about one twist every {tw} mm.{tw_note}", Part::Twist),
                (6.0, "Bend the twisted wire round the bangle mandrel, so the ends overlap at the top.", Part::Band),
                (6.0, "Coil each end {ct} times round the band on the other side of the overlap. Trim the ends on the inside and press them in.", Part::Coils),
                (1.5, "The join sits at the top of the bangle.", Part::Pause),
                bangle_done,
            ],
            RingStyle::BeadedBangle => vec![
                cut,
                (4.0, "Make a loop at one end with round-nose pliers, lying flat, and coil the end {ct} times round the wire below it.", Part::Top),
                (8.0, "Thread on the {beads} beads. Bend the beaded wire round the bangle mandrel, the loop at the top.", Part::Band),
                (6.0, "Bend the last 25 mm back on itself to make a doubled hook that reaches the loop, and coil the end {ct} times round the wire beside the last bead, so the beads can't slide off.", Part::Coils),
                (1.5, "Hook it through the loop to close it.", Part::Pause),
                (5.0, "Slide it off the mandrel. Close the hook a little with chain-nose pliers so it holds the loop, and file the end smooth.", Part::Done),
            ],
            RingStyle::SlidingBangle => vec![
                cut,
                (6.0, "Bend the wire round the bangle mandrel one and a bit times, so the two ends lie side by side across the top.", Part::Band),
                (6.0, "Coil each end {ct} times round the other wire (not round its own), loosely enough to slide. Trim the ends and press them in.", Part::Coils),
                (2.0, "Pull the two sides apart: the coils slide, and the bangle opens to go over the hand. Push them back together on the wrist.", Part::Pause),
                bangle_done,
            ],
            RingStyle::WovenCuff => vec![
                (2.5, "Cut the frame wire and the weaving wire as in the cut list. Straighten the frame wire.", Part::Cut),
                (6.0, "Bend the frame wire back and forth into {n} straight rows side by side, {len} long, with tight U-turns at the ends.", Part::Band),
                (12.0, "Tape the weaving wire to the frame near one end. Wrap it once round each frame wire in turn, across the frame and back again, each row pressed against the last, all along. Tuck the ends under the weave.", Part::Coils),
                (6.0, "Bend the woven strip round the oval bracelet mandrel with your hands, the middle on top.", Part::Bend),
                cuff_done,
            ],
            RingStyle::StoneCuff => vec![
                cut_n,
                (6.0, "Tape the {n} wires together side by side. In the middle, spread the outer two apart so they go round the stone's edge.", Part::Band),
                (6.0, "Coil thin wire {ct} times round all the wires beside each end of the stone, and again near each end of the cuff.", Part::Coils),
                (6.0, "Set the stone in the middle, on the inner wires. Take thin wire over each end of the stone and down the other side, wrapping it round the outer wires, to hold it.", Part::Top),
                (6.0, "Bend the cuff round the oval bracelet mandrel, the stone on top. Bend it slowly, a little at a time, so the stone stays tight.", Part::Bend),
                cuff_done,
            ],
            RingStyle::ScrollCuff => vec![
                cut_n,
                (5.0, "Tape the {n} wires together side by side.", Part::Band),
                (6.0, "Coil thin wire {ct} times round all the wires in the middle, and again near each end, before the wires spread.", Part::Coils),
                (8.0, "Spread the ends apart and roll each one into an open spiral with round-nose pliers, the spirals side by side and lying flat.", Part::Spiral),
                (6.0, "Bend the cuff round the oval bracelet mandrel, the middle on top.", Part::Bend),
                cuff_done,
            ],
            RingStyle::BeadedCuff => vec![
                cut,
                (6.0, "Bend the frame wire into a long narrow loop {len} long and {wid} wide, and join the ends with a few turns of thin wire.", Part::Band),
                (12.0, "Coil the thin wire onto one side. Take it through a bead to the other side, coil it along that side to the next bead's place, and come back through the next bead. Repeat until all {beads} beads are on, and coil the end in.", Part::Coils),
                (6.0, "Bend the cuff round the oval bracelet mandrel, the beads on the outside.", Part::Bend),
                cuff_done,
            ],
            RingStyle::CelticWeave => vec![
                (2.5, "Cut the two weaving wires and the four thin edge wires as in the cut list, and straighten them.", Part::Cut),
                (5.0, "Twist the thin wires together in pairs, about one twist every {tw} mm, to make the two edges. Tape them side by side, {width} apart.", Part::Twist),
                (10.0, "Weave the two heavy wires between the edges in waves, making {loops} loops: they cross in the middle, one over and then under the other in turn, and each loop's tip goes out over an edge, round it and back underneath. Keep the loops even.", Part::Coils),
                (6.0, "Bend the woven strip round the ring mandrel at size {size}, so its ends meet underneath.", Part::Bend),
                (5.0, "Turn the ring round on the mandrel so the join is on top. Twist each wire's two ends together, trim them short and tuck them in.", Part::Roll),
                (5.0, "Slide it off the mandrel and press any ends flat. Put it back and tap it gently with a rawhide or nylon mallet to make it round.", Part::Done),
            ],
            RingStyle::CelticCuff => vec![
                (2.5, "Cut the two heavy weaving wires and the four thin edge wires as in the cut list, and straighten them.", Part::Cut),
                (5.0, "Twist the thin wires together in pairs, about one twist every {tw} mm, to make the two edges. Tape them side by side, {width} apart.", Part::Twist),
                (12.0, "Weave the two heavy wires between the edges in waves, making {loops} loops: they cross in the middle, one over and then under the other in turn, and each loop's tip goes out over an edge, round it and back underneath. Keep the loops even.", Part::Coils),
                (6.0, "Coil thin wire {ct} times round everything near each end, to hold the weave. Trim the ends.", Part::Top),
                (6.0, "Bend the cuff round the oval bracelet mandrel, the middle on top.", Part::Bend),
                cuff_done,
            ],
            RingStyle::BraidedRing => vec![
                (2.5, "Cut {braid_cut} as in the cut list, and straighten them.", Part::Cut),
                (2.0, "{braid_tape}", Part::Pause),
                (10.0, "Plait the strands: take the left one over the middle, then the right one over the new middle, and repeat, keeping each strand flat, until the plait goes right round the mandrel at size {size}.", Part::Band),
                (6.0, "Bend the plait round the ring mandrel at size {size}, so its ends meet underneath. Trim each wire to meet the start of the same strand.", Part::Bend),
                (2.5, "Turn the ring round on the mandrel so the join is on top, where it's easy to reach.", Part::Roll),
                (5.0, "Coil thin wire {ct} times round the join to cover the ends. Trim the thin wire on the inside and press its ends in.", Part::Coils),
                (5.0, "Slide it off the mandrel and press any ends flat. Put it back and tap it gently with a rawhide or nylon mallet to make it round.", Part::Done),
            ],
            RingStyle::BraidedCuff => vec![
                (2.5, "Cut {braid_cut} as in the cut list, and straighten them.", Part::Cut),
                (2.0, "{braid_tape}", Part::Pause),
                (12.0, "Plait the strands: take the left one over the middle, then the right one over the new middle, and repeat, keeping each strand flat and the plait even.", Part::Band),
                (6.0, "Coil thin wire {ct} times round all the strands near each end, gathering them in, and trim the ends.", Part::Coils),
                (6.0, "Bend the cuff round the oval bracelet mandrel, the middle on top.", Part::Bend),
                cuff_done,
            ],
            _ => vec![],
        }
    }

    /// Show Me How at time `t`: the progress and which step.
    pub(crate) fn bracelet_progress(&self, t: f64) -> (RingProgress, usize) {
        let mut p = RingProgress {
            mandrel: true,
            fixed: true,
            band: 0.0,
            top: 0.0,
            coils: 0.0,
            spiral: 0.0,
            bend: if self.style.is_cuff() || matches!(self.style, RingStyle::CelticWeave | RingStyle::BraidedRing) {
                0.0
            } else {
                1.0
            },
            twist: if matches!(self.style, RingStyle::TwistedBangle | RingStyle::CelticWeave | RingStyle::CelticCuff) {
                0.0
            } else {
                1.0
            },
            more: 0.0,
            roll: 0.0,
        };
        let mut start = 0.0;
        let mut step = 0;
        for (i, (secs, _, part)) in self.bracelet_stages().into_iter().enumerate() {
            if t < start {
                break;
            }
            step = i;
            let u = ((t - start) / secs).min(1.0);
            match part {
                Part::Twist => p.twist = u,
                Part::Band => p.band = u,
                Part::Top => p.top = u,
                Part::Coils => p.coils = u,
                Part::More => p.more = u,
                Part::Spiral => p.spiral = u,
                Part::Bend => p.bend = u,
                Part::Done => p.mandrel = u < 0.15,
                Part::Roll => p.roll = u,
                Part::Cut | Part::Pause => {}
            }
            start += secs;
        }
        (p, step)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_from_the_wrist() {
        let mut r = WireRing::default();
        r.set_style(RingStyle::BundledBangle);
        // A 6.5 in wrist: a bangle about 2.6 in across inside.
        let d = r.bangle_inside_mm();
        assert!((d / 25.4 - 2.62).abs() < 0.08, "{d}");
        r.set_style(RingStyle::WovenCuff);
        let (a, b, len, gap) = r.cuff_size();
        assert!(a > b && (len / 25.4 - 5.9).abs() < 0.3, "{a} {b} {len}");
        // The oval's measure round is the wrist plus ease.
        let round = PI * (3.0 * (a + b) - ((3.0 * a + b) * (a + 3.0 * b)).sqrt());
        assert!((round - (len + gap)).abs() < 1.0);
        // Back to a ring: ring wire again.
        r.set_style(RingStyle::Bead);
        assert_eq!(r.gauge, 20);
    }

    #[test]
    fn celtic_loops_as_set() {
        let mut r = WireRing::default();
        r.set_style(RingStyle::CelticWeave);
        let auto = r.celtic_loops();
        assert!(auto >= 4 && auto % 2 == 0, "{auto}");
        r.loops = 10;
        assert_eq!(r.celtic_loops(), 10);
        // A ring's loops are even, so each wire meets itself.
        r.loops = 7;
        assert_eq!(r.celtic_loops() % 2, 0);
        assert!(r.report(Metal::Copper).steps.iter().any(|t| t.contains(&format!("{} loops", r.celtic_loops()))));
        r.set_style(RingStyle::CelticCuff);
        assert_eq!(r.loops, 0);
        r.loops = 9;
        assert_eq!(r.celtic_loops(), 9);
        // The wires cross in the middle once per loop.
        let s = r.finished(Metal::Copper);
        let wave = s.tubes.iter().find(|t| (t.d - r.d()).abs() < 1e-9).unwrap();
        let crossings = wave
            .pts
            .windows(2)
            .filter(|w| w[0][2] * w[1][2] < 0.0 && w[0][2].abs().min(w[1][2].abs()) < 0.5 && w[0][2].abs().max(w[1][2].abs()) > 1e-6)
            .filter(|w| w[0][2].abs() > 1e-6 && w[1][2].abs() > 1e-6)
            .count();
        assert_eq!(crossings, 8, "the ends are in the middle, so 9 loops cross 8 times between");
    }

    #[test]
    fn mixed_metals() {
        let mut r = WireRing::default();
        r.set_style(RingStyle::BraidedRing);
        r.mixed = true;
        r.metal2 = Metal::SterlingSilver;
        r.metal3 = Metal::GoldFilled;
        // Each strand in its own colour.
        let s = r.finished(Metal::Copper);
        let colours: std::collections::BTreeSet<[u8; 3]> =
            s.tubes.iter().filter(|t| (t.d - r.d()).abs() < 1e-9).map(|t| t.rgb).collect();
        assert_eq!(colours.len(), 3);
        // The list gives each metal's wire.
        let rep = r.report(Metal::Copper);
        assert_eq!(rep.cut_list.iter().filter(|c| c.contains("of 22 ga")).count(), 3, "{:?}", rep.cut_list);
        assert!(rep.items.iter().any(|i| i.1.contains("GoldFilled") || i.1.contains("gold")), "{:?}", rep.items);
        assert!(rep.summary[1].contains("sterling silver"), "{}", rep.summary[1]);
        // Two the same: one line for both.
        r.metal3 = Metal::Copper;
        assert_eq!(r.report(Metal::Copper).cut_list.iter().filter(|c| c.contains("of 22 ga")).count(), 2);
        // Saved and read back.
        let mut back = WireRing::default();
        for line in r.write().lines().skip(1) {
            if let Some((k, v)) = line.split_once('=') {
                back.set(k.trim(), v.trim());
            }
        }
        assert_eq!(back, r);
        // A Celtic weave: the edges' metal is the thin wire's.
        r.set_style(RingStyle::CelticCuff);
        r.metal3 = Metal::Brass;
        let rep = r.report(Metal::Copper);
        assert!(rep.cut_list.iter().any(|c| c.starts_with("Thin wire") && c.contains("brass")), "{:?}", rep.cut_list);
        // Off, or a style without parts: all the one metal.
        r.set_style(RingStyle::Bead);
        let s = r.finished(Metal::Copper);
        assert!(s.tubes.iter().all(|t| t.rgb == Metal::Copper.rgb()));
    }

    #[test]
    fn the_line_bends_from_flat_to_the_oval() {
        let (a, b) = (31.0, 24.0);
        let flat = Line::new(a, b, 70.0, 0.0);
        let (p, _) = flat.point(50.0);
        assert!((p[0] - 50.0).abs() < 0.01 && (p[1] + b).abs() < 0.01);
        let bent = Line::new(a, b, 70.0, 1.0);
        for s in [-60.0, -20.0, 10.0, 45.0, 70.0] {
            let (p, _) = bent.point(s);
            let e = (p[0] / a).powi(2) + (p[1] / b).powi(2);
            assert!((e - 1.0).abs() < 0.01, "{s}: {e}");
        }
    }

    #[test]
    fn every_bangle_and_cuff() {
        for style in RingStyle::BANGLES.into_iter().chain(RingStyle::CUFFS) {
            let mut r = WireRing::default();
            r.set_style(style);
            let s = r.finished(Metal::SterlingSilver);
            assert!(!s.tubes.is_empty(), "{style:?}");
            let pts: Vec<[f64; 3]> = s.tubes.iter().flat_map(|t| t.pts.iter().cloned()).collect();
            let ang = |p: &[f64; 3]| p[0].atan2(-p[1]).rem_euclid(TAU);
            if style.is_bangle() {
                // Wire all the way round, nothing inside the hand's way.
                let inside = r.bangle_inside_mm() / 2.0;
                for a in [0.6, PI / 2.0, PI, 1.5 * PI] {
                    assert!(
                        pts.iter().any(|p| (ang(p) - a).abs() < 0.1),
                        "{style:?} at {a}"
                    );
                }
                for p in &pts {
                    let r_ = p[0].hypot(p[1]);
                    // (The hook's tip dips through the loop.)
                    if p[1] > -inside {
                        assert!(r_ > inside - 1.5, "{style:?}: {p:?}");
                    }
                }
            } else {
                // Open at the back: no wire within the gap.
                let (a, b, _, _) = r.cuff_size();
                assert!(pts.iter().any(|p| (ang(p) - PI / 2.0).abs() < 0.1), "{style:?}");
                for p in &pts {
                    assert!(!(p[1] > 0.0 && p[0].abs() < 8.0), "{style:?}: wire across the gap {p:?}");
                    let e = (p[0] / a).hypot(p[1] / b);
                    assert!(e > 0.97, "{style:?}: inside the wrist {p:?}");
                }
            }
            if matches!(style, RingStyle::BeadedBangle | RingStyle::BeadedCuff) {
                assert_eq!(s.beads.len(), r.bracelet_bead_count(), "{style:?}");
                assert!(s.beads.len() > 5);
            }
            let rep = r.report(Metal::Copper);
            assert_eq!(rep.steps.len(), r.stages().len());
            assert!(rep.summary[0].contains("6.5 in wrist"), "{}", rep.summary[0]);
            assert!(!rep.steps.iter().any(|t| t.contains('{')), "{style:?}: {:?}", rep.steps);
            assert!(rep.wire_inches > 6.0 && rep.wire_inches < 400.0, "{style:?} {}", rep.wire_inches);
            let (p0, _) = r.progress(0.0);
            let (p1, step) = r.progress(r.duration());
            assert!(p0.mandrel && !p1.mandrel);
            assert_eq!(step, r.stages().len() - 1);
            // While it's being made, no wire doubles back on itself.
            for k in 0..=30 {
                let (pp, _) = r.progress(r.duration() * k as f64 / 30.0);
                for t in &r.scene(&pp, Metal::Copper).tubes {
                    for w in t.pts.windows(3) {
                        let a = [w[1][0] - w[0][0], w[1][1] - w[0][1], w[1][2] - w[0][2]];
                        let b = [w[2][0] - w[1][0], w[2][1] - w[1][1], w[2][2] - w[1][2]];
                        let (la, lb) = (len3(&[w[0], w[1]]), len3(&[w[1], w[2]]));
                        if la > 1.0 || lb > 1.0 {
                            let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) / (la * lb);
                            assert!(dot > -0.5, "{style:?} at step {k}: wire doubles back");
                        }
                    }
                }
            }
            // Saved and read back.
            let mut back = WireRing::default();
            for line in r.write().lines().skip(1) {
                if let Some((k, v)) = line.split_once('=') {
                    back.set(k.trim(), v.trim());
                }
            }
            assert_eq!(back, r, "{style:?}");
        }
    }
}
