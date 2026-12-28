use super::*;

fn settle(ui: &mut Ui) {
    let mut n = 0;
    while ui.tick(0.016) {
        n += 1;
        assert!(n < 400, "une animation ne s'arrête pas");
    }
}

/// Clics, touches et images au hasard : rien ne plante, tout finit par s'arrêter,
/// et le dessin par zones donne la même image que le dessin complet, au pixel près.
#[test]
fn zones_et_robustesse() {
    let fonts = Fonts::load();
    for s in [0.75f32, 1.25] {
        let (w, h) = ((W * s).round() as i32, (H * s).round() as i32);
        let (mut a, mut b) = (vec![0; (w * h) as usize], vec![0; (w * h) as usize]);
        let mut ui = Ui::new();
        ui.set_can_update(true);
        let mut seed = 7u64;
        for i in 0..1500 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let (x, y) = ((seed >> 40) as f32 % W, (seed >> 20 & 0xffff) as f32 % H);
            match seed >> 58 {
                0..=2 => {
                    ui.wheel((seed % 5) as f32 - 2.0);
                }
                3 => ui.set_phase(Phase::Downloading((seed % 100) as u8)),
                4 => ui.set_news("1.4.0", &["1. Une nouveauté assez longue pour passer sur plusieurs lignes du panneau.", "2. Une autre."], &fonts),
                5 => ui.set_system_light(seed & 64 == 0),
                6 => {
                    ui.escape();
                }
                7 => {
                    ui.act(Act::Equals);
                }
                8 => ui.set_phase(Phase::Offline),
                9..=11 => {
                    ui.act(Act::Ch(['1', '7', '+', '×', '÷', '0'][(seed % 6) as usize]));
                }
                13 if seed & 7 == 0 => ui.show_notes(&notes::read(notes::SOURCE)[..1 + (seed >> 8 & 1) as usize]),
                14 if seed & 1 == 0 => {
                    ui.act(if seed & 2 == 0 { Act::Notes } else { Act::Understood });
                }
                12 => {
                    ui.pointer_leave();
                }
                _ => {
                    ui.pointer_move(x, y);
                    if seed & 3 == 0 {
                        ui.pointer_down(x, y);
                    }
                    if seed & 12 == 0 {
                        ui.pointer_up(x, y);
                    }
                }
            }
            ui.tick(0.016);
            ui.draw_changes(&mut Canvas::new(&mut a, w, h, s, &fonts));
            if i % 3 == 0 {
                ui.draw(&mut Canvas::new(&mut b, w, h, s, &fonts));
                if let Some(p) = a.iter().zip(&b).position(|(x, y)| x != y) {
                    panic!("étape {i}, échelle {s} : pixel {},{} différent", p as i32 % w, p as i32 / w);
                }
            }
        }
        ui.pointer_leave();
        settle(&mut ui);
        ui.draw_changes(&mut Canvas::new(&mut a, w, h, s, &fonts));
        // Au repos, plus rien n'est demandé.
        assert!(!ui.tick(0.016) && ui.dirty_n == 0);
        assert!(ui.draw_changes(&mut Canvas::new(&mut a, w, h, s, &fonts)).is_empty());
    }
}

/// Le survol d'une touche ne redessine que cette touche.
#[test]
fn zone_du_survol() {
    let fonts = Fonts::load();
    let mut buf = vec![0; (W * H) as usize];
    let mut ui = Ui::new();
    settle(&mut ui);
    ui.draw_changes(&mut Canvas::new(&mut buf, W as i32, H as i32, 1.0, &fonts));
    assert!(ui.pointer_move(50.0, 340.0));
    assert!(!ui.pointer_move(52.0, 341.0), "bouger sur la même touche ne réveille rien");
    ui.tick(0.016);
    let r = ui.draw_changes(&mut Canvas::new(&mut buf, W as i32, H as i32, 1.0, &fonts));
    assert_eq!(r.len(), 1);
    let r = r[0];
    assert!((r[2] - r[0]) * (r[3] - r[1]) < 6000, "{r:?}");
}

