#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
layout(push_constant,scalar) uniform Push { uint tex; float k; vec2 screen, at; vec4 turn, part; vec2 place, front; float zoom; uint wide; vec4 tint; };
layout(location=0) in vec2 T; layout(location=0) out vec4 o;
#ifdef MAP // T: units of the 270 wide canvas
const vec2 C=vec2(135.,69.6); const float R=88.4, TOP=37.5, ME=107.;
void over(inout vec4 a, vec4 c, float cover){ c.a*=cover; a=vec4(c.rgb*c.a,c.a)+a*(1.-c.a); }
void main(){
  float d=distance(T,C), below=clamp((T.y-TOP)*k+.5,0.,1.), disc=clamp((96.-d)*k+.5,0.,1.), inside=clamp((R-d)*k+.5,0.,1.)*below;
  o=vec4(0.); over(o,vec4(0.,0.,0.,46./255.),disc);
  float t=clamp((d-R)/(96.-R),0.,1.); vec4 mid=vec4(vec3(160.),176.)/255.; // grey rim, only beside and below the map
  over(o, t<.6 ? mix(vec4(vec3(150./255.),1.),mid,t/.6) : mix(mid,vec4(vec3(160./255.),0.),(t-.6)/.4), disc*below);
  o*=1.-inside; over(o,vec4(58.,58.,60.,204.)/255.,inside);
  vec2 q=T-vec2(C.x,ME), m=(place+zoom*vec2(-front.y*q.x-front.x*q.y, front.x*q.x-front.y*q.y))/2048.;
  { vec4 s=(wide!=0?texture(TEX(tex,TILES),m,-2.):textureLod(TEX(tex,TILES),m,0.))*inside; o=s+o*(1.-s.a); }
  over(o,vec4(0.,0.,0.,240./255.*clamp((d-R+9.)/9.,0.,1.)),inside);
  if(T.y<TOP+9.) over(o,vec4(0.,0.,0.,240./255.*clamp(1.-(T.y-TOP)/9.,0.,1.)),inside);
}
#else
void main(){ o=tint.a>0.?texture(TEX(tex,EDGE),T)*tint:textureLod(TEX(tex,SMOOTH),T,0.); }
#endif
