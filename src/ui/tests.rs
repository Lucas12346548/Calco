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
    // Taille de base, écran très large, très haut, et tout petit.
    for (s, lw, lh) in [(0.75f32, W, H), (1.25, W, H), (0.6, 1032.0, H), (0.6, W, 1100.0), (0.8, 760.0, LOW), (0.7, 520.0, 700.0)] {
        let (w, h) = ((lw * s).round() as i32, (lh * s).round() as i32);
        let (mut a, mut b) = (vec![0; (w * h) as usize], vec![0; (w * h) as usize]);
        let mut ui = Ui::new();
        ui.set_can_update(true);
        ui.set_view(w as f32 / s, h as f32 / s, lw == 1032.0);
        let mut seed = 7u64;
        for i in 0..2000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let (x, y) = ((seed >> 40) as f32 % lw, (seed >> 20 & 0xffff) as f32 % lh);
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
                15..=22 => {
                    ui.act([
                        Act::Select(Step::Left), Act::Select(Step::Begin), Act::SelectAll, Act::Cut, Act::Science, Act::Convert, Act::Kinds, Act::Side(0), Act::Side(1), Act::Swap, Act::Left, Act::Right, Act::Begin, Act::End, Act::Delete, Act::Undo,
                        Act::Redo, Act::Reopen, Act::Help, Act::Inverse, Act::Angle, Act::Ch('s'), Act::Ch('!'), Act::Left, Act::Kind((seed >> 9) as usize % 12), Act::Unit((seed >> 9) as usize % 3), Act::Kind(9), Act::Ch(','), Act::Larger, Act::Smaller, Act::Keep,
                    ][(seed >> 5) as usize % 31]);
                }
                23 => ui.set_net([Net::Idle, Net::Loading, Net::Offline][(seed % 3) as usize]),
                24 => ui.set_rates(crate::units::Rates::read("2026-12-28 USD=1.0677").unwrap()),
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
            // Une fois sur deux par bandes, comme en plein écran.
            if i % 2 == 0 {
                ui.draw_changes(&mut Canvas::new(&mut a, w, h, s, &fonts));
            } else {
                let mut band = vec![0; (w * 50) as usize];
                bands(&mut ui, &mut band, &mut a, (w, h), 50, s, &fonts);
            }
            if i % 3 == 0 {
                ui.draw(&mut Canvas::new(&mut b, w, h, s, &fonts));
                if let Some(p) = a.iter().zip(&b).position(|(x, y)| x != y) {
                    panic!("étape {i}, échelle {s}, {lw} x {lh}, défile {} sur {}, {:x} au lieu de {:x}, {} : pixel {},{} différent, op {}, sci {}, conv {} {}, panneau {} {}, survol {:?}, tip {}", ui.scroll, ui.max_scroll(), a[p], b[p], match ui.kind { Panel::History => "historique", Panel::Themes => "thèmes", Panel::Settings => "réglages", Panel::Notes => "notes", Panel::Help => "aide", _ => "choix" }, p as i32 % w, p as i32 / w, seed >> 58, ui.sci, ui.conv.open, ui.conv.t, ui.panel_open, ui.panel, ui.hover, ui.tip);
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

/// Recolle une image dessinée par bandes.
fn bands(ui: &mut Ui, band: &mut [u32], out: &mut [u32], (w, h): (i32, i32), rows: i32, s: f32, fonts: &Fonts) {
    ui.draw_bands(band, w, h, rows, s, fonts, |band, [x0, y0, x1, y1], first| {
        for y in y0..y1 {
            let (to, from) = ((y * w) as usize, ((y - first) * w) as usize);
            out[to + x0 as usize..to + x1 as usize].copy_from_slice(&band[from + x0 as usize..from + x1 as usize]);
        }
    });
}

/// Des centaines de formes : rien ne se touche, rien ne sort, chaque bouton répond là où il est dessiné.
#[test]
fn toutes_les_formes() {
    let shapes = (0..40).flat_map(|i| (0..40).map(move |j| (180.0 + i as f32 * 97.0, 230.0 + j as f32 * 61.0)));
    for (pw, ph) in shapes {
        for base in [1.0f32, 1.5] {
            let s = scale_for(pw, ph, base);
            let (w, h) = (pw / s, ph / s);
            assert!(w > W - 0.01 && h > LOW - 0.01, "{pw} x {ph} : {w} x {h}");
            // Le texte n'est jamais plus petit que nécessaire.
            assert!(s >= base.min(pw / W).min(ph / LOW) - 0.001 && s >= (pw / W).min(ph / H) - 0.001);
            for (science, convert) in [(false, false), (true, false), (false, true)] {
                let mut ui = Ui::new();
                ui.set_prefs(Prefs { science, ..Prefs::default() }, false);
                if convert {
                    ui.act(Act::Convert);
                }
                ui.set_view(w, h, false);
                let shown: Vec<&Key> = ui.keys.iter().filter(|k| !k.sci || science).collect();
                for (i, a) in shown.iter().enumerate() {
                    let [x, y, kw, kh] = a.r;
                    assert!(x >= 0.0 && x + kw <= w && y >= 0.0 && y + kh <= h - 12.0, "{pw} x {ph} : {:?} sort", a.act);
                    assert!(kw > 27.0 && kh > 26.0, "{pw} x {ph} : {:?} trop petit, {kw} x {kh}", a.act);
                    assert_eq!(ui.hit(x + kw / 2.0, y + kh / 2.0), Some(a.act));
                    assert!(a.style == Style::Icon || !overlap(grow(a.r, -0.5), ui.display()));
                    assert!(a.style == Style::Icon || !ui.wide() || !overlap(grow(a.r, -0.5), ui.panel_rect()));
                    for b in &shown[i + 1..] {
                        assert!(!overlap(grow(a.r, -0.5), grow(b.r, -0.5)), "{pw} x {ph} : {:?} et {:?} se touchent", a.act, b.act);
                    }
                }
                // L'affichage reste entre la barre et le clavier.
                assert!(194.0 + ui.drop() <= ui.panel_y() + 0.01);
                assert_eq!(ui.panel_open, ui.wide());
            }
        }
    }
    assert_eq!((scale_for(340.0, 580.0, 1.0), scale_for(425.0, 725.0, 1.25), scale_for(1920.0, 1040.0, 1.0)), (1.0, 1.25, 1040.0 / 580.0));
    // Plus basse : le texte garde sa taille.
    assert_eq!(scale_for(340.0, 500.0, 1.0), 1.0);
}

/// Dans une fenêtre large, l'historique reste ouvert à droite et le clavier marche toujours.
#[test]
fn fenetre_large() {
    let mut ui = Ui::new();
    ui.set_view(1000.0, H, false);
    settle(&mut ui);
    let k = |ui: &Ui, a: Act| ui.keys.iter().find(|k| k.act == a).map(|k| (k.r[0] + k.r[2] / 2.0, k.r[1] + k.r[3] / 2.0)).unwrap();
    let type_in = |ui: &mut Ui, keys: &str| {
        for c in keys.chars() {
            let (x, y) = k(ui, if c == '=' { Act::Equals } else { Act::Ch(c) });
            click(ui, x, y);
        }
    };
    type_in(&mut ui, "7×8=");
    assert_eq!((shown(&ui).as_str(), ui.history.len()), ("56", 1));
    // Un calcul de la liste se reprend d'un clic, sans fermer la liste.
    type_in(&mut ui, "1+");
    ui.act(Act::Clear);
    let (x, y) = (ui.left() + 100.0, ui.list_y() + 30.0);
    click(&mut ui, x, y);
    assert_eq!((shown(&ui).as_str(), ui.panel_open), ("56", true));
    // Les réglages prennent la place de l'historique, le clavier répond toujours, Échap ramène l'historique.
    for a in [Act::Settings, Act::Themes, Act::Help] {
        ui.act(a);
        settle(&mut ui);
        assert!(ui.opened() && ui.has_list());
        type_in(&mut ui, "9");
        ui.escape();
        settle(&mut ui);
        assert!(!ui.opened() && !ui.has_list() && ui.panel_open && ui.kind == Panel::History && ui.settings.is_none() && ui.sheet.is_none());
    }
    // Échap efface ensuite le calcul.
    ui.escape();
    assert!(ui.ed.expr.is_empty() && ui.panel_open);
    // Un réglage se clique à sa place.
    ui.act(Act::Settings);
    settle(&mut ui);
    let [x, y, w, h] = ui.placed(ui.settings_rows().0[2].unwrap().1);
    let x = x + ui.left();
    assert_eq!((click(&mut ui, x + w / 2.0, y + h / 2.0), ui.prefs().animations), (Effect::Save, false));
    // Rétrécie avec un réglage ouvert : il reste, par dessus le clavier. Sans réglage ouvert, le clavier revient.
    ui.set_view(W, H, false);
    assert!(ui.opened() && ui.kind == Panel::Settings);
    ui.escape();
    settle(&mut ui);
    assert!(!ui.panel_open);
    ui.set_view(900.0, H, false);
    ui.set_view(W, H, false);
    assert!(!ui.panel_open && !ui.is_drag_zone(320.0, 20.0));
    type_in(&mut ui, "5");
    // Les boutons de la fenêtre.
    for a in [Act::Minimize, Act::Maximize, Act::Close] {
        let (x, y) = k(&ui, a);
        assert_eq!(click(&mut ui, x, y), match a { Act::Minimize => Effect::Minimize, Act::Maximize => Effect::Maximize, _ => Effect::Close });
    }
    // En plein écran, Ctrl et plus ne fait rien, Ctrl et moins rend la fenêtre.
    ui.set_view(1032.0, H, true);
    assert_eq!((ui.act(Act::Larger), ui.act(Act::Smaller), ui.act(Act::NormalSize)), (Effect::None, Effect::Maximize, Effect::Maximize));
    ui.set_view(W, H, false);
    assert_eq!(ui.act(Act::NormalSize), Effect::Reshape);
}

/// Le convertisseur, les nouveautés et la correction à la souris suivent la fenêtre.
#[test]
fn formes_et_outils() {
    for (w, h) in [(W, LOW), (W, 1200.0), (640.0, H), (1300.0, H), (700.0, 900.0)] {
        let mut ui = Ui::new();
        ui.set_view(w, h, false);
        ui.act(Act::Convert);
        press(&mut ui, "10");
        draw(&mut ui);
        let (cw, dy) = (ui.cw(), ui.drop());
        assert_eq!(ui.hit(cw - 30.0, 60.0 + dy), Some(Act::Swap));
        assert_eq!(ui.hit(cw - 60.0, 166.0 + dy), Some(Act::Copy));
        assert_eq!(ui.hit(cw - 60.0, 108.0 + dy), Some(Act::Caret));
        // Choisir le poids, puis des grammes.
        click(&mut ui, 60.0, 60.0 + dy);
        settle(&mut ui);
        let [x, y, pw, ph] = ui.placed(Ui::pick_of(Act::Kind(2)));
        let x = x + ui.left();
        click(&mut ui, x + pw / 2.0, y + ph / 2.0);
        settle(&mut ui);
        assert!(ui.conv.kind == 2 && !ui.opened());
        ui.act(Act::Convert);
        // La souris place le curseur, C montre Annuler.
        press(&mut ui, "C12+34");
        draw(&mut ui);
        let (x, y) = (ui.text_x.get() + 2.0, 130.0 + ui.drop());
        click(&mut ui, x, y);
        press(&mut ui, "9");
        assert_eq!(shown(&ui), "912+34", "{w} x {h}");
        press(&mut ui, "C");
        draw(&mut ui);
        let [x, y, ..] = ui.undo_rect();
        let y = y + 10.0 + ui.drop();
        click(&mut ui, x + 10.0, y);
        assert_eq!(shown(&ui), "912+34", "{w} x {h}");
        // Les nouveautés restent dans la fenêtre, même si elle change de forme.
        ui.show_notes(&notes::read(notes::SOURCE));
        settle(&mut ui);
        ui.wheel(-9999.0);
        settle(&mut ui);
        for (w, h) in [(W, LOW), (1300.0, H), (w, h)] {
            ui.set_view(w, h, false);
            let find = |a: Act| (0..h as i32 / 4).flat_map(|y| (0..w as i32 / 4).map(move |x| (x as f32 * 4.0, y as f32 * 4.0))).any(|(x, y)| ui.hit(x, y) == Some(a));
            assert!(find(Act::Understood) && find(Act::Dismiss) && find(Act::Close));
        }
        ui.escape();
        settle(&mut ui);
        assert!(ui.modal.is_none());
    }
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
    let at = |ui: &mut Ui, i: usize| {
        let r = ui.settings_rows().0[i].unwrap().1;
        ui.scroll = (r[1] - 40.0).clamp(0.0, ui.max_scroll());
        ui.scroll_to = ui.scroll;
        let [x, y, w, h] = ui.placed(r);
        (x + w / 2.0, y + h / 2.0)
    };
    let (x, y) = at(&mut ui, 2);
    assert_eq!(click(&mut ui, x, y), Effect::Save);
    assert!(!ui.prefs().animations && !ui.motion());
    let (x, y) = at(&mut ui, 3);
    assert_eq!(click(&mut ui, x, y), Effect::Save);
    assert!(!ui.prefs().auto);
    let (x, y) = at(&mut ui, 8);
    assert_eq!((click(&mut ui, x, y), ui.prefs().calc_key), (Effect::CalcKey(true), true));
    assert_eq!((click(&mut ui, x, y), ui.prefs().calc_key), (Effect::CalcKey(false), false));
    // Remplacer celle de Windows : coupé au départ.
    assert!(!Prefs::default().replace && !ui.prefs().replace);
    let (x, y) = at(&mut ui, 13);
    assert_eq!((click(&mut ui, x, y), ui.prefs().replace), (Effect::Replace(true), true));
    assert_eq!((click(&mut ui, x, y), ui.prefs().replace), (Effect::Replace(false), false));
    let (x, y) = at(&mut ui, 4);
    assert_eq!(click(&mut ui, x, y), Effect::Check);
    assert_eq!(click(&mut ui, x, y), Effect::None, "une seule recherche à la fois");
    ui.set_news("9.9.9", &["1. Un point."], &fonts);
    ui.scroll = ui.max_scroll();
    ui.scroll_to = ui.scroll;
    let (x, y) = at(&mut ui, 5);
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
        assert_eq!(click(&mut ui, W - 80.0, 20.0), Effect::Minimize);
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

fn press(ui: &mut Ui, keys: &str) {
    for k in keys.chars() {
        ui.act(match k {
            '=' => Act::Equals,
            'C' => Act::Clear,
            '<' => Act::Back,
            'L' => Act::Left,
            'R' => Act::Right,
            'Z' => Act::Undo,
            'Y' => Act::Redo,
            'D' => Act::Delete,
            c => Act::Ch(c),
        });
    }
}
fn shown(ui: &Ui) -> String {
    ui.main.replace(['\u{2009}', '\u{202f}'], "")
}
fn draw(ui: &mut Ui) {
    settle(ui);
    let (w, h) = (ui.w as i32, ui.h as i32);
    ui.draw(&mut Canvas::new(&mut vec![0; (w * h) as usize], w, h, 1.0, &Fonts::load()));
}

/// Corriger au milieu, au clavier et à la souris.
#[test]
fn corriger() {
    for (k, r) in [("12+34LL5", "12+534"), ("12+34LL<×", "12×34"), ("12+34LLLLL9", "912+34"), ("12+34LD", "12+3"), ("12+3=L", "12+3"), ("12+3=L4=", "46")] {
        let mut ui = Ui::new();
        press(&mut ui, k);
        assert_eq!(shown(&ui), r, "{k}");
    }
    // Chaque clic met le curseur à la place la plus proche, même dans un calcul plus large que l'écran.
    for (science, convert) in [(false, false), (true, false), (false, true)] {
        for calc in ["12+34", "1234567+7654321×123456789−98765,4321+11111111", "1234567890,12"] {
            let mut ui = Ui::new();
            ui.set_prefs(Prefs { science, ..Prefs::default() }, false);
            if convert {
                ui.act(Act::Convert);
            }
            press(&mut ui, calc);
            draw(&mut ui);
            let (x0, x1, ..) = ui.zone();
            let y = if convert { 108.0 } else { 130.0 };
            let mut last = 0;
            for x in (x0 as i32..x1 as i32).step_by(7) {
                let mut ui2 = Ui::new();
                ui2.conv.open = convert;
                press(&mut ui2, calc);
                draw(&mut ui2);
                let hit = ui2.hit(x as f32, y);
                if (x as f32) < ui2.text_x.get() - 6.0 && !convert {
                    assert_eq!(hit, Some(Act::Copy));
                    continue;
                }
                assert_eq!(hit, Some(Act::Caret), "{calc} {x}");
                click(&mut ui2, x as f32, y);
                assert!(ui2.ed.cur >= last && ui2.caret_on(), "le curseur avance avec la souris");
                last = ui2.ed.cur;
                draw(&mut ui2);
                press(&mut ui2, "<<<LLRR5");
            }
            assert!(last + 1 >= calc.chars().count());
            // Le curseur reste visible d'un bout à l'autre.
            for a in [Act::Begin, Act::End] {
                ui.act(a);
                for _ in 0..calc.chars().count() {
                    let fonts = Fonts::load();
                    let (.., big, min) = ui.zone();
                    let size = (big * ((x1 - x0) / fonts.measure(&ui.main, big, Regular)).min(1.0)).max(min);
                    let (shift, caret) = ui.caret_shift(&fonts, size);
                    let x = x1 + shift - fonts.measure(&ui.main, size, Regular) + caret;
                    assert!(x >= x0 - 1.0 && x <= x1 + 1.0, "{calc} : curseur à {x}");
                    ui.act(if a == Act::Begin { Act::Right } else { Act::Left });
                }
            }
        }
    }
}

/// Sélectionner une partie du calcul, à la souris et au clavier, puis l'effacer ou la remplacer.
#[test]
fn selectionner() {
    // Place à l'écran d'un signe du calcul.
    let place = |ui: &Ui, i: usize| {
        let fonts = Fonts::load();
        let (x0, x1, big, min) = ui.zone();
        let size = (big * ((x1 - x0) / fonts.measure(&ui.main, big, Regular)).min(1.0)).max(min);
        let (t, at) = ui.ed.text_at(i);
        x1 - fonts.measure(&t, size, Regular) + fonts.measure(&t[..at], size, Regular)
    };
    let drag = |ui: &mut Ui, a: usize, b: usize, y: f32| {
        draw(ui);
        let (from, to) = (place(ui, a), place(ui, b));
        ui.pointer_down(from, y);
        for k in 1..=6 {
            ui.pointer_move(from + (to - from) * k as f32 / 6.0, y);
        }
        assert_eq!(ui.pointer_up(to, y), Effect::None);
    };
    for (w, convert) in [(W, false), (W, true), (1000.0, false)] {
        let y = if convert { 108.0 } else { 130.0 };
        let mut ui = Ui::new();
        ui.set_view(w, H, false);
        if convert {
            ui.act(Act::Convert);
        }
        press(&mut ui, "125+34×2");
        for (a, b) in [(3, 6), (6, 3)] {
            drag(&mut ui, a, b, y);
            assert_eq!((ui.ed.selection(), ui.clipboard_text()), (Some((3, 6)), Ok("+34".into())));
        }
        draw(&mut ui);
        press(&mut ui, "<");
        assert_eq!(shown(&ui), "125×2");
        press(&mut ui, "Z");
        assert_eq!((shown(&ui).as_str(), ui.ed.selection()), ("125+34×2", None));
        // Taper remplace la sélection, avec le clavier ou un clic sur une touche.
        drag(&mut ui, 4, 6, y);
        let seven = ui.keys.iter().find(|k| k.act == Act::Ch('7')).map(|k| (k.r[0] + 9.0, k.r[1] + 9.0)).unwrap();
        click(&mut ui, seven.0, seven.1);
        assert_eq!(shown(&ui), "125+7×2");
        // Un clic simple enlève la sélection et place le curseur.
        drag(&mut ui, 0, 3, y);
        draw(&mut ui);
        let x = place(&ui, 4);
        click(&mut ui, x, y);
        assert_eq!((ui.ed.selection(), ui.ed.cur), (None, 4));
        // Un double clic prend le nombre.
        ui.clicked = None;
        let x = place(&ui, 1);
        click(&mut ui, x, y);
        click(&mut ui, x, y);
        assert_eq!(ui.ed.selection(), Some((0, 3)));
        press(&mut ui, "9");
        assert_eq!(shown(&ui), "9+7×2");
    }
    // Au clavier : Maj et les flèches, Ctrl + A, couper.
    let mut ui = Ui::new();
    press(&mut ui, "12+345");
    for _ in 0..2 {
        ui.act(Act::Select(Step::Left));
    }
    assert_eq!(ui.clipboard_text(), Ok("45".into()));
    ui.act(Act::Select(Step::Right));
    assert_eq!(ui.clipboard_text(), Ok("5".into()));
    ui.act(Act::Select(Step::Begin));
    assert_eq!(ui.clipboard_text(), Ok("12+345".into()));
    ui.act(Act::Right);
    assert_eq!((ui.ed.selection(), ui.ed.cur), (None, 6));
    ui.act(Act::Select(Step::Left));
    ui.act(Act::Cut);
    assert_eq!((shown(&ui).as_str(), ui.clipboard_text()), ("12+34", Ok("46".into())));
    ui.act(Act::SelectAll);
    press(&mut ui, "D");
    assert!(ui.ed.expr.is_empty() && ui.can_undo_clear());
    for a in [Act::SelectAll, Act::Cut, Act::Select(Step::Left)] {
        assert_eq!((ui.act(a), ui.ed.selection()), (Effect::None, None), "rien à sélectionner");
    }
    // Le résultat se corrige aussi, et Ctrl + Z rend le calcul.
    press(&mut ui, "1200×3=");
    drag_result(&mut ui);
    assert_eq!(ui.clipboard_text(), Ok("36".into()));
    press(&mut ui, "5");
    assert_eq!(shown(&ui), "500");
    press(&mut ui, "ZZ");
    assert_eq!(shown(&ui), "3600");
    // Un clic sans bouger copie toujours le résultat.
    ui.clicked = None;
    draw(&mut ui);
    assert_eq!((click(&mut ui, W - 60.0, 130.0), ui.clipboard_text()), (Effect::Copy, Ok("3600".into())));
}
/// Passe la souris du bord gauche jusqu'au milieu du résultat 3 600.
fn drag_result(ui: &mut Ui) {
    draw(ui);
    let fonts = Fonts::load();
    let (.., x1, _, _) = ui.zone();
    let all = fonts.measure(&ui.main, BIG, Regular);
    let half = x1 - fonts.measure("00", BIG, Regular);
    assert_eq!(ui.hit(x1 - all - 10.0, 130.0), Some(Act::Copy));
    ui.pointer_down(x1 - all - 10.0, 130.0);
    ui.pointer_move(x1 - all + 20.0, 130.0);
    ui.pointer_move(half, 130.0);
    ui.pointer_up(half, 130.0);
}

/// Ctrl + Z rend chaque étape, dans l'ordre, et Ctrl + Y les refait.
#[test]
fn annuler() {
    let mut ui = Ui::new();
    press(&mut ui, "12+3=×2=C");
    assert_eq!(shown(&ui), "0");
    let mut seen = Vec::new();
    for _ in 0..12 {
        press(&mut ui, "Z");
        seen.push(shown(&ui));
    }
    assert_eq!(seen, ["30", "15×2", "15×", "15", "12+3", "12+", "12", "1", "0", "0", "0", "0"]);
    for _ in 0..12 {
        press(&mut ui, "Y");
    }
    assert_eq!(shown(&ui), "0");
    press(&mut ui, "Z");
    assert_eq!((shown(&ui).as_str(), ui.clipboard_text()), ("30", Ok("30".into())));
    // Une nouvelle frappe oublie ce qui avait été annulé.
    press(&mut ui, "ZZ7Y");
    assert_eq!(shown(&ui), "15×7");
    // Le bouton Annuler arrive après C, et part à la frappe suivante.
    let [ux, uy, ..] = ui.undo_rect();
    let at = (ux + 10.0, uy + 10.0);
    assert_ne!(ui.hit(at.0, at.1), Some(Act::Undo));
    press(&mut ui, "C");
    draw(&mut ui);
    click(&mut ui, at.0, at.1);
    assert_eq!(shown(&ui), "15×7");
    press(&mut ui, "C8");
    assert_ne!(ui.hit(at.0, at.1), Some(Act::Undo));
    // Coller s'annule d'un coup, et la mémoire reste bornée.
    press(&mut ui, "C");
    ui.paste("1+2+3+4");
    press(&mut ui, "Z");
    assert_eq!(shown(&ui), "0");
    for _ in 0..500 {
        press(&mut ui, "1<");
    }
    assert_eq!(ui.undo.len(), UNDO_MAX);
    // Le petit calcul au dessus du résultat se rouvre d'un clic.
    let mut ui = Ui::new();
    press(&mut ui, "7×8=");
    draw(&mut ui);
    click(&mut ui, 300.0, 84.0);
    assert_eq!((shown(&ui).as_str(), ui.ed.done), ("7×8", false));
}

#[test]
fn convertir() {
    let rates = crate::units::Rates::read("2026-12-28 USD=1.0677").unwrap();
    let mut ui = Ui::new();
    press(&mut ui, "10");
    assert_eq!(ui.act(Act::Convert), Effect::Save);
    draw(&mut ui);
    // Longueur, de kilomètre en mile, tant que rien n'est choisi.
    assert_eq!(ui.clipboard_text(), Ok("6,21371192".into()));
    let pick = |ui: &mut Ui, chip: (f32, f32), i: usize| {
        click(ui, chip.0, chip.1);
        settle(ui);
        let r = if ui.kind == Panel::Kinds { Ui::pick_of(Act::Kind(i)) } else { Ui::pick(i) };
        ui.scroll = (r[1] - 40.0).clamp(0.0, ui.max_scroll());
        ui.scroll_to = ui.scroll;
        let [x, y, w, h] = ui.placed(r);
        let e = click(ui, x + w / 2.0, y + h / 2.0);
        settle(ui);
        assert!(!ui.panel_open);
        e
    };
    let (kinds, from, to, swap, result) = ((60.0, 60.0), (60.0, 108.0), (60.0, 166.0), (308.0, 60.0), (250.0, 166.0));
    // Chaque type et chaque unité se choisit à la souris.
    for (k, kind) in crate::units::KINDS.iter().enumerate() {
        assert_eq!(pick(&mut ui, kinds, k), if k == crate::units::MONEY { Effect::Rates } else { Effect::Save }, "{}", kind.name);
        assert_eq!(ui.conv.kind, k);
        if crate::units::is_price(k) {
            continue;
        }
        for i in 0..kind.units.len() {
            pick(&mut ui, from, i);
            assert_eq!(ui.conv.unit[0], i);
            assert!(k == crate::units::HOURS || ui.conv.unit[0] != ui.conv.unit[1]);
            pick(&mut ui, to, i);
            assert_eq!(ui.conv.unit[1], i);
            assert!(k == crate::units::HOURS || ui.conv.unit[0] != ui.conv.unit[1]);
        }
        draw(&mut ui);
    }
    // L'argent attend ses taux, puis se copie d'un clic.
    pick(&mut ui, kinds, 0);
    pick(&mut ui, from, 0);
    pick(&mut ui, to, 1);
    assert_eq!(click(&mut ui, result.0, result.1), Effect::None);
    ui.set_rates(rates);
    assert_eq!((click(&mut ui, result.0, result.1), ui.clipboard_text()), (Effect::Copy, Ok("10,68".into())));
    click(&mut ui, swap.0, swap.1);
    assert_eq!(ui.clipboard_text(), Ok("9,37".into()));
    press(&mut ui, "C2×50");
    assert_eq!(ui.clipboard_text(), Ok("93,66".into()));
    press(&mut ui, "=");
    assert_eq!((ui.clipboard_text(), ui.history.len()), (Ok("93,66".into()), 1));
    // Le choix est gardé, et un réglage abîmé est ignoré.
    let kept = ui.prefs();
    let mut again = Ui::new();
    again.set_prefs(kept, false);
    assert_eq!((again.conv.kind, again.conv.unit), (0, [1, 0]));
    for bad in [u32::MAX, 0x0C_00_00, 0x0A_02_00, 0x0B_00_12, 0x09_04_00, 0x03_03_00, 0x03_00_09] {
        again.set_prefs(Prefs { convert: bad, ..Prefs::default() }, false);
        assert_eq!((again.conv.kind, again.conv.unit), (0, [1, 0]), "{bad:x}");
    }
    // Échap efface, puis revient à la calculatrice.
    ui.escape();
    assert!(ui.conv.open);
    ui.escape();
    assert!(!ui.conv.open);
}

/// TVA et remises : chaque taux à la souris, les deux sens, le montant, et le choix gardé.
#[test]
fn tva_et_remises() {
    use crate::units::{KINDS, SALE, VAT};
    let fonts = Fonts::load();
    let mut ui = Ui::new();
    ui.act(Act::Convert);
    ui.act(Act::Kinds);
    settle(&mut ui);
    let [x, y, w, h] = ui.placed(Ui::pick_of(Act::Kind(VAT)));
    assert_eq!(click(&mut ui, x + w / 2.0, y + h / 2.0), Effect::Save);
    settle(&mut ui);
    press(&mut ui, "100");
    draw(&mut ui);
    let hint = |ui: &Ui| ui.conv.hint(ui.ed.eval().ok()).replace(['\u{202f}', '\u{2009}'], " ");
    assert_eq!((ui.clipboard_text(), hint(&ui).as_str()), (Ok("120".into()), "TVA : 20"));
    assert_eq!((ui.conv.label(0).0, ui.conv.label(1)), ("HT", ("TTC", "TVA 20 %".into())));
    // Un clic sur HT part du prix TTC, sans changer ce qui est tapé. Les flèches font pareil.
    assert_eq!(click(&mut ui, 60.0, 108.0), Effect::Save);
    assert!(!ui.opened());
    assert_eq!((ui.clipboard_text(), hint(&ui).as_str(), ui.conv.label(0).0, ui.conv.label(1).0), (Ok("83,33".into()), "TVA : 16,67", "TTC", "HT"));
    click(&mut ui, 308.0, 60.0);
    assert_eq!(ui.clipboard_text(), Ok("120".into()));
    // Chaque taux se choisit à la souris et tient dans sa carte.
    for kind in [VAT, SALE] {
        ui.act(Act::Kind(kind));
        for (i, u) in KINDS[kind].units.iter().enumerate() {
            click(&mut ui, 60.0, 166.0);
            settle(&mut ui);
            assert!(ui.opened());
            let r = Ui::pick(i);
            ui.scroll = (r[1] - 40.0).clamp(0.0, ui.max_scroll());
            ui.scroll_to = ui.scroll;
            let [x, y, w, h] = ui.placed(r);
            assert!(fonts.measure(u.name, 11.5, Regular) < w - 20.0, "{}", u.name);
            assert_eq!(click(&mut ui, x + w / 2.0, y + h / 2.0), Effect::Save);
            settle(&mut ui);
            assert_eq!((ui.conv.unit, ui.opened()), ([0, i], false));
            draw(&mut ui);
        }
    }
    // Remise de 20 % sur un calcul entier.
    press(&mut ui, "C2×40");
    ui.act(Act::Side(1));
    ui.act(Act::Unit(3));
    assert_eq!((ui.clipboard_text(), hint(&ui).as_str(), ui.conv.label(1)), (Ok("64".into()), "Remise : 16", ("Après", "remise 20 %".into())));
    ui.act(Act::Swap);
    assert_eq!((ui.clipboard_text(), ui.conv.label(0).0, ui.conv.label(1).0), (Ok("100".into()), "Après", "Avant"));
    // Un prix montre ses centimes.
    press(&mut ui, "C");
    assert_eq!(hint(&ui), "Tape le prix");
    ui.act(Act::Swap);
    press(&mut ui, "49,875");
    assert_eq!((ui.conv.show(ui.converted().unwrap().unwrap()).as_str(), ui.clipboard_text()), ("39,90", Ok("39,9".into())));
    // Le sens et le taux reviennent à la prochaine ouverture.
    ui.act(Act::Swap);
    let mut again = Ui::new();
    again.set_prefs(ui.prefs(), false);
    assert_eq!((again.conv.kind, again.conv.unit), (SALE, [1, 3]));
    // Sortir rend la calculatrice, le calcul reste.
    ui.act(Act::Convert);
    assert_eq!(shown(&ui), "49,875");
}

/// Les fonctions scientifiques : cachées, elles ne répondent pas. Montrées, chaque touche répond à sa place.
#[test]
fn scientifique() {
    let mut ui = Ui::new();
    settle(&mut ui);
    let all: Vec<Act> = ui.keys.iter().filter(|k| k.sci).map(|k| k.act).collect();
    let found = |ui: &Ui| all.iter().filter(|a| (200..570).any(|y| (0..34).any(|x| ui.hit(x as f32 * 10.0, y as f32) == Some(**a)))).count();
    assert_eq!((all.len(), found(&ui)), (12, 0));
    assert_eq!(click(&mut ui, 40.0, 225.0), Effect::Save);
    settle(&mut ui);
    assert_eq!(found(&ui), 12);
    for (i, a) in ui.keys.iter().enumerate() {
        assert!(a.r[0] >= 0.0 && a.r[0] + a.r[2] <= W && a.r[1] + a.r[3] <= H - 12.0);
        for b in &ui.keys[i + 1..] {
            assert!(!overlap(grow(a.r, -0.5), grow(b.r, -0.5)), "{:?} et {:?} se touchent", a.act, b.act);
        }
    }
    let k = |ui: &Ui, a: Act| ui.keys.iter().find(|k| k.act == a).map(|k| (k.r[0] + k.r[2] / 2.0, k.r[1] + k.r[3] / 2.0)).unwrap();
    for (keys, r) in [("s30", "0,5"), ("g1000", "3"), ("5!", "120"), ("t45", "1"), ("i1", "90"), ("ne", "1")] {
        for c in "C".chars().chain(keys.chars()) {
            let (x, y) = k(&ui, if c == 'C' { Act::Clear } else { Act::Ch(c) });
            click(&mut ui, x, y);
        }
        assert_eq!(ui.clipboard_text(), Ok(r.into()), "{keys}");
    }
    let (x, y) = k(&ui, Act::Angle);
    assert_eq!((click(&mut ui, x, y), ui.prefs().rad), (Effect::Save, true));
    press(&mut ui, "Ccπ");
    assert_eq!(ui.clipboard_text(), Ok("−1".into()));
    press(&mut ui, "C4");
    let (x, y) = k(&ui, Act::Inverse);
    click(&mut ui, x, y);
    assert_eq!(ui.clipboard_text(), Ok("0,25".into()));
    let kept = ui.prefs();
    let mut again = Ui::new();
    again.set_prefs(kept, false);
    assert!(again.ed.rad && found(&again) == 12);
}

/// L'aide s'ouvre depuis les paramètres et y revient, ou s'ouvre seule avec F1.
#[test]
fn aide() {
    let mut ui = Ui::new();
    ui.act(Act::Settings);
    settle(&mut ui);
    let [x, y, w, h] = ui.placed(ui.settings_rows().0[7].unwrap().1);
    click(&mut ui, x + w / 2.0, y + h / 2.0);
    settle(&mut ui);
    assert!(ui.kind == Panel::Help && ui.sheet.is_some() && ui.max_scroll() > 300.0);
    ui.escape();
    assert!(ui.kind == Panel::Settings && ui.panel_open);
    ui.escape();
    ui.act(Act::Help);
    settle(&mut ui);
    ui.escape();
    settle(&mut ui);
    assert!(!ui.panel_open && ui.sheet.is_none());
}

/// Calcul d'heures : la touche virgule écrit « h », partout la même durée.
#[test]
fn heures() {
    let mut ui = Ui::new();
    ui.act(Act::Convert);
    ui.act(Act::Kinds);
    settle(&mut ui);
    let [x, y, w, h] = ui.placed(Ui::pick_of(Act::Kind(9)));
    assert!(y + h < H - 8.0, "la carte Heures se voit sans défiler");
    assert_eq!(click(&mut ui, x + w / 2.0, y + h / 2.0), Effect::Save);
    settle(&mut ui);
    assert!(ui.ed.hours);
    let comma = ui.keys.iter().find(|k| k.act == Act::Ch(',')).map(|k| (k.r[0] + 20.0, k.r[1] + 20.0)).unwrap();
    press(&mut ui, "2");
    click(&mut ui, comma.0, comma.1);
    press(&mut ui, "45+1");
    assert_eq!(ui.letter('h'), Some(Act::Ch(',')));
    assert_eq!(ui.letter(':'), Some(Act::Ch(',')));
    press(&mut ui, ",30");
    assert_eq!((shown(&ui).as_str(), ui.clipboard_text()), ("2h45+1h30", Ok("4h15".into())));
    assert_eq!(ui.act(Act::Equals), Effect::Record);
    assert_eq!(shown(&ui), "4h15");
    // Heures à virgule, minutes, secondes.
    for (i, r) in [(1, "4,25"), (2, "255"), (3, "15300"), (0, "4h15")] {
        ui.act(Act::Side(1));
        ui.act(Act::Unit(i));
        assert_eq!(ui.clipboard_text(), Ok(r.into()));
        draw(&mut ui);
    }
    // Hors du convertisseur, la durée vaut 4,25 et H rouvre l'historique.
    ui.act(Act::Convert);
    assert_eq!((shown(&ui).as_str(), ui.letter('h'), ui.letter(':')), ("4,25", Some(Act::History), None));
    ui.act(Act::Convert);
    assert_eq!(shown(&ui), "4h15");
    // Des minutes vers des heures : la virgule redevient une virgule.
    ui.act(Act::Side(1));
    ui.act(Act::Unit(2));
    ui.act(Act::Swap);
    press(&mut ui, "C90,5");
    assert_eq!((shown(&ui).as_str(), ui.clipboard_text()), ("90,5", Ok("1h30m30".into())));
    assert_eq!(ui.last_record().map(|l| l.contains("2h45")), Some(true));
}

/// L'historique passe par le fichier et revient identique. Un fichier abîmé ne casse rien.
#[test]
fn historique_fichier() {
    let mut ui = Ui::new();
    press(&mut ui, "1÷3=C0,1+0,2=");
    let mut file = String::new();
    file += &ui.export_history();
    let mut again = Ui::new();
    again.import_history(&file);
    assert!(again.history.len() == 2 && again.history == ui.history);
    assert_eq!(ui.last_record().as_deref(), file.lines().next().map(|l| format!("{l}\n")).as_deref());
    again.import_history("n'importe quoi\nd12\nfzz\tx\nd1,5\ty\n\t\t\n\u{0}\u{1}\t2");
    assert_eq!(again.history.len(), 2);
    assert_eq!((ui.act(Act::ForgetAll), ui.last_record()), (Effect::Forget, None));
    assert_eq!((ui.act(Act::Keep), ui.prefs().keep), (Effect::Save, false));
}

/// Taille de la fenêtre : boutons des paramètres, bornes, et valeur abîmée.
#[test]
fn taille() {
    let mut ui = Ui::new();
    ui.act(Act::Settings);
    settle(&mut ui);
    let at = |ui: &Ui, a: Act| {
        let [x, y, w, h] = ui.placed(ui.settings_rows().0.iter().flatten().find(|r| r.0 == a).unwrap().1);
        (x + w / 2.0, y + h / 2.0)
    };
    for (a, want) in [(Act::Larger, 110), (Act::Larger, 120), (Act::Smaller, 110), (Act::NormalSize, 100), (Act::Smaller, 90)] {
        let (x, y) = at(&ui, a);
        assert_eq!((click(&mut ui, x, y), ui.prefs().size), (if a == Act::NormalSize { Effect::Reshape } else { Effect::Resize }, want));
    }
    ui.set_size(137);
    ui.act(Act::Smaller);
    assert_eq!(ui.prefs().size, 130);
    ui.set_size(137);
    ui.act(Act::Larger);
    assert_eq!(ui.prefs().size, 140);
    for _ in 0..40 {
        ui.act(Act::Larger);
    }
    assert_eq!(ui.prefs().size, SIZES.1);
    for _ in 0..40 {
        ui.act(Act::Smaller);
    }
    assert_eq!(ui.prefs().size, SIZES.0);
    for bad in [0, 5, u32::MAX] {
        ui.set_prefs(Prefs { size: bad, ..Prefs::default() }, false);
        assert!((SIZES.0..=SIZES.1).contains(&ui.prefs().size));
    }
}