fn click(ui: &mut Ui, x: f32, y: f32) -> Effect {
    ui.pointer_move(x, y);
    let a = ui.pointer_down(x, y);
    let b = ui.pointer_up(x, y);
    if a == Effect::None { b } else { a }
}

#[test]
fn chaque_theme() {
    let mut ui = Ui::new();
    ui.act(Act::Themes);
    settle(&mut ui);
    for i in 0..COUNT {
        ui.scroll = (Ui::card(i)[1] - 40.0).clamp(0.0, ui.max_scroll());
        ui.scroll_to = ui.scroll;
        let [x, y, ..] = ui.placed(Ui::card(i));
        assert_eq!(click(&mut ui, x + 20.0, y + 20.0), Effect::Save, "{}", NAMES[i]);
        settle(&mut ui);
        assert_eq!(ui.palette(), THEMES[i]);
        assert_eq!(ui.prefs().theme, i);
    }
    // Un réglage abîmé redevient le thème de base.
    ui.set_prefs(Prefs { theme: 99, ..Prefs::default() }, false);
    assert_eq!(ui.palette(), THEMES[0]);
}

#[test]
fn suivre_windows() {
    let mut ui = Ui::new();
    ui.set_prefs(Prefs { dark: 8, light: 9, ..Prefs::default() }, true);
    ui.act(Act::Follow);
    settle(&mut ui);
    assert_eq!(ui.palette(), THEMES[9]);
    ui.set_system_light(false);
    settle(&mut ui);
    assert_eq!(ui.palette(), THEMES[8]);
    // Un choix précis coupe le suivi et sera repris pour le sombre.
    ui.act(Act::Theme(13));
    ui.set_system_light(true);
    settle(&mut ui);
    assert_eq!((ui.palette(), ui.prefs().follow, ui.prefs().dark), (THEMES[13], false, 13));
}

#[test]
fn parametres() {
    let fonts = Fonts::load();
    let mut ui = Ui::new();
    ui.set_can_update(true);
    assert!(ui.settings.is_none());
    ui.act(Act::Settings);
    settle(&mut ui);
    assert!(ui.settings.is_some());
    let at = |ui: &Ui, i: usize| {
        let [x, y, w, h] = ui.placed(ui.settings_rows().0[i].unwrap().1);
        (x + w / 2.0, y + h / 2.0)
    };
    let (x, y) = at(&ui, 2);
    assert_eq!(click(&mut ui, x, y), Effect::Save);
    assert!(!ui.prefs().animations && !ui.motion());
    let (x, y) = at(&ui, 3);
    assert_eq!(click(&mut ui, x, y), Effect::Save);
    assert!(!ui.prefs().auto);
    let (x, y) = at(&ui, 4);
    assert_eq!(click(&mut ui, x, y), Effect::Check);
    assert_eq!(click(&mut ui, x, y), Effect::None, "une seule recherche à la fois");
    ui.set_news("9.9.9", &["1. Un point."], &fonts);
    ui.scroll = ui.max_scroll();
    ui.scroll_to = ui.scroll;
    let (x, y) = at(&ui, 5);
    assert_eq!(click(&mut ui, x, y), Effect::Update);
    assert_eq!(ui.phase(), Phase::Downloading(0));
    // Thème ouvert depuis les paramètres : le retour y ramène, Échap aussi.
    ui.act(Act::Themes);
    assert!(ui.settings.is_none());
    ui.escape();
    assert!(ui.settings.is_some());
    ui.escape();
    settle(&mut ui);
    assert!(ui.settings.is_none() && !ui.panel_open, "la mémoire du panneau est rendue");
}

#[test]
fn historique_garde() {
    let mut a = Ui::new();
    for k in "1÷3=2^0,5=12×3=".chars() {
        a.act(if k == '=' { Act::Equals } else { Act::Ch(k) });
    }
    let mut b = Ui::new();
    b.import_history(&a.export_history());
    b.import_history("n'importe quoi\nd1\nfzz\tx\n");
    assert_eq!(a.history.len(), 3);
    assert_eq!(a.history, b.history);
}

