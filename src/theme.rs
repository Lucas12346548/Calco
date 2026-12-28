//! Les thèmes : une couleur par rôle.
use crate::canvas::mix;
use crate::langue::{Text, tr};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Palette {
    pub bg_top: u32,
    pub bg_bottom: u32,
    pub key: u32,
    pub key_op: u32,
    pub panel: u32,
    /// Chiffres et textes principaux.
    pub text: u32,
    pub dim: u32,
    /// Signes sur les touches d'opération.
    pub op_ink: u32,
    pub danger: u32,
    /// Touche « = », aperçu du résultat et bouton de mise à jour.
    pub accent: u32,
    pub accent_ink: u32,
    /// Teinte d'une touche survolée ou enfoncée.
    pub glow: u32,
    pub shadow: u32,
    pub border: u32,
}

pub const COUNT: usize = 18;

/// L'ordre ne change jamais : le numéro est gardé dans les réglages.
pub static NAMES: [&Text; COUNT] = [
    &tr::THEME_PETROL, &tr::THEME_NIGHT, &tr::THEME_CHERRY, &tr::THEME_MAQUIS, &tr::THEME_CHARCOAL, &tr::THEME_SAND,
    &tr::THEME_FROST, &tr::THEME_LILAC, &tr::THEME_OLED, &tr::THEME_WHITE, &tr::THEME_NORD, &tr::THEME_SAKURA,
    &tr::THEME_FOREST, &tr::THEME_OCEAN, &tr::THEME_SUNSET, &tr::THEME_NEON, &tr::THEME_LCD, &tr::THEME_COFFEE,
];

