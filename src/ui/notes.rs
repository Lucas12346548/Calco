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
    /// Titre d'une partie de l'aide.
    Head(&'static str),
    /// Bouton expliqué.
    Icon(Act),
}

/// Des notes déjà coupées en lignes, avec leur place.
pub(super) struct Sheet {
    rows: Vec<(f32, Row)>,
    pub h: f32,
}

/// Mode d'emploi, dans les paramètres. Un bouton, un titre, une explication. Sans explication, c'est un titre de partie.
const HELP: [(Option<Act>, &str, &str); 48] = [
    (None, "Les boutons du haut", ""),
    (Some(Act::History), "Historique", "Tes 50 derniers calculs, même après une fermeture. Clique sur une ligne pour reprendre son résultat. Effacer les supprime tous."),
    (Some(Act::Themes), "Thèmes", "Change les couleurs."),
    (Some(Act::Pin), "Épingle", "Garde Calco au dessus des autres fenêtres."),
    (Some(Act::Settings), "Paramètres", "Les réglages, les mises à jour et cette aide."),
    (Some(Act::Convert), "Convertir", "Argent, TVA, remises, heures, longueurs, poids et plus. Clique encore pour revenir à la calculatrice."),
    (None, "Calculer", ""),
    (None, "Corriger une erreur", "Clique sur le chiffre à changer, ou utilise les flèches gauche et droite. Tape pour ajouter, Retour arrière pour effacer."),
    (None, "Effacer une partie", "Garde le clic et passe la souris sur les chiffres, puis appuie sur Retour arrière. Si tu tapes, la sélection est remplacée. Un double clic prend un nombre, Ctrl + A prend tout."),
    (None, "Revenir en arrière", "Ctrl + Z annule, Ctrl + Y rétablit. Après la touche C, clique sur Annuler."),
    (None, "Modifier après le signe égal", "Clique sur le petit calcul au dessus du résultat, ou appuie sur la flèche gauche."),
    (None, "Copier", "Clique sur le résultat, ou Ctrl + C. Ctrl + V colle un calcul."),
    (None, "Pourcentages", "200 + 10 % donne 220. 200 × 10 % donne 20."),
    (None, "Convertir", ""),
    (None, "Trois étapes", "Choisis le type en haut à gauche, tape ton nombre, choisis les unités à gauche des nombres. Le résultat arrive tout seul."),
    (None, "Inverser", "Les deux flèches en haut à droite échangent les unités."),
    (None, "Argent", "Les taux viennent de la Banque centrale européenne. Ils changent une fois par jour ouvré. Sans Internet, Calco garde les derniers et montre leur date."),
    (None, "TVA et remises", ""),
    (None, "Ouvrir", "Clique sur les deux flèches en haut, puis choisis TVA ou Remise."),
    (None, "Prix avec ou sans TVA", "Tape le prix HT, le prix TTC arrive en bas. Pour partir du TTC, clique sur HT. Le montant de la TVA est écrit en haut."),
    (None, "Prix en solde", "Dans Remise, tape le prix et choisis le pourcentage en bas : 80 avec 20 % de remise donne 64. Clique sur Avant pour retrouver le prix normal."),
    (None, "Un autre pourcentage", "Dans la calculatrice, tape 80 − 37 % pour une remise, ou 80 + 7 % pour une taxe."),
    (None, "Calculer des heures", ""),
    (None, "Ouvrir", "Clique sur les deux flèches en haut, puis choisis Heures."),
    (None, "Taper 2h45", "Tape 2, puis la touche h, puis 45. La touche h prend la place de la virgule. Au clavier, H marche aussi."),
    (None, "Additionner", "2h45 + 1h30 donne 4h15. Pour 30 minutes, tape 0h30 : un nombre seul compte en heures."),
    (None, "Durée de travail", "17h30 − 9h donne 8h30. 7h30 × 5 donne 37h30."),
    (None, "Avec des secondes", "Appuie une deuxième fois sur h : 1h30m20."),
    (None, "En heures à virgule", "Choisis une autre unité en bas : 4h15 devient 4,25 heures, ou 255 minutes."),
    (None, "Fonctions scientifiques", ""),
    (None, "La touche f(x)", "Ouvre et ferme les fonctions. Appuie sur sin, tape 30, puis égal : 0,5."),
    (None, "Deg et Rad", "Deg compte les angles en degrés, Rad en radians. Clique dessus pour changer."),
    (None, "sin⁻¹, cos⁻¹, tan⁻¹", "Retrouvent l'angle. sin⁻¹ de 0,5 donne 30."),
    (None, "ln, log et e", "Logarithme népérien, logarithme décimal, et le nombre e. log de 1 000 donne 3."),
    (None, "n! et 1/x", "Tape 5 puis n! : 120. Tape 4 puis 1/x : 0,25."),
    (None, "La fenêtre", ""),
    (None, "Changer la taille", "Tire un bord ou un coin, dans la forme que tu veux. Les touches et l'écran s'adaptent."),
    (Some(Act::Maximize), "Plein écran", "Clique sur ce carré, en haut à droite. Un double clic sur le haut de la fenêtre ou F11 font pareil. Refais le pour revenir."),
    (None, "Sur un côté de l'écran", "Tire le haut de la fenêtre contre un bord de l'écran. Ou garde la touche Windows et appuie sur une flèche."),
    (None, "Fenêtre large", "L'historique reste ouvert à droite. Les paramètres et les thèmes s'ouvrent au même endroit, et le clavier marche toujours."),
    (None, "Grossir ou rapetisser", "Garde Ctrl et tourne la molette. Ctrl + 0 revient à la taille de base."),
    (None, "Déplacer", "Tire le haut de la fenêtre. Calco se rouvre au même endroit, à la même taille."),
    (None, "Calco à la place de Windows", ""),
    (None, "Remplacer celle de Windows", "Dans Paramètres, partie Utilisation. Quand tu ouvres la calculatrice de Windows, ancienne ou récente, elle se ferme et Calco vient. Un tout petit Calco invisible attend pour ça. Coupe le réglage et tout redevient comme avant."),
    (None, "Au clavier", ""),
    (None, "Ouvrir", "C convertir, F fonctions, H historique, T thèmes, S paramètres, F1 aide."),
    (None, "Taper", "R racine, P pi, ^ puissance, ! factorielle, F9 change le signe. Maj et une flèche sélectionnent, Ctrl + X coupe."),
    (None, "Fermer", "Échap ferme ce qui est ouvert, puis efface le calcul."),
];

