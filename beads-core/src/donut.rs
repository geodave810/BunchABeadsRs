//! Stone Wraps: donuts (pi stones), a flat ring of stone with a hole in
//! the middle, held by wire through the hole.
//!
//! * **Simple bail**: one wire through the hole and round the top of the
//!   donut; the ends come up over the front and back and meet above it. The
//!   short end is wrapped round the long one, and the long end makes a
//!   wrapped loop, turned sideways for the necklace.
//! * **Wrapped spokes**: 3 to 7 wires, each through the hole and round the
//!   donut, spaced across its top like spokes. The middle one's ends go
//!   straight up; the others' run along the edge to the top. All the ends
//!   are gathered above the donut and bound by one of them, and the middle
//!   wire's long end makes the loop.
//! * **Spiral front**: the simple bail, but the tail goes on down over the
//!   front of the donut, round along the stone and into a flat spiral lying
//!   on it.
//! * **Bead in the hole**: a bead in the middle of the hole, on a wire
//!   running across it. Each end wraps round the donut at the side, then
//!   runs up the outside edge; they meet above the top, one wrapping round
//!   the other, which makes the loop.
//!
//! Any of them can have beads on the long end between the donut and the
//! loop, and wrapped spokes a bead on each spoke over the front.
//!
//! As in the rest of Stone Wraps: millimetres, y down, the donut's centre at
//! (0, 0), z towards you.

use super::stone3d::{coil3, norm3};
use super::*;
use std::f64::consts::FRAC_PI_2;

/// Turns of the short end round the long one (simple bail and spiral front).
const SHORT_TURNS: u32 = 2;
/// Turns binding the gathered ends (wrapped spokes).
const BUNDLE_TURNS: u32 = 4;
/// The short end left to hold while it's wrapped, mm.
const SHORT_END: f64 = 15.0;
/// How square the donut's cross-section is (2 is an ellipse; more is flatter
/// faces with rounded edges).
const SQUARE: f64 = 2.6;
/// How far round the cross-section from the outer edge each wire leaves it
/// (radians): just onto the front and back faces.
const LEAVE: f64 = 0.35;
/// Bead in the hole: turns of each end round the donut at the side.
const SIDE_TURNS: u32 = 2;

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

/// The first `frac` of a path, by length.
fn prefix(p: &[[f64; 3]], frac: f64) -> Vec<[f64; 3]> {
    if frac >= 1.0 || p.len() < 2 {
        return p.to_vec();
    }
    let want = len3(p) * frac.max(0.0);
    let mut out = vec![p[0]];
    let mut got = 0.0;
    for w in p.windows(2) {
        let l = dist3(w[0], w[1]);
        if got + l >= want {
            let t = if l > 0.0 { (want - got) / l } else { 0.0 };
            out.push([
                w[0][0] + (w[1][0] - w[0][0]) * t,
                w[0][1] + (w[1][1] - w[0][1]) * t,
                w[0][2] + (w[1][2] - w[0][2]) * t,
            ]);
            return out;
        }
        got += l;
        out.push(w[1]);
    }
    out
}

/// A path smoothed by repeated averaging (its ends kept).
fn smooth(p: &[[f64; 3]], times: usize) -> Vec<[f64; 3]> {
    let mut p = p.to_vec();
    for _ in 0..times {
        if p.len() < 3 {
            break;
        }
        let mut q = p.clone();
        for i in 1..p.len() - 1 {
            for c in 0..3 {
                q[i][c] = (p[i - 1][c] + 2.0 * p[i][c] + p[i + 1][c]) / 4.0;
            }
        }
        p = q;
    }
    p
}

/// A straight line, in short steps.
fn line(a: [f64; 3], b: [f64; 3], step: f64) -> Vec<[f64; 3]> {
    let n = (dist3(a, b) / step).ceil().max(1.0) as usize;
    (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
        })
        .collect()
}

/// The steps of making it, as Show Me How shows them.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Cut,
    Thread,
    Coil,
    Legs,
    Bind,
    Beads,
    Loop,
    Wraps,
    Tail,
    Done,
}

/// Each step, and how long Show Me How spends on it: the same steps, in the
/// same order, as the written ones.
fn donut_stages(wrap: &StoneWrap) -> Vec<(Stage, f64)> {
    let spokes = wrap.style == WrapStyle::DonutSpokes;
    let hole = wrap.style == WrapStyle::DonutHoleBead;
    let mut v = vec![(Stage::Cut, 2.5)];
    v.push((Stage::Thread, if spokes { 6.0 } else { 3.5 }));
    if hole {
        v.push((Stage::Coil, 5.0));
    }
    v.push((Stage::Legs, if spokes { 5.0 } else { 4.0 }));
    v.push((Stage::Bind, 4.0));
    if wrap.bail_beads > 0 {
        v.push((Stage::Beads, 2.0 + wrap.bail_beads.min(3) as f64));
    }
    v.push((Stage::Loop, 4.5));
    v.push((Stage::Wraps, 4.5));
    if wrap.style == WrapStyle::DonutSpiral {
        v.push((Stage::Tail, 7.0));
    }
    v.push((Stage::Done, 3.0));
    v
}

/// Wire through beads: the part inside each bead left out (it can't be
/// seen, and would show through the bead's edge).
fn hide_in_beads(tubes: Vec<Tube>, beads: &[BeadAt]) -> Vec<Tube> {
    if beads.is_empty() {
        return tubes;
    }
    let inside = |q: &[f64; 3]| beads.iter().any(|&(c, r)| dist3(*q, c) < r * 0.8);
    let mut out = Vec::new();
    for t in tubes {
        let mut run: (Vec<[f64; 3]>, Vec<Option<[f64; 3]>>) = (vec![], vec![]);
        let mut flush = |run: &mut (Vec<[f64; 3]>, Vec<Option<[f64; 3]>>)| {
            if run.0.len() > 1 {
                let faces = if t.faces.is_empty() { vec![] } else { run.1.clone() };
                out.push(Tube {
                    pts: run.0.clone(),
                    faces,
                    d: t.d,
                    rgb: t.rgb,
                });
            }
            run.0.clear();
            run.1.clear();
        };
        for (i, q) in t.pts.iter().enumerate() {
            if inside(q) {
                flush(&mut run);
            } else {
                run.0.push(*q);
                run.1.push(t.faces.get(i).copied().flatten());
            }
        }
        flush(&mut run);
    }
    out
}

