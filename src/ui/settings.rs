//! Panneau des paramètres. Créé à l'ouverture, libéré à la fermeture.
use super::*;
use crate::version;

pub(super) const NOTE: f32 = 13.0;
const CARD_X: f32 = PAD;
const CARD_W: f32 = W - 2.0 * PAD;
const IN: f32 = 14.0;
pub(super) const NOTE_W: f32 = CARD_W - 2.0 * IN - 12.0;
const ROW: f32 = 48.0;
const LINE: f32 = 18.0;
/// Débuts des blocs dans la liste.
const HELP_Y: f32 = 2.0;
const LOOK_Y: f32 = HELP_Y + ROW + 36.0;
const USE_Y: f32 = LOOK_Y + 4.0 * ROW + 36.0;
const KEY_Y: f32 = USE_Y + ROW;
const REP_Y: f32 = KEY_Y + ROW;
const UPD_Y: f32 = REP_Y + ROW + 36.0;
const INFO_Y: f32 = UPD_Y + ROW + 6.0;
const CHECK_Y: f32 = INFO_Y + 3.0 * 27.0 + 6.0;
const CHECK_H: f32 = 38.0;
const NEWS_Y: f32 = CHECK_Y + CHECK_H + 30.0;
/// Espace avant la ligne « Historique des mises à jour ».
const GAP: f32 = 8.0;

/// Début des boutons de taille.
const SIZE_X: f32 = CARD_X + CARD_W - 10.0 - 112.0;

type Rows = [Option<(Act, [f32; 4])>; 14];

pub(super) struct Settings {
    hover: [f32; 13],
    /// Position des interrupteurs.
    on: [f32; 6],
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
        Act::Help => 7,
        Act::CalcKey => 8,
        Act::Keep => 9,
        Act::Smaller => 10,
        Act::Larger => 11,
        Act::Replace => 12,
        _ => return None,
    })
}

