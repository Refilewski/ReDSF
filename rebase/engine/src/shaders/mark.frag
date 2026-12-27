#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
layout(push_constant,scalar) uniform Push { Frame f; };
layout(location=0) in vec4 T; layout(location=0) out vec4 o;
float h(vec2 p){ return fract(sin(dot(p,vec2(12.9898,78.233)))*43758.5453); }
void main(){
  float x=abs(T.x), edge=smoothstep(1.,.72,x), tread=mix(1.,.72+.28*smoothstep(.10,.22,abs(fract(T.x*2.+.5)-.5)),smoothstep(22.,8.,T.w)); // the grooves of the tyre stay lighter
  vec2 q=vec2(floor(T.x*7.),T.y*3.); float grain=mix(h(vec2(q.x,floor(q.y))),h(vec2(q.x,floor(q.y)+1.)),fract(q.y));
  if((f.mode&SNOW)!=0){ o=vec4(vec3(0.),clamp(T.z,0.,1.)*.60*smoothstep(1.,.80,x+.16*grain)*tread*mix(.85,1.,grain)); return; } // pressed snow, darker all the way across
  o=vec4(vec3(0.),clamp(T.z,0.,1.)*.62*edge*tread*mix(.72,1.,grain));
}
