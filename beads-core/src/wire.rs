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
use std::f64::consts::PI;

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
            Metal::Argentium => "Argentium silver",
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
            Metal::Argentium => "Argentium",
            Metal::FineSilver => "FineSilver",
            Metal::GoldFilled => "GoldFilled",
            Metal::RoseGoldFilled => "RoseGoldFilled",
            Metal::SilverPlated => "SilverPlated",
            Metal::StainlessSteel => "Stainless",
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

    fn parse(s: &str) -> Option<Metal> {
        let t = norm(s);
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
}

impl Connector {
    pub fn label(self) -> &'static str {
        match self {
            Connector::Direct => "direct",
            Connector::JumpRing => "jump ring",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WireMode {
    /// Links repeated to a length, with the clasp at the ends.
    #[default]
    Chain,
    /// The links once, hanging from an ear wire; made as a pair.
    Earrings,
}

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
    /// Earrings: the last link is made on a head pin (one loop, at the top).
    pub headpin: bool,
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
            headpin: true,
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
        let (Some(from), Some(to)) = (self.links.get(from_link), self.links.get(to_link)) else {
            return false;
        };
        if from_idx >= from.beads.len() || to_idx > to.beads.len() {
            return false;
        }
        if from_link == to_link {
            if to_idx == from_idx || to_idx == from_idx + 1 {
                return false; // already there
            }
            let b = self.links[from_link].beads.remove(from_idx);
            let at = if to_idx > from_idx { to_idx - 1 } else { to_idx };
            self.links[from_link].beads.insert(at, b);
            return true;
        }
        if to.beads.len() >= MAX_BEADS_PER_LINK {
            return false;
        }
        let b = self.links[from_link].beads.remove(from_idx);
        self.links[to_link].beads.insert(to_idx, b);
        true
    }

    /// A short name for the change from `before` to `self`, for the undo History.
    pub fn describe_change(&self, before: &WireDesign) -> String {
        let (a, b) = (before, self);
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
            "chain / earrings"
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
        } else if a.use_clasp != b.use_clasp {
            "clasp"
        } else if a.headpin != b.headpin {
            "head pin"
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
            .links
            .get(i)
            .map_or(0.0, |l| l.beads.iter().map(|&b| cat.width_of(b)).sum());
        let end = self.neck() + self.loop_od();
        let beads_mm = beads_px / PX_PER_MM;
        if headpin {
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
            Connector::JumpRing => (self.ring_od() - 2.0 * (self.d() + self.ring_d())).max(0.0),
        }
    }

    /// Extra length at each end of a chain between the last link and the clasp
    /// (only when there is a clasp).
    fn end_joint_px(&self) -> f64 {
        match self.connector {
            Connector::Direct => -self.d(),
            Connector::JumpRing => (self.ring_od() - (self.d() + self.ring_d()) - self.ring_d()).max(0.0),
        }
    }

