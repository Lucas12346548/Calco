//! Interface : disposition, états, animations et rendu. Indépendant de Windows.
use crate::canvas::{Canvas, Weight, mix};
use crate::engine::{self, Editor, Val};
use crate::theme::{NAMES, Palette, THEMES};
use std::cell::Cell;
use Weight::{Medium, Regular};

pub const W: f32 = 340.0;
pub const H: f32 = 580.0;
const RADIUS: f32 = 14.0;
const PAD: f32 = 14.0;
const PANEL_Y: f32 = 198.0;
const LIST_Y: f32 = PANEL_Y + 48.0;
const ITEM_H: f32 = 62.0;
const HISTORY_MAX: usize = 50;
const BIG: f32 = 56.0;
const SMALL: f32 = 19.0;

/// Durée de l'apparition des touches à l'ouverture, en secondes.
const INTRO: f32 = 0.55;
const WAVE: f32 = 0.55;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Ch(char),
    Paren,
    Sign,
    Back,
    Clear,
    Equals,
    History,
    Themes,
    Theme(usize),
    Pin,
    Minimize,
    Close,
    ForgetAll,
    Copy,
    Update,
    Item(usize),
}

/// Ce que la fenêtre doit faire après une action.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Effect {
    None,
    Copy,
    Update,
    /// Garder ce thème pour la prochaine fois.
    Theme(usize),
    Pin(bool),
    Minimize,
    Close,
}

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Digit,
    Op,
    Equals,
    Clear,
    Func,
    Icon,
}

/// Où en est la mise à jour.
#[derive(Clone, PartialEq, Default)]
pub enum Update {
    #[default]
    None,
    /// Version prête à installer, par exemple « 1.2.0 ».
    Ready(String),
    Working,
    Failed,
}

struct Key {
    act: Act,
    r: [f32; 4],
    style: Style,
    hover: f32,
    press: f32,
    /// Onde lancée par le dernier appui, de 0 à 1.
    ripple: f32,
    at: (f32, f32),
}

#[derive(Clone, Copy, PartialEq)]
enum Panel {
    History,
    Themes,
}

pub struct Ui {
    pub ed: Editor,
    keys: Vec<Key>,
    history: Vec<(String, Val)>,
    main: String,
    top: String,
    note: String,
    error: bool,
    copied: f32,
    /// Progression de l'animation « = », de 0 à 1.
    settle: f32,
    /// Texte principal précédent, pour faire glisser le nouveau caractère.
    before: String,
    slide: f32,
    /// Taille du texte affichée, et taille voulue calculée au dernier dessin.
    size: f32,
    fit: Cell<f32>,
    /// Calcul effacé, qui s'envole.
    ghost: String,
    ghost_t: f32,
    note_t: f32,
    shake: f32,
    /// Onde lumineuse sur le clavier après « = », en secondes.
    wave: f32,
    intro: f32,
    theme: usize,
    from: Palette,
    pal_t: f32,
    panel: f32,
    panel_open: bool,
    kind: Panel,
    /// Temps depuis l'ouverture du panneau, pour l'arrivée des lignes une par une.
    panel_t: f32,
    chosen: [f32; 8],
    card_hover: [f32; 8],
    scroll: f32,
    scroll_to: f32,
    item_hover: Option<usize>,
    hover: Option<Act>,
    down: Option<Act>,
    pinned: bool,
    update: Update,
    /// Apparition du bouton de mise à jour.
    pill: f32,
    pill_hover: f32,
    pub motion: bool,
}

fn inside(r: [f32; 4], x: f32, y: f32) -> bool {
    x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]
}

fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Fait avancer un compte jusqu'à `end`. Renvoie vrai s'il a bougé.
fn run(v: &mut f32, end: f32, step: f32) -> bool {
    let moving = *v < end;
    if moving {
        *v = (*v + step).min(end);
    }
    moving
}

/// Rapproche `v` de `to`. Renvoie vrai tant que ça bouge.
fn chase(v: &mut f32, to: f32, rate: f32, dt: f32) -> bool {
    if (*v - to).abs() < 0.004 {
        let moved = *v != to;
        *v = to;
        return moved;
    }
    *v += (to - *v) * (1.0 - (-rate * dt).exp());
    true
}

impl Default for Ui {
    fn default() -> Self {
        Self::new()
    }
}

