//! Interface : disposition, états, animations et rendu. Indépendant de Windows.
use crate::canvas::{Canvas, Fonts, Weight, mix};
use crate::engine::{self, Editor, Val};
use crate::theme::{COUNT, DEFAULT_DARK, DEFAULT_LIGHT, NAMES, Palette, THEMES, is_light};
use crate::langue::{self, tr};
use crate::notes::{self, Release};
use notes_view::{Modal, Sheet};
use settings::Settings;
use std::cell::Cell;
use Weight::{Medium, Regular};

#[path = "ui/notes.rs"]
mod notes_view;
mod settings;

pub const W: f32 = 340.0;
pub const H: f32 = 580.0;
const RADIUS: f32 = 14.0;
const PAD: f32 = 14.0;
const PANEL_Y: f32 = 198.0;
/// Haut des paramètres : ils prennent toute la fenêtre sous la barre.
const SETTINGS_Y: f32 = 46.0;
/// Hauteur de l'en-tête d'un panneau.
const HEAD: f32 = 48.0;
const DISPLAY: [f32; 4] = [0.0, 44.0, W, PANEL_Y - 44.0];
const ICONS: [f32; 4] = [0.0, 0.0, W, 48.0];
const FULL: [f32; 4] = [0.0, 0.0, W, H];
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
    Settings,
    /// Flèche de retour d'un panneau.
    Return,
    Follow,
    Animations,
    Auto,
    Check,
    /// Historique des mises à jour.
    Notes,
    /// Choix de la langue.
    Languages,
    Language(usize),
    FollowLanguage,
    /// Bouton « J'ai compris » de la fenêtre des nouveautés.
    Understood,
    /// Sa croix.
    Dismiss,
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
    /// Chercher une nouvelle version.
    Check,
    /// Garder les réglages pour la prochaine fois.
    Save,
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

/// Réglages gardés entre deux ouvertures.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Prefs {
    pub theme: usize,
    /// Suivre le mode clair ou sombre de Windows.
    pub follow: bool,
    pub dark: usize,
    pub light: usize,
    pub animations: bool,
    /// Chercher une version au lancement.
    pub auto: bool,
    /// Suivre la langue de Windows.
    pub language_auto: bool,
    /// Langue choisie : son numéro dans Windows, qui ne change jamais. 0 : aucune.
    pub language: u16,
}

impl Default for Prefs {
    fn default() -> Self {
        Self { theme: 0, follow: false, dark: DEFAULT_DARK, light: DEFAULT_LIGHT, animations: true, auto: true, language_auto: true, language: 0 }
    }
}

/// Où en est la mise à jour.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Phase {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Offline,
    /// GitHub répond mal.
    Unreachable,
    /// Une version est prête à installer.
    Ready,
    /// Téléchargement, en pour cent.
    Downloading(u8),
    Installing,
    Failed,
}

/// La nouvelle version et ses nouveautés dans chaque langue, puis coupées en lignes. Vrai : début d'un point.
struct News {
    version: String,
    notes: Vec<(String, String)>,
    lines: Vec<(bool, String)>,
}

impl News {
    /// Prépare les lignes dans la langue actuelle, ou en français si cette version n'est pas traduite.
    fn write(&mut self) {
        let code = langue::language().code;
        let code = if self.notes.iter().any(|n| n.0 == code) { code } else { "fr" };
        let fonts = Fonts::load();
        self.lines.clear();
        for (_, n) in self.notes.iter().filter(|n| n.0 == code).take(20) {
            let text = n.trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | '*' | ' '));
            for (i, l) in fonts.wrap(text, settings::NOTE, Regular, settings::NOTE_W).into_iter().enumerate() {
                self.lines.push((i == 0, l));
            }
        }
    }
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
    Settings,
    Notes,
    Languages,
}

