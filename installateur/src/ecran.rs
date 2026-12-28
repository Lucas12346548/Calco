//! Les écrans de l'installateur. Rien ici ne parle à Windows.
use crate::fond;
use calco_core::canvas::{Canvas, Fonts, Weight, mix};
use calco_core::langue::tr;
use Weight::{Bold, Medium, Regular, Word};

const WHITE: u32 = 0xFBF6F0;
const SOFT: u32 = 0xE9EEEC;
const DIM: u32 = 0xB5C5C6;
const ORANGE: u32 = 0xFD9331;
const CYAN: u32 = 0x77DFE0;
const EDGE: u32 = 0x1F5C62;
const BLUE: u32 = 0x0F79E9;
const X: f32 = 310.5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Minimize,
    /// La croix et Échap.
    Close,
    Install,
    /// Annule, ou ferme si rien n'a commencé.
    Cancel,
    Options,
    Back,
    Browse,
    Desktop,
    StartMenu,
    Retry,
    Launch,
    Remove,
    /// Effacer aussi les réglages.
    Erase,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Page {
    Welcome,
    Options,
    Working,
    Done,
    /// Message, puis vrai si l'ancienne version est toujours là.
    Failed(String, bool),
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Icon,
    Primary,
    Plain,
    Link,
    Check,
}

struct Control {
    act: Act,
    kind: Kind,
    label: &'static str,
    r: [f32; 4],
    enabled: bool,
    hover: f32,
    press: f32,
    focus: f32,
}

/// Ce que la fenêtre doit savoir pour écrire les textes.
#[derive(Clone, Default)]
pub struct Facts {
    pub uninstall: bool,
    pub version: String,
    /// Version déjà installée.
    pub previous: Option<String>,
    pub folder: String,
}

pub struct Screen {
    pub page: Page,
    pub facts: Facts,
    controls: Vec<Control>,
    hover: Option<usize>,
    down: Option<usize>,
    focus: Option<usize>,
    pub desktop: bool,
    pub start_menu: bool,
    pub erase: bool,
    /// Remplissage animé des cases : bureau, menu Démarrer, réglages.
    ticks: [f32; 3],
    /// Vraie progression, et celle affichée.
    target: f32,
    shown: f32,
    step: &'static str,
    /// Apparition de l'écran.
    enter: f32,
    /// Les animations de Windows sont permises.
    pub motion: bool,
    dirty: Vec<[f32; 4]>,
}

fn chase(v: &mut f32, to: f32, step: f32) -> bool {
    if *v == to {
        return false;
    }
    *v = if *v < to { (*v + step).min(to) } else { (*v - step).max(to) };
    true
}
fn grow(r: [f32; 4], m: f32) -> [f32; 4] {
    [r[0] - m, r[1] - m, r[2] + 2. * m, r[3] + 2. * m]
}
/// Distance à un rectangle arrondi.
fn boxed(r: [f32; 4], k: f32) -> impl Fn(f32, f32) -> f32 {
    move |x, y| {
        let (dx, dy) = ((x - r[0] - r[2] / 2.).abs() - r[2] / 2. + k, (y - r[1] - r[3] / 2.).abs() - r[3] / 2. + k);
        if dx > 0. && dy > 0. { (dx * dx + dy * dy).sqrt() - k } else { dx.max(dy) - k }
    }
}
/// Ombre douce autour d'une forme.
fn shadow(c: &mut Canvas, r: [f32; 4], k: f32, blur: f32, alpha: f32) {
    let d = boxed(r, k);
    c.shade(grow(r, blur), |_, _| -1., |x, y| {
        let t = (1. - (d(x, y) + blur * 0.35) / (blur * 1.35)).clamp(0., 1.);
        (0x000A0E, alpha * t * t)
    });
}
/// Forme pleine avec un dégradé vertical.
fn slope(c: &mut Canvas, r: [f32; 4], k: f32, top: u32, low: u32, alpha: f32) {
    c.shade(r, boxed(r, k), |_, y| (mix(top, low, (y - r[1]) / r[3]), alpha));
}

