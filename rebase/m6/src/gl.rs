//! OpenGL 3.3 core: the functions the engine uses, loaded at start.
#![allow(non_snake_case, clippy::too_many_arguments)]
use std::{ffi::{c_char, c_void, CString}, sync::OnceLock};

macro_rules! gl { ($($n:ident($($a:ident: $t:ty),*) $(-> $r:ty)?;)*) => {
    pub struct Gl { $($n: unsafe extern "system" fn($($t),*) $(-> $r)?),* }
    impl Gl {
        fn load(get: &dyn Fn(&str) -> *const c_void) -> Result<Gl, String> {
            // SAFETY: the pointers come from the driver under the names and with the signatures of the OpenGL specification
            Ok(Gl { $($n: { let f = get(concat!("gl", stringify!($n))); if f.is_null() { return Err(concat!("The graphics driver has no gl", stringify!($n)).into()); } unsafe { std::mem::transmute::<*const c_void, unsafe extern "system" fn($($t),*) $(-> $r)?>(f) } }),* })
        }
        $(pub fn $n(&self, $($a: $t),*) $(-> $r)? { unsafe { (self.$n)($($a),*) } })*
    }
} }
gl! {
    ActiveTexture(u: u32); AttachShader(p: u32, s: u32); BindBuffer(t: u32, b: u32); BindFramebuffer(t: u32, f: u32); BindRenderbuffer(t: u32, r: u32); BindTexture(t: u32, x: u32); BindVertexArray(v: u32);
    BlendFunc(s: u32, d: u32); BlitFramebuffer(a: i32, b: i32, c: i32, d: i32, e: i32, f: i32, g: i32, h: i32, m: u32, q: u32); BufferData(t: u32, n: isize, p: *const c_void, u: u32); BufferSubData(t: u32, o: isize, n: isize, p: *const c_void);
    CheckFramebufferStatus(t: u32) -> u32; Clear(m: u32); ClearColor(r: f32, g: f32, b: f32, a: f32); CompileShader(s: u32); CompressedTexImage2D(t: u32, l: i32, f: u32, w: i32, h: i32, b: i32, n: i32, p: *const c_void);
    CreateProgram() -> u32; CreateShader(k: u32) -> u32; CullFace(m: u32); DeleteBuffers(n: i32, p: *const u32); DeleteFramebuffers(n: i32, p: *const u32); DeleteRenderbuffers(n: i32, p: *const u32); DeleteTextures(n: i32, p: *const u32); DeleteVertexArrays(n: i32, p: *const u32);
    DepthMask(b: u8); Disable(c: u32); DrawArrays(m: u32, f: i32, n: i32); DrawArraysInstanced(m: u32, f: i32, n: i32, k: i32); DrawElements(m: u32, n: i32, t: u32, p: *const c_void); Enable(c: u32); EnableVertexAttribArray(i: u32);
    FramebufferRenderbuffer(t: u32, a: u32, k: u32, r: u32); FramebufferTexture2D(t: u32, a: u32, k: u32, x: u32, l: i32); GenBuffers(n: i32, p: *mut u32); GenFramebuffers(n: i32, p: *mut u32); GenRenderbuffers(n: i32, p: *mut u32);
    GenTextures(n: i32, p: *mut u32); GenVertexArrays(n: i32, p: *mut u32); GenerateMipmap(t: u32); GetActiveUniform(p: u32, i: u32, n: i32, l: *mut i32, s: *mut i32, t: *mut u32, c: *mut c_char); GetError() -> u32;
    GetProgramInfoLog(p: u32, n: i32, l: *mut i32, c: *mut c_char); GetProgramiv(p: u32, k: u32, v: *mut i32); GetShaderInfoLog(s: u32, n: i32, l: *mut i32, c: *mut c_char); GetShaderiv(s: u32, k: u32, v: *mut i32); GetString(n: u32) -> *const c_char;
    GetUniformLocation(p: u32, n: *const c_char) -> i32; LinkProgram(p: u32); PixelStorei(k: u32, v: i32); ReadBuffer(m: u32); ReadPixels(x: i32, y: i32, w: i32, h: i32, f: u32, t: u32, p: *mut c_void);
    RenderbufferStorageMultisample(t: u32, s: i32, f: u32, w: i32, h: i32); ShaderSource(s: u32, n: i32, p: *const *const c_char, l: *const i32); TexImage2D(t: u32, l: i32, i: i32, w: i32, h: i32, b: i32, f: u32, k: u32, p: *const c_void);
    TexImage3D(t: u32, l: i32, i: i32, w: i32, h: i32, d: i32, b: i32, f: u32, k: u32, p: *const c_void); TexParameterf(t: u32, k: u32, v: f32); TexParameteri(t: u32, k: u32, v: i32); TexSubImage2D(t: u32, l: i32, x: i32, y: i32, w: i32, h: i32, f: u32, k: u32, p: *const c_void);
    Uniform1f(l: i32, a: f32); Uniform1i(l: i32, a: i32); Uniform2f(l: i32, a: f32, b: f32); Uniform2fv(l: i32, n: i32, p: *const f32); Uniform3f(l: i32, a: f32, b: f32, c: f32); Uniform4f(l: i32, a: f32, b: f32, c: f32, d: f32);
    UniformMatrix4fv(l: i32, n: i32, t: u8, p: *const f32); UseProgram(p: u32); VertexAttribDivisor(i: u32, d: u32); VertexAttribPointer(i: u32, n: i32, t: u32, k: u8, s: i32, p: *const c_void); Viewport(x: i32, y: i32, w: i32, h: i32);
}

