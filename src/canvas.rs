//! Dessin logiciel antialiasé dans un tampon BGRA. Aucun appel système, donc aucune bibliothèque graphique chargée.
use ab_glyph::{Font, FontRef, Glyph, GlyphId, PxScale, ScaleFont, point};

#[derive(Clone, Copy, PartialEq)]
pub enum Weight {
    Regular,
    Medium,
    Bold,
    /// Lettres du logo.
    Word,
}

pub struct Fonts {
    faces: Vec<FontRef<'static>>,
}

impl Fonts {
    /// Une police par graisse, dans l'ordre de `Weight`.
    pub fn new(files: &[&'static [u8]]) -> Self {
        Self { faces: files.iter().map(|b| FontRef::try_from_slice(b).expect("police intégrée")).collect() }
    }
    pub fn load() -> Self {
        Self::new(&[include_bytes!("../assets/rubik-400.ttf"), include_bytes!("../assets/rubik-500.ttf")])
    }
    fn get(&self, w: Weight) -> &FontRef<'static> {
        &self.faces[w as usize]
    }

    /// Largeur du texte en unités logiques.
    pub fn measure(&self, t: &str, size: f32, w: Weight) -> f32 {
        let f = self.get(w);
        let sf = f.as_scaled(scale_for(f, size));
        t.chars().map(|c| special(c).map_or_else(|| sf.h_advance(f.glyph_id(c)), |e| e * size)).sum()
    }

    /// Coupe un texte en lignes, entre deux mots.
    pub fn wrap(&self, t: &str, size: f32, w: Weight, room: f32) -> Vec<String> {
        let mut out = vec![String::new()];
        for word in t.split_whitespace() {
            let line = out.last_mut().expect("jamais vide");
            let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if line.is_empty() || self.measure(&next, size, w) <= room {
                *line = next;
            } else {
                out.push(word.into());
            }
        }
        out
    }
}

/// Largeur en cadratins des caractères absents de la police.
fn special(c: char) -> Option<f32> {
    Some(match c {
        '\u{202f}' => 0.2,
        '\u{2009}' => 0.24,
        '√' => 0.7,
        'π' => 0.68,
        _ => return None,
    })
}

fn scale_for(f: &FontRef, size: f32) -> PxScale {
    PxScale::from(size * f.height_unscaled() / f.units_per_em().unwrap_or(1000.0))
}

pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let t = (t.clamp(0.0, 1.0) * 256.0) as i32;
    let ch = |s: u32| {
        let (x, y) = ((a >> s & 255) as i32, (b >> s & 255) as i32);
        ((x + ((y - x) * t >> 8)) as u32) << s
    };
    ch(16) | ch(8) | ch(0)
}

pub struct Canvas<'a> {
    pub buf: &'a mut [u32],
    pub w: i32,
    pub h: i32,
    /// Première ligne gardée dans le tampon, et nombre de lignes : un grand dessin se fait par bandes.
    band: (i32, i32),
    /// Pixels réels par unité logique.
    pub s: f32,
    /// Décalage ajouté à tout ce qui est dessiné, en unités logiques.
    pub at: (f32, f32),
    /// Zone de dessin permise en pixels réels : x0, y0, x1, y1.
    clip: [i32; 4],
    /// Zone à redessiner. Rien n'est écrit en dehors.
    region: [i32; 4],
    /// Opacité appliquée à tout ce qui est dessiné.
    pub opacity: f32,
    /// Espace ajouté entre les lettres, en cadratins.
    pub spacing: f32,
    pub fonts: &'a Fonts,
}

