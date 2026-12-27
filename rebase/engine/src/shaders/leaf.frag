#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
layout(push_constant,scalar) uniform Push { Frame f; Words at; uint skin; };
layout(location=0) in vec2 T; layout(location=1) in vec3 R; layout(location=2) flat in float K; layout(location=3) in vec4 was; layout(location=4) in vec4 is; layout(location=5) flat in vec3 U;
layout(location=0) out vec4 o0; layout(location=1) out vec4 o1; layout(location=2) out vec4 o2; layout(location=3) out vec2 o3; layout(location=4) out uint o4;
void main(){
  uint kind=uint(K); float s=fract(K); vec3 c; vec3 n=dot(U,R)>0.?-U:U;
  if(kind==3u){ if(abs(T.x)>.72+.10*sin(T.y*5.+s*30.)) discard; c=mix(vec3(.50,.47,.40),vec3(.42,.33,.22),step(.6,s)); c*=1.-.35*step(.6,fract(T.y*4.))*step(abs(T.x),.5)*step(s,.5); } // a page with lines, or brown paper
  else { float w=.62*(1.-T.y*T.y)*(1.+.35*T.y)*(kind==1u?.7+.3*abs(sin(T.y*7.)):1.); if(abs(T.x)>w&&!(abs(T.x)<.05&&T.y<-.8)) discard; const vec3 C[3]=vec3[3](vec3(.23,.13,.045),vec3(.34,.23,.06),vec3(.15,.17,.05)); c=C[kind]*(.7+.6*s)*(1.-.3*smoothstep(.06,.02,abs(T.x))); n=normalize(n+cross(U,vec3(1.,0.,0.))*T.x*.3); }
  o0=vec4(c,.1); o1=vec4(oct(n),oct(dot(U,R)>0.?-U:U)); o2=vec4(1.,1.,1.,0.); o3=(is.xy/is.w-was.xy/was.w)*.5; o4=0x8000u|skin;
}
