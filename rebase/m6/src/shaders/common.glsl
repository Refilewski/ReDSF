// Shared by all shaders: every picture in one list, buffers by address, the frame's numbers, the sky.
#extension GL_EXT_buffer_reference2 : require
#extension GL_EXT_scalar_block_layout : require
#extension GL_EXT_nonuniform_qualifier : require
#extension GL_EXT_shader_explicit_arithmetic_types_int64 : require
#extension GL_EXT_samplerless_texture_functions : require
#extension GL_EXT_shader_image_load_formatted : require
layout(set=0,binding=0) uniform sampler smp[10];
layout(set=0,binding=1) uniform texture2D tex2[];
layout(set=0,binding=1) uniform texture3D tex3[];
layout(set=0,binding=1) uniform utexture2D texu[];
layout(set=0,binding=2) uniform image2D img2[];
layout(set=0,binding=2) uniform image3D img3[];
const int REPEAT=0, EDGE=1, SMOOTH=2, POINT=3, TILES=4, TILES_POINT=5; // samplers: 0, 1 with smaller versions and anisotropy; 4, 6, 7: smaller versions, anisotropy 0, 4 and 8 as in the game; 8, 9: anisotropy 4 and 8, no blending of the smaller versions; 2, 3: none
#define TEX(t,s) sampler2D(tex2[nonuniformEXT(t)],smp[s])
const uint NONE=0xFFFFFFFFu;

layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Words { uint w[]; };
struct Draw { uint material, first, move, count; };
layout(buffer_reference,scalar,buffer_reference_align=8) readonly buffer Draws { Draw d[]; };
struct Piece { Words verts, index; Draws draws; uint cell, car; }; // car: its points are laid out in another way
layout(buffer_reference,scalar,buffer_reference_align=8) readonly buffer Pieces { Piece p[]; };
struct Cell { uint top, walls; vec2 corner; }; // light maps
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Cells { Cell c[]; };
const uint LEAF=1, ATLAS=2, TWO=4, BLEND=8, GROUND=16, SHADOWED=32, WINDOW=64, STAINED=128, TINTED=256, WORLD=512, ABOVE=1024, EVEN=2048, DULL=4096, MASKED=8192, SHAPED=16384, FACING=32768; // SHADOWED: the game puts its shadow map on it, WINDOW: glass that reflects a picture, STAINED: large spots on the ground, TINTED: its points have a colour, ABOVE: the plain ground far away, in the original look with the picture of the whole city from above in lines2 and its light in filters, EVEN: leaves (grass) that the game lights without asking where they are turned
struct Material { uint diffuse, diffuse2, lines, marks, detail, flags; int light; float alphaRef; vec4 detailUv; vec3 tint; float push; vec3 spec; float shine; vec2 fade; uint height, lines2, filters; float sharper; }; // lines2: the lines read as the game does it, as sRGB. Leaves have in detailUv: height of the middle of the crown, how much higher it is than the lowest leaves, wind: pace and metres
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Materials { Material m[]; };
struct CarMaterial { uint tex, prog, packed_, inside; vec4 spec; vec3 reflect_; float push; vec3 base; uint lamp; vec4 shine, sharp; uint filters; float sharper; }; // prog: 0 paint, 1 glass, 2 the rest, 3 decal
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer CarMaterials { CarMaterial m[]; };
struct Move { mat4 now, old; }; // places of the car's body and wheels, seen from the camera now and a frame ago
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Moves { Move m[]; };
// Light, sky, haze and picture of a mood of the game, see Air in render.rs. Of the ambient light: the middle, and half of the way from the side in the shade
struct Air { vec3 sun; float skyUp; vec3 spec; float skyMix; vec3 carSpec; float hazeNear; vec3 around; float hazeMost; vec3 half_; uint lut; vec3 haze; float grain; vec3 skyTo; float grainFrom; vec3 bloom; float glowFrom; vec4 tone; vec2 border; uint sky; float skyTurn; vec3 skySun; float skyGrey; uint clear; vec3 mirror; float boost, pane; };
struct Veil { uint map, shade; vec3 from; }; // clouds: the sky seen from a point, and the sun that gets to the ground around it
layout(buffer_reference,scalar,buffer_reference_align=8) readonly buffer Frame {
  mat4 vp, old;                                                    // from the camera (without its place) to the screen; a frame ago
  vec3 rx; float near; vec3 ry; float time; vec3 rz; uint frame;    // the ray of a pixel: x*rx + y*ry + rz
  vec3 eye; float bias; vec3 eyeOld; float sunSize; vec3 right; float fog; vec3 up; uint mode;
  vec2 size, full, jitter, jitterOld;                              // size: what is drawn, full: the window
  uint64_t pieces, cells, materials, moves, carMaterials, world;
  vec3 c2; uint carCell; vec3 c3; float relief; vec4 paint; vec4 coat;    // paint: power, bias, reflection, its power; coat: sheen, its power
  uint albedo, normal, baked, motion, id, depth, noise, colour;    // pictures of this frame
  vec3 rxOld; uint depthOld; vec3 ryOld; uint normalOld; vec3 rzOld; uint blue; // the last frame
  uint shadow, bounce, shaft, history;                             // finished light from the rays; the last picture
  vec4 set0, set1, set2, set3;                                     // strengths of the effects, see render.rs
  Air air; Veil veil[2]; float veilMix;                            // clouds a moment ago and now
  uint scene;                                                      // the last picture before the picture effects, small; NONE: there is none
  uint cube, panes, stains; float reach;                           // only for the original look: what the windows reflect (six sides of a cube in a row), how much each pane differs, spots on the ground, how far shadows are thrown from [m]
};
const uint RAYS=1, SHAFTS=2, PATHS=4, FLARE=8, FRINGE=16, FOCUS=32, SHARP=64, FXAA=128, CLOUDS=256; // mode, the same in render.rs

