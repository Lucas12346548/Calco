//! Panneau des paramètres. Créé à l'ouverture, libéré à la fermeture.
use super::*;
use crate::version;

pub(super) const NOTE: f32 = 13.0;
const CARD_X: f32 = PAD;
const CARD_W: f32 = W - 2.0 * PAD;
const IN: f32 = 14.0;
pub(super) const NOTE_W: f32 = CARD_W - 2.0 * IN - 12.0;
pub(super) const ROW: f32 = 48.0;
const LINE: f32 = 18.0;
/// Débuts des blocs dans la liste.
const LOOK_Y: f32 = 24.0;
const LANG_Y: f32 = LOOK_Y + 3.0 * ROW + 40.0;
const UPD_Y: f32 = LANG_Y + 2.0 * ROW + 40.0;
const INFO_Y: f32 = UPD_Y + ROW + 6.0;
const CHECK_Y: f32 = INFO_Y + 3.0 * 27.0 + 6.0;
const CHECK_H: f32 = 38.0;
const NEWS_Y: f32 = CHECK_Y + CHECK_H + 30.0;
/// Espace avant la ligne « Historique des mises à jour ».
const GAP: f32 = 8.0;

type Rows = [Option<(Act, [f32; 4])>; 9];

pub(super) struct Settings {
    hover: [f32; 9],
    /// Position des interrupteurs.
    on: [f32; 4],
}

fn slot(a: Option<Act>) -> Option<usize> {
    Some(match a? {
        Act::Themes => 0,
        Act::Follow => 1,
        Act::Animations => 2,
        Act::Auto => 3,
        Act::Check => 4,
        Act::Update => 5,
        Act::Notes => 6,
        Act::Languages => 7,
        Act::FollowLanguage => 8,
        _ => return None,
    })
}

impl Settings {
    pub fn new(p: &Prefs) -> Self {
        Self { hover: [0.0; 9], on: Self::switches(p) }
    }
    fn switches(p: &Prefs) -> [f32; 4] {
        [p.follow, p.animations, p.auto, p.language_auto].map(|b| b as u8 as f32)
    }
    pub fn tick(&mut self, hover: Option<Act>, p: &Prefs, dt: f32) -> bool {
        let over = slot(hover);
        let mut busy = false;
        for (i, h) in self.hover.iter_mut().enumerate() {
            busy |= chase(h, (over == Some(i)) as u8 as f32, 20.0, dt);
        }
        for (v, to) in self.on.iter_mut().zip(Self::switches(p)) {
            busy |= chase(v, to, 18.0, dt);
        }
        busy
    }
}

impl Ui {
    /// Zones cliquables dans la liste, bas du bloc des mises à jour et hauteur totale.
    pub(super) fn settings_rows(&self) -> (Rows, f32, f32) {
        let (mut rows, end) = self.update_rows();
        rows[6] = Some((Act::Notes, [CARD_X, end + GAP, CARD_W, ROW]));
        (rows, end, end + GAP + ROW + 4.0)
    }
    fn update_rows(&self) -> (Rows, f32) {
        let row = |a, y| Some((a, [CARD_X, y, CARD_W, ROW]));
        let mut rows = [row(Act::Themes, LOOK_Y), row(Act::Follow, LOOK_Y + ROW), row(Act::Animations, LOOK_Y + 2.0 * ROW), None, None, None, None, row(Act::Languages, LANG_Y), row(Act::FollowLanguage, LANG_Y + ROW)];
        if !self.can_update {
            return (rows, UPD_Y + 50.0 + 3.0 * LINE);
        }
        rows[3] = row(Act::Auto, UPD_Y);
        rows[4] = Some((Act::Check, [CARD_X + IN, CHECK_Y, CARD_W - 2.0 * IN, CHECK_H]));
        let Some(n) = &self.news else { return (rows, NEWS_Y) };
        let y = NEWS_Y + 30.0 + n.lines.len() as f32 * LINE;
        rows[5] = Some((Act::Update, [CARD_X + IN, y, CARD_W - 2.0 * IN, 40.0]));
        (rows, y + 60.0)
    }