impl Ui {
    pub fn new() -> Self {
        let mut keys = Vec::with_capacity(32);
        let mut add = |act, r, style| keys.push(Key { act, r, style, hover: 0.0, press: 0.0, ripple: 1.0, at: (0.0, 0.0) });
        add(Act::History, [10.0, 8.0, 34.0, 30.0], Style::Icon);
        add(Act::Themes, [46.0, 8.0, 34.0, 30.0], Style::Icon);
        add(Act::Pin, [82.0, 8.0, 34.0, 30.0], Style::Icon);
        add(Act::Minimize, [W - 80.0, 8.0, 34.0, 30.0], Style::Icon);
        add(Act::Close, [W - 44.0, 8.0, 34.0, 30.0], Style::Icon);

        let fw = (W - 2.0 * PAD) / 5.0;
        let funcs = [Act::Ch('√'), Act::Ch('²'), Act::Ch('^'), Act::Ch('π'), Act::Back];
        for (i, a) in funcs.into_iter().enumerate() {
            add(a, [PAD + fw * i as f32, 206.0, fw, 38.0], Style::Func);
        }

        let gap = 8.0;
        let kw = (W - 2.0 * PAD - 3.0 * gap) / 4.0;
        let kh = 56.0;
        let grid = [
            [Act::Clear, Act::Paren, Act::Ch('%'), Act::Ch('÷')],
            [Act::Ch('7'), Act::Ch('8'), Act::Ch('9'), Act::Ch('×')],
            [Act::Ch('4'), Act::Ch('5'), Act::Ch('6'), Act::Ch('−')],
            [Act::Ch('1'), Act::Ch('2'), Act::Ch('3'), Act::Ch('+')],
            [Act::Sign, Act::Ch('0'), Act::Ch(','), Act::Equals],
        ];
        for (y, row) in grid.into_iter().enumerate() {
            for (x, a) in row.into_iter().enumerate() {
                let style = match a {
                    Act::Clear => Style::Clear,
                    Act::Equals => Style::Equals,
                    Act::Paren | Act::Ch('%' | '÷' | '×' | '−' | '+') => Style::Op,
                    _ => Style::Digit,
                };
                let (fx, fy) = (x as f32, y as f32);
                add(a, [PAD + fx * (kw + gap), 252.0 + fy * (kh + gap), kw, kh], style);
            }
        }
        Self {
            ed: Editor::default(),
            keys,
            history: Vec::new(),
            main: "0".into(),
            top: String::new(),
            note: String::new(),
            error: false,
            copied: 0.0,
            settle: 1.0,
            before: "0".into(),
            slide: 1.0,
            size: BIG,
            fit: Cell::new(BIG),
            ghost: String::new(),
            ghost_t: 1.0,
            note_t: 1.0,
            shake: 1.0,
            wave: WAVE,
            intro: 0.0,
            theme: 0,
            from: THEMES[0],
            pal_t: 1.0,
            panel: 0.0,
            panel_open: false,
            kind: Panel::History,
            panel_t: 9.0,
            chosen: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            card_hover: [0.0; 8],
            scroll: 0.0,
            scroll_to: 0.0,
            item_hover: None,
            hover: None,
            down: None,
            pinned: false,
            update: Update::None,
            pill: 0.0,
            pill_hover: 0.0,
            motion: true,
        }
    }

    fn list_h(&self) -> f32 {
        H - LIST_Y - 8.0
    }
    fn max_scroll(&self) -> f32 {
        (self.history.len() as f32 * ITEM_H - self.list_h()).max(0.0)
    }
    fn forget_rect() -> [f32; 4] {
        [W - PAD - 66.0, PANEL_Y + 8.0, 70.0, 32.0]
    }

    /// Applique un thème sans animation, au démarrage.
    pub fn set_theme(&mut self, i: usize) {
        self.theme = if i < THEMES.len() { i } else { 0 };
        self.from = THEMES[self.theme];
        self.pal_t = 1.0;
        self.chosen = [0.0; 8];
        self.chosen[self.theme] = 1.0;
    }
    fn palette(&self) -> Palette {
        self.from.blend(&THEMES[self.theme], ease(self.pal_t))
    }
    fn card(i: usize) -> [f32; 4] {
        let w = (W - 2.0 * PAD - 8.0) / 2.0;
        [PAD + (i % 2) as f32 * (w + 8.0), LIST_Y + 2.0 + (i / 2) as f32 * 80.0, w, 72.0]
    }

    pub fn set_update(&mut self, u: Update) {
        self.update = u;
    }
    fn pill_rect() -> [f32; 4] {
        [121.0, 9.0, 134.0, 28.0]
    }

    fn hit(&self, x: f32, y: f32) -> Option<Act> {
        if matches!(self.update, Update::Ready(_) | Update::Failed) && inside(Self::pill_rect(), x, y) {
            return Some(Act::Update);
        }
        if let Some(k) = self.keys.iter().find(|k| inside(k.r, x, y)) {
            if !(self.panel_open && y >= PANEL_Y) {
                return Some(k.act);
            }
        }
        if self.panel_open && y >= PANEL_Y {
            if self.kind == Panel::Themes {
                return (0..THEMES.len()).find(|&i| inside(Self::card(i), x, y)).map(Act::Theme);
            }
            if !self.history.is_empty() && inside(Self::forget_rect(), x, y) {
                return Some(Act::ForgetAll);
            }
            if y >= LIST_Y && y < H - 8.0 && x > 8.0 && x < W - 8.0 {
                let i = ((y - LIST_Y + self.scroll) / ITEM_H) as usize;
                if i < self.history.len() {
                    return Some(Act::Item(i));
                }
            }
            return None;
        }
        inside([PAD, 60.0, W - 2.0 * PAD, 130.0], x, y).then_some(Act::Copy)
    }

