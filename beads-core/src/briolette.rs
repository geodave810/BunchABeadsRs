//! Stone Wraps: drilled stones hung on a wrapped loop.
//!
//! * **Briolette**: a stone drilled side to side across its top. The wire
//!   goes through, both ends come up into a triangle that meets above the
//!   top, the short end is wrapped round the long one, and the long end makes
//!   a wrapped loop.
//! * **Top-drilled drop**: drilled front to back near the top. The two ends
//!   come up over the front and back faces and meet above it, then the same.
//!
//! Either can have a **wrapped cap**: the long end keeps wrapping down over
//! the triangle and the top of the stone, nearly to the drill hole.
//!
//! As in the rest of Stone Wraps: millimetres, y down, the stone's centre at
//! (0, 0); the loop is turned to face sideways so the necklace runs through it.

use super::stone3d::{coil3, edge_dist, inside, norm3, resample};
use super::*;

/// How much of the loop's width shows, seen from the front (it's turned
/// sideways, so the necklace goes through it from side to side).
const LOOP_SQUASH: f64 = 0.42;
/// Turns of the short end round the long one where they cross.
const APEX_TURNS: u32 = 2;
/// The short end left to hold while it's wrapped, mm.
const SHORT_END: f64 = 15.0;

/// The finished wrap's measurements.
#[derive(Clone, Debug)]
pub(super) struct Brio {
    /// Wire thickness.
    pub d: f64,
    /// Drilled side to side (else front to back).
    pub side: bool,
    /// The stone's top, the drill hole's height, and where the ends cross.
    pub yt: f64,
    pub yd: f64,
    pub ya: f64,
    /// Side to side: how far out the wire comes from the middle.
    pub xe: f64,
    /// Top of the short end's turns, bottom of the loop, the loop's centre and radius (to the wire's middle).
    pub y_ac: f64,
    pub y_bot: f64,
    pub y_lc: f64,
    pub rl: f64,
    pub wraps: u32,
    /// Cap: how many turns, from just under the crossing down.
    pub cap_turns: u32,
    pub outline: Vec<(f64, f64)>,
    /// The stone's full thickness and half-size.
    pub thick: f64,
    pub reach: f64,
}

impl Brio {
    /// Half the stone's width at height `y` (0 above or below it).
    pub fn half_w(&self, y: f64) -> f64 {
        let o = &self.outline;
        let mut best: f64 = 0.0;
        for i in 0..o.len() {
            let (a, b) = (o[i], o[(i + 1) % o.len()]);
            if (a.1 > y) != (b.1 > y) {
                let x = a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0);
                best = best.max(x.abs());
            }
        }
        best
    }
    /// Half the stone's thickness at (x, y): rounded both sides, with a thin edge.
    pub fn half_t(&self, x: f64, y: f64) -> f64 {
        if !inside(&self.outline, (x, y)) {
            return 0.0;
        }
        let e = (edge_dist(&self.outline, (x, y)) / self.reach).clamp(0.0, 1.0);
        let u = 1.0 - e;
        self.thick / 2.0 * (0.22 + 0.78 * (1.0 - u * u).max(0.0).sqrt())
    }
    /// How far out a leg of the triangle is at height `y` (side to side), seen from the front.
    pub fn leg_x(&self, y: f64) -> f64 {
        if !self.side || self.yd <= self.ya {
            return 0.0;
        }
        self.xe * ((y - self.ya) / (self.yd - self.ya)).clamp(0.0, 1.0)
    }
    /// Half the width of a cap turn at height `y`, to the wire's middle.
    pub fn cap_half(&self, y: f64) -> f64 {
        self.leg_x(y).max(self.half_w(y)) + self.d / 2.0
    }
    /// Height of the n-th turn down: neck wraps start under the loop.
    fn wrap_y(&self, k: u32) -> f64 {
        self.y_bot + 0.3 + (k as f64 + 0.5) * 1.1 * self.d
    }
    fn cap_y(&self, k: u32) -> f64 {
        self.y_ac + (k as f64 + 0.5) * 1.1 * self.d
    }
    fn apex_y(&self, k: u32) -> f64 {
        self.y_ac + (k as f64 + 0.5) * 1.1 * self.d
    }
    /// Seen from the front: the leg from the hole to where the ends cross.
    fn leg(&self, right: bool) -> Vec<(f64, f64)> {
        let x = if right { self.xe } else { -self.xe };
        vec![(x, self.yd), (0.0, self.ya)]
    }
    /// The loop seen from the front (turned sideways), from its bottom, `frac` of the way round.
    fn loop_pts(&self, frac: f64) -> Vec<(f64, f64)> {
        let n = (48.0 * frac).ceil().max(1.0) as usize;
        (0..=n)
            .map(|k| {
                let a = TAU * frac * k as f64 / n as f64;
                (-LOOP_SQUASH * self.rl * a.sin(), self.y_lc + self.rl * a.cos())
            })
            .collect()
    }
    /// Wire through the stone (side to side) or its thickness at the hole, mm.
    fn through(&self) -> f64 {
        if self.side {
            2.0 * self.xe
        } else {
            2.0 * self.half_t(0.0, self.yd) + self.d
        }
    }
    /// One leg's length, from the hole to the crossing.
    fn leg_len(&self) -> f64 {
        if self.side {
            self.xe.hypot(self.yd - self.ya)
        } else {
            let t = self.half_t(0.0, self.yd) + self.d / 2.0;
            (self.yd - self.yt) + t.hypot(self.yt - self.ya)
        }
    }
    /// One cap turn's length round the stone and legs at height `y`.
    fn cap_round(&self, y: f64) -> f64 {
        let a = self.cap_half(y);
        let leg_z = if self.side {
            0.0
        } else {
            self.half_t(0.0, self.yd) * (y - self.ya).max(0.0) / (self.yd - self.ya).max(1e-6)
        };
        let b = self.half_t(0.0, y).max(leg_z) + self.d;
        PI * (a + b)
    }
}

