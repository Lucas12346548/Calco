//! Unités et monnaies du convertisseur. Les facteurs sont exacts, les taux viennent de la Banque centrale européenne.
use crate::engine::{Val, add, div, mul};
use rust_decimal::prelude::*;

pub struct Unit {
    /// Écriture courte, sur les boutons.
    pub sign: &'static str,
    pub name: &'static str,
    /// Valeur dans l'unité de base. Pour une monnaie, son code.
    size: &'static str,
}
pub struct Kind {
    pub name: &'static str,
    /// Quelques exemples, sous le nom.
    pub hint: &'static str,
    pub units: &'static [Unit],
    /// Unités proposées au départ.
    pub start: (usize, usize),
}

const fn u(sign: &'static str, name: &'static str, size: &'static str) -> Unit {
    Unit { sign, name, size }
}

/// Place de l'argent et de la température dans la liste.
pub const MONEY: usize = 0;
const HEAT: usize = 3;
/// Calcul d'heures. La première unité s'écrit « 4h15 », la valeur reste en heures.
pub const HOURS: usize = 9;
/// Prix hors taxe et taxe comprise, puis prix avant et après une remise. Ici, l'unité de gauche donne le sens
/// (0 : on ajoute la TVA, ou on enlève la remise), et celle de droite le pourcentage.
pub const VAT: usize = 10;
pub const SALE: usize = 11;
/// Ordre des cartes à l'écran : ce qui sert le plus en premier. Les numéros, gardés dans les réglages, ne bougent jamais.
pub const ORDER: [usize; 12] = [MONEY, VAT, SALE, HOURS, 1, 2, 3, 4, 5, 6, 7, 8];

/// Ce type calcule un prix avec un pourcentage.
pub fn is_price(kind: usize) -> bool {
    matches!(kind, VAT | SALE)
}

