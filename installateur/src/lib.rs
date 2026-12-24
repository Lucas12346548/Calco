//! Installateur de Calco : le fond, les écrans et le paquet. Tout ce qui parle à Windows est dans main.rs et travail.rs.
pub mod ecran;
pub mod fond;
pub mod paquet;

use calco_core::canvas::Fonts;

/// Figtree en trois graisses, puis les lettres arrondies du logo.
pub fn fonts() -> Fonts {
    Fonts::new(&[
        include_bytes!("../polices/figtree-500.ttf"),
        include_bytes!("../polices/figtree-600.ttf"),
        include_bytes!("../polices/figtree-700.ttf"),
        include_bytes!("../polices/figtree-mot.ttf"),
    ])
}