    /// Vrai si le point sert à déplacer la fenêtre.
    pub fn is_drag_zone(&self, x: f32, y: f32) -> bool {
        y < 60.0 && self.hit(x, y).is_none()
    }

    pub fn pointer_move(&mut self, x: f32, y: f32) -> bool {
        let h = self.hit(x, y);
        let changed = h != self.hover;
        self.hover = h;
        self.item_hover = if let Some(Act::Item(i)) = h { Some(i) } else { None };
        changed
    }
    pub fn pointer_leave(&mut self) {
        self.hover = None;
        self.item_hover = None;
    }

    /// Les touches de calcul réagissent dès l'appui, les autres au relâchement.
    pub fn pointer_down(&mut self, x: f32, y: f32) -> Effect {
        self.down = self.hit(x, y);
        match self.down {
            Some(a @ (Act::Ch(_) | Act::Paren | Act::Sign | Act::Back | Act::Clear | Act::Equals)) => {
                let e = self.act(a);
                // L'onde part du point cliqué.
                if let Some(k) = self.keys.iter_mut().find(|k| k.act == a) {
                    k.at = (x, y);
                }
                e
            }
            _ => Effect::None,
        }
    }
    pub fn pointer_up(&mut self, x: f32, y: f32) -> Effect {
        let was = self.down.take();
        match was {
            Some(Act::Ch(_) | Act::Paren | Act::Sign | Act::Back | Act::Clear | Act::Equals) | None => Effect::None,
            Some(a) if self.hit(x, y) == Some(a) => self.act(a),
            _ => Effect::None,
        }
    }
    pub fn wheel(&mut self, notches: f32) {
        if self.panel_open && self.kind == Panel::History {
            self.scroll_to = (self.scroll_to - notches * ITEM_H).clamp(0.0, self.max_scroll());
        }
    }

    /// Échap ferme l'historique, puis efface le calcul.
    pub fn escape(&mut self) {
        let a = match (self.panel_open, self.kind) {
            (true, Panel::History) => Act::History,
            (true, Panel::Themes) => Act::Themes,
            _ => Act::Clear,
        };
        self.act(a);
    }

    pub fn act(&mut self, a: Act) -> Effect {
        if let Some(k) = self.keys.iter_mut().find(|k| k.act == a) {
            k.press = 1.0;
            k.ripple = 0.0;
            k.at = (k.r[0] + k.r[2] / 2.0, k.r[1] + k.r[3] / 2.0);
        }
        self.copied = 0.0;
        match a {
            Act::Ch(c) => {
                self.ed.push(c);
            }
            Act::Paren => self.ed.paren(),
            Act::Sign => self.ed.sign(),
            Act::Back => self.ed.backspace(),
            Act::Clear => {
                if !self.ed.expr.is_empty() {
                    self.ghost = std::mem::take(&mut self.main);
                    self.ghost_t = 0.0;
                }
                self.ed.clear();
            }
            Act::Equals => {
                self.equals();
                return Effect::None;
            }
            Act::Item(i) => {
                if let Some(&(_, v)) = self.history.get(i) {
                    self.ed.recall(v);
                    self.panel_open = false;
                }
            }
            Act::History | Act::Themes => {
                let kind = if a == Act::Themes { Panel::Themes } else { Panel::History };
                self.panel_open = !self.panel_open || self.kind != kind;
                if self.panel_open {
                    self.kind = kind;
                    self.panel_t = 0.0;
                    self.scroll = 0.0;
                    self.scroll_to = 0.0;
                }
                self.pointer_leave();
                return Effect::None;
            }
            Act::Theme(i) => {
                if i == self.theme || i >= THEMES.len() {
                    return Effect::None;
                }
                self.from = self.palette();
                self.theme = i;
                self.pal_t = 0.0;
                return Effect::Theme(i);
            }
            Act::ForgetAll => {
                self.history = Vec::new();
                self.scroll_to = 0.0;
                self.scroll = 0.0;
                self.pointer_leave();
                return Effect::None;
            }
            Act::Pin => {
                self.pinned = !self.pinned;
                return Effect::Pin(self.pinned);
            }
            Act::Update => {
                self.update = Update::Working;
                self.pointer_leave();
                return Effect::Update;
            }
            Act::Minimize => return Effect::Minimize,
            Act::Close => return Effect::Close,
            Act::Copy => {
                self.copied = 1.4;
                return Effect::Copy;
            }
        }
        self.refresh();
        Effect::None
    }

    pub fn paste(&mut self, t: &str) {
        self.copied = 0.0;
        self.ed.paste(t);
        self.refresh();
    }

    fn equals(&mut self) {
        match self.ed.equals() {
            Ok(Some((text, v))) => {
                self.main = engine::format(v);
                self.top = text.clone();
                self.note.clear();
                self.error = false;
                self.settle = if self.motion { 0.0 } else { 1.0 };
                self.wave = 0.0;
                self.slide = 1.0;
                self.history.insert(0, (text, v));
                self.history.truncate(HISTORY_MAX);
            }
            Ok(None) => {}
            Err(e) => {
                self.note = e.message().into();
                self.error = true;
                self.shake = 0.0;
                self.note_t = 0.0;
            }
        }
    }