/// How far each part of the work has got (Show Me How).
#[derive(Clone, Copy, Debug)]
pub(super) struct BrioProgress {
    pub necklace: bool,
    pub ghost: bool,
    pub thread: f64,
    pub legs: f64,
    pub apex: f64,
    pub lp: f64,
    pub wraps: f64,
    pub cap: f64,
}

impl BrioProgress {
    pub fn done() -> Self {
        BrioProgress {
            necklace: true,
            ghost: false,
            thread: 1.0,
            legs: 1.0,
            apex: 1.0,
            lp: 1.0,
            wraps: 1.0,
            cap: 1.0,
        }
    }
}

impl StoneWrap {
    pub(super) fn is_drilled(&self) -> bool {
        matches!(self.style, WrapStyle::Briolette | WrapStyle::Drop)
    }

    fn dd(&self) -> f64 {
        gauge_mm(self.drop_gauge)
    }

    pub(super) fn brio(&self) -> Brio {
        let d = self.dd();
        let (w, h) = (self.width_mm.clamp(8.0, 80.0), self.height_mm.clamp(8.0, 80.0));
        let side = self.style == WrapStyle::Briolette;
        let outline = self.outline(360);
        let yt = -h / 2.0;
        let drill = self.drill_mm.clamp(1.0, (h / 3.0).max(1.0));
        let mut b = Brio {
            d,
            side,
            yt,
            yd: yt + drill,
            ya: 0.0,
            xe: 0.0,
            y_ac: 0.0,
            y_bot: 0.0,
            y_lc: 0.0,
            rl: (self.bail_mm.clamp(2.0, 12.0) + d) / 2.0,
            wraps: self.wraps.clamp(2, 8),
            cap_turns: 0,
            outline,
            thick: self.thick_mm.clamp(1.0, 20.0),
            reach: w.min(h) / 2.0 * 0.9,
        };
        b.xe = if side { b.half_w(b.yd) + d / 2.0 } else { 0.0 };
        // Where the ends cross: high enough that the legs clear the stone's top.
        let mut clear = 1.2 + d + if side { 0.5 * b.xe } else { 0.0 };
        for _ in 0..60 {
            b.ya = yt - clear;
            let ok = !side
                || (1..20).all(|k| {
                    let y = b.ya + (b.yd - b.ya) * k as f64 / 20.0;
                    y <= yt || b.leg_x(y) >= b.half_w(y) + d / 2.0 + 0.05
                });
            if ok {
                break;
            }
            clear += 0.3;
        }
        let step = 1.1 * d;
        b.y_ac = b.ya - APEX_TURNS as f64 * step;
        b.y_bot = b.y_ac - b.wraps as f64 * step - 0.6;
        b.y_lc = b.y_bot - b.rl;
        b.cap_turns = if self.cap {
            ((b.yd - d - b.y_ac) / step).floor().max(1.0) as u32
        } else {
            0
        };
        b
    }

