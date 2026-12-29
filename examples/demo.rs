//! Images de la démo du README : cargo run --release --example demo -- dossier
use calco_core::{canvas::{Canvas, Fonts}, ui::*};

fn main() {
    let dir = std::env::args().nth(1).unwrap_or(".".into());
    let fonts = Fonts::load();
    let s = 1.5;
    let (w, h) = ((W * s) as i32, (H * s) as i32);
    let mut ui = Ui::new();
    let mut n = 0;
    let mut frames = |ui: &mut Ui, count: usize| {
        for _ in 0..count {
            for _ in 0..3 {
                ui.tick(1.0 / 75.0);
            }
            let mut buf = vec![0u32; (w * h) as usize];
            ui.draw(&mut Canvas::new(&mut buf, w, h, s, &fonts));
            // Coins posés sur le gris foncé de GitHub.
            let raw: Vec<u8> = buf.iter().flat_map(|p| {
                let k = 255 - (p >> 24);
                [16, 8, 0].map(|b| ((p >> b & 255) + [13, 17, 23][(16 - b) as usize / 8] * k / 255) as u8)
            }).collect();
            let mut e = png::Encoder::new(std::fs::File::create(format!("{dir}/d{n:04}.png")).unwrap(), w as u32, h as u32);
            e.set_color(png::ColorType::Rgb);
            e.write_header().unwrap().write_image_data(&raw).unwrap();
            n += 1;
        }
    };
    let press = |ui: &mut Ui, c: char| {
        ui.act(match c {
            '=' => Act::Equals,
            '(' | ')' => Act::Paren,
            'h' => Act::History,
            's' => Act::Settings,
            't' => Act::Themes,
            c => Act::Ch(c),
        });
    };
    frames(&mut ui, 14);
    for c in "1250×1,2+89,9=".chars() {
        press(&mut ui, c);
        frames(&mut ui, if c == '=' { 34 } else { 5 });
    }
    for c in "−10%=".chars() {
        press(&mut ui, c);
        frames(&mut ui, if c == '=' { 30 } else { 7 });
    }
    for c in "√144×(7−2)=".chars() {
        press(&mut ui, c);
        frames(&mut ui, if c == '=' { 28 } else { 5 });
    }
    press(&mut ui, 'h');
    frames(&mut ui, 30);
    ui.escape();
    ui.escape();
    // Euros en dollars.
    ui.set_rates(calco_core::units::Rates::read("2026-12-28 USD=1.0677").unwrap());
    ui.act(Act::Convert);
    frames(&mut ui, 14);
    ui.act(Act::Kinds);
    frames(&mut ui, 22);
    ui.act(Act::Kind(0));
    frames(&mut ui, 10);
    for c in "250".chars() {
        press(&mut ui, c);
        frames(&mut ui, 7);
    }
    frames(&mut ui, 24);
    ui.escape();
    ui.escape();
    // Fonctions scientifiques.
    ui.act(Act::Science);
    frames(&mut ui, 16);
    for a in [Act::Ch('s'), Act::Ch('3'), Act::Ch('0'), Act::Equals] {
        ui.act(a);
        frames(&mut ui, 8);
    }
    frames(&mut ui, 20);
    ui.act(Act::Science);
    frames(&mut ui, 10);
    press(&mut ui, 't');
    frames(&mut ui, 18);
    for i in [15, 9, 0] {
        ui.act(Act::Theme(i));
        frames(&mut ui, 16);
    }
    ui.escape();
    ui.escape();
    frames(&mut ui, 12);
}