pub static KINDS: [Kind; 12] = [
    Kind { name: "Argent", hint: "euro, dollar, livre", start: (0, 1), units: &[
        u("€", "euro", "EUR"), u("$", "dollar américain", "USD"), u("£", "livre sterling", "GBP"), u("CHF", "franc suisse", "CHF"),
        u("C$", "dollar canadien", "CAD"), u("¥", "yen", "JPY"), u("A$", "dollar australien", "AUD"), u("CNY", "yuan", "CNY"),
        u("PLN", "zloty", "PLN"), u("TRY", "livre turque", "TRY"), u("SEK", "couronne suédoise", "SEK"), u("BRL", "réal brésilien", "BRL"),
    ] },
    Kind { name: "Longueur", hint: "mètre, pouce, mile", start: (3, 7), units: &[
        u("mm", "millimètre", "0.001"), u("cm", "centimètre", "0.01"), u("m", "mètre", "1"), u("km", "kilomètre", "1000"),
        u("po", "pouce", "0.0254"), u("pi", "pied", "0.3048"), u("yd", "yard", "0.9144"), u("mi", "mile", "1609.344"), u("M", "mille marin", "1852"),
    ] },
    Kind { name: "Poids", hint: "gramme, kilo, livre", start: (2, 5), units: &[
        u("mg", "milligramme", "0.000001"), u("g", "gramme", "0.001"), u("kg", "kilogramme", "1"), u("t", "tonne", "1000"),
        u("oz", "once", "0.028349523125"), u("lb", "livre", "0.45359237"),
    ] },
    Kind { name: "Température", hint: "Celsius, Fahrenheit", start: (0, 1), units: &[
        u("°C", "Celsius", ""), u("°F", "Fahrenheit", ""), u("K", "kelvin", ""),
    ] },
    Kind { name: "Données", hint: "Mo, Go, To", start: (3, 2), units: &[
        u("o", "octet", "1"), u("Ko", "kilooctet", "1000"), u("Mo", "mégaoctet", "1000000"), u("Go", "gigaoctet", "1000000000"),
        u("To", "téraoctet", "1000000000000"), u("Mio", "Mo de Windows", "1048576"), u("Gio", "Go de Windows", "1073741824"),
        u("Tio", "To de Windows", "1099511627776"), u("Mbit", "mégabit", "125000"), u("Gbit", "gigabit", "125000000"),
    ] },
    Kind { name: "Temps", hint: "minute, heure, jour", start: (2, 1), units: &[
        u("s", "seconde", "1"), u("min", "minute", "60"), u("h", "heure", "3600"), u("j", "jour", "86400"),
        u("sem", "semaine", "604800"), u("an", "an de 365 jours", "31536000"),
    ] },
    Kind { name: "Vitesse", hint: "km/h, mph, nœud", start: (0, 1), units: &[
        u("km/h", "kilomètre/heure", "1"), u("mph", "mile/heure", "1.609344"), u("m/s", "mètre/seconde", "3.6"), u("nd", "nœud", "1.852"),
    ] },
    Kind { name: "Surface", hint: "m², hectare, pied²", start: (2, 3), units: &[
        u("cm²", "centimètre carré", "0.0001"), u("pi²", "pied carré", "0.09290304"), u("m²", "mètre carré", "1"), u("ha", "hectare", "10000"),
        u("ac", "acre", "4046.8564224"), u("km²", "kilomètre carré", "1000000"),
    ] },
    Kind { name: "Volume", hint: "litre, m³, gallon", start: (2, 0), units: &[
        u("ml", "millilitre", "0.001"), u("cl", "centilitre", "0.01"), u("l", "litre", "1"), u("m³", "mètre cube", "1000"),
        u("càc", "cuillère à café", "0.005"), u("càs", "cuillère à soupe", "0.015"), u("gal", "gallon américain", "3.785411784"),
    ] },
    Kind { name: "Heures", hint: "2h45 + 1h30", start: (0, 0), units: &[
        u("h min", "heures et minutes", "3600"), u("h", "heures à virgule", "3600"), u("min", "minutes", "60"), u("s", "secondes", "1"),
    ] },
    Kind { name: "TVA", hint: "HT, TTC", start: (0, 0), units: &[
        u("20 %", "France, normal", "20"), u("10 %", "France, réduit", "10"), u("5,5 %", "France, réduit", "5.5"), u("2,1 %", "France, particulier", "2.1"), u("13 %", "Corse, carburants", "13"), u("8,5 %", "Antilles, Réunion", "8.5"), 
        u("21 %", "Belgique, normal", "21"), u("12 %", "Belgique, réduit", "12"), u("6 %", "Belgique, réduit", "6"), u("17 %", "Luxembourg, normal", "17"), u("14 %", "Luxembourg, réduit", "14"), u("8 %", "Luxembourg, réduit", "8"), u("3 %", "Luxembourg, réduit", "3"), u("8,1 %", "Suisse, normal", "8.1"), u("3,8 %", "Suisse, hôtels", "3.8"), u("2,6 %", "Suisse, réduit", "2.6"),
    ] },
    Kind { name: "Remise", hint: "soldes, promotions", start: (0, 3), units: &[
        u("−5 %", "remise de 5 %", "5"), u("−10 %", "remise de 10 %", "10"), u("−15 %", "remise de 15 %", "15"), u("−20 %", "remise de 20 %", "20"), u("−25 %", "remise de 25 %", "25"), u("−30 %", "remise de 30 %", "30"), u("−33 %", "remise de 33 %", "33"), u("−35 %", "remise de 35 %", "35"), u("−40 %", "remise de 40 %", "40"), 
        u("−45 %", "remise de 45 %", "45"), u("−50 %", "remise de 50 %", "50"), u("−55 %", "remise de 55 %", "55"), u("−60 %", "remise de 60 %", "60"), u("−65 %", "remise de 65 %", "65"), u("−70 %", "remise de 70 %", "70"), u("−75 %", "remise de 75 %", "75"), u("−80 %", "remise de 80 %", "80"), u("−90 %", "remise de 90 %", "90"),
    ] },
];