/// A round bead seen from the front, as strokes (px): its shadowed edge,
/// its body, the light on it and a highlight.
fn bead_strokes(out: &mut Vec<WireStroke>, c: (f64, f64), r: f64, rgb: [u8; 3]) {
    let (x, y, r) = (c.0 * PX_PER_MM, c.1 * PX_PER_MM, r * PX_PER_MM);
    let tone = |f: f64, w: f64| rgb.map(|v| ((v as f64 * f + 255.0 * w).min(255.0)) as u8);
    for (dx, dy, size, col) in [
        (0.0, 0.0, 2.0, tone(0.55, 0.0)),
        (-0.05, -0.06, 1.78, tone(0.9, 0.0)),
        (-0.2, -0.24, 1.05, tone(0.85, 0.22)),
        (-0.36, -0.42, 0.34, tone(0.3, 0.75)),
    ] {
        let (px, py) = (x + dx * r, y + dy * r);
        out.push(WireStroke {
            points: vec![(px, py), (px + 0.01, py)],
            closed: false,
            width: size * r,
            rgb: col,
        });
    }
}

/// The donut and its wrap's measurements.
#[derive(Clone, Debug)]
pub(super) struct Donut {
    /// Wire thickness.
    pub d: f64,
    /// Outer and hole radius, and full thickness.
    pub ro: f64,
    pub ri: f64,
    pub t: f64,
    /// Where each spoke wraps round, radians from the top, clockwise (the
    /// middle one first).
    pub spokes: Vec<f64>,
    /// The gathered ends: where they're bound (bottom and top of the
    /// binding), the bottom of the loop, its centre and radius.
    pub ya: f64,
    pub y_ac: f64,
    pub y_bot: f64,
    pub y_lc: f64,
    pub rl: f64,
    pub wraps: u32,
    pub bind_turns: u32,
    /// The spiral front's spiral: on the front, `th` round from the top, its
    /// outer and inner radius.
    pub spiral: Option<(f64, f64, f64)>,
    /// The bead in the hole's radius (bead in the hole only).
    pub hole_bead: Option<f64>,
    /// Beads on the long end above the binding: how many and their radius,
    /// and the top of them (the neck wraps start there).
    pub bail_beads: usize,
    pub br: f64,
    pub y_bt: f64,
    /// A bead on each spoke over the front: its radius.
    pub spoke_bead: Option<f64>,
}

/// Where a bead is: centre, radius.
pub(super) type BeadAt = ([f64; 3], f64);

impl Donut {
    /// Half the donut's thickness `rho` from its centre (0 off the stone).
    pub fn half_t(&self, rho: f64) -> f64 {
        let a = (self.ro - self.ri) / 2.0;
        let s = ((rho - (self.ro + self.ri) / 2.0) / a).abs();
        if s >= 1.0 {
            return 0.0;
        }
        self.t / 2.0 * (1.0 - s.powf(SQUARE)).powf(1.0 / SQUARE)
    }

    /// A point round the donut's cross-section `th` round from the top: `psi`
    /// 0 at the outer edge, π/2 on the front, π at the hole, 3π/2 on the back;
    /// `off` out from the surface.
    pub fn section(&self, th: f64, psi: f64, off: f64) -> [f64; 3] {
        let a = (self.ro - self.ri) / 2.0;
        let b = self.t / 2.0;
        let pw = 2.0 / SQUARE;
        let (c, s) = (psi.cos(), psi.sin());
        let sx = c.signum() * c.abs().powf(pw);
        let sz = s.signum() * s.abs().powf(pw);
        // Which way is out: the superellipse's gradient.
        let nx = sx.signum() * sx.abs().powf(SQUARE - 1.0) / a;
        let nz = sz.signum() * sz.abs().powf(SQUARE - 1.0) / b;
        let l = nx.hypot(nz).max(1e-12);
        let rho = (self.ro + self.ri) / 2.0 + a * sx + off * nx / l;
        let z = b * sz + off * nz / l;
        [rho * th.sin(), -rho * th.cos(), z]
    }

    /// Which way the surface faces at a point round the cross-section.
    fn section_normal(&self, th: f64, psi: f64) -> [f64; 3] {
        let p = self.section(th, psi, 0.0);
        let q = self.section(th, psi, 0.05);
        norm3([q[0] - p[0], q[1] - p[1], q[2] - p[2]])
    }

    /// Which way the front face faces at (x, y).
    fn face_normal(&self, x: f64, y: f64) -> [f64; 3] {
        let rho = x.hypot(y).max(1e-9);
        let e = 0.05;
        let dh = (self.half_t(rho + e) - self.half_t(rho - e)) / (2.0 * e);
        norm3([-dh * x / rho, -dh * y / rho, 1.0])
    }

    /// A point lying on the front (`front`) or back face, `off` out from it.
    fn on_face(&self, x: f64, y: f64, front: bool, off: f64) -> [f64; 3] {
        let z = self.half_t(x.hypot(y)) + off;
        [x, y, if front { z } else { -z }]
    }

    /// Where the gathered ends start to go straight up: clear of the wires
    /// running along the edge.
    fn bundle_from(&self) -> f64 {
        let layers = self.spokes.len().saturating_sub(1).div_ceil(2) as f64;
        -self.ro - self.d * (layers + 1.0) - 1.0
    }

    /// Round the bundle: where each of the other ends sits, across (x) and
    /// front to back (z), round the long end in the middle.
    fn bundle_spot(&self, i: usize, others: usize) -> (f64, f64) {
        let ring = if i < 6 { 0 } else { 1 };
        let in_ring = if ring == 0 { others.min(6) } else { others - 6 };
        let k = if ring == 0 { i } else { i - 6 };
        let r = self.d * (1.0 + ring as f64);
        let a = TAU * k as f64 / in_ring.max(1) as f64 + if ring == 1 { 0.3 } else { 0.0 };
        (r * a.cos(), r * a.sin())
    }

    /// The radius round everything bound together.
    fn bundle_r(&self) -> f64 {
        let others = 2 * self.spokes.len() - 2;
        self.d * if others == 0 {
            1.0
        } else if others <= 6 {
            2.0
        } else {
            3.0
        }
    }