/// Tout ce qui ne change jamais : fond, titre, logo et slogan.
pub fn backdrop(buf: &mut [u32], w: i32, h: i32, s: f32, fonts: &Fonts, uninstall: bool) {
    fond::paint(buf, w as usize, h as usize, s);
    let c = &mut Canvas::new(buf, w, h, s, fonts);
    logo(c, [19.25, 16., 19.75, 19.], false);
    let title = if uninstall { tr::INSTALLER_TITLE_UNINSTALL.t() } else { tr::INSTALLER_TITLE.t() };
    label(c, title, 49., 30., 14.4, Regular, WHITE, -0.009);

    let tile = [66., 87.5, 146., 136.];
    shadow(c, [66., 92., 146., 137.], 36., 13., 0.62);
    // Tuile : arête claire en haut, corps en dégradé.
    slope(c, tile, 36., 0x12AAA5, 0x02262C, 1.);
    slope(c, [67.1, 88.9, 143.8, 133.3], 34.9, 0x026468, 0x012D33, 1.);
    logo(c, [91.5, 111.5, 95.5, 90.5], true);

    c.spacing = -0.032;
    c.text("Calco", 49.6, 292.4, 73.1, Word, 0x000A0E, 0.22);
    c.text("Calco", 49.6, 291.2, 73.1, Word, 0xFFF5E8, 1.);
    c.spacing = 0.;
    label(c, tr::INSTALLER_SLOGAN.t(), 50.2, 317.4, 17.5, Bold, 0xFB922C, -0.007);
}

fn label(c: &mut Canvas, t: &str, x: f32, y: f32, size: f32, w: Weight, color: u32, spacing: f32) {
    c.spacing = spacing;
    c.text(t, x, y, size, w, color, 1.);
    c.spacing = 0.;
}

/// La touche égal mandarine.
fn logo(c: &mut Canvas, r: [f32; 4], big: bool) {
    let [x, y, w, h] = r;
    let k = w * 0.235;
    if big {
        shadow(c, [x, y + 3., w, h], k, 6., 0.5);
        slope(c, r, k, 0xFFA544, 0xC9601A, 1.);
        slope(c, [x + 0.4, y + 1., w - 0.8, h - 3.2], k - 0.4, 0xFE9738, 0xFD8026, 1.);
    } else {
        slope(c, r, k, 0xFF9A3C, 0xFB7A25, 1.);
    }
    let (bw, bh) = (w * 0.662, h * 0.172);
    let bx = x + (w - bw) / 2.;
    for by in [y + h * 0.258, y + h * 0.566] {
        c.rrect(bx, by, bw, bh, bh / 2., 0x2F0F01, 1.);
    }
}

impl Screen {
    pub fn new(facts: Facts) -> Self {
        let mut s = Self {
            page: Page::Welcome,
            facts,
            controls: Vec::new(),
            hover: None,
            down: None,
            focus: None,
            desktop: true,
            start_menu: true,
            erase: false,
            ticks: [1., 1., 0.],
            target: 0.,
            shown: 0.,
            step: tr::INSTALLER_STEP_PREPARE.t(),
            enter: 1.,
            motion: true,
            dirty: Vec::new(),
        };
        s.show(Page::Welcome);
        s.enter = 1.;
        s
    }

