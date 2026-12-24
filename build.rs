fn main() {
    println!("cargo:rerun-if-changed=assets");
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() {
        let v = std::env::var("CARGO_PKG_VERSION").unwrap();
        let macros = [format!("VERSION_CHIFFRES={},0", v.replace('.', ",")), format!("VERSION_TEXTE=\\\"{v}\\\"")];
        embed_resource::compile_for("assets/calco.rc", ["calco", "calco-maj"], &macros).manifest_required().unwrap();
    }
}