    /// Each spoke's wire: round the donut, then both ends to the gathering
    /// point. Returns (round the donut, front end, back end): the ends run
    /// from the donut outwards.
    #[allow(clippy::type_complexity)]
    fn spoke_paths(&self, k: usize) -> (Vec<[f64; 3]>, Vec<[f64; 3]>, Vec<[f64; 3]>) {
        let th = self.spokes[k];
        let r = self.d / 2.0;
        let n = 90;
        let round: Vec<[f64; 3]> = (0..=n)
            .map(|i| {
                let psi = self.round_psi(i, n);
                self.section(th, psi, self.round_off(k, psi))
            })
            .collect();
        let others = 2 * self.spokes.len() - 2;
        let y_b = self.bundle_from();
        let end = |front: bool| -> Vec<[f64; 3]> {
            let start = if front { round[0] } else { round[round.len() - 1] };
            let mut pts = vec![start];
            // Where it ends up in the bundle, and how high.
            // (The middle wire's back end binds the rest: it comes up beside
            // them to where the binding starts.)
            let (bx, bz, top) = if k == 0 {
                if front {
                    (0.0, 0.0, self.y_ac)
                } else {
                    (self.bundle_r(), 0.0, self.ya)
                }
            } else {
                let i = 2 * (k - 1) + if front { 0 } else { 1 };
                let (x, z) = self.bundle_spot(i, others);
                (x, z, self.y_ac)
            };
            if k > 0 {
                // Along the edge to the top, a layer out for each spoke farther round.
                let layer = k.div_ceil(2) as f64;
                let rr = self.ro + r + (layer - 1.0) * self.d * 1.05 + 0.2;
                let zr = if front { 0.55 * self.d } else { -0.55 * self.d };
                let th1 = th.signum() * (0.6 * self.d * layer / self.ro).min(th.abs());
                let m = ((th - th1).abs() * rr / 0.5).ceil().max(2.0) as usize;
                for j in 0..=m {
                    let a = th + (th1 - th) * j as f64 / m as f64;
                    pts.push([rr * a.sin(), -rr * a.cos(), zr]);
                }
            }
            // Up to the bundle and on up.
            let last = *pts.last().unwrap();
            pts.extend(line(last, [bx, y_b, bz], 0.5).into_iter().skip(1));
            pts.extend(line([bx, y_b, bz], [bx, top, bz], 0.5).into_iter().skip(1));
            smooth(&pts, 6)
        };
        let (f, b) = (end(true), end(false));
        (round, f, b)
    }

    /// How far out from the stone spoke `k`'s wire is at `psi` round: lying
    /// on it, but lifted through a bead on the front.
    fn round_off(&self, k: usize, psi: f64) -> f64 {
        let r = self.d / 2.0;
        let Some(sb) = self.spoke_bead else {
            return r;
        };
        let th = self.spokes[k];
        let (p, c) = (self.section(th, psi, 0.0), self.section(th, FRAC_PI_2, 0.0));
        if p[2] <= 0.0 {
            return r;
        }
        let dxy = (p[0] - c[0]).hypot(p[1] - c[1]);
        let ramp = 3.0;
        if dxy <= sb {
            sb
        } else if dxy < sb + ramp {
            r + (sb - r) * ease(1.0 - (dxy - sb) / ramp)
        } else {
            r
        }
    }

    /// Bead in the hole: one end of the wire, from the bead out to the hole's
    /// edge (left or right), its turns round the donut, and up the outside
    /// edge to the top. Returns the three parts and which way the stone
    /// faces under the turns and the edge part.
    #[allow(clippy::type_complexity)]
    fn side_paths(&self, left: bool) -> [(Vec<[f64; 3]>, Vec<Option<[f64; 3]>>); 3] {
        let r = self.d / 2.0;
        let sx = if left { -1.0 } else { 1.0 };
        let th0 = sx * FRAC_PI_2;
        // Up is towards th = 0.
        let dir = -sx;
        let across = line([0.0, 0.0, 0.0], [sx * (self.ri - r), 0.0, 0.0], 0.5);
        // Round the donut, over the front first, a wire's width up each turn,
        // ending at the outside edge.
        let laps = SIDE_TURNS as f64 + 0.5;
        let pitch = 1.25 * self.d / ((self.ro + self.ri) / 2.0);
        let m = (80.0 * laps) as usize;
        let mut coil = Vec::new();
        let mut coil_f = Vec::new();
        for j in 0..=m {
            let u = j as f64 / m as f64;
            let psi = PI - u * laps * TAU;
            let th = th0 + dir * u * laps * pitch;
            coil.push(self.section(th, psi, r));
            coil_f.push(Some(self.section_normal(th, psi)));
        }
        // Along the outside edge to near the top, then up to the gathering point.
        let th1 = th0 + dir * laps * pitch;
        let th2 = sx * 0.6 * self.d / self.ro;
        let rr = self.ro + r + 0.2;
        let mut up = vec![*coil.last().unwrap()];
        let k = ((th1 - th2).abs() * rr / 0.5).ceil().max(2.0) as usize;
        for j in 0..=k {
            let a = th1 + (th2 - th1) * j as f64 / k as f64;
            up.push([rr * a.sin(), -rr * a.cos(), 0.0]);
        }
        let (bx, top) = if left { (0.0, self.y_ac) } else { (self.bundle_r(), self.ya) };
        let y_b = self.bundle_from();
        let last = *up.last().unwrap();
        up.extend(line(last, [bx, y_b, 0.0], 0.5).into_iter().skip(1));
        up.extend(line([bx, y_b, 0.0], [bx, top, 0.0], 0.5).into_iter().skip(1));
        let up = smooth(&up, 6);
        let up_f = up
            .iter()
            .map(|q| {
                let rho = q[0].hypot(q[1]);
                (rho > self.ro - 0.5 && rho < self.ro + 2.0 * self.d && q[1] > -self.ro + 0.5)
                    .then(|| norm3([q[0] / rho, q[1] / rho, 0.0]))
            })
            .collect();
        let n_across = across.len();
        [(across, vec![None; n_across]), (coil, coil_f), (up, up_f)]
    }

    /// How far round the cross-section the `i`-th of `n` steps of a spoke is.
    fn round_psi(&self, i: usize, n: usize) -> f64 {
        LEAVE + (TAU - 2.0 * LEAVE) * i as f64 / n as f64
    }

    /// Which way the stone faces under each point of spoke `k`'s round.
    fn round_faces(&self, k: usize, n: usize) -> Vec<Option<[f64; 3]>> {
        (0..=n).map(|i| Some(self.section_normal(self.spokes[k], self.round_psi(i, n)))).collect()
    }

    /// Which way the stone faces under the points of an end that touch it:
    /// where it leaves the round (as the round does there), and along the
    /// outside edge (outwards).
    fn end_faces(&self, k: usize, end: &[[f64; 3]], front: bool) -> Vec<Option<[f64; 3]>> {
        let th = self.spokes[k];
        let psi = if front { LEAVE } else { TAU - LEAVE };
        let leave = self.section_normal(th, psi);
        let start = end[0];
        let reach = self.ro + self.d * (self.spokes.len() as f64 / 2.0 + 1.0);
        end.iter()
            .map(|q| {
                let rho = q[0].hypot(q[1]);
                if dist3(*q, start) < 2.0 {
                    Some(leave)
                } else if rho > self.ro - 0.5 && rho < reach && q[2].abs() < self.t / 2.0 && q[1] > -self.ro - 0.5 {
                    Some(norm3([q[0] / rho, q[1] / rho, q[2].signum() * 0.4]))
                } else {
                    None
                }
            })
            .collect()
    }

    /// The long end above the binding: up to the loop, and the loop (turned
    /// sideways, in the plane from front to back).
    fn stem_and_loop(&self) -> (Vec<[f64; 3]>, Vec<[f64; 3]>) {
        let stem = line([0.0, self.y_ac, 0.0], [0.0, self.y_bot, 0.0], 0.5);
        let lp = (0..=48)
            .map(|k| {
                let a = TAU * k as f64 / 48.0;
                [0.0, self.y_lc + self.rl * a.cos(), self.rl * a.sin()]
            })
            .collect();
        (stem, lp)
    }