    fn refresh(&mut self) {
        self.error = false;
        self.settle = 1.0;
        let main = if self.ed.expr.is_empty() { "0".into() } else { engine::pretty(&self.ed.expr, self.ed.ans) };
        if main != self.main {
            self.before = std::mem::replace(&mut self.main, main);
            // Un ajout ou un effacement glisse. Un nouveau calcul s'affiche d'un coup.
            let near = self.before.starts_with(self.main.as_str()) || self.main.starts_with(self.before.as_str());
            self.slide = if near && self.before != "0" { 0.0 } else { 1.0 };
        }
        self.top.clear();
        let note = self.ed.preview().map(engine::format).unwrap_or_default();
        if self.note.is_empty() {
            self.note_t = 0.0;
        }
        self.note = note;
    }

    /// Texte à copier : le résultat affiché ou l'aperçu.
    pub fn clipboard_text(&self) -> String {
        match engine::eval(&self.ed.expr, self.ed.ans) {
            Ok(v) => engine::plain(v),
            Err(_) => "0".into(),
        }
    }
    pub fn copy(&mut self) -> Effect {
        self.act(Act::Copy)
    }

    /// Avance les animations. Renvoie vrai tant qu'il faut redessiner.
    pub fn tick(&mut self, dt: f32) -> bool {
        let dt = if self.motion { dt.min(0.05) } else { 10.0 };
        let mut busy = false;
        for k in &mut self.keys {
            let over = self.hover == Some(k.act) && !(self.panel_open && k.r[1] >= PANEL_Y);
            busy |= chase(&mut k.hover, over as u8 as f32, 22.0, dt);
            let held = self.down == Some(k.act) && over;
            busy |= chase(&mut k.press, held as u8 as f32, 13.0, dt);
        }
        busy |= chase(&mut self.pill, (self.update != Update::None) as u8 as f32, 9.0, dt);
        busy |= chase(&mut self.pill_hover, (self.hover == Some(Act::Update)) as u8 as f32, 22.0, dt);
        busy |= chase(&mut self.panel, self.panel_open as u8 as f32, 17.0, dt);
        busy |= chase(&mut self.scroll, self.scroll_to, 20.0, dt);
        for k in &mut self.keys {
            busy |= run(&mut k.ripple, 1.0, dt / 0.38);
        }
        busy |= run(&mut self.settle, 1.0, dt / 0.3);
        busy |= run(&mut self.slide, 1.0, dt / 0.14);
        busy |= run(&mut self.ghost_t, 1.0, dt / 0.25);
        busy |= run(&mut self.note_t, 1.0, dt / 0.16);
        busy |= run(&mut self.shake, 1.0, dt / 0.4);
        busy |= run(&mut self.wave, WAVE, dt);
        busy |= run(&mut self.intro, INTRO, dt);
        busy |= run(&mut self.pal_t, 1.0, dt / 0.35);
        if self.panel > 0.0 || self.panel_open {
            busy |= run(&mut self.panel_t, 0.7, dt);
        }
        busy |= chase(&mut self.size, self.fit.get(), 24.0, dt);
        for i in 0..THEMES.len() {
            busy |= chase(&mut self.chosen[i], (i == self.theme) as u8 as f32, 14.0, dt);
            busy |= chase(&mut self.card_hover[i], (self.hover == Some(Act::Theme(i))) as u8 as f32, 20.0, dt);
        }
        if self.copied > 0.0 {
            // La durée d'affichage reste la même sans animations.
            self.copied -= dt.min(0.05);
            busy = true;
        }
        busy
    }

    pub fn draw(&self, c: &mut Canvas) {
        let p = &self.palette();
        c.backdrop(p.bg_top, p.bg_bottom);
        self.draw_display(c, p);
        if self.panel < 0.999 {
            let eq = self.keys.last().map_or((W, H), |k| (k.r[0] + k.r[2] / 2.0, k.r[1] + k.r[3] / 2.0));
            for k in self.keys.iter().filter(|k| k.style != Style::Icon) {
                let (cx, cy) = (k.r[0] + k.r[2] / 2.0, k.r[1] + k.r[3] / 2.0);
                // Onde après « = » : elle part de la touche et traverse le clavier.
                let far = ((cx - eq.0).powi(2) + (cy - eq.1).powi(2)).sqrt();
                let near = 1.0 - (far - self.wave / WAVE * 480.0).abs() / 70.0;
                let wave = near.max(0.0) * (1.0 - self.wave / WAVE);
                // Ouverture : les touches montent l'une après l'autre, depuis le haut à gauche.
                let delay = (cy - 206.0) / 330.0 * 0.22 + cx / W * 0.1;
                let seen = ease((self.intro - delay) / 0.23);
                draw_key(c, p, k, wave, seen);
            }
        }
        if self.panel > 0.001 {
            self.draw_panel(c, p);
        }
        for k in self.keys.iter().filter(|k| k.style == Style::Icon) {
            self.draw_icon(c, p, k);
        }
        self.draw_pill(c, p);
        c.finish(RADIUS, p.border, 0.55);
    }

