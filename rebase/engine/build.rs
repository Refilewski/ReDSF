//! Compiles the shaders (src/shaders -> target/spv) and puts the icon and the version into the program on Windows. The same on every system, so `cargo build --release` is enough.
//! Shaders need glslc: of the Vulkan SDK (vulkan.lunarg.com; the variable VULKAN_SDK, or a folder VulkanSDK in the home folder), or of a package of Linux or Homebrew ("glslc", "shaderc"). Without it finished ones are taken when they are newer than their sources.
use std::{env, fs, path::{Path, PathBuf}, process::{Command, Stdio}, time::SystemTime};

/// Some files are built in a few versions: the end of the name and what is defined for it
fn kinds(file: &str) -> &'static [(&'static str, &'static [&'static str])] {
    match file {
        "city.frag" => &[("", &[]), (".forward", &["-DFORWARD"])], "car.frag" => &[("", &[]), (".forward", &["-DFORWARD"]), (".rays", &["-DFORWARD", "-DTRACE"])],
        "light.comp" => &[("", &[]), (".trace", &["-DTRACE"]), (".near", &["-DNEAR"])], "smoke.vert" => &[("", &[]), (".rays", &["-DTRACE"])], "rain.vert" => &[("", &[]), (".flat", &["-DFLAT"])], "sprite.frag" => &[("", &[]), (".map", &["-DMAP"]), (".chart", &["-DCHART"])], _ => &[("", &[])],
    }
}
fn when(p: &Path) -> SystemTime { fs::metadata(p).and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH) }
fn compiler() -> PathBuf {
    let name = if cfg!(windows) { "glslc.exe" } else { "glslc" }; let in_sdk = |d: PathBuf| ["Bin", "bin", "macOS/bin", "x86_64/bin"].into_iter().map(move |b| d.join(b).join(name)); if let Some(f) = env::var_os("VULKAN_SDK").into_iter().flat_map(|d| in_sdk(d.into())).find(|f| f.is_file()) { return f; }
    let homes = ["USERPROFILE", "HOME"].iter().filter_map(env::var_os).map(|d| PathBuf::from(d).join("VulkanSDK")).chain(cfg!(windows).then(|| "C:/VulkanSDK".into())); let mut all: Vec<PathBuf> = homes.flat_map(|d| fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path())).flat_map(in_sdk).filter(|f| f.is_file()).collect(); all.sort(); all.pop().unwrap_or(name.into())
}
fn shaders(root: &Path) {
    let (from, to) = (root.join("src/shaders"), root.join("target/spv")); println!("cargo:rerun-if-changed={}", from.display()); println!("cargo:rerun-if-changed={}", to.display()); println!("cargo:rerun-if-env-changed=VULKAN_SDK"); fs::create_dir_all(&to).unwrap();
    let all: Vec<PathBuf> = fs::read_dir(&from).unwrap().flatten().map(|e| e.path()).collect(); let kind = |p: &Path, k: &[&str]| p.extension().is_some_and(|e| k.iter().any(|k| e == *k)); let shared = all.iter().filter(|p| kind(p, &["glsl"])).map(|p| when(p)).max().unwrap();
    let (glslc, mut running, mut bad) = (compiler(), vec![], vec![]);
    for f in all.iter().filter(|p| kind(p, &["vert", "frag", "comp"])) {
        let name = f.file_name().unwrap().to_str().unwrap(); for (end, defined) in kinds(name) {
            let out = to.join(format!("{name}{end}.spv")); if when(&out) > shared.max(when(f)) { continue; }
            match Command::new(&glslc).args(["--target-env=vulkan1.3", "-O"]).args(*defined).arg(f).arg("-o").arg(&out).stdout(Stdio::null()).stderr(Stdio::piped()).spawn() { Ok(c) => running.push(c), Err(e) => panic!("The shader {name} has to be compiled, but there is no glslc ({}: {e}). Install the Vulkan SDK (vulkan.lunarg.com) or the package glslc or shaderc.", glslc.display()) }
        }
    }
    for c in running { let o = c.wait_with_output().unwrap(); if !o.status.success() { bad.push(String::from_utf8_lossy(&o.stderr).into_owned()); } } if !bad.is_empty() { panic!("A mistake in the shaders:\n{}", bad.join("\n")); }
}
fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()); println!("cargo:rerun-if-changed=build.rs"); shaders(&root);
    // DLSS: NVIDIA's library, not in the repository; without it that part is left out (src/dlss.rs)
    println!("cargo:rustc-check-cfg=cfg(ngx)"); let sdk = root.join("nr/sdk"); println!("cargo:rerun-if-changed={}", sdk.display()); if env::var("TARGET").unwrap() == "x86_64-pc-windows-msvc" && sdk.join("nvsdk_ngx_s.lib").is_file() { println!("cargo:rustc-cfg=ngx"); println!("cargo:rustc-link-search=native={}", sdk.display()); }
    // build.ps1 makes this file from ../../docs/icon.ico; without it the program is built without an icon
    if env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" { let f = root.join("target/dsf.res"); println!("cargo:rerun-if-changed={}", f.display()); if f.is_file() { println!("cargo:rustc-link-arg-bin=ReDSF={}", f.display()); } }
}
