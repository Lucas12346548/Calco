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
                4 => ui.set_news("1.4.0", vec![("fr".into(), "1. Une nouveauté assez longue pour passer sur plusieurs lignes du panneau.".into()), ("en".into(), "2. Another.".into())]),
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
                13 if seed & 7 == 0 => ui.show_notes(&notes::all()[..1 + (seed >> 8 & 1) as usize]),
                14 if seed & 1 == 0 => {
                    ui.act(if seed & 2 == 0 { Act::Notes } else { Act::Understood });
                }
                15 if seed & 3 == 0 => {
                    ui.act([Act::Languages, Act::FollowLanguage, Act::Language((seed >> 9) as usize % langue::COUNT), Act::Return][(seed >> 5 & 3) as usize]);
                }
                16 if seed & 7 == 0 => ui.set_system_language([0x40C, 0x409, 0xC0A][(seed >> 5) as usize % 3], (0x80A, ".".into(), ",".into())),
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
        assert_eq!(click(&mut ui, x + 20.0, y + 20.0), Effect::Save, "{}", NAMES[i].t());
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
    ui.scroll = ui.max_scroll();
    ui.scroll_to = ui.scroll;
    let (x, y) = at(&ui, 3);
    assert_eq!(click(&mut ui, x, y), Effect::Save);
    assert!(!ui.prefs().auto);
    let (x, y) = at(&ui, 4);
    assert_eq!(click(&mut ui, x, y), Effect::Check);
    assert_eq!(click(&mut ui, x, y), Effect::None, "une seule recherche à la fois");
    ui.set_news("9.9.9", vec![("fr".into(), "1. Un point.".into())]);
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
    let all = notes::all();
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
    assert!(ui.error.is_some() && ui.copied == 0.0);
    settle(&mut ui);
    ui.act(Act::Clear);
    ui.paste("5+");
    assert_eq!((ui.copy(), ui.clipboard_text()), (Effect::Copy, Ok("5".into())));
}

/// La langue suit Windows, se choisit à la main, change tout de suite et se garde.
#[test]
fn choix_de_la_langue() {
    let id = |c: &str| langue::ALL[langue::by_code(c).unwrap()].windows_id;
    let mexico = || (0x080A, ".".to_string(), ",".to_string());
    let mut ui = Ui::new();
    ui.set_system_language(0x0409, (0x0409, ".".into(), ",".into()));
    assert_eq!((langue::language().code, tr::MENU_SETTINGS.t()), ("en", "Settings"));
    ui.act(Act::Settings);
    settle(&mut ui);
    let [x, y, w, h] = ui.placed(ui.settings_rows().0[7].unwrap().1);
    click(&mut ui, x + w / 2.0, y + h / 2.0);
    settle(&mut ui);
    assert!(ui.kind == Panel::Languages);
    // Chaque langue de la liste, à la souris.
    for (i, l) in langue::ALL.iter().enumerate() {
        let [x, y, ..] = ui.placed(Ui::language_row(i));
        assert_eq!(click(&mut ui, x + 40.0, y + 20.0), Effect::Save);
        assert_eq!((langue::language().code, ui.prefs().language, ui.prefs().language_auto), (l.code, l.windows_id, false));
    }
    ui.escape();
    settle(&mut ui);
    assert!(ui.kind == Panel::Settings && langue::language().code == "es");
    // Le choix est gardé, même si Windows est dans une autre langue.
    let kept = ui.prefs();
    let mut again = Ui::new();
    langue::set(0);
    again.set_system_language(0x040C, (0x040C, ",".into(), "\u{202f}".into()));
    again.set_prefs(kept, false);
    assert_eq!(langue::language().code, "es");
    // Retour à la langue de Windows, puis arrêt du suivi sans changer de langue.
    assert_eq!(again.act(Act::FollowLanguage), Effect::Save);
    assert_eq!(langue::language().code, "fr");
    again.act(Act::FollowLanguage);
    assert_eq!((langue::language().code, again.prefs().language, again.prefs().language_auto), ("fr", id("fr"), false));
    // Réglage abîmé : langue de Windows. Langue non traduite : français.
    again.set_prefs(Prefs { language: 77, language_auto: false, ..Prefs::default() }, false);
    assert_eq!(langue::language().code, "fr");
    again.set_prefs(Prefs::default(), false);
    again.set_system_language(0x0407, (0x0407, ",".into(), ".".into()));
    assert_eq!((langue::language().code, langue::thousands()), ("fr", '\u{202f}'), "les nombres allemands ne passent pas en français");
    // Espagnol du Mexique : mêmes textes, autres nombres.
    again.set_system_language(0x080A, mexico());
    assert_eq!((tr::MENU_SETTINGS.t(), langue::numbers("1\u{202f}234,5").as_str()), ("Ajustes", "1,234.5"));
}

