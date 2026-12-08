//! Pixel pictures baked once into Bevy images (tiles, props, the menorah, text in the 8 px font):
//! a small RGBA canvas with the JS 2D canvas's calls (fill_rect, ellipse, sprite blits, text), and
//! the darkness layer's mask. Colours are CSS-style `#rrggbb` / `#rrggbbaa` strings or `[r,g,b,a]`.

use crate::font::GLYPHS;

pub const W: i32 = 384;
pub const H: i32 = 224;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba(pub [u8; 4]);

impl Rgba {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Rgba([r, g, b, 255])
    }
    pub fn alpha(self, a: f32) -> Self {
        let mut c = self.0;
        c[3] = (c[3] as f32 * a.clamp(0.0, 1.0)).round() as u8;
        Rgba(c)
    }
    /// `#rgb`, `#rrggbb` or `#rrggbbaa`.
    pub fn hex(s: &str) -> Self {
        let h = s.trim_start_matches('#');
        let v = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0);
        match h.len() {
            3 => {
                let d = |i: usize| u8::from_str_radix(&h[i..i + 1], 16).unwrap_or(0) * 17;
                Rgba([d(0), d(1), d(2), 255])
            }
            8 => Rgba([v(0), v(2), v(4), v(6)]),
            _ => Rgba([v(0), v(2), v(4), 255]),
        }
    }
}

/// Short for [`Rgba::hex`].
pub fn c(s: &str) -> Rgba {
    Rgba::hex(s)
}

/// A small RGBA picture (sprites).
#[derive(Clone, Debug)]
pub struct Pic {
    pub w: i32,
    pub h: i32,
    pub px: Vec<Rgba>,
}

impl Pic {
    /// From ASCII rows and a palette (characters not in it are clear), as the JS `sprite()`.
    pub fn from_rows(rows: &[&str], pal: &[(char, &str)]) -> Pic {
        let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0) as i32;
        let h = rows.len() as i32;
        let mut px = vec![Rgba([0, 0, 0, 0]); (w * h) as usize];
        for (y, r) in rows.iter().enumerate() {
            for (x, ch) in r.chars().enumerate() {
                if let Some((_, col)) = pal.iter().find(|(k, _)| *k == ch) {
                    px[y * w as usize + x] = Rgba::hex(col);
                }
            }
        }
        Pic { w, h, px }
    }
}

pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u8>,
    /// Translation for the drawing calls (the camera), in pixels.
    pub ox: f32,
    pub oy: f32,
}

impl Default for Canvas {
    fn default() -> Self {
        Canvas::new(W, H)
    }
}

impl Canvas {
    /// A clear (transparent) canvas `w` x `h`.
    pub fn new(w: i32, h: i32) -> Self {
        Canvas { w, h, px: vec![0; (w * h * 4) as usize], ox: 0.0, oy: 0.0 }
    }