    /// The binding round the gathered ends (or the short end round the long one).
    fn binding(&self) -> Vec<[f64; 3]> {
        let up = [0.0, -1.0, 0.0];
        let c = [0.0, (self.ya + self.y_ac) / 2.0, 0.0];
        let r = self.bundle_r();
        coil3(c, up, [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], r, r, self.d, self.bind_turns)
    }

    /// The wraps round the neck, from under the loop down to the binding.
    fn neck(&self) -> Vec<[f64; 3]> {
        let up = [0.0, 1.0, 0.0];
        let c = [0.0, (self.y_bot + 0.3 + self.y_bt) / 2.0, 0.0];
        coil3(c, up, [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], self.d, self.d, self.d, self.wraps)
    }

    /// Spiral front: the tail on from the neck wraps, down over the front,
    /// along the stone and into the spiral.
    fn tail(&self) -> Vec<[f64; 3]> {
        self.tail_faced().0
    }

    /// The tail, and which way the stone faces under each point of it on the stone.
    #[allow(clippy::type_complexity)]
    fn tail_faced(&self) -> (Vec<[f64; 3]>, Vec<Option<[f64; 3]>>) {
        let Some((ths, so, si)) = self.spiral else {
            return (vec![], vec![]);
        };
        let d = self.d;
        let rm = (self.ro + self.ri) / 2.0;
        let ra = rm + so;
        // Over the bail's front leg near the top, the tail lies on top of it.
        let lift = |x: f64| d * (1.0 - (x.abs() / (1.5 * d)).min(1.0));
        let mut pts = vec![[d, self.y_bt, d]];
        let mut from = [d, self.y_bt, d];
        if self.bail_beads > 0 {
            // Down beside the beads, not over them.
            let x = self.br + d;
            pts.extend(line(from, [x, self.y_bt + 0.8, d], 0.5).into_iter().skip(1));
            pts.extend(line([x, self.y_bt + 0.8, d], [x, self.y_ac, d], 0.5).into_iter().skip(1));
            from = [x, self.y_ac, d];
        }
        let top = [0.0, -ra, self.half_t(ra) + d / 2.0 + d];
        pts.extend(line(from, [0.0, -self.ro - d, d], 0.5).into_iter().skip(1));
        pts.push(top);
        // Round along the front, clockwise, to the spiral.
        let m = (ths * ra / 0.4).ceil() as usize;
        for j in 1..=m {
            let a = ths * j as f64 / m as f64;
            let (x, y) = (ra * a.sin(), -ra * a.cos());
            let p = self.on_face(x, y, true, d / 2.0);
            pts.push([p[0], p[1], p[2] + lift(x)]);
        }
        // The spiral, round its middle on the stone, rolling inwards.
        let c = (rm * ths.sin(), -rm * ths.cos());
        let a0 = (-ths.cos()).atan2(ths.sin());
        let turns = ((so - si) / (1.7 * d)).max(1.0);
        let q = (turns * 60.0) as usize;
        for j in 1..=q {
            let u = turns * TAU * j as f64 / q as f64;
            let rr = so - (so - si) * u / (turns * TAU);
            let (x, y) = (c.0 + rr * (a0 + u).cos(), c.1 + rr * (a0 + u).sin());
            pts.push(self.on_face(x, y, true, d / 2.0));
        }
        let pts = smooth(&pts, 4);
        let faces = pts
            .iter()
            .map(|q| {
                let rho = q[0].hypot(q[1]);
                (rho > self.ri && rho < self.ro && q[2] > 0.0).then(|| self.face_normal(q[0], q[1]))
            })
            .collect();
        (pts, faces)
    }
}

/// How far each part of the work has got (Show Me How).
#[derive(Clone, Copy, Debug)]
pub(super) struct DonutProgress {
    pub necklace: bool,
    pub thread: f64,
    /// Bead in the hole: the turns round the donut at the sides.
    pub coil: f64,
    pub legs: f64,
    pub bind: f64,
    pub lp: f64,
    pub wraps: f64,
    pub tail: f64,
    /// Beads threaded on the long end.
    pub beads: f64,
}

impl DonutProgress {
    pub fn done() -> Self {
        DonutProgress {
            necklace: true,
            thread: 1.0,
            coil: 1.0,
            legs: 1.0,
            bind: 1.0,
            lp: 1.0,
            wraps: 1.0,
            tail: 1.0,
            beads: 1.0,
        }
    }
}

impl StoneWrap {
    pub(super) fn is_donut(&self) -> bool {
        self.style.donut()
    }

    pub(super) fn donut(&self) -> Donut {
        let d = gauge_mm(self.drop_gauge);
        let ro = self.width_mm.clamp(15.0, 80.0) / 2.0;
        let ri = (self.hole_mm.clamp(3.0, 40.0) / 2.0).min(ro - 3.0);
        let t = self.thick_mm.clamp(2.0, 15.0);
        let n = if self.style == WrapStyle::DonutSpokes {
            self.spokes.clamp(3, 7) as usize
        } else {
            1
        };
        let bead_r = self.bead_mm.clamp(2.0, 14.0) / 2.0;
        // The middle one, then pairs either side, evenly across the top.
        let step = (1.6 / (n as f64 - 1.0).max(1.0)).min(0.42);
        let mut spokes = vec![0.0];
        for j in 1..=n / 2 {
            spokes.push(-(j as f64) * step);
            spokes.push(j as f64 * step);
        }
        let mut b = Donut {
            d,
            ro,
            ri,
            t,
            spokes,
            ya: 0.0,
            y_ac: 0.0,
            y_bot: 0.0,
            y_lc: 0.0,
            rl: (self.bail_mm.clamp(2.0, 12.0) + d) / 2.0,
            wraps: self.wraps.clamp(2, 8),
            bind_turns: if n == 1 { SHORT_TURNS } else { BUNDLE_TURNS },
            spiral: None,
            hole_bead: None,
            bail_beads: self.bail_beads.min(3) as usize,
            br: bead_r,
            y_bt: 0.0,
            spoke_bead: None,
        };
        if self.style == WrapStyle::DonutHoleBead {
            // Room for some wire each side of it.
            b.hole_bead = Some(bead_r.min(ri - d - 0.6).max(1.0));
        }
        if self.style == WrapStyle::DonutSpokes && self.spoke_beads {
            // No wider than the room between spokes, or across the front.
            let gap = (b.spokes[1] - b.spokes[0]).abs() * (ro + ri) / 2.0;
            b.spoke_bead = Some(bead_r.min(0.45 * gap).min(0.3 * (ro - ri)).max(1.0));
        }
        let step_y = 1.1 * d;
        b.ya = b.bundle_from() - 2.0 - b.bundle_r();
        b.y_ac = b.ya - b.bind_turns as f64 * step_y;
        b.y_bt = b.y_ac - 2.0 * b.br * b.bail_beads as f64;
        b.y_bot = b.y_bt - b.wraps as f64 * step_y - 0.6;
        b.y_lc = b.y_bot - b.rl;
        if self.style == WrapStyle::DonutSpiral {
            let so = 0.42 * (ro - ri);
            b.spiral = Some((2.1, so, (1.2 * d).min(so * 0.6)));
        }
        b
    }