    /// Where the necklace goes through the loop, mm from the stone's centre.
    pub(super) fn brio_cord_y(&self) -> f64 {
        self.brio().y_lc
    }

    /// Wire to cut, mm.
    fn brio_wire(&self) -> f64 {
        let b = self.brio();
        let d = b.d;
        let stem = (b.ya - b.y_bot).max(0.0);
        let loop_len = PI * 2.0 * b.rl + 2.0;
        let neck = b.wraps as f64 * PI * 2.0 * d;
        let cap: f64 = (0..b.cap_turns).map(|k| b.cap_round(b.cap_y(k))).sum();
        SHORT_END + b.through() + 2.0 * b.leg_len() + stem + loop_len + neck + cap + 25.0
    }

    /// The piece drawn as far as `p` has got.
    pub(super) fn brio_draw(&self, p: &BrioProgress, metal: Metal) -> AnimFrame {
        let b = self.brio();
        let d = b.d;
        let rgb = metal.rgb();
        let mut f = AnimFrame {
            stone: Some(self.stone_rect()),
            ..AnimFrame::default()
        };
        let mut back: Vec<WireStroke> = Vec::new();
        let mut front: Vec<WireStroke> = Vec::new();
        let mut ghost: Vec<WireStroke> = Vec::new();
        let ease = |u: f64| {
            let u = u.clamp(0.0, 1.0);
            u * u * (3.0 - 2.0 * u)
        };
        let turn = |out: &mut Vec<WireStroke>, y: f64, half: f64| {
            shaded_wire(out, &[(-half, y + 0.45 * d), (half, y - 0.45 * d)], false, d, rgb, 1.0);
        };
        let total = self.brio_wire();
        let long_len = total - SHORT_END - b.through();
        let leg = b.leg_len();
        let tail_max = 24.0;

        // The hole of a front-to-back drop shows on the front: dark until the
        // wire is in it.
        if !b.side {
            f.bead = Some(AnimBead {
                x: 0.0,
                y: b.yd * PX_PER_MM,
                r: (d / 2.0 + 0.15) * PX_PER_MM,
                rgb: if p.thread > 0.0 {
                    rgb.map(|c| (c as f64 * 0.8) as u8)
                } else {
                    [38, 34, 30]
                },
            });
        }

        if p.legs <= 0.0 {
            // Threading: a straight wire sliding through the hole.
            if b.side {
                let start = b.xe + 4.0 - (2.0 * b.xe + 4.0 + SHORT_END) * ease(p.thread);
                let end = start + total;
                let y = b.yd;
                let parts = [(start, -b.xe), (-b.xe, b.xe), (b.xe, end.min(start + tail_max * 3.0))];
                for (k, &(x0, x1)) in parts.iter().enumerate() {
                    let (x0, x1) = (x0.max(start), x1.min(end));
                    if x1 - x0 < 1e-6 {
                        continue;
                    }
                    let pts = [(x0, y), (x1, y)];
                    if k == 1 {
                        shaded_wire(&mut back, &pts, false, d, rgb, 1.0);
                        if p.ghost {
                            dashed(&mut ghost, &pts, d, rgb);
                        }
                    } else {
                        shaded_wire(&mut front, &pts, false, d, rgb, 1.0);
                    }
                }
            }
            f.back = back;
            ghost.extend(front);
            f.front = ghost;
            return f;
        }

        // The wire through the stone, side to side (hidden but for Show Me How).
        if b.side {
            let pts = [(-b.xe, b.yd), (b.xe, b.yd)];
            shaded_wire(&mut back, &pts, false, d, rgb, 1.0);
            if p.ghost {
                dashed(&mut ghost, &pts, d, rgb);
            }
        }

        // A leg swinging up from the hole: (pivot, angle it ends at, its length).
        let swing = |right: bool, len: f64| -> Vec<(f64, f64)> {
            let u = ease(p.legs);
            if b.side {
                let piv = if right { (b.xe, b.yd) } else { (-b.xe, b.yd) };
                let a0 = if right { 0.0 } else { PI };
                let a1 = (b.ya - b.yd).atan2(-piv.0);
                let mut a1 = a1;
                if !right && a1 < 0.0 {
                    a1 += TAU; // the left one turns clockwise, up over the top
                }
                let a = a0 + (a1 - a0) * u;
                vec![piv, (piv.0 + a.cos() * len, piv.1 + a.sin() * len)]
            } else {
                // Front to back: turning up from pointing at you (or away), seen end on at first.
                let shown = len * (u * PI / 2.0).sin();
                vec![(0.0, b.yd), (0.0, b.yd - shown)]
            }
        };
        // Long end: right (side to side) or the front one; short end: left or the back one.
        let short_leg_front = b.side;
        let mut long_front: Vec<Vec<(f64, f64)>> = Vec::new();
        let short_pts: Vec<(f64, f64)>;
        if p.apex <= 0.0 {
            let lp = swing(true, long_len.min(tail_max * 2.0));
            long_front.push(lp);
            short_pts = swing(false, SHORT_END);
        } else {
            // The short end: up to the crossing, its turns, and what's left of it.
            short_pts = if b.side {
                b.leg(false)
            } else {
                vec![(0.0, b.yd), (0.0, b.ya)]
            };
            let n = (APEX_TURNS as f64 * ease(p.apex)).round() as u32;
            for k in 0..n {
                turn(&mut front, b.apex_y(APEX_TURNS - 1 - k), d);
            }
            if p.apex < 0.9 {
                let rest = (SHORT_END - leg) * (1.0 - ease(p.apex) * 0.8);
                let dir = unit(if b.side { (b.xe, b.ya - b.yd) } else { (-1.0, -1.0) });
                let at = (0.0, b.ya - n as f64 * 1.1 * d);
                shaded_wire(
                    &mut front,
                    &[at, (at.0 + dir.0 * rest.max(1.0), at.1 + dir.1 * rest.max(1.0))],
                    false,
                    d,
                    rgb,
                    1.0,
                );
            }
            // The long end: its leg, straight up, then the loop.
            let mut lp = if b.side {
                b.leg(true)
            } else {
                vec![(0.0, b.yd), (0.0, b.ya)]
            };
            if p.lp <= 0.0 {
                lp.push((0.0, b.ya - tail_max * 1.5));
                long_front.push(lp);
            } else {
                lp.push((0.0, b.y_bot));
                let u = ease(p.lp);
                let arc = b.loop_pts(u);
                // The loop's far half (x > 0, seen from the front) is behind the necklace.
                let mut cur = vec![arc[0]];
                let mut cur_back = arc[0].0 > 1e-9;
                let mut pieces: Vec<(bool, Vec<(f64, f64)>)> = Vec::new();
                for &q in &arc[1..] {
                    let is_back = q.0 > 1e-9;
                    cur.push(q);
                    if is_back != cur_back {
                        pieces.push((cur_back, std::mem::take(&mut cur)));
                        cur = vec![q];
                        cur_back = is_back;
                    }
                }
                pieces.push((cur_back, cur));
                long_front.push(lp);
                let mut loop_back = Vec::new();
                for (is_back, pts) in pieces {
                    if pts.len() > 1 {
                        if is_back {
                            loop_back.push(pts);
                        } else {
                            long_front.push(pts);
                        }
                    }
                }
                for pts in &loop_back {
                    shaded_wire(&mut back, pts, false, d, rgb, 0.85);
                }
                // The tail: on from the loop, then round the neck (and down over the cap).
                let end = *arc.last().unwrap_or(&(0.0, b.y_bot));
                if p.wraps <= 0.0 {
                    let a = TAU * u;
                    let dir = unit((-LOOP_SQUASH * a.cos(), -a.sin()));
                    let len = tail_max * (1.0 - 0.3 * u);
                    long_front.push(vec![end, (end.0 + dir.0 * len, end.1 + dir.1 * len)]);
                } else {
                    let nw = (b.wraps as f64 * ease(p.wraps)).round() as u32;
                    for k in 0..nw {
                        turn(&mut front, b.wrap_y(k), d);
                    }
                    let nc = (b.cap_turns as f64 * ease(p.cap)).round() as u32;
                    for k in 0..nc {
                        let y = b.cap_y(k);
                        turn(&mut front, y, b.cap_half(y));
                    }
                    let finished = p.wraps >= 1.0 && (b.cap_turns == 0 || p.cap >= 1.0);
                    if !finished {
                        let (y, half) = if nc > 0 {
                            let y = b.cap_y(nc - 1);
                            (y, b.cap_half(y))
                        } else if nw > 0 {
                            (b.wrap_y(nw - 1), d)
                        } else {
                            (b.y_bot + 0.3, d)
                        };
                        let len = tail_max * 0.6 * (1.0 - 0.5 * ease(p.wraps.min(1.0) * 0.5 + p.cap * 0.5));
                        long_front.push(vec![(half, y), (half + len, y - len * 0.25)]);
                    }
                }
                // The necklace through the loop.
                if p.necklace && p.lp >= 1.0 {
                    let reach = b.rl * 2.0 + 7.0;
                    shaded_wire(
                        &mut back,
                        &[(-reach, b.y_lc), (reach, b.y_lc)],
                        false,
                        1.5,
                        [150, 146, 140],
                        1.0,
                    );
                }
            }
        }
        // Legs and ends: the short end's leg is in front side to side, behind front to back.
        if short_leg_front {
            shaded_wire(&mut front, &short_pts, false, d, rgb, 1.0);
        } else {
            // Over the back face: hidden by the stone, but for Show Me How.
            shaded_wire(&mut back, &short_pts, false, d, rgb, 1.0);
            if p.ghost {
                let cut = sub_path(&short_pts, 0.0, (b.yd - b.yt).min(path_len(&short_pts)));
                if cut.len() > 1 {
                    dashed(&mut ghost, &cut, d, rgb);
                }
            }
        }
        // Long-end pieces go under the turns drawn so far, so put them first.
        let mut lf: Vec<WireStroke> = Vec::new();
        for pts in &long_front {
            shaded_wire(&mut lf, pts, false, d, rgb, 1.0);
        }
        lf.extend(front);
        f.back = back;
        ghost.extend(lf);
        f.front = ghost;
        f
    }

