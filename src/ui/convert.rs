//! Le convertisseur. Il prend la place de l'écran et garde le clavier : le nombre se tape comme un calcul.
use super::*;
use crate::units::{self, HOURS, KINDS, MONEY, Rates};

/// Où en sont les taux de change.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Net {
    Idle,
    Loading,
    Offline,
    /// La version sans installation ne va jamais sur Internet.
    Never,
}

pub(super) struct Converter {
    pub open: bool,
    /// Ouverture, de 0 à 1.
    pub t: f32,
    pub kind: usize,
    pub unit: [usize; 2],
    pub rates: Option<Box<Rates>>,
    pub net: Net,
}

const CHIP: [f32; 4] = [PAD, 47.0, 124.0, 29.0];
fn swap(cw: f32) -> [f32; 4] {
    [cw - PAD - 36.0, 47.0, 36.0, 29.0]
}
/// Largeur du bouton d'unité.
const SIDE: f32 = 112.0;
const CARD_H: f32 = 54.0;
/// Cartes de choix, sur deux colonnes.
const PICK_H: f32 = 50.0;

/// `cw` est la largeur du clavier.
fn card(i: usize, cw: f32) -> [f32; 4] {
    [PAD, 81.0 + i as f32 * (CARD_H + 5.0), cw - 2.0 * PAD, CARD_H]
}
fn side(i: usize) -> [f32; 4] {
    let [x, y, _, h] = card(i, W);
    [x + 4.0, y + 4.0, SIDE - 8.0, h - 8.0]
}
/// Bord gauche du texte tapé.
pub(super) const VALUE: f32 = PAD + SIDE + 8.0;