impl Sheet {
    pub fn help(room: f32) -> Self {
        let fonts = Fonts::load();
        let (mut rows, mut y) = (Vec::new(), 0.0);
        for (icon, title, text) in HELP {
            if text.is_empty() {
                y += if y > 0.0 { 14.0 } else { 0.0 };
                rows.push((y + 15.0, Row::Head(title)));
                y += 30.0;
                continue;
            }
            if let Some(a) = icon {
                rows.push((y + 13.0, Row::Icon(a)));
            }
            rows.push((y + 13.0, Row::Title(title.into())));
            y += LINE;
            for l in fonts.wrap(text, TEXT, Regular, room - INDENT) {
                rows.push((y + 13.0, Row::Text(l)));
                y += LINE;
            }
            y += 8.0;
        }
        Self { rows, h: y }
    }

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
                    let t = format!("Version {v}");
                    c.text(&t, x, y, 16.0, Medium, p.text, 1.0);
                    if *now {
                        let (tx, tw) = (x + c.measure(&t, 16.0, Medium) + 9.0, c.measure("Installée", 11.5, Medium) + 16.0);
                        c.rrect(tx, y - 14.5, tw, 19.0, 9.5, p.accent, 1.0);
                        c.text("Installée", tx + 8.0, y - 1.0, 11.5, Medium, p.accent_ink, 1.0);
                    }
                }
                Row::Kind(k) => {
                    draw_kind(c, p, *k, x + 10.0, y - 4.8);
                    c.text(k.name(), x + INDENT, y, 13.0, Medium, p.op_ink, 1.0);
                }
                Row::Head(t) => c.text(t, x, y, 16.0, Medium, p.op_ink, 1.0),
                Row::Icon(a) => {
                    c.rrect(x - 3.0, y - 17.0, 26.0, 26.0, 8.0, mix(p.panel, p.key_op, 0.9), 1.0);
                    draw_glyph(c, *a, x + 10.0, y - 4.0, 1.0, p.op_ink);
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

const CARD_W: f32 = W - 36.0;
const IN: f32 = 18.0;
const TOP: f32 = 70.0;
const FOOT: f32 = 68.0;
/// Attente avant l'arrivée : le clavier finit d'abord de s'installer.
const DELAY: f32 = 0.3;

/// La fenêtre « Quoi de neuf », posée au dessus de Calco.
pub(super) struct Modal {
    sheet: Sheet,
    /// Taille de Calco.
    size: (f32, f32),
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
    pub fn new(news: &[Release], w: f32, h: f32) -> Self {
        let sheet = Sheet::new(news, CARD_W - 2.0 * IN, news.len() > 1);
        let version = news.first().map_or("", |r| r.version);
        Self { sheet, size: (w, h), version, open: true, delay: DELAY, t: 0.0, scroll: 0.0, scroll_to: 0.0, ok: 0.0, cross: 0.0 }
    }
    pub fn set_view(&mut self, w: f32, h: f32) {
        self.size = (w, h);
        self.scroll_to = self.scroll_to.min(self.max_scroll());
        self.scroll = self.scroll.min(self.max_scroll());
    }
    /// Au centre, à la taille du texte, sans jamais dépasser Calco.
    fn card(&self) -> [f32; 4] {
        let h = (TOP + self.sheet.h + FOOT).clamp(200.0, (self.size.1 - 100.0).max(200.0));
        [(self.size.0 - CARD_W) / 2.0, (self.size.1 - h) / 2.0, CARD_W, h]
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
            marks.push([0.0, 0.0, self.size.0, self.size.1]);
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
        c.rrect(0.0, 0.0, self.size.0, self.size.1, 0.0, mix(p.shadow, 0, 0.7), 0.5);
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
        c.text("Quoi de neuf ?", x + IN + 47.0, y + 34.0, 17.0, Medium, p.text, 1.0);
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
        c.text_center("J'ai compris", bx + bw / 2.0, by + 25.0, 14.5, Medium, p.accent_ink, 1.0);
        c.opacity = 1.0;
    }
}