/// Valeur d'un euro dans chaque monnaie, et le jour de ces taux.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Rates {
    /// « 28/12/2026 ».
    pub day: String,
    list: Vec<(String, Decimal)>,
}

impl Rates {
    /// Lit « 2026-12-28 USD=1.0677 GBP=0.8354 ». Refuse un texte abîmé.
    pub fn read(text: &str) -> Option<Self> {
        let mut words = text.split_whitespace();
        let d = words.next()?;
        let ok = d.len() == 10 && d.bytes().enumerate().all(|(i, b)| if matches!(i, 4 | 7) { b == b'-' } else { b.is_ascii_digit() });
        if !ok {
            return None;
        }
        let mut list = Vec::new();
        for w in words.take(60) {
            let (code, rate) = w.split_once('=')?;
            let rate = Decimal::from_str(rate).ok().filter(|r| *r > Decimal::ZERO)?;
            if code.len() != 3 || !code.bytes().all(|b| b.is_ascii_uppercase()) {
                return None;
            }
            // Seulement les monnaies de Calco.
            if KINDS[MONEY].units.iter().any(|u| u.size == code) {
                list.push((code.to_string(), rate));
            }
        }
        (!list.is_empty()).then(|| Self { day: format!("{}/{}/{}", &d[8..], &d[5..7], &d[..4]), list })
    }

    /// Lit la page de la Banque centrale européenne et la résume sur une ligne.
    pub fn from_bank(xml: &str) -> Option<String> {
        let value = |t: &str, name: &str| {
            let t = &t[t.find(name)? + name.len()..];
            let quote = t.chars().next().filter(|c| matches!(c, '\'' | '"'))?;
            t[1..].split(quote).next().map(str::to_string)
        };
        let mut line = value(xml, "time=")?;
        for part in xml.split("<Cube ").filter(|p| p.starts_with("currency=")) {
            line += &format!(" {}={}", value(part, "currency=")?, value(part, "rate=")?);
        }
        Self::read(&line).map(|_| line)
    }

    fn of(&self, code: &str) -> Option<Decimal> {
        if code == "EUR" { Some(Decimal::ONE) } else { self.list.iter().find(|r| r.0 == code).map(|r| r.1) }
    }
}

/// Convertit `v`. Rien si le taux manque ou si le nombre est trop grand.
pub fn convert(kind: usize, from: usize, to: usize, v: Val, rates: Option<&Rates>) -> Option<Val> {
    let units = KINDS.get(kind)?.units;
    if is_price(kind) {
        let part = Decimal::from_str(units.get(to)?.size).ok()? / Decimal::ONE_HUNDRED;
        let k = Val::D(if kind == VAT { Decimal::ONE + part } else { Decimal::ONE - part });
        return if from == 0 { mul(v, k) } else { div(v, k) }.ok();
    }
    let (a, b) = (units.get(from)?.size, units.get(to)?.size);
    if from == to {
        return Some(v);
    }
    let d = |n: i64, dp: u32| Val::D(Decimal::new(n, dp));
    if kind == HEAT {
        // Par les degrés Celsius.
        let c = match from {
            1 => div(mul(add(v, d(-32, 0)).ok()?, d(5, 0)).ok()?, d(9, 0)).ok()?,
            2 => add(v, d(-27315, 2)).ok()?,
            _ => v,
        };
        return match to {
            1 => add(div(mul(c, d(9, 0)).ok()?, d(5, 0)).ok()?, d(32, 0)).ok(),
            2 => add(c, d(27315, 2)).ok(),
            _ => Some(c),
        };
    }
    let (x, y) = if kind == MONEY {
        let r = rates?;
        (r.of(b)?, r.of(a)?)
    } else {
        (Decimal::from_str(a).ok()?, Decimal::from_str(b).ok()?)
    };
    div(mul(v, Val::D(x)).ok()?, Val::D(y)).ok()
}