impl<'a> Canvas<'a> {
    pub fn new(buf: &'a mut [u32], w: i32, h: i32, s: f32, fonts: &'a Fonts) -> Self {
        Self::band(buf, w, h, (0, h), s, fonts)
    }
    /// Dessine seulement quelques lignes d'une image de `w` sur `h` : la première, et combien.
    pub fn band(buf: &'a mut [u32], w: i32, h: i32, band: (i32, i32), s: f32, fonts: &'a Fonts) -> Self {
        assert!(buf.len() >= (w * band.1) as usize);
        let all = [0, band.0, w, (band.0 + band.1).min(h)];
        Self { buf, w, h, band, s, at: (0.0, 0.0), clip: all, region: all, opacity: 1.0, spacing: 0.0, fonts }
    }

    pub fn clip(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let s = self.s;
        let (x, y) = (x + self.at.0, y + self.at.1);
        let r = self.region;
        self.clip = [
            ((x * s).round() as i32).max(r[0]),
            ((y * s).round() as i32).max(r[1]),
            (((x + w) * s).round() as i32).min(r[2]),
            (((y + h) * s).round() as i32).min(r[3]),
        ];
    }

    /// Resserre la limite en place, et la renvoie pour `restore`.
    pub fn clip_more(&mut self, x: f32, y: f32, w: f32, h: f32) -> [i32; 4] {
        let old = self.clip;
        self.clip(x, y, w, h);
        let n = self.clip;
        self.clip = [n[0].max(old[0]), n[1].max(old[1]), n[2].min(old[2]), n[3].min(old[3])];
        old
    }
    pub fn restore(&mut self, clip: [i32; 4]) {
        self.clip = clip;
    }

    /// Limite le dessin à une zone en unités logiques, arrondie au pixel vers l'extérieur.
    pub fn set_region(&mut self, r: [f32; 4]) {
        self.set_pixels(Self::pixels(r, self.s, self.w, self.h));
    }
    /// La même limite, déjà en pixels.
    pub fn set_pixels(&mut self, r: [i32; 4]) {
        let (top, end) = (self.band.0, self.band.0 + self.band.1);
        self.region = [r[0], r[1].clamp(top, end), r[2], r[3].clamp(top, end)];
        self.clip = self.region;
    }
    pub fn pixels(r: [f32; 4], s: f32, w: i32, h: i32) -> [i32; 4] {
        [
            ((r[0] * s).floor() as i32).clamp(0, w),
            ((r[1] * s).floor() as i32).clamp(0, h),
            (((r[0] + r[2]) * s).ceil() as i32).clamp(0, w),
            (((r[1] + r[3]) * s).ceil() as i32).clamp(0, h),
        ]
    }
    /// Vrai si ce rectangle touche la zone à redessiner.
    pub fn touches(&self, r: [f32; 4]) -> bool {
        let (s, z) = (self.s, self.region);
        let r = [r[0] + self.at.0, r[1] + self.at.1, r[2], r[3]];
        (r[0] + r[2]) * s >= z[0] as f32 && r[0] * s <= z[2] as f32 && (r[1] + r[3]) * s >= z[1] as f32 && r[1] * s <= z[3] as f32
    }
    pub fn unclip(&mut self) {
        self.clip = self.region;
    }

    #[inline]
    fn blend(&mut self, x: i32, y: i32, color: u32, a: f32) {
        let i = ((y - self.band.0) * self.w + x) as usize;
        let d = self.buf[i];
        let a = (a * self.opacity * 256.0) as u32;
        if a >= 255 {
            self.buf[i] = 0xff00_0000 | color;
            return;
        }
        let ch = |s: u32| ((color >> s & 255) * a + (d >> s & 255) * (256 - a) + 128 >> 8) << s;
        self.buf[i] = 0xff00_0000 | ch(16) | ch(8) | ch(0);
    }

