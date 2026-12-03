//! Animated GIF pictures, written by hand (no extra crates, so it works the
//! same on the desktop and on the web).
//!
//! One shared palette of up to 256 colours is chosen from a few sample frames
//! (the most used colours, kept apart from each other so shading survives).
//! Each frame stores only the box that changed since the frame before, and a
//! frame that doesn't change just lengthens the one before it.

use crate::render::Rgba;

/// Writes an animated GIF that loops for ever.
pub struct GifWriter {
    out: Vec<u8>,
    width: u16,
    height: u16,
    /// 15-bit colour (5 bits each) -> palette index.
    lut: Vec<u8>,
    /// The last frame's palette indices, and the frame waiting to be written
    /// (its box, indices and delay) in case the next one is the same.
    shown: Option<Vec<u8>>,
    pending: Option<(Rect, Vec<u8>, u32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rect {
    x: u16,
    y: u16,
    w: u16,
    h: u16,
}

fn key(p: &[u8]) -> usize {
    ((p[0] as usize >> 3) << 10) | ((p[1] as usize >> 3) << 5) | (p[2] as usize >> 3)
}

impl GifWriter {
    /// A GIF `width` x `height` (at most 65535 each), its colours chosen from
    /// `samples` (frames like the ones to come).
    pub fn new(width: u32, height: u32, samples: &[Rgba]) -> Self {
        let (width, height) = (width.clamp(1, 65535) as u16, height.clamp(1, 65535) as u16);
        // How often each 15-bit colour is used, and the sum of the real colours.
        let mut count = vec![0u32; 1 << 15];
        let mut sum = vec![[0u64; 3]; 1 << 15];
        for img in samples {
            for p in img.pixels.chunks_exact(4) {
                let k = key(p);
                count[k] += 1;
                for c in 0..3 {
                    sum[k][c] += p[c] as u64;
                }
            }
        }
        let mut used: Vec<usize> = (0..1 << 15).filter(|&k| count[k] > 0).collect();
        used.sort_by(|&a, &b| count[b].cmp(&count[a]).then(a.cmp(&b)));
        let colour = |k: usize| -> [u8; 3] {
            let n = count[k].max(1) as u64;
            [(sum[k][0] / n) as u8, (sum[k][1] / n) as u8, (sum[k][2] / n) as u8]
        };
        // Most used first, but skip near-twins of colours already in; then
        // fill any room left with the skipped ones.
        let mut palette: Vec<[u8; 3]> = Vec::with_capacity(256);
        let mut skipped = Vec::new();
        for &k in &used {
            if palette.len() == 256 {
                break;
            }
            let c = colour(k);
            let near = palette.iter().any(|p| {
                let d: i32 = (0..3).map(|i| (p[i] as i32 - c[i] as i32).abs()).sum();
                d < 14
            });
            if near {
                skipped.push(c);
            } else {
                palette.push(c);
            }
        }
        for c in skipped {
            if palette.len() == 256 {
                break;
            }
            palette.push(c);
        }
        if palette.is_empty() {
            palette.push([255, 255, 255]);
        }
        // Every 15-bit colour to its nearest palette colour.
        let lut: Vec<u8> = (0..1usize << 15)
            .map(|k| {
                let c = [((k >> 10) & 31) * 8 + 4, ((k >> 5) & 31) * 8 + 4, (k & 31) * 8 + 4];
                let mut best = (i64::MAX, 0usize);
                for (i, p) in palette.iter().enumerate() {
                    let d: i64 = (0..3)
                        .map(|j| {
                            let e = p[j] as i64 - c[j] as i64;
                            e * e
                        })
                        .sum();
                    if d < best.0 {
                        best = (d, i);
                    }
                }
                best.1 as u8
            })
            .collect();

        let mut out = Vec::new();
        out.extend_from_slice(b"GIF89a");
        out.extend_from_slice(&width.to_le_bytes());
        out.extend_from_slice(&height.to_le_bytes());
        out.push(0xF7); // a global colour table of 256 entries
        out.push(0);
        out.push(0);
        for i in 0..256 {
            out.extend_from_slice(&palette.get(i).copied().unwrap_or([0, 0, 0]));
        }
        // Loop for ever.
        out.extend_from_slice(&[0x21, 0xFF, 0x0B]);
        out.extend_from_slice(b"NETSCAPE2.0");
        out.extend_from_slice(&[0x03, 0x01, 0x00, 0x00, 0x00]);
        GifWriter {
            out,
            width,
            height,
            lut,
            shown: None,
            pending: None,
        }
    }

    /// Adds a frame shown for `delay_cs` hundredths of a second. It must be
    /// the GIF's size.
    pub fn frame(&mut self, img: &Rgba, delay_cs: u32) {
        let (w, h) = (self.width as usize, self.height as usize);
        let mut idx = vec![0u8; w * h];
        for y in 0..h.min(img.height as usize) {
            for x in 0..w.min(img.width as usize) {
                let i = (y * img.width as usize + x) * 4;
                idx[y * w + x] = self.lut[key(&img.pixels[i..i + 4])];
            }
        }
        // The box that changed.
        let rect = match &self.shown {
            None => Some(Rect {
                x: 0,
                y: 0,
                w: self.width,
                h: self.height,
            }),
            Some(prev) => {
                let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
                for y in 0..h {
                    let row = y * w;
                    for x in 0..w {
                        if prev[row + x] != idx[row + x] {
                            x0 = x0.min(x);
                            x1 = x1.max(x);
                            y0 = y0.min(y);
                            y1 = y1.max(y);
                        }
                    }
                }
                (x0 <= x1).then(|| Rect {
                    x: x0 as u16,
                    y: y0 as u16,
                    w: (x1 - x0 + 1) as u16,
                    h: (y1 - y0 + 1) as u16,
                })
            }
        };
        match rect {
            // Nothing changed: the frame before stays up longer.
            None => {
                if let Some(p) = &mut self.pending {
                    p.2 += delay_cs;
                }
            }
            Some(r) => {
                self.flush();
                let mut sub = Vec::with_capacity(r.w as usize * r.h as usize);
                for y in r.y as usize..(r.y + r.h) as usize {
                    sub.extend_from_slice(&idx[y * w + r.x as usize..y * w + (r.x + r.w) as usize]);
                }
                self.pending = Some((r, sub, delay_cs));
                self.shown = Some(idx);
            }
        }
    }

    /// Writes the frame waiting, if any.
    fn flush(&mut self) {
        let Some((r, sub, delay)) = self.pending.take() else {
            return;
        };
        let delay = delay.min(65535) as u16;
        // Graphic control: leave the frame in place; its delay.
        self.out.extend_from_slice(&[0x21, 0xF9, 0x04, 0x04]);
        self.out.extend_from_slice(&delay.to_le_bytes());
        self.out.extend_from_slice(&[0x00, 0x00]);
        // Image descriptor.
        self.out.push(0x2C);
        for v in [r.x, r.y, r.w, r.h] {
            self.out.extend_from_slice(&v.to_le_bytes());
        }
        self.out.push(0x00);
        self.out.push(8); // LZW minimum code size
        let data = lzw(&sub);
        for chunk in data.chunks(255) {
            self.out.push(chunk.len() as u8);
            self.out.extend_from_slice(chunk);
        }
        self.out.push(0);
    }

    /// The finished file.
    pub fn finish(mut self) -> Vec<u8> {
        self.flush();
        self.out.push(0x3B);
        self.out
    }
}

/// GIF's LZW compression of 8-bit indices (codes of 9 to 12 bits, least
/// significant bit first).
fn lzw(data: &[u8]) -> Vec<u8> {
    const CLEAR: u16 = 256;
    const END: u16 = 257;
    // next[code * 256 + byte] = the code for that string plus the byte (0: none).
    let mut next = vec![0u16; 4096 * 256];
    let mut set: Vec<usize> = Vec::with_capacity(4096);
    let mut out = Vec::with_capacity(data.len() / 2 + 16);
    let (mut acc, mut nbits) = (0u32, 0u32);
    let mut width = 9u32;
    let mut free = 258u16;
    let mut put = |out: &mut Vec<u8>, code: u16, width: u32| {
        acc |= (code as u32) << nbits;
        nbits += width;
        while nbits >= 8 {
            out.push(acc as u8);
            acc >>= 8;
            nbits -= 8;
        }
    };
    put(&mut out, CLEAR, width);
    let mut it = data.iter();
    let Some(&first) = it.next() else {
        put(&mut out, END, width);
        if nbits > 0 {
            out.push(acc as u8);
        }
        return out;
    };
    let mut cur = first as u16;
    for &b in it {
        let slot = cur as usize * 256 + b as usize;
        let n = next[slot];
        if n != 0 {
            cur = n;
            continue;
        }
        put(&mut out, cur, width);
        if free < 4096 {
            next[slot] = free;
            set.push(slot);
            // The decoder widens its codes one step later than we add them.
            if free as u32 == 1 << width && width < 12 {
                width += 1;
            }
            free += 1;
        } else {
            put(&mut out, CLEAR, width);
            for &s in &set {
                next[s] = 0;
            }
            set.clear();
            free = 258;
            width = 9;
        }
        cur = b as u16;
    }
    put(&mut out, cur, width);
    put(&mut out, END, width);
    if nbits > 0 {
        out.push(acc as u8);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plain LZW decoder, to check the encoder against.
    fn unlzw(data: &[u8]) -> Vec<u8> {
        let mut dict: Vec<Vec<u8>> = Vec::new();
        let reset = |dict: &mut Vec<Vec<u8>>| {
            dict.clear();
            for i in 0..256u16 {
                dict.push(vec![i as u8]);
            }
            dict.push(vec![]);
            dict.push(vec![]);
        };
        reset(&mut dict);
        let (mut acc, mut nbits, mut width) = (0u32, 0u32, 9u32);
        let mut pos = 0;
        let mut out = Vec::new();
        let mut prev: Option<Vec<u8>> = None;
        loop {
            while nbits < width {
                acc |= (data[pos] as u32) << nbits;
                pos += 1;
                nbits += 8;
            }
            let code = (acc & ((1 << width) - 1)) as usize;
            acc >>= width;
            nbits -= width;
            if code == 256 {
                reset(&mut dict);
                width = 9;
                prev = None;
                continue;
            }
            if code == 257 {
                break;
            }
            let entry = if code < dict.len() {
                dict[code].clone()
            } else {
                let p = prev.clone().unwrap();
                let mut e = p.clone();
                e.push(p[0]);
                e
            };
            out.extend_from_slice(&entry);
            if let Some(p) = prev {
                let mut e = p;
                e.push(entry[0]);
                if dict.len() < 4096 {
                    dict.push(e);
                }
            }
            if dict.len() == (1 << width) && width < 12 {
                width += 1;
            }
            prev = Some(entry);
        }
        out
    }

    #[test]
    fn lzw_round_trip() {
        let mut v = Vec::new();
        let mut x: u32 = 7;
        for i in 0..60_000u32 {
            x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            // Runs and noise, so the table fills and clears more than once.
            v.push(if i % 3000 < 1500 {
                (i / 40 % 7) as u8
            } else {
                (x >> 16) as u8
            });
        }
        for data in [vec![], vec![5u8], v.clone(), v[..300].to_vec()] {
            assert_eq!(unlzw(&lzw(&data)), data);
        }
    }

    #[test]
    fn gif_frames_and_size() {
        let mut a = Rgba::filled(40, 30, [255, 255, 255, 255]);
        let mut b = a.clone();
        for p in b.pixels.chunks_exact_mut(4).take(200) {
            p[0] = 200;
            p[1] = 30;
            p[2] = 30;
        }
        let mut g = GifWriter::new(40, 30, &[a.clone(), b.clone()]);
        g.frame(&a, 10);
        g.frame(&a, 10); // the same: the first stays up longer
        g.frame(&b, 10);
        let bytes = g.finish();
        assert_eq!(&bytes[..6], b"GIF89a");
        assert_eq!(*bytes.last().unwrap(), 0x3B);
        // Two images: the whole first frame (shown 0.2 s), then only the changed box.
        let descs: Vec<usize> = (0..bytes.len() - 10)
            .filter(|&i| bytes[i] == 0x21 && bytes[i + 1] == 0xF9 && bytes[i + 2] == 4)
            .collect();
        assert_eq!(descs.len(), 2);
        assert_eq!(u16::from_le_bytes([bytes[descs[0] + 4], bytes[descs[0] + 5]]), 20);
        let d = descs[1] + 8;
        assert_eq!(bytes[d], 0x2C);
        let rh = u16::from_le_bytes([bytes[d + 7], bytes[d + 8]]);
        assert_eq!(rh, 5); // 200 pixels of a 40-wide picture: 5 rows
        a.pixels[0] = 0;
    }
}
