// Lecture des fichiers de langue pendant la compilation. Partagé par les deux build.rs.
use std::{collections::BTreeMap, fs, path::Path};

pub type Texts = BTreeMap<String, String>;

/// Lit un objet JSON plat : une clé et un texte par entrée.
fn read_json(file: &Path) -> Texts {
    let source = fs::read_to_string(file).unwrap();
    let mut c = source.trim_start_matches('\u{feff}').chars().peekable();
    let stop = |why: &str| -> ! { panic!("{} : {why}", file.display()) };
    let mut out = Texts::new();
    let mut words: Vec<String> = Vec::new();
    let mut waiting = '{';
    while let Some(ch) = c.next() {
        match ch {
            _ if ch.is_whitespace() => {}
            '"' if "\"v".contains(waiting) => {
                let mut t = String::new();
                loop {
                    match c.next() {
                        Some('"') => break,
                        Some('\\') => t.push(match c.next() {
                            Some('n') => '\n',
                            Some(e @ ('"' | '\\' | '/')) => e,
                            Some('u') => {
                                let hex: String = c.by_ref().take(4).collect();
                                u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32).unwrap_or_else(|| stop("code \\u inconnu"))
                            }
                            _ => stop("échappement inconnu"),
                        }),
                        Some(ch) => t.push(ch),
                        None => stop("guillemet manquant"),
                    }
                }
                words.push(t);
                waiting = if words.len() == 1 { ':' } else { ',' };
                if words.len() == 2 {
                    let (text, key) = (words.pop().unwrap(), words.pop().unwrap());
                    if text.trim().is_empty() && !key.starts_with("number.") {
                        stop(&format!("« {key} » est vide"));
                    }
                    if out.insert(key.clone(), text).is_some() {
                        stop(&format!("« {key} » est écrit deux fois"));
                    }
                }
            }
            '{' if waiting == '{' => waiting = '"',
            ':' if waiting == ':' => waiting = 'v',
            ',' if waiting == ',' => waiting = '"',
            '}' if waiting == ',' => waiting = ' ',
            _ => stop(&format!("caractère « {ch} » inattendu")),
        }
    }
    if waiting != ' ' {
        stop("fichier coupé");
    }
    out
}

/// Les mots entre accolades, comme {version}.
fn holes(t: &str) -> Vec<&str> {
    let mut v: Vec<&str> = t.split('{').skip(1).filter_map(|p| p.split_once('}')).map(|p| p.0).collect();
    v.sort();
    v
}

/// Toutes les langues du dossier. Le français d'abord : c'est la langue de repli.
/// Une clé manquante, en trop ou avec d'autres {mots} arrête la compilation.
pub fn languages(dir: &Path) -> Vec<(String, Texts)> {
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut all: Vec<(String, Texts)> = fs::read_dir(dir)
        .unwrap()
        .map(|f| f.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .map(|p| (p.file_stem().unwrap().to_str().unwrap().to_string(), read_json(&p)))
        .collect();
    all.sort_by_key(|l| (l.0 != "fr", l.0.clone()));
    assert_eq!(all[0].0, "fr", "langues/fr.json manque");
    let (first, rest) = all.split_first().unwrap();
    for (code, texts) in rest {
        for (key, fr) in &first.1 {
            let t = texts.get(key).unwrap_or_else(|| panic!("langues/{code}.json : il manque « {key} »"));
            if !key.starts_with("date.") {
                assert_eq!(holes(t), holes(fr), "langues/{code}.json : « {key} » n'a pas les mêmes mots entre accolades");
            }
        }
        for key in texts.keys() {
            assert!(first.1.contains_key(key), "langues/{code}.json : « {key} » n'existe pas en français");
        }
    }
    all
}

/// Fiche d'identité Windows d'un programme, dans chaque langue.
#[allow(dead_code)]
pub fn version_info(all: &[(String, Texts)], key: &str, bin: &str, exe: &str, version: &str) -> String {
    let id = |t: &Texts| 0x0400 | t["language.windows_id"].parse::<u32>().unwrap();
    let blocks: String = all
        .iter()
        .map(|(_, t)| {
            format!(
                r#"BLOCK "{:04X}04B0" {{
    VALUE "CompanyName", "Lucas12346548"
    VALUE "FileDescription", "{}"
    VALUE "FileVersion", "{version}"
    VALUE "InternalName", "{bin}"
    VALUE "LegalCopyright", "Copyright (c) 2026 Lucas12346548, MIT"
    VALUE "OriginalFilename", "{exe}"
    VALUE "ProductName", "Calco"
    VALUE "ProductVersion", "{version}"
    VALUE "Comments", "https://github.com/Lucas12346548/Calco"
  }}
  "#,
                id(t),
                t[key]
            )
        })
        .collect();
    let list: Vec<String> = all.iter().map(|(_, t)| format!("0x{:X}, 1200", id(t))).collect();
    format!(
        "1 VERSIONINFO\nFILEVERSION {n},0\nPRODUCTVERSION {n},0\nFILEOS 0x40004\nFILETYPE 1\n{{\n  BLOCK \"StringFileInfo\" {{\n  {blocks}}}\n  BLOCK \"VarFileInfo\" {{ VALUE \"Translation\", {} }}\n}}\n",
        list.join(", "),
        n = version.replace('.', ",")
    )
}
