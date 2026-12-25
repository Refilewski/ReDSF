//! A piece of the city from san_francisco.dngc. From m1/viewer/cityworld.js, shaders unchanged. Material formulas written from how the game's GPU programs
//! behave; "ClearDay" light constants from driversf-forza (MIT), research/paint-re.md. The reach of the fog is mine.
//! The world is right-handed (mirrored, the shop signs would read backwards).
use crate::{data::Data, gl::*, math::*};
use std::{collections::HashMap, ffi::c_void, sync::{atomic::{AtomicUsize, Ordering}, Mutex}};

const VS: &str = "
layout(location=0) in vec3 pos; layout(location=1) in vec4 uv; layout(location=2) in vec2 uv3;
layout(location=3) in vec4 nrm; layout(location=4) in vec4 light;
uniform mat4 vp; uniform vec3 camRight, camUp; uniform vec2 cell; uniform bool leaf, atlas; uniform float push;
out vec3 P,N; out vec4 T; out vec2 T3,M; out vec4 L; out float H; flat out vec2 tile;
void main(){
  P=pos; T=uv; T3=uv3; N=nrm.xyz; H=nrm.w; L=light; tile=vec2(0.);
  if(leaf) P+=uv.w*(cos(uv.z)*camRight+sin(uv.z)*camUp);   // leaf turned towards the camera
  if(atlas) tile=(floor(light.zw*255.+.5))/32.+1./512.;
  M=(P.xz-cell+8.)/528.;                                    // light map of the cell seen from above, 1 texel = 1 m
  gl_Position=vp*vec4(P,1.); gl_Position.z-=push*gl_Position.w;
}";
const FS: &str = "
in vec3 P,N; in vec4 T; in vec2 T3,M; in vec4 L; in float H; flat in vec2 tile; out vec4 o;
uniform vec3 eye; uniform sampler2D diffuse,diffuse2,lines,marks,detail,lightMap;
uniform bool leaf,atlas,hasDiffuse,hasBlend,hasLines,hasMarks,hasDetail,worldDetail,twoSided,blend,fog;
uniform int source; uniform float alphaRef; uniform vec4 detailUv; uniform vec3 tint,spec,flat_; uniform vec2 fade;
const vec3 SUN=vec3(3.,2.923,2.554), SPEC=vec3(3.,2.93,2.26);
const vec3 SUNDIR=normalize(vec3(.25,.76,-.6)), AMBDIR=normalize(vec3(.25,.76,.6)), SPECDIR=normalize(vec3(.384,.768,-.512));
void main(){
  vec4 t=vec4(flat_,1.);
  if(atlas){                         // tile of 128 px with an 8 px border, repeated inside
    vec2 d=T.xy*112./4096.;
    t=textureGrad(diffuse,fract(T.xy)*112./4096.+tile,dFdx(d),dFdy(d));
  } else if(hasDiffuse) t=texture(diffuse,T.xy);
  if(alphaRef>=0. && t.a<alphaRef) discard;
  if(hasBlend) t=mix(t,texture(diffuse2,T3),L.z);
  float gloss=t.a;
  if(hasMarks) t.rgb*=texture(marks,T.zw).rgb*4.;
  if(hasLines){ vec3 l=texture(lines,T3).rgb; t.rgb=mix(t.rgb,l.r*tint,l.b); gloss=mix(gloss,l.g,l.b); }
  vec3 n=normalize(N+vec3(0.,1e-4,0.)); if(twoSided && !gl_FrontFacing) n=-n;
  float amb=1., sun=1., nl=max(dot(n,SUNDIR),0.);
  if(source==0){ amb=L.x; sun=L.y; }                                             // baked into the vertices
  else if(source==1){ vec4 m=texture(lightMap,T.zw); amb=m.g; sun=m.a; }         // baked onto the walls
  else if(source==2){ vec2 m=texture(lightMap,M).rg; amb=m.r; sun=min(m.g*2.,1.)*nl; }  // projected from above
  else if(source==3){ vec2 m=texture(lightMap,leaf?M:T3).rg; amb=m.r; sun=min(m.g*2.,1.)*nl; }
  else if(source==5) sun=nl;                                                     // flyovers and far terrain, no map
  if(leaf) sun=min(texture(lightMap,M).g*2.,1.)*clamp(dot(n,SUNDIR)*.5+.4,0.,1.)*H;
  vec3 light=amb*(vec3(.147,.170,.2)*dot(n,AMBDIR)+vec3(.454,.517,.6))+sun*SUN;
  vec3 E=normalize(eye-P), c=light*t.rgb;
  if(source==4) c=t.rgb;
  else if(spec.x>0.){ float r=max(dot(reflect(-SPECDIR,n),E),1e-4); c+=gloss*sun*SPEC*(pow(r,spec.x)+spec.y*pow(r,spec.z)); }
  if(hasDetail){
    float g=texture(detail,(worldDetail?P.xz:T.xy)*detailUv.xy).g;
    if(atlas) g=mix(g,.5,clamp(t.a*2.-.5,0.,1.));
    c*=2.*g;
  }
  float far=length(eye-P);
  if(fog) c=mix(c,vec3(.646,.767,1.)*vec3(1.05,1.,.86),.85*smoothstep(60.,1900.,far));
  float a=1.;
  if(blend) a=t.a*(fade.y>0.?1.-smoothstep(fade.x,fade.y,far):1.);
  o=vec4(min(c,6.)*a,a);
}";