impl Converter {
    pub fn new() -> Self {
        let mut c = Self { open: false, t: 0.0, kind: 1, unit: [0, 0], rates: None, net: Net::Idle };
        c.choose(1);
        c
    }
    pub fn choose(&mut self, kind: usize) {
        self.kind = kind;
        self.unit = [KINDS[kind].start.0, KINDS[kind].start.1];
    }
    /// Le choix tient dans un nombre du registre. Un nombre abîmé est ignoré.
    pub fn code(&self) -> u32 {
        (self.kind << 16 | self.unit[0] << 8 | self.unit[1]) as u32
    }
    pub fn set_code(&mut self, n: u32) {
        let [_, k, a, b] = n.to_be_bytes().map(usize::from);
        if KINDS.get(k).is_some_and(|n| a < if units::is_price(k) { 2 } else { n.units.len() } && b < n.units.len()) {
            (self.kind, self.unit) = (k, [a, b]);
        }
    }
    fn sign(&self, i: usize) -> &'static str {
        KINDS[self.kind].units[self.unit[i]].sign
    }
    /// Texte du bouton de gauche d'une carte : en grand, puis en petit.
    pub(super) fn label(&self, i: usize) -> (&'static str, String) {
        let u = &KINDS[self.kind].units[self.unit[i]];
        if !units::is_price(self.kind) {
            return (u.sign, u.name.into());
        }
        // Vrai : le prix sans la TVA, ou d'avant la remise.
        let first = (self.unit[0] == 0) == (i == 0);
        let rate = KINDS[self.kind].units[self.unit[1]].sign;
        match (self.kind == units::VAT, first, i) {
            (true, true, 0) => ("HT", "hors taxe".into()),
            (true, false, 0) => ("TTC", "taxe comprise".into()),
            (true, first, _) => (if first { "HT" } else { "TTC" }, format!("TVA {rate}")),
            (false, true, 0) => ("Avant", "prix normal".into()),
            (false, false, 0) => ("Après", "prix en solde".into()),
            (false, first, _) => (if first { "Avant" } else { "Après" }, format!("remise {}", rate.trim_start_matches('−'))),
        }
    }
    pub fn convert(&self, v: Val) -> Option<Val> {
        let v = units::convert(self.kind, self.unit[0], self.unit[1], v, self.rates.as_deref())?;
        // Les heures s'arrondissent à la seconde au moment d'être écrites.
        Some(if self.in_time(1) { v } else { units::nice(self.kind, v) })
    }
    /// Ce côté s'écrit en heures et minutes.
    pub fn in_time(&self, i: usize) -> bool {
        self.kind == HOURS && self.unit[i] == 0
    }
    /// Un résultat, prêt à être lu.
    pub fn show(&self, v: Val) -> String {
        let mut t = engine::show(v, self.in_time(1));
        // 119,9 se lit 119,90 : c'est un prix.
        if units::is_price(self.kind) && t.rfind(',').is_some_and(|i| i + 2 == t.len()) {
            t.push('0');
        }
        t
    }
    /// « 1 km = 0,621371192 mi », ou pourquoi il n'y a pas de taux.
    pub(super) fn hint(&self, typed: Option<Val>) -> String {
        if self.kind == MONEY {
            let state = match (&self.rates, self.net) {
                (_, Net::Loading) => return "Lecture des taux…".into(),
                (Some(r), _) => format!("Taux du {}", r.day),
                (None, Net::Offline) => "Pas de connexion".into(),
                (None, Net::Never) => "Il faut installer Calco".into(),
                (None, _) => "Taux absents".into(),
            };
            return state;
        }
        if units::is_price(self.kind) {
            let u = &KINDS[self.kind].units[self.unit[1]];
            let (Some(a), Some(b)) = (typed, typed.and_then(|v| self.convert(v))) else {
                return if self.kind == units::VAT { format!("{} : {}", u.name, u.sign) } else { "Tape le prix".into() };
            };
            let gap = Val::F((b.f() - a.f()).abs());
            return format!("{} {}", if self.kind == units::VAT { "TVA :" } else { "Remise :" }, self.show(units::nice(self.kind, gap)));
        }
        if self.kind == HOURS {
            // La même durée sous une autre forme, ou un exemple tant que rien n'est tapé.
            let Some(v) = typed else {
                return if self.in_time(0) { "Exemple : 2h45 + 1h30" } else { "Tape un nombre" }.into();
            };
            let Some(h) = units::convert(HOURS, self.unit[0], 0, v, None) else { return String::new() };
            let min = units::convert(HOURS, 0, 2, h, None).map(|m| units::nice(HOURS, m));
            return match min {
                Some(m) if self.in_time(1) => format!("{} h = {} min", engine::format(rounded(h)), engine::format(rounded(m))),
                _ => engine::format_time(h),
            };
        }
        let one = Val::D(1.into());
        self.convert(one).map_or(String::new(), |v| format!("1 {} = {} {}", self.sign(0), engine::format(v), self.sign(1)))
    }
}

/// Deux chiffres après la virgule suffisent pour une indication.
fn rounded(v: Val) -> Val {
    Val::F((v.f() * 100.0).round() / 100.0)
}

impl Ui {
    /// Accorde la saisie avec le convertisseur : en heures, la virgule devient « h ».
    pub(super) fn sync_hours(&mut self) {
        let on = self.conv.open && self.conv.in_time(0);
        if on != self.ed.hours {
            self.ed.hours = on;
            if self.ed.done {
                self.main = self.ed.text();
            } else {
                self.refresh();
            }
            self.mark_all();
        }
    }

    pub fn set_net(&mut self, n: Net) {
        self.conv.net = n;
        self.mark(self.display());
    }
    pub fn set_rates(&mut self, r: Rates) {
        self.conv.rates = Some(Box::new(r));
        self.set_net(Net::Idle);
    }

    /// Le nombre tapé, converti.
    pub(super) fn converted(&self) -> Result<Option<Val>, engine::Error> {
        let v = if self.ed.expr.is_empty() { Val::D(0.into()) } else { self.ed.eval()? };
        Ok(self.conv.convert(v))
    }

