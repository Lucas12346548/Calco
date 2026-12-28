//! Notes de version à l'écran : la fenêtre qui suit une mise à jour, et l'historique dans les paramètres.
//! Tout est créé à l'ouverture et rendu à la fermeture.
use super::*;
use crate::notes::{Kind, Release};

const TITLE: f32 = 14.0;
const TEXT: f32 = 13.0;
const LINE: f32 = 18.0;
/// Retrait des textes, à droite des icônes.
const INDENT: f32 = 30.0;

enum Row {
    /// Vrai : la version installée.
    Version(&'static str, bool),
    Kind(Kind),
    Title(String),
    Text(String),
}

/// Des notes déjà coupées en lignes, avec leur place.
pub(super) struct Sheet {
    rows: Vec<(f32, Row)>,
    pub h: f32,
}

impl Sheet {
    /// `heads` : écrire le numéro au dessus de chaque version.
    pub fn new(all: &[Release], room: f32, heads: bool) -> Self {
        let fonts = Fonts::load();
        let (mut rows, mut y) = (Vec::new(), 0.0);
        for (n, r) in all.iter().enumerate() {
            if heads {
                y += if n > 0 { 26.0 } else { 4.0 };
                rows.push((y + 15.0, Row::Version(r.version, r.version == crate::version::CURRENT)));
                y += 32.0;
            }
            let mut last = None;
            for i in &r.items {
                if last != Some(i.kind) {
                    y += if last.is_some() { 12.0 } else { 0.0 };
                    rows.push((y + 15.0, Row::Kind(i.kind)));
                    y += 28.0;
                    last = Some(i.kind);
                }
                // L'explication suit un « : » dans le fichier. Ici, elle commence une ligne.
                let mut chars = i.text.chars();
                let text: String = chars.next().into_iter().flat_map(char::to_uppercase).chain(chars).collect();
                for (text, size, w) in [(i.title, TITLE, Medium), (&text, TEXT, Regular)] {
                    for l in fonts.wrap(text, size, w, room - INDENT).into_iter().filter(|l| !l.is_empty()) {
                        rows.push((y + 13.0, if w == Medium { Row::Title(l) } else { Row::Text(l) }));
                        y += LINE;
                    }
                }
                y += 8.0;
            }
        }
        Self { rows, h: y }
    }

