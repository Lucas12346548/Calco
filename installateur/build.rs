//! Icône, manifeste et fiche d'identité de l'installateur.
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=../assets");
    if std::env::var("CARGO_CFG_WINDOWS").is_err() {
        return;
    }
    let version = std::env::var("CARGO_PKG_VERSION").unwrap();
    let assets = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../assets").display().to_string().replace('\\', "/");
    let rc = format!(
        r#"#pragma code_page(65001)
1 ICON "{assets}/calco.ico"
1 24 "{assets}/calco.manifest"
1 VERSIONINFO
FILEVERSION {n},0
PRODUCTVERSION {n},0
FILEOS 0x40004
FILETYPE 1
{{
  BLOCK "StringFileInfo" {{ BLOCK "040C04B0" {{
    VALUE "CompanyName", "Lucas12346548"
    VALUE "FileDescription", "Installateur de Calco"
    VALUE "FileVersion", "{version}"
    VALUE "InternalName", "installateur"
    VALUE "LegalCopyright", "Copyright (c) 2026 Lucas12346548, licence MIT"
    VALUE "OriginalFilename", "Calco-{version}-Installateur.exe"
    VALUE "ProductName", "Calco"
    VALUE "ProductVersion", "{version}"
    VALUE "Comments", "https://github.com/Lucas12346548/Calco"
  }} }}
  BLOCK "VarFileInfo" {{ VALUE "Translation", 0x40C, 1200 }}
}}
"#,
        n = version.replace('.', ",")
    );
    let file = Path::new(&std::env::var("OUT_DIR").unwrap()).join("installateur.rc");
    std::fs::write(&file, rc).unwrap();
    embed_resource::compile_for(&file, ["installateur"], embed_resource::NONE).manifest_required().unwrap();
}
