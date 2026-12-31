"""Writes src/vk.rs: the part of the Vulkan API the engine uses, taken from the official headers of the Vulkan SDK (Khronos, Apache-2.0 OR MIT).

    python vk.py [SDK folder]      after using a new Vk..., VK_... or vk... name in src/
"""
import re, sys
from pathlib import Path
from xml.etree import ElementTree

HERE = Path(__file__).resolve().parent
SDK = Path(sys.argv[1] if len(sys.argv) > 1 else max((Path.home() / "VulkanSDK").glob("*.*")))
h = "\n".join((SDK / "Include/vulkan" / f).read_text(encoding="utf-8") for f in ("vk_platform.h", "vulkan_core.h", "vulkan_win32.h", "vulkan_wayland.h", "vulkan_xlib.h", "vulkan_xcb.h", "vulkan_metal.h", "vulkan_android.h"))
h = re.sub(r"/\*.*?\*/|//[^\n]*", "", h, flags=re.S)
stype = {}
for t in ElementTree.parse(SDK / "share/vulkan/registry/vk.xml").iter("type"):
    for m in t.findall("member"):
        if m.get("values") and m.findtext("name") == "sType": stype[t.get("name")] = m.get("values")

structs = {m[2]: (m[1], m[3]) for m in re.finditer(r"typedef (struct|union) (\w+) \{(.*?)\} \2;", h, re.S)}
alias = {m[2]: m[1] for m in re.finditer(r"typedef (Vk\w+) (Vk\w+);", h)}
flags = {m[2]: m[1] for m in re.finditer(r"typedef (VkFlags(?:64)?) (Vk\w+);", h)}
enums = {m[1] for m in re.finditer(r"typedef enum (?:VKAPI_NODISCARD )?(\w+) \{", h)}
handles = dict([(m[1], "usize") for m in re.finditer(r"VK_DEFINE_HANDLE\((\w+)\)", h)] + [(m[1], "u64") for m in re.finditer(r"VK_DEFINE_NON_DISPATCHABLE_HANDLE\((\w+)\)", h)])
const = {}
for m in re.finditer(r"^\s*(VK_\w+) = (-?\w+),?$", h, re.M): const[m[1]] = ("i32", m[2])
for m in re.finditer(r"static const (\w+) (VK_\w+) = (\w+);", h): const[m[2]] = ("u64", m[3])
for m in re.finditer(r"^#define (VK_\w+)\s+(\(~0U(?:LL)?\)|\(~1U\)|\d+U?|\w+\.\w+f|\"[^\"]*\"|VK_\w+)\s*$", h, re.M): const.setdefault(m[1], (None, m[2]))
funcs = {m[2]: (m[1], m[3]) for m in re.finditer(r"typedef (\w+) \(VKAPI_PTR \*PFN_(vk\w+)\)\((.*?)\);", h, re.S)}
BASE = {"void": "c_void", "char": "c_char", "float": "f32", "double": "f64", "int": "i32", "int32_t": "i32", "int64_t": "i64", "uint8_t": "u8", "uint16_t": "u16", "uint32_t": "u32", "uint64_t": "u64", "size_t": "usize",
        "VkBool32": "u32", "VkFlags": "u32", "VkFlags64": "u64", "VkDeviceSize": "u64", "VkDeviceAddress": "u64", "VkSampleMask": "u32", "HINSTANCE": "*mut c_void", "HWND": "*mut c_void", "HANDLE": "*mut c_void", "LPCWSTR": "*const u16",
        "Display": "c_void", "Window": "std::ffi::c_ulong", "wl_display": "c_void", "wl_surface": "c_void", "xcb_connection_t": "c_void", "xcb_window_t": "u32", "CAMetalLayer": "c_void", "ANativeWindow": "c_void"}

want, done, out = [], set(), []


def number(n):
    kind, v = const[n]
    if v in const: return number(v)
    if v.startswith('"'): return "&CStr", "c" + v
    if "~0ULL" in v: return "u64", "!0"
    if "~" in v: return "u32", "!0" if "0U" in v else "!1"
    if v.endswith("f"): return "f32", v[:-1]
    if kind is None: return "u32", v.rstrip("U")
    v = re.sub(r"U?LL$", "", v)
    if kind == "i32" and v.startswith("0x"): return "i32", str(int(v, 16)) if int(v, 16) < 2**31 else str(int(v, 16) - 2**32)
    return kind, v


def rust(t):
    t = " ".join(t.replace("struct ", "").replace("*", " * ").split()); stars = t.count("*"); first = t.split("*")[0]; mut = "const" not in first; name = first.replace("const", "").strip()
    if name in BASE: r = BASE[name]
    elif name.startswith("PFN_"): r = "*const c_void"
    else:
        want.append(name); r = name
    inner = t.split("*")[1:-1] if stars > 1 else []
    for k in range(stars): r = ("*mut " if (mut if k == 0 else "const" not in inner[k - 1]) else "*const ") + r
    return r


