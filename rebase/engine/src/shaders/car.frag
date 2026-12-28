#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
layout(push_constant,scalar) uniform Push { Frame f; uint piece, first; };
#ifdef TRACE
#define RAYS_
#include "surface.glsl"
#include "trace.glsl"
#else
#include "surface.glsl"
#endif
layout(location=0) in vec3 R; layout(location=1) in vec3 N; layout(location=2) in vec2 T; layout(location=3) in float A; layout(location=4) flat in uint D; layout(location=5) in vec4 was; layout(location=6) in vec4 is; layout(location=7) in vec3 H; layout(location=8) flat in uint G; layout(location=9) in vec3 O;
#include "soil.glsl"
#ifdef FORWARD
layout(location=0) out vec4 o;
#else
layout(location=0) out vec4 o0; layout(location=1) out vec4 o1; layout(location=2) out vec4 o2; layout(location=3) out vec2 o3; layout(location=4) out uint o4;
#endif
// Bent metal: the directions on the game's sheet (red to the right, green down, 123, 87 is flat), as strong as the panel is hurt. How strong is ours
vec3 dents(CarMaterial m, vec3 H, vec3 n){
  vec2 d=(texture(TEX(m.marks,REPEAT),H.xy).rg-vec2(123.,87.)/255.)*2.*min(H.z*1.6,1.), ux=dFdx(H.xy), uy=dFdy(H.xy); vec3 px=dFdx(R), py=dFdy(R), r1=cross(py,n), r2=cross(n,px); float det=dot(px,r1), size=max(length(ux),length(uy)); if(abs(det)<1e-12||size<1e-9) return n;
  vec3 t=(r1*ux.x+r2*uy.x)*sign(det), b=(r1*ux.y+r2*uy.y)*sign(det); t/=max(length(t),1e-9); b/=max(length(b),1e-9); return normalize(n+t*d.x+b*d.y);
}
void main(){
#ifdef TRACE
  lod_=log2(max(max(length(dFdx(T)),length(dFdy(T))),1e-7));
#endif
  CarMaterial m=CarMaterials(f.carMaterials).m[D]; vec3 E=normalize(-R), n=normalize(N); if(!PLAIN && dot(n,E)<0. && !gl_FrontFacing) n=-n;
  float ne=clamp(dot(n,E),0.,1.), ao=PLAIN&&m.prog==1?1.:clamp(A,0.,1.); vec4 t=m.tex!=NONE?TAPS(m.tex,m.filters,T,m.sharper):vec4(m.base,1.); Skin s=car(f,m,t,ne); if(m.prog==0&&H.z>.004&&m.marks!=NONE) n=dents(m,H,n); scratch(f,m,H,s); if(m.prog==0&&m.grime!=NONE) m.soil.x*=.55+2.4*texture(TEX(m.grime,REPEAT),H.xy).a; /* where dirt gathers on each panel: the game's sheet */ if(!PLAIN&&m.prog<2) soil(f,m,O,R,n,s); if((f.mode&SNOW)!=0) dusted(f,m,O,R,n,s);
  Cell c=Cells(f.cells).c[m.cell]; vec2 q=textureLod(TEX(c.top,EDGE),(R.xz+f.eye.xz-c.corner+44.)/600.,0.).rg; float dir=(1.+.66*(ao-1.))*min(q.g*2.,1.); ao*=PLAIN?.6+.4*q.r:q.r; // the city takes at most 40 % of the light around in the game
#ifdef FORWARD
  if(m.prog==3 && s.alpha<.02) discard; // g_hAlphaTestRefValue from the GLOBAL_props material
#ifdef TRACE
  vec3 P=R+f.eye, g=normalize(cross(dFdx(R),dFdy(R))); if(dot(g,E)<0.) g=-g; ivec2 p=ivec2(gl_FragCoord.xy); vec3 about=ao*ambient(n), env=vec3(0.); float sun;
  if(m.prog==3){ sun=texelFetch(tex2[f.shadow],p,0).r; about=texelFetch(tex2[f.bounce],p/2,0).rgb*f.set0.y; } else sun=THRIFT?dir:blocked(P+g*.004,SUNDIR,.01,1500.,CITY|CAR)<0.?1.:0.; // a decal lies on the car: what was found for the car is good for it too
  if(m.prog==1||m.reflect_.x*s.back>.01) env=mirror(P,g,reflect(-E,n),length(R),clamp(2.*max(length(dFdx(n)),length(dFdy(n))),.002,.3),CITY|CAR);
  vec3 light=about+max(dot(n,SUNDIR),0.)*SUN*sun; o=vec4(carLight(f,m,s,n,E,ao,sun,light,env,about),s.alpha);
#else
  vec3 light=ao*ambient(n)+max(dot(n,SUNDIR),0.)*SUN*dir; o=vec4(carLight(f,m,s,n,E,ao,dir,light,shown(f,reflect(-E,n)),vec3(0.)),s.alpha);
#endif
  if(PLAIN) o.rgb=haze(f,o.rgb,is.w,-E);
  if(PLAIN&&m.prog==1){ if(s.alpha<.01) discard; o.a=max(s.alpha,s.back*pow(max(dot(reflect(-E,n),SPECDIR),1e-4),1500.)); o.rgb*=o.a; }
  if(m.prog==3) o.rgb*=s.alpha;
#else
  vec3 g=normalize(cross(dFdx(R),dFdy(R))); if(dot(g,E)<0.) g=-g;
  // o2 of a lamp: how much light it gives and its colour; read only for the light of the original game
  o0=vec4(s.albedo,s.gloss); o1=vec4(oct(n),oct(g)); o2=vec4(ao,dir,clamp(A,0.,1.),s.back); if(m.lamp!=0) o2.xy=vec2(G>0?sqrt(min(t.a*lamp(f,m,G)/8.,1.)):0.,float(siren(G)?(O.x>0.?0u:5u):G>>5)/7.); o3=(is.xy/is.w-was.xy/was.w)*.5; o4=0x8000u|D;
#endif
}
