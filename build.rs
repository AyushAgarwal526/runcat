// Loads Windows' libraries only from System32, and embeds the icon, name and manifest.
fn main() {
    let is_msvc = std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|env| env == "msvc");
    let only_system32 = if is_msvc { "/DEPENDENTLOADFLAG:0x800" } else { "-Xlink=-dependentloadflag:0x800" };
    println!("cargo:rerun-if-changed=assets/runcat.res");
    println!("cargo:rustc-link-arg-bins={only_system32}");
    println!("cargo:rustc-link-arg-bins={}/assets/runcat.res", env!("CARGO_MANIFEST_DIR"));
}
