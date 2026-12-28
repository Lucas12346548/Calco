//! Prépare les textes de chaque langue, puis donne à chaque programme son icône, son manifeste et sa fiche d'identité.
#[path = "langues/lire.rs"]
mod lire;

use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=assets");
    println!("cargo:rerun-if-changed=CHANGEMENTS.md");
    let root = env::var("CARGO_MANIFEST_DIR").unwrap();
    let out = env::var("OUT_DIR").unwrap();
    let all = lire::languages(&Path::new(&root).join("langues"));

    // Un nom par texte, avec ses traductions côte à côte : une faute de frappe dans le code ne compile pas.
    let mut code = format!("pub const COUNT: usize = {};\npub static ALL: [Language; COUNT] = [\n", all.len());
    for (id, t) in &all {
        let one = |k: &str| t[k].chars().next().unwrap_or('\0');
        let notes = if id == "fr" { "CHANGEMENTS.md".to_string() } else { format!("langues/notes.{id}.md") };
        let notes = Path::new(&root).join(notes);
        assert!(notes.is_file(), "{} manque", notes.display());
        code += &format!(
            "Language {{ code: {id:?}, name: {:?}, windows_id: {}, decimal: {:?}, thousands: {:?}, notes: include_str!({:?}) }},\n",
            t["language.name"], t["language.windows_id"], one("number.decimal"), one("number.thousands"), notes.display().to_string()
        );
    }
    code += "];\n/// Un texte par clé des fichiers JSON : « settings.language » devient SETTINGS_LANGUAGE.\npub mod tr {\nuse super::Text;\n";
    for key in all[0].1.keys().filter(|k| !k.starts_with("language.") && !k.starts_with("number.") && !k.starts_with("file.")) {
        let texts: Vec<&String> = all.iter().map(|l| &l.1[key]).collect();
        code += &format!("pub static {}: Text = Text({texts:?});\n", key.to_uppercase().replace('.', "_"));
    }
    code += "}\n";
    fs::write(Path::new(&out).join("textes.rs"), code).unwrap();

    if env::var("CARGO_CFG_WINDOWS").is_err() {
        return;
    }
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let assets = Path::new(&root).join("assets").display().to_string().replace('\\', "/");
    for (bin, exe, key) in [("calco", "Calco.exe", "file.calco"), ("calco-maj", "Calco-maj.exe", "file.updater")] {
        let rc = format!(
            "#pragma code_page(65001)\n1 ICON \"{assets}/calco.ico\"\n1 24 \"{assets}/calco.manifest\"\n{}",
            lire::version_info(&all, key, bin, exe, &version)
        );
        let file = Path::new(&out).join(format!("{bin}.rc"));
        fs::write(&file, rc).unwrap();
        embed_resource::compile_for(&file, [bin], embed_resource::NONE).manifest_required().unwrap();
    }
}