    /// Titre de la fenêtre : il suit l'écran, les lecteurs d'écran le lisent.
    pub fn title(&self) -> &'static str {
        match (&self.page, self.facts.uninstall) {
            (Page::Done, false) => tr::INSTALLER_DONE.t(),
            (Page::Done, true) => tr::INSTALLER_REMOVED.t(),
            (Page::Failed(..), false) => tr::INSTALLER_TITLE_FAILED.t(),
            (Page::Failed(..), true) => tr::INSTALLER_TITLE_UNINSTALL_FAILED.t(),
            (Page::Options, _) => tr::INSTALLER_TITLE_OPTIONS.t(),
            (_, false) => tr::INSTALLER_TITLE.t(),
            (_, true) => tr::INSTALLER_TITLE_UNINSTALL.t(),
        }
    }

    pub fn show(&mut self, page: Page) {
        self.controls.clear();
        let mut add = |act, kind, label, r| self.controls.push(Control { act, kind, label, r, enabled: true, hover: 0., press: 0., focus: 0. });
        let right = [623.5, 449., 125., 40.5];
        let left = [484., 449., 127., 40.5];
        match (&page, self.facts.uninstall) {
            (Page::Welcome, false) => {
                add(Act::Desktop, Kind::Check, tr::INSTALLER_DESKTOP.t(), [28., 401., 220., 17.]);
                add(Act::Options, Kind::Link, tr::INSTALLER_OPTIONS.t(), [28., 460., 60., 18.]);
                add(Act::Cancel, Kind::Plain, tr::COMMON_CANCEL.t(), left);
                add(Act::Install, Kind::Primary, tr::INSTALLER_INSTALL.t(), right);
            }
            (Page::Welcome, true) => {
                add(Act::Erase, Kind::Check, tr::INSTALLER_ERASE.t(), [28., 401., 220., 17.]);
                add(Act::Cancel, Kind::Plain, tr::COMMON_CANCEL.t(), left);
                add(Act::Remove, Kind::Primary, tr::INSTALLER_UNINSTALL.t(), right);
            }
            (Page::Options, _) => {
                add(Act::Browse, Kind::Plain, tr::INSTALLER_BROWSE.t(), [626., 175., 104.5, 40.]);
                add(Act::StartMenu, Kind::Check, tr::INSTALLER_START_MENU.t(), [X, 258., 230., 17.]);
                add(Act::Back, Kind::Plain, tr::COMMON_BACK.t(), left);
                add(Act::Install, Kind::Primary, tr::INSTALLER_INSTALL.t(), right);
            }
            (Page::Working, _) => add(Act::Cancel, Kind::Plain, tr::COMMON_CANCEL.t(), right),
            (Page::Done, false) => {
                add(Act::Close, Kind::Plain, tr::COMMON_CLOSE.t(), left);
                add(Act::Launch, Kind::Primary, tr::INSTALLER_LAUNCH.t(), right);
            }
            (Page::Done, true) => add(Act::Close, Kind::Primary, tr::COMMON_CLOSE.t(), right),
            (Page::Failed(..), un) => {
                if !un {
                    add(Act::Options, Kind::Link, tr::INSTALLER_OPTIONS.t(), [28., 460., 51., 18.]);
                }
                add(Act::Close, Kind::Plain, tr::COMMON_CLOSE.t(), left);
                add(Act::Retry, Kind::Primary, tr::COMMON_RETRY.t(), right);
            }
        }
        add(Act::Minimize, Kind::Icon, "", [660., 11., 34., 30.]);
        add(Act::Close, Kind::Icon, "", [715., 11., 34., 30.]);
        // Pendant une désinstallation, il n'y a plus rien à annuler.
        if page == Page::Working {
            (self.target, self.shown, self.step) = (0., 0., tr::INSTALLER_STEP_PREPARE.t());
        }
        self.page = page;
        (self.hover, self.down, self.focus) = (None, None, None);
        self.enter = 0.;
        self.mark_all();
    }

    pub fn mark_all(&mut self) {
        self.dirty = vec![[0., 0., fond::W, fond::H]];
    }
    fn mark(&mut self, r: [f32; 4]) {
        if !self.dirty.contains(&r) {
            self.dirty.push(r);
        }
    }
    pub fn is_dirty(&self) -> bool {
        !self.dirty.is_empty()
    }

    /// Reprend les choix de l'installation en place.
    pub fn set_links(&mut self, desktop: bool, start_menu: bool) {
        (self.desktop, self.start_menu) = (desktop, start_menu);
        (self.ticks[0], self.ticks[1]) = (desktop as u8 as f32, start_menu as u8 as f32);
    }

    pub fn set_folder(&mut self, f: String) {
        self.facts.folder = f;
        self.mark_all();
    }
    const BAR: [f32; 4] = [X, 221., 420., 10.];

    /// Progression réelle, entre 0 et 1.
    pub fn set_progress(&mut self, p: f32, step: &'static str) {
        self.target = p.clamp(self.target, 1.);
        self.step = step;
        self.mark([X - 4., 180., 430., 90.]);
    }
    /// Une fois les fichiers en place, il est trop tard pour annuler.
    pub fn lock(&mut self) {
        if let Some(c) = self.controls.iter_mut().find(|c| c.act == Act::Cancel) {
            c.enabled = false;
            let r = grow(c.r, 6.);
            self.mark(r);
        }
    }

    fn hit(&self, x: f32, y: f32) -> Option<usize> {
        self.controls.iter().position(|c| c.enabled && x >= c.r[0] - 2. && x < c.r[0] + c.r[2] + 2. && y >= c.r[1] - 2. && y < c.r[1] + c.r[3] + 2.)
    }
    pub fn is_drag_zone(&self, x: f32, y: f32) -> bool {
        y < fond::TITLE_H && self.hit(x, y).is_none()
    }
    /// Vrai si l'élément survolé change.
    pub fn pointer_move(&mut self, x: f32, y: f32) -> bool {
        let h = self.hit(x, y);
        std::mem::replace(&mut self.hover, h) != h
    }
    pub fn pointer_leave(&mut self) -> bool {
        self.hover.take().is_some()
    }
    /// La souris est sur un élément à cliquer.
    pub fn over(&self) -> bool {
        self.hover.is_some()
    }
    pub fn pointer_down(&mut self, x: f32, y: f32) {
        self.hover = self.hit(x, y);
        self.down = self.hover;
        self.focus = None;
    }
    pub fn pointer_up(&mut self, x: f32, y: f32) -> Option<Act> {
        let d = self.down.take()?;
        if self.hit(x, y) == Some(d) { self.press(d) } else { None }
    }
    /// Les cases changent ici, le reste est rendu à la fenêtre.
    fn press(&mut self, i: usize) -> Option<Act> {
        let act = self.controls.get(i).filter(|c| c.enabled)?.act;
        match act {
            Act::Desktop => self.desktop = !self.desktop,
            Act::StartMenu => self.start_menu = !self.start_menu,
            Act::Erase => self.erase = !self.erase,
            _ => return Some(act),
        }
        None
    }

    pub fn tab(&mut self, back: bool) {
        let n = self.controls.len();
        let mut i = self.focus.unwrap_or(if back { 0 } else { n - 1 });
        for _ in 0..n {
            i = if back { (i + n - 1) % n } else { (i + 1) % n };
            if self.controls[i].enabled {
                self.focus = Some(i);
                return;
            }
        }
    }
    /// Entrée : le bouton choisi au clavier, sinon le bouton principal.
    pub fn enter(&mut self) -> Option<Act> {
        let i = self
            .focus
            .filter(|&i| self.controls[i].kind != Kind::Check)
            .or_else(|| self.controls.iter().position(|c| c.kind == Kind::Primary))?;
        self.press(i)
    }
    pub fn space(&mut self) -> Option<Act> {
        self.press(self.focus?)
    }
    pub fn escape(&self) -> Act {
        match self.page {
            Page::Options => Act::Back,
            Page::Welcome | Page::Working => Act::Cancel,
            _ => Act::Close,
        }
    }

    /// Avance les animations, toutes sous 200 ms. Faux quand plus rien ne bouge.
    pub fn tick(&mut self, dt: f32) -> bool {
        let dt = if self.motion { dt.min(0.05) } else { 10. };
        let mut busy = false;
        let mut zones = Vec::new();
        for (i, c) in self.controls.iter_mut().enumerate() {
            let on = |b: bool| b as u8 as f32;
            let over = self.hover == Some(i) && c.enabled;
            let mut m = chase(&mut c.hover, on(over), dt / 0.12);
            m |= chase(&mut c.press, on(over && self.down == Some(i)), dt / 0.08);
            m |= chase(&mut c.focus, on(self.focus == Some(i)), dt / 0.1);
            if m {
                zones.push(grow(c.r, 8.));
            }
            busy |= m;
        }
        for (i, to) in [self.desktop, self.start_menu, self.erase].into_iter().enumerate() {
            if chase(&mut self.ticks[i], to as u8 as f32, dt / 0.12) {
                busy = true;
                zones.extend(self.controls.iter().filter(|c| c.kind == Kind::Check).map(|c| grow(c.r, 8.)));
            }
        }
        if chase(&mut self.enter, 1., dt / 0.16) {
            busy = true;
            zones.push([282., 50., 484., 382.]);
            zones.push([20., 392., 480., 34.]);
            zones.push([20., 436., 738., 60.]);
        }
        if chase(&mut self.shown, self.target, dt / 0.15) {
            busy = true;
            zones.push([X - 4., 180., 430., 90.]);
        }
        zones.into_iter().for_each(|z| self.mark(z));
        busy
    }

    /// Redessine les zones qui ont changé, à partir du fond gardé de côté.
    pub fn draw_changes(&mut self, base: &[u32], buf: &mut [u32], w: i32, h: i32, s: f32, fonts: &Fonts) -> Vec<[i32; 4]> {
        let mut out = Vec::new();
        for r in std::mem::take(&mut self.dirty) {
            let p = Canvas::pixels(r, s, w, h);
            if p[0] >= p[2] || p[1] >= p[3] {
                continue;
            }
            for y in p[1]..p[3] {
                let (a, b) = ((y * w + p[0]) as usize, (y * w + p[2]) as usize);
                buf[a..b].copy_from_slice(&base[a..b]);
            }
            let mut c = Canvas::new(buf, w, h, s, fonts);
            c.set_region(r);
            self.draw(&mut c);
            out.push(p);
        }
        out
    }

    fn draw(&self, c: &mut Canvas) {
        let t = 1. - (1. - self.enter).powi(2);
        c.opacity = t;
        if c.touches([282., 50., 484., 382.]) {
            self.draw_page(c);
        }
        for k in &self.controls {
            if c.touches(grow(k.r, 12.)) {
                c.opacity = if k.kind == Kind::Icon { 1. } else { t };
                self.draw_control(c, k);
            }
        }
        c.opacity = 1.;
    }

    fn heading(c: &mut Canvas, t: &str) {
        // Un titre plus long dans une autre langue rapetisse au lieu de déborder.
        let size = 28.6 * (418. / c.measure(t, 28.6, Bold)).min(1.);
        c.text(t, X, 131.8, size, Bold, 0x000A0E, 0.25);
        label(c, t, X, 130.8, size, Bold, WHITE, if size < 28.6 { 0. } else { 0.0061 });
    }
    /// Texte courant coupé à la largeur de la colonne. Renvoie la ligne suivante.
    fn body(c: &mut Canvas, t: &str, y: f32) -> f32 {
        let mut y = y;
        for l in c.fonts.wrap(t, 14.45, Regular, 420.) {
            c.text(&l, X, y, 14.45, Regular, SOFT, 1.);
            y += 20.;
        }
        y
    }
    fn card(c: &mut Canvas, y: f32, title: &str, text: &str) {
        let r = [X, y, 420., 61.75];
        shadow(c, [X, y + 3., 420., 62.], 12., 9., 0.3);
        slope(c, r, 12.5, 0x286F73, 0x24646A, 1.);
        slope(c, grow(r, -1.), 11.5, 0x022B30, 0x032D33, 0.96);
        c.ring(X + 39.5, y + 31.1, 13.9, 2.5, CYAN, 1.);
        c.rrect(X + 38.4, y + 24., 2.5, 2.8, 1.25, CYAN, 1.);
        c.rrect(X + 38.4, y + 28.8, 2.5, 10., 1.25, CYAN, 1.);
        label(c, title, X + 78.7, y + 27., 14., Medium, WHITE, 0.003);
        label(c, text, X + 78.7, y + 45.7, 12.75, Regular, DIM, -0.0035);
    }

    fn draw_page(&self, c: &mut Canvas) {
        let f = &self.facts;
        match (&self.page, f.uninstall) {
            (Page::Welcome, false) => {
                Self::heading(c, tr::INSTALLER_WELCOME.t());
                c.spacing = -0.026;
                c.text("Calco", X, 181.8, 52.4, Word, 0x000A0E, 0.25);
                c.text("Calco", X, 180.8, 52.4, Word, ORANGE, 1.);
                c.spacing = 0.;
                match &f.previous {
                    Some(v) if *v == f.version => {
                        Self::body(c, tr::INSTALLER_SAME.t(), 216.9);
                        Self::body(c, tr::INSTALLER_SAME_NEXT.t(), 236.9);
                    }
                    Some(v) => {
                        Self::body(c, &tr::INSTALLER_REPLACE.with(&[("old", v), ("new", &f.version)]), 216.9);
                        Self::body(c, tr::INSTALLER_SETTINGS_KEPT.t(), 236.9);
                    }
                    None => {
                        Self::body(c, tr::INSTALLER_INTRO.t(), 216.9);
                        Self::body(c, tr::INSTALLER_INTRO_NEXT.t(), 236.9);
                    }
                }
                Self::card(c, 273.4, tr::INSTALLER_CARD_TITLE.t(), tr::INSTALLER_CARD_TEXT.t());
            }
            (Page::Welcome, true) => {
                Self::heading(c, tr::INSTALLER_REMOVE_HEADING.t());
                Self::body(c, tr::INSTALLER_REMOVE_TEXT.t(), 164.);
                Self::card(c, 273.4, tr::INSTALLER_REMOVE_CARD_TITLE.t(), tr::INSTALLER_REMOVE_CARD_TEXT.t());
            }
            (Page::Options, _) => {
                Self::heading(c, tr::INSTALLER_OPTIONS.t());
                c.text(tr::INSTALLER_FOLDER.t(), X, 167., 13., Medium, DIM, 1.);
                let r = [X, 175., 306., 40.];
                slope(c, r, 11., 0x235F64, 0x1F5C62, 1.);
                slope(c, grow(r, -1.), 10., 0x01242A, 0x01282E, 1.);
                let path = shorten(c, &f.folder, 13.5, 282.);
                c.text(&path, X + 12., 199.6, 13.5, Regular, WHITE, 1.);
                c.text(tr::INSTALLER_NO_ADMIN.t(), X, 235., 12.75, Regular, DIM, 1.);
            }
            (Page::Working, _) => {
                Self::heading(c, if f.uninstall { tr::INSTALLER_UNINSTALLING.t() } else { tr::INSTALLER_INSTALLING.t() });
                c.text(self.step, X, 204., 14.45, Regular, SOFT, 1.);
                c.text_right(&format!("{} %", (self.shown * 100.) as u32), X + 420., 204., 14.45, Medium, SOFT, 1.);
                let r = Self::BAR;
                c.rrect(r[0], r[1], r[2], r[3], 5., 0x01242A, 1.);
                c.rrect(r[0], r[1], r[2], r[3], 5., CYAN, 0.1);
                if self.shown > 0. {
                    let w = (r[2] * self.shown).max(10.);
                    slope(c, [r[0], r[1], w, r[3]], 5., 0xFE9A3C, 0xFD8026, 1.);
                }
            }
            (Page::Done, false) => {
                Self::heading(c, tr::INSTALLER_DONE.t());
                let place = match (self.start_menu, self.desktop) {
                    (true, true) => tr::INSTALLER_FIND_BOTH.t(),
                    (true, false) => tr::INSTALLER_FIND_START.t(),
                    (false, true) => tr::INSTALLER_FIND_DESKTOP.t(),
                    (false, false) => tr::INSTALLER_FIND_FOLDER.t(),
                };
                Self::body(c, place, 164.);
                Self::card(c, 273.4, &tr::INSTALLER_VERSION.with(&[("version", &f.version)]), tr::INSTALLER_UPDATES.t());
            }
            (Page::Done, true) => {
                Self::heading(c, tr::INSTALLER_REMOVED.t());
                Self::body(c, if self.erase { tr::INSTALLER_SETTINGS_ERASED.t() } else { tr::INSTALLER_SETTINGS_KEPT.t() }, 164.);
            }
            (Page::Failed(why, safe), un) => {
                Self::heading(c, if un { tr::INSTALLER_REMOVE_FAILED.t() } else { tr::INSTALLER_FAILED.t() });
                Self::body(c, why, 164.);
                if *safe {
                    Self::card(c, 273.4, tr::INSTALLER_SAFE_TITLE.t(), tr::INSTALLER_SAFE_TEXT.t());
                }
            }
        }
    }

    fn draw_control(&self, c: &mut Canvas, k: &Control) {
        let [x, y, w, h] = k.r;
        let (cx, cy) = (x + w / 2., y + h / 2.);
        let push = k.press * 0.8;
        if k.focus > 0. {
            // Anneau du clavier, bien visible.
            let r = grow(k.r, if k.kind == Kind::Check || k.kind == Kind::Link { 5. } else { 3.5 });
            let radius = if matches!(k.kind, Kind::Primary | Kind::Plain) { 15. } else { 8. };
            let d = boxed(r, radius);
            c.shade(r, move |x, y| (d(x, y) + 1.).abs() - 1., |_, _| (CYAN, k.focus));
        }
        match k.kind {
            Kind::Icon => {
                let danger = k.act == Act::Close;
                let back = if danger { 0xC93A32 } else { WHITE };
                c.rrect(x, y, w, h, 8., back, k.hover * if danger { 0.9 } else { 0.12 } + k.press * 0.1);
                if danger {
                    c.line((cx - 5.9, cy - 5.9), (cx + 5.9, cy + 5.9), 1.6, WHITE, 1.);
                    c.line((cx + 5.9, cy - 5.9), (cx - 5.9, cy + 5.9), 1.6, WHITE, 1.);
                } else {
                    c.line((cx - 6.2, cy), (cx + 6.2, cy), 1.6, WHITE, 1.);
                }
            }
            Kind::Primary => {
                shadow(c, [x, y + 2., w, h], 12., 5., 0.42);
                let (light, dark) = (0.18 * k.hover, 0.16 * k.press);
                let tone = |a| mix(mix(a, 0xFFFFFF, light), 0x7A3000, dark);
                slope(c, k.r, 12.5, tone(0xFDAE50), tone(0xF38A2C), 1.);
                slope(c, [x + 0.5, y + 1., w - 1., h - 2.], 12., tone(0xFE8A2E), tone(0xFD7F27), 1.);
                c.text_center(k.label, cx, cy + 5.3 + push, 15.75, Bold, 0x140A05, 1.);
            }
            Kind::Plain => {
                let a = if k.enabled { 1. } else { 0.4 };
                slope(c, k.r, 12.5, mix(EDGE, CYAN, k.hover * 0.45), mix(EDGE, CYAN, k.hover * 0.45), a);
                let fill = mix(mix(0x022C32, 0x0B4A50, k.hover), 0x01191D, k.press * 0.6);
                slope(c, grow(k.r, -1.), 11.5, fill, fill, 1.);
                c.text_center(k.label, cx, cy + 5.1 + push, 14.85, Medium, WHITE, a);
            }
            Kind::Link => {
                let color = mix(mix(CYAN, 0xFFFFFF, k.hover * 0.6), ORANGE, k.press);
                c.text(k.label, x, y + 14., 14., Regular, color, 1.);
                let lw = c.measure(k.label, 14., Regular);
                c.rrect(x, y + 16.4, lw, 1., 0., color, 0.85);
            }
            Kind::Check => {
                let t = self.ticks[match k.act {
                    Act::Desktop => 0,
                    Act::StartMenu => 1,
                    _ => 2,
                }];
                let b = [x, y, 17., 17.];
                let line = mix(mix(0x3C8A90, CYAN, k.hover), 0x2AA0FA, t);
                slope(c, b, 3.4, line, mix(line, 0x000A0E, 0.12), 1.);
                let fill = mix(mix(0x01242A, BLUE, t), 0xFFFFFF, k.hover * 0.1 + k.press * 0.1);
                c.rrect(x + 0.9, y + 0.9, 15.2, 15.2, 2.7, fill, 1.);
                if t > 0. {
                    c.polyline(&[(x + 4.2, y + 8.9), (x + 7.2, y + 11.9), (x + 12.8, y + 5.6)], 1.9, WHITE, t);
                }
                c.text(k.label, x + 28., y + 13., 13.5, Regular, mix(0xE8EEEC, 0xFFFFFF, k.hover), 1.);
            }
        }
    }
}

