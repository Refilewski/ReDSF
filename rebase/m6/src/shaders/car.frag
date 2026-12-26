#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
layout(push_constant,scalar) uniform Push { Frame f; uint piece; };
#ifdef TRACE
#define RAYS_
#include "surface.glsl"
#include "trace.glsl"
#else
#include "surface.glsl"
#endif
layout(location=0) in vec3 R; layout(location=1) in vec3 N; layout(location=2) in vec2 T; layout(location=3) in float A; layout(location=4) flat in uint D; layout(location=5) in vec4 was; layout(location=6) in vec4 is; layout(location=7) in vec3 H;
#ifdef FORWARD
layout(location=0) out vec4 o;
#else
layout(location=0) out vec4 o0; layout(location=1) out vec4 o1; layout(location=2) out vec4 o2; layout(location=3) out vec2 o3; layout(location=4) out uint o4;
#endif
void main(){
#ifdef TRACE
  lod_=log2(max(max(length(dFdx(T)),length(dFdy(T))),1e-7));
#endif
  CarMaterial m=CarMaterials(f.carMaterials).m[D]; vec3 E=normalize(-R), n=normalize(N); if(dot(n,E)<0. && !gl_FrontFacing) n=-n;
  float ne=clamp(dot(n,E),0.,1.), ao=clamp(A,0.,1.); vec4 t=m.tex!=NONE?TAP(m.tex,REPEAT,T):vec4(m.base,1.); Skin s=car(f,m,t,ne); scratch(f,m,H,s);
  Cell c=Cells(f.cells).c[f.carCell]; vec2 q=textureLod(TEX(c.top,EDGE),(R.xz+f.eye.xz-c.corner+44.)/600.,0.).rg; float dir=(1.+.66*(ao-1.))*min(q.g*2.,1.); ao*=q.r;
#ifdef FORWARD
  if(m.prog==3 && s.alpha<.02) discard; // g_hAlphaTestRefValue from the GLOBAL_props material
#ifdef TRACE
  vec3 P=R+f.eye, g=normalize(cross(dFdx(R),dFdy(R))); if(dot(g,E)<0.) g=-g; ivec2 p=ivec2(gl_FragCoord.xy); vec3 about=ao*ambient(n), env=vec3(0.); float sun;
  if(m.prog==3){ sun=texelFetch(tex2[f.shadow],p,0).r; about=texelFetch(tex2[f.bounce],p/2,0).rgb*f.set0.y; } else sun=blocked(P+g*.004,SUNDIR,.01,1500.,CITY|CAR)<0.?1.:0.; // a decal lies on the car: what was found for the car is good for it too
  if(m.prog==1||m.reflect_.x*s.back>.01) env=mirror(P,g,reflect(-E,n),length(R),clamp(2.*max(length(dFdx(n)),length(dFdy(n))),.002,.3),CITY|CAR);
  vec3 light=about+max(dot(n,SUNDIR),0.)*SUN*sun; o=vec4(carLight(f,m,s,n,E,ao,sun,light,env),s.alpha);
#else
  vec3 light=ao*ambient(n)+max(dot(n,SUNDIR),0.)*SUN*dir; o=vec4(carLight(f,m,s,n,E,ao,dir,light,sky(reflect(-E,n))),s.alpha);
#endif
  if(m.prog==3) o.rgb*=s.alpha;
#else
  vec3 g=normalize(cross(dFdx(R),dFdy(R))); if(dot(g,E)<0.) g=-g;
  o0=vec4(s.albedo,s.gloss); o1=vec4(oct(n),oct(g)); o2=vec4(ao,dir,clamp(A,0.,1.),s.back); o3=(is.xy/is.w-was.xy/was.w)*.5; o4=0x8000u|D;
#endif
}
