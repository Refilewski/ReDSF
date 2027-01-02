//! Compiles the shaders (src/shaders -> target/spv) and puts the icon and the version into the program on Windows. The same on every system, so `cargo build --release` is enough.
//! Shaders need glslc: of the Vulkan SDK (vulkan.lunarg.com; the variable VULKAN_SDK, or a folder VulkanSDK in the home folder), or of a package of Linux or Homebrew ("glslc", "shaderc"). Without it finished ones are taken when they are newer than their sources.
use std::{env, fs, path::{Path, PathBuf}, process::{Command, Stdio}, time::SystemTime};

/// On a Mac the engine draws with Metal (src/metal.rs), unless it is built with `--features vulkan`
fn metal() -> bool { env::var("CARGO_CFG_TARGET_OS").unwrap() == "macos" && env::var_os("CARGO_FEATURE_VULKAN").is_none() }
/// Some files are built in a few versions: the end of the name and what is defined for it
fn kinds(file: &str) -> &'static [(&'static str, &'static [&'static str])] {
    match file {
        "still.comp" => &[("", &[]), (".tiled", &["-DTILED"])],
        "city.frag" => &[("", &[]), (".forward", &["-DFORWARD"]), (".whole", &["-DWHOLE"])], "car.frag" => &[("", &[]), (".forward", &["-DFORWARD"]), (".rays", &["-DFORWARD", "-DTRACE"])],
        "light.comp" => &[("", &[]), (".trace", &["-DTRACE"]), (".near", &["-DNEAR"]), (".day", &["-DDAY"]), (".map", &["-DMAP"]), (".map.day", &["-DMAP", "-DDAY"])], "between.comp" => &[("", &[]), (".mend", &["-DMEND"])], "city.vert" => &[("", &[]), (".whole", &["-DWHOLE"])], "cast.vert" => &[("", &[]), (".body", &["-DBODY"])], "cast.frag" => &[("", &[]), (".solid", &["-DSOLID"])], "smoke.vert" => &[("", &[]), (".rays", &["-DTRACE"])], "rain.vert" | "motes.vert" => &[("", &[]), (".flat", &["-DFLAT"])], "sprite.vert" => &[("", &[]), (".veil", &["-DVEIL"])], "sprite.frag" => &[("", &[]), (".chart", &["-DCHART"]), (".veil", &["-DVEIL"])], _ => &[("", &[])],
    }
}
fn when(p: &Path) -> SystemTime { fs::metadata(p).and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH) }
fn compiler() -> PathBuf {
    let name = if cfg!(windows) { "glslc.exe" } else { "glslc" }; let in_sdk = |d: PathBuf| ["Bin", "bin", "macOS/bin", "x86_64/bin"].into_iter().map(move |b| d.join(b).join(name)); if let Some(f) = env::var_os("VULKAN_SDK").into_iter().flat_map(|d| in_sdk(d.into())).find(|f| f.is_file()) { return f; }
    let homes = ["USERPROFILE", "HOME"].iter().filter_map(env::var_os).map(|d| PathBuf::from(d).join("VulkanSDK")).chain(cfg!(windows).then(|| "C:/VulkanSDK".into())); let mut all: Vec<PathBuf> = homes.flat_map(|d| fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path())).flat_map(in_sdk).filter(|f| f.is_file()).collect(); all.sort(); all.pop().unwrap_or(name.into())
}
fn shaders(root: &Path) {
    let mac = metal(); let (from, to) = (root.join("src/shaders"), root.join(if mac { "target/spv-metal" } else { "target/spv" })); println!("cargo:rerun-if-changed={}", from.display()); println!("cargo:rerun-if-changed={}", to.display()); println!("cargo:rerun-if-env-changed=VULKAN_SDK"); fs::create_dir_all(&to).unwrap();
    let all: Vec<PathBuf> = fs::read_dir(&from).unwrap().flatten().map(|e| e.path()).collect(); let kind = |p: &Path, k: &[&str]| p.extension().is_some_and(|e| k.iter().any(|k| e == *k)); let shared = all.iter().filter(|p| kind(p, &["glsl"])).map(|p| when(p)).max().unwrap();
    let (glslc, mut running, mut bad) = (compiler(), vec![], vec![]);
    for f in all.iter().filter(|p| kind(p, &["vert", "frag", "comp"])) {
        let name = f.file_name().unwrap().to_str().unwrap(); for (end, defined) in kinds(name) {
            let out = to.join(format!("{name}{end}.spv")); if when(&out) > shared.max(when(f)) { continue; }
            match Command::new(&glslc).args(["--target-env=vulkan1.2", "-O", "-Ddiscard=demote"]).args(*defined).args(mac.then_some("-DMETAL")).arg(f).arg("-o").arg(&out).stdout(Stdio::null()).stderr(Stdio::piped()).spawn() { Ok(c) => running.push(c), Err(e) => panic!("The shader {name} has to be compiled, but there is no glslc ({}: {e}). Install the Vulkan SDK (vulkan.lunarg.com) or the package glslc or shaderc.", glslc.display()) }
        }
    }
    for c in running { let o = c.wait_with_output().unwrap(); if !o.status.success() { bad.push(String::from_utf8_lossy(&o.stderr).into_owned()); } } if !bad.is_empty() { panic!("A mistake in the shaders:\n{}", bad.join("\n")); }
    if !mac { for p in fs::read_dir(&to).unwrap().flatten().map(|e| e.path()).filter(|p| kind(p, &["spv"])) { if let Some(b) = tables(&fs::read(&p).unwrap()) { fs::write(&p, b).unwrap(); } } } // all of them: also finished ones that somebody put there
}
/// Tables of fixed numbers ("const float K[3]") are marked NonWritable: "this module does not write to the memory holding the variable" (SPIR-V specification, Decoration). When glslc -O puts a function into its caller it writes
/// the same numbers into the table once more (SPIRV-Tools, AddStoresForVariableInitializers) and keeps the mark, and a driver may do anything with that. Likely the white picture of issue 10. Those writes are taken out. None: nothing to do
fn tables(b: &[u8]) -> Option<Vec<u8>> {
    let w: Vec<u32> = b.chunks_exact(4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).collect(); let (mut all, mut i) = (vec![], 5); while i < w.len() { let n = (w[i] >> 16) as usize; assert!(n > 0 && i + n <= w.len(), "not SPIR-V"); all.push(&w[i..i + n]); i += n; }
    let op = |l: &[u32]| l[0] & 0xFFFF; let fixed: Vec<u32> = all.iter().filter(|l| op(l) == 71 && l[2] == 24).map(|l| l[1]).collect(); // OpDecorate, NonWritable
    let filled: std::collections::HashMap<u32, u32> = all.iter().filter(|l| op(l) == 59 && l.len() == 5 && matches!(l[3], 6 | 7) && fixed.contains(&l[2])).map(|l| (l[2], l[4])).collect(); // OpVariable with its first value, Private or Function
    let again = |l: &[u32]| op(l) == 62 && filled.get(&l[1]) == Some(&l[2]); if !all.iter().any(|l| again(l)) { return None; } // OpStore
    Some(w[..5].iter().chain(all.iter().filter(|l| !again(l)).copied().flatten()).flat_map(|w| w.to_le_bytes()).collect())
}
/// The shaders in Metal's language, by spirv-cross (Homebrew). The numbers of the buffers are the ones of src/metal.m: 0 what is pushed, 1 pictures to read, 2 pictures to write, 3 the world for rays
fn translate(root: &Path) {
    let (from, to) = (root.join("target/spv-metal"), root.join("target/msl")); fs::create_dir_all(&to).unwrap(); let me = when(&root.join("build.rs"));
    let mut running = vec![]; for f in fs::read_dir(&from).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "spv")) {
        let out = to.join(format!("{}.metal", f.file_stem().unwrap().to_str().unwrap())); if when(&out) > when(&f).max(me) { continue; }
        let c = Command::new("spirv-cross").arg(&f).args(["--msl", "--msl-version", "30200", "--msl-argument-buffers", "--msl-argument-buffer-tier", "1", "--msl-discrete-descriptor-set", "0", "--msl-discrete-descriptor-set", "1"]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap_or_else(|e| panic!("The shaders have to be translated for Metal, but there is no spirv-cross ({e}). Install it: brew install spirv-cross")); running.push((f, out, c));
        if running.len() == 8 { for r in running.drain(..) { finish(r); } }
    }
    for r in running { finish(r); }
}
fn finish((f, out, c): (PathBuf, PathBuf, std::process::Child)) {
    let o = c.wait_with_output().unwrap(); assert!(o.status.success(), "{}: {}", f.display(), String::from_utf8_lossy(&o.stderr)); let text = String::from_utf8(o.stdout).unwrap();
    // SPIR-V: OpExecutionMode (16) LocalSize (17) has the size of the groups
    let b = fs::read(&f).unwrap(); let w: Vec<u32> = b.chunks_exact(4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).collect(); let mut i = 5; let mut size = [1; 3]; while i < w.len() { let (n, op) = ((w[i] >> 16) as usize, w[i] & 0xFFFF); if op == 16 && w[i + 2] == 17 { size.copy_from_slice(&w[i + 3..i + 6]); } i += n.max(1); }
    let at = text.rfind(" main0(").expect("no main0"); let end = at + text[at..].find('\n').unwrap(); let mut line = String::new(); let mut seen = [false; 4];
    for (k, part) in text[at..end].split("[[buffer(").enumerate() { if k > 0 { let (_, rest) = part.split_once(')').unwrap(); line.push(')'); line.push_str(rest); } else { line.push_str(part); } if k < text[at..end].matches("[[buffer(").count() { let who = part.rsplit(", ").next().unwrap(); let n = if who.contains("Set0Binding1") { 1 } else if who.contains("Set0Binding2") { 2 } else if who.contains("acceleration_structure") { 3 } else { 0 }; assert!(!seen[n], "{}: two buffers are number {n}", f.display()); seen[n] = true; line.push_str(&format!("[[buffer({n}")); } }
    fs::write(&out, format!("// {} {} {}\n{}{}{}", size[0], size[1], size[2], &text[..at], line, once(&text[..at], &text[end..]))).unwrap();
}
/// Lists of fixed numbers are copied for every pixel in the translation. Those that never hold anything else are read from the list itself
fn once(head: &str, body: &str) -> String {
    let known: Vec<&str> = head.lines().filter(|l| l.starts_with("constant spvUnsafeArray<")).filter_map(|l| l.split_once(" = ")?.0.rsplit_once(' ').map(|p| p.1)).collect(); let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    let mut same: Vec<(&str, &str)> = vec![]; for name in body.lines().filter(|l| l.trim_start().starts_with("spvUnsafeArray<")).filter_map(|l| { let l = l.split_once(" = ").map_or(l.trim_end_matches(';'), |p| p.0); l.rsplit_once(' ').map(|p| p.1) }) {
        let mut from = None; let fits = body.lines().filter(|l| l.contains(name)).all(|l| { let l = l.trim(); if l.starts_with("spvUnsafeArray<") { return true; } if let Some(v) = l.strip_prefix(name).and_then(|l| l.strip_prefix(" = ")) { let v = v.trim_end_matches(';'); let first = *from.get_or_insert(v); return known.contains(&v) && first == v; }
            !l.starts_with(&format!("{name}[")) && l.match_indices(name).all(|(i, _)| word(l[i + name.len()..].chars().next()) || l[i + name.len()..].starts_with('[')) }); if let (true, Some(v)) = (fits, from) { same.push((name, v)); }
    }
    let mut out = String::with_capacity(body.len()); for l in body.split_inclusive('\n') { let t = l.trim(); if same.iter().any(|(n, v)| t == format!("{n} = {v};") || t.starts_with("spvUnsafeArray<") && t.contains(&format!("> {n}"))  && !word(t.split_once(&format!("> {n}")).unwrap().1.chars().next())) { continue; } let mut l = l.to_string(); for (n, v) in &same { l = l.replace(&format!("{n}["), &format!("{v}[")); } out.push_str(&l); } out
}
/// src/metal.m with Apple's own compiler
fn frameworks(root: &Path) {
    let (from, dir) = (root.join("src/metal.m"), PathBuf::from(env::var("OUT_DIR").unwrap())); println!("cargo:rerun-if-changed={}", from.display()); let run = |c: &mut Command| { let s = c.status().expect("Xcode's command line tools are needed"); assert!(s.success(), "metal.m does not compile"); };
    run(Command::new("xcrun").args(["clang", "-c", "-O2", "-fobjc-arc", "-Wall", "-mmacosx-version-min=26.0"]).arg(&from).arg("-o").arg(dir.join("metal.o"))); let lib = dir.join("libdsfmetal.a"); let _ = fs::remove_file(&lib); run(Command::new("xcrun").args(["ar", "rcs"]).arg(&lib).arg(dir.join("metal.o")));
    println!("cargo:rustc-link-search=native={}", dir.display()); println!("cargo:rustc-link-lib=static=dsfmetal"); for f in ["Metal", "MetalFX", "QuartzCore", "AppKit", "Foundation", "CoreGraphics"] { println!("cargo:rustc-link-lib=framework={f}"); }
}
/// For the log (src/origin.rs): the commit, and which files of the engine were changed since. Without git, as in a downloaded zip, that is not known
fn origin(root: &Path) {
    println!("cargo:rerun-if-changed={}", root.join("src").display()); for v in ["GITHUB_ACTIONS", "GITHUB_REPOSITORY"] { println!("cargo:rerun-if-env-changed={v}"); }
    let git = |a: &[&str]| Command::new("git").arg("-C").arg(root).args(a).stderr(Stdio::null()).output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim_end().to_string());
    for l in ["logs/HEAD", "logs/refs/remotes/origin/main"] { if let Some(h) = git(&["rev-parse", "--git-path", l]) { let h = root.join(h); if h.is_file() { println!("cargo:rerun-if-changed={}", h.display()); } } }
    const OURS: &str = "refilewski/redsf"; let (hub, whose) = (env::var("GITHUB_ACTIONS").is_ok(), env::var("GITHUB_REPOSITORY").unwrap_or_default()); let by = if hub { format!("built by GitHub for {whose}") } else { "built on somebody's own computer".into() };
    let what = match git(&["rev-parse", "--short=10", "HEAD"]) {
        None => "UNKNOWN whether the code is the original: source without git".into(),
        Some(c) => {
            let l: Vec<String> = git(&["status", "--porcelain", "--untracked-files=all", "--", "src", "build.rs", "Cargo.toml", "Cargo.lock"]).unwrap_or_default().lines().filter_map(|l| l.get(3..)?.rsplit('/').next().map(|n| n.trim_matches('"').to_string())).collect();
            // published: the commit is in our repository on GitHub, as far as this copy of it knows
            let ours: Vec<String> = git(&["remote", "-v"]).unwrap_or_default().lines().filter_map(|l| { let mut w = l.split_whitespace(); let (n, u) = (w.next()?, w.next()?.to_lowercase()); let u = u.trim_end_matches('/').trim_end_matches(".git"); (u.ends_with(&format!("github.com/{OURS}")) || u.ends_with(&format!("github.com:{OURS}"))).then(|| format!("{n}/")) }).collect();
            let published = hub && whose.to_lowercase() == OURS || git(&["branch", "-r", "--contains", "HEAD"]).unwrap_or_default().lines().any(|b| ours.iter().any(|o| b.trim().starts_with(o.as_str())));
            if !l.is_empty() { format!("MODIFIED code: commit {c}{}, {} files changed since: {}{}", if published { "" } else { " (not published in Refilewski/ReDSF)" }, l.len(), l[..l.len().min(12)].join(", "), if l.len() > 12 { " ..." } else { "" }) } else if published { format!("the ORIGINAL code, unchanged: commit {c} of Refilewski/ReDSF") } else { format!("MODIFIED code or not published yet: commit {c} is not in Refilewski/ReDSF") }
        }
    };
    println!("cargo:rustc-env=DSF_BUILT={}", format!("{what}; {by}").replace(['\n', '\r'], " "));
}
/// A second Lua, 5.1 with float numbers, for the game's own compiled scripts (src/missions/lua.rs says why). Every name gets a prefix: the mods have a Lua of their own in the same program
fn mission_lua(root: &Path) {
    let src = root.join("../lib/lua/src");
    println!("cargo:rerun-if-changed={}", src.display());
    let mut build = cc::Build::new();
    build.include(&src).include(root.join("src/missions"));
    if env::var("CARGO_CFG_TARGET_ENV").unwrap()=="msvc" { build.flag("/FIprefix.h"); }
    else { build.flag("-include").flag("prefix.h"); }
    println!("cargo:rerun-if-changed=src/missions/prefix.h");
    println!("cargo:rerun-if-changed=src/missions/bridge.c");
    build.file(root.join("src/missions/bridge.c"));
    for name in "lapi lauxlib lbaselib lcode ldblib ldebug ldo ldump lfunc lgc llex lmathlib lmem loadlib lobject lopcodes lparser lstate lstring lstrlib ltable ltablib ltm lundump lvm lzio".split_whitespace() {
        build.file(src.join(format!("{name}.c")));
    }
    build.compile("redsf_mission_lua51");
}
fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()); println!("cargo:rerun-if-changed=build.rs"); mission_lua(&root); origin(&root); shaders(&root); println!("cargo:rustc-check-cfg=cfg(metal)"); if metal() { println!("cargo:rustc-cfg=metal"); translate(&root); frameworks(&root); }
    // DLSS: NVIDIA's library, not in the repository; without it that part is left out (src/dlss.rs)
    println!("cargo:rustc-check-cfg=cfg(ngx)"); let sdk = root.join("nr/sdk"); println!("cargo:rerun-if-changed={}", sdk.display()); if env::var("TARGET").unwrap() == "x86_64-pc-windows-msvc" && sdk.join("nvsdk_ngx_s.lib").is_file() { println!("cargo:rustc-cfg=ngx"); println!("cargo:rustc-link-search=native={}", sdk.display()); }
    // build.ps1 makes this file from ../../docs/icon.ico; without it the program is built without an icon
    if env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" { let f = root.join("target/dsf.res"); println!("cargo:rerun-if-changed={}", f.display()); if f.is_file() { println!("cargo:rustc-link-arg-bin=ReDSF={}", f.display()); } }
}
