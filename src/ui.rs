//! Interface : disposition, états, animations et rendu. Indépendant de Windows.
use crate::canvas::{Canvas, Fonts, Weight, mix};
use crate::engine::{self, Editor, Snap, Val};
use crate::theme::{COUNT, DEFAULT_DARK, DEFAULT_LIGHT, NAMES, Palette, THEMES, is_light};
use crate::notes::{self, Release};
pub use convert::Net;
use convert::Converter;
use notes_view::{Modal, Sheet};
use settings::Settings;
use std::cell::Cell;
use Weight::{Medium, Regular};

#[path = "ui/notes.rs"]
mod notes_view;
mod convert;
mod settings;

/// Taille de base. La vraie taille est dans `Ui::w` et `Ui::h`.
pub const W: f32 = 340.0;
pub const H: f32 = 580.0;
/// Plus petite hauteur : le clavier s'est tassé, le texte garde sa taille.
pub const LOW: f32 = 490.0;
/// À partir de cette largeur, l'historique et les réglages restent ouverts à droite du clavier.
pub const WIDE: f32 = 2.0 * W;
const RADIUS: f32 = 14.0;
const PAD: f32 = 14.0;
/// Bas de l'affichage et haut du clavier, à la hauteur de base.
const PANEL_Y: f32 = 198.0;
/// Haut des paramètres : ils prennent toute la fenêtre sous la barre.
const SETTINGS_Y: f32 = 46.0;
/// Hauteur de l'en-tête d'un panneau.
const HEAD: f32 = 48.0;
const ITEM_H: f32 = 62.0;
const HISTORY_MAX: usize = 50;
const BIG: f32 = 56.0;
const SMALL: f32 = 19.0;
/// Retours en arrière gardés.
const UNDO_MAX: usize = 60;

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
    /// 1/x
    Inverse,
    /// Degrés ou radians.
    Angle,
    /// Montre les fonctions scientifiques.
    Science,
    Convert,
    /// Choix du type de conversion, puis un type.
    Kinds,
    Kind(usize),
    /// Choix de l'unité de départ ou d'arrivée, puis une unité.
    Side(usize),
    Unit(usize),
    Swap,
    /// Clic dans le calcul.
    Caret,
    Left,
    Right,
    Begin,
    End,
    /// Touche Suppr.
    Delete,
    Undo,
    Redo,
    /// Étend la sélection : Maj et une flèche, Début ou Fin. Puis tout, et couper.
    Select(Step),
    SelectAll,
    Cut,
    /// Le petit calcul au dessus du résultat.
    Reopen,
    Help,
    CalcKey,
    /// Calco à la place de la calculatrice de Windows.
    Replace,
    /// Garder l'historique après la fermeture.
    Keep,
    Smaller,
    Larger,
    /// Retour à la taille de base.
    NormalSize,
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
    /// Bouton « J'ai compris » de la fenêtre des nouveautés.
    Understood,
    /// Sa croix.
    Dismiss,
    Pin,
    Minimize,
    /// Plein écran, ou retour à la taille d'avant.
    Maximize,
    Close,
    ForgetAll,
    Copy,
    Update,
    Item(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    Left,
    Right,
    Begin,
    End,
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
    /// Garder les réglages et relire les taux de change s'ils datent.
    Rates,
    /// La touche Calculatrice du clavier ouvre Calco, ou non.
    CalcKey(bool),
    Replace(bool),
    /// L'historique vient de changer.
    Record,
    /// L'historique vient d'être effacé.
    Forget,
    /// Garder les réglages et changer la taille de la fenêtre.
    Resize,
    /// Reprendre la taille et la forme de base.
    Reshape,
    Pin(bool),
    Minimize,
    Maximize,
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
    /// Fonctions scientifiques visibles.
    pub science: bool,
    /// Angles en radians.
    pub rad: bool,
    /// Dernière conversion choisie.
    pub convert: u32,
    /// La touche Calculatrice du clavier ouvre Calco.
    pub calc_key: bool,
    pub replace: bool,
    /// L'historique reste après la fermeture.
    pub keep: bool,
    /// Taille de la fenêtre, en pour cent.
    pub size: u32,
}

/// Tailles permises, en pour cent.
pub const SIZES: (u32, u32) = (70, 300);

