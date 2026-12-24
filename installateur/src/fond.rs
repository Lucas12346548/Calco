//! Fond bleu pétrole : des dégradés calculés, séparés par des courbes. Aucune image.
//! Les coordonnées sont celles de la maquette, en 1536 x 1024, soit le double de la fenêtre.

/// Taille de la fenêtre en unités logiques. Le cadre laisse une petite marge pour l'ombre.
pub const W: f32 = 768.0;
pub const H: f32 = 512.0;
const FRAME: [f32; 4] = [4.75, 6.5, 758.75, 497.0];
const RADIUS: f32 = 15.0;
const LINE: [f32; 3] = [35.0, 131.0, 135.0];
pub const TITLE_H: f32 = 43.5;
pub const FOOT_Y: f32 = 433.0;

type Curve = &'static [(f32, f32)];
/// Vague du bas : bord haut, puis bord bas.
const WAVE_TOP: Curve = &[
    (-60., 725.), (13., 702.), (60., 690.), (120., 687.), (180., 688.), (250., 697.), (330., 715.), (420., 738.), (500., 755.), (590., 767.),
    (690., 772.), (780., 769.), (900., 757.), (1000., 730.), (1100., 702.), (1200., 670.), (1460., 615.), (1527., 590.), (1600., 560.),
];
const WAVE_LOW: Curve = &[
    (700., 905.), (780., 888.), (860., 866.), (900., 855.), (1000., 828.), (1100., 803.), (1200., 778.), (1300., 748.), (1400., 716.), (1527., 670.), (1600., 640.),
];
/// Creux en bas à gauche.
const HOLLOW: Curve = &[(-40., 776.), (13., 774.), (60., 774.), (110., 781.), (160., 795.), (200., 812.), (260., 840.), (330., 880.)];
/// Ruban à droite.
const BAND_TOP: Curve = &[
    (1130., 720.), (1190., 660.), (1255., 603.), (1290., 571.), (1320., 547.), (1360., 520.), (1420., 480.), (1480., 441.), (1527., 415.), (1600., 375.),
];
const BAND_LOW: Curve = &[(1130., 700.), (1250., 625.), (1330., 582.), (1400., 545.), (1430., 531.), (1480., 509.), (1527., 490.), (1600., 460.)];
/// Grande courbe du haut : ici x dépend de y.
const SWEEP: Curve = &[
    (-40., 850.), (18., 785.), (87., 705.), (140., 650.), (195., 600.), (240., 555.), (300., 510.), (355., 465.), (390., 440.), (450., 430.), (520., 470.),
    (600., 520.), (720., 560.), (1100., 600.),
];

/// Intensité de chaque zone : 1, u, v, u², uv, v², u³, u²v, uv², v³, avec u et v entre -1 et 1.
const LEFT: [f32; 10] = [45.754, -21.371, -11.111, 10.756, 9.159, 0.273, 8.421, -8.011, 64.942, 3.111];
/// Halo derrière le logo : deux taches douces.
const HALO: [(f32, f32, f32); 2] = [(26.996, 150.0, 110.0), (20.245, 300.0, 260.0)];
const RIGHT: [f32; 10] = [47.535, -16.432, -16.335, 22.955, 26.606, 20.194, -6.044, 3.431, 0.146, 5.181];
const BAND: [f32; 10] = [40.546, 20.391, 4.124, 4.451, 4.093, -0.261, 0., 0., 0., 0.];
const WAVE: [f32; 10] = [80.13, 6.603, 2.198, 12.616, -1.941, -14.319, -11.2, -55.936, 13.431, -17.442];
const DEEP: [f32; 10] = [49.307, 9.236, 3.463, -3.759, -9.214, -11.515, 0., 0., 0., 0.];
const HOLE: [f32; 10] = [30.341, -14.935, 7.493, 3.304, 1.325, -1.59, 0., 0., 0., 0.];

