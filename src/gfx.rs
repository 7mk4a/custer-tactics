//! Thin drawing layer: GDI for text and boxes, GDI+ for smooth lines.
use std::ptr::null_mut;
use core_logic::{mix, neon, raster::Canvas};
use std::cell::{Cell, RefCell};
use windows_sys::Win32::{Foundation::*, Graphics::{Gdi::*, GdiPlus::*}};

pub const BG: u32 = 0x070D12; pub const PLATE: u32 = 0x04080C; /// the side panels
pub const PANEL: u32 = 0x0B151D; pub const ROW: u32 = 0x0E1B25; pub const SEL: u32 = 0x17303D; pub const LINE: u32 = 0x1E3D4A; pub const TXT: u32 = 0xEEF4F6; pub const MUTED: u32 = 0x8EA4B0;
pub const GOOD: u32 = 0x45D9AE; pub const BAD: u32 = 0xFF6470; pub const RED: u32 = 0xF01838; pub const ALERT: u32 = 0xFBD928;
const PLAYERS: [[u32; 5]; 2] = [[0xF7C325, 0x52E08A, 0xA98BFF, 0x55AEFF, 0xFF8C5A], [0xE69F00, 0x56B4E9, 0xF0E442, 0x00B383, 0xE58BC0]];
static PAL: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub fn player(i: usize) -> u32 { PLAYERS[PAL.load(std::sync::atomic::Ordering::Relaxed)][i] }
pub fn set_players(i: usize) { PAL.store(i.min(1), std::sync::atomic::Ordering::Relaxed) }
pub const ACCENTS: [u32; 4] = [0xF7C325, 0x4FE0D8, 0xFF5A68, 0xA98BFF];
static ACC: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub fn accent() -> u32 { ACCENTS[ACC.load(std::sync::atomic::Ordering::Relaxed)] }
pub fn set_accent(i: usize) { ACC.store(i.min(3), std::sync::atomic::Ordering::Relaxed) }
pub const T: usize = 0; pub const B: usize = 1; pub const S: usize = 2; pub const H: usize = 3; pub const BIG: usize = 4;
pub const LEFT: u32 = DT_LEFT; pub const CENTER: u32 = DT_CENTER; pub const RIGHT: u32 = DT_RIGHT;
fn cr(c: u32) -> COLORREF { (c >> 16 & 255) | (c & 0xFF00) | (c & 255) << 16 }
pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

/// A picture file: a map (by index), an agent (100 + index) or an ability (200 + its icon number).
#[derive(Clone, Copy, PartialEq)] pub struct Image(pub u16);
/// Pictures are read once per size, scaled, and closed again, so the originals don't sit in memory.
struct Art { dir: std::path::PathBuf, names: Vec<(u16, String)>, faces: Vec<((u16, i32), Vec<u32>)>, sheets: Vec<(Sheet, Vec<u32>)>, /// the last camera view, kept while the camera holds still
    view: (Sheet, (f32, f32, f32), Vec<u32>) }