    /// Where the necklace goes through the loop, mm from the donut's centre.
    pub(super) fn donut_cord_y(&self) -> f64 {
        self.donut().y_lc
    }

    /// Every wire's path, finished, and which is which: (path, is the binding
    /// or a thin part). For cutting, each spoke's wire is round the donut and
    /// both its ends; the long end also has the stem, loop, neck and tail,
    /// the binding end its turns.
    fn donut_cuts(&self) -> (f64, f64, usize) {
        let b = self.donut();
        if b.hole_bead.is_some() {
            // One wire: both sides, the binding, the loop and the neck.
            let sides: f64 = [true, false]
                .into_iter()
                .flat_map(|left| b.side_paths(left))
                .map(|(pts, _)| len3(&pts))
                .sum();
            let (stem, lp) = b.stem_and_loop();
            let long = sides + len3(&stem) + len3(&lp) + len3(&b.neck()) + len3(&b.binding()) + 30.0;
            return (long, 0.0, 0);
        }
        let n = b.spokes.len();
        let mut each = 0.0f64;
        let mut long = 0.0;
        for k in 0..n {
            let (r, f, bk) = b.spoke_paths(k);
            let l = len3(&r) + len3(&f) + len3(&bk) + 20.0;
            if k == 0 {
                let (stem, lp) = b.stem_and_loop();
                long = l + len3(&stem) + len3(&lp) + len3(&b.neck()) + len3(&b.binding()) + len3(&b.tail()) + 10.0;
            } else {
                each = each.max(l);
            }
        }
        (long, each, n - 1)
    }

    /// The finished piece (or as far as `p` has got) in 3D.
    pub(super) fn donut_scene_at(&self, metal: Metal, p: &DonutProgress) -> Scene3d {
        let b = self.donut();
        let beads = self.donut_beads_at(&b, p);
        self.donut_scene_with(&b, self.donut_tubes_at(&b, metal, p), self.donut_mesh(&b), &beads)
    }

    /// The wire (and necklace) as far as `p` has got, without the stone:
    /// the stone's mesh is slow to make, so the drawing and the animation
    /// frames don't make it each time.
    fn donut_tubes_at(&self, b: &Donut, metal: Metal, p: &DonutProgress) -> Vec<Tube> {
        let d = b.d;
        let rgb = metal.rgb();
        let mut tubes: Vec<Tube> = Vec::new();
        let mut faced = |pts: Vec<[f64; 3]>, faces: Vec<Option<[f64; 3]>>| {
            if pts.len() > 1 {
                let faces = if faces.len() >= pts.len() {
                    faces[..pts.len()].to_vec()
                } else {
                    vec![None; pts.len()]
                };
                tubes.push(Tube { faces, pts, d, rgb });
            }
        };
        let n = if b.hole_bead.is_some() { 0 } else { b.spokes.len() };
        if b.hole_bead.is_some() {
            // From the bead out both ways, round the donut at the sides, up the edges.
            for left in [true, false] {
                let [across, coil, up] = b.side_paths(left);
                for ((pts, faces), u) in [(across, p.thread), (coil, p.coil), (up, p.legs)] {
                    if u > 0.0 {
                        let part = prefix(&pts, ease(u));
                        let mut f = faces[..part.len().min(faces.len())].to_vec();
                        while f.len() < part.len() {
                            f.push(f.last().copied().flatten());
                        }
                        faced(part, f);
                    }
                }
            }
        }
        for k in 0..n {
            // Each spoke goes on in turn; round the donut, out from the hole both ways.
            let u = ease((p.thread * n as f64 - k as f64).clamp(0.0, 1.0));
            if u <= 0.0 {
                continue;
            }
            let (round, front, back) = b.spoke_paths(k);
            let faces = b.round_faces(k, round.len() - 1);
            let mid = round.len() / 2;
            let half = (mid as f64 * u).round() as usize;
            let (i0, i1) = (mid - half.min(mid), (mid + half).min(round.len() - 1));
            faced(round[i0..=i1].to_vec(), faces[i0..=i1].to_vec());
            if p.legs > 0.0 {
                let ul = ease(p.legs);
                for (end, is_front) in [(&front, true), (&back, false)] {
                    let faces = b.end_faces(k, end, is_front);
                    let part = prefix(end, ul);
                    let mut f = faces[..part.len().min(faces.len())].to_vec();
                    while f.len() < part.len() {
                        f.push(f.last().copied().flatten());
                    }
                    faced(part, f);
                }
            }
        }
        if p.bind > 0.0 {
            faced(prefix(&b.binding(), p.bind), vec![]);
        }
        if p.beads > 0.0 && p.lp <= 0.0 {
            // The long end straight up, for threading the beads on.
            let (stem, lp) = b.stem_and_loop();
            let len = len3(&stem) + len3(&lp);
            faced(line([0.0, b.y_ac, 0.0], [0.0, b.y_ac - len, 0.0], 0.5), vec![]);
        }
        if p.lp > 0.0 {
            let (stem, lp) = b.stem_and_loop();
            let mut path = stem;
            path.extend(lp.into_iter().skip(1));
            faced(prefix(&path, ease(p.lp)), vec![]);
        }
        if p.wraps > 0.0 {
            faced(prefix(&b.neck(), p.wraps), vec![]);
        }
        if p.tail > 0.0 {
            let (pts, faces) = b.tail_faced();
            let part = prefix(&pts, ease(p.tail));
            // (The cut-off point keeps the face of the one before it.)
            let mut f = faces[..part.len().min(faces.len())].to_vec();
            while f.len() < part.len() {
                f.push(f.last().copied().flatten());
            }
            faced(part, f);
        }
        if p.necklace {
            let reach = b.rl * 2.0 + 7.0;
            tubes.push(Tube {
                pts: vec![[-reach, b.y_lc, 0.0], [reach, b.y_lc, 0.0]],
                d: 1.5,
                rgb: [150, 146, 140],
                faces: vec![],
            });
        }
        tubes
    }

    fn donut_scene_with(&self, b: &Donut, tubes: Vec<Tube>, stone: StoneMesh, beads: &[BeadAt]) -> Scene3d {
        let top = b.y_lc - b.rl;
        let rgb = self.bead_rgb();
        Scene3d {
            stone,
            tubes: hide_in_beads(tubes, beads),
            bead: None,
            beads: beads.iter().map(|&(c, r)| (c, r, rgb)).collect(),
            centre: [0.0, (top + b.ro) / 2.0, 0.0],
            shell: [b.ro, b.ro, b.t / 2.0, 0.0],
            // A ring of stone isn't one round shape, so wire and stone are
            // simply drawn farthest first.
            depth_only: true,
            ..Scene3d::default()
        }
    }