/// Arrondi lisible : les centimes pour l'argent, neuf chiffres pour le reste.
pub fn nice(kind: usize, v: Val) -> Val {
    let d = match v {
        Val::D(d) => d,
        Val::F(f) => match Decimal::from_f64(f).filter(|_| f.abs() < 1e15 && f.abs() > 1e-9) {
            Some(d) => d,
            None => return v,
        },
    };
    let cents = kind == MONEY || is_price(kind);
    // Un prix se lit au centime, même sous 1.
    let big = d.abs() >= if is_price(kind) { Decimal::new(1, 2) } else { Decimal::from(if cents { 1 } else { 10_000_000 }) };
    let half = RoundingStrategy::MidpointAwayFromZero;
    let r = if big { Some(d.round_dp_with_strategy(2, half)) } else { d.round_sf_with_strategy(if cents { 3 } else { 9 }, half) };
    r.map_or(v, |d| Val::D(d.normalize()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::plain;

    fn go(kind: &str, from: &str, to: &str, v: &str, rates: Option<&Rates>) -> String {
        let k = KINDS.iter().position(|k| k.name == kind).unwrap();
        let at = |s: &str| KINDS[k].units.iter().position(|u| u.sign == s).unwrap_or_else(|| panic!("{s}"));
        let v = Val::D(Decimal::from_str(v).unwrap());
        convert(k, at(from), at(to), v, rates).map_or("rien".into(), |v| plain(nice(k, v)))
    }

    #[test]
    fn unites() {
        for (k, a, b, v, r) in [
            ("Longueur", "km", "mi", "1", "0,621371192"), ("Longueur", "mi", "km", "1", "1,609344"), ("Longueur", "po", "cm", "1", "2,54"),
            ("Longueur", "pi", "m", "6", "1,8288"), ("Longueur", "M", "km", "1", "1,852"), ("Longueur", "km", "mm", "123456.789", "123456789000"),
            ("Poids", "kg", "lb", "1", "2,20462262"), ("Poids", "oz", "g", "1", "28,3495231"), ("Poids", "t", "kg", "2.5", "2500"),
            ("Température", "°C", "°F", "100", "212"), ("Température", "°F", "°C", "0", "−17,7777778"), ("Température", "°C", "K", "20", "293,15"),
            ("Température", "K", "°F", "0", "−459,67"), ("Température", "°F", "K", "-40", "233,15"),
            ("Données", "Go", "Mo", "1", "1000"), ("Données", "To", "Gio", "1", "931,322575"), ("Données", "Gio", "Mio", "2", "2048"), ("Données", "Mbit", "Mo", "100", "12,5"),
            ("Temps", "h", "min", "1.5", "90"), ("Temps", "min", "h", "90", "1,5"), ("Temps", "an", "j", "1", "365"), ("Temps", "sem", "h", "1", "168"),
            ("Vitesse", "km/h", "mph", "100", "62,1371192"), ("Vitesse", "m/s", "km/h", "10", "36"), ("Vitesse", "nd", "km/h", "10", "18,52"),
            ("Surface", "ha", "m²", "1", "10000"), ("Surface", "m²", "pi²", "1", "10,7639104"), ("Surface", "ac", "ha", "1", "0,404685642"),
            ("Volume", "l", "ml", "0.75", "750"), ("Volume", "gal", "l", "1", "3,78541178"), ("Volume", "càs", "càc", "1", "3"), ("Volume", "m³", "l", "1", "1000"),
        ] {
            assert_eq!(go(k, a, b, v, None), r, "{v} {a} en {b}");
        }
        // Aller et retour redonne le nombre de départ, pour chaque paire.
        let rates = Rates::read("2026-12-28 USD=1.0677 GBP=0.83538 CHF=0.9237 CAD=1.5321 JPY=173.58 AUD=1.6424 CNY=7.1355 PLN=4.4430 TRY=55.1446 SEK=11.2335 BRL=6.0621");
        for (k, kind) in KINDS.iter().enumerate().filter(|(k, _)| !is_price(*k)) {
            assert!(kind.start.0 < kind.units.len() && kind.start.1 < kind.units.len());
            for a in 0..kind.units.len() {
                for b in 0..kind.units.len() {
                    let v = Val::D(Decimal::new(12345, 2));
                    let there = convert(k, a, b, v, rates.as_ref()).unwrap();
                    let back = convert(k, b, a, there, rates.as_ref()).unwrap();
                    assert!((back.f() - 123.45).abs() < 1e-9, "{} {a} {b}", kind.name);
                }
            }
        }
    }

    /// Chaque taux, dans les deux sens, au centime. Et chaque carte de l'écran existe une seule fois.
    #[test]
    fn prix() {
        let at = |k: usize, sign: &str| KINDS[k].units.iter().position(|u| u.sign == sign).unwrap();
        for (k, way, rate, v, r) in [
            (VAT, 0, "20 %", "100", "120"), (VAT, 1, "20 %", "120", "100"), (VAT, 0, "5,5 %", "19.99", "21,09"), (VAT, 1, "10 %", "15", "13,64"),
            (VAT, 0, "2,1 %", "3", "3,06"), (VAT, 1, "21 %", "121", "100"), (VAT, 0, "8,1 %", "50", "54,05"), (VAT, 0, "20 %", "0.5", "0,6"),
            (SALE, 0, "−20 %", "80", "64"), (SALE, 1, "−20 %", "64", "80"), (SALE, 0, "−33 %", "59.99", "40,19"), (SALE, 0, "−90 %", "100", "10"), (SALE, 1, "−50 %", "24.5", "49"),
            (VAT, 0, "20 %", "0", "0"), (VAT, 0, "20 %", "-10", "−12"),
        ] {
            let v = Val::D(Decimal::from_str(v).unwrap());
            assert_eq!(plain(nice(k, convert(k, way, at(k, rate), v, None).unwrap())), r, "{rate} de {} dans le sens {way}", v.f());
        }
        for k in [VAT, SALE] {
            for (i, u) in KINDS[k].units.iter().enumerate() {
                let n = u.sign.trim_start_matches('−').trim_end_matches(" %").replace(',', ".");
                assert_eq!(n, u.size);
                let v = Val::D(Decimal::new(12345, 2));
                let back = convert(k, 1, i, convert(k, 0, i, v, None).unwrap(), None).unwrap();
                assert!((back.f() - 123.45).abs() < 1e-9);
            }
        }
        let mut all = ORDER;
        all.sort();
        assert!(all.iter().enumerate().all(|(i, k)| i == *k) && all.len() == KINDS.len());
    }

    #[test]
    fn argent() {
        let xml = "<Cube><Cube time='2026-12-28'><Cube currency='USD' rate='1.0677'/>\n<Cube currency='JPY' rate='173.58'/><Cube currency='THB' rate='36.345'/></Cube></Cube>";
        let line = Rates::from_bank(xml).unwrap();
        assert_eq!(line, "2026-12-28 USD=1.0677 JPY=173.58 THB=36.345");
        let r = Rates::read(&line).unwrap();
        assert_eq!((r.day.as_str(), r.list.len()), ("28/12/2026", 2));
        for (a, b, v, want) in [("€", "$", "100", "106,77"), ("$", "€", "100", "93,66"), ("€", "¥", "1", "173,58"), ("¥", "€", "1", "0,00576"), ("$", "¥", "10", "1625,74"), ("€", "£", "1", "rien")] {
            assert_eq!(go("Argent", a, b, v, Some(&r)), want, "{v} {a} en {b}");
        }
        assert_eq!(go("Argent", "€", "$", "1", None), "rien");
        for bad in ["", "<html>", "2026-12-28", "2026-12-28 USD=0", "2026-12-28 USD=-1", "2026-12-28 USD=abc", "28/12/2026 USD=1", "2026-12-28 usd=1", "é026-12-2 USD=1"] {
            assert!(Rates::read(bad).is_none(), "{bad}");
        }
        for bad in ["", "<html>time=", "<Cube time='2026-12-28'>", "<Cube time='x'><Cube currency='USD' rate='1'/>"] {
            assert!(Rates::from_bank(bad).is_none(), "{bad}");
        }
    }
}