/// A whole map drawn once at one size: map, size, turn, style, is it the close-up
#[derive(Clone, Copy, PartialEq)] struct Sheet(u16, i32, u8, bool, bool);
static mut ART: Option<Art> = None;
pub fn art_at(dir: std::path::PathBuf, names: Vec<(u16, String)>) { unsafe { ART = Some(Art { dir, names, faces: vec![], sheets: vec![], view: (Sheet(0, 0, 0, false, false), (0.0, 0.0, 0.0), vec![]) }); } }
/// The small maps are only needed while one is being chosen.
pub fn drop_thumbs() { unsafe { if let Some(a) = ART.as_mut() { a.faces.retain(|f| f.0.0 >= 100); } } }
/// The close-up map is only needed while something plays.
pub fn drop_closeups() { unsafe { if let Some(a) = ART.as_mut() { a.sheets.retain(|s| !s.0.4); a.view.2 = vec![]; a.view.1 = (0.0, 0.0, 0.0); } } }
const ARGB: i32 = 0x26200A; const PARGB: i32 = 0xE200B;
/// Opens a picture file, recoloured if asked.
unsafe fn open(a: &Art, i: Image, tint: bool) -> Option<*mut GpBitmap> {
    let n = &a.names.iter().find(|n| n.0 == i.0)?.1; let w = wide(a.dir.join(n).to_str()?); let mut src: *mut GpBitmap = null_mut(); if GdipCreateBitmapFromFile(w.as_ptr(), &mut src) != 0 || src.is_null() { return None; } if !tint { return Some(src); }
    let (mut iw, mut ih) = (0, 0); GdipGetImageWidth(src as _, &mut iw); GdipGetImageHeight(src as _, &mut ih); let r = Rect { X: 0, Y: 0, Width: iw as i32, Height: ih as i32 }; let mut d: BitmapData = std::mem::zeroed();
    if iw > 0 && iw <= 4096 && ih <= 4096 && GdipBitmapLockBits(src, &r, 3, ARGB, &mut d) == 0 { if d.Stride == iw as i32 * 4 { neon(std::slice::from_raw_parts_mut(d.Scan0 as *mut u32, (iw * ih) as usize), iw as usize); } GdipBitmapUnlockBits(src, &mut d); } Some(src)
}
/// Draws a picture at (x, y, side) on a fresh square of `px` pixels, turned by quarter turns. Uses up the picture.
unsafe fn bake(src: *mut GpBitmap, px: i32, back: u32, at: (f32, f32, f32), turn: u8) -> Option<Vec<u32>> {
    let (mut b, mut g): (*mut GpBitmap, *mut GpGraphics) = (null_mut(), null_mut()); let mut out = None;
    if GdipCreateBitmapFromScan0(px, px, 0, PARGB, null_mut(), &mut b) == 0 && GdipGetImageGraphicsContext(b as _, &mut g) == 0 {
        GdipGraphicsClear(g, back); GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic); GdipSetPixelOffsetMode(g, PixelOffsetModeHalf); let (l, t, s) = at; let c = [(l, t), (l + s, t), (l + s, t + s), (l, t + s)]; let q = turn as usize; let p = [c[q % 4], c[(q + 1) % 4], c[(q + 3) % 4]].map(|q| PointF { X: q.0, Y: q.1 }); GdipDrawImagePoints(g, src as _, p.as_ptr(), 3); GdipDeleteGraphics(g);
        let r = Rect { X: 0, Y: 0, Width: px, Height: px }; let mut d: BitmapData = std::mem::zeroed(); if GdipBitmapLockBits(b, &r, 1, PARGB, &mut d) == 0 { if d.Stride == px * 4 { out = Some(std::slice::from_raw_parts(d.Scan0 as *const u32, (px * px) as usize).to_vec()); } GdipBitmapUnlockBits(b, &mut d); }
    }
    if !b.is_null() { GdipDisposeImage(b as _); } GdipDisposeImage(src as _); out
}
/// The coach's drawings live inside the exe. The last few are kept at the size they were drawn.
const COACH: [&[u8]; 15] = [include_bytes!("../data/coach/flower.png"), include_bytes!("../data/coach/plot.png"), include_bytes!("../data/coach/shades.png"), include_bytes!("../data/coach/drop.png"), include_bytes!("../data/coach/card.png"), include_bytes!("../data/coach/sneak.png"), include_bytes!("../data/coach/kick.png"), include_bytes!("../data/coach/sleep.png"), include_bytes!("../data/coach/tired.png"), include_bytes!("../data/coach/gang.png"), include_bytes!("../data/coach/hug.png"), include_bytes!("../data/coach/bride.png"), include_bytes!("../data/coach/cheese.png"), include_bytes!("../data/coach/rose.png"), include_bytes!("../data/coach/point.png")];
struct Rat { pose: usize, room: (i32, i32), w: i32, h: i32, px: Vec<u32> }
static mut RATS: Vec<Rat> = Vec::new();
unsafe fn rat(pose: usize, room: (i32, i32)) -> Option<&'static Rat> {
    let r = &mut *std::ptr::addr_of_mut!(RATS); if let Some(i) = r.iter().position(|r| r.pose == pose && r.room == room) { return r.get(i); }
    let b = COACH.get(pose)?; let st = windows_sys::Win32::UI::Shell::SHCreateMemStream(b.as_ptr(), b.len() as u32); if st.is_null() { return None; } let mut src: *mut GpBitmap = null_mut(); let ok = GdipCreateBitmapFromStream(st, &mut src) == 0 && !src.is_null(); let mut out = None;
    if ok { let (mut iw, mut ih) = (0, 0); GdipGetImageWidth(src as _, &mut iw); GdipGetImageHeight(src as _, &mut ih); let k = (room.0 as f32 / iw.max(1) as f32).min(room.1 as f32 / ih.max(1) as f32); let (w, h) = (((iw as f32 * k) as i32).max(2), ((ih as f32 * k) as i32).max(2)); let (mut d, mut g): (*mut GpBitmap, *mut GpGraphics) = (null_mut(), null_mut());
        if GdipCreateBitmapFromScan0(w, h, 0, PARGB, null_mut(), &mut d) == 0 && GdipGetImageGraphicsContext(d as _, &mut g) == 0 { GdipGraphicsClear(g, 0); GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic); GdipSetPixelOffsetMode(g, PixelOffsetModeHalf); GdipDrawImageRectI(g, src as _, 0, 0, w, h); GdipDeleteGraphics(g);
            let q = Rect { X: 0, Y: 0, Width: w, Height: h }; let mut l: BitmapData = std::mem::zeroed(); if GdipBitmapLockBits(d, &q, 1, PARGB, &mut l) == 0 { if l.Stride == w * 4 { out = Some(Rat { pose, room, w, h, px: std::slice::from_raw_parts(l.Scan0 as *const u32, (w * h) as usize).to_vec() }); } GdipBitmapUnlockBits(d, &mut l); } }
        if !d.is_null() { GdipDisposeImage(d as _); } GdipDisposeImage(src as _); }
    let release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(*(*(st as *const *const *const core::ffi::c_void)).add(2)); release(st);
    while r.len() >= 3 { r.remove(0); } r.push(out?); r.last()
}
pub struct Surf { pub dpi: i32, pub dc: HDC, bm: HBITMAP, fonts: [HFONT; 5], w: i32, h: i32, px: *mut u32, clip: Cell<Option<(i32, i32, i32, i32)>>, wrote: Cell<bool>, /// pages that are narrower than the window start this many pixels to the right
    off: Cell<i32>, mask: RefCell<Vec<u8>> }