#define PLAIN ((f.mode&RAYS)==0) // the light of the original game
#define SUN f.air.sun
#define SPEC f.air.spec
#define CARSPEC f.air.carSpec
#define MIRROR ((f.air.mirror.x*dir+f.air.mirror.y*ao+.25)*f.air.mirror.z) // how much a car shows of the picture around it: less in the shade (g_vecShadowModifier), times the mood's vehEnvmapmultiplier
#define SUNTINT (f.air.sun/vec3(3.,2.923,2.554)) // against the clear day the colours of the effects were chosen for
const vec3 SUNDIR=normalize(vec3(.25,.76,-.6)), AMBDIR=normalize(vec3(.25,.76,.6)), SPECDIR=normalize(vec3(.384,.768,-.512)), CITYSPEC=normalize(vec3(1.5,.9,-4.)); // SPECDIR: for cars in the game, in the modern look also for the city
#define ambient(n) (f.air.half_*dot(n,AMBDIR)+f.air.around)
// A smooth sky: only for the light from around, see skyLight
vec3 clearSky(vec3 d){
  vec3 s = mix(vec3(.75,.80,.86), vec3(.20,.33,.58), pow(clamp(d.y,0.,1.),.55));
  vec3 g = mix(vec3(.20,.18,.16), vec3(.07,.065,.06), clamp(-d.y*2.,0.,1.));
  return mix(g, s, smoothstep(-.03,.03,d.y));
}
float turn(vec3 d){ return atan(d.x,d.x==0.&&d.z==0.?1.:d.z)/6.283185; } // straight up there is no direction, and every graphics card would answer something else
float luma(vec3 c){ return dot(c,vec3(.2125,.7154,.0721)); }
// The sky of the game: a dome with a picture. Its shape and formula are in skies.sp (Sky_PS), what a mood does to it in Driver.exe (0x595260). d: at the horizon or above it, cone: how wide the seen part is
vec3 dome(Frame f, vec3 d, float cone){
  const vec3 R[5]=vec3[5](vec3(.3090,.9511,0.),vec3(.5878,.8090,.1917),vec3(.8090,.5878,.4127),vec3(.9511,.3090,.6912),vec3(1.,-.01,1.)); // rings: how far to the side, how high, row of the picture
  float v=0., lod=max(0.,log2(cone*326.)); vec2 q=vec2(length(d.xz),d.y);
  if(d.y<.9511){ int i=d.y>.8090?0:d.y>.5878?1:d.y>.3090?2:3; float a=R[i].x*q.y-R[i].y*q.x, b=R[i+1].x*q.y-R[i+1].y*q.x; v=mix(R[i].z,R[i+1].z,clamp(a/(a-b),0.,1.)); } else lod=max(lod,6.*smoothstep(.9511,1.,d.y)); // straight up there is only one row, blurred here
  float edge=.5*exp2(lod)/512.; vec3 c=textureLod(TEX(f.air.sky,TILES),vec2(turn(d)+f.air.skyTurn,clamp(v,edge,1.-edge)),lod).rgb;
  c=mix(c,f.air.skyTo,f.air.skyMix)*f.air.skyUp; return min(mix(c,vec3(luma(c)),f.air.skyGrey),6.);
}
// The same sky without the clouds that are painted on it
vec3 clearDome(Frame f, vec3 d){
  vec3 c=textureLod(TEX(f.air.clear,TILES),vec2(turn(d)+f.air.skyTurn,clamp(asin(clamp(d.y,0.,1.))/1.570796,.5/64.,1.-.5/64.)),0.).rgb;
  c=mix(c,f.air.skyTo,f.air.skyMix)*f.air.skyUp; return min(mix(c,vec3(luma(c)),f.air.skyGrey),6.);
}
const float CLOUDS_LOW=950., CLOUDS_HIGH=2300., CLOUDS_WIDE=9000.;
// Light of the clouds in a direction and how much is seen through them. The maps were made from other places: the direction is moved as for something in the middle of the clouds
vec4 veil(Frame f, vec3 d, float cone){
  vec4 o[2]; float lod=max(0.,log2(cone*652.)), edge=.5*exp2(lod)/1024.; for(int i=0;i<2;i++){ vec3 q=normalize(d*((1400.-f.eye.y)/max(d.y,.01))+f.eye-f.veil[i].from); o[i]=textureLod(TEX(f.veil[i].map,TILES),vec2(turn(q),clamp(sqrt(asin(clamp(q.y,0.,1.))/1.570796),edge,1.-edge)),lod); }
  return mix(o[0],o[1],f.veilMix);
}
// The sun on a point of the world after the clouds
float shade(Frame f, vec3 P){
  if((f.mode&CLOUDS)==0) return 1.; float s[2]; for(int i=0;i<2;i++){ vec2 q=(P.xz-SUNDIR.xz/SUNDIR.y*P.y-f.veil[i].from.xz)/CLOUDS_WIDE; s[i]=mix(textureLod(TEX(f.veil[i].shade,EDGE),q+.5,0.).r,1.,smoothstep(.4,.5,max(abs(q.x),abs(q.y)))); }
  return mix(1.,mix(s[0],s[1],f.veilMix),f.set2.y);
}
// All that is above the city
vec3 heaven(Frame f, vec3 d, float cone){
  if((f.mode&CLOUDS)==0) return dome(f,d,cone); vec4 v=veil(f,d,cone); float s=max(dot(d,SUNDIR),0.);
  vec3 c=clearDome(f,d)+vec3(1.,.87,.62)*SUNTINT*(.10*pow(s,10.)+.35*pow(s,180.)+30.*smoothstep(.99996,.99998,s)*v.a*step(cone,.004)); return mix(c*v.a+v.rgb,c,f.air.skyMix);
}
#define sky(d) dome(f,vec3((d).x,max((d).y,0.),(d).z),.01)
vec2 oct(vec3 n){ n/=abs(n.x)+abs(n.y)+abs(n.z); return n.y>=0.?n.xz:(1.-abs(n.zx))*vec2(n.x>=0.?1.:-1.,n.z>=0.?1.:-1.); }
vec3 unoct(vec2 e){ vec3 n=vec3(e.x,1.-abs(e.x)-abs(e.y),e.y); if(n.y<0.) n.xz=(1.-abs(n.zx))*vec2(n.x>=0.?1.:-1.,n.z>=0.?1.:-1.); return normalize(n); }