    /// Une phrase courte sur l'état de la recherche.
    fn message(&self, p: &Palette) -> (&'static str, u32) {
        match self.phase {
            Phase::Idle | Phase::Checking => ("", p.dim),
            Phase::UpToDate => (tr::UPDATE_UP_TO_DATE.t(), p.op_ink),
            Phase::Offline => (tr::UPDATE_OFFLINE.t(), p.danger),
            Phase::Unreachable => (tr::UPDATE_UNREACHABLE.t(), p.danger),
            Phase::Ready => (tr::UPDATE_READY.t(), p.op_ink),
            Phase::Downloading(_) => (tr::UPDATE_DOWNLOADING.t(), p.dim),
            Phase::Installing => (tr::UPDATE_RESTART.t(), p.dim),
            Phase::Failed => (tr::UPDATE_FAILED.t(), p.danger),
        }
    }

    pub(super) fn draw_settings(&self, c: &mut Canvas, p: &Palette, dy: f32) {
        let Some(s) = &self.settings else { return };
        let (rows, end, _) = self.settings_rows();
        let y0 = self.list_y() + dy - self.scroll;
        let (x, right) = (CARD_X + IN, CARD_X + CARD_W - IN);
        let card = mix(p.panel, p.key, 0.75);

        // Apparence
        let (a, d) = self.arrive(0);
        c.opacity = a;
        let y = y0 + d;
        c.text(tr::SETTINGS_APPEARANCE.t(), CARD_X + 8.0, y + 14.0, 12.5, Medium, p.dim, 1.0);
        c.rrect(CARD_X, y + LOOK_Y, CARD_W, 3.0 * ROW, 14.0, card, 1.0);
        for i in 0..3 {
            self.row_glow(c, p, y + LOOK_Y + i as f32 * ROW, s.hover[i]);
            if i > 0 {
                c.rrect(x, y + LOOK_Y + i as f32 * ROW - 0.5, CARD_W - 2.0 * IN, 1.0, 0.0, p.dim, 0.18);
            }
        }
        let base = |i: usize| y + LOOK_Y + i as f32 * ROW;
        c.text(tr::SETTINGS_THEME.t(), x, base(0) + 29.0, 14.5, Regular, p.text, 1.0);
        let cy = base(0) + ROW / 2.0;
        Self::chevron(c, p, right, cy);
        c.text_right(NAMES[self.to].t(), right - 14.0, base(0) + 29.0, 14.0, Regular, p.dim, 1.0);
        let light = if self.prefs.follow { tr::THEME_FOLLOW_ON.t() } else { tr::THEME_FOLLOW_OFF.t() };
        Self::two_lines(c, p, x, base(1), tr::THEME_FOLLOW.t(), light);
        Self::draw_switch(c, p, right, base(1) + ROW / 2.0, s.on[0]);
        let why = if self.system_motion { tr::SETTINGS_ANIMATIONS_HINT.t() } else { tr::SETTINGS_ANIMATIONS_WINDOWS.t() };
        Self::two_lines(c, p, x, base(2), tr::SETTINGS_ANIMATIONS.t(), why);
        Self::draw_switch(c, p, right, base(2) + ROW / 2.0, s.on[1]);

        // Langue
        let (a, d) = self.arrive(2);
        c.opacity = a;
        let y = y0 + d;
        c.text(tr::SETTINGS_LANGUAGE.t(), CARD_X + 8.0, y + LANG_Y - 10.0, 12.5, Medium, p.dim, 1.0);
        c.rrect(CARD_X, y + LANG_Y, CARD_W, 2.0 * ROW, 14.0, card, 1.0);
        self.row_glow(c, p, y + LANG_Y, s.hover[7]);
        self.row_glow(c, p, y + LANG_Y + ROW, s.hover[8]);
        c.rrect(x, y + LANG_Y + ROW - 0.5, CARD_W - 2.0 * IN, 1.0, 0.0, p.dim, 0.18);
        c.text(tr::SETTINGS_LANGUAGE.t(), x, y + LANG_Y + 29.0, 14.5, Regular, p.text, 1.0);
        Self::chevron(c, p, right, y + LANG_Y + ROW / 2.0);
        c.text_right(langue::language().name, right - 14.0, y + LANG_Y + 29.0, 14.0, Regular, p.dim, 1.0);
        Self::two_lines(c, p, x, y + LANG_Y + ROW, tr::SETTINGS_LANGUAGE_FOLLOW.t(), tr::SETTINGS_LANGUAGE_FOLLOW_HINT.t());
        Self::draw_switch(c, p, right, y + LANG_Y + ROW * 1.5, s.on[3]);

        // Mises à jour
        let (a, d) = self.arrive(3);
        c.opacity = a;
        let y = y0 + d;
        c.text(tr::UPDATE_TITLE.t(), CARD_X + 8.0, y + UPD_Y - 10.0, 12.5, Medium, p.dim, 1.0);
        c.rrect(CARD_X, y + UPD_Y, CARD_W, end - UPD_Y, 14.0, card, 1.0);
        let hy = y + end + GAP;
        c.rrect(CARD_X, hy, CARD_W, ROW, 14.0, card, 1.0);
        self.row_glow(c, p, hy, s.hover[6]);
        c.text(tr::MENU_VERSIONS.t(), x, hy + 29.0, 14.5, Regular, p.text, 1.0);
        Self::chevron(c, p, right, hy + ROW / 2.0);
        if !self.can_update {
            c.text(tr::UPDATE_INSTALLED_VERSION.t(), x, y + UPD_Y + 28.0, 13.5, Regular, p.dim, 1.0);
            c.text_right(version::CURRENT, right, y + UPD_Y + 28.0, 13.5, Medium, p.text, 1.0);
            for (i, l) in self.portable_lines(c.fonts).iter().enumerate() {
                c.text(l, x, y + UPD_Y + 54.0 + i as f32 * LINE, 12.5, Regular, p.dim, 1.0);
            }
            return;
        }
        self.row_glow(c, p, y + UPD_Y, s.hover[3]);
        Self::two_lines(c, p, x, y + UPD_Y, tr::UPDATE_AUTO.t(), tr::UPDATE_AUTO_HINT.t());
        Self::draw_switch(c, p, right, y + UPD_Y + ROW / 2.0, s.on[2]);
        c.rrect(x, y + UPD_Y + ROW, CARD_W - 2.0 * IN, 1.0, 0.0, p.dim, 0.18);

        let latest = match (&self.news, self.checked.is_none()) {
            (Some(n), _) => n.version.as_str(),
            (None, true) => tr::UPDATE_NOT_CHECKED.t(),
            (None, false) => version::CURRENT,
        };
        let checked = self.checked.map_or_else(|| tr::UPDATE_NEVER.t().to_string(), langue::date);
        for (i, (name, value)) in [(tr::UPDATE_INSTALLED_VERSION.t(), version::CURRENT), (tr::UPDATE_LATEST_VERSION.t(), latest), (tr::UPDATE_CHECKED.t(), checked.as_str())].into_iter().enumerate() {
            let ly = y + INFO_Y + 20.0 + i as f32 * 27.0;
            c.text(name, x, ly, 13.5, Regular, p.dim, 1.0);
            c.text_right(value, right, ly, 13.5, Medium, p.text, 1.0);
        }

        if let Some((_, [bx, by, bw, bh])) = rows[4] {
            let by = by + y;
            c.rrect(bx, by, bw, bh, 12.0, mix(p.key_op, p.glow, s.hover[4] * 0.1), 1.0);
            let t = if self.phase == Phase::Checking { tr::UPDATE_CHECKING.t() } else { tr::UPDATE_CHECK_NOW.t() };
            c.text_center(t, bx + bw / 2.0, by + 24.0, 14.0, Medium, p.op_ink, 1.0);
            let (m, color) = self.message(p);
            c.text_center(m, W / 2.0, by + bh + 21.0, 12.5, Regular, color, 1.0);
        }

        let (Some(n), Some((_, [bx, by, bw, bh]))) = (&self.news, rows[5]) else { return };
        c.text(&tr::UPDATE_WHATS_NEW.with(&[("version", &n.version)]), x, y + NEWS_Y + 12.0, 14.0, Medium, p.text, 1.0);
        for (i, (first, l)) in n.lines.iter().enumerate() {
            let ly = y + NEWS_Y + 34.0 + i as f32 * LINE;
            if *first {
                c.rrect(x + 1.0, ly - 6.3, 4.0, 4.0, 2.0, p.accent, 1.0);
            }
            c.text(l, x + 12.0, ly, NOTE, Regular, p.text, 0.92);
        }
        let by = by + y + 6.0;
        match self.phase {
            Phase::Downloading(d) => {
                c.rrect(bx, by, bw, bh, 12.0, p.key_op, 1.0);
                c.clip(bx, (by).max(self.list_y() + dy), bw * d as f32 / 100.0, bh.min((self.list_y() + dy + self.list_h() - by).max(0.0)));
                c.rrect(bx, by, bw, bh, 12.0, p.accent, 0.4);
                c.clip(0.0, self.list_y() + dy, W, self.list_h());
                c.text_center(&tr::UPDATE_DOWNLOAD_PERCENT.with(&[("percent", &d.to_string())]), bx + bw / 2.0, by + 25.0, 14.0, Medium, p.op_ink, 1.0);
            }
            Phase::Installing => {
                c.rrect(bx, by, bw, bh, 12.0, p.key_op, 1.0);
                c.text_center(tr::UPDATE_INSTALLING.t(), bx + bw / 2.0, by + 25.0, 14.0, Medium, p.op_ink, 1.0);
            }
            _ => {
                c.rrect(bx, by, bw, bh, 12.0, mix(p.accent, p.glow, s.hover[5] * 0.16), 1.0);
                let t = if self.phase == Phase::Failed { tr::COMMON_RETRY.t() } else { tr::UPDATE_INSTALL.t() };
                c.text_center(t, bx + bw / 2.0, by + 25.0, 14.5, Medium, p.accent_ink, 1.0);
            }
        }
    }