    #[inline]
    pub fn blend(&mut self, x: i32, y: i32, col: Rgba) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || col.0[3] == 0 {
            return;
        }
        let i = ((y * self.w + x) * 4) as usize;
        let a = col.0[3] as f32 / 255.0;
        let da = self.px[i + 3] as f32 / 255.0;
        let oa = a + da * (1.0 - a);
        if oa <= 0.0 {
            return;
        }
        for k in 0..3 {
            let d = self.px[i + k] as f32;
            self.px[i + k] = ((col.0[k] as f32 * a + d * da * (1.0 - a)) / oa).round() as u8;
        }
        self.px[i + 3] = (oa * 255.0).round() as u8;
    }

    /// `fillRect` (in camera space, like the JS after its translate), rounded as canvas does.
    pub fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, col: Rgba) {
        let (x0, y0) = ((x - self.ox).round() as i32, (y - self.oy).round() as i32);
        let (x1, y1) = ((x + w - self.ox).round() as i32, (y + h - self.oy).round() as i32);
        let (x0, x1) = (x0.min(x1).max(0), x0.max(x1).min(self.w));
        let (y0, y1) = (y0.min(y1).max(0), y0.max(y1).min(self.h));
        for yy in y0..y1 {
            for xx in x0..x1 {
                self.blend(xx, yy, col);
            }
        }
    }

    /// Fill the whole canvas, ignoring the camera.
    pub fn clear(&mut self, col: Rgba) {
        for i in 0..(self.w * self.h) as usize {
            self.px[i * 4..i * 4 + 4].copy_from_slice(&[col.0[0], col.0[1], col.0[2], 255]);
        }
    }

    /// A filled ellipse centred at (x, y), radii rx, ry, rotated by `rot` radians.
    pub fn ellipse(&mut self, x: f32, y: f32, rx: f32, ry: f32, rot: f32, col: Rgba) {
        let (cx, cy) = (x - self.ox, y - self.oy);
        let r = rx.max(ry).abs().ceil() as i32 + 1;
        let (s, co) = rot.sin_cos();
        for yy in (cy.floor() as i32 - r)..=(cy.ceil() as i32 + r) {
            for xx in (cx.floor() as i32 - r)..=(cx.ceil() as i32 + r) {
                let (dx, dy) = (xx as f32 + 0.5 - cx, yy as f32 + 0.5 - cy);
                let (u, v) = (dx * co + dy * s, -dx * s + dy * co);
                if (u / rx.max(0.01)).powi(2) + (v / ry.max(0.01)).powi(2) <= 1.0 {
                    self.blend(xx, yy, col);
                }
            }
        }
    }

    pub fn circle(&mut self, x: f32, y: f32, r: f32, col: Rgba) {
        self.ellipse(x, y, r, r, 0.0, col);
    }

    /// Draw a sprite with its top-left at (x, y), mirrored when `flip`, at `alpha`.
    pub fn pic(&mut self, p: &Pic, x: f32, y: f32, flip: bool, alpha: f32) {
        let (x0, y0) = ((x - self.ox).round() as i32, (y - self.oy).round() as i32);
        for py in 0..p.h {
            for px in 0..p.w {
                let sx = if flip { p.w - 1 - px } else { px };
                let col = p.px[(py * p.w + sx) as usize];
                if col.0[3] > 0 {
                    self.blend(x0 + px, y0 + py, col.alpha(alpha));
                }
            }
        }
    }

    /// 8 px text with its top-left at (x, y) (the JS drew at the baseline: pass y - 8).
    pub fn text(&mut self, s: &str, x: f32, y: f32, col: Rgba) {
        let (mut x0, y0) = ((x - self.ox).round() as i32, (y - self.oy).round() as i32);
        for ch in s.chars() {
            let i = ch as u32;
            if (32..127).contains(&i) {
                let g = &GLYPHS[(i - 32) as usize];
                for (row, bits) in g.iter().enumerate() {
                    for b in 0..8 {
                        if bits & (0x80 >> b) != 0 {
                            self.blend(x0 + b, y0 + row as i32, col);
                        }
                    }
                }
            }
            x0 += 8;
        }
    }

    pub fn text_width(s: &str) -> f32 {
        s.chars().count() as f32 * 8.0
    }

    /// Text centred on x.
    pub fn text_mid(&mut self, s: &str, x: f32, y: f32, col: Rgba) {
        self.text(s, x - Self::text_width(s) / 2.0, y, col);
    }

    /// A stroked rectangle outline, one pixel wide.
    pub fn stroke_rect(&mut self, x: f32, y: f32, w: f32, h: f32, col: Rgba) {
        self.fill_rect(x, y, w, 1.0, col);
        self.fill_rect(x, y + h - 1.0, w, 1.0, col);
        self.fill_rect(x, y, 1.0, h, col);
        self.fill_rect(x + w - 1.0, y, 1.0, h, col);
    }
}

/// The dark layer as an RGBA picture `w` x `h` (colour 4,3,14 at alpha `a`), with soft round holes
/// of light (x, y, radius, strength 0..1, in the picture's pixels), as the JS cut radial gradients
/// out of its dark layer (each light takes away its share).
pub fn darkness_mask(out: &mut Vec<u8>, w: i32, h: i32, a: f32, lights: &[(f32, f32, f32, f32)]) {
    let mut keep = vec![1.0f32; (w * h) as usize];
    for &(cx, cy, r, s) in lights {
        let r = r.max(1.0);
        for yy in ((cy - r).floor() as i32).max(0)..((cy + r).ceil() as i32).min(h) {
            for xx in ((cx - r).floor() as i32).max(0)..((cx + r).ceil() as i32).min(w) {
                let (dx, dy) = (xx as f32 + 0.5 - cx, yy as f32 + 0.5 - cy);
                let d = (dx * dx + dy * dy).sqrt() / r;
                if d < 1.0 {
                    let k = if d < 0.15 { 1.0 } else if d < 0.6 { 1.0 - 0.25 * (d - 0.15) / 0.45 } else { 0.75 * (1.0 - (d - 0.6) / 0.4) };
                    keep[(yy * w + xx) as usize] *= 1.0 - k * s;
                }
            }
        }
    }
    out.resize((w * h * 4) as usize, 0);
    for (i, k) in keep.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&[4, 3, 14, ((a * k).clamp(0.0, 1.0) * 255.0) as u8]);
    }
}
