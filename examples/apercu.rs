//! Rend l'interface en PNG, sans Windows : cargo run --example apercu -- dossier
use calco_core::{canvas::{Canvas, Fonts}, engine::map_char, ui::*};

fn save(path: String, buf: &[u32], w: i32, h: i32) {
    let mut e = png::Encoder::new(std::fs::File::create(path).unwrap(), w as u32, h as u32);
    e.set_color(png::ColorType::Rgba);
    let px: Vec<u8> = buf.iter().flat_map(|p| {
        let a = (p >> 24).max(1);
        let u = |s: u32| ((p >> s & 255) * 255 / a).min(255) as u8;
        [u(16), u(8), u(0), (p >> 24) as u8]
    }).collect();
    e.write_header().unwrap().write_image_data(&px).unwrap();
}

fn main() {
    let dir = std::env::args().nth(1).unwrap_or(".".into());
    let fonts = Fonts::load();
    let shot = |name: &str, s: f32, ui: &Ui| {
        let (w, h) = ((W * s).round() as i32, (H * s).round() as i32);
        let mut buf = vec![0; (w * h) as usize];
        let t = std::time::Instant::now();
        ui.draw(&mut Canvas::new(&mut buf, w, h, s, &fonts));
        println!("{name} {:?}", t.elapsed());
        save(format!("{dir}/{name}.png"), &buf, w, h);
    };
    let keys = |ui: &mut Ui, t: &str| for c in t.chars() {
        ui.act(match c { '=' => Act::Equals, c => Act::Ch(map_char(c).unwrap()) });
        while ui.tick(0.016) {}
    };
    let mut ui = Ui::new();
    keys(&mut ui, "1250*1.2+89.9");
    shot("saisie", 2.0, &ui);
    keys(&mut ui, "=");
    shot("resultat", 2.0, &ui);
    keys(&mut ui, "200+10%=√2=1/3=12*7.5=(12+8)*√144/π=");
    ui.act(Act::History);
    while ui.tick(0.016) {}
    ui.pointer_move(150.0, 330.0);
    while ui.tick(0.016) {}
    shot("historique", 2.0, &ui);
    ui.pointer_leave();
    ui.act(Act::History);
    keys(&mut ui, "19.99*3");
    ui.set_can_update(true);
    ui.set_checked("24/12/2026 à 19:10".into());
    ui.act(Act::Settings);
    while ui.tick(0.016) {}
    shot("parametres", 2.0, &ui);
    ui.set_news("1.3.0", &["1. Dix nouveaux thèmes.", "2. Un bouton Paramètres à côté de l'épingle.", "3. Beaucoup moins de processeur."], &fonts);
    ui.wheel(-9.0);
    while ui.tick(0.016) {}
    shot("mise-a-jour", 2.0, &ui);
    // Fenêtre des nouveautés et historique des versions.
    let all = calco_core::notes::read(calco_core::notes::SOURCE);
    for (name, theme, n) in [("nouveautes", 0, 1), ("nouveautes-clair", 6, 2)] {
        let mut ui = Ui::new();
        ui.set_prefs(Prefs { theme, ..Prefs::default() }, false);
        ui.show_notes(&all[..n]);
        while ui.tick(0.016) {}
        shot(name, 2.0, &ui);
    }
    let mut ui = Ui::new();
    ui.act(Act::Settings);
    ui.act(Act::Notes);
    while ui.tick(0.016) {}
    shot("versions", 2.0, &ui);
    // Un Calco par thème.
    for i in 0..calco_core::theme::COUNT {
        let mut ui = Ui::new();
        ui.set_prefs(Prefs { theme: i, ..Prefs::default() }, false);
        keys(&mut ui, "1250*1.2");
        shot(&format!("theme-{i:02}"), 1.0, &ui);
    }
}