pub const TRIANGLES: u32 = 4; pub const TRIANGLE_STRIP: u32 = 5; pub const ONE: u32 = 1; pub const SRC_ALPHA: u32 = 0x302; pub const ONE_MINUS_SRC_ALPHA: u32 = 0x303;
pub const DEPTH_BUFFER_BIT: u32 = 0x100; pub const COLOR_BUFFER_BIT: u32 = 0x4000; pub const BACK: u32 = 0x405; pub const CULL_FACE: u32 = 0xB44; pub const DEPTH_TEST: u32 = 0xB71; pub const BLEND: u32 = 0xBE2; pub const MULTISAMPLE: u32 = 0x809D;
pub const UNPACK_ALIGNMENT: u32 = 0xCF5; pub const TEXTURE_2D: u32 = 0xDE1; pub const TEXTURE_3D: u32 = 0x806F; pub const BYTE: u32 = 0x1400; pub const UNSIGNED_BYTE: u32 = 0x1401; pub const UNSIGNED_SHORT: u32 = 0x1403; pub const UNSIGNED_INT: u32 = 0x1405;
pub const FLOAT: u32 = 0x1406; pub const HALF_FLOAT: u32 = 0x140B; pub const DEPTH_COMPONENT24: u32 = 0x81A6; pub const RED: u32 = 0x1903; pub const RGB: u32 = 0x1907; pub const RGBA: u32 = 0x1908; pub const RENDERER: u32 = 0x1F01; pub const VERSION: u32 = 0x1F02;
pub const NEAREST: i32 = 0x2600; pub const LINEAR: i32 = 0x2601; pub const LINEAR_MIPMAP_NEAREST: i32 = 0x2701; pub const LINEAR_MIPMAP_LINEAR: i32 = 0x2703; pub const TEXTURE_MAG_FILTER: u32 = 0x2800; pub const TEXTURE_MIN_FILTER: u32 = 0x2801;
pub const TEXTURE_WRAP_S: u32 = 0x2802; pub const TEXTURE_WRAP_T: u32 = 0x2803; pub const TEXTURE_WRAP_R: u32 = 0x8072; pub const CLAMP_TO_EDGE: i32 = 0x812F; pub const TEXTURE_MAX_LEVEL: u32 = 0x813D; pub const TEXTURE_MAX_ANISOTROPY: u32 = 0x84FE;
pub const RGB8: i32 = 0x8051; pub const RGBA8: i32 = 0x8058; pub const R8: i32 = 0x8229; pub const RGBA16F: u32 = 0x881A; pub const SRGB8_ALPHA8: i32 = 0x8C43; pub const TEXTURE0: u32 = 0x84C0; pub const ARRAY_BUFFER: u32 = 0x8892; pub const ELEMENT_ARRAY_BUFFER: u32 = 0x8893;
pub const STATIC_DRAW: u32 = 0x88E4; pub const DYNAMIC_DRAW: u32 = 0x88E8; pub const FRAGMENT_SHADER: u32 = 0x8B30; pub const VERTEX_SHADER: u32 = 0x8B31; pub const COMPILE_STATUS: u32 = 0x8B81; pub const LINK_STATUS: u32 = 0x8B82; pub const ACTIVE_UNIFORMS: u32 = 0x8B86;
pub const READ_FRAMEBUFFER: u32 = 0x8CA8; pub const DRAW_FRAMEBUFFER: u32 = 0x8CA9; pub const FRAMEBUFFER: u32 = 0x8D40; pub const RENDERBUFFER: u32 = 0x8D41; pub const COLOR_ATTACHMENT0: u32 = 0x8CE0; pub const DEPTH_ATTACHMENT: u32 = 0x8D00; pub const FRAMEBUFFER_COMPLETE: u32 = 0x8CD5;
pub const DXT1: u32 = 0x83F1; pub const DXT5: u32 = 0x83F3; pub const DXT1_SRGB: u32 = 0x8C4D; pub const DXT5_SRGB: u32 = 0x8C4F;

