//! Icône, manifeste et fiche d'identité de l'installateur.
#[path = "../langues/lire.rs"]
mod lire;

use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=../assets");
    let root = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let all = lire::languages(&Path::new(&root).join("../langues"));
    if std::env::var("CARGO_CFG_WINDOWS").is_err() {
        return;
    }
    let version = std::env::var("CARGO_PKG_VERSION").unwrap();
    let assets = Path::new(&root).join("../assets").display().to_string().replace('\\', "/");
    let exe = format!("Calco-{version}-Installateur.exe");
    let rc = format!(
        "#pragma code_page(65001)\n1 ICON \"{assets}/calco.ico\"\n1 24 \"{assets}/calco.manifest\"\n{}",
        lire::version_info(&all, "file.installer", "installateur", &exe, &version)
    );
    let file = Path::new(&std::env::var("OUT_DIR").unwrap()).join("installateur.rc");
    std::fs::write(&file, rc).unwrap();
    embed_resource::compile_for(&file, ["installateur"], embed_resource::NONE).manifest_required().unwrap();
}
