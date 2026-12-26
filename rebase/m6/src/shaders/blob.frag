#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Sheet { float v[]; };
layout(push_constant,scalar) uniform Push { Frame f; Sheet s; float push; vec2 half_, sweep; };
layout(location=0) in vec2 L; layout(location=1) in vec3 R; layout(location=0) out vec4 o;
float box(vec2 p, vec2 h){ vec2 d=abs(p)-h; return length(max(d,0.))+min(max(d.x,d.y),0.); }
void main(){
  if((texelFetch(texu[f.id],ivec2(gl_FragCoord.xy),0).r&0x8000u)!=0) discard; Cell c=Cells(f.cells).c[f.carCell];
  float sun=min(textureLod(TEX(c.top,EDGE),(R.xz+f.eye.xz-c.corner+44.)/600.,0.).g*2.,1.), s=1e3;
  for(int i=0;i<8;i++){ float t=float(i)/7.; s=min(s,box(L-sweep*t, half_*mix(1.,.72,t))); } // the body of the car swept along the sun rays
  float near=1.-smoothstep(-.35,.45,box(L,half_-.1));
  o=vec4(0.,0.,0.,1.-(1.-.62*near)*(1.-.62*sun*(1.-smoothstep(-.08,.12,s))));
}
