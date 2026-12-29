//! Calco à plusieurs formes, pour l'œil : cargo run --example formes -- dossier
use calco_core::canvas::{Canvas, Fonts};
use calco_core::ui::{Act, Prefs, Ui, scale_for};
use std::io::BufWriter;

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let fonts = Fonts::load();
    let shot = |name: &str, w: i32, h: i32, full: bool, p: Prefs, f: &dyn Fn(&mut Ui)| {
        let mut ui = Ui::new();
        ui.set_can_update(true);
        ui.set_prefs(p, false);
        let s = scale_for(w as f32, h as f32, 1.0);
        ui.set_view(w as f32 / s, h as f32 / s, full);
        for k in "1250×3=84÷7=2,5×4=".chars() {
            ui.act(if k == '=' { Act::Equals } else { Act::Ch(k) });
        }
        ui.paste("1200+15%");
        f(&mut ui);
        ui.finish();
        ui.draw(&mut Canvas::new(&mut vec![0; (w * h) as usize], w, h, s, &fonts));
        ui.finish();
        let mut buf = vec![0; (w * h) as usize];
        ui.draw(&mut Canvas::new(&mut buf, w, h, s, &fonts));
        let file = std::fs::File::create(format!("{dir}/{name}.png")).unwrap();
        let mut e = png::Encoder::new(BufWriter::new(file), w as u32, h as u32);
        e.set_color(png::ColorType::Rgba);
        let data: Vec<u8> = buf.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8, (p >> 24) as u8]).collect();
        e.write_header().unwrap().write_image_data(&data).unwrap();
    };
    let d = Prefs::default();
    let sci = Prefs { science: true, theme: 3, ..d };
    shot("base", 340, 580, false, d, &|_| {});
    shot("plein", 1920, 1040, true, d, &|_| {});
    shot("plein-conv", 1366, 728, true, sci, &|u| { u.act(Act::Convert); u.act(Act::Settings); });
    shot("moitie", 683, 728, false, d, &|_| {});
    shot("haute", 420, 1040, false, d, &|_| {});
    shot("basse", 340, 490, false, sci, &|_| {});
    shot("large-basse", 900, 400, false, d, &|u| { u.act(Act::Themes); });
    shot("mini", 238, 343, false, d, &|_| {});
    shot("portrait", 1080, 1880, true, d, &|u| { u.act(Act::History); });
    shot("carre", 620, 580, false, d, &|u| { u.act(Act::Settings); });
}