/// Garde le début et la fin d'un chemin trop long.
fn shorten(c: &Canvas, t: &str, size: f32, room: f32) -> String {
    let all: Vec<char> = t.chars().collect();
    let mut keep = all.len();
    let mut out = t.to_string();
    while c.measure(&out, size, Regular) > room && keep > 8 {
        keep -= 1;
        let head = keep / 3;
        out = all[..head].iter().chain(&['…']).chain(&all[all.len() - (keep - head)..]).collect();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use calco_core::canvas::journal;
    use calco_core::langue::{self, ALL};

    /// Chaque écran dans une langue : textes dessinés, avec leur place.
    fn screens(language: usize) -> Vec<(String, String, f32, f32, f32)> {
        langue::set(language);
        let fonts = crate::fonts();
        let (w, h) = (fond::W as i32, fond::H as i32);
        let mut buf = vec![0; (w * h) as usize];
        let mut out = Vec::new();
        let folder = r"C:\Users\Lucas\AppData\Local\Programs\Calco";
        for uninstall in [false, true] {
            for previous in [None, Some("1.2.0"), Some("1.4.0")] {
                let facts = Facts { uninstall, version: "1.4.0".into(), previous: previous.map(Into::into), folder: folder.into() };
                let mut pages = vec![Page::Welcome, Page::Options, Page::Working, Page::Done];
                for e in [
                    tr::INSTALLER_ERROR_ACCESS.t().to_string(), tr::INSTALLER_ERROR_FULL.t().into(), tr::INSTALLER_ERROR_FOLDER.t().into(), tr::INSTALLER_ERROR_BUSY.t().into(),
                    tr::INSTALLER_ERROR_DAMAGED.t().into(), tr::INSTALLER_ERROR_REGISTER.t().into(), tr::INSTALLER_ERROR_OTHER.with(&[("code", "1234")]),
                ] {
                    pages.push(Page::Failed(e, true));
                }
                for page in pages {
                    for choice in 0..4 {
                        let mut s = Screen::new(facts.clone());
                        s.show(page.clone());
                        s.set_links(choice & 1 == 0, choice & 2 == 0);
                        s.erase = choice & 1 == 1;
                        if page == Page::Working {
                            let steps = [&tr::INSTALLER_STEP_PREPARE, &tr::INSTALLER_STEP_COPY, &tr::INSTALLER_STEP_PLACE, &tr::INSTALLER_STEP_SHORTCUTS];
                            s.set_progress(1., steps[choice].t());
                        }
                        while s.tick(0.05) {}
                        journal::take();
                        backdrop(&mut buf, w, h, 1., &fonts, uninstall);
                        s.draw(&mut Canvas::new(&mut buf, w, h, 1., &fonts));
                        let texts = journal::take();
                        for (i, a) in texts.iter().enumerate() {
                            for b in &texts[i + 1..] {
                                let touch = (a.3 - b.3).abs() < 9. && a.1 < b.2 && b.1 < a.2;
                                assert!(!touch || a.0 == b.0, "{} · {page:?} : « {} » touche « {} »", ALL[language].code, a.0, b.0);
                            }
                        }
                        out.extend(texts.into_iter().map(|(t, l, r, y)| (format!("{page:?}"), t, l, r, y)));
                        out.push((String::new(), s.title().into(), 100., 100., 0.));
                    }
                }
            }
        }
        out
    }

    /// Rien n'est en dur, rien ne déborde de la colonne ou des boutons.
    #[test]
    fn textes_de_chaque_ecran() {
        let french: std::collections::HashSet<String> = screens(0).into_iter().map(|t| t.1).collect();
        for (n, l) in ALL.iter().enumerate() {
            for (page, t, left, right, y) in screens(n) {
                let code = l.code;
                // Colonne de gauche, bouton de gauche, bouton de droite, colonne de droite.
                let limit = if y > 436. { if left < 200. { 96. } else if left < 615. { 606. } else { 744. } } else if left < 200. && y > 60. && y < 380. { 256. } else { 732. };
                assert!(left > 20. && right <= limit, "{code} · {page} : « {t} » déborde, {left} à {right}, limite {limit}");
                let letters = t.chars().filter(|c| c.is_alphabetic()).count();
                if n > 0 && letters > 2 && french.contains(&t) {
                    let known = ["Calco", "Options", "Version 1.4.0"].contains(&t.as_str()) || t.contains(r"C:\Users");
                    assert!(known, "{code} · {page} : « {t} » est en dur");
                }
            }
        }
    }
}
