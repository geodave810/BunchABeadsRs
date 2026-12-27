//! Stone Wraps: the tree of life, a traditional wire pendant.
//!
//! A ring of heavier wire with a wrapped loop (bail) at the top. Thin wires
//! are folded over the bottom of the ring (the roots), their ends gathered and
//! twisted into a trunk, split into branches and twigs, and each end wrapped
//! round the ring, with bead chips (leaves) threaded on near the ring.
//!
//! Millimetres, y down, the ring's centre at (0, 0).

use super::stone3d::coil3;
use super::*;

/// Seen from the front, how much of the bail loop's width shows (it's turned sideways).
const LOOP_SQUASH: f64 = 0.42;
/// Turns of each thin wire round the ring, at the roots and at each end.
const RING_TURNS: u32 = 2;
/// Extra thin wire at each end to hold, mm.
const HOLD: f64 = 15.0;
/// How long one twist of a bundle is, mm.
const TWIST_MM: f64 = 3.2;

/// The stages, in order (Show Me How has one per step).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stage {
    Cut,
    Ring,
    Roots,
    Trunk,
    Branches,
    Leaves,
    Ends,
    Done,
}

/// One thin strand: its middle line through the tree, with how many strands
/// share each point (for the twist), and where its stages begin.
#[derive(Clone, Debug)]
pub(super) struct Strand {
    pub pts: Vec<(f64, f64)>,
    pub bundle: Vec<f64>,
    /// Index into `pts` where the trunk, the branch, the twig and the free end begin.
    pub at: [usize; 4],
    /// Where it ends on the ring (angle, radians).
    pub end_angle: f64,
    pub phase: f64,
}

#[derive(Clone, Debug)]
pub(super) struct Tree {
    /// Ring wire's middle radius and thickness; the thin wire's thickness.
    pub r: f64,
    pub dr: f64,
    pub dt: f64,
    pub strands: Vec<Strand>,
    /// The root wraps' angles (one per wire).
    pub roots: Vec<f64>,
    /// Bail: top of the ring, the top of its wraps, the loop's centre and radius.
    pub y_top: f64,
    pub y_wraps: f64,
    pub y_lc: f64,
    pub rl: f64,
    pub wraps: u32,
    /// Leaves: (strand, place along it 0-1 of its free end, colour 0/1, tilt).
    pub leaves: Vec<(usize, f64, usize, f64)>,
    pub chip: f64,
}

fn lerp(a: (f64, f64), b: (f64, f64), t: f64) -> (f64, f64) {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

/// A smooth curve through `p` (Catmull-Rom), about `step` mm apart; the
/// index in the result where each given point lands.
fn smooth(p: &[(f64, f64)], step: f64) -> (Vec<(f64, f64)>, Vec<usize>) {
    let mut out = vec![p[0]];
    let mut marks = vec![0];
    for i in 0..p.len() - 1 {
        let p0 = if i == 0 { p[0] } else { p[i - 1] };
        let (p1, p2) = (p[i], p[i + 1]);
        let p3 = if i + 2 < p.len() { p[i + 2] } else { p[i + 1] };
        let len = (p2.0 - p1.0).hypot(p2.1 - p1.1);
        let n = (len / step).ceil().max(2.0) as usize;
        for k in 1..=n {
            let t = k as f64 / n as f64;
            let (t2, t3) = (t * t, t * t * t);
            let f = |a: f64, b: f64, c: f64, d: f64| {
                0.5 * (2.0 * b
                    + (-a + c) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
                    + (-a + 3.0 * b - 3.0 * c + d) * t3)
            };
            out.push((f(p0.0, p1.0, p2.0, p3.0), f(p0.1, p1.1, p2.1, p3.1)));
        }
        marks.push(out.len() - 1);
    }
    (out, marks)
}

impl Tree {
    /// A strand's length with the twist, mm.
    pub fn twisted_len(&self, k: usize) -> f64 {
        self.twisted(k, usize::MAX)
            .windows(2)
            .map(|w| ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2) + (w[1].2 - w[0].2).powi(2)).sqrt())
            .sum()
    }

    /// A strand's points with the twist: (x, y, depth), depth > 0 towards you.
    pub fn twisted(&self, k: usize, upto: usize) -> Vec<(f64, f64, f64)> {
        let st = &self.strands[k];
        let n = upto.min(st.pts.len());
        let mut s = 0.0;
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            if i > 0 {
                let (a, b) = (st.pts[i - 1], st.pts[i]);
                s += (b.0 - a.0).hypot(b.1 - a.1);
            }
            let (a, b) = (st.pts[i.saturating_sub(1)], st.pts[(i + 1).min(st.pts.len() - 1)]);
            let t = unit((b.0 - a.0, b.1 - a.1));
            let amp = st.bundle[i];
            let ph = st.phase + s / TWIST_MM * TAU;
            let off = amp * ph.sin();
            out.push((st.pts[i].0 - t.1 * off, st.pts[i].1 + t.0 * off, amp * ph.cos()));
        }
        out
    }
}