def member(line):
    line = " ".join(line.split()); m = re.match(r"(.*?)(\w+)((?:\[\w+\])*)(?::\s*(\d+))?$", line); t = rust(m[1])
    for n in reversed(re.findall(r"\[(\w+)\]", m[3])): t = f"[{t}; {n if n.isdigit() else number(n)[1]}]"
    name = {"type": "type_"}.get(m[2], m[2]); return name, t, m[4]


def emit(n):
    if n in done: return
    done.add(n)
    if n in const: k, v = number(n); out.append((0, f"pub const {n}: {k} = {v};"))
    elif n in flags: out.append((1, f"pub type {n} = {BASE[flags[n]]};"))
    elif n in alias: want.append(alias[n]); out.append((1, f"pub type {n} = {alias[n]};"))
    elif n in enums: out.append((1, f"pub type {n} = i32;"))
    elif n in handles: out.append((1, f"pub type {n} = {handles[n]};"))
    elif n in structs:
        kind, body = structs[n]; f = [member(x) for x in body.split(";") if x.strip()]
        if any(x[2] for x in f):  # bit fields: always pairs of 24 + 8 bits here
            g = []; [g.append((a[0] + "_" + b[0], "u32", None)) for a, b in zip(f, f[1:]) if a[2] == "24" and b[2] == "8"]; f = [x for x in f if x[2] is None][:1] + g + [x for x in f if x[2] is None][1:]
        s = f"sType: {stype[n]}, " if n in stype else ""
        if s: want.append(stype[n])
        out.append((2, f"#[repr(C)] #[derive(Clone, Copy)] pub {kind} {n} {{ {', '.join(f'pub {a}: {b}' for a, b, _ in f)} }}\nimpl Default for {n} {{ fn default() -> Self {{ {n} {{ {s}..unsafe {{ std::mem::zeroed() }} }} }} }}" if s else
                    f"#[repr(C)] #[derive(Clone, Copy)] pub {kind} {n} {{ {', '.join(f'pub {a}: {b}' for a, b, _ in f)} }}\nimpl Default for {n} {{ fn default() -> Self {{ unsafe {{ std::mem::zeroed() }} }} }}"))
    elif n in funcs or n == "vkGetInstanceProcAddr": pass
    else: sys.exit(f"No {n} in the headers")


text = re.sub(r'"[^"\n]*"|//.*', "", "\n".join(p.read_text(encoding="utf-8") for p in sorted((HERE / "src").rglob("*.rs")) if p.name != "vk.rs")); used = sorted(set(re.findall(r"\b(?:Vk[A-Z]\w+|VK_\w+|vk[A-Z]\w+)\b", text)))
tables = {"Instance": [], "Device": []}
for n in used:
    if n in ("vkGetInstanceProcAddr", "vkCreateInstance", "vkGetDeviceProcAddr"): continue
    if n.startswith("vk") and n in funcs:
        ret, args = funcs[n]; a = [member(x) for x in args.split(",")]; device = a[0][1] in ("VkDevice", "VkQueue", "VkCommandBuffer")
        a = [(x, re.sub(r"^\[(.*); \d+\]$", r"*const \1", t)) for x, t, _ in a]
        tables["Device" if device else "Instance"].append(f"    {n}({', '.join(f'{x}: {t}' for x, t in a)})" + ("" if ret == "void" else f" -> {rust(ret)}") + ";")
    elif not n.startswith("vk"): want.append(n)
while want: emit(want.pop())
out.sort()
(HERE / "src/vk.rs").write_text("//! Written by vk.py from the official Vulkan headers (Khronos Group, Apache-2.0 OR MIT). Do not edit.\n#![allow(non_snake_case, non_camel_case_types, clippy::too_many_arguments, clippy::missing_safety_doc, clippy::upper_case_acronyms, clippy::not_unsafe_ptr_arg_deref)] // the last one: every call of Vulkan takes pointers, and the callers in this program answer for them\nuse std::ffi::{c_char, c_void, CStr};\n\n" + "\n".join(x for _, x in out) + """

macro_rules! table { ($t:ident: $($n:ident($($a:ident: $k:ty),*) $(-> $r:ty)?;)*) => {
    pub struct $t { $($n: unsafe extern "system" fn($($k),*) $(-> $r)?),* }
    impl $t {
        /// The first name that the driver does not have is the error
        pub fn load(get: &dyn Fn(&CStr) -> *const c_void) -> Result<$t, String> {
            // SAFETY: the pointers come from the Vulkan loader under these names, the signatures from the official headers
            Ok($t { $($n: { let f = get(unsafe { CStr::from_bytes_with_nul_unchecked(concat!(stringify!($n), "\\0").as_bytes()) }); if f.is_null() { return Err(concat!("The graphics driver has no ", stringify!($n)).into()); } unsafe { std::mem::transmute::<*const c_void, unsafe extern "system" fn($($k),*) $(-> $r)?>(f) } }),* })
        }
        $(pub fn $n(&self, $($a: $k),*) $(-> $r)? { unsafe { (self.$n)($($a),*) } })*
    }
} }
""" + "\n".join(f"table! {{ {t}:\n" + "\n".join(f) + "\n}" for t, f in tables.items()) + "\n", encoding="utf-8", newline="\n")
print(f"src/vk.rs: {len(out)} names, {sum(map(len, tables.values()))} functions")