    pub fn draw(&self, c: &mut Canvas, p: &Palette, x: f32, y: f32, room: f32) {
        for (dy, row) in &self.rows {
            let y = y + dy;
            if !c.touches([x, y - 18.0, room, 28.0]) {
                continue;
            }
            match row {
                Row::Version(v, now) => {
                    let t = tr::NOTES_VERSION.with(&[("version", v)]);
                    c.text(&t, x, y, 16.0, Medium, p.text, 1.0);
                    if *now {
                        let (tx, tw) = (x + c.measure(&t, 16.0, Medium) + 9.0, c.measure(tr::NOTES_INSTALLED.t(), 11.5, Medium) + 16.0);
                        c.rrect(tx, y - 14.5, tw, 19.0, 9.5, p.accent, 1.0);
                        c.text(tr::NOTES_INSTALLED.t(), tx + 8.0, y - 1.0, 11.5, Medium, p.accent_ink, 1.0);
                    }
                }
                Row::Kind(k) => {
                    draw_kind(c, p, *k, x + 10.0, y - 4.8);
                    c.text(k.name(), x + INDENT, y, 13.0, Medium, p.op_ink, 1.0);
                }
                Row::Title(t) => c.text(t, x + INDENT, y, TITLE, Medium, p.text, 1.0),
                Row::Text(t) => c.text(t, x + INDENT, y, TEXT, Regular, p.dim, 1.0),
            }
        }
    }
}

/// Petite icône de catégorie, tracée à la main.
fn draw_kind(c: &mut Canvas, p: &Palette, k: Kind, cx: f32, cy: f32) {
    let tile = mix(p.panel, p.key_op, 0.9);
    c.rrect(cx - 10.0, cy - 10.0, 20.0, 20.0, 6.0, tile, 1.0);
    let ink = p.op_ink;
    let at = |x: f32, y: f32| (cx + x, cy + y);
    match k {
        // Étincelle
        Kind::New => {
            for (x, y, w) in [(0.0, 5.2, 1.3), (5.2, 0.0, 1.3), (0.0, 2.6, 2.4), (2.6, 0.0, 2.4)] {
                c.line(at(-x, -y), at(x, y), w, ink, 1.0);
            }
        }
        // Clé
        Kind::Better => {
            c.ring(cx + 2.1, cy - 2.1, 2.7, 1.8, ink, 1.0);
            c.line(at(2.6, -2.6), at(6.0, -6.0), 2.3, tile, 1.0);
            c.line(at(0.0, 0.0), at(-4.0, 4.0), 2.3, ink, 1.0);
        }
        // Insecte
        Kind::Fixed => {
            c.rrect(cx - 2.6, cy - 3.0, 5.2, 7.6, 2.6, ink, 1.0);
            for s in [-1.0, 1.0] {
                c.line(at(s * 1.0, -3.0), at(s * 2.6, -5.6), 1.1, ink, 1.0);
                for (a, b) in [(-1.0, -2.6), (1.2, 1.2), (3.0, 4.6)] {
                    c.line(at(s * 2.4, a), at(s * 5.4, b), 1.1, ink, 1.0);
                }
            }
        }
        // Éclair
        Kind::Faster => {
            c.polyline(&[at(1.6, -5.6), at(-3.2, 0.9), at(2.9, -0.9), at(-1.6, 5.6)], 1.8, ink, 1.0);
        }
        // Palette
        Kind::Looks => {
            c.ring(cx, cy, 5.1, 1.4, ink, 1.0);
            for (x, y) in [(-2.0, -1.0), (1.2, -2.2), (2.2, 1.0)] {
                c.rrect(cx + x - 1.05, cy + y - 1.05, 2.1, 2.1, 1.05, ink, 1.0);
            }
        }
    }
}

const X: f32 = 18.0;
const CARD_W: f32 = W - 2.0 * X;
const IN: f32 = 18.0;
const TOP: f32 = 70.0;
const FOOT: f32 = 68.0;
/// Attente avant l'arrivée : le clavier finit d'abord de s'installer.
const DELAY: f32 = 0.3;

/// La fenêtre « Quoi de neuf », posée au dessus de Calco.
pub(super) struct Modal {
    sheet: Sheet,
    version: &'static str,
    pub open: bool,
    /// Attente restante, puis ouverture de 0 à 1.
    delay: f32,
    t: f32,
    scroll: f32,
    scroll_to: f32,
    ok: f32,
    cross: f32,
}

impl Modal {
    pub fn new(news: &[Release]) -> Self {
        let sheet = Sheet::new(news, CARD_W - 2.0 * IN, news.len() > 1);
        let version = news.first().map_or("", |r| r.version);
        Self { sheet, version, open: true, delay: DELAY, t: 0.0, scroll: 0.0, scroll_to: 0.0, ok: 0.0, cross: 0.0 }
    }
    /// Au centre, à la taille du texte, sans jamais dépasser Calco.
    fn card(&self) -> [f32; 4] {
        let h = (TOP + self.sheet.h + FOOT).clamp(200.0, H - 100.0);
        [X, (H - h) / 2.0, CARD_W, h]
    }
    fn view(&self) -> f32 {
        self.card()[3] - TOP - FOOT
    }
    fn max_scroll(&self) -> f32 {
        (self.sheet.h - self.view()).max(0.0)
    }
    fn button(&self) -> [f32; 4] {
        let [x, y, w, h] = self.card();
        [x + IN, y + h - 56.0, w - 2.0 * IN, 40.0]
    }
    fn close_box(&self) -> [f32; 4] {
        let [x, y, w, _] = self.card();
        [x + w - 42.0, y + 12.0, 30.0, 30.0]
    }
    pub fn covers(&self, x: f32, y: f32) -> bool {
        inside(self.card(), x, y)
    }
    pub fn hit(&self, x: f32, y: f32) -> Option<Act> {
        if inside(self.button(), x, y) {
            return Some(Act::Understood);
        }
        inside(self.close_box(), x, y).then_some(Act::Dismiss)
    }
    pub fn scroll_by(&mut self, d: f32) -> bool {
        let to = (self.scroll_to + d).clamp(0.0, self.max_scroll());
        std::mem::replace(&mut self.scroll_to, to) != to
    }

    /// Vrai quand la fenêtre a fini de se fermer.
    pub fn gone(&self) -> bool {
        !self.open && self.t == 0.0
    }