    /// What to buy, cut and do.
    pub(super) fn brio_report(&self, metal: Metal) -> WireReport {
        let b = self.brio();
        let mut r = WireReport::default();
        let wire = self.brio_wire();
        let mm = |v: f64| {
            let s = format!("{v:.1}");
            s.trim_end_matches(".0").to_string()
        };
        let (drop, width) = self.size_mm();
        let what = if b.side {
            "briolette (drilled side to side)"
        } else {
            "top-drilled drop (drilled front to back)"
        };
        r.summary.push(format!(
            "Stone: {} x {} mm {}, {} mm thick, {}",
            mm(self.width_mm),
            mm(self.height_mm),
            self.shape.label().to_lowercase(),
            mm(self.thick_mm),
            what
        ));
        r.summary.push(format!(
            "Pendant: {:.1} cm from the top of the loop, {:.1} cm across",
            drop / 10.0,
            width / 10.0
        ));
        r.length_inches = drop / 25.4;
        r.wire_inches = wire / 25.4;
        r.summary.push(format!(
            "Wire: {:.1} in of {} ga round (half hard), {}",
            wire / 25.4,
            self.drop_gauge,
            metal.in_text()
        ));
        r.items.push((
            1,
            format!(
                "{} {} {}x{}mm {}",
                if b.side { "Briolette" } else { "Top-drilled drop" },
                self.shape.key(),
                mm(self.width_mm),
                mm(self.height_mm),
                self.look_name()
            ),
        ));
        r.items.push((
            (wire / 25.4).ceil() as usize,
            format!("Wire {}ga {} half-hard round (inches)", self.drop_gauge, metal.key()),
        ));
        r.cut_list.push(format!(
            "Cut 1 x {:.2} in ({:.0} mm) of {} ga round",
            wire / 25.4,
            wire,
            self.drop_gauge
        ));
        let mut step = 0;
        let mut s = |t: String| {
            step += 1;
            r.steps.push(format!("{step}. {t}"));
        };
        s(format!(
            "Cut the wire as in the cut list and straighten it. Check it fits the hole, {} mm below the top of the stone.",
            mm(b.yd - b.yt)
        ));
        s(if b.side {
            format!(
                "Thread it through the hole from side to side, leaving a short end of about {} mm on the left.",
                SHORT_END
            )
        } else {
            format!(
                "Thread it through the hole from front to back, leaving a short end of about {} mm at the back.",
                SHORT_END
            )
        });
        s(if b.side {
            format!(
                "Bend both ends up so they cross about {} mm above the top of the stone, making a triangle that follows the stone's shoulders. Bend gently: squeezing the wire against the hole can crack the stone.",
                mm(b.yt - b.ya)
            )
        } else {
            format!(
                "Bend both ends up, one over the front and one over the back, so they meet about {} mm above the top. Keep them flat against the faces, and bend gently: a tight bend at the hole can crack the stone.",
                mm(b.yt - b.ya)
            )
        });
        s(format!(
            "Where they cross, bend the long end straight up. Wrap the short end round it {APEX_TURNS} times and trim it close, pressing the end in with chain-nose pliers."
        ));
        s(format!(
            "About {} mm above the crossing, bend the long end over at a right angle and make a {} mm loop round the round-nose pliers. Turn the loop sideways, so it faces across the stone: the necklace goes through it from side to side.",
            mm(b.ya - b.y_bot),
            mm(self.bail_mm)
        ));
        s(if b.cap_turns > 0 {
            format!(
                "Wrap the tail round the neck {} times down to the crossing, then keep going down over the triangle and the top of the stone, turns side by side, until they nearly reach the hole: about {} more turns. Trim on the back and press the end in.",
                b.wraps, b.cap_turns
            )
        } else {
            format!(
                "Wrap the tail round the neck {} times, down to the short end's turns. Trim on the back and press the end in.",
                b.wraps
            )
        });
        s("Don't hammer it: that would break the stone. Hang it on your necklace through the loop.".into());
        r
    }