    fn draw_display(&self, c: &mut Canvas, p: &Palette) {
        let (x0, x1) = (PAD + 8.0, W - PAD - 8.0);
        let room = x1 - x0;
        let (top_y, main_y, note_y) = (88.0, 146.0, 182.0);
        let t = ease(self.settle);

        // Taille du texte principal selon la place.
        let fit = |c: &Canvas, s: &str| {
            let w = c.measure(s, BIG, Regular);
            (BIG * (room / w.max(1.0)).min(1.0)).max(25.0)
        };
        let target = fit(c, &self.main);
        self.fit.set(target);
        c.clip(x0, 44.0, room + 2.0, 150.0);
        if self.ghost_t < 1.0 {
            c.opacity = 1.0 - self.ghost_t;
            let size = fit(c, &self.ghost);
            c.text_right(&self.ghost, x1, main_y - 34.0 * ease(self.ghost_t), size, Regular, p.text, 1.0);
            c.opacity = ease(self.ghost_t);
        }
        if !self.top.is_empty() {
            let from = fit(c, &self.top);
            let s = lerp(from, SMALL, t);
            c.text_right(&self.top, x1, lerp(main_y, top_y, t), s, Regular, mix(p.text, p.dim, t), 1.0);
        }
        let (y, s, color) = if self.top.is_empty() {
            (main_y, self.size, if self.ed.expr.is_empty() { mix(p.text, p.dim, 0.35) } else { p.text })
        } else {
            // Le résultat dépasse un peu sa place, puis se pose.
            let pop = (self.settle * std::f32::consts::PI).sin() * 0.05;
            (lerp(note_y, main_y, t), lerp(SMALL + 1.0, target, t) * (1.0 + pop), mix(p.accent, p.text, t))
        };
        let mut x = x1;
        if self.slide < 1.0 {
            x += (c.measure(&self.main, s, Regular) - c.measure(&self.before, s, Regular)) * (1.0 - ease(self.slide));
        }
        if self.shake < 1.0 {
            x += (self.shake * 22.0).sin() * 9.0 * (1.0 - self.shake);
        }
        c.text_right(&self.main, x, y, s, Regular, color, 1.0);
        c.opacity = 1.0;
        c.unclip();

        // Fondu à gauche quand le texte dépasse.
        if c.measure(&self.main, s, Regular) > room + 1.0 {
            fade_left(c, p, x0, main_y - 34.0, 46.0);
        }
        if !self.top.is_empty() && c.measure(&self.top, SMALL, Regular) > room + 1.0 && t > 0.9 {
            fade_left(c, p, x0, top_y - 18.0, 26.0);
        }

        let rise = (1.0 - ease(self.note_t)) * 9.0;
        c.opacity = ease(self.note_t);
        if self.copied > 0.0 {
            let t = ((1.4 - self.copied) / 0.16).min(1.0);
            c.opacity = (self.copied * 5.0).min(1.0) * ease(t);
            c.text_right("Copié", x1, note_y + (1.0 - ease(t)) * 9.0, 16.0, Medium, p.op_ink, 1.0);
        } else if self.error {
            c.text_right(&self.note, x1, note_y + rise, 16.0, Medium, p.danger, 1.0);
        } else if !self.note.is_empty() {
            c.text_right(&self.note, x1, note_y + rise, SMALL + 1.0, Regular, p.accent, 1.0);
        }
        c.opacity = 1.0;
    }

