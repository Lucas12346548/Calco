//! Ajoute à chaque programme son icône, son manifeste et sa fiche d'identité Windows.
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=assets");
    if std::env::var("CARGO_CFG_WINDOWS").is_err() {
        return;
    }
    let version = std::env::var("CARGO_PKG_VERSION").unwrap();
    let assets = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets").display().to_string().replace('\\', "/");
    for (bin, exe, texte) in [("calco", "Calco.exe", "Calco, calculatrice"), ("calco-maj", "Calco-maj.exe", "Mise à jour de Calco")] {
        let rc = format!(
            r#"#pragma code_page(65001)
1 ICON "{assets}/calco.ico"
1 24 "{assets}/calco.manifest"
1 VERSIONINFO
FILEVERSION {chiffres},0
PRODUCTVERSION {chiffres},0
FILEOS 0x40004
FILETYPE 1
{{
  BLOCK "StringFileInfo" {{ BLOCK "040C04B0" {{
    VALUE "CompanyName", "Lucas12346548"
    VALUE "FileDescription", "{texte}"
    VALUE "FileVersion", "{version}"
    VALUE "InternalName", "{bin}"
    VALUE "LegalCopyright", "Copyright (c) 2026 Lucas12346548, licence MIT"
    VALUE "OriginalFilename", "{exe}"
    VALUE "ProductName", "Calco"
    VALUE "ProductVersion", "{version}"
    VALUE "Comments", "https://github.com/Lucas12346548/Calco"
  }} }}
  BLOCK "VarFileInfo" {{ VALUE "Translation", 0x40C, 1200 }}
}}
"#,
            chiffres = version.replace('.', ",")
        );
        let fichier = Path::new(&std::env::var("OUT_DIR").unwrap()).join(format!("{bin}.rc"));
        std::fs::write(&fichier, rc).unwrap();
        embed_resource::compile_for(&fichier, [bin], embed_resource::NONE).manifest_required().unwrap();
    }
}