#[rustfmt::skip]
pub static THEMES: [Palette; COUNT] = [
    Palette { bg_top: 0x174144, bg_bottom: 0x0b272b, key: 0x1c484c, key_op: 0x255f61, panel: 0x103337, text: 0xf7efe1, dim: 0x93b8b5, op_ink: 0xa4eed8, danger: 0xffbfb3, accent: 0xff9150, accent_ink: 0x331608, glow: 0xffffff, shadow: 0x041619, border: 0x4d8586 },
    Palette { bg_top: 0x1a1f3d, bg_bottom: 0x0b0e20, key: 0x252b52, key_op: 0x35306e, panel: 0x141831, text: 0xeef0ff, dim: 0x9aa3cf, op_ink: 0x9fe8ff, danger: 0xff9aac, accent: 0xa57bff, accent_ink: 0x14082e, glow: 0xffffff, shadow: 0x03040c, border: 0x4a5190 },
    Palette { bg_top: 0x4a1530, bg_bottom: 0x22081a, key: 0x58203c, key_op: 0x74284b, panel: 0x330f25, text: 0xfff0f3, dim: 0xd9a3b6, op_ink: 0xffc9d9, danger: 0xffb08a, accent: 0xff6e96, accent_ink: 0x2e0413, glow: 0xffffff, shadow: 0x12030c, border: 0x8f4467 },
    Palette { bg_top: 0x2e3a1f, bg_bottom: 0x151c0e, key: 0x3b4a28, key_op: 0x4b5e36, panel: 0x202a15, text: 0xf6f3df, dim: 0xb3bf96, op_ink: 0xdcebb0, danger: 0xffbfab, accent: 0xf2c230, accent_ink: 0x2a1f00, glow: 0xffffff, shadow: 0x0a0e05, border: 0x6f8350 },
    Palette { bg_top: 0x242426, bg_bottom: 0x111112, key: 0x303033, key_op: 0x404046, panel: 0x1b1b1d, text: 0xf5f5f5, dim: 0xa5a5ad, op_ink: 0xd6e4ff, danger: 0xff9a91, accent: 0x5aa2ff, accent_ink: 0x04142b, glow: 0xffffff, shadow: 0x000000, border: 0x5a5a62 },
    Palette { bg_top: 0xf8efe0, bg_bottom: 0xeadbc3, key: 0xfffaf1, key_op: 0xf0d9b8, panel: 0xf3e6d0, text: 0x3a2a1c, dim: 0x745c43, op_ink: 0x7a3d14, danger: 0xa8221b, accent: 0xb0400f, accent_ink: 0xfff6ea, glow: 0xdba86c, shadow: 0xb59a70, border: 0xc9b08a },
    Palette { bg_top: 0xeef6fd, bg_bottom: 0xd6e6f5, key: 0xffffff, key_op: 0xcfe1f6, panel: 0xe3eef9, text: 0x12283f, dim: 0x4a6580, op_ink: 0x0f4c8a, danger: 0xad2238, accent: 0x0a62c9, accent_ink: 0xffffff, glow: 0x7fb2ea, shadow: 0x8fb0d1, border: 0xa6c2de },
    Palette { bg_top: 0xf6effc, bg_bottom: 0xe5d8f3, key: 0xfffcff, key_op: 0xe2d0f5, panel: 0xeee3f8, text: 0x2e1a47, dim: 0x6a5385, op_ink: 0x5b2a99, danger: 0xab2156, accent: 0x7a35c9, accent_ink: 0xffffff, glow: 0xb98be6, shadow: 0xb499d1, border: 0xc3a8de },
    Palette { bg_top: 0x000000, bg_bottom: 0x000000, key: 0x141414, key_op: 0x1f1f1f, panel: 0x0a0a0a, text: 0xffffff, dim: 0x9a9a9a, op_ink: 0xd6d6d6, danger: 0xff9a91, accent: 0xffffff, accent_ink: 0x000000, glow: 0xffffff, shadow: 0x000000, border: 0x3a3a3a },
    Palette { bg_top: 0xffffff, bg_bottom: 0xffffff, key: 0xf2f2f2, key_op: 0xe4e4e4, panel: 0xf7f7f7, text: 0x111111, dim: 0x5c5c5c, op_ink: 0x2b2b2b, danger: 0xa8221b, accent: 0x111111, accent_ink: 0xffffff, glow: 0xa8a8a8, shadow: 0xc4c4c4, border: 0xcfcfcf },
    Palette { bg_top: 0x2e3440, bg_bottom: 0x272c36, key: 0x3b4252, key_op: 0x434c5e, panel: 0x2b303b, text: 0xeceff4, dim: 0xa9b4c8, op_ink: 0xa8dde8, danger: 0xf4b6bb, accent: 0x88c0d0, accent_ink: 0x1d2530, glow: 0xffffff, shadow: 0x14181f, border: 0x4c566a },
    Palette { bg_top: 0xfff0f4, bg_bottom: 0xfbdbe5, key: 0xfffafb, key_op: 0xfbd0dd, panel: 0xfde6ed, text: 0x4a1c2b, dim: 0x86465b, op_ink: 0x96274e, danger: 0xa81030, accent: 0xb02c5b, accent_ink: 0xffffff, glow: 0xf09ab6, shadow: 0xe0a5b8, border: 0xe9b3c5 },
    Palette { bg_top: 0x143024, bg_bottom: 0x08170f, key: 0x1b4030, key_op: 0x25573f, panel: 0x0f261b, text: 0xeef7ec, dim: 0x97bda3, op_ink: 0xb5efc0, danger: 0xffbfab, accent: 0x6fd67c, accent_ink: 0x06210c, glow: 0xffffff, shadow: 0x030b07, border: 0x3f7a58 },
    Palette { bg_top: 0x06345c, bg_bottom: 0x031a33, key: 0x0b4474, key_op: 0x10548a, panel: 0x052946, text: 0xecf7ff, dim: 0x93bcdb, op_ink: 0xa6e9ff, danger: 0xffc2ba, accent: 0x2fd0e6, accent_ink: 0x00222b, glow: 0xffffff, shadow: 0x010d1c, border: 0x2f73a8 },
    Palette { bg_top: 0x3d1a52, bg_bottom: 0x7a2a38, key: 0x5c2650, key_op: 0x763052, panel: 0x3a1840, text: 0xfff1e6, dim: 0xe0b3bd, op_ink: 0xffd3a6, danger: 0xffc6cb, accent: 0xffb13d, accent_ink: 0x351400, glow: 0xffffff, shadow: 0x1a0820, border: 0xa8506a },
    Palette { bg_top: 0x14002b, bg_bottom: 0x08001a, key: 0x24084a, key_op: 0x38106e, panel: 0x10002a, text: 0xf6ecff, dim: 0xb69ad8, op_ink: 0x63f5ff, danger: 0xffa3cb, accent: 0xff5fdc, accent_ink: 0x2b0022, glow: 0xffffff, shadow: 0x040010, border: 0x8a2be2 },
    Palette { bg_top: 0xc3cfa1, bg_bottom: 0xb2bf8e, key: 0xd0dbb0, key_op: 0xa9b783, panel: 0xbcc99a, text: 0x1f2a14, dim: 0x3f4c2b, op_ink: 0x1f2b16, danger: 0x6e150c, accent: 0x2b3a1c, accent_ink: 0xd8e4b6, glow: 0x7f8f58, shadow: 0x8c9a68, border: 0x8b9a66 },
    Palette { bg_top: 0x3b2a20, bg_bottom: 0x1f1510, key: 0x4a3629, key_op: 0x624736, panel: 0x2c1f17, text: 0xfbf0e2, dim: 0xc9ad94, op_ink: 0xffd9ad, danger: 0xffc4b5, accent: 0xd9a066, accent_ink: 0x2a1607, glow: 0xffffff, shadow: 0x0f0906, border: 0x8a6a52 },
];