    /// Applique une fonction de distance signée sur une boîte en pixels réels.
    fn sdf(&mut self, b: [f32; 4], color: u32, alpha: f32, dist: impl Fn(f32, f32) -> f32) {
        let x0 = (b[0].floor() as i32 - 1).max(self.clip[0]);
        let y0 = (b[1].floor() as i32 - 1).max(self.clip[1]);
        let x1 = (b[2].ceil() as i32 + 1).min(self.clip[2]);
        let y1 = (b[3].ceil() as i32 + 1).min(self.clip[3]);
        for y in y0..y1 {
            for x in x0..x1 {
                let c = 0.5 - dist(x as f32 + 0.5, y as f32 + 0.5);
                if c > 0.0 {
                    self.blend(x, y, color, c.min(1.0) * alpha);
                }
            }
        }
    }

    /// Forme libre : distance signée et couleur en unités logiques.
    pub fn shade(&mut self, b: [f32; 4], dist: impl Fn(f32, f32) -> f32, paint: impl Fn(f32, f32) -> (u32, f32)) {
        let s = self.s;
        let (ox, oy) = self.at;
        let b = [b[0] + ox, b[1] + oy, b[2], b[3]];
        let x0 = ((b[0] * s).floor() as i32 - 1).max(self.clip[0]);
        let y0 = ((b[1] * s).floor() as i32 - 1).max(self.clip[1]);
        let x1 = (((b[0] + b[2]) * s).ceil() as i32 + 1).min(self.clip[2]);
        let y1 = (((b[1] + b[3]) * s).ceil() as i32 + 1).min(self.clip[3]);
        for y in y0..y1 {
            for x in x0..x1 {
                let (px, py) = ((x as f32 + 0.5) / s - ox, (y as f32 + 0.5) / s - oy);
                let c = 0.5 - dist(px, py) * s;
                if c > 0.0 {
                    let (color, a) = paint(px, py);
                    self.blend(x, y, color, c.min(1.0) * a);
                }
            }
        }
    }