    pub(super) fn hit_convert(&self, x: f32, y: f32) -> Option<Act> {
        let cw = self.cw();
        for (r, a) in [(CHIP, Act::Kinds), (swap(cw), Act::Swap), (side(0), Act::Side(0)), (side(1), Act::Side(1)), (card(0, cw), Act::Caret), (card(1, cw), Act::Copy)] {
            if inside(r, x, y) {
                return Some(a);
            }
        }
        None
    }

    /// Nombre de cartes du choix ouvert.
    pub(super) fn picks(&self) -> usize {
        if self.kind == Panel::Kinds { KINDS.len() } else { KINDS[self.conv.kind].units.len() }
    }
    pub(super) fn picks_h(&self) -> f32 {
        self.picks().div_ceil(2) as f32 * (PICK_H + 8.0) + 3.0
    }
    pub(super) fn pick(i: usize) -> [f32; 4] {
        let w = (W - 2.0 * PAD - 8.0) / 2.0;
        [PAD + (i % 2) as f32 * (w + 8.0), (i / 2) as f32 * (PICK_H + 8.0) + 3.0, w, PICK_H]
    }
    pub(super) fn hit_pick(&self, x: f32, ly: f32) -> Option<Act> {
        let i = (0..self.picks()).find(|&i| inside(Self::pick(i), x, ly))?;
        Some(if self.kind == Panel::Kinds { Act::Kind(units::ORDER[i]) } else { Act::Unit(i) })
    }

    /// Carte de cette action dans le choix ouvert.
    pub(super) fn pick_of(a: Act) -> [f32; 4] {
        Self::pick(match a {
            Act::Kind(k) => units::ORDER.iter().position(|o| *o == k).unwrap_or(0),
            Act::Unit(i) => i,
            _ => 0,
        })
    }

    pub(super) fn draw_picks(&self, c: &mut Canvas, p: &Palette, dy: f32) {
        // Chaque remise montre déjà son prix.
        let price = self.ed.eval().ok().filter(|_| self.conv.kind == units::SALE && !self.ed.expr.is_empty());
        for i in 0..self.picks() {
            let [x, y, w, h] = self.placed(Self::pick(i));
            let (a, d) = self.arrive((i / 2).min(5));
            let y = y + dy + d;
            if !c.touches(grow([x, y, w, h], 3.0)) {
                continue;
            }
            c.opacity = a;
            let (act, title, hint, on) = match self.kind {
                Panel::Units(s) => {
                    let u = &KINDS[self.conv.kind].units[i];
                    (Act::Unit(i), u.sign, u.name, self.conv.unit[s] == i)
                }
                _ => {
                    let k = units::ORDER[i];
                    (Act::Kind(k), KINDS[k].name, KINDS[k].hint, self.conv.kind == k)
                }
            };
            if on {
                c.rrect(x - 2.0, y - 2.0, w + 4.0, h + 4.0, 15.0, p.accent, 1.0);
            }
            let over = if self.hover == Some(act) { 0.1 } else { 0.0 };
            c.rrect(x, y, w, h, 13.0, mix(mix(p.panel, p.key, 0.85), p.glow, over), 1.0);
            c.text(title, x + 13.0, y + 22.0, 15.0, Medium, p.text, 1.0);
            let made = price.filter(|_| matches!(self.kind, Panel::Units(_))).and_then(|v| units::convert(units::SALE, self.conv.unit[0], i, v, None));
            match made.map(|v| self.conv.show(units::nice(units::SALE, v))) {
                Some(t) => {
                    let t = format!("donne {t}");
                    let size = 11.5 * ((w - 20.0) / c.measure(&t, 11.5, Regular)).min(1.0);
                    c.text(&t, x + 13.0, y + 39.0, size, Regular, p.op_ink, 1.0);
                }
                None => c.text(hint, x + 13.0, y + 39.0, 11.5, Regular, p.dim, 1.0),
            }
        }
        c.opacity = 1.0;
    }