    /// The finished piece in 3D.
    pub(super) fn brio_scene(&self, metal: Metal) -> Scene3d {
        let b = self.brio();
        let d = b.d;
        let r = d / 2.0;
        let rgb = metal.rgb();
        let mut tubes: Vec<Tube> = Vec::new();
        let mut tube = |pts: Vec<[f64; 3]>, faces: Vec<Option<[f64; 3]>>, d: f64, rgb: [u8; 3]| {
            if pts.len() > 1 {
                let faces = if faces.len() == pts.len() {
                    faces
                } else {
                    vec![None; pts.len()]
                };
                tubes.push(Tube { pts, d, rgb, faces });
            }
        };
        // Which way the stone faces at (x, y) on its front (or back).
        let face = |x: f64, y: f64, front: bool| -> [f64; 3] {
            let e = 0.3;
            let n = norm3([
                -(b.half_t(x + e, y) - b.half_t(x - e, y)) / (2.0 * e),
                -(b.half_t(x, y + e) - b.half_t(x, y - e)) / (2.0 * e),
                1.0,
            ]);
            if front {
                n
            } else {
                [n[0], n[1], -n[2]]
            }
        };
        if b.side {
            for right in [false, true] {
                let pts: Vec<[f64; 3]> = resample(&b.leg(right), 0.5).iter().map(|&(x, y)| [x, y, 0.0]).collect();
                tube(pts, vec![], d, rgb);
            }
        } else {
            // Up each face from the hole, then on up to the crossing.
            for front in [true, false] {
                let sg = if front { 1.0 } else { -1.0 };
                let mut pts = Vec::new();
                let mut faces = Vec::new();
                let n = 24;
                for k in 0..=n {
                    let y = b.yd + (b.yt - b.yd) * k as f64 / n as f64;
                    let z = (b.half_t(0.0, y) + r).max(r);
                    pts.push([0.0, y, sg * z]);
                    faces.push(Some(face(0.0, y.max(b.yt + 0.2), front)));
                }
                let top = pts[pts.len() - 1];
                for k in 1..=8 {
                    let t = k as f64 / 8.0;
                    pts.push([0.0, top[1] + (b.ya - top[1]) * t, top[2] * (1.0 - t)]);
                    faces.push(None);
                }
                tube(pts, faces, d, rgb);
            }
        }
        // Up from the crossing to the loop.
        tube(vec![[0.0, b.ya, 0.0], [0.0, b.y_bot, 0.0]], vec![], d, rgb);
        // The short end's turns, the neck wraps.
        let up = [0.0, -1.0, 0.0];
        let (ux, uz) = ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let mid = |y0: f64, y1: f64| [0.0, (y0 + y1) / 2.0, 0.0];
        tube(
            coil3(mid(b.ya, b.y_ac), up, ux, uz, d, d, d, APEX_TURNS),
            vec![],
            d,
            rgb,
        );
        tube(
            coil3(mid(b.y_bot + 0.3, b.y_ac), up, ux, uz, d, d, d, b.wraps),
            vec![],
            d,
            rgb,
        );
        // The loop, turned sideways (in the plane from front to back).
        let lp: Vec<[f64; 3]> = (0..=48)
            .map(|k| {
                let a = TAU * k as f64 / 48.0;
                [0.0, b.y_lc + b.rl * a.cos(), b.rl * a.sin()]
            })
            .collect();
        tube(lp, vec![], d, rgb);
        // The cap: turns down over the triangle and the top of the stone.
        if b.cap_turns > 0 {
            let mut pts = Vec::new();
            let mut faces = Vec::new();
            let per = 36;
            let n = b.cap_turns as usize * per;
            let (y0, y1) = (b.cap_y(0), b.cap_y(b.cap_turns - 1));
            for k in 0..=n {
                let f = k as f64 / n as f64;
                let y = y0 + (y1 - y0) * f;
                let a = f * b.cap_turns as f64 * TAU;
                let half_a = b.cap_half(y);
                let leg_z = if b.side {
                    0.0
                } else {
                    (b.half_t(0.0, b.yd) + r) * ((y - b.ya) / (b.yd - b.ya).max(1e-6)).clamp(0.0, 1.0)
                };
                let half_b = b.half_t(0.0, y).max(leg_z) + r;
                let (c, s) = (a.cos(), a.sin());
                pts.push([half_a * c, y, half_b * s]);
                faces.push((y > b.yt + 0.3).then(|| norm3([c / half_a.max(0.1), 0.0, s / half_b.max(0.1)])));
            }
            tube(pts, faces, d, rgb);
        }
        // The necklace through the loop.
        let reach = b.rl * 2.0 + 7.0;
        tubes.push(Tube {
            pts: vec![[-reach, b.y_lc, 0.0], [reach, b.y_lc, 0.0]],
            d: 1.5,
            rgb: [150, 146, 140],
            faces: vec![],
        });
        let (sw, sh) = (self.width_mm.clamp(8.0, 80.0), self.height_mm.clamp(8.0, 80.0));
        let top = b.y_lc - b.rl;
        Scene3d {
            stone: self.brio_mesh(&b),
            tubes,
            bead: None,
            centre: [0.0, (top + sh / 2.0) / 2.0, 0.0],
            shell: [sw / 2.0, sh / 2.0, b.thick / 2.0, 0.0],
            ..Scene3d::default()
        }
    }

