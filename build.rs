//! Adds the icon, version and manifest to the exe with windres.
fn main() {
    println!("cargo:rerun-if-changed=data");
    if std::env::var("CARGO_CFG_WINDOWS").is_err() { return; }
    let out = format!("{}/app.o", std::env::var("OUT_DIR").unwrap());
    let tool = std::env::var("WINDRES").unwrap_or("x86_64-w64-mingw32-windres".into());
    assert!(std::process::Command::new(tool).args(["-I", "data", "data/app.rc", "-O", "coff", "-o", &out]).status().expect("windres is missing").success());
    println!("cargo:rustc-link-arg-bins={out}");
}