// ---- places on the screen
vec2 ndc(Frame f, vec2 p){ vec2 q=p/f.size*2.-1.; return vec2(q.x,-q.y)-f.jitter; }                    // p: in pixels, the middle of the first one is .5
vec3 look(Frame f, vec2 p){ vec2 q=ndc(f,p); return q.x*f.rx+q.y*f.ry+f.rz; }
vec3 place(Frame f, ivec2 p, float z){ return look(f,vec2(p)+.5)*(f.near/z); }                       // from the camera
vec3 placeOld(Frame f, ivec2 p, float z){ vec2 q=(vec2(p)+.5)/f.size*2.-1.; q=vec2(q.x,-q.y)-f.jitterOld; return (q.x*f.rxOld+q.y*f.ryOld+f.rzOld)*(f.near/z)+f.eyeOld-f.eye; }
// How far the thing in this pixel has moved on the screen since the last frame. The sky has no depth, so it comes from the camera
vec2 moved(Frame f, ivec2 p, float z){ if(z>0.) return texelFetch(tex2[f.motion],p,0).xy; vec2 a=ndc(f,vec2(p)+.5); vec4 w=f.old*vec4(look(f,vec2(p)+.5),0.); return w.w>0.?(a-w.xy/w.w)*.5:vec2(0.); }
vec3 fold(vec3 c){ return c/(1.+luma(c)); } vec3 unfold(vec3 c){ return c/max(1.-luma(c),1e-3); }        // very bright things must not win over the rest
vec3 crisp(uint t, vec2 q, vec2 s){ // a sharp sample of a picture of the size s, Catmull-Rom from 5 samples
  vec2 p=q*s, c=floor(p-.5)+.5, r=p-c, w0=r*(-.5+r*(1.-.5*r)), w1=1.+r*r*(-2.5+1.5*r), w2=r*(.5+r*(2.-1.5*r)), w3=r*r*(-.5+.5*r), w=w1+w2, m=(c+w2/w)/s, a=(c-1.)/s, b=(c+2.)/s; vec4 o=vec4(0.);
  #define ADD(x,y,k) o+=vec4(textureLod(TEX(t,SMOOTH),vec2(x,y),0.).rgb,1.)*(k)
  ADD(m.x,a.y,w.x*w0.y); ADD(a.x,m.y,w0.x*w.y); ADD(m.x,m.y,w.x*w.y); ADD(b.x,m.y,w3.x*w.y); ADD(m.x,b.y,w.x*w3.y); return max(o.rgb/o.a,0.);
}
ivec2 quarter(uint frame){ return ivec2(frame&1u,(frame>>1u^frame)&1u); }                            // which pixel of 2x2 stands for all four
// Evenly spread random numbers, other ones for each pixel, frame and use
vec4 dots(Frame f, ivec2 p, uint use){ return fract(texelFetch(tex2[f.blue],(p+ivec2(use*19u,use*37u))&63,0)+float(f.frame&1023u)*vec4(.8566749,.7338919,.6287067,.5385973)); }
mat3 around(vec3 n){ float s=n.z>=0.?1.:-1., a=-1./(s+n.z), b=n.x*n.y*a; return mat3(vec3(1.+s*n.x*n.x*a,s*b,-s*n.x),vec3(b,s+n.y*n.y*a,-n.y),n); }
#define skyLight(d) (clearSky(d)*vec3(3.058,2.495,1.85)*f.air.around)                                       // as much of it as the ambient light of the game under an open sky