impl Surf {
    pub const fn new() -> Self { Surf { dpi: 96, dc: null_mut(), bm: null_mut(), fonts: [null_mut(); 5], w: 0, h: 0, px: null_mut(), clip: Cell::new(None), wrote: Cell::new(false), off: Cell::new(0), mask: RefCell::new(vec![]) } }
    pub fn px(&self, v: i32) -> i32 { (v * self.dpi + 48) / 96 }
    pub fn prepare(&mut self, like: HDC, dpi: i32, w: i32, h: i32) { unsafe {
        if !self.dc.is_null() && (self.dpi, self.w, self.h) == (dpi, w, h) { return; }
        if !self.dc.is_null() { DeleteDC(self.dc); DeleteObject(self.bm); for f in self.fonts { DeleteObject(f); } }
        (self.dpi, self.w, self.h) = (dpi, w, h);
        self.dc = CreateCompatibleDC(like); let mut bi: BITMAPINFO = std::mem::zeroed(); bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32; bi.bmiHeader.biWidth = self.px(w); bi.bmiHeader.biHeight = -self.px(h); bi.bmiHeader.biPlanes = 1; bi.bmiHeader.biBitCount = 32; let mut bits = null_mut(); self.bm = CreateDIBSection(like, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0); self.px = bits as *mut u32; SelectObject(self.dc, self.bm);
        for (i, (sz, bold)) in [(14, false), (14, true), (12, false), (18, true), (24, true)].into_iter().enumerate() {
            let face = wide(if bold { "Segoe UI Semibold" } else { "Segoe UI" });
            self.fonts[i] = CreateFontW(-self.px(sz), 0, 0, 0, if bold { 600 } else { 400 }, 0, 0, 0, DEFAULT_CHARSET as _, 0, 0, CLEARTYPE_QUALITY as _, 0, face.as_ptr());
        }
    } }
    pub fn shift(&self, x: i32) { let o = self.px(x); self.off.set(o); unsafe { SetViewportOrgEx(self.dc, o, 0, null_mut()); } }
    /// Hands the pixels to the painter. Text goes through Windows, so its queue is emptied first.
    fn paint(&self, f: impl FnOnce(&mut Canvas)) { unsafe { if self.px.is_null() { return; } if self.wrote.replace(false) { GdiFlush(); } let (w, h, o) = (self.px(self.w), self.px(self.h), self.off.get()); let clip = self.clip.get().unwrap_or((0, 0, w - o, h)); let clip = (clip.0.max(0), clip.1.max(0), clip.2.min(w - o), clip.3.min(h)); f(&mut Canvas { px: std::slice::from_raw_parts_mut(self.px.add(o as usize), (w * h - o) as usize), w, h, clip, mask: &mut self.mask.borrow_mut() }); } }
    pub fn fill(&self, x: i32, y: i32, w: i32, h: i32, c: u32) { let (a, b, r, d) = (self.px(x), self.px(y), self.px(x + w).min(self.px(self.w) - self.off.get()), self.px(y + h)); self.paint(|p| p.fill(a, b, r, d, c)) }
    pub fn frame(&self, x: i32, y: i32, w: i32, h: i32, c: u32) { self.round_line(x as f32 + 1.0, y as f32 + 1.0, w as f32 - 2.0, h as f32 - 2.0, 7.0, 2.0, c, 255) }
    fn draw(&self, x: i32, y: i32, w: i32, h: i32, s: &str, f: usize, c: u32, fl: u32) { unsafe {
        let mut b: Vec<u16> = s.encode_utf16().collect(); if b.is_empty() { return; }
        let mut r = RECT { left: self.px(x), top: self.px(y), right: self.px(x + w), bottom: self.px(y + h) };
        SelectObject(self.dc, self.fonts[f]); SetTextColor(self.dc, cr(c)); SetBkMode(self.dc, TRANSPARENT as _); self.wrote.set(true);
        DrawTextW(self.dc, b.as_mut_ptr(), b.len() as i32, &mut r, fl | DT_NOPREFIX | DT_END_ELLIPSIS);
    } }
    pub fn text(&self, x: i32, y: i32, w: i32, h: i32, s: &str, f: usize, c: u32, al: u32) { self.draw(x, y, w, h, s, f, c, al | DT_SINGLELINE | DT_VCENTER) }
    pub fn para(&self, x: i32, y: i32, w: i32, h: i32, s: &str, f: usize, c: u32) { self.draw(x, y, w, h, s, f, c, DT_WORDBREAK) }
    /// How tall wrapped text will be, in layout units.
    pub fn measure(&self, w: i32, s: &str, f: usize) -> i32 { if s.is_empty() { return 0; } unsafe {
        let b: Vec<u16> = s.encode_utf16().collect(); let mut r = RECT { left: 0, top: 0, right: self.px(w), bottom: 0 };
        SelectObject(self.dc, self.fonts[f]); DrawTextW(self.dc, b.as_ptr() as _, b.len() as i32, &mut r, DT_WORDBREAK | DT_NOPREFIX | DT_CALCRECT); r.bottom * 96 / self.dpi + 1
    } }
    /// Empty text has no memory of its own, so Windows must never be asked about it.
    pub fn width(&self, s: &str, f: usize) -> i32 { if s.is_empty() { return 0; } unsafe { let b: Vec<u16> = s.encode_utf16().collect(); let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 }; SelectObject(self.dc, self.fonts[f]); DrawTextW(self.dc, b.as_ptr() as _, b.len() as i32, &mut r, DT_SINGLELINE | DT_NOPREFIX | DT_CALCRECT); r.right * 96 / self.dpi + 1 } }
    fn k(&self) -> f32 { self.dpi as f32 / 96.0 }
    pub fn lines(&self, p: &[(f32, f32)], w: f32, c: u32, a: u32) { self.strokes(&[p], w, false, c, a) }
    /// Several lines as one layer, with a soft glow if asked.
    pub fn strokes(&self, l: &[&[(f32, f32)]], w: f32, glow: bool, c: u32, a: u32) { let k = self.k(); let v: Vec<Vec<(f32, f32)>> = l.iter().map(|l| l.iter().map(|q| (q.0 * k, q.1 * k)).collect()).collect(); let v: Vec<&[(f32, f32)]> = v.iter().map(|x| &x[..]).collect(); self.paint(|p| p.strokes(&v, w * k, glow, c, a)) }
    pub fn glow(&self, p: &[(f32, f32)], w: f32, c: u32, a: u32) { self.strokes(&[p], w, true, c, a) }
    pub fn shape(&self, p: &[(f32, f32)], c: u32) { let k = self.k(); let v: Vec<(f32, f32)> = p.iter().map(|q| (q.0 * k, q.1 * k)).collect(); self.paint(|q| q.shape(&v, c, 255)) }
    pub fn dot(&self, x: f32, y: f32, r: f32, c: u32) { self.disc(x, y, r, c, 255) }
    pub fn disc(&self, x: f32, y: f32, r: f32, c: u32, a: u32) { let k = self.k(); self.paint(|p| p.disc(x * k, y * k, r * k, c, a)) }
    pub fn ring(&self, x: f32, y: f32, r: f32, w: f32, c: u32, a: u32) { let k = self.k(); self.paint(|p| p.ring(x * k, y * k, r * k, w * k, c, a)) }
    pub fn square(&self, x: f32, y: f32, r: f32, c: u32) { self.shape(&[(x - r, y - r), (x + r, y - r), (x + r, y + r), (x - r, y + r)], c) }
    /// Keeps drawing and text inside a box.
    pub fn clip(&self, r: Option<(i32, i32, i32, i32)>) { unsafe { match r { Some((x, y, w, h)) => { let q = (self.px(x), self.px(y), self.px(x + w), self.px(y + h)); self.clip.set(Some(q)); SelectClipRgn(self.dc, null_mut()); IntersectClipRect(self.dc, q.0, q.1, q.2, q.3); } None => { self.clip.set(None); SelectClipRgn(self.dc, null_mut()); } } } }
    /// Puts the map on the board: `pic` is where the picture sits (x, y, side) inside a board of side 1, `see` the visible part (x, y, side).
    pub fn map(&self, i: Image, turn: u8, tint: bool, at: (i32, i32, i32), pic: (f32, f32, f32), see: (f32, f32, f32), wide: i32) -> bool { unsafe {
        let close = see.2 < 0.999; let (x, y, side) = (self.px(at.0), self.px(at.1), self.px(at.2)); let px = if close { (side * 7 / 4).min(1700) } else { side }; let key = Sheet(i.0, px, turn, tint, close);
        let Some(a) = ART.as_mut() else { return false }; if !a.sheets.iter().any(|s| s.0 == key) {
            let Some(src) = open(a, i, tint) else { return false }; if close { drop_closeups(); } let f = px as f32; let Some(v) = bake(src, px, 0xFF000000 | PLATE, (pic.0 * f, pic.1 * f, pic.2 * f), turn) else { return false }; let a = ART.as_mut().unwrap(); while a.sheets.len() >= 3 { a.sheets.remove(0); } a.sheets.push((key, v)); }
        let a = ART.as_mut().unwrap(); let v = &a.sheets.iter().find(|s| s.0 == key).unwrap().1; let f = px as f32; if !close { self.paint(|p| p.picture((x, y, side), v, px, (0.0, 0.0, f))); return true; }
        let more = self.px(wide); let step = see.2 * f / side as f32; let part = (see.0 * f - more as f32 * step, see.1 * f - more as f32 * step, see.2 * f + 2.0 * more as f32 * step); let (x, y, side) = (x - more, y - more, side + 2 * more); let same = a.view.0 == key && a.view.1 == part; let n = (side * side) as usize;
        if same && a.view.2.len() != n { a.view.2 = vec![0; n]; let mut m = vec![]; Canvas { px: &mut a.view.2, w: side, h: side, clip: (0, 0, side, side), mask: &mut m }.picture((0, 0, side), v, px, part); }
        if same { self.paint(|p| p.picture((x, y, side), &a.view.2, side, (0.0, 0.0, side as f32))); } else { a.view.0 = key; a.view.1 = part; a.view.2.clear(); self.paint(|p| p.picture((x, y, side), v, px, part)); } true
    } }
    pub fn round(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: u32, a: u32) { let k = self.k(); self.paint(|p| p.round(x * k, y * k, w * k, h * k, r * k, None, c, a)) }
    pub fn round_line(&self, x: f32, y: f32, w: f32, h: f32, r: f32, t: f32, c: u32, a: u32) { let k = self.k(); self.paint(|p| p.round(x * k, y * k, w * k, h * k, r * k, Some(t * k), c, a)) }
    /// Panels and buttons get round corners. Thin strips stay plain, and edge markers become small pills.
    pub fn card(&self, x: i32, y: i32, w: i32, h: i32, c: u32) { let f = |x: i32, y: i32, w: i32, h: i32, r: f32| self.round(x as f32, y as f32, w as f32, h as f32, r, c, 255); if w == 4 && h > 16 { f(x + 2, y + h / 4, 3, h - h / 4 * 2, 1.5) } else if h == 4 && w > 16 { f(x + 10, y, w - 20, 3, 1.5) } else if w.min(h) < 14 || x <= 0 { self.fill(x, y, w, h, c) } else { f(x, y, w, h, 7.0) } }
    /// An agent's portrait on a rounded tile. Falls back to the first two letters of the name.
    pub fn tile(&self, i: Option<Image>, name: &str, x: f32, y: f32, r: f32, c: u32, me: bool, light: bool) { unsafe {
        let k = self.k(); let b = (r * 0.11).max(1.6); let o = r * 0.38; let sq = |g: f32, q: f32, c: u32, a: u32| self.round(x - r - g, y - r - g, (r + g) * 2.0, (r + g) * 2.0, q + g, c, a);
        if light { self.paint(|p| p.halo((x - r - b) * k, (y - r - b) * k, (r + b) * 2.0 * k, (r + b) * 2.0 * k, (o + b) * k, r * 0.62 * k, c, 120)); } if me { sq(b + 2.2, o, TXT, 255); } sq(b + if me { 0.6 } else { 1.0 }, o, PLATE, 255); sq(b, o, c, 255); sq(0.0, o * 0.8, mix(0x0A1A22, c, 0.42), 255);
        // portraits are kept at a few sizes and fitted while drawing
        if let Some(i) = i { let n = ((r * 2.0 * k) as i32 + 23) / 24 * 24; if let Some(a) = ART.as_mut() { if !a.faces.iter().any(|f| f.0 == (i.0, n)) { if let Some(v) = open(a, i, false).and_then(|s| bake(s, n, 0, (0.0, 0.0, n as f32), 0)) { if a.faces.len() > 90 { a.faces.remove(0); } a.faces.push(((i.0, n), v)); } } if let Some(f) = a.faces.iter().find(|f| f.0 == (i.0, n)) { self.paint(|p| p.portrait((x - r) * k, (y - r) * k, r * 2.0 * k, o * 0.8 * k, &f.1, n as usize)); return; } } }
        let s: String = name.chars().take(2).collect(); self.text((x - r) as i32 - 3, (y - 10.0) as i32, (r * 2.0) as i32 + 7, 20, &s, if r < 13.0 { S } else { B }, TXT, CENTER);
    } }
    /// The coach, standing at the bottom middle of a box. `size` and `squash` make him pop and bounce.
    pub fn rat(&self, pose: usize, at: (i32, i32, i32, i32), size: f32, squash: f32) { unsafe { let room = (self.px(at.2), self.px(at.3)); if let Some(r) = rat(pose, room) { let k = self.k(); let (w, h) = (r.w as f32 * size * (2.0 - squash), r.h as f32 * size * squash); let still = size == 1.0 && squash == 1.0; let (x, y) = ((at.0 as f32 + at.2 as f32 / 2.0) * k - w / 2.0, (at.1 + at.3) as f32 * k - h); let (x, y) = if still { (x.round(), y.round()) } else { (x, y) }; self.paint(|p| p.sprite(x, y, w, h, &r.px, r.w as usize, r.h as usize)); } } }
    /// Small wrapped text, centred.
    pub fn label_in(&self, x: i32, y: i32, w: i32, h: i32, s: &str, f: usize, c: u32) { self.draw(x, y, w, h + 4, s, f, c, DT_WORDBREAK | CENTER) }
    /// A white picture such as an ability icon. False if it isn't there yet.
    pub fn glyph(&self, i: Image, x: f32, y: f32, r: f32) -> bool { unsafe { let k = self.k(); let n = ((r * 2.0 * k) as i32 + 23) / 24 * 24; let Some(a) = ART.as_mut() else { return false }; if !a.faces.iter().any(|f| f.0 == (i.0, n)) { let Some(v) = open(a, i, false).and_then(|s| bake(s, n, 0, (0.0, 0.0, n as f32), 0)) else { return false }; if a.faces.len() > 90 { a.faces.remove(0); } a.faces.push(((i.0, n), v)); } let f = a.faces.iter().find(|f| f.0 == (i.0, n)).unwrap(); self.paint(|p| p.portrait((x - r) * k, (y - r) * k, r * 2.0 * k, 0.5, &f.1, n as usize)); true } }
    /// A filled shape you can see through.
    pub fn tint(&self, p: &[(f32, f32)], c: u32, a: u32) { let k = self.k(); let v: Vec<(f32, f32)> = p.iter().map(|q| (q.0 * k, q.1 * k)).collect(); self.paint(|q| q.shape(&v, c, a)) }
    /// Small text with a dark edge, readable on any floor.
    pub fn label(&self, x: i32, y: i32, w: i32, h: i32, s: &str, f: usize, c: u32) { for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] { self.text(x + dx, y + dy, w, h, s, f, 0x0B101A, CENTER); } self.text(x, y, w, h, s, f, c, CENTER); }
    /// The finished picture as an ordinary bitmap, for the clipboard.
    pub fn take_bitmap(&mut self, like: HDC) -> HBITMAP { unsafe { GdiFlush(); let (w, h) = (self.px(self.w), self.px(self.h)); let b = CreateCompatibleBitmap(like, w, h); let d = CreateCompatibleDC(like); let o = SelectObject(d, b); BitBlt(d, 0, 0, w, h, self.dc, 0, 0, SRCCOPY); SelectObject(d, o); DeleteDC(d); DeleteDC(self.dc); DeleteObject(self.bm); for f in self.fonts { DeleteObject(f); } self.dc = null_mut(); b } }
    /// The mark: a route that bends into a C and ends in an arrow.
    pub fn logo(&self, x: f32, y: f32, s: f32) {
        let at = |a: f32, r: f32| { let t = a.to_radians(); (x + s * (0.5 + r * t.cos()), y + s * (0.5 + r * t.sin())) };
        let arc: Vec<_> = (0..=28).map(|i| at(40.0 + i as f32 * 9.2, 0.36)).collect();
        self.lines(&arc, s * 0.13, accent(), 255);
        let (tip, a, b) = (at(329.0, 0.37), at(292.0, 0.56), at(292.0, 0.16)); self.shape(&[tip, a, b], accent());
        let d = at(40.0, 0.36); self.dot(d.0, d.1, s * 0.125, TXT);
    }
    /// Puts the page in the middle of a bigger window and fills the rest, with the line under the tabs running through.
    pub fn show_at(&self, to: HDC, ox: i32, oy: i32, full: (i32, i32), rule: i32) { unsafe { let (w, h) = (self.px(self.w), self.px(self.h)); if full != (w, h) { let b = CreateSolidBrush(cr(BG)); for r in [RECT { left: 0, top: 0, right: full.0, bottom: oy }, RECT { left: 0, top: oy + h, right: full.0, bottom: full.1 }, RECT { left: 0, top: oy, right: ox, bottom: oy + h }, RECT { left: ox + w, top: oy, right: full.0, bottom: oy + h }] { if r.right > r.left && r.bottom > r.top { FillRect(to, &r, b); } } DeleteObject(b); let b = CreateSolidBrush(cr(LINE)); let (t, e) = (oy + self.px(rule), oy + self.px(rule + 1)); for r in [RECT { left: 0, top: t, right: ox, bottom: e }, RECT { left: ox + w, top: t, right: full.0, bottom: e }] { if r.right > r.left { FillRect(to, &r, b); } } DeleteObject(b); } BitBlt(to, ox, oy, w, h, self.dc, 0, 0, SRCCOPY); } }
    pub fn show(&self, to: HDC) { unsafe { BitBlt(to, 0, 0, self.px(self.w), self.px(self.h), self.dc, 0, 0, SRCCOPY); } }
}
pub fn start() { unsafe { let mut t = 0usize; let i = GdiplusStartupInput { GdiplusVersion: 1, DebugEventCallback: 0, SuppressBackgroundThread: 0, SuppressExternalCodecs: 1 }; GdiplusStartup(&mut t, &i, null_mut()); } }