    /// The clasp used (index into `parts.clasps`), if any.
    fn clasp(&self, clasp: Option<usize>, parts: &Parts) -> Option<usize> {
        clasp.filter(|&c| self.use_clasp && self.mode == WireMode::Chain && c < parts.clasps.len())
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
        if self.mode == WireMode::Earrings {
            return used;
        }
        let clasp_px = self
            .clasp(clasp, parts)
            .map_or(0.0, |c| parts.clasps[c].width_px() + 2.0 * self.end_joint_px());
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
        if self.mode == WireMode::Earrings {
            // Walk the drawing, so the length always matches what is shown.
            let mut scratch = WireDrawing::default();
            let mut pen = Pen {
                map: PathMap::Straight,
                dr: &mut scratch,
                metal: self.metal,
            };
            return self.draw_earring(&mut pen, seq, parts);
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
        self.mode == WireMode::Earrings && self.headpin && k + 1 == len
    }

    /// Number of jump rings for one piece: between links, plus one to each clasp
    /// half (chain) or one above each link (earrings, the first to the ear wire).
    fn ring_count(&self, n_links: usize, has_clasp: bool) -> usize {
        if self.connector != Connector::JumpRing || n_links == 0 {
            return 0;
        }
        match self.mode {
            WireMode::Chain => n_links - 1 + if has_clasp { 2 } else { 0 },
            WireMode::Earrings => n_links,
        }
    }

    fn wire_name(&self) -> String {
        format!(
            "Wire {}ga {} {}",
            self.gauge,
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

        // Wire: one cut length per kind of link.
        let mut wire_mm = 0.0;
        let mut cuts: Vec<(usize, usize, f64)> = Vec::new(); // (link, count, mm each)
        let mut headpin: Option<(usize, f64)> = None;
        for (k, &li) in seq.iter().enumerate() {
            let hp = self.is_headpin(k, seq.len());
            let size = self.link_size(li, cat, hp);
            if hp {
                headpin = Some((li, size.wire_mm));
                continue;
            }
            wire_mm += size.wire_mm * pieces as f64;
            match cuts.iter_mut().find(|c| c.0 == li) {
                Some(c) => c.1 += pieces,
                None => cuts.push((li, pieces, size.wire_mm)),
            }
        }
        let rings = self.ring_count(seq.len(), self.clasp(clasp, parts).is_some()) * pieces;
        let wire_in = wire_mm / 25.4;
        r.wire_inches = wire_in;
        if wire_in > 0.0 {
            r.items
                .push((wire_in.ceil() as usize, format!("{} (inches)", self.wire_name())));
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
        if let Some((li, need_mm)) = headpin {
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
        if self.mode == WireMode::Earrings {
            r.items.push((2, format!("EarWire {}", self.metal.key())));
        }
        if let Some(c) = self.clasp(clasp, parts) {
            r.items.push((1, format!("{} (clasp)", parts.clasps[c].name)));
        }

        // Summary lines.
        let what = match self.mode {
            WireMode::Chain => "Finished length",
            WireMode::Earrings => "Drop (each earring)",
        };
        r.summary
            .push(format!("{what}: {:.2} in ({:.1} cm)", length_in, length_in * 2.54));
        r.summary.push(format!(
            "Wire: {:.1} in of {} ga ({:.2} mm) {} {}",
            wire_in,
            self.gauge,
            self.d_mm(),
            self.temper.label(),
            self.metal.label().to_lowercase()
        ));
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
            r.cut_list.push(format!(
                "Link {} (bottom): {} x {} - needs {:.2} in",
                link_letter(*li),
                pieces,
                name,
                need_in
            ));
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
        if !cuts.is_empty() {
            s(
                &mut r,
                format!(
                    "Cut the wire as in the cut list ({} pieces).",
                    cuts.iter().map(|c| c.1).sum::<usize>()
                ),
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
        match self.mode {
            WireMode::Chain if self.clasp(clasp, parts).is_some() => {
                s(&mut r, "Attach the clasp halves to the end loops.".into())
            }
            WireMode::Chain => {}
            WireMode::Earrings => {
                if headpin_text.is_some() {
                    s(
                        &mut r,
                        "Bottom link: thread the beads onto the head pin and make one loop at the top.".into(),
                    );
                }
                s(&mut r, "Open the ear wire's loop sideways, hook the top link on and close it. Make the second earring the same way.".into());
            }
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
                };
                let mut pen = Pen {
                    map,
                    dr: &mut dr,
                    metal: self.metal,
                };
                self.draw_chain(&mut pen, &seq, parts, clasp);
            }
            WireMode::Earrings => {
                let widest = seq
                    .iter()
                    .flat_map(|&i| self.links[i].beads.iter())
                    .filter_map(|&b| cat.get(b))
                    .map(|b| b.height_px as f64)
                    .fold(EarWire::new().width(), f64::max);
                let gap = widest + 12.0 * PX_PER_MM;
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

    fn draw_chain(&self, pen: &mut Pen, seq: &[usize], parts: &Parts, clasp: Option<usize>) {
        let (d, rd) = (self.d(), self.ring_d());
        let rings = self.connector == Connector::JumpRing;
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
            // The first link hooks into the clasp's eye (through a jump ring if used).
            s = if rings {
                self.ring(pen, s - rd) - (d + rd)
            } else {
                s - d
            };
        }
        for (k, &li) in seq.iter().enumerate() {
            if k > 0 {
                s = if rings {
                    self.ring(pen, s - (d + rd)) - (d + rd)
                } else {
                    s - 2.0 * d
                };
            }
            let face = rings || k % 2 == 0;
            s = self.link(pen, li, parts.beads, s, face, false);
        }
        if let Some(c) = clasp {
            s = if rings {
                self.ring(pen, s - (d + rd)) - rd
            } else {
                s - d
            };
            let w = half_width(ClaspView::Right);
            pen.piece(Piece::Clasp(c, ClaspView::Right), parts, s + w / 2.0);
        }
    }

    /// Draws one earring hanging down from s = 0 (the top of the ear wire's
    /// loop); returns where its bottom is.
    fn draw_earring(&self, pen: &mut Pen, seq: &[usize], parts: &Parts) -> f64 {
        let ew = EarWire::new();
        ew.draw(pen);
        let (d, rd) = (self.d(), self.ring_d());
        let rings = self.connector == Connector::JumpRing;
        let mut s = ew.loop_od();
        let mut prev_d = ew.d();
        for (k, &li) in seq.iter().enumerate() {
            s = if rings {
                self.ring(pen, s - (prev_d + rd)) - (rd + d)
            } else {
                s - (prev_d + d)
            };
            // The ear wire's loop is face-on, so with direct joins the first link is turned.
            let face = rings || k % 2 == 1;
            s = self.link(pen, li, parts.beads, s, face, self.is_headpin(k, seq.len()));
            prev_d = d;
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
        for &b in &self.links[li].beads {
            let w = cat.width_of(b);
            pen.bead(b, cat, at + w / 2.0);
            at += w;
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

/// A French-hook ear wire (21 ga), drawn above the first link.
struct EarWire {
    d_mm: f64,
    loop_mm: f64,
}

impl EarWire {
    fn new() -> Self {
        EarWire {
            d_mm: gauge_mm(21),
            loop_mm: 2.5,
        }
    }
    fn d(&self) -> f64 {
        self.d_mm * PX_PER_MM
    }
    fn loop_od(&self) -> f64 {
        (self.loop_mm + 2.0 * self.d_mm) * PX_PER_MM
    }
    fn width(&self) -> f64 {
        16.0 * PX_PER_MM
    }
    fn draw(&self, pen: &mut Pen) {
        let mm = PX_PER_MM;
        let d = self.d();
        let od = self.loop_od();
        pen.loop_at(od / 2.0, (od - d) / 2.0, d, true);
        // Up from the loop, over the top, down the back. (s down, t sideways)
        let mut pts = vec![(d / 2.0, 0.0), (-7.0 * mm, 0.0)];
        for i in 0..=16 {
            let a = PI * i as f64 / 16.0; // 0 = front, PI = back
            pts.push((-7.0 * mm - 6.0 * mm * a.sin(), 6.0 * mm - 6.0 * mm * a.cos()));
        }
        pts.push((6.0 * mm, 12.4 * mm));
        pts.push((9.0 * mm, 13.6 * mm));
        pen.wire(pts, false, d, false);
    }
}

/// How a chain is shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WireView {
    Straight,
    /// Hanging from its two ends; the ends are this fraction of the length apart.
    Hanging(f64),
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
}

impl PathMap {
    /// (x, y, angle in degrees of the strand at that point).
    fn at(&self, s: f64, t: f64) -> (f64, f64, f64) {
        match self {
            PathMap::Straight => (s, t, 0.0),
            PathMap::Vertical(x) => (x - t, s, 90.0),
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
            "{FILE_HEADER}\n[Wire]\nversion = 1\n; chain or earrings\nmode = {}\ngauge = {}\nmetal = {}\ntemper = {}\n\
             ; simple or wrapped\nloops = {}\nloop_mm = {}\nwraps = {}\ngrip_mm = {}\n; direct or jump ring\n\
             connector = {}\nring_mm = {}\nring_gauge = {}\nlength_inches = {}\nlength_adjust = {}\nuse_clasp = {}\nheadpin = {}\n\n[Links]\n",
            match self.mode {
                WireMode::Chain => "chain",
                WireMode::Earrings => "earrings",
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
            b(self.headpin),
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
                    w.mode = if norm(v) == "earrings" {
                        WireMode::Earrings
                    } else {
                        WireMode::Chain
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
                    w.connector = if norm(v) == "jumpring" {
                        Connector::JumpRing
                    } else {
                        Connector::Direct
                    }
                }
                ("wire", "ring_mm") => w.ring_mm = num(w.ring_mm).clamp(1.0, 20.0),
                ("wire", "ring_gauge") => w.ring_gauge = v.parse().map_or(w.ring_gauge, |g: u32| g.clamp(10, 30)),
                ("wire", "length_inches") => w.target_length_inches = num(w.target_length_inches).clamp(1.0, 40.0),
                ("wire", "length_adjust") => w.length_adjust = v.parse().unwrap_or(0),
                ("wire", "use_clasp") => w.use_clasp = !matches!(norm(v).as_str(), "false" | "no" | "0"),
                ("wire", "headpin") => w.headpin = !matches!(norm(v).as_str(), "false" | "no" | "0"),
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
                for (d, &c) in dst.iter_mut().zip(&st.rgb) {
                    *d = (c as f64 * a + *d as f64 * (1.0 - a)).round() as u8;
                }
                dst[3] = ((a + dst[3] as f64 / 255.0 * (1.0 - a)) * 255.0).round() as u8;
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
        let text = w.to_text(&cat);
        assert!(WireDesign::is_wire_file(&text));
        let (back, missing) = WireDesign::from_text(&text, &cat);
        assert!(missing.is_empty());
        assert_eq!(back, w);

        let (_, missing) = WireDesign::from_text("[Links]\nlink = Gold4mmRD | Nope\n", &cat);
        assert_eq!(missing, vec!["Nope".to_string()]);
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