impl Settings {
    pub fn new(p: &Prefs) -> Self {
        Self { hover: [0.0; 13], on: Self::switches(p) }
    }
    fn switches(p: &Prefs) -> [f32; 6] {
        [p.follow, p.animations, p.auto, p.calc_key, p.keep, p.replace].map(|b| b as u8 as f32)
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
    /// La version sans installation n'a ni la touche Calculatrice, ni le remplacement.
    fn updates_y(&self) -> f32 {
        if self.can_update { UPD_Y } else { UPD_Y - 2.0 * ROW }
    }
    fn update_rows(&self) -> (Rows, f32) {
        let row = |a, y| Some((a, [CARD_X, y, CARD_W, ROW]));
        // Moins, pour cent, plus.
        let size = |a, x: f32, w: f32| Some((a, [SIZE_X + x, LOOK_Y + 3.0 * ROW + 8.0, w, 32.0]));
        let mut rows = [row(Act::Themes, LOOK_Y), row(Act::Follow, LOOK_Y + ROW), row(Act::Animations, LOOK_Y + 2.0 * ROW), None, None, None, None, row(Act::Help, HELP_Y), None, row(Act::Keep, USE_Y), size(Act::Smaller, 0.0, 32.0), size(Act::Larger, 80.0, 32.0), size(Act::NormalSize, 32.0, 48.0), None];
        if !self.can_update {
            return (rows, self.updates_y() + 90.0);
        }
        rows[8] = row(Act::CalcKey, KEY_Y);
        rows[13] = row(Act::Replace, REP_Y);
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
            Phase::UpToDate => ("Calco est à jour", p.op_ink),
            Phase::Offline => ("Pas de connexion. Réessaie plus tard.", p.danger),
            Phase::Unreachable => ("GitHub ne répond pas. Réessaie plus tard.", p.danger),
            Phase::Ready => ("Une nouvelle version est prête", p.op_ink),
            Phase::Downloading(_) => ("Téléchargement en cours", p.dim),
            Phase::Installing => ("Calco va se fermer puis se rouvrir", p.dim),
            Phase::Failed => ("La mise à jour a échoué. Réessaie.", p.danger),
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
        c.rrect(CARD_X, y + HELP_Y, CARD_W, ROW, 14.0, card, 1.0);
        self.row_glow(c, p, y + HELP_Y, s.hover[7]);
        Self::two_lines(c, p, x, y + HELP_Y, "Comment utiliser Calco", "Tout est expliqué ici");
        Self::chevron(c, p, right, y + HELP_Y + ROW / 2.0);
        c.text("Apparence", CARD_X + 8.0, y + LOOK_Y - 10.0, 12.5, Medium, p.dim, 1.0);
        c.rrect(CARD_X, y + LOOK_Y, CARD_W, 4.0 * ROW, 14.0, card, 1.0);
        for i in 0..4 {
            self.row_glow(c, p, y + LOOK_Y + i as f32 * ROW, if i < 3 { s.hover[i] } else { 0.0 });
            if i > 0 {
                c.rrect(x, y + LOOK_Y + i as f32 * ROW - 0.5, CARD_W - 2.0 * IN, 1.0, 0.0, p.dim, 0.18);
            }
        }
        let base = |i: usize| y + LOOK_Y + i as f32 * ROW;
        c.text("Thème", x, base(0) + 29.0, 14.5, Regular, p.text, 1.0);
        let cy = base(0) + ROW / 2.0;
        Self::chevron(c, p, right, cy);
        c.text_right(NAMES[self.to], right - 14.0, base(0) + 29.0, 14.0, Regular, p.dim, 1.0);
        let light = if self.prefs.follow { "Clair le jour, sombre la nuit" } else { "Passe du clair au sombre avec lui" };
        Self::two_lines(c, p, x, base(1), "Suivre Windows", light);
        Self::draw_switch(c, p, right, base(1) + ROW / 2.0, s.on[0]);
        let why = if self.system_motion { "Touches, chiffres et panneaux" } else { "Coupées dans les réglages de Windows" };
        Self::two_lines(c, p, x, base(2), "Animations", why);
        Self::draw_switch(c, p, right, base(2) + ROW / 2.0, s.on[1]);

        Self::two_lines(c, p, x, base(3), "Taille de la fenêtre", "Ou tire un bord, un coin");
        for (i, act, sign) in [(10, Act::Smaller, "−"), (11, Act::Larger, "+")] {
            let Some((_, [bx, by, bw, bh])) = rows.iter().flatten().find(|r| r.0 == act) else { continue };
            let by = by + y;
            c.rrect(*bx, by, *bw, *bh, 10.0, mix(p.key_op, p.glow, s.hover[i] * 0.12), 1.0);
            c.text_center(sign, bx + bw / 2.0, by + 22.5, 19.0, Medium, p.op_ink, 1.0);
        }
        c.text_center(&format!("{} %", self.prefs.size), SIZE_X + 56.0, base(3) + 29.0, 13.5, Medium, p.text, 1.0);

        // Utilisation
        {
            let (a, d) = self.arrive(2);
            c.opacity = a;
            let y = y0 + d;
            c.text("Utilisation", CARD_X + 8.0, y + USE_Y - 10.0, 12.5, Medium, p.dim, 1.0);
            c.rrect(CARD_X, y + USE_Y, CARD_W, if self.can_update { 3.0 * ROW } else { ROW }, 14.0, card, 1.0);
            self.row_glow(c, p, y + USE_Y, s.hover[9]);
            Self::two_lines(c, p, x, y + USE_Y, "Garder l'historique", if self.prefs.keep { "Il revient quand tu rouvres Calco" } else { "Il s'efface quand tu fermes Calco" });
            Self::draw_switch(c, p, right, y + USE_Y + ROW / 2.0, s.on[4]);
        }
        if self.can_update {
            let (a, d) = self.arrive(2);
            c.opacity = a;
            let y = y0 + d;
            for (top, over, on, a, b) in [
                (KEY_Y, 8, 3, "Touche Calculatrice", "La touche du clavier ouvre Calco"),
                (REP_Y, 12, 5, "Remplacer celle de Windows", "Quand tu l'ouvres, Calco vient"),
            ] {
                c.rrect(x, y + top - 0.5, CARD_W - 2.0 * IN, 1.0, 0.0, p.dim, 0.18);
                self.row_glow(c, p, y + top, s.hover[over]);
                Self::two_lines(c, p, x, y + top, a, b);
                Self::draw_switch(c, p, right, y + top + ROW / 2.0, s.on[on]);
            }
        }

        // Mises à jour
        let upd = self.updates_y();
        let (a, d) = self.arrive(3);
        c.opacity = a;
        let y = y0 + d;
        c.text("Mises à jour", CARD_X + 8.0, y + upd - 10.0, 12.5, Medium, p.dim, 1.0);
        c.rrect(CARD_X, y + upd, CARD_W, end - upd, 14.0, card, 1.0);
        let hy = y + end + GAP;
        c.rrect(CARD_X, hy, CARD_W, ROW, 14.0, card, 1.0);
        self.row_glow(c, p, hy, s.hover[6]);
        c.text("Historique des mises à jour", x, hy + 29.0, 14.5, Regular, p.text, 1.0);
        Self::chevron(c, p, right, hy + ROW / 2.0);
        if !self.can_update {
            c.text("Version installée", x, y + upd + 28.0, 13.5, Regular, p.dim, 1.0);
            c.text_right(version::CURRENT, right, y + upd + 28.0, 13.5, Medium, p.text, 1.0);
            c.text("Cette version ne s'installe pas et ne se met", x, y + upd + 56.0, 12.5, Regular, p.dim, 1.0);
            c.text("pas à jour seule. La suite est sur GitHub.", x, y + upd + 74.0, 12.5, Regular, p.dim, 1.0);
            return;
        }
        self.row_glow(c, p, y + UPD_Y, s.hover[3]);
        Self::two_lines(c, p, x, y + UPD_Y, "Mises à jour automatiques", "Cherche une version au lancement");
        Self::draw_switch(c, p, right, y + UPD_Y + ROW / 2.0, s.on[2]);
        c.rrect(x, y + UPD_Y + ROW, CARD_W - 2.0 * IN, 1.0, 0.0, p.dim, 0.18);

        let latest = match (&self.news, self.checked.is_empty()) {
            (Some(n), _) => n.version.as_str(),
            (None, true) => "Pas encore cherchée",
            (None, false) => version::CURRENT,
        };
        let checked = if self.checked.is_empty() { "Jamais" } else { &self.checked };
        for (i, (name, value)) in [("Version installée", version::CURRENT), ("Dernière version", latest), ("Vérifiée", checked)].into_iter().enumerate() {
            let ly = y + INFO_Y + 20.0 + i as f32 * 27.0;
            c.text(name, x, ly, 13.5, Regular, p.dim, 1.0);
            c.text_right(value, right, ly, 13.5, Medium, p.text, 1.0);
        }

        if let Some((_, [bx, by, bw, bh])) = rows[4] {
            let by = by + y;
            c.rrect(bx, by, bw, bh, 12.0, mix(p.key_op, p.glow, s.hover[4] * 0.1), 1.0);
            let t = if self.phase == Phase::Checking { "Vérification…" } else { "Vérifier maintenant" };
            c.text_center(t, bx + bw / 2.0, by + 24.0, 14.0, Medium, p.op_ink, 1.0);
            let (m, color) = self.message(p);
            c.text_center(m, W / 2.0, by + bh + 21.0, 12.5, Regular, color, 1.0);
        }

        let (Some(n), Some((_, [bx, by, bw, bh]))) = (&self.news, rows[5]) else { return };
        c.text(&format!("Nouveautés de la {}", n.version), x, y + NEWS_Y + 12.0, 14.0, Medium, p.text, 1.0);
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
                c.text_center(&format!("Téléchargement {d} %"), bx + bw / 2.0, by + 25.0, 14.0, Medium, p.op_ink, 1.0);
            }
            Phase::Installing => {
                c.rrect(bx, by, bw, bh, 12.0, p.key_op, 1.0);
                c.text_center("Installation…", bx + bw / 2.0, by + 25.0, 14.0, Medium, p.op_ink, 1.0);
            }
            _ => {
                c.rrect(bx, by, bw, bh, 12.0, mix(p.accent, p.glow, s.hover[5] * 0.16), 1.0);
                let t = if self.phase == Phase::Failed { "Réessayer" } else { "Installer" };
                c.text_center(t, bx + bw / 2.0, by + 25.0, 14.5, Medium, p.accent_ink, 1.0);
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
        c.text(b, x, y + 37.5, 11.5, Regular, p.dim, 1.0);
    }
}