impl Default for Prefs {
    fn default() -> Self {
        Self { theme: 0, follow: false, dark: DEFAULT_DARK, light: DEFAULT_LIGHT, animations: true, auto: true, science: false, rad: false, convert: 0x01_03_07, calc_key: false, replace: false, keep: true, size: 100 }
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

/// La nouvelle version et ses nouveautés, déjà coupées en lignes. Vrai : début d'un point.
struct News {
    version: String,
    lines: Vec<(bool, String)>,
}

struct Key {
    act: Act,
    r: [f32; 4],
    style: Style,
    /// Touche visible seulement avec les fonctions scientifiques.
    sci: bool,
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
    Help,
    Kinds,
    /// Unité de départ, ou d'arrivée.
    Units(usize),
}

pub struct Ui {
    /// Taille de la fenêtre, en unités logiques.
    w: f32,
    h: f32,
    /// En plein écran : pas de coins ronds.
    full: bool,
    pub ed: Editor,
    keys: Vec<Key>,
    history: Vec<(String, Val)>,
    main: String,
    top: String,
    undo: Vec<Snap>,
    redo: Vec<Snap>,
    /// La touche C vient d'effacer un calcul : le bouton Annuler le rend.
    cleared: bool,
    /// Le curseur se montre dès qu'on le déplace.
    caret: bool,
    /// Bord gauche du calcul au dernier dessin.
    text_x: Cell<f32>,
    conv: Converter,
    /// Fonctions scientifiques, de 0 à 1.
    sci: f32,
    /// Temps passé sur un bouton, pour montrer son nom. Négatif : déjà cliqué.
    tip: f32,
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
    prefs: Prefs,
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
    /// Bouton de la souris enfoncé sur le calcul : où, et si la sélection a commencé.
    drag: Option<(f32, bool)>,
    /// Dernier clic sur le calcul, pour reconnaître un double clic.
    clicked: Option<(std::time::Instant, f32)>,
    pinned: bool,
    phase: Phase,
    news: Option<Box<News>>,
    /// Faux pour la version sans installation, qui ne se met pas à jour.
    can_update: bool,
    /// Date de la dernière vérification, déjà écrite en clair.
    checked: String,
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

/// Pixels par unité logique pour une fenêtre de cette taille. `base` est l'échelle de Windows.
/// Une grande fenêtre grossit tout. Une petite tasse d'abord le clavier, puis rapetisse le texte.
pub fn scale_for(w: f32, h: f32, base: f32) -> f32 {
    let fit = (w / W).min(h / H);
    if fit >= base { fit } else { fit.max(base.min(w / W).min(h / LOW)) }
}

fn grow(r: [f32; 4], m: f32) -> [f32; 4] {
    [r[0] - m, r[1] - m, r[2] + 2.0 * m, r[3] + 2.0 * m]
}
/// Force de la vague sur une touche, `t` secondes après le signe égal.
fn wave_on(k: &Key, eq: (f32, f32), t: f32, reach: f32) -> f32 {
    let far = ((k.r[0] + k.r[2] / 2.0 - eq.0).powi(2) + (k.r[1] + k.r[3] / 2.0 - eq.1).powi(2)).sqrt();
    let near = 1.0 - (far - t / WAVE * reach).abs() / 70.0;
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
        let mut add = |act, r, style, sci| keys.push(Key { act, r, style, sci, hover: 0.0, press: 0.0, ripple: 1.0, at: (0.0, 0.0) });
        for (i, a) in [Act::History, Act::Themes, Act::Pin, Act::Settings, Act::Convert].into_iter().enumerate() {
            add(a, [8.0 + 33.0 * i as f32, 8.0, 32.0, 30.0], Style::Icon, false);
        }
        for a in [Act::Minimize, Act::Maximize, Act::Close] {
            add(a, [0.0; 4], Style::Icon, false);
        }

        // Les places des touches viennent de `place`.
        for a in [Act::Science, Act::Ch('√'), Act::Ch('²'), Act::Ch('^'), Act::Ch('π'), Act::Back] {
            add(a, [0.0; 4], Style::Func, false);
        }
        for a in [
            Act::Ch('s'), Act::Ch('c'), Act::Ch('t'), Act::Ch('n'), Act::Ch('g'), Act::Ch('!'),
            Act::Ch('i'), Act::Ch('o'), Act::Ch('a'), Act::Ch('e'), Act::Inverse, Act::Angle,
        ] {
            add(a, [0.0; 4], Style::Func, true);
        }
        let grid = [
            Act::Clear, Act::Paren, Act::Ch('%'), Act::Ch('÷'),
            Act::Ch('7'), Act::Ch('8'), Act::Ch('9'), Act::Ch('×'),
            Act::Ch('4'), Act::Ch('5'), Act::Ch('6'), Act::Ch('−'),
            Act::Ch('1'), Act::Ch('2'), Act::Ch('3'), Act::Ch('+'),
            Act::Sign, Act::Ch('0'), Act::Ch(','), Act::Equals,
        ];
        for a in grid {
            let style = match a {
                Act::Clear => Style::Clear,
                Act::Equals => Style::Equals,
                Act::Paren | Act::Ch('%' | '÷' | '×' | '−' | '+') => Style::Op,
                _ => Style::Digit,
            };
            add(a, [0.0; 4], style, false);
        }
        let mut ui = Self {
            w: W,
            h: H,
            full: false,
            ed: Editor::default(),
            keys,
            history: Vec::new(),
            main: "0".into(),
            top: String::new(),
            undo: Vec::new(),
            redo: Vec::new(),
            cleared: false,
            caret: false,
            text_x: Cell::new(W),
            conv: Converter::new(),
            sci: 0.0,
            tip: 0.0,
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
            prefs: Prefs::default(),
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
            drag: None,
            clicked: None,
            pinned: false,
            phase: Phase::Idle,
            news: None,
            can_update: false,
            checked: String::new(),
            pill: 0.0,
            pill_hover: 0.0,
            dirty: [[0.0, 0.0, W, H]; 16],
            dirty_n: 1,
        };
        ui.place();
        ui
    }

    /// Donne sa taille à la fenêtre, en unités logiques. Tout se replace.
    pub fn set_view(&mut self, w: f32, h: f32, full: bool) {
        let was = self.wide();
        (self.w, self.h, self.full) = (w.max(W), h.max(1.0), full);
        match (was, self.wide()) {
            (false, true) => {
                // Rien n'était ouvert : l'historique prend la place à droite.
                if !self.panel_open {
                    self.open(Panel::History);
                    self.panel_t = 9.0;
                }
                self.panel = 1.0;
            }
            (true, false) if self.kind == Panel::History => {
                self.panel_open = false;
                self.panel = 0.0;
            }
            _ => {}
        }
        self.scroll_to = self.scroll_to.min(self.max_scroll());
        self.scroll = self.scroll.min(self.max_scroll());
        if let Some(m) = &mut self.modal {
            m.set_view(self.w, self.h);
        }
        self.set_hover(None);
        self.place();
        self.mark_all();
    }
    /// Assez large pour montrer le clavier et une liste côte à côte.
    fn wide(&self) -> bool {
        self.w >= WIDE
    }
    /// Largeur du calcul et du clavier.
    fn cw(&self) -> f32 {
        if self.wide() { self.w - W } else { self.w }
    }
    /// Hauteur ajoutée à l'affichage dans une fenêtre haute. Le clavier prend le reste.
    fn extra(&self) -> f32 {
        ((self.h - H) * 0.35).clamp(0.0, 140.0)
    }
    /// Descente du calcul : il reste près du clavier.
    fn drop(&self) -> f32 {
        if self.conv.open { self.extra() * 0.5 } else { self.extra() }
    }
    fn panel_y(&self) -> f32 {
        PANEL_Y + self.extra()
    }
    fn display(&self) -> [f32; 4] {
        [0.0, 44.0, self.cw(), self.panel_y() - 44.0]
    }
    fn icons(&self) -> [f32; 4] {
        [0.0, 0.0, self.w, 48.0]
    }
    fn full(&self) -> [f32; 4] {
        [0.0, 0.0, self.w, self.h]
    }
    fn keyboard(&self) -> [f32; 4] {
        [0.0, self.panel_y(), self.cw(), self.h - self.panel_y()]
    }
    /// Bouton « Annuler », après la touche C. Il descend avec le calcul.
    fn undo_rect(&self) -> [f32; 4] {
        [self.cw() - PAD - 96.0, 164.0, 96.0, 29.0]
    }
    /// Distance parcourue par la vague du signe égal.
    fn reach(&self) -> f32 {
        self.cw().hypot(self.h - self.panel_y()).max(480.0)
    }

    /// Place les touches. Les fonctions scientifiques ajoutent deux rangées et tassent le clavier.
    fn place(&mut self) {
        let t = self.sci;
        let (cw, more) = (self.cw(), self.extra());
        let fw = (cw - 2.0 * PAD) / 6.0;
        let (gap, row) = (lerp(8.0, 6.5, t), lerp(38.0, 32.0, t));
        let top = lerp(252.0, 304.0, t) + more;
        let (kw, kh) = ((cw - 2.0 * PAD - 24.0) / 4.0, (self.h - 16.0 - top - 4.0 * gap) / 5.0);
        let y0 = lerp(206.0, 202.0, t) + more;
        for (i, a) in [Act::Close, Act::Maximize, Act::Minimize].into_iter().enumerate() {
            if let Some(k) = self.keys.iter_mut().find(|k| k.act == a) {
                k.r = [self.w - 37.0 - 29.0 * i as f32, 8.0, 29.0, 30.0];
            }
        }
        let (mut f, mut g) = (0, 0);
        for k in self.keys.iter_mut().filter(|k| k.style != Style::Icon) {
            if k.style == Style::Func {
                k.r = [PAD + fw * (f % 6) as f32, y0 + (f / 6) as f32 * row, fw, row];
                f += 1;
            } else {
                k.r = [PAD + (g % 4) as f32 * (kw + 8.0), top + (g / 4) as f32 * (kh + gap), kw, kh];
                g += 1;
            }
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
        self.dirty[0] = self.full();
    }

    /// Marque les touches éclairées par la vague.
    fn mark_wave(&mut self) {
        let (eq, reach) = (self.eq_center(), self.reach());
        for i in 0..self.keys.len() {
            let k = &self.keys[i];
            if k.style != Style::Icon && wave_on(k, eq, self.wave, reach) > 0.0 {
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
        if self.wide() || matches!(self.kind, Panel::Settings | Panel::Notes | Panel::Help) { SETTINGS_Y } else { self.panel_y() }
    }
    fn list_y(&self) -> f32 {
        self.top() + HEAD
    }
    fn panel_rect(&self) -> [f32; 4] {
        let x = if self.wide() { self.cw() } else { 0.0 };
        [x, self.top(), self.w - x, self.h - self.top()]
    }
    /// Bord gauche du contenu d'un panneau. Il garde sa largeur, au milieu.
    fn left(&self) -> f32 {
        let [x, _, w, _] = self.panel_rect();
        x + (w - W) / 2.0
    }
    /// Demande de redessiner une zone d'un panneau.
    fn mark_in(&mut self, r: [f32; 4]) {
        self.mark([r[0] + self.left(), r[1], r[2], r[3]]);
    }
    /// Quelque chose est ouvert par dessus l'historique toujours visible des fenêtres larges.
    fn opened(&self) -> bool {
        self.panel_open && !(self.wide() && self.kind == Panel::History)
    }
    /// Le panneau cache cette hauteur du clavier.
    fn covers(&self, y: f32) -> bool {
        self.panel_open && !self.wide() && y >= self.top()
    }
    fn list_h(&self) -> f32 {
        (self.h - self.list_y() - 8.0).max(20.0)
    }
    fn content_h(&self) -> f32 {
        match self.kind {
            Panel::History => self.history.len() as f32 * ITEM_H,
            Panel::Themes => 62.0 + COUNT.div_ceil(2) as f32 * 80.0,
            Panel::Settings => self.settings_rows().2,
            Panel::Notes | Panel::Help => self.sheet.as_ref().map_or(0.0, |s| s.h),
            Panel::Kinds | Panel::Units(_) => self.picks_h(),
        }
    }
    fn max_scroll(&self) -> f32 {
        (self.content_h() - self.list_h()).max(0.0)
    }
    fn forget_rect(&self) -> [f32; 4] {
        [W - PAD - 66.0, self.top() + 8.0, 70.0, 32.0]
    }
    fn return_rect(&self) -> Option<[f32; 4]> {
        let arrow = !matches!(self.kind, Panel::History | Panel::Themes) || (self.kind == Panel::Themes && self.from_settings);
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
        self.prefs = Prefs { theme: ok(p.theme, 0), dark: ok(p.dark, DEFAULT_DARK), light: ok(p.light, DEFAULT_LIGHT), size: p.size.clamp(SIZES.0, SIZES.1), ..p };
        self.system_light = system_light;
        self.to = self.wanted();
        self.from = THEMES[self.to];
        self.pal_t = 1.0;
        self.chosen = std::array::from_fn(|i| (i == self.to) as u8 as f32);
        self.follow_t = self.prefs.follow as u8 as f32;
        self.sci = self.prefs.science as u8 as f32;
        self.place();
        self.ed.rad = self.prefs.rad;
        self.conv.set_code(self.prefs.convert);
        self.prefs.convert = self.conv.code();
        self.mark_all();
    }
    /// La fenêtre a pris cette taille : avec la souris, ou parce que l'écran n'a pas plus de place.
    pub fn set_size(&mut self, percent: u32) {
        self.prefs.size = percent.clamp(SIZES.0 / 2, 9 * SIZES.1);
        self.mark_panel();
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
    pub fn set_checked(&mut self, when: String) {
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
    /// Garde la nouvelle version et coupe ses nouveautés à la largeur du panneau.
    pub fn set_news(&mut self, version: &str, notes: &[&str], fonts: &Fonts) {
        let mut lines = Vec::new();
        for n in notes.iter().take(20) {
            let text = n.trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | '*' | ' '));
            for (i, l) in fonts.wrap(text, settings::NOTE, Regular, settings::NOTE_W).into_iter().enumerate() {
                lines.push((i == 0, l));
            }
        }
        self.news = Some(Box::new(News { version: version.into(), lines }));
        self.set_phase(Phase::Ready);
    }
    /// Montre les nouveautés au dessus de Calco. Sans note, rien ne s'ouvre.
    pub fn show_notes(&mut self, news: &[Release]) {
        if !news.is_empty() {
            self.modal = Some(Box::new(Modal::new(news, self.w, self.h)));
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
        [176.0, 9.0, 66.0, 28.0]
    }

    /// Dernier calcul, sur une ligne.
    pub fn last_record(&self) -> Option<String> {
        self.history.first().map(|(t, v)| format!("{}\t{t}\n", engine::store(*v)))
    }
    /// Historique au format texte.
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
            // Derrière la fenêtre des nouveautés, seuls les boutons de la fenêtre répondent.
            let bar = || self.keys.iter().find(|k| matches!(k.act, Act::Minimize | Act::Maximize | Act::Close) && inside(k.r, x, y)).map(|k| k.act);
            return m.hit(x, y).or_else(bar);
        }
        if self.pill_shown() && matches!(self.phase, Phase::Ready | Phase::Failed) && inside(Self::pill_rect(), x, y) {
            return Some(Act::Update);
        }
        let [px, py, ..] = self.panel_rect();
        if !(self.panel_open && y >= py && x >= px) {
            if let Some(k) = self.keys.iter().find(|k| (!k.sci || self.prefs.science) && inside(k.r, x, y)) {
                return Some(k.act);
            }
            let y = y - self.drop();
            return if self.conv.open { self.hit_convert(x, y) } else { self.hit_display(x, y) };
        }
        let x = x - self.left();
        if self.return_rect().is_some_and(|r| inside(r, x, y)) {
            return Some(Act::Return);
        }
        if self.kind == Panel::History && !self.history.is_empty() && inside(self.forget_rect(), x, y) {
            return Some(Act::ForgetAll);
        }
        if y < self.list_y() || y >= self.h - 8.0 {
            return None;
        }
        let ly = y - self.list_y() + self.scroll;
        match self.kind {
            Panel::Themes if inside(Self::FOLLOW, x, ly) => Some(Act::Follow),
            Panel::Themes => (0..COUNT).find(|&i| inside(Self::card(i), x, ly)).map(Act::Theme),
            Panel::Settings => self.settings_rows().0.into_iter().flatten().find(|(_, r)| inside(*r, x, ly)).map(|(a, _)| a),
            Panel::Notes | Panel::Help => None,
            Panel::Kinds | Panel::Units(_) => self.hit_pick(x, ly),
            Panel::History => {
                let i = (ly / ITEM_H) as usize;
                (x > 8.0 && x < W - 8.0 && i < self.history.len()).then_some(Act::Item(i))
            }
        }
    }

    fn hit_display(&self, x: f32, y: f32) -> Option<Act> {
        if !inside([PAD, 60.0, self.cw() - 2.0 * PAD, 134.0], x, y) {
            return None;
        }
        if self.can_undo_clear() && inside(self.undo_rect(), x, y) {
            return Some(Act::Undo);
        }
        if !self.top.is_empty() && y < 98.0 {
            return Some(Act::Reopen);
        }
        let on_text = !self.ed.done && !self.ed.expr.is_empty() && y < 164.0 && x >= self.text_x.get() - 6.0;
        Some(if on_text { Act::Caret } else { Act::Copy })
    }
    fn can_undo_clear(&self) -> bool {
        self.cleared && self.ed.expr.is_empty() && !self.undo.is_empty()
    }
    /// La souris est sur du texte à corriger.
    pub fn over_text(&self) -> bool {
        self.hover == Some(Act::Caret)
    }

    /// Vrai si le point sert à déplacer la fenêtre.
    pub fn is_drag_zone(&self, x: f32, y: f32) -> bool {
        if let Some(m) = self.modal.as_ref().filter(|m| m.open) {
            return y < 60.0 && self.hit(x, y).is_none() && !m.covers(x, y);
        }
        y < 60.0 && self.hit(x, y).is_none() && !(self.panel_open && y >= self.top() && x >= self.panel_rect()[0])
    }

    /// Renvoie vrai si l'élément survolé a changé. Sinon, rien à redessiner.
    pub fn pointer_move(&mut self, x: f32, y: f32) -> bool {
        if let Some((from, on)) = self.drag {
            if !on && (x - from).abs() < 4.0 {
                return false;
            }
            if !on {
                self.drag = Some((from, true));
                self.down = None;
                self.open_result();
                self.caret_to(from);
                self.ed.anchor = Some(self.ed.cur);
            }
            let (was, anchor) = (self.ed.cur, self.ed.anchor);
            self.caret_to(x);
            self.ed.anchor = anchor;
            return !on || was != self.ed.cur;
        }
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
            if let Some(r) = a.filter(|_| h != self.hover).and_then(|a| self.tip_zone(a)) {
                self.mark(r);
            }
            match a {
                Some(Act::Undo | Act::Reopen | Act::Kinds | Act::Swap | Act::Side(_)) => self.mark(self.display()),
                Some(a @ (Act::Kind(_) | Act::Unit(_))) => {
                    let r = self.placed(Self::pick_of(a));
                    self.mark_in(grow(r, 3.0));
                }
                Some(Act::Item(i)) => {
                    let y = self.list_y() + i as f32 * ITEM_H - self.scroll;
                    self.mark_in([0.0, y, W, ITEM_H]);
                }
                Some(Act::ForgetAll) => self.mark_in(self.forget_rect()),
                Some(Act::Return) => {
                    if let Some(r) = self.return_rect() {
                        self.mark_in(r);
                    }
                }
                _ => {}
            }
        }
        if self.hover != h {
            self.tip = 0.0;
        }
        self.hover = h;
        self.item_hover = if let Some(Act::Item(i)) = h { Some(i) } else { None };
    }

    /// Les touches de calcul réagissent dès l'appui, les autres au relâchement.
    pub fn pointer_down(&mut self, x: f32, y: f32) -> Effect {
        self.down = self.hit(x, y);
        // Le résultat d'une conversion se copie. Le reste se sélectionne.
        let text = self.down == Some(Act::Caret) || self.down == Some(Act::Copy) && !self.conv.open;
        if text {
            let twice = self.clicked.take().is_some_and(|(t, at)| t.elapsed().as_millis() < 450 && (x - at).abs() < 5.0);
            self.drag = Some((x, false));
            if self.ed.anchor.take().is_some() {
                self.mark(self.display());
            }
            if twice && !self.ed.expr.is_empty() {
                self.drag = None;
                self.down = None;
                self.open_result();
                self.caret_to(x);
                self.ed.select_word();
                return Effect::None;
            }
            self.clicked = Some((std::time::Instant::now(), x));
        }
        match self.down {
            Some(Act::Caret) => {
                self.caret_to(x);
                Effect::None
            }
            Some(a) if instant(a) => {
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
        if self.drag.take().is_some_and(|d| d.1) {
            self.down = None;
            return Effect::None;
        }
        let was = self.down.take();
        match was {
            None | Some(Act::Caret) => Effect::None,
            Some(a) if instant(a) => Effect::None,
            Some(a) if self.hit(x, y) == Some(a) => self.act(a),
            _ => Effect::None,
        }
    }
    /// Rend le résultat affiché corrigeable, chiffre par chiffre. Ctrl + Z le rend.
    fn open_result(&mut self) {
        if self.ed.done {
            let before = self.ed.snap();
            self.ed.open_result();
            self.remember(before, false);
            self.refresh();
            // Le texte change de place : il se cale tout de suite.
            self.size = self.fit.get();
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

    /// Échap ferme ce qui est ouvert, puis efface le calcul.
    pub fn escape(&mut self) -> Effect {
        self.act(if self.notes_open() {
            Act::Understood
        } else if self.opened() {
            Act::Return
        } else if self.conv.open && self.ed.expr.is_empty() {
            Act::Convert
        } else {
            Act::Clear
        })
    }
    /// Touches du clavier qui changent de sens pendant un calcul d'heures : H et « : » écrivent « h ».
    pub fn letter(&self, c: char) -> Option<Act> {
        let typing = self.ed.hours && !self.opened();
        match c {
            'h' | 'H' if !typing => Some(Act::History),
            'h' | 'H' | ':' if typing => Some(Act::Ch(',')),
            _ => None,
        }
    }
    /// Une liste est ouverte : les touches Début et Fin la font défiler.
    pub fn has_list(&self) -> bool {
        self.notes_open() || self.opened()
    }

    fn open(&mut self, kind: Panel) {
        if self.kind != kind || !self.panel_open {
            self.mark_panel();
            // Un autre panneau repart du bas. À droite d'une fenêtre large, seul le contenu change.
            if self.kind != kind && !self.wide() {
                self.panel = 0.0;
            }
            self.kind = kind;
            self.panel_open = true;
            self.panel_t = 0.0;
            self.scroll = 0.0;
            self.scroll_to = 0.0;
            self.settings = (kind == Panel::Settings).then(|| Box::new(Settings::new(&self.prefs)));
            let room = W - 2.0 * PAD - 16.0;
            self.sheet = match kind {
                Panel::Notes => Some(Box::new(Sheet::new(&notes::read(notes::SOURCE), room, true))),
                Panel::Help => Some(Box::new(Sheet::help(room))),
                _ => None,
            };
        }
        self.set_hover(None);
        self.mark_all();
    }
    fn close(&mut self) {
        if self.wide() {
            return self.open(Panel::History);
        }
        self.panel_open = false;
        self.set_hover(None);
        self.mark(self.icons());
    }

    pub fn act(&mut self, a: Act) -> Effect {
        let before = self.ed.snap();
        let e = self.run_act(a);
        if !matches!(a, Act::Undo | Act::Redo | Act::Reopen | Act::Left | Act::Select(_) | Act::SelectAll) {
            self.remember(before, matches!(a, Act::Clear | Act::Delete));
        }
        e
    }
    /// Garde l'état d'avant, si le calcul a changé.
    fn remember(&mut self, before: Snap, clear: bool) {
        if self.ed.differs(&before) {
            self.cleared = clear && !before.is_empty() && self.ed.expr.is_empty();
            if self.undo.len() == UNDO_MAX {
                self.undo.remove(0);
            }
            self.undo.push(before);
            self.redo.clear();
        }
    }

    fn run_act(&mut self, a: Act) -> Effect {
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
                Act::Minimize | Act::Maximize | Act::Close => {}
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
            self.mark(self.display());
        }
        if let Some(r) = self.hover.and_then(|h| self.tip_zone(h)) {
            self.tip = -1.0;
            self.mark(r);
        }
        match a {
            Act::Keep => {
                self.prefs.keep = !self.prefs.keep;
                self.mark_panel();
                return Effect::Save;
            }
            // Le plein écran ne grandit plus. Le réduire rend la fenêtre d'avant.
            Act::Larger if self.full => return Effect::None,
            Act::Smaller | Act::NormalSize if self.full => return Effect::Maximize,
            Act::Smaller | Act::Larger | Act::NormalSize => {
                // Par pas de dix, en retombant sur un compte rond.
                let n = self.prefs.size;
                self.set_size(match a {
                    Act::Smaller => n.saturating_sub(1) / 10 * 10,
                    Act::Larger => n / 10 * 10 + 10,
                    _ => 100,
                }.clamp(SIZES.0, SIZES.1));
                return if a == Act::NormalSize { Effect::Reshape } else { Effect::Resize };
            }
            Act::Inverse => self.ed.inverse(),
            Act::Caret => return Effect::None,
            Act::SelectAll | Act::Select(_) => {
                if self.ed.expr.is_empty() {
                    return Effect::None;
                }
                self.open_result();
                let from = self.ed.anchor.unwrap_or(self.ed.cur);
                match a {
                    Act::Select(Step::Left) => self.ed.left(),
                    Act::Select(Step::Right) => self.ed.right(),
                    Act::Select(Step::Begin) => self.ed.go(0),
                    _ => self.ed.go(usize::MAX),
                }
                self.ed.anchor = Some(if a == Act::SelectAll { 0 } else { from });
                self.caret = true;
                self.mark(self.display());
                return Effect::None;
            }
            Act::Cut => {
                if self.ed.selection().is_none() {
                    return Effect::None;
                }
                self.ed.cut();
            }
            Act::Left | Act::Reopen if self.ed.done => self.step(true),
            Act::Left | Act::Right | Act::Begin | Act::End => {
                if self.ed.expr.is_empty() || self.ed.done {
                    return Effect::None;
                }
                // Une flèche quitte la sélection par le bon bout.
                let sel = self.ed.selection();
                self.ed.anchor = None;
                match (a, sel) {
                    (Act::Left, Some((at, _))) | (Act::Right, Some((_, at))) => {
                        self.ed.go(at);
                        self.mark(self.display());
                        return Effect::None;
                    }
                    _ => {}
                }
                match a {
                    Act::Left => self.ed.left(),
                    Act::Right => self.ed.right(),
                    Act::Begin => self.ed.go(0),
                    _ => self.ed.go(usize::MAX),
                }
                self.caret = true;
                self.mark(self.display());
                return Effect::None;
            }
            Act::Reopen => return Effect::None,
            Act::Delete if self.ed.at_end() && self.ed.selection().is_none() => return self.run_act(Act::Clear),
            Act::Delete => self.ed.delete(),
            Act::Undo => self.step(true),
            Act::Redo => self.step(false),
            Act::Science => {
                self.prefs.science = !self.prefs.science;
                return Effect::Save;
            }
            Act::Angle => {
                self.prefs.rad = !self.prefs.rad;
                self.ed.rad = self.prefs.rad;
                if !self.ed.done {
                    self.refresh();
                }
                return Effect::Save;
            }
            Act::CalcKey => {
                self.prefs.calc_key = !self.prefs.calc_key;
                self.mark_panel();
                return Effect::CalcKey(self.prefs.calc_key);
            }
            Act::Replace => {
                self.prefs.replace = !self.prefs.replace;
                self.mark_panel();
                return Effect::Replace(self.prefs.replace);
            }
            Act::Convert => {
                self.conv.open = !self.conv.open;
                self.conv.t = 0.0;
                self.error = false;
                self.note.clear();
                if self.opened() {
                    self.close();
                }
                self.mark(self.icons());
                if !self.ed.done {
                    self.refresh();
                }
                self.sync_hours();
                self.mark(self.display());
                return if self.conv.open { self.conv_effect() } else { Effect::None };
            }
            Act::Kind(i) => {
                if i != self.conv.kind {
                    self.conv.choose(i);
                }
                return self.converter_changed();
            }
            Act::Unit(i) => {
                if let Panel::Units(s) = self.kind {
                    // La même unité des deux côtés n'a pas de sens : les deux s'échangent.
                    let price = crate::units::is_price(self.conv.kind);
                    if self.conv.unit[1 - s] == i && self.conv.kind != crate::units::HOURS && !price {
                        self.conv.unit.swap(0, 1);
                    }
                    self.conv.unit[s] = i;
                }
                return self.converter_changed();
            }
            Act::Side(0) if crate::units::is_price(self.conv.kind) => return self.run_act(Act::Swap),
            Act::Swap => {
                if crate::units::is_price(self.conv.kind) {
                    self.conv.unit[0] = 1 - self.conv.unit[0];
                } else {
                    self.conv.unit.swap(0, 1);
                }
                self.sync_hours();
                self.mark(self.display());
                self.prefs.convert = self.conv.code();
                return Effect::Save;
            }
            Act::Ch(c) => {
                self.ed.push(if c == ',' && self.ed.hours { 'h' } else { c });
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
                self.caret = false;
            }
            Act::Equals => return if self.equals() { Effect::Record } else { Effect::None },
            Act::Item(i) => {
                if let Some(&(_, v)) = self.history.get(i) {
                    self.ed.recall(v);
                    self.close();
                }
            }
            Act::Understood | Act::Dismiss => return Effect::None,
            Act::History | Act::Themes | Act::Settings | Act::Notes | Act::Help | Act::Kinds | Act::Side(_) => {
                let kind = match a {
                    Act::Help => Panel::Help,
                    Act::Kinds => Panel::Kinds,
                    Act::Side(i) => Panel::Units(i),
                    Act::Notes => Panel::Notes,
                    Act::Themes => Panel::Themes,
                    Act::Settings => Panel::Settings,
                    _ => Panel::History,
                };
                if self.panel_open && self.kind == kind {
                    self.close();
                } else {
                    self.from_settings = matches!(kind, Panel::Themes | Panel::Help) && self.panel_open && self.kind == Panel::Settings;
                    self.open(kind);
                }
                return Effect::None;
            }
            Act::Return => {
                if self.kind == Panel::Notes || matches!(self.kind, Panel::Themes | Panel::Help) && self.from_settings {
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
                return Effect::Forget;
            }
            Act::Pin => {
                self.pinned = !self.pinned;
                self.mark(self.icons());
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
            Act::Maximize => return Effect::Maximize,
            Act::Close => return Effect::Close,
            Act::Copy => {
                if let Err(e) = self.clipboard_text() {
                    self.fail(e);
                    return Effect::None;
                }
                self.copied = 1.4;
                self.mark(self.display());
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
        let before = self.ed.snap();
        self.ed.paste(t);
        self.remember(before, false);
        self.refresh();
    }

    /// Un pas en arrière, ou en avant.
    fn step(&mut self, back: bool) {
        let from = if back { &mut self.undo } else { &mut self.redo };
        let Some(s) = from.pop() else { return };
        let now = self.ed.snap();
        self.ed.restore(s);
        if back { &mut self.redo } else { &mut self.undo }.push(now);
        self.cleared = false;
        self.caret = !self.ed.done;
    }
    fn conv_effect(&self) -> Effect {
        if self.conv.kind == crate::units::MONEY { Effect::Rates } else { Effect::Save }
    }
    fn converter_changed(&mut self) -> Effect {
        self.prefs.convert = self.conv.code();
        self.sync_hours();
        self.close();
        self.mark(self.display());
        self.conv_effect()
    }

    /// Vrai si un calcul est entré dans l'historique.
    fn equals(&mut self) -> bool {
        self.mark(self.display());
        if self.panel_open && self.kind == Panel::History {
            self.mark_panel();
        }
        match self.ed.equals() {
            Ok(Some((text, v))) => {
                self.main = self.ed.text();
                self.top = text.clone();
                self.caret = false;
                self.note.clear();
                self.error = false;
                self.settle = if self.motion() { 0.0 } else { 1.0 };
                self.mark_wave();
                self.wave = 0.0;
                self.slide = 1.0;
                self.history.insert(0, (text, v));
                self.history.truncate(HISTORY_MAX);
                return true;
            }
            Ok(None) => {}
            Err(e) => self.fail(e),
        }
        false
    }

    fn refresh(&mut self) {
        self.mark(self.display());
        // Dans une fenêtre large, on tape pendant que les remises montrent leur prix.
        if matches!(self.kind, Panel::Units(_)) {
            self.mark_panel();
        }
        self.error = false;
        self.settle = 1.0;
        let main = if self.ed.expr.is_empty() { "0".into() } else { self.ed.text() };
        if main != self.main {
            self.before = std::mem::replace(&mut self.main, main);
            // Un ajout ou un effacement glisse. Un nouveau calcul s'affiche d'un coup.
            let near = self.before.starts_with(self.main.as_str()) || self.main.starts_with(self.before.as_str());
            self.slide = if near && self.before != "0" { 0.0 } else { 1.0 };
        }
        self.top.clear();
        let note = self.ed.preview().map(|v| engine::show(v, self.ed.hours)).unwrap_or_default();
        if self.note.is_empty() {
            self.note_t = 0.0;
        }
        self.note = note;
    }

    /// Texte à copier : le résultat affiché ou l'aperçu. Un calcul impossible n'a rien à copier.
    pub fn clipboard_text(&self) -> Result<String, engine::Error> {
        if let Some((a, b)) = self.ed.selection() {
            let ((t, a), (_, b)) = (self.ed.text_at(a), self.ed.text_at(b));
            return Ok(t[a..b].replace(['\u{2009}', '\u{202f}'], ""));
        }
        if self.conv.open {
            // Sans taux de change, il n'y a rien à copier.
            let hours = self.conv.in_time(1);
            return self.converted()?.map(|v| if hours { engine::format_time(v) } else { engine::plain(v) }).ok_or(engine::Error::Syntax);
        }
        if self.ed.expr.is_empty() {
            return Ok("0".into());
        }
        self.ed.eval().map(engine::plain)
    }
    fn fail(&mut self, e: engine::Error) {
        self.note = e.message().into();
        self.error = true;
        self.shake = 0.0;
        self.note_t = 0.0;
        self.mark(self.display());
    }
    pub fn copy(&mut self) -> Effect {
        self.act(Act::Copy)
    }

    /// Avance les animations et note les zones qui bougent. Renvoie faux quand tout est arrêté : la fenêtre peut dormir.
    pub fn tick(&mut self, dt: f32) -> bool {
        let dt = if self.motion() { dt.min(0.05) } else { 10.0 };
        let mut busy = false;
        for i in 0..self.keys.len() {
            let hidden = self.covers(self.keys[i].r[1]);
            let k = &mut self.keys[i];
            let over = self.hover == Some(k.act) && !hidden;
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

        if chase(&mut self.sci, self.prefs.science as u8 as f32, 15.0, dt) {
            self.place();
            self.mark(self.keyboard());
            busy = true;
        }
        if self.conv.open && run(&mut self.conv.t, 1.0, dt / 0.22) {
            self.mark(self.display());
            busy = true;
        }
        if let Some(r) = self.hover.and_then(|h| self.tip_zone(h)).filter(|_| self.tip >= 0.0) {
            // Le nom d'un bouton attend un peu avant d'arriver.
            if run(&mut self.tip, 1.0, dt / 0.6) {
                busy = true;
                if self.tip > TIP {
                    self.mark(r);
                }
            }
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
            self.mark(self.display());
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
            self.mark(self.keyboard());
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
    /// Comme `draw_changes`, avec un tampon de `rows` lignes seulement. `show` reçoit chaque morceau fini :
    /// le tampon, sa place en pixels, et la première ligne gardée dans le tampon.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_bands(&mut self, buf: &mut [u32], w: i32, h: i32, rows: i32, s: f32, fonts: &Fonts, mut show: impl FnMut(&[u32], [i32; 4], i32)) {
        for i in 0..std::mem::take(&mut self.dirty_n) {
            let p = Canvas::pixels(self.dirty[i], s, w, h);
            let mut y = p[1];
            while y < p[3] && p[0] < p[2] {
                let r = [p[0], y, p[2], (y + rows).min(p[3])];
                let mut c = Canvas::band(buf, w, h, (y, rows), s, fonts);
                c.set_pixels(r);
                self.draw(&mut c);
                show(buf, r, y);
                y += rows;
            }
        }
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
        let wide = self.wide();
        let covered = self.panel >= 1.0 && self.top() == SETTINGS_Y && !wide;
        if c.touches(self.display()) && !covered {
            c.at.1 = self.drop();
            if self.conv.open {
                self.draw_convert(c, p);
            } else {
                self.draw_display(c, p);
            }
            c.at.1 = 0.0;
        }
        if self.panel < 1.0 || wide {
            let (eq, reach, cw, more) = (self.eq_center(), self.reach(), self.cw(), self.extra());
            for k in self.keys.iter().filter(|k| k.style != Style::Icon) {
                let (cx, cy) = (k.r[0] + k.r[2] / 2.0, k.r[1] + k.r[3] / 2.0);
                if !c.touches([k.r[0] - 4.0, k.r[1] - 4.0, k.r[2] + 8.0, k.r[3] + 30.0]) {
                    continue;
                }
                // Onde après « = » : elle part de la touche et traverse le clavier.
                let wave = wave_on(k, eq, self.wave, reach);
                // Ouverture : les touches montent l'une après l'autre, depuis le haut à gauche.
                let delay = ((cy - 206.0 - more) / 330.0).min(1.0) * 0.22 + cx / cw * 0.1;
                let seen = ease((self.intro - delay) / 0.23);
                let seen = if k.sci { seen * self.sci } else { seen };
                let on = k.act == Act::Science && self.prefs.science || k.act == Act::Angle && self.ed.rad || k.act == Act::Ch(',') && self.ed.hours;
                draw_key(c, p, k, wave, seen, on);
            }
        }
        if self.panel > 0.0 && c.touches(self.panel_rect()) {
            self.draw_panel(c, p);
        }
        if c.touches(self.icons()) {
            for k in self.keys.iter().filter(|k| k.style == Style::Icon) {
                if c.touches(grow(k.r, 4.0)) {
                    self.draw_icon(c, p, k);
                }
            }
            self.draw_pill(c, p);
        }
        self.draw_tip(c, p);
        if let Some(m) = &self.modal {
            m.draw(c, p);
        }
        // En plein écran, la fenêtre touche les bords de l'écran.
        if !self.full {
            c.finish(RADIUS, p.border, 0.55);
        }
    }

    /// Bords du calcul, taille la plus grande et la plus petite.
    fn zone(&self) -> (f32, f32, f32, f32) {
        if self.conv.open { (convert::VALUE, self.cw() - PAD - 13.0, 27.0, 16.0) } else { (PAD + 8.0, self.cw() - PAD - 8.0, BIG, 25.0) }
    }
    /// Le curseur se voit seulement pendant une correction.
    fn caret_on(&self) -> bool {
        self.caret && !self.ed.done && !self.ed.expr.is_empty()
    }
    /// Décalage vers la droite pour garder le curseur visible dans un long calcul, et sa distance au bord gauche du texte.
    fn caret_shift(&self, fonts: &Fonts, size: f32) -> (f32, f32) {
        let (x0, x1, ..) = self.zone();
        let (t, at) = self.ed.text_at(self.ed.cur);
        let (w, caret) = (fonts.measure(&t, size, Regular), fonts.measure(&t[..at], size, Regular));
        ((w - caret - (x1 - x0 - 18.0)).clamp(0.0, (w - (x1 - x0)).max(0.0)), caret)
    }
    /// Met le curseur au plus près du point cliqué.
    fn caret_to(&mut self, x: f32) {
        if self.ed.done {
            self.act(Act::Reopen);
        }
        if self.ed.expr.is_empty() {
            return;
        }
        let fonts = Fonts::load();
        let (x0, x1, big, min) = self.zone();
        let w = fonts.measure(&self.main, big, Regular);
        let size = (big * ((x1 - x0) / w.max(1.0)).min(1.0)).max(min);
        let shift = if self.caret_on() { self.caret_shift(&fonts, size).0 } else { 0.0 };
        let left = x1 + shift - fonts.measure(&self.main, size, Regular);
        let far = |i: usize| {
            let (t, at) = self.ed.text_at(i);
            (left + fonts.measure(&t[..at], size, Regular) - x).abs()
        };
        let best = (0..=self.ed.expr.len()).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or(0);
        self.ed.go(best);
        self.caret = true;
        self.mark(self.display());
    }

    /// Le calcul en cours, aligné à droite, avec son curseur. `y` est le milieu de la ligne.
    fn draw_line(&self, c: &mut Canvas, p: &Palette, size: Option<f32>, dx: f32, y: f32, color: u32, bg: u32) {
        let (x0, x1, big, min) = self.zone();
        let room = x1 - x0;
        let size = size.unwrap_or_else(|| (big * (room / c.measure(&self.main, big, Regular).max(1.0)).min(1.0)).max(min));
        let w = c.measure(&self.main, size, Regular);
        let (shift, caret) = if self.caret_on() { self.caret_shift(c.fonts, size) } else { (0.0, 0.0) };
        let left = x1 + shift - w;
        self.text_x.set(left.max(x0));
        let base = y + size * 0.36;
        if let Some((a, b)) = self.ed.selection() {
            let at = |i: usize| {
                let (t, i) = self.ed.text_at(i);
                (left + dx + c.measure(&t[..i], size, Regular)).clamp(x0 - 1.0, x1 + 1.0)
            };
            let (a, b) = (at(a), at(b));
            c.rrect(a, base - size * 0.86, b - a, size * 1.12, 5.0, p.accent, 0.38);
        }
        c.clip(x0, y - big * 0.8, room + 2.0, big * 1.6);
        c.text(&self.main, left + dx, base, size, Regular, color, 1.0);
        if self.caret_on() {
            c.rrect(left + caret + dx - 1.0, base - size * 0.82, 2.0, size * 1.04, 1.0, p.accent, 1.0);
        }
        c.unclip();
        // Le calcul continue derrière les bords.
        if left < x0 - 1.0 {
            fade(c, bg, x0, y - size * 0.7, size * 1.4, true);
        }
        if shift > 1.0 {
            fade(c, bg, x1 - 26.0, y - size * 0.7, size * 1.4, false);
        }
    }

    fn draw_display(&self, c: &mut Canvas, p: &Palette) {
        let (x0, x1, ..) = self.zone();
        let room = x1 - x0;
        let (top_y, main_y, note_y) = (88.0, 146.0, 182.0);
        let t = ease(self.settle);
        let bg = |y: f32| mix(p.bg_top, p.bg_bottom, (y + self.drop()) / self.h);

        // Taille du texte principal selon la place.
        let fonts = c.fonts;
        let fit = |s: &str| {
            let w = fonts.measure(s, BIG, Regular);
            (BIG * (room / w.max(1.0)).min(1.0)).max(25.0)
        };
        let target = fit(&self.main);
        self.fit.set(target);
        c.clip(x0, 44.0, room + 2.0, 150.0);
        if self.ghost_t < 1.0 {
            c.opacity = 1.0 - self.ghost_t;
            let size = fit(&self.ghost);
            c.text_right(&self.ghost, x1, main_y - 34.0 * ease(self.ghost_t), size, Regular, p.text, 1.0);
            c.opacity = ease(self.ghost_t);
        }
        if !self.top.is_empty() {
            let from = fit(&self.top);
            let s = lerp(from, SMALL, t);
            let quiet = if self.hover == Some(Act::Reopen) { p.op_ink } else { p.dim };
            c.text_right(&self.top, x1, lerp(main_y, top_y, t), s, Regular, mix(p.text, quiet, t), 1.0);
        }
        let shake = if self.shake < 1.0 { (self.shake * 22.0).sin() * 9.0 * (1.0 - self.shake) } else { 0.0 };
        if self.top.is_empty() {
            let mut dx = shake;
            if self.slide < 1.0 && !self.caret_on() {
                dx += (c.measure(&self.main, self.size, Regular) - c.measure(&self.before, self.size, Regular)) * (1.0 - ease(self.slide));
            }
            let color = if self.ed.expr.is_empty() { mix(p.text, p.dim, 0.35) } else { p.text };
            c.unclip();
            self.draw_line(c, p, Some(self.size), dx, main_y - self.size * 0.36, color, bg(126.0));
        } else {
            // Le résultat dépasse un peu sa place, puis se pose.
            let pop = (self.settle * std::f32::consts::PI).sin() * 0.05;
            let s = lerp(SMALL + 1.0, target, t) * (1.0 + pop);
            c.text_right(&self.main, x1 + shake, lerp(note_y, main_y, t), s, Regular, mix(p.accent, p.text, t), 1.0);
            c.unclip();
            if c.measure(&self.main, s, Regular) > room + 1.0 {
                fade(c, bg(126.0), x0, main_y - 34.0, 46.0, true);
            }
            if c.measure(&self.top, SMALL, Regular) > room + 1.0 && t > 0.9 {
                fade(c, bg(83.0), x0, top_y - 18.0, 26.0, true);
            }
        }
        c.opacity = 1.0;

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
        } else if self.can_undo_clear() {
            c.opacity = ease(self.ghost_t);
            let [x, y, w, h] = self.undo_rect();
            c.rrect(x, y, w, h, 10.0, p.text, if self.hover == Some(Act::Undo) { 0.1 } else { 0.0 });
            c.text_right("Annuler", x + w - 8.0, y + 19.0, 14.0, Medium, p.op_ink, 1.0);
            let (cx, cy) = (x + 19.0, y + h / 2.0);
            c.polyline(&[(cx + 5.0, cy + 5.0), (cx + 5.0, cy - 1.5), (cx - 5.0, cy - 1.5)], 1.7, p.op_ink, 1.0);
            c.polyline(&[(cx - 1.5, cy - 5.0), (cx - 5.0, cy - 1.5), (cx - 1.5, cy + 2.0)], 1.7, p.op_ink, 1.0);
        }
        c.opacity = 1.0;
    }

    /// Place du nom d'un bouton.
    fn tip_zone(&self, a: Act) -> Option<[f32; 4]> {
        tip_text(a).filter(|_| !self.panel_open || self.wide())?;
        let k = self.keys.iter().find(|k| k.act == a)?;
        Some([0.0, if k.style == Style::Icon { 41.0 } else { k.r[1] - 27.0 }, self.cw(), 26.0])
    }
    fn draw_tip(&self, c: &mut Canvas, p: &Palette) {
        let Some(a) = self.hover.filter(|_| self.tip > TIP) else { return };
        let (Some(t), Some(zone), Some(k)) = (tip_text(a), self.tip_zone(a), self.keys.iter().find(|k| k.act == a)) else { return };
        if !c.touches(zone) {
            return;
        }
        c.opacity = ease((self.tip - TIP) / (1.0 - TIP));
        let w = c.measure(t, 12.5, Medium) + 18.0;
        let x = (k.r[0] + k.r[2] / 2.0 - w / 2.0).clamp(6.0, self.cw() - 6.0 - w);
        c.rrect(x, zone[1] + 1.0, w, 24.0, 8.0, mix(p.text, p.bg_top, 0.06), 1.0);
        c.text(t, x + 9.0, zone[1] + 17.4, 12.5, Medium, p.bg_top, 1.0);
        c.opacity = 1.0;
    }

    fn draw_icon(&self, c: &mut Canvas, p: &Palette, k: &Key) {
        let [x, y, w, h] = k.r;
        let active = match k.act {
            Act::Pin => self.pinned,
            Act::History => self.panel_open && self.kind == Panel::History,
            Act::Themes => self.panel_open && self.kind == Panel::Themes,
            Act::Settings => self.panel_open && matches!(self.kind, Panel::Settings | Panel::Notes | Panel::Help),
            Act::Convert => self.conv.open,
            _ => false,
        };
        let close = k.act == Act::Close;
        let tint = if close { 0xd9_3f_31 } else { p.text };
        c.rrect(x, y, w, h, 9.0, tint, k.hover * if close { 0.95 } else { 0.1 } + k.press * 0.08);
        let over = if close { 0xff_ff_ff } else { p.text };
        let color = if active { p.accent } else { mix(p.dim, over, k.hover) };
        let (cx, cy) = (x + w / 2.0, y + h / 2.0);
        if k.act == Act::Maximize && self.full {
            // Deux fenêtres : le bouton rend la taille d'avant.
            c.polyline(&[(cx - 2.5, cy - 3.0), (cx - 2.5, cy - 5.0), (cx + 5.0, cy - 5.0), (cx + 5.0, cy + 2.5), (cx + 3.0, cy + 2.5)], 1.5, color, 1.0);
            c.polyline(&square(cx - 1.2, cy + 1.2, 3.8), 1.5, color, 1.0);
            return;
        }
        draw_glyph(c, k.act, cx, cy, k.ripple, color);
    }

    fn draw_pill(&self, c: &mut Canvas, p: &Palette) {
        if self.pill <= 0.001 {
            return;
        }
        let [x, y, w, h] = Self::pill_rect();
        let y = y - (1.0 - self.pill) * 12.0;
        let quiet = mix(p.key_op, p.glow, self.pill_hover * 0.1);
        let (text, fill, ink) = match (&self.phase, &self.news) {
            (Phase::Ready, Some(_)) => ("Installer".to_string(), mix(p.accent, p.glow, self.pill_hover * 0.16), p.accent_ink),
            (Phase::Downloading(n), _) => (format!("{n} %"), p.key_op, p.op_ink),
            (Phase::Installing, _) => ("Patiente…".into(), p.key_op, p.op_ink),
            (Phase::Failed, _) => ("Réessayer".into(), quiet, p.danger),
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
        let dy = (1.0 - self.panel) * (self.h - top);
        let y = top + dy;
        let [px, _, pw, ph] = self.panel_rect();
        // Il dépasse en bas, et à droite dans une fenêtre large : seuls ses coins visibles sont ronds.
        c.rrect(px, y, pw + if self.wide() { 30.0 } else { 0.0 }, ph + 30.0, 18.0, p.panel, 1.0);
        c.at.0 = self.left();
        let title = match self.kind {
            Panel::History => "Historique",
            Panel::Themes => "Thèmes",
            Panel::Settings => "Paramètres",
            Panel::Notes => "Historique des mises à jour",
            Panel::Help => "Comment utiliser Calco",
            Panel::Kinds => "Que veux tu calculer ?",
            Panel::Units(_) if self.conv.kind == crate::units::VAT => "Quel taux de TVA ?",
            Panel::Units(_) if self.conv.kind == crate::units::SALE => "Quelle remise ?",
            Panel::Units(0) => "Convertir depuis",
            Panel::Units(_) => "Convertir vers",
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
            let [fx, fy, fw, fh] = self.forget_rect();
            if self.hover == Some(Act::ForgetAll) {
                c.rrect(fx, fy + dy, fw, fh, 9.0, p.danger, 0.14);
            }
            c.text_center("Effacer", fx + fw / 2.0, fy + dy + 21.0, 14.0, Medium, p.danger, 1.0);
        }

        c.clip(0.0, self.list_y() + dy, W, self.list_h());
        match self.kind {
            Panel::History => self.draw_history(c, p, dy),
            Panel::Themes => self.draw_themes(c, p, dy),
            Panel::Settings => self.draw_settings(c, p, dy),
            Panel::Kinds | Panel::Units(_) => self.draw_picks(c, p, dy),
            Panel::Notes | Panel::Help => {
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
        c.at.0 = 0.0;
    }

    fn draw_history(&self, c: &mut Canvas, p: &Palette, dy: f32) {
        if self.history.is_empty() {
            let (a, d) = self.arrive(0);
            c.text_center("Tes calculs arrivent ici", W / 2.0, self.list_y() + self.list_h() * 0.435 + dy + d, 16.0, Regular, p.dim, a);
            return;
        }
        let first = (self.scroll / ITEM_H) as usize;
        for (i, (text, v)) in self.history.iter().enumerate().skip(first).take((self.list_h() / ITEM_H) as usize + 2) {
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
            let (rx, val) = (W - PAD - 8.0, engine::show(*v, text.contains('h')));
            c.text_right(&shorten(c, text, 14.0, room), rx, iy + 22.0, 14.0, Regular, p.dim, 1.0);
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
        c.text("Suivre Windows", x + 13.0, y + 21.0, 14.5, Medium, p.text, 1.0);
        let pair = format!("{} la nuit, {} le jour", NAMES[self.prefs.dark], NAMES[self.prefs.light]);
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
            c.text(name, x + 13.0, y + 26.0, 14.0, Medium, t.text, 1.0);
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

/// Part du délai avant que le nom d'un bouton apparaisse.
const TIP: f32 = 0.75;
/// Nom d'un bouton sans texte, avec sa touche au clavier.
fn tip_text(a: Act) -> Option<&'static str> {
    Some(match a {
        Act::History => "Historique (H)",
        Act::Themes => "Thèmes (T)",
        Act::Pin => "Toujours au dessus",
        Act::Settings => "Paramètres et aide (S)",
        Act::Convert => "Convertir, TVA, remises (C)",
        Act::Maximize => "Plein écran (F11)",
        Act::Science => "Fonctions scientifiques (F)",
        Act::Angle => "Degrés ou radians",
        _ => return None,
    })
}

/// Touches qui réagissent dès l'appui.
fn instant(a: Act) -> bool {
    matches!(a, Act::Ch(_) | Act::Paren | Act::Sign | Act::Back | Act::Clear | Act::Equals | Act::Inverse)
}

/// Contour d'un carré, `r` étant la moitié de son côté.
fn square(cx: f32, cy: f32, r: f32) -> [(f32, f32); 5] {
    [(cx - r, cy - r), (cx + r, cy - r), (cx + r, cy + r), (cx - r, cy + r), (cx - r, cy - r)]
}

/// Dessin d'un bouton du haut, centré sur un point. `ripple` va de 0 à 1 après un clic.
fn draw_glyph(c: &mut Canvas, a: Act, cx: f32, cy: f32, ripple: f32, color: u32) {
    let l = 1.6;
    match a {
        Act::History => {
            c.ring(cx, cy, 7.0, l, color, 1.0);
            // L'aiguille fait un tour au clic.
            let turn = -std::f32::consts::FRAC_PI_2 + ease(ripple) * std::f32::consts::TAU;
            c.line((cx, cy + 0.3), (cx + 4.2 * turn.cos(), cy + 0.3 + 4.2 * turn.sin()), l, color, 1.0);
            c.line((cx, cy + 0.3), (cx + 3.0, cy + 1.8), l, color, 1.0);
        }
        Act::Themes => {
            c.ring(cx, cy, 7.0, l, color, 1.0);
            let old = c.clip_more(cx, cy - 8.0, 9.0, 16.0);
            c.rrect(cx - 7.0, cy - 7.0, 14.0, 14.0, 7.0, color, 1.0);
            c.restore(old);
        }
        Act::Pin => {
            // L'épingle se plante au clic.
            let cy = cy - (1.0 - ease(ripple)) * 4.0;
            c.line((cx - 3.0, cy - 7.0), (cx + 3.0, cy - 7.0), l, color, 1.0);
            c.polyline(&[(cx - 2.3, cy - 7.0), (cx - 2.3, cy - 2.0), (cx - 5.0, cy + 1.6), (cx + 5.0, cy + 1.6), (cx + 2.3, cy - 2.0), (cx + 2.3, cy - 7.0)], l, color, 1.0);
            c.line((cx, cy + 1.6), (cx, cy + 7.2), l, color, 1.0);
        }
        Act::Settings => {
            // L'engrenage tourne d'un cran au clic.
            let turn = ease(ripple) * std::f32::consts::FRAC_PI_4;
            c.ring(cx, cy, 5.1, l, color, 1.0);
            c.ring(cx, cy, 1.9, 1.4, color, 1.0);
            for i in 0..8 {
                let a = turn + i as f32 * std::f32::consts::FRAC_PI_4;
                let (sin, cos) = a.sin_cos();
                c.line((cx + 5.9 * cos, cy + 5.9 * sin), (cx + 7.0 * cos, cy + 7.0 * sin), 2.2, color, 1.0);
            }
        }
        Act::Convert => {
            // Les flèches glissent au clic.
            let d = (1.0 - ease(ripple)) * 5.0;
            for (s, y) in [(1.0, -3.2), (-1.0, 3.2)] {
                c.line((cx - s * (6.5 + d), cy + y), (cx + s * (6.5 - d), cy + y), l, color, 1.0);
                c.line((cx + s * (6.5 - d), cy + y), (cx + s * (3.2 - d), cy + y - s * 3.4), l, color, 1.0);
            }
        }
        Act::Minimize => c.line((cx - 5.0, cy), (cx + 5.0, cy), l, color, 1.0),
        Act::Maximize => c.polyline(&square(cx, cy, 4.5), l, color, 1.0),
        _ => {
            c.line((cx - 4.5, cy - 4.5), (cx + 4.5, cy + 4.5), l, color, 1.0);
            c.line((cx - 4.5, cy + 4.5), (cx + 4.5, cy - 4.5), l, color, 1.0);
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

/// Efface doucement le bord gauche ou droit d'un texte trop long.
fn fade(c: &mut Canvas, bg: u32, x: f32, y: f32, h: f32, left: bool) {
    for i in 0..28 {
        c.clip(x + i as f32, y, 1.0, h);
        let t = i as f32 / 28.0;
        c.rrect(x + i as f32 - 4.0, y - 4.0, 9.0, h + 8.0, 0.0, bg, if left { 1.0 - t } else { t });
    }
    c.unclip();
}

fn draw_key(c: &mut Canvas, p: &Palette, k: &Key, wave: f32, seen: f32, on: bool) {
    if seen <= 0.0 {
        return;
    }
    let [x, y, w, h] = k.r;
    let y = y + (1.0 - seen) * 22.0;
    c.opacity = seen;
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let (fill, ink) = match k.style {
        Style::Digit => (p.key, if on { p.accent } else { p.text }),
        Style::Op => (p.key_op, p.op_ink),
        Style::Equals => (p.accent, p.accent_ink),
        Style::Clear => (p.key_op, p.danger),
        _ if on => (p.key_op, p.accent),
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
        Act::Ch(f @ ('i' | 'o' | 'a')) => {
            let t = match f {
                'i' => "sin",
                'o' => "cos",
                _ => "tan",
            };
            let w = c.measure(t, 15.0, Medium);
            let x = cx - (w + 11.0) / 2.0;
            c.text(t, x, cy + 5.5, 15.0, Medium, ink, 1.0);
            c.text("−1", x + w + 1.0, cy - 0.5, 9.5, Medium, ink, 1.0);
        }
        Act::Ch('s') => label(c, "sin", 15.0, Medium),
        Act::Ch('c') => label(c, "cos", 15.0, Medium),
        Act::Ch('t') => label(c, "tan", 15.0, Medium),
        Act::Ch('n') => label(c, "ln", 15.0, Medium),
        Act::Ch('g') => label(c, "log", 15.0, Medium),
        Act::Ch('!') => label(c, "n!", 15.0, Medium),
        Act::Ch('e') => label(c, "e", 17.0, Medium),
        Act::Ch(',') if on => label(c, "h", 23.0, Medium),
        Act::Inverse => label(c, "1/x", 15.0, Medium),
        Act::Science => label(c, "f(x)", 16.0, Medium),
        Act::Angle => label(c, if on { "Rad" } else { "Deg" }, 15.0, Medium),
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
mod tests;
