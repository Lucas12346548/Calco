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
    // Nouvelles fonctions : curseur, retour en arrière, fonctions, conversions et aide.
    let rates = calco_core::units::Rates::read("2026-12-28 USD=1.0677 GBP=0.83538 CHF=0.9237 CAD=1.5321 JPY=173.58 AUD=1.6424").unwrap();
    for (theme, end) in [(0, ""), (6, "-clair")] {
        let new = || {
            let mut ui = Ui::new();
            ui.set_prefs(Prefs { theme, ..Prefs::default() }, false);
            while ui.tick(0.016) {}
            ui
        };
        let save = |name: &str, ui: &mut Ui| {
            while ui.tick(0.016) {}
            // La taille du texte se cale au premier dessin.
            ui.draw(&mut Canvas::new(&mut vec![0; (W * H) as usize], W as i32, H as i32, 1.0, &fonts));
            while ui.tick(0.016) {}
            shot(&format!("{name}{end}"), 2.0, ui);
        };
        let mut ui = new();
        keys(&mut ui, "1250*1.2+89.9");
        for _ in 0..6 {
            ui.act(Act::Left);
        }
        save("curseur", &mut ui);
        keys(&mut ui, "+123456789*987654321");
        save("curseur-long", &mut ui);
        ui.act(Act::Clear);
        save("annuler", &mut ui);
        let mut ui = new();
        keys(&mut ui, "125+348*2");
        ui.act(Act::Left);
        ui.act(Act::Left);
        for _ in 0..3 {
            ui.act(Act::Select(Step::Left));
        }
        save("selection", &mut ui);
        let mut ui = new();
        ui.act(Act::Science);
        for c in ['s', '3', '0', ')', '+', 'g', '1', '0', '0'] {
            ui.act(Act::Ch(c));
        }
        save("science", &mut ui);
        let mut ui = new();
        ui.act(Act::Convert);
        ui.act(Act::Kinds);
        save("types", &mut ui);
        ui.act(Act::Kind(0));
        ui.set_rates(rates.clone());
        keys(&mut ui, "25*2");
        save("argent", &mut ui);
        ui.act(Act::Side(1));
        save("monnaies", &mut ui);
        ui.act(Act::Return);
        ui.act(Act::Kind(1));
        keys(&mut ui, "+2");
        ui.act(Act::Left);
        save("longueur", &mut ui);
        ui.act(Act::Help);
        save("aide", &mut ui);
        ui.wheel(-7.0);
        save("aide-2", &mut ui);
        let mut ui = new();
        ui.act(Act::Convert);
        ui.act(Act::Kind(9));
        save("heures-vide", &mut ui);
        keys(&mut ui, "2,45+1,30");
        save("heures", &mut ui);
        ui.act(Act::Side(1));
        save("heures-unites", &mut ui);
        ui.act(Act::Return);
        ui.act(Act::Equals);
        ui.act(Act::History);
        save("heures-historique", &mut ui);
        ui.act(Act::Help);
        ui.wheel(-14.0);
        save("aide-3", &mut ui);
        let mut ui = new();
        ui.act(Act::Convert);
        ui.act(Act::Kind(10));
        keys(&mut ui, "249,9");
        save("tva", &mut ui);
        ui.act(Act::Side(1));
        save("tva-taux", &mut ui);
        ui.act(Act::Return);
        ui.act(Act::Swap);
        save("ttc", &mut ui);
        ui.act(Act::Kind(11));
        ui.act(Act::Clear);
        save("remise-vide", &mut ui);
        keys(&mut ui, "79,9");
        save("remise", &mut ui);
        ui.act(Act::Side(1));
        save("remise-taux", &mut ui);
        let mut ui = new();
        ui.pointer_move(156.0, 20.0);
        save("nom", &mut ui);
        ui.set_can_update(true);
        ui.act(Act::Settings);
        save("reglages", &mut ui);
    }
    // Un Calco par thème.
    for i in 0..calco_core::theme::COUNT {
        let mut ui = Ui::new();
        ui.set_prefs(Prefs { theme: i, ..Prefs::default() }, false);
        keys(&mut ui, "1250*1.2");
        shot(&format!("theme-{i:02}"), 1.0, &ui);
    }
}
