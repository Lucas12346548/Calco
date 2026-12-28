//! Notes de version. Elles viennent de CHANGEMENTS.md, intégré au programme : elles se lisent sans Internet.
//! Pour changer une note, il suffit de modifier ce fichier.
use crate::version::number;

pub static SOURCE: &str = include_str!("../CHANGEMENTS.md");

/// Dans l'ordre d'affichage.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Kind {
    New,
    Better,
    Fixed,
    Faster,
    Looks,
}

impl Kind {
    pub const ALL: [(Kind, &'static str); 5] = [
        (Kind::New, "Nouveautés"),
        (Kind::Better, "Améliorations"),
        (Kind::Fixed, "Corrections de bugs"),
        (Kind::Faster, "Performances"),
        (Kind::Looks, "Interface"),
    ];
    pub fn name(self) -> &'static str {
        Self::ALL[self as usize].1
    }
}

/// Un changement : titre et explication. Le titre est vide si la ligne n'en a pas.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Item {
    pub kind: Kind,
    pub title: &'static str,
    pub text: &'static str,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Release {
    pub version: &'static str,
    /// Rangés par catégorie.
    pub items: Vec<Item>,
}

/// Lit les notes, de la version la plus récente à la plus ancienne.
/// Une ligne inconnue est ignorée ici, mais le test `fichier_des_notes` la refuse avant la publication.
pub fn read(source: &'static str) -> Vec<Release> {
    let mut out: Vec<Release> = Vec::new();
    let mut kind = None;
    let mut open = false;
    for line in source.lines().map(str::trim) {
        if let Some(t) = line.strip_prefix("## ") {
            kind = None;
            let v = t.strip_prefix("Version ").map(str::trim).filter(|v| number(v).is_some());
            open = v.is_some();
            out.extend(v.map(|version| Release { version, items: Vec::new() }));
        } else if let Some(t) = line.strip_prefix("### ") {
            kind = Kind::ALL.iter().find(|k| t.ends_with(k.1)).map(|k| k.0);
        } else if let (true, Some(kind), Some(t)) = (open, kind, line.strip_prefix("- ")) {
            let (title, text) = t.strip_prefix("**").and_then(|t| t.split_once("** : ")).unwrap_or(("", t));
            if let Some(r) = out.last_mut() {
                r.items.push(Item { kind, title, text });
            }
        }
    }
    out.retain(|r| !r.items.is_empty());
    for r in &mut out {
        r.items.sort_by_key(|i| i.kind);
    }
    out.sort_by_key(|r| std::cmp::Reverse(number(r.version)));
    out
}

/// Versions à montrer au lancement : celles sorties depuis la dernière lecture.
/// `seen` : dernière version consultée, 0 si rien n'est enregistré.
/// `known` : Calco a déjà servi sur ce PC. Une première installation n'est pas une mise à jour.
pub fn unread(mut all: Vec<Release>, seen: u32, current: u32, known: bool) -> Vec<Release> {
    all.retain(|r| {
        let v = number(r.version).unwrap_or(0);
        match seen {
            // Avant la 1.4.0, Calco ne gardait pas cette information.
            0 => known && v == current,
            _ => v > seen && v <= current,
        }
    });
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::version::CURRENT;

    const EXAMPLE: &str = "# Titre\n- hors version\n## Version 1.9.0\r\n### 🐛 Corrections de bugs\r\n- **Bug** : corrigé.\r\n### ✨ Nouveautés\n- Sans titre.\n## Brouillon\n### Interface\n- **Non** : pas une version.\n## Version 1.10.0\n### Interface\n- **Vue** : a : b.\n### Inconnue\n- **Perdu** : ignoré.\n## Version 1.8.0\n";

    #[test]
    fn lecture() {
        let r = read(EXAMPLE);
        // La plus récente d'abord, même mal rangée. Une version sans note n'existe pas.
        assert_eq!(r.iter().map(|r| r.version).collect::<Vec<_>>(), ["1.10.0", "1.9.0"]);
        assert_eq!(r[0].items, [Item { kind: Kind::Looks, title: "Vue", text: "a : b." }]);
        assert_eq!(r[1].items[0], Item { kind: Kind::New, title: "", text: "Sans titre." });
        assert_eq!(r[1].items[1], Item { kind: Kind::Fixed, title: "Bug", text: "corrigé." });
        assert!(read("").is_empty());
    }

    #[test]
    fn versions_a_montrer() {
        let show = |seen, current, known| unread(read(EXAMPLE), seen, current, known).iter().map(|r| r.version).collect::<Vec<_>>();
        let (v8, v9, v10) = (1_008_000, 1_009_000, 1_010_000);
        assert_eq!(show(v9, v10, true), ["1.10.0"], "mise à jour");
        assert_eq!(show(v8, v10, true), ["1.10.0", "1.9.0"], "version sautée");
        assert!(show(v10, v10, true).is_empty(), "déjà lue");
        assert!(show(v10, v9, true).is_empty(), "retour à une ancienne version");
        assert!(show(0, v10, false).is_empty(), "première installation");
        assert_eq!(show(0, v10, true), ["1.10.0"], "depuis une version qui ne gardait rien");
        assert!(show(v10, 1_011_000, true).is_empty(), "aucune note : rien à montrer");
        // Une note de version future, écrite trop tôt, reste cachée.
        assert_eq!(show(v8, v9, true), ["1.9.0"]);
    }

    /// Le vrai fichier : chaque ligne a sa catégorie, son titre et son explication, et la version actuelle a ses notes.
    #[test]
    fn fichier_des_notes() {
        let all = read(SOURCE);
        assert_eq!(all[0].version, CURRENT, "CHANGEMENTS.md doit commencer par la version de Cargo.toml");
        let headings: Vec<&str> = SOURCE.lines().filter_map(|l| l.strip_prefix("## ")).collect();
        assert_eq!(headings, all.iter().map(|r| format!("Version {}", r.version)).collect::<Vec<_>>(), "ordre ou titre de version");
        let body = &SOURCE[SOURCE.find("\n## ").unwrap()..];
        for l in body.lines().filter(|l| !l.trim().is_empty() && !l.starts_with("## ")) {
            match l.strip_prefix("### ") {
                Some(t) => assert!(Kind::ALL.iter().any(|k| t.ends_with(k.1)), "catégorie inconnue : {l}"),
                None => assert!(l.starts_with("- **") && l.contains("** : "), "ligne mal écrite : {l}"),
            }
        }
        assert_eq!(all.iter().map(|r| r.items.len()).sum::<usize>(), body.lines().filter(|l| l.starts_with("- ")).count());
        for i in all.iter().flat_map(|r| &r.items) {
            assert!(!i.title.is_empty() && i.text.len() > 8 && i.text.ends_with('.'), "{i:?}");
        }
    }
}