/// Thèmes utilisés par « Suivre Windows » tant que rien d'autre n'a été choisi.
pub const DEFAULT_DARK: usize = 0;
pub const DEFAULT_LIGHT: usize = 6;

/// Vrai si le fond du thème est clair.
pub fn is_light(i: usize) -> bool {
    let c = THEMES[i.min(COUNT - 1)].bg_top;
    (c >> 16 & 255) * 3 + (c >> 8 & 255) * 6 + (c & 255) > 1280
}

impl Palette {
    /// Couleurs intermédiaires pendant un changement de thème.
    pub fn blend(&self, to: &Palette, t: f32) -> Palette {
        if t >= 1.0 {
            return *to;
        }
        let m = |a, b| mix(a, b, t);
        Palette {
            bg_top: m(self.bg_top, to.bg_top),
            bg_bottom: m(self.bg_bottom, to.bg_bottom),
            key: m(self.key, to.key),
            key_op: m(self.key_op, to.key_op),
            panel: m(self.panel, to.panel),
            text: m(self.text, to.text),
            dim: m(self.dim, to.dim),
            op_ink: m(self.op_ink, to.op_ink),
            danger: m(self.danger, to.danger),
            accent: m(self.accent, to.accent),
            accent_ink: m(self.accent_ink, to.accent_ink),
            glow: m(self.glow, to.glow),
            shadow: m(self.shadow, to.shadow),
            border: m(self.border, to.border),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lum(c: u32) -> f32 {
        let f = |s: u32| {
            let v = (c >> s & 255) as f32 / 255.0;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(16) + 0.7152 * f(8) + 0.0722 * f(0)
    }
    fn contrast(a: u32, b: u32) -> f32 {
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    /// Chaque texte reste lisible dans chaque thème : 4,5 au moins, le seuil WCAG AA.
    #[test]
    fn lisible() {
        let mut bad = String::new();
        for (p, n) in THEMES.iter().zip(NAMES.map(|n| n.t())) {
            for (what, ink, paper) in [
                ("texte/haut", p.text, p.bg_top), ("texte/bas", p.text, p.bg_bottom), ("texte/touche", p.text, p.key),
                ("texte/panneau", p.text, p.panel), ("discret/haut", p.dim, p.bg_top), ("discret/panneau", p.dim, p.panel),
                ("signe/touche", p.op_ink, p.key_op), ("signe/fond", p.op_ink, p.bg_bottom), ("alerte/touche", p.danger, p.key_op),
                ("alerte/haut", p.danger, p.bg_top), ("alerte/panneau", p.danger, p.panel), ("accent/haut", p.accent, p.bg_top),
                ("encre/accent", p.accent_ink, p.accent), ("accent/panneau", p.accent, p.panel), ("discret/bas", p.dim, p.bg_bottom),
                ("texte/op", p.text, p.key_op), ("discret/touche", p.dim, p.key),
            ] {
                let c = contrast(ink, paper);
                if c < 4.5 {
                    bad += &format!("{n} {what} {c:.2}\n");
                }
            }
        }
        assert!(bad.is_empty(), "\n{bad}");
    }

    #[test]
    fn clair_ou_sombre() {
        let clairs: Vec<&str> = (0..COUNT).filter(|&i| is_light(i)).map(|i| NAMES[i].t()).collect();
        assert_eq!(clairs, ["Sable", "Givre", "Lilas", "Blanc pur", "Sakura", "Rétro LCD"]);
        assert!(is_light(DEFAULT_LIGHT) && !is_light(DEFAULT_DARK));
    }
}