    fn draw_icon(&self, c: &mut Canvas, p: &Palette, k: &Key) {
        let [x, y, w, h] = k.r;
        let active = match k.act {
            Act::Pin => self.pinned,
            Act::History => self.panel_open && self.kind == Panel::History,
            Act::Themes => self.panel_open && self.kind == Panel::Themes,
            _ => false,
        };
        let close = k.act == Act::Close;
        let tint = if close { 0xd9_3f_31 } else { p.text };
        c.rrect(x, y, w, h, 9.0, tint, k.hover * if close { 0.95 } else { 0.1 } + k.press * 0.08);
        let over = if close { 0xff_ff_ff } else { p.text };
        let color = if active { p.accent } else { mix(p.dim, over, k.hover) };
        let (cx, cy) = (x + w / 2.0, y + h / 2.0);
        let l = 1.6;
        match k.act {
            Act::History => {
                c.ring(cx, cy, 7.0, l, color, 1.0);
                // L'aiguille fait un tour au clic.
                let a = -std::f32::consts::FRAC_PI_2 + ease(k.ripple) * std::f32::consts::TAU;
                c.line((cx, cy + 0.3), (cx + 4.2 * a.cos(), cy + 0.3 + 4.2 * a.sin()), l, color, 1.0);
                c.line((cx, cy + 0.3), (cx + 3.0, cy + 1.8), l, color, 1.0);
            }
            Act::Themes => {
                c.ring(cx, cy, 7.0, l, color, 1.0);
                c.clip(cx, cy - 8.0, 9.0, 16.0);
                c.rrect(cx - 7.0, cy - 7.0, 14.0, 14.0, 7.0, color, 1.0);
                c.unclip();
            }
            Act::Pin => {
                // L'épingle se plante au clic.
                let cy = cy - (1.0 - ease(k.ripple)) * 4.0;
                c.line((cx - 3.0, cy - 7.0), (cx + 3.0, cy - 7.0), l, color, 1.0);
                c.polyline(&[(cx - 2.3, cy - 7.0), (cx - 2.3, cy - 2.0), (cx - 5.0, cy + 1.6), (cx + 5.0, cy + 1.6), (cx + 2.3, cy - 2.0), (cx + 2.3, cy - 7.0)], l, color, 1.0);
                c.line((cx, cy + 1.6), (cx, cy + 7.2), l, color, 1.0);
            }
            Act::Minimize => c.line((cx - 5.0, cy), (cx + 5.0, cy), l, color, 1.0),
            _ => {
                c.line((cx - 4.5, cy - 4.5), (cx + 4.5, cy + 4.5), l, color, 1.0);
                c.line((cx - 4.5, cy + 4.5), (cx + 4.5, cy - 4.5), l, color, 1.0);
            }
        }
    }

    fn draw_pill(&self, c: &mut Canvas, p: &Palette) {
        if self.pill <= 0.001 {
            return;
        }
        let [x, y, w, h] = Self::pill_rect();
        let y = y - (1.0 - self.pill) * 12.0;
        let (text, fill, ink) = match &self.update {
            Update::None => return,
            Update::Ready(v) => (format!("Installer la {v}"), mix(p.accent, p.glow, self.pill_hover * 0.16), p.accent_ink),
            Update::Working => ("Installation…".into(), p.key_op, p.op_ink),
            Update::Failed => ("Échec, réessayer".into(), mix(p.key_op, p.glow, self.pill_hover * 0.1), p.danger),
        };
        c.rrect(x, y, w, h, h / 2.0, fill, self.pill);
        c.text_center(&text, x + w / 2.0, y + 18.7, 13.5, Medium, ink, self.pill);
    }

    /// Arrivée d'une ligne du panneau : opacité et décalage vers le bas.
    fn arrive(&self, i: usize) -> (f32, f32) {
        let t = ease((self.panel_t - 0.05 - i as f32 * 0.035) / 0.22);
        (t, (1.0 - t) * 16.0)
    }

    fn draw_panel(&self, c: &mut Canvas, p: &Palette) {
        let dy = (1.0 - self.panel) * (H - PANEL_Y);
        let y = PANEL_Y + dy;
        c.rrect(0.0, y, W, H - PANEL_Y + 30.0, 18.0, p.panel, 1.0);
        if self.kind == Panel::Themes {
            c.text("Thèmes", PAD + 8.0, y + 30.0, 16.0, Medium, p.text, 1.0);
            self.draw_themes(c, dy);
            return;
        }
        c.text("Historique", PAD + 8.0, y + 30.0, 16.0, Medium, p.text, 1.0);
        if self.history.is_empty() {
            let (a, d) = self.arrive(0);
            c.text_center("Tes calculs arrivent ici", W / 2.0, y + 190.0 + d, 16.0, Regular, p.dim, a);
            return;
        }
        let [fx, fy, fw, fh] = Self::forget_rect();
        if self.hover == Some(Act::ForgetAll) {
            c.rrect(fx, fy + dy, fw, fh, 9.0, p.danger, 0.14);
        }
        c.text_center("Effacer", fx + fw / 2.0, fy + dy + 21.0, 14.0, Medium, p.danger, 1.0);

        c.clip(8.0, LIST_Y + dy, W - 16.0, self.list_h());
        let first = (self.scroll / ITEM_H) as usize;
        for (i, (text, v)) in self.history.iter().enumerate().skip(first).take(7) {
            let (a, d) = self.arrive(i - first);
            c.opacity = a;
            let iy = LIST_Y + dy + i as f32 * ITEM_H - self.scroll + d;
            if self.item_hover == Some(i) {
                c.rrect(8.0, iy + 1.0, W - 16.0, ITEM_H - 2.0, 11.0, p.key_op, 0.6);
            }
            let room = W - 2.0 * PAD - 16.0;
            let (rx, val) = (W - PAD - 8.0, engine::format(*v));
            c.text_right(&shorten(c, text, 14.0, room), rx, iy + 22.0, 14.0, Regular, p.dim, 1.0);
            let vs = 24.0 * (room / c.measure(&val, 24.0, Regular)).min(1.0);
            c.text_right(&val, rx, iy + 49.0, vs, Regular, p.text, 1.0);
        }
        c.opacity = 1.0;
        c.unclip();
        if self.max_scroll() > 0.0 {
            let (view, total) = (self.list_h(), self.history.len() as f32 * ITEM_H);
            let bar = view * view / total;
            let by = LIST_Y + dy + self.scroll / self.max_scroll() * (view - bar);
            c.rrect(W - 7.0, by, 3.0, bar, 1.5, p.dim, 0.5);
        }
    }