    /// La version sans installation dit où trouver la suite.
    fn portable_lines(&self, fonts: &Fonts) -> Vec<String> {
        fonts.wrap(tr::UPDATE_PORTABLE.t(), 12.5, Regular, CARD_W - 2.0 * IN)
    }

    /// Place d'une langue dans la liste.
    pub(super) fn language_row(i: usize) -> [f32; 4] {
        [CARD_X, i as f32 * ROW, CARD_W, ROW]
    }

    pub(super) fn draw_languages(&self, c: &mut Canvas, p: &Palette, dy: f32) {
        let card = mix(p.panel, p.key, 0.75);
        for (i, l) in langue::ALL.iter().enumerate() {
            let (a, d) = self.arrive(i);
            c.opacity = a;
            let [x, y, w, h] = self.placed(Self::language_row(i));
            let y = y + dy + d;
            // Une seule carte : les coins ronds dépassent sur la ligne voisine, puis sont recouverts.
            let (first, last) = (i == 0, i + 1 == langue::COUNT);
            c.rrect(x, y, w, h, if first || last { 14.0 } else { 0.0 }, card, 1.0);
            if !first {
                c.rrect(x, y, w, if last { 14.0 } else { 1.0 }, 0.0, card, 1.0);
                c.rrect(x + IN, y - 0.5, w - 2.0 * IN, 1.0, 0.0, p.dim, 0.18);
            }
            if !last {
                c.rrect(x, y + h - 14.0, w, 14.0, 0.0, card, 1.0);
            }
            self.row_glow(c, p, y, (self.hover == Some(Act::Language(i))) as u8 as f32);
            let now = i == langue::current();
            c.text(l.name, x + IN, y + 29.0, 14.5, if now { Medium } else { Regular }, p.text, 1.0);
            if now {
                let (cx, cy) = (x + w - IN - 9.0, y + h / 2.0);
                c.rrect(cx - 9.0, cy - 9.0, 18.0, 18.0, 9.0, p.accent, 1.0);
                c.polyline(&[(cx - 4.0, cy + 0.2), (cx - 1.0, cy + 3.0), (cx + 4.2, cy - 3.0)], 1.9, p.accent_ink, 1.0);
            }
        }
    }

    fn chevron(c: &mut Canvas, p: &Palette, right: f32, cy: f32) {
        c.polyline(&[(right - 5.0, cy - 4.5), (right - 0.5, cy), (right - 5.0, cy + 4.5)], 1.7, p.dim, 1.0);
    }

    fn row_glow(&self, c: &mut Canvas, p: &Palette, y: f32, t: f32) {
        c.rrect(CARD_X + 3.0, y + 3.0, CARD_W - 6.0, ROW - 6.0, 11.0, p.glow, t * 0.07);
    }

    fn two_lines(c: &mut Canvas, p: &Palette, x: f32, y: f32, a: &str, b: &str) {
        c.text(a, x, y + 21.5, 14.5, Regular, p.text, 1.0);
        // À gauche de l'interrupteur. Une phrase un peu longue rapetisse à peine.
        let size = 11.5 * (240.0 / c.measure(b, 11.5, Regular)).min(1.0);
        c.text(b, x, y + 37.5, size, Regular, p.dim, 1.0);
    }
}