    pub(super) fn draw_convert(&self, c: &mut Canvas, p: &Palette) {
        let a = ease(self.conv.t);
        let dy = (1.0 - a) * 4.0;
        c.opacity = a;
        let glow = |act: Act| if self.hover == Some(act) { 0.1 } else { 0.0 };
        let down = |c: &mut Canvas, x: f32, y: f32| c.polyline(&[(x - 4.0, y - 2.0), (x, y + 2.0), (x + 4.0, y - 2.0)], 1.7, p.dim, 1.0);

        let [x, y, w, h] = CHIP;
        let y = y + dy;
        c.rrect(x, y, w, h, 10.0, mix(p.key_op, p.glow, glow(Act::Kinds)), 1.0);
        c.text(KINDS[self.conv.kind].name, x + 12.0, y + 19.5, 14.0, Medium, p.op_ink, 1.0);
        down(c, x + w - 15.0, y + h / 2.0);

        let cw = self.cw();
        let [sx, sy, sw, sh] = swap(cw);
        let sy = sy + dy;
        c.rrect(sx, sy, sw, sh, 10.0, mix(p.key_op, p.glow, glow(Act::Swap)), 1.0);
        draw_glyph(c, Act::Convert, sx + sw / 2.0, sy + sh / 2.0, 1.0, p.op_ink);
        if self.copied > 0.0 {
            c.text_right("Copié", sx - 9.0, y + 19.0, 13.0, Medium, p.op_ink, 1.0);
        } else {
            let typed = if self.ed.expr.is_empty() { None } else { self.ed.eval().ok() };
            let t = self.conv.hint(typed);
            let room = sx - 9.0 - (x + w) - 8.0;
            let size = 11.5 * (room / c.measure(&t, 11.5, Regular).max(1.0)).min(1.0);
            c.text_right(&t, sx - 9.0, y + 18.5, size, Regular, p.dim, 1.0);
        }

        for i in 0..2 {
            let [x, y, w, h] = card(i, cw);
            c.rrect(x, y + dy, w, h, 14.0, mix(p.bg_top, p.key, 0.6), 1.0);
            let [x, y, w, h] = side(i);
            let y = y + dy;
            c.rrect(x, y, w, h, 11.0, mix(mix(p.key, p.key_op, 0.55), p.glow, glow(Act::Side(i))), 1.0);
            let (sign, name) = self.conv.label(i);
            c.text(sign, x + 10.0, y + 20.0, 16.0, Medium, p.text, 1.0);
            let size = 11.0 * ((w - 18.0) / c.measure(&name, 11.0, Regular)).min(1.0);
            c.text(&name, x + 10.0, y + 36.0, size, Regular, p.dim, 1.0);
            // Le prix de départ n'a que deux sens : un clic l'inverse, sans liste.
            if i == 1 || !units::is_price(self.conv.kind) {
                down(c, x + w - 14.0, y + 15.0);
            }
        }

        // Le nombre tapé, avec son curseur.
        let [_, y, _, h] = card(0, cw);
        let color = if self.ed.expr.is_empty() { mix(p.text, p.dim, 0.35) } else { p.text };
        let mut x = 0.0;
        if self.shake < 1.0 {
            x = (self.shake * 22.0).sin() * 9.0 * (1.0 - self.shake);
        }
        self.draw_line(c, p, None, x, y + dy + h / 2.0, color, mix(p.bg_top, p.key, 0.6));

        let [_, y, _, h] = card(1, cw);
        let (x0, x1, ..) = self.zone();
        let (t, big, w, ink) = match self.converted() {
            Ok(Some(v)) => (self.conv.show(v), 27.0, Regular, p.accent),
            Ok(None) => ("…".into(), 27.0, Regular, p.dim),
            Err(e) => (e.message().to_string(), 14.0, Medium, p.danger),
        };
        let size = big * ((x1 - x0) / c.measure(&t, big, w)).min(1.0);
        c.text_right(&t, x1, y + dy + h / 2.0 + size * 0.35, size, w, ink, 1.0);
        c.opacity = 1.0;
    }
}