    /// Chaque carte montre son thème avec ses vraies couleurs.
    fn draw_themes(&self, c: &mut Canvas, dy: f32) {
        for (i, (t, name)) in THEMES.iter().zip(NAMES).enumerate() {
            let (a, d) = self.arrive(i / 2 + i % 2);
            let up = self.card_hover[i] * 2.0;
            let [x, y, w, h] = Self::card(i);
            let y = y + dy + d - up;
            c.opacity = a;
            let ring = self.chosen[i] * 2.5;
            if ring > 0.05 {
                c.rrect(x - ring, y - ring, w + 2.0 * ring, h + 2.0 * ring, 14.0 + ring, self.palette().accent, 1.0);
            }
            c.rrect(x, y, w, h, 14.0, mix(t.bg_top, t.bg_bottom, 0.35), 1.0);
            c.text(name, x + 13.0, y + 26.0, 14.5, Medium, t.text, 1.0);
            for (n, color) in [t.key, t.key_op, t.accent].into_iter().enumerate() {
                let kx = x + 13.0 + n as f32 * 26.0;
                c.rrect(kx, y + 38.0, 21.0, 21.0, 7.0, color, 1.0);
            }
            // Coche du thème choisi.
            let k = self.chosen[i];
            if k > 0.05 {
                let (cx, cy) = (x + w - 21.0, y + 48.5);
                c.rrect(cx - 9.0 * k, cy - 9.0 * k, 18.0 * k, 18.0 * k, 9.0 * k, t.accent, 1.0);
                c.polyline(&[(cx - 4.0 * k, cy + 0.2), (cx - 1.0 * k, cy + 3.0 * k), (cx + 4.2 * k, cy - 3.0 * k)], 1.9 * k, t.accent_ink, 1.0);
            }
        }
        c.opacity = 1.0;
    }
}

/// Garde la fin du calcul quand il est trop long.
fn shorten(c: &Canvas, t: &str, size: f32, room: f32) -> String {
    if c.measure(t, size, Regular) <= room {
        return t.into();
    }
    let mut start = 0;
    for (i, ch) in t.char_indices() {
        start = i + ch.len_utf8();
        if c.measure(&t[start..], size, Regular) + size <= room {
            break;
        }
    }
    format!("…{}", &t[start..])
}

fn fade_left(c: &mut Canvas, p: &Palette, x: f32, y: f32, h: f32) {
    let bg = mix(p.bg_top, p.bg_bottom, (y + h / 2.0) / H);
    for i in 0..28 {
        c.clip(x + i as f32, y, 1.0, h);
        c.rrect(x + i as f32 - 4.0, y - 4.0, 9.0, h + 8.0, 0.0, bg, 1.0 - i as f32 / 28.0);
    }
    c.unclip();
}