struct Cell { min: [f64; 2], near: bool, top: Option<u32>, walls: Option<u32> }
struct Material { tex: [Option<u32>; 5], light: i32, leaf: bool, atlas: bool, blend: bool, alpha_ref: f64, detail_uv: [f64; 4], tint: V3, spec: V3, fade: [f64; 2], zbias: bool }
struct Draw { cell: usize, material: usize, first: usize, count: i32, near: bool, min: V3, max: V3 }
const SLOTS: [(&str, &str); 5] = [("diffuse", "hasDiffuse"), ("diffuse2", "hasBlend"), ("lines", "hasLines"), ("marks", "hasMarks"), ("detail", "hasDetail")];

/// Light map of the city under the car
#[derive(Clone, Copy)]
pub struct Light { pub tex: u32, pub cell: [f64; 2] }
pub struct City { prog: Program, vao: u32, white: u32, cells: Vec<Cell>, materials: Vec<Material>, draws: Vec<Draw>, pub about: String }

/// Texture from a DDS file; None: not DXT1 or DXT5
fn dds(b: &[u8], srgb: bool) -> Option<u32> {
    let at = |o: usize| Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?)); let (mut h, mut w, mips) = (at(12)? as i32, at(16)? as i32, at(28)?.max(1));
    let (format, block) = match (&b[84..88], srgb) { (b"DXT1", true) => (DXT1_SRGB, 8), (b"DXT1", _) => (DXT1, 8), (b"DXT5", true) => (DXT5_SRGB, 16), (b"DXT5", _) => (DXT5, 16), _ => return None };
    let g = gl(); let t = make(Gl::GenTextures); g.BindTexture(TEXTURE_2D, t); let (mut off, mut level) = (128, 0);
    while level < mips as i32 {
        let size = ((w + 3) / 4 * ((h + 3) / 4)) as usize * block; let Some(data) = b.get(off..off + size) else { break };
        g.CompressedTexImage2D(TEXTURE_2D, level, format, w, h, 0, size as i32, data.as_ptr().cast()); off += size; w = (w >> 1).max(1); h = (h >> 1).max(1); level += 1;
    }
    param(TEXTURE_2D, TEXTURE_MAX_LEVEL, level - 1); param(TEXTURE_2D, TEXTURE_MIN_FILTER, LINEAR_MIPMAP_LINEAR); g.TexParameterf(TEXTURE_2D, TEXTURE_MAX_ANISOTROPY, 8.); Some(t)
}
fn thousands(n: usize) -> String { let s = n.to_string(); s.bytes().enumerate().flat_map(|(i, c)| (i > 0 && (s.len() - i) % 3 == 0).then_some(',').into_iter().chain([c as char])).collect() }

