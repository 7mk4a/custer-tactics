//! A small software painter: soft lines, round shapes and pictures, straight into 32-bit pixels. No Windows code.
pub struct Canvas<'a> { pub px: &'a mut [u32], pub w: i32, pub h: i32, /// left, top, right, bottom
    pub clip: (i32, i32, i32, i32), pub mask: &'a mut Vec<u8> }
type P = (f32, f32);
#[inline(always)] fn blend(d: u32, c: u32, a: u32) -> u32 { let a = a + (a >> 7); let i = 256 - a; (((d & 0xFF00FF) * i + (c & 0xFF00FF) * a) >> 8 & 0xFF00FF) | (((d & 0xFF00) * i + (c & 0xFF00) * a) >> 8 & 0xFF00) }
#[inline(always)] fn lerp(a: u32, b: u32, t: u32) -> u32 { let i = 256 - t; (((a & 0xFF00FF) * i + (b & 0xFF00FF) * t) >> 8 & 0xFF00FF) | ((a >> 8 & 0xFF00FF) * i + (b >> 8 & 0xFF00FF) * t) & 0xFF00FF00 }
impl Canvas<'_> {
    fn area(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> (i32, i32, i32, i32) { ((x0.floor() as i32).max(self.clip.0), (y0.floor() as i32).max(self.clip.1), (x1.ceil() as i32).min(self.clip.2), (y1.ceil() as i32).min(self.clip.3)) }
    pub fn fill(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u32) { let (x0, x1) = (x0.clamp(0, self.w) as usize, x1.clamp(0, self.w) as usize); for y in y0.max(0)..y1.min(self.h) { let r = y as usize * self.w as usize; if x0 < x1 { self.px[r + x0..r + x1].fill(c); } } }
    /// Lines with round ends and, if asked, a soft glow. All of them share one layer, so crossings don't get brighter.
    pub fn strokes(&mut self, lines: &[&[P]], w: f32, glow: bool, c: u32, a: u32) {
        let half = (w / 2.0).max(0.5); let r = if glow { half * 3.4 + 2.0 } else { half + 1.0 }; if a == 0 { return; }
        let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN)); for p in lines.iter().flat_map(|l| l.iter()) { lo = (lo.0.min(p.0), lo.1.min(p.1)); hi = (hi.0.max(p.0), hi.1.max(p.1)); } if lo.0 > hi.0 { return; }
        let (x0, y0, x1, y1) = self.area(lo.0 - r, lo.1 - r, hi.0 + r, hi.1 + r); if x0 >= x1 || y0 >= y1 { return; } let mw = (x1 - x0) as usize; self.mask.clear(); self.mask.resize(mw * (y1 - y0) as usize, 0); let sc = 255.0 / r;
        for l in lines { let one = [l[0], l[0]]; let l: &[P] = if l.len() < 2 { &one } else { l }; for s in l.windows(2) { let (a, b) = (s[0], s[1]); let (dx, dy) = (b.0 - a.0, b.1 - a.1); let len2 = dx * dx + dy * dy; let len = len2.sqrt();
            let (sx, ex) = ((a.0.min(b.0) - r).max(x0 as f32), (a.0.max(b.0) + r).min(x1 as f32)); for y in ((a.1.min(b.1) - r).floor() as i32).max(y0)..((a.1.max(b.1) + r).ceil() as i32).min(y1) {
                let py = y as f32 + 0.5 - a.1; let (mut u, mut v) = (sx, ex); if dy.abs() > 0.01 { let m = a.0 + py * dx / dy; let q = r * len / dy.abs() + 1.0; u = u.max(m - q); v = v.min(m + q); } if u >= v { continue; }
                let row = (y - y0) as usize * mw; for x in u.floor() as i32..(v.ceil() as i32).min(x1) { let px = x as f32 + 0.5 - a.0; let t = if len2 > 0.0001 { ((px * dx + py * dy) / len2).clamp(0.0, 1.0) } else { 0.0 }; let (ex, ey) = (px - t * dx, py - t * dy); let d2 = ex * ex + ey * ey; if d2 < r * r { let m = ((r - d2.sqrt()) * sc) as u8; let q = &mut self.mask[row + (x - x0).max(0) as usize]; if m > *q { *q = m; } } } } } }
        let mut lut = [0u32; 256]; for (i, v) in lut.iter_mut().enumerate().skip(1) { let d = r - i as f32 / sc; let body = (half + 0.5 - d).clamp(0.0, 1.0); let soft = if glow { let q = (1.0 - (d - half).max(0.0) / (r - half)).clamp(0.0, 1.0); 0.40 * q * q } else { 0.0 }; *v = (body.max(soft) * a as f32) as u32; }
        for y in y0..y1 { let m = &self.mask[(y - y0) as usize * mw..][..mw]; let d = &mut self.px[(y * self.w + x0) as usize..][..mw]; for (d, &m) in d.iter_mut().zip(m) { if m > 0 { let a = lut[m as usize]; if a >= 255 { *d = c; } else if a > 0 { *d = blend(*d, c, a); } } } }
    }
    pub fn disc(&mut self, x: f32, y: f32, r: f32, c: u32, a: u32) { self.ring(x, y, r / 2.0, r, c, a) }
    /// A ring around a middle radius. A full disc is a ring as thick as it is wide.
    pub fn ring(&mut self, x: f32, y: f32, r: f32, t: f32, c: u32, a: u32) {
        let (o, n) = (r + t / 2.0, r - t / 2.0); let (x0, y0, x1, y1) = self.area(x - o - 1.0, y - o - 1.0, x + o + 1.0, y + o + 1.0); if a == 0 { return; }
        for v in y0..y1 { let dy = v as f32 + 0.5 - y; let s = (o + 1.0) * (o + 1.0) - dy * dy; if s <= 0.0 { continue; } let s = s.sqrt(); let g = { let q = (n - 1.0).max(0.0); let g = q * q - dy * dy; if g > 0.0 { g.sqrt() } else { 0.0 } };
            let row = (v * self.w) as usize; for (u0, u1) in if g > 1.0 { [((x - s) as i32, (x - g).ceil() as i32), ((x + g) as i32, (x + s).ceil() as i32)] } else { [((x - s) as i32, (x + s).ceil() as i32), (0, 0)] } { for u in u0.max(x0)..u1.min(x1) { let dx = u as f32 + 0.5 - x; let d = (dx * dx + dy * dy).sqrt(); let m = (o + 0.5 - d).clamp(0.0, 1.0).min(if n > 0.01 { (d - n + 0.5).clamp(0.0, 1.0) } else { 1.0 }); let m = (m * a as f32) as u32; if m > 0 { let q = &mut self.px[row + u as usize]; *q = blend(*q, c, m); } } } }
    }
    /// Distance to the edge of a round-cornered box, negative inside.
    #[inline(always)] fn edge(px: f32, py: f32, hw: f32, hh: f32, r: f32) -> f32 { let (qx, qy) = (px.abs() - hw + r, py.abs() - hh + r); if qx > 0.0 && qy > 0.0 { (qx * qx + qy * qy).sqrt() - r } else { qx.max(qy) - r } }
    /// A round-cornered box: filled, or as an outline `t` thick.
    pub fn round(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, t: Option<f32>, c: u32, a: u32) {
        let e = t.map_or(0.0, |t| t / 2.0); let (x0, y0, x1, y1) = self.area(x - e - 1.0, y - e - 1.0, x + w + e + 1.0, y + h + e + 1.0); if a == 0 || x0 >= x1 { return; } let r = r.min(w / 2.0).min(h / 2.0); let (cx, cy, hw, hh) = (x + w / 2.0, y + h / 2.0, w / 2.0, h / 2.0);
        for v in y0..y1 { let py = v as f32 + 0.5 - cy; let row = (v * self.w) as usize; let flat = py.abs() < hh - r - 1.0; let inner = (((cx - hw + r + 1.0).ceil() as i32).clamp(x0, x1), ((cx + hw - r - 1.0) as i32).clamp(x0, x1)); let mut u = x0;
            while u < x1 { if u == inner.0 && inner.1 > inner.0 && (flat || py.abs() < hh - 1.0 - e) { if t.is_none() { let d = &mut self.px[row + inner.0 as usize..row + inner.1 as usize]; if a >= 255 { d.fill(c); } else { for q in d { *q = blend(*q, c, a); } } u = inner.1; continue; } else if flat || py.abs() < hh - r.max(e) - 1.0 { u = inner.1; continue; } }
                let d = Self::edge(u as f32 + 0.5 - cx, py, hw, hh, r); let m = match t { None => 0.5 - d, Some(_) => e + 0.5 - d.abs() }.clamp(0.0, 1.0); let m = (m * a as f32) as u32; if m > 0 { let q = &mut self.px[row + u as usize]; *q = blend(*q, c, m); } u += 1; } }
    }
    /// A box whose light fades outwards.
    pub fn halo(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, g: f32, c: u32, a: u32) {
        let (x0, y0, x1, y1) = self.area(x - g, y - g, x + w + g, y + h + g); let (cx, cy, hw, hh) = (x + w / 2.0, y + h / 2.0, w / 2.0, h / 2.0);
        for v in y0..y1 { let row = (v * self.w) as usize; let py = v as f32 + 0.5 - cy; for u in x0..x1 { let d = Self::edge(u as f32 + 0.5 - cx, py, hw, hh, r); if d > -1.5 && d < g { let q = 1.0 - d.max(0.0) / g; let m = (q * q * a as f32) as u32; if m > 0 { let q = &mut self.px[row + u as usize]; *q = blend(*q, c, m); } } } }
    }
    /// Any filled shape, smoothed with four passes per row.
    pub fn shape(&mut self, p: &[P], c: u32, a: u32) {
        let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN)); for p in p { lo = (lo.0.min(p.0), lo.1.min(p.1)); hi = (hi.0.max(p.0), hi.1.max(p.1)); } let (x0, y0, x1, y1) = self.area(lo.0, lo.1, hi.0 + 1.0, hi.1 + 1.0); if x0 >= x1 || p.len() < 3 { return; }
        let n = (x1 - x0) as usize; let mut cov = vec![0f32; n]; let mut xs: Vec<f32> = vec![];
        for y in y0..y1 { cov.fill(0.0); for s in 0..4 { let sy = y as f32 + s as f32 * 0.25 + 0.125; xs.clear(); for i in 0..p.len() { let (a, b) = (p[i], p[(i + 1) % p.len()]); if (a.1 <= sy) != (b.1 <= sy) { xs.push(a.0 + (sy - a.1) * (b.0 - a.0) / (b.1 - a.1) - x0 as f32); } } xs.sort_by(f32::total_cmp);
                for q in xs.chunks_exact(2) { let (u, v) = (q[0].clamp(0.0, n as f32), q[1].clamp(0.0, n as f32)); for x in u as usize..(v.ceil() as usize).min(n) { cov[x] += ((v.min(x as f32 + 1.0) - u.max(x as f32)).max(0.0)) * 0.25; } } }
            let row = (y * self.w + x0) as usize; for (x, m) in cov.iter().enumerate() { let m = (m.min(1.0) * a as f32) as u32; if m > 0 { let q = &mut self.px[row + x]; *q = blend(*q, c, m); } } }
    }
    /// Copies an opaque square picture, or a part of it scaled up or down. `s` = left, top and side of the part, in picture pixels.
    pub fn picture(&mut self, at: (i32, i32, i32), src: &[u32], n: i32, s: (f32, f32, f32)) {
        let (x0, y0) = (at.0.max(self.clip.0), at.1.max(self.clip.1)); let (x1, y1) = ((at.0 + at.2).min(self.clip.2), (at.1 + at.2).min(self.clip.3)); if x0 >= x1 { return; }
        if n == at.2 && s.2 as i32 == n { for y in y0..y1 { let a = ((y - at.1) * n + x0 - at.0) as usize; let d = (y * self.w + x0) as usize; let l = (x1 - x0) as usize; self.px[d..d + l].copy_from_slice(&src[a..a + l]); } return; }
        let step = s.2 / at.2 as f32; let fix = |v: f32| (v * 65536.0) as i64; let top = (n as i64 - 1) * 65536 - 1; let dx = fix(step);
        for y in y0..y1 { let v = (fix(s.1 + ((y - at.1) as f32 + 0.5) * step) - 32768).clamp(0, top); let (r, fy) = ((v >> 16) as usize * n as usize, (v >> 8 & 255) as u32); let (a, b) = (&src[r..r + n as usize], &src[r + n as usize..r + 2 * n as usize]); let mut u = fix(s.0 + ((x0 - at.0) as f32 + 0.5) * step) - 32768;
            for d in &mut self.px[(y * self.w + x0) as usize..(y * self.w + x1) as usize] { let q = u.clamp(0, top); u += dx; let i = (q >> 16) as usize; let (p, q2, r, t) = (a[i], a[i + 1], b[i], b[i + 1]); *d = if p == q2 && p == r && p == t { p } else { let fx = (q >> 8 & 255) as u32; lerp(lerp(p, q2, fx), lerp(r, t, fx), fy) }; } }
    }
    /// A see-through picture of any shape (colours already multiplied by alpha), `n` x `m` pixels, stretched to fit.
    pub fn sprite(&mut self, x: f32, y: f32, w: f32, h: f32, src: &[u32], n: usize, m: usize) {
        if w < 1.0 || h < 1.0 || n < 2 || m < 2 || src.len() < n * m { return; } let (x0, y0, x1, y1) = self.area(x, y, x + w, y + h); let (kx, ky) = (n as f32 / w, m as f32 / h);
        for v in y0..y1 { let row = (v * self.w) as usize; let sy = ((v as f32 + 0.5 - y) * ky - 0.5).clamp(0.0, m as f32 - 1.001); let (iy, fy) = (sy as usize * n, (sy.fract() * 256.0) as u32);
            for u in x0..x1 { let sx = ((u as f32 + 0.5 - x) * kx - 0.5).clamp(0.0, n as f32 - 1.001); let (i, fx) = (iy + sx as usize, (sx.fract() * 256.0) as u32); let (a, b, c, d) = (src[i], src[i + 1], src[i + n], src[i + n + 1]); if a | b | c | d == 0 { continue; }
                let c = if a == b && a == c && a == d { a } else { lerp(lerp(a, b, fx), lerp(c, d, fx), fy) }; let q = &mut self.px[row + u as usize]; let inv = 255 - (c >> 24); if inv == 0 { *q = c & 0xFFFFFF; continue; } let inv = inv + (inv >> 7); *q = (c & 0xFFFFFF) + (((*q & 0xFF00FF) * inv >> 8 & 0xFF00FF) | ((*q & 0xFF00) * inv >> 8 & 0xFF00)); } }
    }
    /// A see-through square picture (colours already multiplied by alpha) inside round corners.
    pub fn portrait(&mut self, x: f32, y: f32, side: f32, r: f32, src: &[u32], n: usize) {
        let (x0, y0, x1, y1) = self.area(x, y, x + side, y + side); let k = n as f32 / side; let h = side / 2.0; let top = n as f32 - 1.001;
        for v in y0..y1 { let row = (v * self.w) as usize; let py = v as f32 + 0.5 - y; let sy = (py * k - 0.5).clamp(0.0, top); let (iy, fy) = (sy as usize, (sy.fract() * 256.0) as u32); for u in x0..x1 { let px = u as f32 + 0.5 - x; let m = (0.5 - Self::edge(px - h, py - h, h, h, r)).clamp(0.0, 1.0); if m <= 0.0 { continue; }
            let sx = (px * k - 0.5).clamp(0.0, top); let (ix, fx) = (sx as usize, (sx.fract() * 256.0) as u32); let i = iy * n + ix; let c = lerp(lerp(src[i], src[i + 1], fx), lerp(src[i + n], src[i + n + 1], fx), fy); let c = if m < 1.0 { lerp(0, c, (m * 256.0) as u32) } else { c }; let inv = 255 - (c >> 24); let d = &mut self.px[row + u as usize]; let inv = inv + (inv >> 7);
            *d = (c & 0xFFFFFF) + (((*d & 0xFF00FF) * inv >> 8 & 0xFF00FF) | ((*d & 0xFF00) * inv >> 8 & 0xFF00)); } }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn on(f: impl FnOnce(&mut Canvas)) -> Vec<u32> { let (mut p, mut m) = (vec![0u32; 100 * 80], vec![]); f(&mut Canvas { px: &mut p, w: 100, h: 80, clip: (0, 0, 100, 80), mask: &mut m }); p }
    fn lum(p: &[u32]) -> u64 { p.iter().map(|c| (c & 255) as u64).sum() }
    #[test] fn sizes_are_right() {
        let near = |a: u64, b: f32, n: &str| assert!((a as f32 / 255.0 / b - 1.0).abs() < 0.03, "{n}: {} {b}", a as f32 / 255.0);
        near(lum(&on(|c| c.disc(50.0, 40.0, 20.0, 0xFFFFFF, 255))), 1256.6, "disc"); near(lum(&on(|c| c.ring(50.0, 40.0, 20.0, 4.0, 0xFFFFFF, 255))), 502.6, "ring"); near(lum(&on(|c| c.round(10.3, 10.6, 60.0, 40.0, 8.0, None, 0xFFFFFF, 255))), 2345.0, "box"); near(lum(&on(|c| c.round(10.0, 10.0, 60.0, 40.0, 8.0, Some(2.0), 0xFFFFFF, 255))), 372.5, "outline");
        near(lum(&on(|c| c.strokes(&[&[(10.0, 40.0), (50.0, 40.0), (90.0, 40.0)]], 10.0, false, 0xFFFFFF, 255))), 878.5, "line"); near(lum(&on(|c| c.shape(&[(10.0, 10.0), (70.0, 10.0), (10.0, 60.0)], 0xFFFFFF, 255))), 1500.0, "triangle");
    }
    #[test] fn nothing_leaves_the_canvas() {
        for i in 0..400 { let f = |k: i32| ((i * 7919 + k * 104729) % 400 - 150) as f32; let p = on(|c| { c.clip = (20, 10, 80, 60); c.strokes(&[&[(f(1), f(2)), (f(3), f(4))], &[(f(5), f(6))]], 9.0, true, 0xFFFFFF, 200); c.disc(f(7), f(8), f(9).abs(), 0xFFFFFF, 90); c.ring(f(1), f(3), f(5).abs(), 3.0, 0xFFFFFF, 90); c.round(f(2), f(4), f(6).abs() + 1.0, f(8).abs() + 1.0, 9.0, None, 0xFFFFFF, 90); c.round(f(2), f(4), f(6).abs() + 1.0, f(8).abs() + 1.0, 9.0, Some(3.0), 0xFFFFFF, 90); c.halo(f(3), f(1), 30.0, 30.0, 6.0, 9.0, 0xFFFFFF, 90); c.shape(&[(f(1), f(2)), (f(3), f(4)), (f(5), f(6)), (f(7), f(8))], 0xFFFFFF, 90); c.portrait(f(2), f(5), 40.0, 9.0, &vec![0xFF808080; 32 * 32], 32); });
            for y in 0..80 { for x in 0..100 { if !(20..80).contains(&x) || !(10..60).contains(&y) { assert_eq!(p[y * 100 + x], 0); } } } }
    }
    #[test] fn pictures_scale() { let s: Vec<u32> = (0..64 * 64).map(|i| if i % 64 < 32 { 0xFF102030 } else { 0xFF405060 }).collect(); let p = on(|c| c.picture((10, 10, 40), &s, 64, (0.0, 0.0, 64.0))); assert_eq!(p[30 * 100 + 15], 0xFF102030); assert_eq!(p[30 * 100 + 45], 0xFF405060); assert_eq!(p[5], 0); let p = on(|c| c.picture((0, 0, 64), &s, 64, (0.0, 0.0, 64.0))); assert_eq!(p[63], 0xFF405060); let p = on(|c| c.picture((60, 50, 64), &s, 64, (16.0, 16.0, 32.0))); assert_eq!(p[79 * 100 + 61], 0xFF102030); }
}