    pub fn rrect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, color: u32, alpha: f32) {
        if alpha <= 0.003 {
            return;
        }
        let s = self.s;
        let (x, y) = (x + self.at.0, y + self.at.1);
        let (hw, hh, r) = (w * s / 2.0, h * s / 2.0, r * s);
        let (cx, cy) = (x * s + hw, y * s + hh);
        self.sdf([cx - hw, cy - hh, cx + hw, cy + hh], color, alpha, |px, py| {
            let (dx, dy) = ((px - cx).abs() - hw + r, (py - cy).abs() - hh + r);
            if dx > 0.0 && dy > 0.0 { (dx * dx + dy * dy).sqrt() - r } else { dx.max(dy) - r }
        });
    }

    /// Onde ronde qui grandit dans une touche sans déborder de ses coins.
    #[allow(clippy::too_many_arguments)]
    pub fn ripple(&mut self, r: [f32; 4], corner: f32, at: (f32, f32), radius: f32, color: u32, alpha: f32) {
        let s = self.s;
        let (r, at) = ([r[0] + self.at.0, r[1] + self.at.1, r[2], r[3]], (at.0 + self.at.0, at.1 + self.at.1));
        let (hw, hh, k) = (r[2] * s / 2.0, r[3] * s / 2.0, corner * s);
        let (cx, cy, ox, oy, rad) = (r[0] * s + hw, r[1] * s + hh, at.0 * s, at.1 * s, radius * s);
        let bb = [(cx - hw).max(ox - rad), (cy - hh).max(oy - rad), (cx + hw).min(ox + rad), (cy + hh).min(oy + rad)];
        self.sdf(bb, color, alpha, |px, py| {
            let (dx, dy) = ((px - cx).abs() - hw + k, (py - cy).abs() - hh + k);
            let key = if dx > 0.0 && dy > 0.0 { (dx * dx + dy * dy).sqrt() - k } else { dx.max(dy) - k };
            key.max(((px - ox).powi(2) + (py - oy).powi(2)).sqrt() - rad)
        });
    }

    pub fn line(&mut self, a: (f32, f32), b: (f32, f32), width: f32, color: u32, alpha: f32) {
        let s = self.s;
        let (ox, oy) = self.at;
        let (ax, ay, bx, by, r) = ((a.0 + ox) * s, (a.1 + oy) * s, (b.0 + ox) * s, (b.1 + oy) * s, width * s / 2.0);
        let (vx, vy) = (bx - ax, by - ay);
        let l2 = (vx * vx + vy * vy).max(1e-6);
        let bb = [ax.min(bx) - r, ay.min(by) - r, ax.max(bx) + r, ay.max(by) + r];
        self.sdf(bb, color, alpha, |px, py| {
            let t = (((px - ax) * vx + (py - ay) * vy) / l2).clamp(0.0, 1.0);
            let (dx, dy) = (px - ax - vx * t, py - ay - vy * t);
            (dx * dx + dy * dy).sqrt() - r
        });
    }

    pub fn polyline(&mut self, p: &[(f32, f32)], width: f32, color: u32, alpha: f32) {
        for s in p.windows(2) {
            self.line(s[0], s[1], width, color, alpha);
        }
    }

    pub fn ring(&mut self, cx: f32, cy: f32, r: f32, width: f32, color: u32, alpha: f32) {
        let s = self.s;
        let (cx, cy, r, hw) = ((cx + self.at.0) * s, (cy + self.at.1) * s, r * s, width * s / 2.0);
        self.sdf([cx - r - hw, cy - r - hw, cx + r + hw, cy + r + hw], color, alpha, |px, py| {
            (((px - cx).powi(2) + (py - cy).powi(2)).sqrt() - r).abs() - hw
        });
    }

    /// Largeur du texte en unités logiques.
    pub fn measure(&self, t: &str, size: f32, w: Weight) -> f32 {
        self.fonts.measure(t, size, w) + self.spacing * size * t.chars().count().saturating_sub(1) as f32
    }

    /// Dessine à partir de la gauche, `y` étant la ligne de base.
    pub fn text(&mut self, t: &str, x: f32, y: f32, size: f32, w: Weight, color: u32, alpha: f32) {
        if alpha <= 0.003 {
            return;
        }
        let fonts = self.fonts;
        let f = fonts.get(w);
        let s = self.s;
        let (x, yl) = (x + self.at.0, y);
        let y = y + self.at.1;
        // Ligne entièrement hors de la zone : aucun contour à calculer.
        if (y + size * 0.4) * s < self.clip[1] as f32 || (y - size * 1.1) * s > self.clip[3] as f32 {
            return;
        }
        let scale = scale_for(f, size * s);
        let sf = f.as_scaled(scale);
        let mut pen = x * s;
        for c in t.chars() {
            if let Some(em) = special(c) {
                let (px, k) = (pen / s - self.at.0, size);
                let sw = if w == Weight::Regular { 0.078 } else { 0.095 } * k;
                let p = |u: f32, v: f32| (px + u * k, yl - v * k);
                match c {
                    '√' => self.polyline(&[p(0.06, 0.3), p(0.17, 0.36), p(0.31, 0.04), p(0.5, 0.74), p(0.7, 0.74)], sw, color, alpha),
                    'π' => {
                        self.line(p(0.08, 0.47), p(0.6, 0.47), sw, color, alpha);
                        self.line(p(0.22, 0.47), p(0.19, 0.04), sw, color, alpha);
                        self.polyline(&[p(0.45, 0.47), p(0.45, 0.12), p(0.49, 0.045), p(0.57, 0.04)], sw, color, alpha);
                    }
                    _ => {}
                }
                pen += em * size * s;
                continue;
            }
            let id: GlyphId = f.glyph_id(c);
            let adv = sf.h_advance(id);
            if pen + adv * 2.0 >= self.clip[0] as f32 && pen - adv <= self.clip[2] as f32 {
                let g = Glyph { id, scale, position: point(pen, y * s) };
                if let Some(o) = f.outline_glyph(g) {
                    let b = o.px_bounds();
                    let (ox, oy) = (b.min.x as i32, b.min.y as i32);
                    let clip = self.clip;
                    o.draw(|gx, gy, cov| {
                        let (px, py) = (ox + gx as i32, oy + gy as i32);
                        if cov > 0.0 && px >= clip[0] && py >= clip[1] && px < clip[2] && py < clip[3] {
                            self.blend(px, py, color, cov.min(1.0) * alpha);
                        }
                    });
                }
            }
            pen += adv + self.spacing * size * s;
        }
    }

    pub fn text_right(&mut self, t: &str, x: f32, y: f32, size: f32, w: Weight, color: u32, alpha: f32) {
        self.text(t, x - self.measure(t, size, w), y, size, w, color, alpha);
    }
    pub fn text_center(&mut self, t: &str, x: f32, y: f32, size: f32, w: Weight, color: u32, alpha: f32) {
        self.text(t, x - self.measure(t, size, w) / 2.0, y, size, w, color, alpha);
    }

    /// Fond : dégradé vertical tramé pour éviter les bandes.
    pub fn backdrop(&mut self, top: u32, bottom: u32) {
        let [x0, y0, x1, y1] = self.region;
        for y in y0..y1 {
            let t = y as f32 / self.h as f32;
            let row = &mut self.buf[((y - self.band.0) * self.w) as usize..][..self.w as usize];
            let ch = |s: u32| (top >> s & 255) as f32 + ((bottom >> s & 255) as f32 - (top >> s & 255) as f32) * t;
            let (r, g, b) = (ch(16), ch(8), ch(0));
            for (x, p) in row.iter_mut().enumerate().take(x1 as usize).skip(x0 as usize) {
                const BAYER: [f32; 16] = [0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.];
                let d = (BAYER[(y as usize & 3) * 4 + (x & 3)] + 0.5) / 16.0;
                *p = 0xff00_0000 | ((r + d) as u32) << 16 | ((g + d) as u32) << 8 | (b + d) as u32;
            }
        }
    }

    /// Découpe la fenêtre en rectangle arrondi (alpha prémultiplié) et pose un liseré.
    pub fn finish(&mut self, radius: f32, border: u32, alpha: f32) {
        let (w, h, r) = (self.w as f32, self.h as f32, radius * self.s);
        let bw = self.s.max(1.0);
        let [x0, y0, x1, y1] = self.region;
        for y in y0..y1 {
            let edge_row = (y as f32) < r || (y as f32) >= h - r;
            let mut x = x0;
            while x < x1 {
                if (x as f32) > r && (x as f32) < w - r && (y as f32) > bw + 1.0 && (y as f32) < h - bw - 2.0 || !edge_row && x as f32 > bw + 1.0 && (x as f32) < w - bw - 2.0 {
                    x = (w - if edge_row { r } else { bw + 2.0 }) as i32;
                    if (x as f32) < w - if edge_row { r } else { bw + 2.0 } {
                        x += 1;
                    }
                    if x >= x1 {
                        break;
                    }
                }
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let (dx, dy) = ((px - w / 2.0).abs() - w / 2.0 + r, (py - h / 2.0).abs() - h / 2.0 + r);
                let d = if dx > 0.0 && dy > 0.0 { (dx * dx + dy * dy).sqrt() - r } else { dx.max(dy) - r };
                let line = ((d + bw + 0.5).clamp(0.0, 1.0)) * alpha;
                if line > 0.0 {
                    self.blend(x, y, border, line);
                }
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov < 1.0 {
                    let i = ((y - self.band.0) * self.w + x) as usize;
                    let p = self.buf[i];
                    let m = |s: u32| ((p >> s & 255) as f32 * cov + 0.5) as u32;
                    self.buf[i] = ((255.0 * cov + 0.5) as u32) << 24 | m(16) << 16 | m(8) << 8 | m(0);
                }
                x += 1;
            }
        }
    }
}
