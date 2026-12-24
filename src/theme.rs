//! Les thèmes : une couleur par rôle.
use crate::canvas::mix;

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

pub const NAMES: [&str; 8] = ["Pétrole", "Nuit", "Cerise", "Maquis", "Charbon", "Sable", "Givre", "Lilas"];

#[rustfmt::skip]
pub const THEMES: [Palette; 8] = [
    Palette { bg_top: 0x174144, bg_bottom: 0x0b272b, key: 0x1c484c, key_op: 0x255f61, panel: 0x103337, text: 0xf7efe1, dim: 0x93b8b5, op_ink: 0xa4eed8, danger: 0xffbfb3, accent: 0xff9150, accent_ink: 0x331608, glow: 0xffffff, shadow: 0x041619, border: 0x4d8586 },
    Palette { bg_top: 0x1a1f3d, bg_bottom: 0x0b0e20, key: 0x252b52, key_op: 0x35306e, panel: 0x141831, text: 0xeef0ff, dim: 0x9aa3cf, op_ink: 0x9fe8ff, danger: 0xff9aac, accent: 0xa57bff, accent_ink: 0x14082e, glow: 0xffffff, shadow: 0x03040c, border: 0x4a5190 },
    Palette { bg_top: 0x4a1530, bg_bottom: 0x22081a, key: 0x58203c, key_op: 0x74284b, panel: 0x330f25, text: 0xfff0f3, dim: 0xd9a3b6, op_ink: 0xffc9d9, danger: 0xffb08a, accent: 0xff6e96, accent_ink: 0x2e0413, glow: 0xffffff, shadow: 0x12030c, border: 0x8f4467 },
    Palette { bg_top: 0x2e3a1f, bg_bottom: 0x151c0e, key: 0x3b4a28, key_op: 0x4b5e36, panel: 0x202a15, text: 0xf6f3df, dim: 0xb3bf96, op_ink: 0xdcebb0, danger: 0xffbfab, accent: 0xf2c230, accent_ink: 0x2a1f00, glow: 0xffffff, shadow: 0x0a0e05, border: 0x6f8350 },
    Palette { bg_top: 0x242426, bg_bottom: 0x111112, key: 0x303033, key_op: 0x404046, panel: 0x1b1b1d, text: 0xf5f5f5, dim: 0xa5a5ad, op_ink: 0xd6e4ff, danger: 0xff9a91, accent: 0x5aa2ff, accent_ink: 0x04142b, glow: 0xffffff, shadow: 0x000000, border: 0x5a5a62 },
    Palette { bg_top: 0xf8efe0, bg_bottom: 0xeadbc3, key: 0xfffaf1, key_op: 0xf0d9b8, panel: 0xf3e6d0, text: 0x3a2a1c, dim: 0x745c43, op_ink: 0x7a3d14, danger: 0xa8221b, accent: 0xb0400f, accent_ink: 0xfff6ea, glow: 0xdba86c, shadow: 0xb59a70, border: 0xc9b08a },
    Palette { bg_top: 0xeef6fd, bg_bottom: 0xd6e6f5, key: 0xffffff, key_op: 0xcfe1f6, panel: 0xe3eef9, text: 0x12283f, dim: 0x4a6580, op_ink: 0x0f4c8a, danger: 0xad2238, accent: 0x0a62c9, accent_ink: 0xffffff, glow: 0x7fb2ea, shadow: 0x8fb0d1, border: 0xa6c2de },
    Palette { bg_top: 0xf6effc, bg_bottom: 0xe5d8f3, key: 0xfffcff, key_op: 0xe2d0f5, panel: 0xeee3f8, text: 0x2e1a47, dim: 0x6a5385, op_ink: 0x5b2a99, danger: 0xab2156, accent: 0x7a35c9, accent_ink: 0xffffff, glow: 0xb98be6, shadow: 0xb499d1, border: 0xc3a8de },
];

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
        for (p, n) in THEMES.iter().zip(NAMES) {
            for (what, ink, paper) in [
                ("texte/haut", p.text, p.bg_top), ("texte/bas", p.text, p.bg_bottom), ("texte/touche", p.text, p.key),
                ("texte/panneau", p.text, p.panel), ("discret/haut", p.dim, p.bg_top), ("discret/panneau", p.dim, p.panel),
                ("signe/touche", p.op_ink, p.key_op), ("signe/fond", p.op_ink, p.bg_bottom), ("alerte/touche", p.danger, p.key_op),
                ("alerte/haut", p.danger, p.bg_top), ("alerte/panneau", p.danger, p.panel), ("accent/haut", p.accent, p.bg_top),
                ("encre/accent", p.accent_ink, p.accent),
            ] {
                let c = contrast(ink, paper);
                if c < 4.5 {
                    bad += &format!("{n} {what} {c:.2}\n");
                }
            }
        }
        assert!(bad.is_empty(), "\n{bad}");
    }
}
