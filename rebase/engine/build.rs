//! Puts the icon and the version into ReDSF.exe. build.ps1 makes the file from ../../docs/icon.ico; without it the program is built without an icon.
fn main() {
    let f = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("target/dsf.res"); println!("cargo:rerun-if-changed={}", f.display()); println!("cargo:rerun-if-changed=build.rs");
    if f.is_file() { println!("cargo:rustc-link-arg-bin=ReDSF={}", f.display()); }
}