impl StoneWrap {
    pub(super) fn is_tree(&self) -> bool {
        self.style == WrapStyle::Tree
    }

    pub(super) fn tree_stages(&self) -> Vec<Stage> {
        let mut v = vec![Stage::Cut, Stage::Ring, Stage::Roots, Stage::Trunk, Stage::Branches];
        if self.leaves > 0 {
            v.push(Stage::Leaves);
        }
        v.extend([Stage::Ends, Stage::Done]);
        v
    }

    pub(super) fn tree(&self) -> Tree {
        let dr = gauge_mm(self.ring_gauge);
        let dt = gauge_mm(self.tree_gauge);
        let r = (self.width_mm.clamp(20.0, 80.0) + dr) / 2.0;
        let inner = r - dr / 2.0 - dt / 2.0;
        let n = self.tree_wires.clamp(3, 16) as usize;
        let s_n = 2 * n;
        // Roots: spread over the bottom of the ring, left to right.
        let spread = (n as f64 * 6.0).clamp(18.0, 50.0).to_radians();
        let roots: Vec<f64> = (0..n)
            .map(|k| {
                let f = if n == 1 { 0.5 } else { k as f64 / (n - 1) as f64 };
                PI / 2.0 + spread * (1.0 - 2.0 * f)
            })
            .collect();
        // Ends: round the upper ring, left to right, leaving the top (the bail) clear.
        let lo = PI / 2.0 + spread + 0.35;
        let hi = PI / 2.0 + TAU - spread - 0.35;
        let gap = 0.16;
        let half = s_n / 2;
        let ends: Vec<f64> = (0..s_n)
            .map(|k| {
                if k < half {
                    let f = (k as f64 + 0.5) / half as f64;
                    lo + (1.5 * PI - gap - lo) * f
                } else {
                    let f = ((k - half) as f64 + 0.5) / (s_n - half) as f64;
                    1.5 * PI + gap + (hi - 1.5 * PI - gap) * f
                }
            })
            .collect();
        let on_ring = |a: f64| (inner * a.cos(), inner * a.sin());
        let base = (0.0, r * 0.40);
        let top = (0.0, -r * 0.02);
        // Branches: 2 or 3 groups of neighbouring ends; twigs: 2 or 3 ends each.
        let nb = if s_n >= 10 { 3 } else { 2 };
        let mut groups: Vec<Vec<Vec<usize>>> = Vec::new();
        let mut k = 0;
        for b in 0..nb {
            let size = s_n / nb + usize::from(b < s_n % nb);
            let members: Vec<usize> = (k..k + size).collect();
            k += size;
            let nt = size.div_ceil(3).max(1);
            let mut twigs = Vec::new();
            let mut j = 0;
            for t in 0..nt {
                let sz = size / nt + usize::from(t < size % nt);
                twigs.push(members[j..j + sz].to_vec());
                j += sz;
            }
            groups.push(twigs);
        }
        let mean = |ix: &[usize]| {
            let (mut x, mut y) = (0.0, 0.0);
            for &i in ix {
                let p = on_ring(ends[i]);
                x += p.0;
                y += p.1;
            }
            (x / ix.len() as f64, y / ix.len() as f64)
        };
        let amp = |m: usize| if m <= 1 { 0.0 } else { dt * 0.5 * (m as f64).sqrt() };
        let mut strands: Vec<Option<Strand>> = vec![None; s_n];
        for twigs in &groups {
            let all: Vec<usize> = twigs.iter().flatten().copied().collect();
            let bnode = lerp(top, mean(&all), 0.40);
            for tw in twigs {
                let tnode = lerp(bnode, mean(tw), 0.45);
                for &j in tw {
                    let root = on_ring(roots[j / 2]);
                    let end = on_ring(ends[j]);
                    let (pts, marks) = smooth(&[root, base, top, bnode, tnode, end], 0.35);
                    // A root is one wire's two ends, twisted round each other.
                    let sizes = [3usize, s_n, all.len(), tw.len(), 1];
                    let mut bundle = vec![0.0; pts.len()];
                    for seg in 0..5 {
                        for b in bundle.iter_mut().take(marks[seg + 1] + 1).skip(marks[seg]) {
                            *b = amp(sizes[seg]);
                        }
                    }
                    // Smooth the changes in thickness.
                    let raw = bundle.clone();
                    for (i, v) in bundle.iter_mut().enumerate() {
                        let (a, b) = (i.saturating_sub(4), (i + 4).min(raw.len() - 1));
                        *v = raw[a..=b].iter().sum::<f64>() / (b - a + 1) as f64;
                    }
                    strands[j] = Some(Strand {
                        pts,
                        bundle,
                        at: [marks[1], marks[2], marks[3], marks[4]],
                        end_angle: ends[j],
                        // A wire's two ends start half a turn apart, so they
                        // twist round each other as a root.
                        phase: (j / 2) as f64 * 2.399_963 + (j % 2) as f64 * PI,
                    });
                }
            }
        }
        let strands: Vec<Strand> = strands.into_iter().map(|s| s.expect("every strand placed")).collect();
        // Leaves near the ring: on the free ends.
        let mut leaves = Vec::new();
        let mut rng = crate::Rng::new(self.wrap_seed.wrapping_mul(7919) ^ 0x7EE);
        let mut unit_rand = || (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64;
        let per = self.leaves.min(3) as usize;
        for j in 0..s_n {
            for q in 0..per {
                let f = 0.78 - q as f64 * 0.22 + (unit_rand() - 0.5) * 0.08;
                let tilt = if (j + q) % 2 == 0 { 0.7 } else { -0.7 } + (unit_rand() - 0.5) * 0.4;
                leaves.push((j, f, (j + q) % 2, tilt));
            }
        }
        let wraps = self.wraps.clamp(2, 8);
        let rl = (self.bail_mm.clamp(2.0, 12.0) + dr) / 2.0;
        let y_top = -r - dr / 2.0;
        let y_wraps = y_top - 1.0 - wraps as f64 * 1.1 * dr;
        let y_lc = y_wraps - 0.6 - rl;
        Tree {
            r,
            dr,
            dt,
            strands,
            roots,
            y_top,
            y_wraps,
            y_lc,
            rl,
            wraps,
            leaves,
            chip: 3.0,
        }
    }

    pub(super) fn tree_cord_y(&self) -> f64 {
        self.tree().y_lc
    }

    /// Thin wire to cut for each wire (two strands), and the ring wire, mm.
    pub(super) fn tree_wire(&self, t: &Tree) -> (f64, f64) {
        let wrap = RING_TURNS as f64 * PI * (t.dr + t.dt);
        let thin = (0..t.strands.len() / 2)
            .map(|w| {
                // Both ends of the wire as twisted (round each other, so
                // longer than the path they follow), measured in 3D.
                let a = t.twisted_len(2 * w) + t.twisted_len(2 * w + 1);
                a + wrap * 3.0 + 2.0 * HOLD
            })
            .fold(0.0, f64::max);
        let ring = TAU * t.r + 2.0 * ((t.y_top - t.y_wraps) + t.wraps as f64 * PI * 2.0 * t.dr) + TAU * t.rl + 30.0;
        (thin, ring)
    }

    /// How far each stage has got, 0-1 (Show Me How); all 1 when finished.
    pub(super) fn tree_draw(&self, p: &BTreeProgress, metal: Metal) -> AnimFrame {
        let t = self.tree();
        let rgb = metal.rgb();
        let preset = PRESETS.get(self.look).unwrap_or(&PRESETS[0]);
        let chip_rgb = chip_colours(preset);
        let mut f = AnimFrame::default();
        let mut back: Vec<WireStroke> = Vec::new();
        let mut front: Vec<WireStroke> = Vec::new();
        let (dr, dt) = (t.dr, t.dt);
        let ease = |u: f64| {
            let u = u.clamp(0.0, 1.0);
            u * u * (3.0 - 2.0 * u)
        };
        // The ring, bent round from the top.
        if p.ring > 0.0 {
            let u = ease(p.ring);
            let n = (120.0 * u).ceil().max(2.0) as usize;
            let a0 = -PI / 2.0;
            let ring: Vec<(f64, f64)> = (0..=n)
                .map(|k| {
                    let a = a0 + TAU * u * k as f64 / n as f64;
                    (t.r * a.cos(), t.r * a.sin())
                })
                .collect();
            shaded_wire(&mut front, &ring, false, dr, rgb, 1.0);
        }
        // The bail: both ends up from the top, wrapped, and a loop turned sideways.
        if p.bail > 0.0 {
            let u = ease(p.bail);
            let stem_top = if p.bail >= 1.0 { t.y_lc + t.rl } else { t.y_top - 6.0 };
            shaded_wire(
                &mut front,
                &[(0.0, t.y_top + dr / 2.0), (0.0, stem_top)],
                false,
                dr,
                rgb,
                1.0,
            );
            if p.bail >= 0.3 {
                let lu = ((u - 0.3) / 0.4).clamp(0.0, 1.0);
                let n = (48.0 * lu).ceil().max(1.0) as usize;
                let pts: Vec<(f64, f64)> = (0..=n)
                    .map(|k| {
                        let a = TAU * lu * k as f64 / n as f64;
                        (-LOOP_SQUASH * t.rl * a.sin(), t.y_lc + t.rl * a.cos())
                    })
                    .collect();
                let (mut bk, mut fr) = (Vec::new(), Vec::new());
                for w in pts.windows(2) {
                    if w[1].0 > 1e-9 {
                        bk.push(w.to_vec())
                    } else {
                        fr.push(w.to_vec())
                    }
                }
                for s in bk {
                    shaded_wire(&mut back, &s, false, dr, rgb, 0.85);
                }
                for s in fr {
                    shaded_wire(&mut front, &s, false, dr, rgb, 1.0);
                }
            }
            let nw = (t.wraps as f64 * ((u - 0.7) / 0.3).clamp(0.0, 1.0)).round() as u32;
            for k in 0..nw {
                let y = t.y_wraps + 0.5 + (k as f64 + 0.5) * 1.1 * dr;
                shaded_wire(
                    &mut front,
                    &[(-dr * 1.2, y + 0.45 * dr), (dr * 1.2, y - 0.45 * dr)],
                    false,
                    dr,
                    rgb,
                    1.0,
                );
            }
            if p.necklace && p.bail >= 1.0 {
                let reach = t.rl * 2.0 + 8.0;
                shaded_wire(
                    &mut back,
                    &[(-reach, t.y_lc), (reach, t.y_lc)],
                    false,
                    1.5,
                    [150, 146, 140],
                    1.0,
                );
            }
        }
        // The thin wires: as far as the work has got.
        let g = p.grow; // 0: folded on the ring; 1: at the trunk; 2: twisted; 3: branches; 4: twigs; 5: at the ring
                        // Each loose end's tip and direction, while it's still loose.
        type Loose = Option<((f64, f64), (f64, f64))>;
        let mut loose: Vec<Loose> = vec![None; t.strands.len()];
        if p.roots > 0.0 {
            let (mut lower, mut upper) = (Vec::new(), Vec::new());
            #[allow(clippy::needless_range_loop)]
            for k in 0..t.strands.len() {
                let st = &t.strands[k];
                let marks = [0, st.at[0], st.at[1], st.at[2], st.at[3], st.pts.len() - 1];
                let stage = g.floor().clamp(0.0, 4.0) as usize;
                let frac = (g - stage as f64).clamp(0.0, 1.0);
                let upto = if g >= 5.0 {
                    st.pts.len()
                } else {
                    let a = marks[stage];
                    let b = marks[stage + 1];
                    (a as f64 + (b - a) as f64 * frac).round() as usize + 1
                };
                let pts = t.twisted(k, upto.max(2));
                // Split into the parts behind and in front of the others.
                let mut run: Vec<(f64, f64)> = Vec::new();
                let mut run_front = pts[0].2 >= 0.0;
                for &(x, y, z) in &pts {
                    let fr = z >= 0.0;
                    if fr != run_front && run.len() > 1 {
                        let last = *run.last().unwrap();
                        if run_front {
                            upper.push(std::mem::take(&mut run))
                        } else {
                            lower.push(std::mem::take(&mut run))
                        }
                        run.push(last);
                        run_front = fr;
                    }
                    run.push((x, y));
                }
                if run.len() > 1 {
                    if run_front {
                        upper.push(run)
                    } else {
                        lower.push(run)
                    }
                }
                // A loose end, still to be placed.
                if g < 1.0 {
                    // Twisting a root: the wire's two ends stand up as a pair,
                    // a little apart, as long as the root still to twist plus
                    // some to hold; they shorten as the twist climbs.
                    let i = (upto.max(2) - 1).min(st.at[0]);
                    let tip = st.pts[i];
                    let base = st.pts[st.at[0]];
                    let rest = path_len(&st.pts[i..=st.at[0]]);
                    // Half towards the base, half straight up, so the pairs
                    // fan out instead of crossing each other.
                    let to_base = unit((base.0 - tip.0, base.1 - tip.1));
                    let toward = unit((to_base.0 * 0.5, to_base.1 * 0.5 - 0.5));
                    let a = if k % 2 == 0 { 0.12 } else { -0.12 };
                    let (sn, cs) = f64::sin_cos(a);
                    let dir = (toward.0 * cs - toward.1 * sn, toward.0 * sn + toward.1 * cs);
                    let len = rest * 0.8 + 7.0;
                    upper.push(vec![tip, (tip.0 + dir.0 * len, tip.1 + dir.1 * len)]);
                    loose[k] = Some((tip, dir));
                } else if g < 5.0 {
                    let tip = st.pts[(upto.max(2) - 1).min(st.pts.len() - 1)];
                    let prev = st.pts[(upto.max(2)).saturating_sub(4).min(st.pts.len() - 1)];
                    let dir = unit((tip.0 - prev.0, tip.1 - prev.1 - 0.4));
                    let len = 7.0 * (1.0 - 0.3 * (g / 5.0));
                    upper.push(vec![tip, (tip.0 + dir.0 * len, tip.1 + dir.1 * len)]);
                    loose[k] = Some((tip, dir));
                }
            }
            for s in lower {
                shaded_wire(&mut front, &s, false, dt, rgb, 0.8);
            }
            for s in upper {
                shaded_wire(&mut front, &s, false, dt, rgb, 1.0);
            }
            // The roots' turns round the ring (each wire's middle).
            for &a in &t.roots {
                ring_turns(&mut front, &t, a, rgb);
            }
        }
        // Leaves.
        if p.leaves > 0.0 {
            let n = (t.leaves.len() as f64 * p.leaves).round() as usize;
            for &(j, at, c, tilt) in t.leaves.iter().take(n) {
                let st = &t.strands[j];
                let a = st.at[3];
                let i = a + ((st.pts.len() - 1 - a) as f64 * at) as usize;
                let i = i.min(st.pts.len() - 2);
                // Not there yet: threaded on the loose end.
                let reached = g >= 5.0 || (g >= 4.0 && g - 4.0 >= at);
                let (p0, d) = match (reached, loose[j]) {
                    (false, Some((tip, dir))) => {
                        let q = (at * 10.0) as usize % 3;
                        (
                            (
                                tip.0 + dir.0 * (2.0 + q as f64 * 1.6),
                                tip.1 + dir.1 * (2.0 + q as f64 * 1.6),
                            ),
                            dir,
                        )
                    }
                    _ => {
                        let (p0, p1) = (st.pts[i], st.pts[i + 1]);
                        (p0, unit((p1.0 - p0.0, p1.1 - p0.1)))
                    }
                };
                let (s, co) = tilt.sin_cos();
                let d = (d.0 * co - d.1 * s, d.0 * s + d.1 * co);
                let len = t.chip * 0.22;
                shaded_wire(
                    &mut front,
                    &[
                        (p0.0 - d.0 * len, p0.1 - d.1 * len),
                        (p0.0 + d.0 * len, p0.1 + d.1 * len),
                    ],
                    false,
                    t.chip,
                    chip_rgb[c],
                    1.0,
                );
            }
        }
        // The ends' turns round the ring.
        if g >= 5.0 {
            let n = (t.strands.len() as f64 * p.ends).round() as usize;
            for st in t.strands.iter().take(n) {
                ring_turns(&mut front, &t, st.end_angle, rgb);
            }
        }
        f.back = back;
        f.front = front;
        f
    }

    /// What to buy, cut and do.
    pub(super) fn tree_report(&self, metal: Metal) -> WireReport {
        let t = self.tree();
        let (thin, ring) = self.tree_wire(&t);
        let n = t.strands.len() / 2;
        let mut r = WireReport::default();
        let (drop, width) = self.size_mm();
        let mm = |v: f64| {
            let s = format!("{v:.1}");
            s.trim_end_matches(".0").to_string()
        };
        r.summary.push(format!(
            "Tree of life: a {} mm ring, {} wires ({} branch ends){}",
            mm(self.width_mm),
            n,
            2 * n,
            if self.leaves > 0 {
                format!(", {} {} leaves", t.leaves.len(), self.look_name().to_lowercase())
            } else {
                String::new()
            }
        ));
        r.summary.push(format!(
            "Pendant: {:.1} cm from the top of the loop, {:.1} cm across",
            drop / 10.0,
            width / 10.0
        ));
        r.length_inches = drop / 25.4;
        let total = thin * n as f64 + ring;
        r.wire_inches = total / 25.4;
        r.summary.push(format!(
            "Wire: {:.1} in of {} ga round (half hard) for the ring, {:.1} in of {} ga (dead soft) for the tree, {}",
            ring / 25.4,
            self.ring_gauge,
            thin * n as f64 / 25.4,
            self.tree_gauge,
            metal.in_text()
        ));
        r.items.push((
            (ring / 25.4).ceil() as usize,
            format!("Wire {}ga {} half-hard round (inches)", self.ring_gauge, metal.key()),
        ));
        r.items.push((
            (thin * n as f64 / 25.4).ceil() as usize,
            format!("Wire {}ga {} dead-soft round (inches)", self.tree_gauge, metal.key()),
        ));
        if !t.leaves.is_empty() {
            r.items.push((
                t.leaves.len(),
                format!("Chip beads {} (about 3-5 mm)", self.look_name()),
            ));
        }
        r.cut_list.push(format!(
            "Ring: cut 1 x {:.2} in ({:.0} mm) of {} ga",
            ring / 25.4,
            ring,
            self.ring_gauge
        ));
        r.cut_list.push(format!(
            "Tree: cut {n} x {:.2} in ({:.0} mm) of {} ga",
            thin / 25.4,
            thin,
            self.tree_gauge
        ));
        let nb = if 2 * n >= 10 { 3 } else { 2 };
        let trunk = path_len(&t.strands[0].pts[t.strands[0].at[0]..=t.strands[0].at[1]]);
        let mut step = 0;
        let mut s = |x: String| {
            step += 1;
            r.steps.push(format!("{step}. {x}"));
        };
        for st in self.tree_stages() {
            match st {
                Stage::Cut => s("Cut the wires as in the cut list and straighten them.".into()),
                Stage::Ring => s(format!(
                    "Bend the ring wire round something {} mm across (a jar, a ring mandrel) so the ends cross at the top. Bend both ends straight up together, wrap one round the other {} times and trim it. Make a {} mm loop with the other, turn it sideways (the necklace goes through it from side to side) and wrap it down to the first wraps.",
                    mm(self.width_mm),
                    t.wraps,
                    mm(self.bail_mm)
                )),
                Stage::Roots => s(format!(
                    "Fold each thin wire in half over the bottom of the ring and wrap it {RING_TURNS} times, so both ends point up into the ring, the {n} wires spaced side by side across the bottom. Twist each wire's two ends together from the ring up to the middle: these are the roots."
                )),
                Stage::Trunk => s(format!(
                    "Gather all {} ends in the middle and twist them together for about {} mm: the trunk. Hold the roots flat and turn the bundle, not the ring.",
                    2 * n,
                    mm(trunk)
                )),
                Stage::Branches => s(format!(
                    "Split the ends into {nb} branches and twist each for a few millimetres, then split each branch into twigs of two or three ends and twist those a little, spreading them towards the ring."
                )),
                Stage::Leaves => s(format!(
                    "Thread {} chip bead{} onto each end, the leaves.",
                    self.leaves,
                    if self.leaves == 1 { "" } else { "s" }
                )),
                Stage::Ends => s(format!(
                    "Take each end to its own place round the top of the ring, wrap it {RING_TURNS} times round the ring, and trim it on the back. Press the ends in with chain-nose pliers."
                )),
                Stage::Done => s("Shape the branches with your fingers so the tree fills the ring evenly. Don't hammer it: the thin wire and chips would break.".into()),
            }
        }
        r
    }

    /// The tree in 3D.
    pub(super) fn tree_scene(&self, metal: Metal) -> Scene3d {
        let t = self.tree();
        let rgb = metal.rgb();
        let preset = PRESETS.get(self.look).unwrap_or(&PRESETS[0]);
        let mut tubes = Vec::new();
        let mut tube = |pts: Vec<[f64; 3]>, d: f64, rgb: [u8; 3]| {
            if pts.len() > 1 {
                tubes.push(Tube {
                    faces: vec![None; pts.len()],
                    pts,
                    d,
                    rgb,
                });
            }
        };
        let ring: Vec<[f64; 3]> = (0..=120)
            .map(|k| {
                let a = TAU * k as f64 / 120.0;
                [t.r * a.cos(), t.r * a.sin(), 0.0]
            })
            .collect();
        tube(ring, t.dr, rgb);
        for k in 0..t.strands.len() {
            let pts: Vec<[f64; 3]> = t.twisted(k, usize::MAX).iter().map(|&(x, y, z)| [x, y, z]).collect();
            tube(pts, t.dt, rgb);
        }
        let mut turns = |a: f64| {
            let c = [t.r * a.cos(), t.r * a.sin(), 0.0];
            let along = [-a.sin(), a.cos(), 0.0];
            let out = [a.cos(), a.sin(), 0.0];
            let rr = t.dr / 2.0 + t.dt / 2.0;
            tube(
                coil3(c, along, out, [0.0, 0.0, 1.0], rr, rr, t.dt, RING_TURNS),
                t.dt,
                rgb,
            );
        };
        for &a in &t.roots {
            turns(a);
        }
        for st in &t.strands {
            turns(st.end_angle);
        }
        for &(j, at, c, tilt) in &t.leaves {
            let st = &t.strands[j];
            let a = st.at[3];
            let i = (a + ((st.pts.len() - 1 - a) as f64 * at) as usize).min(st.pts.len() - 2);
            let (p0, p1) = (st.pts[i], st.pts[i + 1]);
            let d = unit((p1.0 - p0.0, p1.1 - p0.1));
            let (s, co) = tilt.sin_cos();
            let d = (d.0 * co - d.1 * s, d.0 * s + d.1 * co);
            let len = t.chip * 0.35;
            let col = chip_colours(preset)[c];
            tube(
                vec![
                    [p0.0 - d.0 * len, p0.1 - d.1 * len, 0.0],
                    [p0.0 + d.0 * len, p0.1 + d.1 * len, 0.0],
                ],
                t.chip,
                col,
            );
        }
        // The bail.
        tube(
            vec![[0.0, t.y_top + t.dr / 2.0, 0.0], [0.0, t.y_lc + t.rl, 0.0]],
            t.dr,
            rgb,
        );
        tube(
            coil3(
                [0.0, (t.y_top + t.y_wraps) / 2.0, 0.0],
                [0.0, -1.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
                t.dr * 1.2,
                t.dr * 1.2,
                t.dr,
                t.wraps,
            ),
            t.dr,
            rgb,
        );
        let lp: Vec<[f64; 3]> = (0..=48)
            .map(|k| {
                let a = TAU * k as f64 / 48.0;
                [0.0, t.y_lc + t.rl * a.cos(), t.rl * a.sin()]
            })
            .collect();
        tube(lp, t.dr, rgb);
        let reach = t.rl * 2.0 + 8.0;
        tube(vec![[-reach, t.y_lc, 0.0], [reach, t.y_lc, 0.0]], 1.5, [150, 146, 140]);
        let top = t.y_lc - t.rl;
        Scene3d {
            stone: StoneMesh::default(),
            tubes,
            bead: None,
            centre: [0.0, (top + t.r) / 2.0, 0.0],
            shell: [t.r, t.r, 2.0, 0.0],
            ..Scene3d::default()
        }
    }
}

/// Two shades for the chips: the look's main colour, and a mix leaning
/// towards its second colour (some looks' second colour is near black).
fn chip_colours(p: &crate::beadmaker::Preset) -> [[u8; 3]; 2] {
    let mix = |a: u8, b: u8| (a as f64 * 0.65 + b as f64 * 0.35) as u8;
    [
        p.colour,
        [
            mix(p.colour[0], p.colour2[0]),
            mix(p.colour[1], p.colour2[1]),
            mix(p.colour[2], p.colour2[2]),
        ],
    ]
}

/// A thin wire's turns round the ring at angle `a`.
fn ring_turns(out: &mut Vec<WireStroke>, t: &Tree, a: f64, rgb: [u8; 3]) {
    let (c, s) = (a.cos(), a.sin());
    let along = (-s, c);
    let (r0, r1) = (t.r - t.dr / 2.0 - t.dt / 2.0, t.r + t.dr / 2.0 + t.dt / 2.0);
    for k in 0..RING_TURNS {
        let o = (k as f64 - (RING_TURNS as f64 - 1.0) / 2.0) * 1.1 * t.dt;
        let p0 = (
            r0 * c + along.0 * (o - 0.45 * t.dt),
            r0 * s + along.1 * (o - 0.45 * t.dt),
        );
        let p1 = (
            r1 * c + along.0 * (o + 0.45 * t.dt),
            r1 * s + along.1 * (o + 0.45 * t.dt),
        );
        shaded_wire(out, &[p0, p1], false, t.dt, rgb, 1.0);
    }
}

/// How far each part of the tree has got (Show Me How).
#[derive(Clone, Copy, Debug)]
pub(super) struct BTreeProgress {
    pub necklace: bool,
    pub ring: f64,
    pub bail: f64,
    pub roots: f64,
    /// 0-5: how far the thin wires reach (see `tree_draw`).
    pub grow: f64,
    pub leaves: f64,
    pub ends: f64,
}

impl BTreeProgress {
    pub fn done() -> Self {
        BTreeProgress {
            necklace: true,
            ring: 1.0,
            bail: 1.0,
            roots: 1.0,
            grow: 5.0,
            leaves: 1.0,
            ends: 1.0,
        }
    }
}

impl StoneAnimation {
    pub(super) fn tree_secs(wrap: &StoneWrap) -> Vec<f64> {
        wrap.tree_stages()
            .iter()
            .map(|s| match s {
                Stage::Cut => 2.5,
                Stage::Ring => 5.0,
                Stage::Roots => 4.0,
                Stage::Trunk => 4.5,
                Stage::Branches => 5.0,
                Stage::Leaves => 3.0,
                Stage::Ends => 5.0,
                Stage::Done => 3.0,
            })
            .collect()
    }

    pub(super) fn tree_progress(&self, t: f64) -> (BTreeProgress, usize) {
        let mut p = BTreeProgress {
            necklace: false,
            ring: 0.0,
            bail: 0.0,
            roots: 0.0,
            grow: 0.0,
            leaves: 0.0,
            ends: 0.0,
        };
        let stages = self.wrap.tree_stages();
        let mut start = 0.0;
        let mut at = 0;
        for (i, (&secs, st)) in self.secs.iter().zip(stages.iter()).enumerate() {
            if t < start {
                break;
            }
            at = i;
            let u = ((t - start) / secs).min(1.0);
            match st {
                Stage::Cut => {}
                Stage::Ring => {
                    p.ring = (u / 0.5).min(1.0);
                    p.bail = ((u - 0.5) / 0.5).clamp(0.0, 1.0);
                }
                Stage::Roots => {
                    p.roots = 1.0;
                    p.grow = u * 0.999;
                }
                Stage::Trunk => p.grow = 1.0 + u * 0.999,
                Stage::Branches => p.grow = 2.0 + 2.0 * u * 0.999,
                Stage::Leaves => p.leaves = u,
                Stage::Ends => {
                    p.grow = 4.0 + u;
                    p.ends = ((u - 0.5) / 0.5).clamp(0.0, 1.0);
                }
                Stage::Done => p.necklace = true,
            }
            start += secs;
        }
        (p, at)
    }
}