/// Le même calcul donne la même valeur dans chaque langue. Seule l'écriture change.
#[test]
fn calculs_dans_chaque_langue() {
    for (code, shown) in [("fr", "2469135,5"), ("en", "2469135.5"), ("es", "2469135,5")] {
        let mut ui = Ui::new();
        ui.act(Act::Language(langue::by_code(code).unwrap()));
        for c in "1234567,75×2=".chars() {
            ui.act(if c == '=' { Act::Equals } else { Act::Ch(c) });
        }
        assert_eq!(ui.clipboard_text(), Ok(shown.into()), "{code}");
        // La touche décimale montre le même signe que le résultat.
        settle(&mut ui);
        crate::canvas::journal::take();
        ui.draw(&mut Canvas::new(&mut vec![0; (W * H) as usize], W as i32, H as i32, 1.0, &Fonts::load()));
        let keys = crate::canvas::journal::take();
        assert!(keys.iter().any(|t| t.0 == if code == "en" { "." } else { "," }) && !keys.iter().any(|t| t.0 == if code == "en" { "," } else { "." }), "{code}");
        assert_eq!(ui.history[0], ("1\u{202f}234\u{202f}567,75\u{2009}×\u{2009}2".into(), Val::D("2469135.50".parse().unwrap())), "{code}");
        // Copié puis collé : même nombre.
        let t = ui.clipboard_text().unwrap();
        ui.act(Act::Clear);
        ui.paste(&t);
        assert_eq!(ui.clipboard_text(), Ok(shown.into()), "{code}");
    }
}

/// Tous les écrans dans une langue : chaque texte dessiné, avec sa place.
fn every_screen(code: &str) -> Vec<(&'static str, String, f32, f32)> {
    use crate::canvas::journal;
    let fonts = Fonts::load();
    let mut buf = vec![0; (W * H) as usize];
    let mut out: Vec<(&'static str, String, f32, f32)> = Vec::new();
    let mut ui = Ui::new();
    let mut shot = |name: &'static str, ui: &mut Ui| {
        settle(ui);
        // Du haut en bas du panneau.
        for _ in 0..40 {
            journal::take();
            ui.draw(&mut Canvas::new(&mut buf, W as i32, H as i32, 1.0, &fonts));
            settle(ui);
            let texts = journal::take();
            // Deux textes sur la même ligne ne se touchent pas, sauf chiffres et signes du clavier.
            for (i, a) in texts.iter().enumerate() {
                for b in &texts[i + 1..] {
                    let words = |t: &str| t.chars().filter(|c| c.is_alphabetic()).count() > 2;
                    if (a.3 - b.3).abs() < 6.0 && a.1 < b.2 && b.1 < a.2 && words(&a.0) && words(&b.0) && name != "nouveautés" {
                        panic!("{code} · {name} : « {} » touche « {} »", a.0, b.0);
                    }
                }
            }
            out.extend(texts.into_iter().map(|(t, a, b, _)| (name, t, a, b)));
            if !ui.wheel(-3.0) {
                break;
            }
            settle(ui);
        }
    };
    ui.act(Act::Language(langue::by_code(code).unwrap()));
    ui.act(Act::History);
    shot("historique vide", &mut ui);
    ui.act(Act::History);
    for t in ["1234567,5+1=", "5÷0=", "√−1=", "9^999=", "()="] {
        ui.act(Act::Clear);
        for c in t.chars() {
            ui.act(if c == '=' { Act::Equals } else { Act::Ch(c) });
        }
        shot("calcul", &mut ui);
    }
    ui.act(Act::Clear);
    ui.act(Act::Copy);
    ui.copied = 1.0;
    ui.draw(&mut Canvas::new(&mut vec![0; (W * H) as usize], W as i32, H as i32, 1.0, &Fonts::load()));
    ui.act(Act::History);
    shot("historique", &mut ui);
    ui.act(Act::Themes);
    shot("thèmes", &mut ui);
    for can in [false, true] {
        ui.set_can_update(can);
        ui.set_checked(can.then_some([2026, 12, 24, 19, 10]));
        ui.act(Act::Settings);
        for (motion, p) in [
            (true, Phase::Idle), (false, Phase::Checking), (true, Phase::UpToDate), (true, Phase::Offline), (true, Phase::Unreachable), (true, Phase::Ready),
            (true, Phase::Downloading(42)), (true, Phase::Installing), (true, Phase::Failed),
        ] {
            if p == Phase::Ready && can {
                ui.set_news("1.10.10", ["fr", "en", "es"].map(|l| (l.into(), format!("#{l}"))).into());
            }
            ui.set_system_motion(motion);
            ui.set_phase(p);
            ui.wheel(99.0);
            shot("paramètres", &mut ui);
        }
        ui.act(Act::Follow);
        shot("paramètres", &mut ui);
        ui.act(Act::Follow);
        ui.act(Act::Return);
        settle(&mut ui);
    }
    ui.act(Act::Settings);
    ui.act(Act::Languages);
    shot("langues", &mut ui);
    ui.act(Act::Return);
    ui.act(Act::Notes);
    shot("versions", &mut ui);
    ui.act(Act::Return);
    ui.act(Act::Return);
    ui.show_notes(&notes::all()[..2]);
    shot("nouveautés", &mut ui);
    out
}