/// Courbe lisse qui passe par les points.
fn at(p: Curve, x: f32) -> f32 {
    let n = p.len();
    if x <= p[0].0 {
        return p[0].1;
    }
    if x >= p[n - 1].0 {
        return p[n - 1].1;
    }
    let i = p.iter().rposition(|q| q.0 <= x).unwrap_or(0).min(n - 2);
    let slope = |i: usize| {
        let (a, b) = (p[i.saturating_sub(1)], p[(i + 1).min(n - 1)]);
        (b.1 - a.1) / (b.0 - a.0)
    };
    let (a, b) = (p[i], p[i + 1]);
    let h = b.0 - a.0;
    let t = (x - a.0) / h;
    let (t2, t3) = (t * t, t * t * t);
    (2. * t3 - 3. * t2 + 1.) * a.1 + (t3 - 2. * t2 + t) * h * slope(i) + (3. * t2 - 2. * t3) * b.1 + (t3 - t2) * h * slope(i + 1)
}
/// Passage par droites entre des points.
fn ramp(p: &[(f32, f32)], x: f32) -> f32 {
    let Some(i) = p.iter().rposition(|q| q.0 <= x) else { return p[0].1 };
    match p.get(i + 1) {
        Some(b) => p[i].1 + (b.1 - p[i].1) * (x - p[i].0) / (b.0 - p[i].0),
        None => p[i].1,
    }
}
fn soft(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// Bord entre deux zones : 0 avant, 1 après, sur `w` de large.
fn edge(d: f32, w: f32) -> f32 {
    soft(d / w + 0.5)
}
/// Réduit la formule à x pour une ligne donnée.
fn row(c: &[f32; 10], v: f32) -> [f32; 4] {
    [
        c[0] + c[2] * v + c[5] * v * v + c[9] * v * v * v,
        c[1] + c[4] * v + c[8] * v * v,
        c[3] + c[7] * v,
        c[6],
    ]
}
fn value(r: &[f32; 4], u: f32) -> f32 {
    r[0] + u * (r[1] + u * (r[2] + u * r[3]))
}

struct Column {
    wave: f32,
    low: f32,
    hollow: f32,
    hollow_w: f32,
    hollow_a: f32,
    band: (f32, f32),
    band_w: f32,
    band_a: f32,
    halo: [f32; 2],
}

/// Remplit l'image, coins arrondis et ombre compris. `s` : pixels par unité logique.
pub fn paint(buf: &mut [u32], w: usize, h: usize, s: f32) {
    let k = 2.0 / s;
    let sharp = 1.4_f32.max(k * 1.2);
    let far = 9000.0;
    let columns: Vec<Column> = (0..w)
        .map(|x| {
            let x = (x as f32 + 0.5) * k;
            Column {
                wave: at(WAVE_TOP, x),
                low: if x > 700. { at(WAVE_LOW, x) } else { far },
                hollow: if x < 330. { at(HOLLOW, x) } else { far },
                hollow_w: ramp(&[(0., sharp), (120., sharp), (200., 20.), (330., 90.)], x),
                hollow_a: ramp(&[(200., 1.), (330., 0.)], x),
                band: if x > 1130. { (at(BAND_TOP, x), at(BAND_LOW, x)) } else { (far, far) },
                band_w: ramp(&[(1130., 90.), (1260., 40.), (1400., sharp)], x),
                band_a: ramp(&[(1180., 0.), (1330., 1.)], x),
                halo: HALO.map(|(a, sx, _)| a * (-((x - 278.) / sx).powi(2)).exp()),
            }
        })
        .collect();
    let [fx, fy, fw, fh] = FRAME;
    for (j, line) in buf.chunks_exact_mut(w).take(h).enumerate() {
        let y = (j as f32 + 0.5) * k;
        let v = y / 512. - 1.;
        let [left, right, band, wave, deep, hole] = [&LEFT, &RIGHT, &BAND, &WAVE, &DEEP, &HOLE].map(|c| row(c, v));
        let halo = HALO.map(|(_, _, sy)| (-((y - 190.) / sy).powi(2)).exp());
        let (sweep, sweep_w) = (at(SWEEP, y), ramp(&[(0., sharp), (330., sharp), (420., 30.), (520., 120.), (720., 200.)], y));
        let ly = y / 2.;
        for (i, (p, c)) in line.iter_mut().zip(&columns).enumerate() {
            let x = (i as f32 + 0.5) * k;
            let (u, lx) = (x / 768. - 1., x / 2.);
            // Du dessous vers le dessus.
            let b = edge(x - sweep, sweep_w);
            let mut g = 0.;
            if b < 1. {
                g += (1. - b) * (value(&left, u) + c.halo[0] * halo[0] + c.halo[1] * halo[1]);
            }
            if b > 0. {
                g += b * value(&right, u);
            }
            let r = c.band_a * edge(y - c.band.0, c.band_w) * (1. - edge(y - c.band.1, c.band_w));
            g += r * (value(&band, u) - g);
            let r = edge(y - c.wave, sharp);
            if r > 0. {
                g += r * (value(&wave, u) - g);
                g += edge(y - c.low, sharp) * (value(&deep, u) - g);
                g += c.hollow_a * edge(y - c.hollow, c.hollow_w) * (value(&hole, u) - g);
            }
            let mut g = g.clamp(30., 118.);
            if ly < TITLE_H {
                g = g * 0.62 + 9.;
            } else if ly >= FOOT_Y {
                let t = (ly - FOOT_Y) / (H - FOOT_Y);
                g = 41. - 3. * t - 5. * t * soft(u + 0.5);
            }
            let mut rgb = [(-0.000417 * g + 0.1137) * g - 4.14, g, (-0.001172 * g + 1.1122) * g + 3.476];
            let mut mark = |a: f32| {
                for (c, l) in rgb.iter_mut().zip(LINE) {
                    *c += (l - *c) * a;
                }
            };
            // Trait du pied, séparation du milieu, liseré du cadre.
            let thin = |d: f32| ((0.5 - d.abs()) * s + 0.5).clamp(0., 1.);
            mark(thin(ly - FOOT_Y) * 0.95);
            if (75.0..367.0).contains(&ly) {
                mark(thin(lx - 277.) * 0.72 * soft((ly - 75.) / 45.) * soft((367. - ly) / 60.));
            }
            let (dx, dy) = ((lx - fx - fw / 2.).abs() - fw / 2. + RADIUS, (ly - fy - fh / 2.).abs() - fh / 2. + RADIUS);
            let d = if dx > 0. && dy > 0. { (dx * dx + dy * dy).sqrt() } else { dx.max(dy) } - RADIUS;
            mark(((d + 1.) * s + 0.5).clamp(0., 1.));
            let cover = (0.5 - d * s).clamp(0., 1.);
            // Ombre autour du cadre, puis tramage contre les bandes.
            let shade = 0.34 * soft(1. - d.max(0.) / 5.);
            const BAYER: [f32; 16] = [0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.];
            let dither = (BAYER[(j & 3) * 4 + (i & 3)] + 0.5) / 16.;
            let alpha = cover + (1. - cover) * shade;
            let ch = |c: f32| (c.clamp(0., 254.) * cover + if cover > 0. { dither } else { 0. }) as u32;
            *p = ((alpha * 255. + 0.5) as u32) << 24 | ch(rgb[0]) << 16 | ch(rgb[1]) << 8 | ch(rgb[2]);
        }
    }
}