static GL: OnceLock<Gl> = OnceLock::new();
pub fn load(get: &dyn Fn(&str) -> *const c_void) -> Result<(), String> { let g = Gl::load(get)?; let _ = GL.set(g); Ok(()) }
/// Panics when used before `load`
pub fn gl() -> &'static Gl { GL.get().expect("OpenGL is not loaded") }

pub fn make(gen: fn(&Gl, i32, *mut u32)) -> u32 { let mut x = 0; gen(gl(), 1, &mut x); x }
pub fn about(what: u32) -> String { let p = gl().GetString(what); if p.is_null() { String::new() } else { unsafe { std::ffi::CStr::from_ptr(p) }.to_string_lossy().into() } }

/// Compiled shaders and the places of their variables. A variable the compiler left out is quietly skipped, as in WebGL.
pub struct Program { p: u32, u: Vec<(String, i32)> }
impl Program {
    pub fn new(vs: &str, fs: &str) -> Result<Program, String> {
        let g = gl(); let p = g.CreateProgram();
        let log = |n: &dyn Fn(i32, *mut i32, *mut c_char)| { let mut b = vec![0u8; 4096]; let mut l = 0; n(4096, &mut l, b.as_mut_ptr().cast()); String::from_utf8_lossy(&b[..l as usize]).into_owned() };
        for (kind, src) in [(VERTEX_SHADER, vs), (FRAGMENT_SHADER, fs)] {
            let s = g.CreateShader(kind); let src = CString::new(format!("#version 330 core\n{src}")).map_err(|e| e.to_string())?; let mut ok = 0;
            g.ShaderSource(s, 1, &src.as_ptr(), std::ptr::null()); g.CompileShader(s); g.GetShaderiv(s, COMPILE_STATUS, &mut ok);
            if ok == 0 { return Err(format!("Shader: {}\n{}", log(&|n, l, c| g.GetShaderInfoLog(s, n, l, c)), src.to_string_lossy())); }
            g.AttachShader(p, s);
        }
        let (mut ok, mut n) = (0, 0); g.LinkProgram(p); g.GetProgramiv(p, LINK_STATUS, &mut ok);
        if ok == 0 { return Err(format!("Shader: {}", log(&|n, l, c| g.GetProgramInfoLog(p, n, l, c)))); }
        g.GetProgramiv(p, ACTIVE_UNIFORMS, &mut n);
        let u = (0..n as u32).map(|i| {
            let (mut b, mut l, mut s, mut t) = ([0u8; 64], 0, 0, 0); g.GetActiveUniform(p, i, 64, &mut l, &mut s, &mut t, b.as_mut_ptr().cast());
            (String::from_utf8_lossy(&b[..l as usize]).trim_end_matches("[0]").to_string(), g.GetUniformLocation(p, b.as_ptr().cast()))
        }).collect();
        Ok(Program { p, u })
    }
    pub fn on(&self) -> &Program { gl().UseProgram(self.p); self }
    fn at(&self, n: &str) -> i32 { self.u.iter().find(|q| q.0 == n).map_or(-1, |q| q.1) }
    pub fn i(&self, n: &str, v: i32) { gl().Uniform1i(self.at(n), v); }
    pub fn b(&self, n: &str, v: bool) { self.i(n, v as i32); }
    pub fn f(&self, n: &str, v: f64) { gl().Uniform1f(self.at(n), v as f32); }
    pub fn v2(&self, n: &str, v: [f64; 2]) { gl().Uniform2f(self.at(n), v[0] as f32, v[1] as f32); }
    pub fn v3(&self, n: &str, v: [f64; 3]) { gl().Uniform3f(self.at(n), v[0] as f32, v[1] as f32, v[2] as f32); }
    pub fn v4(&self, n: &str, v: [f64; 4]) { gl().Uniform4f(self.at(n), v[0] as f32, v[1] as f32, v[2] as f32, v[3] as f32); }
    pub fn m4(&self, n: &str, v: &[f64; 16]) { let v = v.map(|x| x as f32); gl().UniformMatrix4fv(self.at(n), 1, 0, v.as_ptr()); }
    pub fn pairs(&self, n: &str, v: &[[f32; 2]]) { gl().Uniform2fv(self.at(n), v.len() as i32, v.as_ptr().cast()); }
    /// Puts a 2D texture in the unit and tells the program about it
    pub fn tex(&self, unit: u32, n: &str, t: u32) { gl().ActiveTexture(TEXTURE0 + unit); gl().BindTexture(TEXTURE_2D, t); self.i(n, unit as i32); }
}