fn draw_key(c: &mut Canvas, p: &Palette, k: &Key, wave: f32, seen: f32) {
    if seen <= 0.0 {
        return;
    }
    let [x, y, w, h] = k.r;
    let y = y + (1.0 - seen) * 22.0;
    c.opacity = seen;
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let (fill, ink) = match k.style {
        Style::Digit => (p.key, p.text),
        Style::Op => (p.key_op, p.op_ink),
        Style::Equals => (p.accent, p.accent_ink),
        Style::Clear => (p.key_op, p.danger),
        _ => (p.key_op, p.op_ink),
    };
    let d = k.press * 2.6;
    let spread = ease(k.ripple) * w.max(h) * 1.25;
    let fade = (1.0 - k.ripple).powi(2);
    if k.style == Style::Func {
        let r = [x + 2.0 + d, y + d, w - 4.0 - 2.0 * d, h - 2.0 * d];
        c.rrect(r[0], r[1], r[2], r[3], 11.0, fill, (k.hover * 0.6 + k.press * 0.4 + wave * 0.35).min(1.0));
        if k.ripple < 1.0 {
            c.ripple(r, 11.0, k.at, spread, p.glow, fade * 0.25);
        }
    } else {
        let light = k.hover * 0.09 + k.press * 0.1 + wave * 0.24;
        // Ombre puis touche : elle s'enfonce à l'appui.
        c.rrect(x + 0.5, y + 2.5, w - 1.0, h, 16.0, p.shadow, 0.38 * (1.0 - k.press * 0.8));
        let r = [x + d, y + d * 1.3, w - 2.0 * d, h - 2.0 * d];
        c.rrect(r[0], r[1], r[2], r[3], 16.0 - d * 0.5, mix(fill, p.glow, light), 1.0);
        if k.ripple < 1.0 {
            c.ripple(r, 16.0 - d * 0.5, k.at, spread, p.glow, fade * 0.3);
        }
    }
    let cy = cy + d * 0.3;
    let label = |c: &mut Canvas, t: &str, size: f32, w: Weight| c.text_center(t, cx, cy + size * 0.35, size, w, ink, 1.0);
    // Opérateurs tracés à la main pour une épaisseur identique.
    let (r, l) = (7.5, 2.4);
    match k.act {
        Act::Ch('+') => {
            c.line((cx - r, cy), (cx + r, cy), l, ink, 1.0);
            c.line((cx, cy - r), (cx, cy + r), l, ink, 1.0);
        }
        Act::Ch('−') => c.line((cx - r, cy), (cx + r, cy), l, ink, 1.0),
        Act::Ch('×') => {
            let r = 5.8;
            c.line((cx - r, cy - r), (cx + r, cy + r), l, ink, 1.0);
            c.line((cx - r, cy + r), (cx + r, cy - r), l, ink, 1.0);
        }
        Act::Ch('÷') => {
            c.line((cx - r, cy), (cx + r, cy), l, ink, 1.0);
            c.line((cx, cy - 6.4), (cx, cy - 6.3), 3.4, ink, 1.0);
            c.line((cx, cy + 6.3), (cx, cy + 6.4), 3.4, ink, 1.0);
        }
        Act::Equals => {
            // Les deux barres s'écartent à l'appui.
            let g = 4.5 + k.press * 1.8;
            c.line((cx - 9.0, cy - g), (cx + 9.0, cy - g), 3.0, ink, 1.0);
            c.line((cx - 9.0, cy + g), (cx + 9.0, cy + g), 3.0, ink, 1.0);
        }
        Act::Ch('²') => label(c, "x²", 18.0, Medium),
        Act::Ch('^') => {
            c.text("x", cx - 9.0, cy + 6.3, 18.0, Medium, ink, 1.0);
            c.text("y", cx + 1.8, cy - 1.2, 12.0, Medium, ink, 1.0);
        }
        Act::Ch('√' | 'π') => {
            let t = if k.act == Act::Ch('π') { "π" } else { "√" };
            label(c, t, 20.0, Medium);
        }
        Act::Ch(ch) => {
            let size = if k.style == Style::Digit { 24.0 } else { 21.0 };
            label(c, ch.encode_utf8(&mut [0; 4]), size, if k.style == Style::Digit { Regular } else { Medium });
        }
        Act::Paren => label(c, "( )", 20.0, Medium),
        Act::Sign => label(c, "±", 24.0, Regular),
        Act::Clear => label(c, "C", 21.0, Medium),
        Act::Back => {
            // La flèche recule à l'appui.
            let cx = cx - k.press * 2.5;
            let p = [(cx - 10.0, cy), (cx - 4.5, cy - 6.5), (cx + 9.0, cy - 6.5), (cx + 9.0, cy + 6.5), (cx - 4.5, cy + 6.5), (cx - 10.0, cy)];
            c.polyline(&p, 1.7, ink, 1.0);
            c.line((cx - 0.8, cy - 2.7), (cx + 4.6, cy + 2.7), 1.7, ink, 1.0);
            c.line((cx - 0.8, cy + 2.7), (cx + 4.6, cy - 2.7), 1.7, ink, 1.0);
        }
        _ => {}
    }
    c.opacity = 1.0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Fonts;

    /// Clics et images au hasard : rien ne plante et les animations finissent toujours.
    #[test]
    fn robustesse() {
        let fonts = Fonts::load();
        let (w, h) = ((W * 0.5) as i32, (H * 0.5) as i32);
        let mut buf = vec![0; (w * h) as usize];
        let mut ui = Ui::new();
        let mut seed = 7u64;
        for i in 0..4000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let (x, y) = ((seed >> 40) as f32 % W, (seed >> 20 & 0xffff) as f32 % H);
            ui.pointer_move(x, y);
            ui.pointer_down(x, y);
            ui.tick(0.016);
            ui.pointer_up(x, y);
            if i % 5 == 0 {
                ui.wheel((seed % 5) as f32 - 2.0);
                ui.draw(&mut Canvas::new(&mut buf, w, h, 0.5, &fonts));
            }
        }
        ui.pointer_leave();
        let mut n = 0;
        loop {
            ui.draw(&mut Canvas::new(&mut buf, w, h, 0.5, &fonts));
            if !ui.tick(0.016) {
                break;
            }
            n += 1;
            assert!(n < 300, "une animation ne s'arrête pas");
        }
    }

    #[test]
    fn choix_du_theme() {
        let mut ui = Ui::new();
        ui.act(Act::Themes);
        let [x, y, ..] = Ui::card(6);
        ui.pointer_down(x + 20.0, y + 20.0);
        assert_eq!(ui.pointer_up(x + 20.0, y + 20.0), Effect::Theme(6));
        while ui.tick(0.016) {}
        assert_eq!(ui.palette(), THEMES[6]);
        ui.set_theme(99);
        assert_eq!(ui.palette(), THEMES[0]);
    }
}
