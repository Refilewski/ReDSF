#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
// Sparks of metal, never thinner than a pixel. Glowing drops: a short line along the way each one flies during a frame. Streaks: the whole way, a row of dots, as the game draws them
layout(push_constant,scalar) uniform Push { Frame f; Words at; };
layout(location=0) out vec2 T; layout(location=1) flat out vec3 C; layout(location=2) flat out float L;
void main(){
  uint i=gl_InstanceIndex*8u; vec3 P=vec3(word(at,i),word(at,i+1u),word(at,i+2u))-f.eye, V=vec3(word(at,i+3u),word(at,i+4u),word(at,i+5u)); float hot=word(at,i+6u), far=length(P), px=far*2.*length(f.ry)/f.size.y; bool streak=word(at,i+7u)>.5; float r=streak?.006:.006, w=max(r,px*(streak?.8:1.1));
  T=vec2(gl_VertexIndex&1,gl_VertexIndex>>1)*2.-1.; vec3 x=normalize(cross(V,P)+vec3(0.,1e-6,0.)); L=streak?length(V)/max(.06,px*5.):0.;
  C=streak?vec3(1.,.86,.46)*(7.*hot*min(r/w*2.5,1.)):mix(vec3(1.,.399,.157),vec3(1.,.737,.354),hot)*(60.*hot*hot*min(r/w*2.2,1.)); vec4 p=f.vp*vec4(P+V*(T.y*.5)+x*(T.x*w),1.); gl_Position=p; gl_Position.xy+=f.jitter*p.w;
}
