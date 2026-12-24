//! Interface : disposition, états, animations et rendu. Indépendant de Windows.
use crate::canvas::{Canvas, Weight, mix};
use crate::engine::{self, Editor, Val};
use Weight::{Medium, Regular};

pub const W: f32 = 340.0;
pub const H: f32 = 580.0;
const RADIUS: f32 = 14.0;
const PAD: f32 = 14.0;
const PANEL_Y: f32 = 198.0;
const LIST_Y: f32 = PANEL_Y + 48.0;
const ITEM_H: f32 = 62.0;
const HISTORY_MAX: usize = 50;

const BG_TOP: u32 = 0x17_41_44;
const BG_BOTTOM: u32 = 0x0b_27_2b;
const KEY: u32 = 0x1c_48_4c;
const KEY_OP: u32 = 0x25_5f_61;
const PANEL: u32 = 0x10_33_37;
const CREAM: u32 = 0xf7_ef_e1;
const DIM: u32 = 0x93_b8_b5;
const MINT: u32 = 0xa4_ee_d8;
const CORAL: u32 = 0xff_95_82;
const TANGERINE: u32 = 0xff_91_50;
const INK: u32 = 0x33_16_08;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Ch(char),
    Paren,
    Sign,
    Back,
    Clear,
    Equals,
    History,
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
    panel: f32,
    panel_open: bool,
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
        let mut add = |act, r, style| keys.push(Key { act, r, style, hover: 0.0, press: 0.0 });
        add(Act::History, [10.0, 8.0, 34.0, 30.0], Style::Icon);
        add(Act::Pin, [46.0, 8.0, 34.0, 30.0], Style::Icon);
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
            panel: 0.0,
            panel_open: false,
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

    pub fn set_update(&mut self, u: Update) {
        self.update = u;
    }
    fn pill_rect() -> [f32; 4] {
        [W / 2.0 - 76.0, 9.0, 152.0, 28.0]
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
            Some(a @ (Act::Ch(_) | Act::Paren | Act::Sign | Act::Back | Act::Clear | Act::Equals)) => self.act(a),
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
        if self.panel_open {
            self.scroll_to = (self.scroll_to - notches * ITEM_H).clamp(0.0, self.max_scroll());
        }
    }

    /// Échap ferme l'historique, puis efface le calcul.
    pub fn escape(&mut self) {
        let a = if self.panel_open { Act::History } else { Act::Clear };
        self.act(a);
    }

    pub fn act(&mut self, a: Act) -> Effect {
        if let Some(k) = self.keys.iter_mut().find(|k| k.act == a) {
            k.press = 1.0;
        }
        self.copied = 0.0;
        match a {
            Act::Ch(c) => {
                self.ed.push(c);
            }
            Act::Paren => self.ed.paren(),
            Act::Sign => self.ed.sign(),
            Act::Back => self.ed.backspace(),
            Act::Clear => self.ed.clear(),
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
            Act::History => {
                self.panel_open = !self.panel_open;
                self.scroll = 0.0;
                self.scroll_to = 0.0;
                self.pointer_leave();
                return Effect::None;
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
                self.history.insert(0, (text, v));
                self.history.truncate(HISTORY_MAX);
            }
            Ok(None) => {}
            Err(e) => {
                self.note = e.message().into();
                self.error = true;
            }
        }
    }

    fn refresh(&mut self) {
        self.error = false;
        self.settle = 1.0;
        self.main = if self.ed.expr.is_empty() { "0".into() } else { engine::pretty(&self.ed.expr, self.ed.ans) };
        self.top.clear();
        self.note = self.ed.preview().map(engine::format).unwrap_or_default();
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
        if self.settle < 1.0 {
            self.settle = (self.settle + dt / 0.26).min(1.0);
            busy = true;
        }
        if self.copied > 0.0 {
            // La durée d'affichage reste la même sans animations.
            self.copied -= dt.min(0.05);
            busy = true;
        }
        busy
    }

    pub fn draw(&self, c: &mut Canvas) {
        c.backdrop(BG_TOP, BG_BOTTOM);
        self.draw_display(c);
        if self.panel < 0.999 {
            for k in self.keys.iter().filter(|k| k.style != Style::Icon) {
                draw_key(c, k);
            }
        }
        if self.panel > 0.001 {
            self.draw_panel(c);
        }
        for k in self.keys.iter().filter(|k| k.style == Style::Icon) {
            self.draw_icon(c, k);
        }
        self.draw_pill(c);
        c.finish(RADIUS, 0x4d_85_86, 0.55);
    }

    fn draw_display(&self, c: &mut Canvas) {
        const BIG: f32 = 56.0;
        const SMALL: f32 = 19.0;
        let (x0, x1) = (PAD + 8.0, W - PAD - 8.0);
        let room = x1 - x0;
        let (top_y, main_y, note_y) = (88.0, 146.0, 182.0);
        let t = ease(self.settle);

        // Taille du texte principal selon la place.
        let fit = |c: &Canvas, s: &str| {
            let w = c.measure(s, BIG, Regular);
            (BIG * (room / w.max(1.0)).min(1.0)).max(25.0)
        };
        let size = fit(c, &self.main);
        c.clip(x0, 44.0, room + 2.0, 150.0);
        if !self.top.is_empty() {
            let from = fit(c, &self.top);
            let s = lerp(from, SMALL, t);
            c.text_right(&self.top, x1, lerp(main_y, top_y, t), s, Regular, mix(CREAM, DIM, t), 1.0);
        }
        let (y, s, color) = if self.top.is_empty() {
            (main_y, size, if self.ed.expr.is_empty() { mix(CREAM, DIM, 0.35) } else { CREAM })
        } else {
            (lerp(note_y, main_y, t), lerp(SMALL + 1.0, size, t), mix(TANGERINE, CREAM, t))
        };
        c.text_right(&self.main, x1, y, s, Regular, color, 1.0);
        c.unclip();

        // Fondu à gauche quand le texte dépasse.
        if c.measure(&self.main, s, Regular) > room + 1.0 {
            fade_left(c, x0, main_y - 34.0, 46.0);
        }
        if !self.top.is_empty() && c.measure(&self.top, SMALL, Regular) > room + 1.0 && t > 0.9 {
            fade_left(c, x0, top_y - 18.0, 26.0);
        }

        if self.copied > 0.0 {
            c.text_right("Copié", x1, note_y, 16.0, Medium, MINT, (self.copied * 5.0).min(1.0));
        } else if self.error {
            c.text_right(&self.note, x1, note_y, 16.0, Medium, CORAL, 1.0);
        } else if !self.note.is_empty() {
            c.text_right(&self.note, x1, note_y, SMALL + 1.0, Regular, TANGERINE, 1.0);
        }
    }

    fn draw_icon(&self, c: &mut Canvas, k: &Key) {
        let [x, y, w, h] = k.r;
        let active = (k.act == Act::Pin && self.pinned) || (k.act == Act::History && self.panel_open);
        let close = k.act == Act::Close;
        let tint = if close { 0xe2_4b_3c } else { CREAM };
        c.rrect(x, y, w, h, 9.0, tint, k.hover * if close { 0.9 } else { 0.1 } + k.press * 0.08);
        let color = if active { TANGERINE } else { mix(DIM, CREAM, k.hover) };
        let (cx, cy) = (x + w / 2.0, y + h / 2.0);
        let l = 1.6;
        match k.act {
            Act::History => {
                c.ring(cx, cy, 7.0, l, color, 1.0);
                c.polyline(&[(cx, cy - 4.0), (cx, cy + 0.3), (cx + 3.0, cy + 1.8)], l, color, 1.0);
            }
            Act::Pin => {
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

    fn draw_pill(&self, c: &mut Canvas) {
        if self.pill <= 0.001 {
            return;
        }
        let [x, y, w, h] = Self::pill_rect();
        let y = y - (1.0 - self.pill) * 12.0;
        let (text, fill, ink) = match &self.update {
            Update::None => return,
            Update::Ready(v) => (format!("Installer la {v}"), mix(TANGERINE, 0xff_ff_ff, self.pill_hover * 0.16), INK),
            Update::Working => ("Installation…".into(), KEY_OP, MINT),
            Update::Failed => ("Échec, réessayer".into(), mix(KEY_OP, 0xff_ff_ff, self.pill_hover * 0.1), CORAL),
        };
        c.rrect(x, y, w, h, h / 2.0, fill, self.pill);
        c.text_center(&text, x + w / 2.0, y + 18.7, 13.5, Medium, ink, self.pill);
    }

    fn draw_panel(&self, c: &mut Canvas) {
        let dy = (1.0 - self.panel) * (H - PANEL_Y);
        let y = PANEL_Y + dy;
        c.rrect(0.0, y, W, H - PANEL_Y + 30.0, 18.0, PANEL, 1.0);
        c.text("Historique", PAD + 8.0, y + 30.0, 16.0, Medium, CREAM, 1.0);
        if self.history.is_empty() {
            c.text_center("Tes calculs arrivent ici", W / 2.0, y + 190.0, 16.0, Regular, DIM, 1.0);
            return;
        }
        let [fx, fy, fw, fh] = Self::forget_rect();
        let over = self.hover == Some(Act::ForgetAll);
        if over {
            c.rrect(fx, fy + dy, fw, fh, 9.0, CORAL, 0.14);
        }
        c.text_center("Effacer", fx + fw / 2.0, fy + dy + 21.0, 14.0, Medium, CORAL, 1.0);

        c.clip(8.0, LIST_Y + dy, W - 16.0, self.list_h());
        let first = (self.scroll / ITEM_H) as usize;
        for (i, (text, v)) in self.history.iter().enumerate().skip(first).take(7) {
            let iy = LIST_Y + dy + i as f32 * ITEM_H - self.scroll;
            if self.item_hover == Some(i) {
                c.rrect(8.0, iy + 1.0, W - 16.0, ITEM_H - 2.0, 11.0, KEY_OP, 0.6);
            }
            let room = W - 2.0 * PAD - 16.0;
            let (rx, val) = (W - PAD - 8.0, engine::format(*v));
            c.text_right(&shorten(c, text, 14.0, room), rx, iy + 22.0, 14.0, Regular, DIM, 1.0);
            let vs = 24.0 * (room / c.measure(&val, 24.0, Regular)).min(1.0);
            c.text_right(&val, rx, iy + 49.0, vs, Regular, CREAM, 1.0);
        }
        c.unclip();
        if self.max_scroll() > 0.0 {
            let (view, total) = (self.list_h(), self.history.len() as f32 * ITEM_H);
            let bar = view * view / total;
            let by = LIST_Y + dy + self.scroll / self.max_scroll() * (view - bar);
            c.rrect(W - 7.0, by, 3.0, bar, 1.5, DIM, 0.5);
        }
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

fn fade_left(c: &mut Canvas, x: f32, y: f32, h: f32) {
    let bg = mix(BG_TOP, BG_BOTTOM, (y + h / 2.0) / H);
    for i in 0..28 {
        c.clip(x + i as f32, y, 1.0, h);
        c.rrect(x + i as f32 - 4.0, y - 4.0, 9.0, h + 8.0, 0.0, bg, 1.0 - i as f32 / 28.0);
    }
    c.unclip();
}

fn draw_key(c: &mut Canvas, k: &Key) {
    let [x, y, w, h] = k.r;
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let (fill, ink) = match k.style {
        Style::Digit => (KEY, CREAM),
        Style::Op => (KEY_OP, MINT),
        Style::Equals => (TANGERINE, INK),
        Style::Clear => (KEY_OP, CORAL),
        _ => (KEY_OP, mix(DIM, MINT, 0.5 + k.hover * 0.5)),
    };
    let d = k.press * 2.2;
    if k.style == Style::Func {
        c.rrect(x + 2.0 + d, y + d, w - 4.0 - 2.0 * d, h - 2.0 * d, 11.0, fill, (k.hover * 0.6 + k.press * 0.4).min(1.0));
    } else {
        let light = k.hover * 0.09 + k.press * 0.12;
        // Ombre puis touche : elle s'enfonce à l'appui.
        c.rrect(x + 0.5, y + 2.5, w - 1.0, h, 16.0, 0x04_16_19, 0.34 * (1.0 - k.press * 0.8));
        c.rrect(x + d, y + d * 1.3, w - 2.0 * d, h - 2.0 * d, 16.0 - d * 0.5, mix(fill, 0xff_ff_ff, light), 1.0);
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
            c.line((cx - 9.0, cy - 4.5), (cx + 9.0, cy - 4.5), 3.0, ink, 1.0);
            c.line((cx - 9.0, cy + 4.5), (cx + 9.0, cy + 4.5), 3.0, ink, 1.0);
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
            let p = [(cx - 10.0, cy), (cx - 4.5, cy - 6.5), (cx + 9.0, cy - 6.5), (cx + 9.0, cy + 6.5), (cx - 4.5, cy + 6.5), (cx - 10.0, cy)];
            c.polyline(&p, 1.7, ink, 1.0);
            c.line((cx - 0.8, cy - 2.7), (cx + 4.6, cy + 2.7), 1.7, ink, 1.0);
            c.line((cx - 0.8, cy + 2.7), (cx + 4.6, cy - 2.7), 1.7, ink, 1.0);
        }
        _ => {}
    }
}
