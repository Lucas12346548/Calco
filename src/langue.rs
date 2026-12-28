//! Langues de Calco. Les textes viennent de langues/*.json, vérifiés et rangés pendant la compilation.
//! Pour ajouter une langue : un fichier JSON avec les mêmes clés, et ses notes de version. Rien à changer ici.
use std::cell::Cell;

pub struct Language {
    /// « fr », comme le nom du fichier.
    pub code: &'static str,
    /// Nom de la langue dans cette langue.
    pub name: &'static str,
    /// Numéro de la langue principale dans Windows : 12 pour tous les français, 9 pour tous les anglais.
    pub windows_id: u16,
    pub decimal: char,
    pub thousands: char,
    /// Notes de version.
    pub notes: &'static str,
}

/// Un texte dans toutes les langues.
pub struct Text([&'static str; COUNT]);

include!(concat!(env!("OUT_DIR"), "/textes.rs"));

thread_local! {
    /// Langue, décimale et milliers. Seul le fil de la fenêtre affiche du texte.
    static NOW: Cell<(usize, char, char)> = const { Cell::new((0, ',', '\u{202f}')) };
}

impl Text {
    /// Le texte dans la langue actuelle.
    pub fn t(&self) -> &'static str {
        self.0[current()]
    }
    pub fn in_language(&self, i: usize) -> &'static str {
        self.0[i]
    }
    /// Remplace les {mots} du texte.
    pub fn with(&self, words: &[(&str, &str)]) -> String {
        words.iter().fold(self.t().to_string(), |t, (name, value)| t.replace(&format!("{{{name}}}"), value))
    }
}

pub fn current() -> usize {
    NOW.get().0
}
pub fn language() -> &'static Language {
    &ALL[current()]
}
/// Change de langue, avec sa façon d'écrire les nombres.
pub fn set(i: usize) {
    let i = i.min(COUNT - 1);
    NOW.set((i, ALL[i].decimal, ALL[i].thousands));
}
/// Langue de Windows, à partir de son numéro complet. Le français si elle n'est pas traduite.
pub fn from_windows(id: u16) -> usize {
    find(id & 0x3ff).unwrap_or(0)
}
pub fn find(windows_id: u16) -> Option<usize> {
    ALL.iter().position(|l| l.windows_id == windows_id)
}
pub fn by_code(code: &str) -> Option<usize> {
    ALL.iter().position(|l| l.code.eq_ignore_ascii_case(code))
}

/// Séparateurs choisis dans Windows pour le pays : le Mexique écrit 1,234.5 et l'Espagne 1.234,5.
/// Des signes inconnus ou identiques sont refusés.
pub fn set_numbers(decimal: &str, thousands: &str) {
    let one = |t: &str| {
        let mut c = t.chars();
        c.next().filter(|_| c.next().is_none())
    };
    let space = |c: char| if c == ' ' || c == '\u{a0}' || c == '\u{2009}' { '\u{202f}' } else { c };
    if let (Some(d), Some(t)) = (one(decimal), one(thousands).map(space)) {
        if matches!(d, ',' | '.') && matches!(t, ',' | '.' | '\u{202f}' | '\'' | '’') && d != t {
            NOW.set((current(), d, t));
        }
    }
}
pub fn decimal() -> char {
    NOW.get().1
}
pub fn thousands() -> char {
    NOW.get().2
}

/// Écrit un nombre ou un calcul avec les séparateurs de la langue.
/// Le moteur garde toujours la virgule et l'espace fine : une langue ne change jamais un calcul.
pub fn numbers(t: &str) -> String {
    let (_, d, th) = NOW.get();
    t.chars()
        .map(|c| match c {
            ',' => d,
            '\u{202f}' => th,
            c => c,
        })
        .collect()
}

/// « 24/12/2026 à 19:10 », selon la langue. `when` : année, mois, jour, heure, minute.
pub fn date(when: [u16; 5]) -> String {
    let [y, m, d, h, min] = when;
    let month = tr::DATE_MONTHS.t().split('|').nth(m.max(1) as usize - 1).unwrap_or("");
    let two = |n: u16| format!("{n:02}");
    tr::DATE_FORMAT.with(&[
        ("day", &two(d)), ("month", &two(m)), ("month_name", month), ("year", &y.to_string()), ("hour", &two(h)), ("minute", &two(min)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn langue_de_windows() {
        // Français de France, Canada, Belgique et Suisse, anglais US et UK, espagnol d'Espagne, Mexique et Argentine.
        for (id, code) in [
            (0x040C, "fr"), (0x0C0C, "fr"), (0x080C, "fr"), (0x100C, "fr"), (0x0409, "en"), (0x0809, "en"), (0x0C0A, "es"), (0x040A, "es"),
            (0x080A, "es"), (0x2C0A, "es"), (0x0407, "fr"), (0x0410, "fr"), (0x0411, "fr"), (0, "fr"),
        ] {
            assert_eq!(ALL[from_windows(id)].code, code, "{id:#06x}");
        }
        assert_eq!(by_code("ES"), find(10));
        assert!(by_code("xx").is_none() && find(0).is_none());
    }

    #[test]
    fn nombres_et_dates() {
        let t = "1\u{202f}234\u{202f}567,89";
        let when = [2026, 12, 4, 9, 5];
        for (code, n, d) in [
            ("fr", t, "04/12/2026 à 09:05"), ("en", "1,234,567.89", "04 Dec 2026, 09:05"), ("es", "1.234.567,89", "04/12/2026, 09:05"),
        ] {
            set(by_code(code).unwrap());
            assert_eq!((numbers(t).as_str(), date(when).as_str()), (n, d));
        }
        // Réglages du pays.
        set_numbers(".", ",");
        assert_eq!(numbers(t), "1,234,567.89");
        set_numbers(",", " ");
        assert_eq!(numbers(t), t);
        for (d, th) in [(",", ","), ("", "."), (".", ""), ("·", ","), (".,", " ")] {
            set_numbers(d, th);
            assert_eq!((decimal(), thousands()), (',', '\u{202f}'), "{d:?} {th:?}");
        }
    }

    /// Mêmes textes partout, sauf mots communs : une traduction oubliée se voit ici.
    #[test]
    fn traductions_oubliees() {
        let json = [include_str!("../langues/fr.json"), include_str!("../langues/en.json"), include_str!("../langues/es.json")];
        let pairs = |t: &'static str| t.lines().filter_map(|l| l.trim().trim_end_matches(',').split_once(": ")).collect::<Vec<_>>();
        let common = [
            "number.", "theme.maquis", "theme.nord", "theme.sakura", "theme.ocean", "theme.coffee", "settings.animations\"", "notes.version", "notes.interface", "installer.version",
            "installer.options", "update.percent",
        ];
        let fr = pairs(json[0]);
        for other in &json[1..] {
            for ((k, a), (k2, b)) in fr.iter().zip(pairs(other)) {
                assert_eq!(*k, k2, "ordre des clés");
                assert!(*a != b || common.iter().any(|c| k.trim_start_matches('"').starts_with(c)), "{k} n'est pas traduit");
            }
        }
    }
}