    pub(super) fn donut_scene(&self, metal: Metal) -> Scene3d {
        self.donut_scene_at(metal, &DonutProgress::done())
    }

    /// The stone's mesh and the animation's size (round the finished
    /// piece), made once for a whole animation.
    /// The beads' colour.
    fn bead_rgb(&self) -> [u8; 3] {
        PRESETS.get(self.bead_look).unwrap_or(&PRESETS[0]).colour
    }

    /// The beads on so far, where they are (the ones above the donut slide
    /// down the long end as they go on).
    fn donut_beads_at(&self, b: &Donut, p: &DonutProgress) -> Vec<BeadAt> {
        let mut v = Vec::new();
        if let Some(sb) = b.spoke_bead {
            // Each spoke's bead goes on with it.
            let n = b.spokes.len() as f64;
            for (k, &th) in b.spokes.iter().enumerate() {
                if p.thread * n - k as f64 > 0.3 {
                    v.push((b.section(th, FRAC_PI_2, sb), sb));
                }
            }
        }
        if let Some(hb) = b.hole_bead {
            if p.thread > 0.0 {
                v.push(([0.0, 0.0, 0.0], hb));
            }
        }
        // They start near the top of the straight long end.
        let (stem, lp) = b.stem_and_loop();
        let slide = ((len3(&stem) + len3(&lp)) * 0.85 - 2.0 * b.br * b.bail_beads as f64).max(0.0);
        for i in 0..b.bail_beads {
            let u = ease((p.beads * b.bail_beads as f64 - i as f64).clamp(0.0, 1.0));
            if u > 0.0 {
                let y = b.y_ac - b.br * (2 * i + 1) as f64 - (1.0 - u) * slide;
                v.push(([0.0, y, 0.0], b.br));
            }
        }
        v
    }

    pub(super) fn donut_cache(&self, metal: Metal) -> Box<(StoneMesh, f64)> {
        let scene = self.donut_scene(metal);
        let r = scene.radius() * 1.05;
        Box::new((scene.stone, r))
    }

    /// The piece seen from the front, as a drawing: the wire in front of the
    /// stone drawn over it, the wire behind it under it (showing through the
    /// hole and round the edge).
    pub(super) fn donut_draw(&self, p: &DonutProgress, metal: Metal) -> AnimFrame {
        let b = self.donut();
        let tubes = self.donut_tubes_at(&b, metal, p);
        let mut f = AnimFrame {
            stone: Some(self.stone_rect()),
            ..AnimFrame::default()
        };
        let mut back = Vec::new();
        let mut front = Vec::new();
        // The loop is turned sideways: show it as a narrow oval, as the
        // briolettes do, rather than edge on.
        let y_loop = b.y_bot;
        for t in &tubes {
            let mut t = t.clone();
            for q in t.pts.iter_mut() {
                if q[1] < y_loop {
                    q[0] -= 0.42 * q[2];
                }
            }
            let t = &t;
            // The necklace goes behind.
            let thin = t.rgb == [150, 146, 140];
            // Split where it passes from in front of the donut to behind it.
            let mut run: Vec<(f64, f64)> = Vec::new();
            let mut run_front = t.pts[0][2] >= -1e-6;
            for q in &t.pts {
                let is_front = q[2] >= -1e-6;
                if is_front != run_front {
                    let last = run.last().copied();
                    if run.len() > 1 {
                        let out = if run_front && !thin { &mut front } else { &mut back };
                        shaded_wire(out, &run, false, t.d, t.rgb, if run_front { 1.0 } else { 0.85 });
                    }
                    run = last.into_iter().collect();
                    run_front = is_front;
                }
                run.push((q[0], q[1]));
            }
            if run.len() > 1 {
                let out = if run_front && !thin { &mut front } else { &mut back };
                shaded_wire(out, &run, false, t.d, t.rgb, if run_front { 1.0 } else { 0.85 });
            }
        }
        // The beads, over the wire through them.
        let rgb = self.bead_rgb();
        for (c, r) in self.donut_beads_at(&b, p) {
            bead_strokes(&mut front, (c[0], c[1]), r, rgb);
        }
        f.back = back;
        f.front = front;
        f
    }

    /// The donut as a picture: a ring of stone in its Bead Maker look,
    /// shaded round both edges, the hole see-through.
    pub(super) fn donut_picture(&self) -> Rgba {
        let preset = PRESETS.get(self.look).unwrap_or(&PRESETS[0]);
        let w = self.width_mm.clamp(15.0, 80.0);
        let spec = BeadSpec {
            material: preset.material,
            colour: preset.colour,
            colour2: preset.colour2,
            width_mm: w,
            height_mm: w,
            seed: self.seed,
            ..BeadSpec::default()
        };
        let circle: Vec<(f64, f64)> = (0..160)
            .map(|i| {
                let a = TAU * i as f64 / 160.0;
                (w / 2.0 * a.cos(), w / 2.0 * a.sin())
            })
            .collect();
        let mut pic = beadmaker::render_cabochon(&spec, &circle, 0.12);
        let b = self.donut();
        let (cx, cy) = (pic.width as f64 / 2.0, pic.height as f64 / 2.0);
        let mm = pic.width as f64 / w;
        let light = norm3([-0.45, -0.6, 0.66]);
        for y in 0..pic.height {
            for x in 0..pic.width {
                let (dx, dy) = ((x as f64 + 0.5 - cx) / mm, (y as f64 + 0.5 - cy) / mm);
                let rho = dx.hypot(dy);
                let o = ((y * pic.width + x) * 4) as usize;
                if rho < b.ri || rho > b.ro {
                    // Soft edges, a pixel wide.
                    let edge = (rho - b.ro).max(b.ri - rho) * mm;
                    let a = (1.0 - edge).clamp(0.0, 1.0);
                    pic.pixels[o + 3] = (pic.pixels[o + 3] as f64 * a) as u8;
                    if a <= 0.0 {
                        continue;
                    }
                }
                // The surface's slope across the band: rounded at both edges.
                let e = 0.05;
                let dh = (b.half_t((rho + e).min(b.ro)) - b.half_t((rho - e).max(b.ri))) / (2.0 * e);
                let (ux, uy) = if rho > 1e-9 { (dx / rho, dy / rho) } else { (0.0, 0.0) };
                let n = norm3([-dh * ux, -dh * uy, 1.0]);
                let lam = (n[0] * light[0] + n[1] * light[1] + n[2] * light[2]).max(0.0);
                let spec_l = lam.powf(30.0) * 0.45;
                let k = 0.55 + 0.6 * lam;
                for c in 0..3 {
                    let v = pic.pixels[o + c] as f64 * k + 255.0 * spec_l;
                    pic.pixels[o + c] = v.clamp(0.0, 255.0) as u8;
                }
            }
        }
        pic
    }

