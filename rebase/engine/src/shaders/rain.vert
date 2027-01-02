#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
// Falling rain: every drop has its place in a box of air that goes on and on, the camera only moves through it. A drop is a thin line as long as its way across the lens while the shutter is open,
// so in a fast car the rain comes from the front. Under a bridge there is none. Snow is the same with round flakes that sway on their way down
layout(push_constant,scalar) uniform Push { Frame f; float dt, bright, slow; };
#define RAYS_
#include "surface.glsl"
#ifndef FLAT
#include "trace.glsl"
#define ROOF(P) shut(P,vec3(0.,1.,0.),90.)
#else
#define ROOF(P) (textureLod(TEX(Cells(f.cells).c[f.carCell].top,EDGE),(P.xz-Cells(f.cells).c[f.carCell].corner+44.)/600.,0.).r<.22) // a card without rays: the light map of the game
#endif
layout(location=0) out vec2 T; layout(location=1) out float A; layout(location=2) flat out float Z; layout(location=3) flat out vec3 C;
float dice(uint n){ n=(n<<13)^n; n=n*(n*n*15731u+789221u)+1376312589u; return float(n&0xFFFFFFu)/16777215.; }
void main(){
  bool snow=(f.mode&SNOW)!=0, wild=snow&&(f.mode&STORM)!=0; vec3 BOX=snow?vec3(26.,13.,26.):vec3(34.,17.,34.); uint i=gl_InstanceIndex*7u+1u; float quick=8.+3.*dice(i+3u); vec3 fall=wild?vec3(8.5+3.*dice(i+3u),-1.5-1.2*dice(i+5u),3.9):snow?vec3(.75,-.95-.55*dice(i+3u),.35):(f.mode&STORM)!=0?vec3(4.6,-quick*1.15,2.4):vec3(.9,-quick,.5), P=vec3(dice(i),dice(i+1u),dice(i+2u))*BOX+fall*f.time; if(snow){ float a=dice(i+4u)*6.28, w=.8+dice(i+5u); P+=vec3(sin(f.time*w+a),.25*sin(f.time*w*1.7+a),cos(f.time*w*.8+a))*(wild?.5:.22); }
  vec3 mid=f.eye+normalize(f.rz)*(snow?10.:13.); C=PLAIN&&!snow?vec3(.66,.70,.74):vec3(.80,.84,.88); P=mid+mod(P-mid+BOX*.5,BOX)-BOX*.5; vec3 R=P-f.eye, go=(fall*(snow?.016:(f.mode&STORM)!=0?.021:.016)+(dt>0.?(f.eyeOld-f.eye)/dt*.011:vec3(0.)))*slow; float far=length(R); A=0.; T=vec2(0.); Z=1.; gl_Position=vec4(2.,2.,2.,1.);
  if(dot(R,f.rz)<.4||PLAIN&&!snow&&gl_InstanceIndex>((f.mode&STORM)!=0?34000:26000)||ROOF(P)) return; if(!snow) go*=.55+.9*dice(i+2u); // no two drops alike
  vec4 a=f.vp*vec4(R-go*.5,1.), b=f.vp*vec4(R+go*.5,1.); if(a.w<.2||b.w<.2) return;
  if(snow){ C=vec3(.93,.95,.98); if(f.night>0.){ vec3 no; float lit=luma(lamps(f,P,vec3(0.),vec3(0.,1.,0.),2.,no)); vec3 L=P-f.carAt.xyz; float l=length(L), ahead=dot(L/l,normalize(vec3(f.carFwd.x,f.carGo.w,f.carFwd.y))); C*=clamp((PLAIN?.40:.24)+.42*lit+smoothstep(.90,.97,ahead)*smoothstep(38.,4.,l)*.7,0.,1.); } }
  if(!snow&&f.night>0.){ float lit=0.; if(far<16.){ vec3 no; lit=luma(lamps(f,P,vec3(0.),vec3(0.,1.,0.),2.,no)); } vec3 L=P-f.carAt.xyz; float l=length(L), ahead=dot(L/l,normalize(vec3(f.carFwd.x,f.carGo.w,f.carFwd.y))); C*=clamp(((f.mode&STORM)!=0?.62:.95)+.55*lit+smoothstep(.88,.97,ahead)*smoothstep(38.,4.,l)*.7,0.,1.35); } // a drop has no light of its own
  vec2 px=f.full*.5, d=(b.xy/b.w-a.xy/a.w)*px; float l=length(d); d=l>1e-3?d/l:vec2(0.,1.); vec2 side=vec2(-d.y,d.x); float wide=(snow?.0070+.0100*dice(i+6u)*dice(i+2u):((f.mode&STORM)!=0?.0062:.0050)*(.65+.7*dice(i+6u)))*length(f.up)*f.full.y/(far*2.*.55), show=snow?clamp(wide,.75,f.full.y*.008):clamp(wide,PLAIN?.9:.7,f.full.y*.0042);
  float u=float(gl_VertexIndex&1), v=float(gl_VertexIndex>>1); T=vec2(u*2.-1.,v); vec4 q=v<.5?a:b; q.xy+=side*(u*2.-1.)*show/px*q.w; if(snow) q.xy+=d*(v*2.-1.)*show/px*q.w; gl_Position=q; Z=f.near/far; A=(snow?.95:bright)*min(wide/show,1.)*smoothstep(.4,1.6,far)*(1.-smoothstep(snow?14.:20.,snow?22.:29.,far))*mix(1.,.55,smoothstep(60.,220.,l));
}
