//! Dessine chaque écran dans des images. Exemple : cargo run --example captures -- dossier 2 en
use pose::{ecran::*, fond::{H, W}};

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "captures".into());
    let s: f32 = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(1.);
    let language = std::env::args().nth(3).and_then(|c| calco_core::langue::by_code(&c)).unwrap_or(0);
    calco_core::langue::set(language);
    std::fs::create_dir_all(&dir).unwrap();
    let fonts = pose::fonts();
    let (w, h) = ((W * s).round() as i32, (H * s).round() as i32);
    let shot = |name: &str, un: bool, previous: Option<&str>, f: &dyn Fn(&mut Screen)| {
        let mut base = vec![0; (w * h) as usize];
        let t = std::time::Instant::now();
        backdrop(&mut base, w, h, s, &fonts, un);
        let t = t.elapsed();
        let mut sc = Screen::new(Facts { uninstall: un, version: env!("CARGO_PKG_VERSION").into(), previous: previous.map(Into::into), folder: r"C:\Users\Lucas\AppData\Local\Programs\Calco".into() });
        f(&mut sc);
        while sc.tick(0.016) {}
        sc.mark_all();
        let mut buf = base.clone();
        sc.draw_changes(&base, &mut buf, w, h, s, &fonts);
        let px: Vec<u8> = buf.iter().flat_map(|p| {
            let a = (p >> 24).max(1);
            let u = |s: u32| ((p >> s & 255) * 255 / a).min(255) as u8;
            [u(16), u(8), u(0), (p >> 24) as u8]
        }).collect();
        let mut e = png::Encoder::new(std::fs::File::create(format!("{dir}/{name}.png")).unwrap(), w as u32, h as u32);
        e.set_color(png::ColorType::Rgba);
        e.write_header().unwrap().write_image_data(&px).unwrap();
        println!("{name} : fond dessiné en {t:?}");
    };
    shot("1-accueil", false, None, &|_| {});
    shot("2-options", false, None, &|s| s.show(Page::Options));
    shot("3-installation", false, None, &|s| { s.show(Page::Working); s.set_progress(0.62, calco_core::langue::tr::INSTALLER_STEP_COPY.t()); });
    shot("4-fin", false, None, &|s| s.show(Page::Done));
    shot("5-erreur", false, Some("1.2.0"), &|s| s.show(Page::Failed(calco_core::langue::tr::INSTALLER_ERROR_ACCESS.t().into(), true)));
    shot("6-mise-a-jour", false, Some("1.2.0"), &|s| { s.tab(false); s.tab(false); s.tab(false); });
    shot("7-desinstaller", true, None, &|_| {});
    shot("8-desinstalle", true, None, &|s| s.show(Page::Done));
    shot("9-survol", false, None, &|s| { s.pointer_move(700., 470.); s.pointer_down(540., 470.); });
}