    /// The donut in 3D: its rounded ring, carrying the picture front and back.
    fn donut_mesh(&self, b: &Donut) -> StoneMesh {
        let w = b.ro * 2.0;
        let mut mesh = StoneMesh::default();
        let (na, nc) = (96usize, 40usize);
        let uv_of = |x: f64, y: f64| -> [f32; 2] { [(0.5 + x / w) as f32, (0.5 + y / w) as f32] };
        for i in 0..na {
            let th = TAU * i as f64 / na as f64;
            for j in 0..nc {
                let psi = TAU * j as f64 / nc as f64;
                let p = b.section(th, psi, 0.0);
                let q = b.section(th, psi, 0.01);
                let n = norm3([q[0] - p[0], q[1] - p[1], q[2] - p[2]]);
                mesh.verts.push(p);
                mesh.normals.push(n);
                mesh.uv.push(uv_of(p[0], p[1]));
            }
        }
        for i in 0..na {
            for j in 0..nc {
                let (i2, j2) = ((i + 1) % na, (j + 1) % nc);
                let (a, bb, c, dd) = (i * nc + j, i2 * nc + j, i * nc + j2, i2 * nc + j2);
                // The faces carry the picture; the rounded edges are plain.
                let psi = TAU * (j as f64 + 0.5) / nc as f64;
                let textured = psi.sin().abs() > 0.5;
                mesh.tris.push(([a, bb, c], textured));
                mesh.tris.push(([bb, dd, c], textured));
            }
        }
        for (t, _) in &mut mesh.tris {
            let (a, bb, c) = (mesh.verts[t[0]], mesh.verts[t[1]], mesh.verts[t[2]]);
            let e1 = [bb[0] - a[0], bb[1] - a[1], bb[2] - a[2]];
            let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let n = [
                e1[1] * e2[2] - e1[2] * e2[1],
                e1[2] * e2[0] - e1[0] * e2[2],
                e1[0] * e2[1] - e1[1] * e2[0],
            ];
            let want = mesh.normals[t[0]];
            if n[0] * want[0] + n[1] * want[1] + n[2] * want[2] < 0.0 {
                t.swap(1, 2);
            }
        }
        // The sides' colour: the average of a small piece of the same stone
        // (the whole picture is slow to make).
        let preset = PRESETS.get(self.look).unwrap_or(&PRESETS[0]);
        let spec = BeadSpec {
            material: preset.material,
            colour: preset.colour,
            colour2: preset.colour2,
            width_mm: 10.0,
            height_mm: 10.0,
            seed: self.seed,
            ..BeadSpec::default()
        };
        let sq = [(-5.0, -5.0), (5.0, -5.0), (5.0, 5.0), (-5.0, 5.0)];
        let pic = beadmaker::render_cabochon(&spec, &sq, 0.12);
        let (mut sum, mut cnt) = ([0.0f64; 3], 0.0);
        for px in pic.pixels.chunks(4) {
            if px[3] > 200 {
                for c in 0..3 {
                    sum[c] += px[c] as f64;
                }
                cnt += 1.0;
            }
        }
        mesh.side_rgb = if cnt > 0.0 {
            sum.map(|v| (v / cnt * 0.85) as u8)
        } else {
            [128, 128, 128]
        };
        mesh
    }

