// Loads Windows' libraries only from System32, and embeds the icon, name and manifest.
fn main() {
    println!("cargo:rerun-if-changed=assets/runcat.res");
    println!("cargo:rustc-link-arg-bins=-Xlink=-dependentloadflag:0x800");
    println!("cargo:rustc-link-arg-bins={}/assets/runcat.res", env!("CARGO_MANIFEST_DIR"));
}