pub struct Ui {
    pub ed: Editor,
    keys: Vec<Key>,
    history: Vec<(String, Val)>,
    main: String,
    top: String,
    note: String,
    error: Option<engine::Error>,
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
    prefs: Prefs,
    /// Langue de Windows, et séparateurs du pays : langue concernée, décimale, milliers.
    system_language: u16,
    region: (u16, String, String),
    /// Windows est en mode clair.
    system_light: bool,
    /// Windows autorise les animations.
    system_motion: bool,
    from: Palette,
    to: usize,
    pal_t: f32,
    panel: f32,
    panel_open: bool,
    kind: Panel,
    /// Temps depuis l'ouverture du panneau, pour l'arrivée des lignes une par une.
    panel_t: f32,
    chosen: [f32; COUNT],
    card_hover: [f32; COUNT],
    follow_t: f32,
    follow_hover: f32,
    /// Existe seulement quand les paramètres sont ouverts.
    settings: Option<Box<Settings>>,
    /// Toutes les versions, quand leur historique est ouvert.
    sheet: Option<Box<Sheet>>,
    /// Fenêtre des nouveautés, après une mise à jour.
    modal: Option<Box<Modal>>,
    /// Le choix du thème a été ouvert depuis les paramètres.
    from_settings: bool,
    scroll: f32,
    scroll_to: f32,
    item_hover: Option<usize>,
    hover: Option<Act>,
    down: Option<Act>,
    pinned: bool,
    phase: Phase,
    news: Option<Box<News>>,
    /// Faux pour la version sans installation, qui ne se met pas à jour.
    can_update: bool,
    /// Dernière vérification : année, mois, jour, heure, minute.
    checked: Option<[u16; 5]>,
    /// Apparition du bouton de mise à jour.
    pill: f32,
    pill_hover: f32,
    /// Zones à redessiner.
    dirty: [[f32; 4]; 16],
    dirty_n: usize,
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

fn grow(r: [f32; 4], m: f32) -> [f32; 4] {
    [r[0] - m, r[1] - m, r[2] + 2.0 * m, r[3] + 2.0 * m]
}
/// Force de la vague sur une touche, `t` secondes après le signe égal.
fn wave_on(k: &Key, eq: (f32, f32), t: f32) -> f32 {
    let far = ((k.r[0] + k.r[2] / 2.0 - eq.0).powi(2) + (k.r[1] + k.r[3] / 2.0 - eq.1).powi(2)).sqrt();
    let near = 1.0 - (far - t / WAVE * 480.0).abs() / 70.0;
    near.max(0.0) * (1.0 - t / WAVE)
}
fn union(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let (x, y) = (a[0].min(b[0]), a[1].min(b[1]));
    [x, y, (a[0] + a[2]).max(b[0] + b[2]) - x, (a[1] + a[3]).max(b[1] + b[3]) - y]
}
fn overlap(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] <= b[0] + b[2] && b[0] <= a[0] + a[2] && a[1] <= b[1] + b[3] && b[1] <= a[1] + a[3]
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
        add(Act::Settings, [118.0, 8.0, 34.0, 30.0], Style::Icon);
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
            error: None,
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
            prefs: Prefs::default(),
            system_language: 0,
            region: Default::default(),
            system_light: false,
            system_motion: true,
            from: THEMES[0],
            to: 0,
            pal_t: 1.0,
            panel: 0.0,
            panel_open: false,
            kind: Panel::History,
            panel_t: 9.0,
            chosen: std::array::from_fn(|i| (i == 0) as u8 as f32),
            card_hover: [0.0; COUNT],
            follow_t: 0.0,
            follow_hover: 0.0,
            settings: None,
            sheet: None,
            modal: None,
            from_settings: false,
            scroll: 0.0,
            scroll_to: 0.0,
            item_hover: None,
            hover: None,
            down: None,
            pinned: false,
            phase: Phase::Idle,
            news: None,
            can_update: false,
            checked: None,
            pill: 0.0,
            pill_hover: 0.0,
            dirty: [FULL; 16],
            dirty_n: 1,
        }
    }

    /// Demande de redessiner une zone. Deux zones qui se touchent n'en font qu'une.
    fn mark(&mut self, mut r: [f32; 4]) {
        let mut i = 0;
        while i < self.dirty_n {
            if overlap(self.dirty[i], r) {
                r = union(self.dirty[i], r);
                self.dirty_n -= 1;
                self.dirty[i] = self.dirty[self.dirty_n];
                i = 0;
            } else {
                i += 1;
            }
        }
        if self.dirty_n == self.dirty.len() {
            self.dirty_n -= 1;
            r = union(self.dirty[self.dirty_n], r);
            return self.mark(r);
        }
        self.dirty[self.dirty_n] = r;
        self.dirty_n += 1;
    }
    pub fn mark_all(&mut self) {
        self.dirty_n = 1;
        self.dirty[0] = FULL;
    }

    /// Marque les touches éclairées par la vague.
    fn mark_wave(&mut self) {
        let eq = self.eq_center();
        for i in 0..self.keys.len() {
            let k = &self.keys[i];
            if k.style != Style::Icon && wave_on(k, eq, self.wave) > 0.0 {
                let r = grow(k.r, 3.5);
                self.mark(r);
            }
        }
    }
    fn eq_center(&self) -> (f32, f32) {
        self.keys.last().map_or((W, H), |k| (k.r[0] + k.r[2] / 2.0, k.r[1] + k.r[3] / 2.0))
    }
    /// Haut du panneau ouvert.
    fn top(&self) -> f32 {
        if matches!(self.kind, Panel::Settings | Panel::Notes | Panel::Languages) { SETTINGS_Y } else { PANEL_Y }
    }
    fn list_y(&self) -> f32 {
        self.top() + HEAD
    }
    fn panel_rect(&self) -> [f32; 4] {
        [0.0, self.top(), W, H - self.top()]
    }
    fn list_h(&self) -> f32 {
        H - self.list_y() - 8.0
    }
    fn content_h(&self) -> f32 {
        match self.kind {
            Panel::History => self.history.len() as f32 * ITEM_H,
            Panel::Themes => 62.0 + COUNT.div_ceil(2) as f32 * 80.0,
            Panel::Settings => self.settings_rows().2,
            Panel::Notes => self.sheet.as_ref().map_or(0.0, |s| s.h),
            Panel::Languages => langue::COUNT as f32 * settings::ROW + 8.0,
        }
    }
    fn max_scroll(&self) -> f32 {
        (self.content_h() - self.list_h()).max(0.0)
    }
    fn forget_rect() -> [f32; 4] {
        [W - PAD - 66.0, PANEL_Y + 8.0, 70.0, 32.0]
    }
    fn return_rect(&self) -> Option<[f32; 4]> {
        let arrow = matches!(self.kind, Panel::Settings | Panel::Notes | Panel::Languages) || (self.kind == Panel::Themes && self.from_settings);
        arrow.then(|| [PAD - 4.0, self.top() + 9.0, 34.0, 30.0])
    }

    fn motion(&self) -> bool {
        self.prefs.animations && self.system_motion
    }
    pub fn set_system_motion(&mut self, on: bool) {
        self.system_motion = on;
    }

    pub fn prefs(&self) -> Prefs {
        self.prefs
    }
    /// Reprend les réglages gardés, sans animation. Un numéro inconnu redevient le thème de base.
    pub fn set_prefs(&mut self, p: Prefs, system_light: bool) {
        let ok = |i: usize, d: usize| if i < COUNT { i } else { d };
        self.prefs = Prefs { theme: ok(p.theme, 0), dark: ok(p.dark, DEFAULT_DARK), light: ok(p.light, DEFAULT_LIGHT), ..p };
        self.system_light = system_light;
        self.to = self.wanted();
        self.from = THEMES[self.to];
        self.pal_t = 1.0;
        self.chosen = std::array::from_fn(|i| (i == self.to) as u8 as f32);
        self.follow_t = self.prefs.follow as u8 as f32;
        self.speak();
        self.mark_all();
    }
    /// Langue de Windows et séparateurs de nombres du pays, avec la langue de ce pays.
    pub fn set_system_language(&mut self, windows: u16, region: (u16, String, String)) {
        (self.system_language, self.region) = (windows, region);
        self.speak();
    }
    /// Passe à la langue voulue par les réglages. Tout le texte suit tout de suite.
    fn speak(&mut self) {
        let chosen = Some(self.prefs.language).filter(|_| !self.prefs.language_auto).and_then(langue::find);
        langue::set(chosen.unwrap_or_else(|| langue::from_windows(self.system_language)));
        // Un Mexicain et un Espagnol lisent la même langue, mais pas les mêmes nombres.
        if self.region.0 & 0x3ff == langue::language().windows_id {
            langue::set_numbers(&self.region.1, &self.region.2);
        }
        if let Some(n) = &mut self.news {
            n.write();
        }
        self.scroll_to = self.scroll_to.min(self.max_scroll());
        self.mark_all();
    }
    /// Windows vient de passer en clair ou en sombre.
    pub fn set_system_light(&mut self, light: bool) {
        self.system_light = light;
        self.go_to_theme();
    }
    fn wanted(&self) -> usize {
        match (self.prefs.follow, self.system_light) {
            (false, _) => self.prefs.theme,
            (true, true) => self.prefs.light,
            (true, false) => self.prefs.dark,
        }
    }
    /// Passe en fondu au thème voulu par les réglages.
    fn go_to_theme(&mut self) {
        let to = self.wanted();
        if to != self.to {
            self.from = self.palette();
            self.to = to;
            self.pal_t = 0.0;
            self.mark_all();
        }
    }
    fn palette(&self) -> Palette {
        self.from.blend(&THEMES[self.to], ease(self.pal_t))
    }
    /// Place d'une carte dans la liste, avant défilement.
    fn card(i: usize) -> [f32; 4] {
        let w = (W - 2.0 * PAD - 8.0) / 2.0;
        [PAD + (i % 2) as f32 * (w + 8.0), 62.0 + (i / 2) as f32 * 80.0, w, 72.0]
    }
    const FOLLOW: [f32; 4] = [PAD, 2.0, W - 2.0 * PAD, 50.0];
    /// Passe de la liste à la fenêtre.
    fn placed(&self, r: [f32; 4]) -> [f32; 4] {
        [r[0], r[1] + self.list_y() - self.scroll, r[2], r[3]]
    }

    pub fn set_can_update(&mut self, yes: bool) {
        self.can_update = yes;
    }
    pub fn set_checked(&mut self, when: Option<[u16; 5]>) {
        self.checked = when;
        self.mark_panel();
    }
    pub fn phase(&self) -> Phase {
        self.phase
    }
    pub fn set_phase(&mut self, p: Phase) {
        self.phase = p;
        self.scroll_to = self.scroll_to.min(self.max_scroll());
        self.mark(grow(Self::pill_rect(), 14.0));
        self.mark_panel();
    }
    /// Garde la nouvelle version et ses nouveautés : code de langue et texte.
    pub fn set_news(&mut self, version: &str, notes: Vec<(String, String)>) {
        let mut news = News { version: version.into(), notes, lines: Vec::new() };
        news.write();
        self.news = Some(Box::new(news));
        self.set_phase(Phase::Ready);
    }
    /// Montre les nouveautés au dessus de Calco. Sans note, rien ne s'ouvre.
    pub fn show_notes(&mut self, news: &[Release]) {
        if !news.is_empty() {
            self.modal = Some(Box::new(Modal::new(news)));
            self.mark_all();
            self.set_hover(None);
            self.down = None;
        }
    }
    /// La fenêtre des nouveautés est ouverte.
    pub fn notes_open(&self) -> bool {
        self.modal.as_ref().is_some_and(|m| m.open)
    }
    pub fn forget_news(&mut self) {
        self.news = None;
    }
    fn mark_panel(&mut self) {
        if self.panel > 0.0 || self.panel_open {
            let r = self.panel_rect();
            self.mark(r);
        }
    }
    /// Le bouton du haut existe seulement quand une version est connue.
    fn pill_shown(&self) -> bool {
        self.news.is_some() && matches!(self.phase, Phase::Ready | Phase::Downloading(_) | Phase::Installing | Phase::Failed)
    }
    fn pill_rect() -> [f32; 4] {
        [156.0, 9.0, 102.0, 28.0]
    }

    /// Historique au format texte, pour le garder pendant une mise à jour.
    pub fn export_history(&self) -> String {
        self.history.iter().map(|(t, v)| format!("{}\t{t}\n", engine::store(*v))).collect()
    }
    pub fn import_history(&mut self, text: &str) {
        for l in text.lines().take(HISTORY_MAX) {
            if let Some((v, t)) = l.split_once('\t').and_then(|(v, t)| Some((engine::unstore(v)?, t))) {
                self.history.push((t.chars().take(400).collect(), v));
            }
        }
    }

    fn hit(&self, x: f32, y: f32) -> Option<Act> {
        if let Some(m) = self.modal.as_ref().filter(|m| m.open) {
            // Derrière la fenêtre des nouveautés, seuls Réduire et Fermer répondent.
            let bar = || self.keys.iter().find(|k| matches!(k.act, Act::Minimize | Act::Close) && inside(k.r, x, y)).map(|k| k.act);
            return m.hit(x, y).or_else(bar);
        }
        if self.pill_shown() && matches!(self.phase, Phase::Ready | Phase::Failed) && inside(Self::pill_rect(), x, y) {
            return Some(Act::Update);
        }
        let covered = self.panel_open && y >= self.top();
        if !covered {
            if let Some(k) = self.keys.iter().find(|k| inside(k.r, x, y)) {
                return Some(k.act);
            }
            return inside([PAD, 60.0, W - 2.0 * PAD, 130.0], x, y).then_some(Act::Copy);
        }
        if self.return_rect().is_some_and(|r| inside(r, x, y)) {
            return Some(Act::Return);
        }
        if self.kind == Panel::History && !self.history.is_empty() && inside(Self::forget_rect(), x, y) {
            return Some(Act::ForgetAll);
        }
        if y < self.list_y() || y >= H - 8.0 {
            return None;
        }
        let ly = y - self.list_y() + self.scroll;
        match self.kind {
            Panel::Themes if inside(Self::FOLLOW, x, ly) => Some(Act::Follow),
            Panel::Themes => (0..COUNT).find(|&i| inside(Self::card(i), x, ly)).map(Act::Theme),
            Panel::Settings => self.settings_rows().0.into_iter().flatten().find(|(_, r)| inside(*r, x, ly)).map(|(a, _)| a),
            Panel::Notes => None,
            Panel::Languages => (0..langue::COUNT).find(|&i| inside(Self::language_row(i), x, ly)).map(Act::Language),
            Panel::History => {
                let i = (ly / ITEM_H) as usize;
                (x > 8.0 && x < W - 8.0 && i < self.history.len()).then_some(Act::Item(i))
            }
        }
    }

    /// Vrai si le point sert à déplacer la fenêtre.
    pub fn is_drag_zone(&self, x: f32, y: f32) -> bool {
        if let Some(m) = self.modal.as_ref().filter(|m| m.open) {
            return y < 60.0 && self.hit(x, y).is_none() && !m.covers(x, y);
        }
        y < 60.0 && self.hit(x, y).is_none() && !(self.panel_open && y >= self.top())
    }

    /// Renvoie vrai si l'élément survolé a changé. Sinon, rien à redessiner.
    pub fn pointer_move(&mut self, x: f32, y: f32) -> bool {
        let h = self.hit(x, y);
        let changed = h != self.hover;
        if changed {
            self.set_hover(h);
        }
        changed
    }
    pub fn pointer_leave(&mut self) -> bool {
        let changed = self.hover.is_some();
        self.set_hover(None);
        changed
    }
    fn set_hover(&mut self, h: Option<Act>) {
        for a in [self.hover, h] {
            match a {
                Some(Act::Item(i)) => {
                    let y = self.list_y() + i as f32 * ITEM_H - self.scroll;
                    self.mark([0.0, y, W, ITEM_H]);
                }
                Some(Act::Language(i)) => self.mark(self.placed(Self::language_row(i))),
                Some(Act::ForgetAll) => self.mark(Self::forget_rect()),
                Some(Act::Return) => {
                    if let Some(r) = self.return_rect() {
                        self.mark(r);
                    }
                }
                _ => {}
            }
        }
        self.hover = h;
        self.item_hover = if let Some(Act::Item(i)) = h { Some(i) } else { None };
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
    pub fn wheel(&mut self, notches: f32) -> bool {
        if let Some(m) = self.modal.as_mut().filter(|m| m.open) {
            return m.scroll_by(-notches * 72.0);
        }
        let to = (self.scroll_to - notches * 72.0).clamp(0.0, self.max_scroll());
        let moves = self.panel_open && to != self.scroll_to;
        if moves {
            self.scroll_to = to;
        }
        moves
    }

    /// Échap ferme le panneau ouvert, puis efface le calcul.
    pub fn escape(&mut self) -> Effect {
        self.act(if self.notes_open() { Act::Understood } else if self.panel_open { Act::Return } else { Act::Clear })
    }

    fn open(&mut self, kind: Panel) {
        if self.kind != kind || !self.panel_open {
            self.mark_panel();
            // Un autre panneau repart du bas.
            if self.kind != kind {
                self.panel = 0.0;
            }
            self.kind = kind;
            self.panel_open = true;
            self.panel_t = 0.0;
            self.scroll = 0.0;
            self.scroll_to = 0.0;
            self.settings = (kind == Panel::Settings).then(|| Box::new(Settings::new(&self.prefs)));
            self.sheet = (kind == Panel::Notes).then(|| Box::new(Sheet::new(&notes::all(), W - 2.0 * PAD - 16.0, true)));
        }
        self.set_hover(None);
        self.mark_all();
    }
    fn close(&mut self) {
        self.panel_open = false;
        self.set_hover(None);
        self.mark(ICONS);
    }

    pub fn act(&mut self, a: Act) -> Effect {
        if self.notes_open() {
            match a {
                // Entrée ferme aussi la fenêtre.
                Act::Understood | Act::Dismiss | Act::Equals => {
                    if let Some(m) = &mut self.modal {
                        m.open = false;
                    }
                    self.set_hover(None);
                    return Effect::None;
                }
                Act::Minimize | Act::Close => {}
                _ => return Effect::None,
            }
        }
        if let Some(k) = self.keys.iter_mut().find(|k| k.act == a) {
            k.press = 1.0;
            k.ripple = 0.0;
            k.at = (k.r[0] + k.r[2] / 2.0, k.r[1] + k.r[3] / 2.0);
        }
        if self.copied > 0.0 {
            self.copied = 0.0;
            self.mark(DISPLAY);
        }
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
                    self.close();
                }
            }
            Act::Understood | Act::Dismiss => return Effect::None,
            Act::History | Act::Themes | Act::Settings | Act::Notes | Act::Languages => {
                let kind = match a {
                    Act::Notes => Panel::Notes,
                    Act::Languages => Panel::Languages,
                    Act::Themes => Panel::Themes,
                    Act::Settings => Panel::Settings,
                    _ => Panel::History,
                };
                if self.panel_open && self.kind == kind {
                    self.close();
                } else {
                    self.from_settings = kind == Panel::Themes && self.panel_open && self.kind == Panel::Settings;
                    self.open(kind);
                }
                return Effect::None;
            }
            Act::Return => {
                if matches!(self.kind, Panel::Notes | Panel::Languages) || self.kind == Panel::Themes && self.from_settings {
                    self.open(Panel::Settings);
                } else {
                    self.close();
                }
                return Effect::None;
            }
            Act::Theme(i) => {
                if i >= COUNT {
                    return Effect::None;
                }
                // Choisir un thème précis coupe « Suivre Windows », mais il le reprendra pour le clair ou le sombre.
                self.prefs.theme = i;
                self.prefs.follow = false;
                if is_light(i) {
                    self.prefs.light = i;
                } else {
                    self.prefs.dark = i;
                }
                self.go_to_theme();
                return Effect::Save;
            }
            Act::Follow => {
                self.prefs.follow = !self.prefs.follow;
                // En sortant, le thème affiché reste.
                if !self.prefs.follow {
                    self.prefs.theme = self.to;
                }
                self.go_to_theme();
                self.mark_panel();
                return Effect::Save;
            }
            Act::Language(i) => {
                let Some(l) = langue::ALL.get(i) else { return Effect::None };
                // Choisir une langue coupe le suivi de Windows.
                (self.prefs.language, self.prefs.language_auto) = (l.windows_id, false);
                self.speak();
                return Effect::Save;
            }
            Act::FollowLanguage => {
                self.prefs.language_auto = !self.prefs.language_auto;
                // En sortant, la langue affichée reste.
                self.prefs.language = langue::language().windows_id;
                self.speak();
                return Effect::Save;
            }
            Act::Animations => {
                self.prefs.animations = !self.prefs.animations;
                self.mark_panel();
                return Effect::Save;
            }
            Act::Auto => {
                self.prefs.auto = !self.prefs.auto;
                self.mark_panel();
                return Effect::Save;
            }
            Act::Check => {
                if matches!(self.phase, Phase::Checking | Phase::Downloading(_) | Phase::Installing) || !self.can_update {
                    return Effect::None;
                }
                self.set_phase(Phase::Checking);
                return Effect::Check;
            }
            Act::ForgetAll => {
                self.history = Vec::new();
                self.scroll_to = 0.0;
                self.scroll = 0.0;
                self.pointer_leave();
                self.mark_panel();
                return Effect::None;
            }
            Act::Pin => {
                self.pinned = !self.pinned;
                self.mark(ICONS);
                return Effect::Pin(self.pinned);
            }
            Act::Update => {
                if self.news.is_none() || matches!(self.phase, Phase::Checking | Phase::Downloading(_) | Phase::Installing) {
                    return Effect::None;
                }
                self.set_phase(Phase::Downloading(0));
                self.pointer_leave();
                return Effect::Update;
            }
            Act::Minimize => return Effect::Minimize,
            Act::Close => return Effect::Close,
            Act::Copy => {
                if let Err(e) = self.clipboard_text() {
                    self.fail(e);
                    return Effect::None;
                }
                self.copied = 1.4;
                self.mark(DISPLAY);
                return Effect::Copy;
            }
        }
        self.refresh();
        Effect::None
    }

    pub fn paste(&mut self, t: &str) {
        if self.notes_open() {
            return;
        }
        self.copied = 0.0;
        self.ed.paste(t);
        self.refresh();
    }

    fn equals(&mut self) {
        self.mark(DISPLAY);
        if self.panel_open && self.kind == Panel::History {
            self.mark_panel();
        }
        match self.ed.equals() {
            Ok(Some((text, v))) => {
                self.main = engine::format(v);
                self.top = text.clone();
                self.note.clear();
                self.error = None;
                self.settle = if self.motion() { 0.0 } else { 1.0 };
                self.mark_wave();
                self.wave = 0.0;
                self.slide = 1.0;
                self.history.insert(0, (text, v));
                self.history.truncate(HISTORY_MAX);
            }
            Ok(None) => {}
            Err(e) => self.fail(e),
        }
    }

    fn refresh(&mut self) {
        self.mark(DISPLAY);
        self.error = None;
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

    /// Texte à copier : le résultat affiché ou l'aperçu. Un calcul impossible n'a rien à copier.
    pub fn clipboard_text(&self) -> Result<String, engine::Error> {
        if self.ed.expr.is_empty() {
            return Ok("0".into());
        }
        engine::eval(&self.ed.expr, self.ed.ans).map(|v| langue::numbers(&engine::plain(v)))
    }
    fn fail(&mut self, e: engine::Error) {
        self.error = Some(e);
        self.shake = 0.0;
        self.note_t = 0.0;
        self.mark(DISPLAY);
    }
    pub fn copy(&mut self) -> Effect {
        self.act(Act::Copy)
    }

    /// Avance les animations et note les zones qui bougent. Renvoie faux quand tout est arrêté : la fenêtre peut dormir.
    pub fn tick(&mut self, dt: f32) -> bool {
        let dt = if self.motion() { dt.min(0.05) } else { 10.0 };
        let mut busy = false;
        for i in 0..self.keys.len() {
            let top = self.top();
            let k = &mut self.keys[i];
            let over = self.hover == Some(k.act) && !(self.panel_open && k.r[1] >= top);
            let held = self.down == Some(k.act) && over;
            let mut moves = chase(&mut k.hover, over as u8 as f32, 22.0, dt);
            moves |= chase(&mut k.press, held as u8 as f32, 13.0, dt);
            moves |= run(&mut k.ripple, 1.0, dt / 0.38);
            if moves {
                let r = grow(k.r, 3.5);
                self.mark(r);
                busy = true;
            }
        }
        let shown = self.pill_shown() as u8 as f32;
        let mut pill = chase(&mut self.pill, shown, 9.0, dt);
        pill |= chase(&mut self.pill_hover, (self.hover == Some(Act::Update)) as u8 as f32, 22.0, dt);
        if pill {
            self.mark(grow(Self::pill_rect(), 14.0));
        }

        let mut panel = chase(&mut self.panel, self.panel_open as u8 as f32, 17.0, dt);
        panel |= chase(&mut self.scroll, self.scroll_to, 20.0, dt);
        if self.panel > 0.0 || self.panel_open {
            panel |= run(&mut self.panel_t, 0.75, dt);
        }
        for i in 0..COUNT {
            panel |= chase(&mut self.chosen[i], (i == self.to) as u8 as f32, 14.0, dt);
            panel |= chase(&mut self.card_hover[i], (self.hover == Some(Act::Theme(i))) as u8 as f32, 20.0, dt);
        }
        panel |= chase(&mut self.follow_t, self.prefs.follow as u8 as f32, 18.0, dt);
        panel |= chase(&mut self.follow_hover, (self.hover == Some(Act::Follow)) as u8 as f32, 20.0, dt);
        let (hover, prefs) = (self.hover, self.prefs);
        if let Some(s) = &mut self.settings {
            panel |= s.tick(hover, &prefs, dt);
        }
        if panel {
            let r = self.panel_rect();
            self.mark(r);
        }
        // Panneau fermé : sa mémoire est rendue.
        if !self.panel_open && self.panel == 0.0 {
            self.settings = None;
            self.sheet = None;
        }

        let mut display = run(&mut self.settle, 1.0, dt / 0.3);
        display |= run(&mut self.slide, 1.0, dt / 0.14);
        if run(&mut self.ghost_t, 1.0, dt / 0.25) {
            display = true;
            if self.ghost_t >= 1.0 {
                self.ghost = String::new();
            }
        }
        display |= run(&mut self.note_t, 1.0, dt / 0.16);
        display |= run(&mut self.shake, 1.0, dt / 0.4);
        display |= chase(&mut self.size, self.fit.get(), 24.0, dt);
        if self.copied > 0.0 {
            // La durée d'affichage reste la même sans animations. Entre les deux fondus, l'image ne change pas.
            let still = self.copied < 1.2 && self.copied > 0.2;
            self.copied -= dt.min(0.05);
            busy = true;
            display |= !still || self.copied <= 0.2;
        }
        if display {
            self.mark(DISPLAY);
        }

        // La vague ne redessine que les touches qu'elle traverse.
        if self.wave < WAVE {
            self.mark_wave();
        }
        let wave = run(&mut self.wave, WAVE, dt);
        if wave {
            self.mark_wave();
        }
        let keyboard = run(&mut self.intro, INTRO, dt);
        if keyboard {
            self.mark([0.0, PANEL_Y, W, H - PANEL_Y]);
        }
        let palette = run(&mut self.pal_t, 1.0, dt / 0.35);
        if palette {
            self.mark_all();
        }
        let mut modal = false;
        if let Some(mut m) = self.modal.take() {
            let mut zones = Vec::new();
            modal = m.tick(self.hover, dt, &mut zones);
            zones.into_iter().for_each(|z| self.mark(z));
            self.modal = Some(m).filter(|m| !m.gone());
        }
        busy | pill | panel | display | wave | keyboard | palette | modal
    }

    /// Termine toutes les animations d'un coup, pour une fenêtre réduite ou cachée.
    pub fn finish(&mut self) {
        self.copied = 0.0;
        for _ in 0..400 {
            if !self.tick(0.05) {
                break;
            }
        }
        self.mark_all();
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty_n > 0
    }
    /// Redessine seulement les zones qui ont changé. Renvoie ces zones en pixels : gauche, haut, droite, bas.
    pub fn draw_changes(&mut self, c: &mut Canvas) -> Vec<[i32; 4]> {
        let mut out = Vec::new();
        for i in 0..std::mem::take(&mut self.dirty_n) {
            let r = self.dirty[i];
            let p = Canvas::pixels(r, c.s, c.w, c.h);
            if p[0] >= p[2] || p[1] >= p[3] {
                continue;
            }
            c.set_region(r);
            self.draw(c);
            out.push(p);
        }
        out
    }

    pub fn draw(&self, c: &mut Canvas) {
        let p = &self.palette();
        c.backdrop(p.bg_top, p.bg_bottom);
        let covered = self.panel >= 1.0 && self.top() == SETTINGS_Y;
        if c.touches(DISPLAY) && !covered {
            self.draw_display(c, p);
        }
        if self.panel < 1.0 {
            let eq = self.eq_center();
            for k in self.keys.iter().filter(|k| k.style != Style::Icon) {
                let (cx, cy) = (k.r[0] + k.r[2] / 2.0, k.r[1] + k.r[3] / 2.0);
                if !c.touches([k.r[0] - 4.0, k.r[1] - 4.0, k.r[2] + 8.0, k.r[3] + 30.0]) {
                    continue;
                }
                // Onde après « = » : elle part de la touche et traverse le clavier.
                let wave = wave_on(k, eq, self.wave);
                // Ouverture : les touches montent l'une après l'autre, depuis le haut à gauche.
                let delay = (cy - 206.0) / 330.0 * 0.22 + cx / W * 0.1;
                let seen = ease((self.intro - delay) / 0.23);
                draw_key(c, p, k, wave, seen);
            }
        }
        if self.panel > 0.0 && c.touches(self.panel_rect()) {
            self.draw_panel(c, p);
        }
        if c.touches(ICONS) {
            for k in self.keys.iter().filter(|k| k.style == Style::Icon) {
                if c.touches(grow(k.r, 4.0)) {
                    self.draw_icon(c, p, k);
                }
            }
            self.draw_pill(c, p);
        }
        if let Some(m) = &self.modal {
            m.draw(c, p);
        }
        c.finish(RADIUS, p.border, 0.55);
    }

    fn draw_display(&self, c: &mut Canvas, p: &Palette) {
        let (x0, x1) = (PAD + 8.0, W - PAD - 8.0);
        let room = x1 - x0;
        let (top_y, main_y, note_y) = (88.0, 146.0, 182.0);
        let t = ease(self.settle);

        // Taille du texte principal selon la place.
        let fonts = c.fonts;
        // Les textes gardent la virgule du moteur. La langue change seulement ce qui est dessiné.
        let [main, before, top, ghost, note] = [&self.main, &self.before, &self.top, &self.ghost, &self.note].map(|t| langue::numbers(t));
        let fit = |s: &str| {
            let w = fonts.measure(s, BIG, Regular);
            (BIG * (room / w.max(1.0)).min(1.0)).max(25.0)
        };
        let target = fit(&main);
        self.fit.set(target);
        c.clip(x0, 44.0, room + 2.0, 150.0);
        if self.ghost_t < 1.0 {
            c.opacity = 1.0 - self.ghost_t;
            let size = fit(&ghost);
            c.text_right(&ghost, x1, main_y - 34.0 * ease(self.ghost_t), size, Regular, p.text, 1.0);
            c.opacity = ease(self.ghost_t);
        }
        if !top.is_empty() {
            let from = fit(&top);
            let s = lerp(from, SMALL, t);
            c.text_right(&top, x1, lerp(main_y, top_y, t), s, Regular, mix(p.text, p.dim, t), 1.0);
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
            x += (c.measure(&main, s, Regular) - c.measure(&before, s, Regular)) * (1.0 - ease(self.slide));
        }
        if self.shake < 1.0 {
            x += (self.shake * 22.0).sin() * 9.0 * (1.0 - self.shake);
        }
        c.text_right(&main, x, y, s, Regular, color, 1.0);
        c.opacity = 1.0;
        c.unclip();

        // Fondu à gauche quand le texte dépasse.
        if c.measure(&main, s, Regular) > room + 1.0 {
            fade_left(c, p, x0, main_y - 34.0, 46.0);
        }
        if !self.top.is_empty() && c.measure(&top, SMALL, Regular) > room + 1.0 && t > 0.9 {
            fade_left(c, p, x0, top_y - 18.0, 26.0);
        }

        let rise = (1.0 - ease(self.note_t)) * 9.0;
        c.opacity = ease(self.note_t);
        if self.copied > 0.0 {
            let t = ((1.4 - self.copied) / 0.16).min(1.0);
            c.opacity = (self.copied * 5.0).min(1.0) * ease(t);
            c.text_right(tr::CALCULATOR_COPIED.t(), x1, note_y + (1.0 - ease(t)) * 9.0, 16.0, Medium, p.op_ink, 1.0);
        } else if let Some(e) = self.error {
            c.text_right(e.message(), x1, note_y + rise, 16.0, Medium, p.danger, 1.0);
        } else if !note.is_empty() {
            c.text_right(&note, x1, note_y + rise, SMALL + 1.0, Regular, p.accent, 1.0);
        }
        c.opacity = 1.0;
    }

    fn draw_icon(&self, c: &mut Canvas, p: &Palette, k: &Key) {
        let [x, y, w, h] = k.r;
        let active = match k.act {
            Act::Pin => self.pinned,
            Act::History => self.panel_open && self.kind == Panel::History,
            Act::Themes => self.panel_open && self.kind == Panel::Themes,
            Act::Settings => self.panel_open && matches!(self.kind, Panel::Settings | Panel::Notes | Panel::Languages),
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
            Act::Settings => {
                // L'engrenage tourne d'un cran au clic.
                let turn = ease(k.ripple) * std::f32::consts::FRAC_PI_4;
                c.ring(cx, cy, 5.1, l, color, 1.0);
                c.ring(cx, cy, 1.9, 1.4, color, 1.0);
                for i in 0..8 {
                    let a = turn + i as f32 * std::f32::consts::FRAC_PI_4;
                    let (sin, cos) = a.sin_cos();
                    c.line((cx + 5.9 * cos, cy + 5.9 * sin), (cx + 7.0 * cos, cy + 7.0 * sin), 2.2, color, 1.0);
                }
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
        let quiet = mix(p.key_op, p.glow, self.pill_hover * 0.1);
        let (text, fill, ink) = match (&self.phase, &self.news) {
            (Phase::Ready, Some(n)) => (tr::UPDATE_INSTALL_VERSION.with(&[("version", &n.version)]), mix(p.accent, p.glow, self.pill_hover * 0.16), p.accent_ink),
            (Phase::Downloading(n), _) => (tr::UPDATE_PERCENT.with(&[("percent", &n.to_string())]), p.key_op, p.op_ink),
            (Phase::Installing, _) => (tr::UPDATE_INSTALLING.t().into(), p.key_op, p.op_ink),
            (Phase::Failed, _) => (tr::COMMON_RETRY.t().into(), quiet, p.danger),
            _ => return,
        };
        c.rrect(x, y, w, h, h / 2.0, fill, self.pill);
        if let Phase::Downloading(n) = self.phase {
            c.clip(x, y, w * n as f32 / 100.0, h);
            c.rrect(x, y, w, h, h / 2.0, p.accent, self.pill * 0.35);
            c.unclip();
        }
        c.text_center(&text, x + w / 2.0, y + 18.2, 12.0, Medium, ink, self.pill);
    }

    /// Arrivée d'une ligne du panneau : opacité et décalage vers le bas.
    fn arrive(&self, i: usize) -> (f32, f32) {
        let t = ease((self.panel_t - 0.05 - i as f32 * 0.035) / 0.22);
        (t, (1.0 - t) * 16.0)
    }

    fn draw_panel(&self, c: &mut Canvas, p: &Palette) {
        let top = self.top();
        let dy = (1.0 - self.panel) * (H - top);
        let y = top + dy;
        c.rrect(0.0, y, W, H - top + 30.0, 18.0, p.panel, 1.0);
        let title = match self.kind {
            Panel::History => tr::CALCULATOR_HISTORY.t(),
            Panel::Themes => tr::MENU_THEMES.t(),
            Panel::Settings => tr::MENU_SETTINGS.t(),
            Panel::Notes => tr::MENU_VERSIONS.t(),
            Panel::Languages => tr::SETTINGS_LANGUAGE.t(),
        };
        let mut x = PAD + 8.0;
        if let Some([rx, ry, rw, rh]) = self.return_rect() {
            let over = self.hover == Some(Act::Return);
            c.rrect(rx, ry + dy, rw, rh, 9.0, p.text, if over { 0.1 } else { 0.0 });
            let (cx, cy) = (rx + rw / 2.0, ry + dy + rh / 2.0);
            c.polyline(&[(cx + 1.0, cy - 5.0), (cx - 4.0, cy), (cx + 1.0, cy + 5.0)], 1.8, p.text, 1.0);
            c.line((cx - 4.0, cy), (cx + 6.0, cy), 1.8, p.text, 1.0);
            x = rx + rw + 6.0;
        }
        c.text(title, x, y + 30.0, 16.0, Medium, p.text, 1.0);

        if self.kind == Panel::History && !self.history.is_empty() {
            let [fx, fy, fw, fh] = Self::forget_rect();
            if self.hover == Some(Act::ForgetAll) {
                c.rrect(fx, fy + dy, fw, fh, 9.0, p.danger, 0.14);
            }
            c.text_center(tr::CALCULATOR_CLEAR.t(), fx + fw / 2.0, fy + dy + 21.0, 14.0, Medium, p.danger, 1.0);
        }

        c.clip(0.0, self.list_y() + dy, W, self.list_h());
        match self.kind {
            Panel::History => self.draw_history(c, p, dy),
            Panel::Themes => self.draw_themes(c, p, dy),
            Panel::Settings => self.draw_settings(c, p, dy),
            Panel::Languages => self.draw_languages(c, p, dy),
            Panel::Notes => {
                if let Some(s) = &self.sheet {
                    let (a, d) = self.arrive(0);
                    c.opacity = a;
                    s.draw(c, p, PAD + 8.0, self.list_y() + dy + d - self.scroll, W - 2.0 * PAD - 16.0);
                }
            }
        }
        c.opacity = 1.0;
        c.unclip();
        if self.max_scroll() > 0.0 {
            let (view, total) = (self.list_h(), self.content_h());
            let bar = view * view / total;
            let by = self.list_y() + dy + self.scroll / self.max_scroll() * (view - bar);
            c.rrect(W - 7.0, by, 3.0, bar, 1.5, p.dim, 0.5);
        }
    }

    fn draw_history(&self, c: &mut Canvas, p: &Palette, dy: f32) {
        if self.history.is_empty() {
            let (a, d) = self.arrive(0);
            c.text_center(tr::CALCULATOR_HISTORY_EMPTY.t(), W / 2.0, PANEL_Y + dy + 190.0 + d, 16.0, Regular, p.dim, a);
            return;
        }
        let first = (self.scroll / ITEM_H) as usize;
        for (i, (text, v)) in self.history.iter().enumerate().skip(first).take(7) {
            let (a, d) = self.arrive(i - first);
            c.opacity = a;
            let iy = self.list_y() + dy + i as f32 * ITEM_H - self.scroll + d;
            if !c.touches([0.0, iy, W, ITEM_H]) {
                continue;
            }
            if self.item_hover == Some(i) {
                c.rrect(8.0, iy + 1.0, W - 16.0, ITEM_H - 2.0, 11.0, p.key_op, 0.6);
            }
            let room = W - 2.0 * PAD - 16.0;
            let (rx, val) = (W - PAD - 8.0, langue::numbers(&engine::format(*v)));
            c.text_right(&shorten(c, &langue::numbers(text), 14.0, room), rx, iy + 22.0, 14.0, Regular, p.dim, 1.0);
            let vs = 24.0 * (room / c.measure(&val, 24.0, Regular)).min(1.0);
            c.text_right(&val, rx, iy + 49.0, vs, Regular, p.text, 1.0);
        }
    }

    /// Interrupteur : gris à l'arrêt, couleur d'accent en marche.
    fn draw_switch(c: &mut Canvas, p: &Palette, right: f32, cy: f32, t: f32) {
        let (w, h) = (38.0, 22.0);
        let x = right - w;
        c.rrect(x, cy - h / 2.0, w, h, h / 2.0, mix(mix(p.panel, p.dim, 0.55), p.accent, t), 1.0);
        c.rrect(x + 3.0 + t * (w - h), cy - 8.0, 16.0, 16.0, 8.0, mix(p.panel, p.accent_ink, t), 1.0);
    }

    /// Chaque carte montre son thème avec ses vraies couleurs.
    fn draw_themes(&self, c: &mut Canvas, p: &Palette, dy: f32) {
        let (a, d) = self.arrive(0);
        let [x, y, w, h] = self.placed(Self::FOLLOW);
        let y = y + dy + d;
        c.opacity = a;
        c.rrect(x, y, w, h, 14.0, mix(p.key, p.glow, self.follow_hover * 0.09), 1.0);
        c.text(tr::THEME_FOLLOW.t(), x + 13.0, y + 21.0, 14.5, Medium, p.text, 1.0);
        let pair = tr::THEME_FOLLOW_PAIR.with(&[("dark", NAMES[self.prefs.dark].t()), ("light", NAMES[self.prefs.light].t())]);
        c.text(&pair, x + 13.0, y + 38.0, 11.5, Regular, p.dim, 1.0);
        Self::draw_switch(c, p, x + w - 12.0, y + h / 2.0, self.follow_t);

        for (i, (t, name)) in THEMES.iter().zip(NAMES).enumerate() {
            let [x, y, w, h] = self.placed(Self::card(i));
            if !c.touches([x - 4.0, y + dy - 6.0, w + 8.0, h + 28.0]) {
                continue;
            }
            let (a, d) = self.arrive((i / 2 + i % 2 + 1).min(6));
            let y = y + dy + d - self.card_hover[i] * 2.0;
            c.opacity = a;
            let ring = self.chosen[i] * 2.5;
            if ring > 0.05 {
                c.rrect(x - ring, y - ring, w + 2.0 * ring, h + 2.0 * ring, 14.0 + ring, p.accent, 1.0);
            }
            // Un liseré sépare la carte d'un panneau de la même couleur.
            c.rrect(x - 0.8, y - 0.8, w + 1.6, h + 1.6, 14.8, t.border, 0.55);
            c.rrect(x, y, w, h, 14.0, mix(t.bg_top, t.bg_bottom, 0.35), 1.0);
            c.text(name.t(), x + 13.0, y + 26.0, 14.0, Medium, t.text, 1.0);
            for (n, color) in [t.key, t.key_op, t.accent].into_iter().enumerate() {
                let kx = x + 13.0 + n as f32 * 26.0;
                c.rrect(kx - 0.7, y + 37.3, 22.4, 22.4, 7.7, t.border, 0.45);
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
            // La touche décimale montre le signe de la langue.
            let ch = if ch == ',' { langue::decimal() } else { ch };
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
mod tests;