/// Aucun texte en dur : ce qui s'écrit pareil en français et ailleurs doit être un nom propre ou un nombre.
/// Et aucun texte ne sort de la fenêtre, quelle que soit la langue.
#[test]
fn textes_de_chaque_ecran() {
    let same = ["Calco", "Maquis", "Nord", "Sakura", "Français", "English", "Español", "1.10.10", "#"];
    let french: std::collections::HashSet<String> = every_screen("fr").into_iter().map(|t| t.1).collect();
    for l in langue::ALL.iter() {
        let all = every_screen(l.code);
        assert!(all.len() > 400);
        for (screen, t, left, right) in &all {
            assert!(*left >= 8.0 && *right <= W - 8.0 || *screen == "calcul", "{} · {screen} : « {t} » déborde, de {left} à {right}", l.code);
            let letters = t.chars().filter(|c| c.is_alphabetic() && *c != 'π').count();
            if l.code == "fr" || letters < 3 || !french.contains(t) || same.iter().any(|s| t.starts_with(s)) {
                continue;
            }
            // Un mot commun aux deux langues est permis s'il vient bien des traductions ou des notes.
            let known = [include_str!("../../langues/en.json"), include_str!("../../langues/es.json"), l.notes].iter().any(|f| f.contains(t.as_str()));
            assert!(known, "{} · {screen} : « {t} » est en dur", l.code);
        }
    }
}

/// Les textes à côté d'un interrupteur ou dans un bouton tiennent dans leur place, dans chaque langue.
#[test]
fn place_des_textes() {
    let fonts = Fonts::load();
    let news = [("version", "1.10.10")];
    let percent = [("percent", "100")];
    for i in 0..langue::COUNT {
        langue::set(i);
        let mut rows: Vec<(String, f32, Weight, f32)> = Vec::new();
        for (t, size, room) in [
            (&tr::THEME_FOLLOW, 14.5, 236.0), (&tr::THEME_FOLLOW_ON, 11.5, 236.0), (&tr::THEME_FOLLOW_OFF, 11.5, 236.0), (&tr::SETTINGS_ANIMATIONS, 14.5, 236.0),
            (&tr::SETTINGS_ANIMATIONS_HINT, 11.5, 236.0), (&tr::SETTINGS_ANIMATIONS_WINDOWS, 11.5, 236.0), (&tr::SETTINGS_LANGUAGE_FOLLOW, 14.5, 236.0),
            (&tr::SETTINGS_LANGUAGE_FOLLOW_HINT, 11.5, 262.0), (&tr::UPDATE_AUTO, 14.5, 236.0), (&tr::UPDATE_AUTO_HINT, 11.5, 236.0), (&tr::MENU_VERSIONS, 14.5, 260.0),
        ] {
            rows.push((t.t().into(), size, Regular, room));
        }
        for t in [&tr::UPDATE_OFFLINE, &tr::UPDATE_UNREACHABLE, &tr::UPDATE_READY, &tr::UPDATE_RESTART, &tr::UPDATE_FAILED] {
            rows.push((t.t().into(), 12.5, Regular, 290.0));
        }
        rows.push((tr::CALCULATOR_CLEAR.t().into(), 14.0, Medium, 66.0));
        rows.push((tr::UPDATE_WHATS_NEW.with(&news), 14.0, Medium, 284.0));
        rows.push((tr::UPDATE_DOWNLOAD_PERCENT.with(&percent), 14.0, Medium, 270.0));
        for t in [tr::UPDATE_INSTALL_VERSION.with(&news), tr::UPDATE_INSTALLING.t().into(), tr::COMMON_RETRY.t().into(), tr::UPDATE_PERCENT.with(&percent)] {
            rows.push((t, 12.0, Medium, 98.0));
        }
        for (dark, light) in [(14, 9), (15, 11)] {
            let pair = [("dark", NAMES[dark].t()), ("light", NAMES[light].t())];
            rows.push((tr::THEME_FOLLOW_PAIR.with(&pair), 11.5, Regular, 250.0));
        }
        for (t, size, w, room) in rows {
            let is = fonts.measure(&t, size, w);
            assert!(is <= room, "{} : « {t} » fait {is} pour {room}", langue::language().code);
        }
    }
}