pub fn param(t: u32, k: u32, v: i32) { gl().TexParameteri(t, k, v); }
pub fn clamp_edges(t: u32) { for k in [TEXTURE_WRAP_S, TEXTURE_WRAP_T] { param(t, k, CLAMP_TO_EDGE); } }
/// A new RGBA texture with mipmaps, left bound
pub fn picture(w: usize, h: usize, px: &[u8], inner: i32) -> u32 {
    assert_eq!(px.len(), w * h * 4); let g = gl(); let t = make(Gl::GenTextures);
    g.BindTexture(TEXTURE_2D, t); g.PixelStorei(UNPACK_ALIGNMENT, 1); g.TexImage2D(TEXTURE_2D, 0, inner, w as i32, h as i32, 0, RGBA, UNSIGNED_BYTE, px.as_ptr().cast());
    g.GenerateMipmap(TEXTURE_2D); param(TEXTURE_2D, TEXTURE_MIN_FILTER, LINEAR_MIPMAP_LINEAR); t
}
/// Vertex array from one buffer: (numbers, type, normalised, offset) of each attribute
pub fn mesh(data: &[u8], size: usize, usage: u32, stride: i32, parts: &[(i32, u32, bool, usize)]) -> (u32, u32) {
    let g = gl(); let (v, b) = (make(Gl::GenVertexArrays), make(Gl::GenBuffers));
    g.BindVertexArray(v); g.BindBuffer(ARRAY_BUFFER, b); g.BufferData(ARRAY_BUFFER, size as isize, if data.is_empty() { std::ptr::null() } else { data.as_ptr().cast() }, usage);
    for (i, &(n, t, norm, o)) in parts.iter().enumerate() { g.EnableVertexAttribArray(i as u32); g.VertexAttribPointer(i as u32, n, t, norm as u8, stride, o as *const c_void); }
    (v, b)
}
pub fn floats(v: &[f32]) -> &[u8] { unsafe { std::slice::from_raw_parts(v.as_ptr().cast(), std::mem::size_of_val(v)) } }