    /// Note les zones qui bougent. Renvoie faux quand tout est arrêté.
    pub fn tick(&mut self, hover: Option<Act>, dt: f32, marks: &mut Vec<[f32; 4]>) -> bool {
        if self.delay > 0.0 {
            self.delay -= dt;
            return true;
        }
        let was = self.t;
        self.t = (self.t + if self.open { dt / 0.24 } else { -dt / 0.15 }).clamp(0.0, 1.0);
        if self.t != was {
            marks.push(FULL);
        }
        let [x, y, w, _] = self.card();
        if chase(&mut self.scroll, self.scroll_to, 20.0, dt) {
            marks.push([x, y + TOP - 2.0, w, self.view() + 4.0]);
        }
        let (button, cross) = (self.button(), self.close_box());
        for (v, a, r) in [(&mut self.ok, Act::Understood, button), (&mut self.cross, Act::Dismiss, cross)] {
            if chase(v, (self.open && hover == Some(a)) as u8 as f32, 22.0, dt) {
                marks.push(grow(r, 2.0));
            }
        }
        !marks.is_empty()
    }

    pub fn draw(&self, c: &mut Canvas, p: &Palette) {
        if self.t <= 0.0 {
            return;
        }
        let a = ease(self.t);
        // Le fond s'assombrit, un peu moins sur un thème clair.
        c.opacity = a;
        c.rrect(0.0, 0.0, W, H, 0.0, mix(p.shadow, 0, 0.7), 0.5);
        let [x, y, w, h] = self.card();
        let y = y + (1.0 - a) * 18.0;
        for (i, m) in [9.0, 6.0, 3.0, 1.0].into_iter().enumerate() {
            c.rrect(x - m, y - m + 4.0, w + 2.0 * m, h + 2.0 * m, 20.0 + m, 0, 0.05 + i as f32 * 0.02);
        }
        c.rrect(x - 0.8, y - 0.8, w + 1.6, h + 1.6, 20.8, p.border, 1.0);
        c.rrect(x, y, w, h, 20.0, p.panel, 1.0);

        // En-tête : touche égal de Calco, titre et version.
        c.rrect(x + IN, y + 18.0, 36.0, 36.0, 10.0, p.accent, 1.0);
        for dy in [31.5, 40.5] {
            c.line((x + IN + 11.0, y + dy), (x + IN + 25.0, y + dy), 3.2, p.accent_ink, 1.0);
        }
        c.text(tr::NOTES_TITLE.t(), x + IN + 47.0, y + 34.0, 17.0, Medium, p.text, 1.0);
        c.text(&format!("Calco {}", self.version), x + IN + 47.0, y + 51.0, 12.5, Regular, p.dim, 1.0);
        let [bx, by, bw, bh] = self.close_box();
        let by = by + (1.0 - a) * 18.0;
        c.rrect(bx, by, bw, bh, 9.0, p.text, self.cross * 0.12);
        let (cx, cy) = (bx + bw / 2.0, by + bh / 2.0);
        c.line((cx - 4.5, cy - 4.5), (cx + 4.5, cy + 4.5), 1.7, mix(p.dim, p.text, self.cross), 1.0);
        c.line((cx - 4.5, cy + 4.5), (cx + 4.5, cy - 4.5), 1.7, mix(p.dim, p.text, self.cross), 1.0);

        let view = self.view();
        c.clip(x, y + TOP, w, view);
        self.sheet.draw(c, p, x + IN, y + TOP - self.scroll, w - 2.0 * IN);
        c.unclip();
        if self.max_scroll() > 0.0 {
            // Traits fins : le texte continue au dessus ou en dessous.
            for (ly, on) in [(y + TOP - 1.0, self.scroll / 12.0), (y + TOP + view, (self.max_scroll() - self.scroll) / 12.0)] {
                c.rrect(x, ly, w, 1.0, 0.0, p.dim, 0.3 * on.clamp(0.0, 1.0));
            }
            let bar = view * view / self.sheet.h;
            c.rrect(x + w - 7.0, y + TOP + self.scroll / self.max_scroll() * (view - bar), 3.0, bar, 1.5, p.dim, 0.5);
        }

        let [bx, by, bw, bh] = self.button();
        let by = by + (1.0 - a) * 18.0;
        c.rrect(bx, by, bw, bh, 12.0, mix(p.accent, p.glow, self.ok * 0.16), 1.0);
        c.text_center(tr::NOTES_UNDERSTOOD.t(), bx + bw / 2.0, by + 25.0, 14.5, Medium, p.accent_ink, 1.0);
        c.opacity = 1.0;
    }
}