/// Fenêtre réduite : tout s'arrête d'un coup.
#[test]
fn fin_immediate() {
    let mut ui = Ui::new();
    ui.act(Act::Ch('7'));
    ui.act(Act::Copy);
    ui.finish();
    assert!(!ui.tick(0.016));
}

/// La fenêtre des nouveautés : elle bloque ce qui est derrière, défile, se ferme et rend sa mémoire.
#[test]
fn fenetre_des_nouveautes() {
    let all = notes::read(notes::SOURCE);
    let mut ui = Ui::new();
    ui.show_notes(&[]);
    assert!(ui.modal.is_none(), "sans note, rien ne s'ouvre");
    for (how, news) in [("bouton", &all[..1]), ("croix", &all[..2]), ("Échap", &all[..1]), ("Entrée", &all[..])] {
        ui.show_notes(news);
        settle(&mut ui);
        assert!(ui.notes_open());
        // Rien ne passe derrière : ni souris, ni clavier, ni collage.
        ui.act(Act::Ch('7'));
        ui.act(Act::Settings);
        ui.paste("12+3");
        click(&mut ui, 50.0, 540.0);
        assert!(ui.ed.expr.is_empty() && !ui.panel_open && ui.notes_open(), "{how}");
        assert_eq!(click(&mut ui, W - 60.0, 20.0), Effect::Minimize);
        if news.len() > 1 {
            assert!(ui.wheel(-2.0) && ui.wheel(-9999.0) && !ui.wheel(-1.0) && ui.wheel(9999.0), "{how}");
        }
        settle(&mut ui);
        let find = |ui: &Ui, a: Act| {
            (0..580).flat_map(|y| (0..34).map(move |x| (x as f32 * 10.0, y as f32))).find(|&(x, y)| ui.hit(x, y) == Some(a)).unwrap()
        };
        match how {
            "bouton" | "croix" => {
                let (x, y) = find(&ui, if how == "croix" { Act::Dismiss } else { Act::Understood });
                click(&mut ui, x + 1.0, y + 1.0);
            }
            "Échap" => {
                ui.escape();
            }
            _ => {
                ui.act(Act::Equals);
            }
        }
        assert!(!ui.notes_open(), "{how}");
        settle(&mut ui);
        assert!(ui.modal.is_none(), "la mémoire est rendue : {how}");
    }
    // Calco marche tout de suite après.
    ui.act(Act::Ch('7'));
    assert_eq!(ui.ed.expr, ['7']);
}

/// L'historique des versions s'ouvre depuis les paramètres, avec ou sans installateur, et y revient.
#[test]
fn historique_des_versions() {
    for can in [true, false] {
        let mut ui = Ui::new();
        ui.set_can_update(can);
        ui.act(Act::Settings);
        settle(&mut ui);
        ui.wheel(-99.0);
        settle(&mut ui);
        let [x, y, w, h] = ui.placed(ui.settings_rows().0[6].unwrap().1);
        click(&mut ui, x + w / 2.0, y + h / 2.0);
        settle(&mut ui);
        assert!(ui.kind == Panel::Notes && ui.sheet.is_some() && ui.settings.is_none());
        assert!(ui.max_scroll() > 100.0 && ui.wheel(-3.0));
        ui.escape();
        settle(&mut ui);
        assert!(ui.kind == Panel::Settings && ui.sheet.is_none());
        ui.escape();
        settle(&mut ui);
        assert!(!ui.panel_open);
    }
}

/// Copier un calcul impossible montre l'erreur et ne remplace pas le presse papiers.
#[test]
fn copie_impossible() {
    let mut ui = Ui::new();
    assert_eq!((ui.copy(), ui.clipboard_text()), (Effect::Copy, Ok("0".into())));
    ui.paste("5/0");
    assert_eq!(ui.copy(), Effect::None);
    assert!(ui.error && ui.copied == 0.0);
    settle(&mut ui);
    ui.act(Act::Clear);
    ui.paste("5+");
    assert_eq!((ui.copy(), ui.clipboard_text()), (Effect::Copy, Ok("5".into())));
}