impl City {
    pub fn load(data: &Data) -> Result<City, String> {
        let j = data.json("city/city.json")?; let bin = data.bytes("city/city.bin")?; let g = gl(); let split = j["vertices"].f() as usize * 32; if bin.len() < split { return Err("city.bin is too short. Run export_city.py".into()); }
        let (vao, _) = mesh(&bin[..split], split, STATIC_DRAW, 32, &[(3, FLOAT, false, 0), (4, HALF_FLOAT, false, 12), (2, HALF_FLOAT, false, 20), (4, BYTE, true, 24), (4, UNSIGNED_BYTE, true, 28)]);
        g.BindBuffer(ELEMENT_ARRAY_BUFFER, make(Gl::GenBuffers)); g.BufferData(ELEMENT_ARRAY_BUFFER, (bin.len() - split) as isize, bin[split..].as_ptr().cast(), STATIC_DRAW); g.BindVertexArray(0);

        let mut want: Vec<(&str, bool)> = vec![]; let mut add = |f, srgb| match want.iter_mut().find(|q| q.0 == f) { Some(q) => q.1 = srgb, None => want.push((f, srgb)) }; // file, is it a picture in sRGB
        for (_, m) in j["materials"].obj() { for (k, f) in m["tex"].obj() { add(f.str(), k.starts_with("diffuse")); } }
        for c in j["cells"].arr() { for k in ["top", "walls"] { if !c[k].str().is_empty() { add(c[k].str(), false); } } }
        let (next, files) = (AtomicUsize::new(0), Mutex::new(vec![])); // read on several threads, sent to the graphics card on this one
        std::thread::scope(|s| for _ in 0..8 { s.spawn(|| while let Some((f, _)) = want.get(next.fetch_add(1, Ordering::Relaxed)) { let b = data.bytes(&format!("city/{f}.dds")); files.lock().unwrap().push((*f, b)); }); });
        let mut tex: HashMap<&str, u32> = HashMap::new(); let files: HashMap<&str, Result<Vec<u8>, String>> = files.into_inner().unwrap().into_iter().collect();
        for (f, srgb) in &want {
            let b = files[f].as_ref().map_err(|e| format!("{e}. Run export_city.py"))?;
            if let Some(t) = dds(b, *srgb) { if f.ends_with("_top") || f.ends_with("_walls") { clamp_edges(TEXTURE_2D); } tex.insert(f, t); }
        }
        let white = picture(1, 1, &[255, 128, 255, 255], RGBA8); param(TEXTURE_2D, TEXTURE_MIN_FILTER, NEAREST);

        let cells: Vec<Cell> = j["cells"].arr().iter().map(|c| Cell { min: [c["min"][0].f(), c["min"][1].f()], near: c["near"].b(), top: tex.get(c["top"].str()).copied(), walls: tex.get(c["walls"].str()).copied() }).collect();
        let four = |a: &crate::json::Json| [0, 1, 2, 3].map(|i| a[i].f());
        let materials: Vec<Material> = j["materials"].obj().iter().map(|(_, m)| Material { tex: SLOTS.map(|(k, _)| tex.get(m["tex"][k].str()).copied()), light: m["light"].f() as i32, leaf: m["leaf"].b(), atlas: m["atlas"].b(), blend: m["blend"].b(),
            alpha_ref: m["alphaRef"].f(), detail_uv: four(&m["detailUv"]), tint: m["linesTint"].v3(), spec: m["spec"].v3(), fade: [m["fade"][0].f(), m["fade"][1].f()], zbias: m["path"].str().contains("zbias") }).collect();
        let cell_ids: HashMap<&str, usize> = j["cells"].arr().iter().enumerate().map(|(i, c)| (c["name"].str(), i)).collect(); let names: HashMap<&str, usize> = j["materials"].obj().iter().enumerate().map(|(i, m)| (m.0.as_str(), i)).collect();
        let mut draws = vec![];
        for d in j["draws"].arr() {
            let (Some(&cell), Some(&material)) = (cell_ids.get(d["cell"].str()), names.get(d["material"].str())) else { return Err("city.json: a draw without its cell or material".into()) };
            draws.push((d["material"].str(), Draw { cell, material, first: d["first"].f() as usize * 4, count: d["count"].f() as i32, near: d["near"].b(), min: d["min"].v3(), max: d["max"].v3() }));
        }
        draws.sort_by(|a, b| materials[a.1.material].blend.cmp(&materials[b.1.material].blend).then(a.0.cmp(b.0))); // opaque ones by material, cables last
        let draws: Vec<Draw> = draws.into_iter().map(|d| d.1).collect(); let tri = |near| thousands(draws.iter().filter(|d| d.near == near).map(|d| d.count as usize / 3).sum());
        let about = format!("Full detail: {} cells of 512 m, {} triangles\nFarther away, simple shapes: {} triangles", cells.iter().filter(|c| c.near).count(), tri(true), tri(false));
        Ok(City { prog: Program::new(VS, FS)?, vao, white, cells, materials, draws, about })
    }