    /// What to buy, cut and do.
    pub(super) fn donut_report(&self, metal: Metal) -> WireReport {
        let b = self.donut();
        let mut r = WireReport::default();
        let (long, each, others) = self.donut_cuts();
        let total = long + each * others as f64;
        let mm = |v: f64| {
            let s = format!("{v:.1}");
            s.trim_end_matches(".0").to_string()
        };
        let (drop, width) = self.size_mm();
        r.summary.push(format!(
            "Stone: {} mm donut (pi stone), {} mm hole, {} mm thick",
            mm(self.width_mm),
            mm(self.hole_mm),
            mm(self.thick_mm)
        ));
        r.summary.push(format!(
            "Pendant: {:.1} cm from the top of the loop, {:.1} cm across",
            drop / 10.0,
            width / 10.0
        ));
        r.length_inches = drop / 25.4;
        r.wire_inches = total / 25.4;
        r.summary.push(format!(
            "Wire: {:.1} in of {} ga round (half hard), {}",
            total / 25.4,
            self.drop_gauge,
            metal.in_text()
        ));
        r.items.push((
            1,
            format!(
                "Donut {}mm, {}mm hole {}",
                mm(self.width_mm),
                mm(self.hole_mm),
                self.look_name()
            ),
        ));
        r.items.push((
            (total / 25.4).ceil() as usize,
            format!("Wire {}ga {} half-hard round (inches)", self.drop_gauge, metal.key()),
        ));
        // The beads, all one kind.
        let n_beads = b.bail_beads + b.hole_bead.map_or(0, |_| 1) + b.spoke_bead.map_or(0, |_| b.spokes.len());
        let bead_name = PRESETS.get(self.bead_look).map_or("", |p| p.name);
        let bead_mm = |r: f64| mm((r * 20.0).round() / 10.0);
        // (A bead in the hole or on a spoke may be smaller than asked, to fit.)
        let size = b.hole_bead.or(b.spoke_bead).unwrap_or(b.br);
        let mut kinds = vec![(n_beads - b.bail_beads, size), (b.bail_beads, b.br)];
        if (size - b.br).abs() < 0.05 {
            kinds = vec![(n_beads, b.br)];
        }
        kinds.retain(|k| k.0 > 0);
        if !kinds.is_empty() {
            let list: Vec<String> = kinds.iter().map(|&(n, r)| format!("{n} x {} mm", bead_mm(r))).collect();
            r.summary.push(format!("Beads: {} {}", list.join(" and "), bead_name));
            for (n, r2) in kinds {
                r.items.push((n, format!("Bead {}mm {}", bead_mm(r2), bead_name)));
            }
        }
        if others == 0 {
            r.cut_list.push(format!(
                "Cut 1 x {:.2} in ({:.0} mm) of {} ga round",
                long / 25.4,
                long,
                self.drop_gauge
            ));
        } else {
            r.cut_list.push(format!(
                "Cut 1 x {:.2} in ({:.0} mm) of {} ga round for the middle wire (it makes the loop)",
                long / 25.4,
                long,
                self.drop_gauge
            ));
            r.cut_list.push(format!(
                "Cut {others} x {:.2} in ({:.0} mm) of {} ga round for the other spokes",
                each / 25.4,
                each,
                self.drop_gauge
            ));
        }
        let above = -self.donut().ro - b.ya;
        let mut step = 0;
        let mut s = |t: String| {
            step += 1;
            r.steps.push(format!("{step}. {t}"));
        };
        let beads_word = |n: usize| if n == 1 { "bead" } else { "beads" };
        if let Some(hb) = b.hole_bead {
            s("Cut the wire as in the cut list and straighten it.".into());
            s(format!(
                "Thread the {} mm bead to the middle of the wire. Hold it in the middle of the hole, with the wire running across the hole to the left and right.",
                bead_mm(hb)
            ));
            s(format!(
                "Wrap each end round the donut {SIDE_TURNS} times at its side: over the front first, then round the back and through the hole, moving up a little each turn, so it finishes at the outside edge."
            ));
            s(format!(
                "Bring both ends up the outside edge to the top, so they meet about {} mm above it. Keep them snug against the stone.",
                mm(above)
            ));
            s(format!(
                "Where they meet, bend the left end straight up. Wrap the right end round it {SHORT_TURNS} times and trim it close, pressing the end in with chain-nose pliers."
            ));
        } else if others == 0 {
            s("Cut the wire as in the cut list and straighten it.".into());
            s(format!(
                "Thread it through the hole from the front, round the top of the donut, leaving a short end of about {SHORT_END} mm at the back."
            ));
            s(format!(
                "Bring both ends up, one over the front and one over the back, so they meet about {} mm above the top. Keep them snug against the stone.",
                mm(above)
            ));
            s(format!(
                "Where they meet, bend the long end straight up. Wrap the short end round it {SHORT_TURNS} times and trim it close, pressing the end in with chain-nose pliers."
            ));
        } else {
            s(format!(
                "Cut the wires as in the cut list ({} in all: one longer, for the loop) and straighten them.",
                others + 1
            ));
            s(format!(
                "{}Thread each wire through the hole and round the donut, spacing the {} wires evenly across its top like spokes, the long one in the middle. Leave the ends at the front and back about the same length.{}",
                if b.spoke_bead.is_some() { "Thread a bead to the middle of each wire. " } else { "" },
                others + 1,
                if b.spoke_bead.is_some() { " Each bead sits in the middle of the front of the donut." } else { "" }
            ));
            s(format!(
                "Bring the ends up: the middle wire's straight up the front and back, the others along the outside edge of the donut to the top. Gather all the ends together about {} mm above the top.",
                mm(above)
            ));
            s(format!(
                "Take the middle wire's back end and wrap it tightly round all the others {BUNDLE_TURNS} times. Trim all the ends except the middle wire's long front one just above the wraps, and press them in."
            ));
        }
        if b.bail_beads > 0 {
            s(format!(
                "Thread {} {} mm {} onto the long end, down onto the wraps.",
                b.bail_beads,
                bead_mm(b.br),
                beads_word(b.bail_beads)
            ));
        }
        s(format!(
            "About {} mm above {}, bend the long end over and make a {} mm loop round the round-nose pliers. Turn the loop sideways, so the necklace goes through it from side to side.",
            mm(b.y_bt - b.y_bot),
            if b.bail_beads > 0 { "the beads" } else { "that" },
            mm(self.bail_mm)
        ));
        if b.spiral.is_some() {
            s(format!(
                "Wrap the tail round the neck {} times, down to the {}. Don't trim it.",
                b.wraps,
                if b.bail_beads > 0 { beads_word(b.bail_beads) } else { "short end's turns" }
            ));
            s("Bring the tail down over the front of the donut and round along the stone to the right, then roll the end into a flat spiral with round-nose pliers, lying on the stone. Press it down gently so it holds the donut.".into());
        } else {
            s(format!(
                "Wrap the tail round the neck {} times, down to the {}. Trim on the back and press the end in.",
                b.wraps,
                if b.bail_beads > 0 {
                    beads_word(b.bail_beads)
                } else if others == 0 {
                    "short end's turns"
                } else {
                    "binding"
                }
            ));
        }
        s("Don't hammer it: that would break the stone. Hang it on your necklace through the loop.".into());
        r
    }
}

impl StoneAnimation {
    /// How long each step is, in the order of the written steps.
    pub(super) fn donut_secs(wrap: &StoneWrap) -> Vec<f64> {
        donut_stages(wrap).into_iter().map(|x| x.1).collect()
    }

    pub(super) fn donut_progress(&self, t: f64) -> (DonutProgress, usize) {
        let mut p = DonutProgress {
            necklace: false,
            thread: 0.0,
            coil: 0.0,
            legs: 0.0,
            bind: 0.0,
            lp: 0.0,
            wraps: 0.0,
            tail: 0.0,
            beads: 0.0,
        };
        let stages = donut_stages(&self.wrap);
        let mut start = 0.0;
        let mut at = 0;
        for (i, &secs) in self.secs.iter().enumerate() {
            if t < start {
                break;
            }
            at = i;
            let u = ((t - start) / secs).min(1.0);
            match stages.get(i).map_or(Stage::Done, |x| x.0) {
                Stage::Cut => {}
                Stage::Thread => p.thread = u,
                Stage::Coil => p.coil = u,
                Stage::Legs => p.legs = u,
                Stage::Bind => p.bind = u,
                Stage::Beads => p.beads = u,
                Stage::Loop => p.lp = u,
                Stage::Wraps => p.wraps = u,
                Stage::Tail => p.tail = u,
                Stage::Done => p.necklace = true,
            }
            start += secs;
        }
        (p, at)
    }

    /// Show Me How in 3D, turning a little so the wire through the hole shows.
    pub(super) fn donut_frame(&self, t: f64) -> AnimFrame {
        let t = t.clamp(0.0, self.duration());
        let (p, step) = self.donut_progress(t);
        let b = self.wrap.donut();
        let tubes = self.wrap.donut_tubes_at(&b, self.metal, &p);
        // The stone and the size are made once, in `new`.
        let (mesh, radius) = match &self.donut_cache {
            Some(c) => (c.0.clone(), c.1),
            None => {
                let c = self.wrap.donut_cache(self.metal);
                (c.0, c.1)
            }
        };
        let beads = self.wrap.donut_beads_at(&b, &p);
        let mut scene = self.wrap.donut_scene_with(&b, tubes, mesh, &beads);
        scene.fit_radius = Some(radius);
        let last: f64 = self.secs.iter().rev().take(1).sum();
        let total = self.duration();
        // Three-quarter view, and a full turn in the last step.
        let spin = ((t - (total - last)) / last).clamp(0.0, 1.0);
        let view = View3d {
            yaw: 0.6 + TAU * ease(spin),
            pitch: 0.25,
        };
        AnimFrame {
            step,
            scene: Some(Box::new((scene, view))),
            ..AnimFrame::default()
        }
    }

    /// One size for the whole animation: round the finished piece.
    fn donut_radius(&self) -> f64 {
        match &self.donut_cache {
            Some(c) => c.1,
            None => self.wrap.donut_cache(self.metal).1,
        }
    }

    pub(super) fn donut_bounds(&self) -> (f64, f64, f64, f64) {
        let r = self.donut_radius() * PX_PER_MM;
        (-r, -r, r, r)
    }
}