    /// The stone: rounded front and back meeting at a thin edge, the front and
    /// back both carrying the stone picture.
    fn brio_mesh(&self, b: &Brio) -> StoneMesh {
        let (w, h) = (self.width_mm.clamp(8.0, 80.0), self.height_mm.clamp(8.0, 80.0));
        let ring = resample_closed(
            &{
                let mut o = b.outline.clone();
                o.push(o[0]);
                o
            },
            96,
        );
        let m = ring.len();
        let rings = 12;
        let mut mesh = StoneMesh::default();
        let uv_of = |x: f64, y: f64| -> [f32; 2] { [(0.5 + x / w * 0.97) as f32, (0.5 + y / h * 0.97) as f32] };
        let rim = b.half_t(0.0, 0.0).min(b.thick * 0.11);
        let z_at = |x: f64, y: f64| b.half_t(x, y).max(rim);
        let normal_at = |x: f64, y: f64, sg: f64| -> [f64; 3] {
            let e = 0.3;
            norm3([
                -(z_at(x + e, y) - z_at(x - e, y)) / (2.0 * e),
                -(z_at(x, y + e) - z_at(x, y - e)) / (2.0 * e),
                sg,
            ])
        };
        for sg in [1.0, -1.0] {
            let mut idx = vec![vec![0usize; m]; rings];
            for (rr, row) in idx.iter_mut().enumerate() {
                let k = 1.0 - rr as f64 / rings as f64;
                for (j, &(x, y)) in ring.iter().enumerate() {
                    let (x, y) = (x * k, y * k);
                    let z = if rr == 0 { rim } else { z_at(x, y) };
                    row[j] = mesh.verts.len();
                    mesh.verts.push([x, y, sg * z]);
                    let n = normal_at(x, y, 1.0);
                    mesh.normals.push([n[0], n[1], sg * n[2]]);
                    mesh.uv.push(uv_of(x, y));
                }
            }
            let tip = mesh.verts.len();
            mesh.verts.push([0.0, 0.0, sg * z_at(0.0, 0.0)]);
            mesh.normals.push([0.0, 0.0, sg]);
            mesh.uv.push(uv_of(0.0, 0.0));
            for rr in 0..rings {
                for j in 0..m {
                    let j2 = (j + 1) % m;
                    if rr + 1 < rings {
                        let (a, bb, c, dd) = (idx[rr][j], idx[rr][j2], idx[rr + 1][j], idx[rr + 1][j2]);
                        mesh.tris.push(([a, c, bb], true));
                        mesh.tris.push(([bb, c, dd], true));
                    } else {
                        mesh.tris.push(([idx[rr][j], tip, idx[rr][j2]], true));
                    }
                }
            }
        }
        // The thin edge.
        let base = mesh.verts.len();
        for (j, &(x, y)) in ring.iter().enumerate() {
            let (a, c) = (ring[(j + m - 1) % m], ring[(j + 1) % m]);
            let out = norm3([-(c.1 - a.1), c.0 - a.0, 0.0]);
            for z in [-rim, rim] {
                mesh.verts.push([x, y, z]);
                mesh.normals.push(out);
                mesh.uv.push(uv_of(x, y));
            }
        }
        for j in 0..m {
            let j2 = (j + 1) % m;
            let (a0, a1, b0, b1) = (base + 2 * j, base + 2 * j + 1, base + 2 * j2, base + 2 * j2 + 1);
            mesh.tris.push(([a0, b0, a1], false));
            mesh.tris.push(([a1, b0, b1], false));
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
        let pic = self.stone_picture();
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
}

impl StoneAnimation {
    /// Steps: cut, thread, bend up, short end's turns, loop, wraps (and cap), finished.
    pub(super) fn brio_progress(&self, t: f64) -> (BrioProgress, usize) {
        let ease = |u: f64| {
            let u = u.clamp(0.0, 1.0);
            u * u * (3.0 - 2.0 * u)
        };
        let mut p = BrioProgress {
            necklace: false,
            ghost: true,
            thread: 0.0,
            legs: 0.0,
            apex: 0.0,
            lp: 0.0,
            wraps: 0.0,
            cap: 0.0,
        };
        let cap = self.wrap.cap;
        let mut start = 0.0;
        let mut at = 0;
        for (i, &secs) in self.secs.iter().enumerate() {
            if t < start {
                break;
            }
            at = i;
            let u = ((t - start) / secs).min(1.0);
            match i {
                1 => p.thread = ease(u),
                2 => p.legs = ease(u),
                3 => p.apex = u,
                4 => p.lp = ease(u),
                5 => {
                    if cap {
                        p.wraps = (u / 0.4).min(1.0);
                        p.cap = ((u - 0.4) / 0.6).clamp(0.0, 1.0);
                    } else {
                        p.wraps = u;
                        p.cap = 1.0;
                    }
                }
                6 => p.necklace = true,
                _ => {}
            }
            start += secs;
        }
        (p, at)
    }
}
