#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
// Falling rain: every drop has its place in a box of air that goes on and on, the camera only moves through it. A drop is a thin line as long as its way across the lens while the shutter is open,
// so in a fast car the rain comes from the front. Under a bridge there is none
layout(push_constant,scalar) uniform Push { Frame f; float dt, bright; };
#define RAYS_
#include "surface.glsl"
#include "trace.glsl"
layout(location=0) out vec2 T; layout(location=1) out float A; layout(location=2) flat out float Z;
float dice(uint n){ n=(n<<13)^n; n=n*(n*n*15731u+789221u)+1376312589u; return float(n&0xFFFFFFu)/16777215.; }
void main(){
  const vec3 BOX=vec3(34.,17.,34.); uint i=gl_InstanceIndex*7u+1u; float quick=8.+3.*dice(i+3u); vec3 fall=(f.mode&STORM)!=0?vec3(4.6,-quick*1.15,2.4):vec3(.9,-quick,.5), P=vec3(dice(i),dice(i+1u),dice(i+2u))*BOX+fall*f.time;
  vec3 mid=f.eye+normalize(f.rz)*13.; P=mid+mod(P-mid+BOX*.5,BOX)-BOX*.5; vec3 R=P-f.eye, go=fall*.016+(dt>0.?(f.eyeOld-f.eye)/dt*.011:vec3(0.)); float far=length(R); A=0.; T=vec2(0.); Z=1.; gl_Position=vec4(2.,2.,2.,1.);
  if(dot(R,f.rz)<.4||shut(P,vec3(0.,1.,0.),90.)) return;
  vec4 a=f.vp*vec4(R-go*.5,1.), b=f.vp*vec4(R+go*.5,1.); if(a.w<.2||b.w<.2) return; vec2 px=f.full*.5, d=(b.xy/b.w-a.xy/a.w)*px; float l=max(length(d),1e-3); d/=l; vec2 side=vec2(-d.y,d.x); float wide=.0022*length(f.up)*f.full.y/(far*2.*.55), show=clamp(wide,.55,2.6);
  float u=float(gl_VertexIndex&1), v=float(gl_VertexIndex>>1); T=vec2(u*2.-1.,v); vec4 q=v<.5?a:b; q.xy+=side*(u*2.-1.)*show/px*q.w; gl_Position=q; Z=f.near/far; A=bright*min(wide/show,1.)*smoothstep(.4,1.6,far)*(1.-smoothstep(20.,29.,far))*mix(1.,.55,smoothstep(60.,220.,l));
}