    pub fn light_at(&self, x: f64, z: f64) -> Light {
        let near = || self.cells.iter().filter(|c| c.near); let c = near().find(|c| x >= c.min[0] && x < c.min[0] + 512. && z >= c.min[1] && z < c.min[1] + 512.).or_else(|| near().next());
        c.map_or(Light { tex: self.white, cell: [0.; 2] }, |c| Light { tex: c.top.unwrap_or(self.white), cell: c.min })
    }

    /// First everything solid (blend: false), then what stands on the ground, blend: true at the end
    pub fn draw(&self, cam: &View, eye: V3, right: V3, up: V3, fog: bool, blend: bool) {
        let g = gl(); g.Enable(DEPTH_TEST); g.CullFace(BACK); let p = self.prog.on(); g.BindVertexArray(self.vao); let vp = &cam.vp;
        p.m4("vp", vp); p.v3("eye", eye); p.v3("camRight", right); p.v3("camUp", up); p.b("fog", fog); p.v3("flat_", [0.17, 0.16, 0.13]);
        // six clipping planes from the matrix (row 4 ± row k)
        let row = |r: usize| [vp[r], vp[4 + r], vp[8 + r], vp[12 + r]]; let w = row(3); let planes: Vec<[f64; 4]> = (0..3).flat_map(|k| [1., -1.].map(|s| { let q = row(k); std::array::from_fn(|i| w[i] + s * q[i]) })).collect();
        let visible = |d: &Draw| planes.iter().all(|q| q[3] + (0..3).map(|i| q[i] * if q[i] > 0. { d.max[i] } else { d.min[i] }).sum::<f64>() > 0.);
        let (mut current, mut map) = (usize::MAX, (usize::MAX, false));
        for d in &self.draws {
            let m = &self.materials[d.material]; if m.blend != blend || !visible(d) { continue; }
            if d.material != current {
                current = d.material; let two = m.leaf || m.alpha_ref >= 0. || m.blend;
                if two { g.Disable(CULL_FACE); } else { g.Enable(CULL_FACE); }
                if m.blend { g.Enable(BLEND); g.BlendFunc(ONE, ONE_MINUS_SRC_ALPHA); g.DepthMask(0); }
                p.b("leaf", m.leaf); p.b("atlas", m.atlas); p.i("source", m.light); p.b("worldDetail", m.light == 2); p.b("twoSided", two); p.b("blend", m.blend);
                p.f("alphaRef", m.alpha_ref); p.v4("detailUv", m.detail_uv); p.v3("tint", m.tint); p.v3("spec", m.spec); p.v2("fade", m.fade); p.f("push", if m.zbias { 2e-5 } else { 0. });
                for (i, (n, has)) in SLOTS.iter().enumerate() { p.b(has, m.tex[i].is_some()); p.tex(i as u32, n, m.tex[i].unwrap_or(self.white)); }
            }
            if map != (d.cell, m.light == 1) { map = (d.cell, m.light == 1); let c = &self.cells[d.cell]; p.tex(5, "lightMap", if map.1 { c.walls } else { c.top }.unwrap_or(self.white)); p.v2("cell", c.min); }
            g.DrawElements(TRIANGLES, d.count, UNSIGNED_INT, d.first as *const c_void);
        }
        g.Disable(CULL_FACE); g.Disable(BLEND); g.DepthMask(1); g.BindVertexArray(0);
    }
}
