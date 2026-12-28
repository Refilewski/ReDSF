#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
// Sparks of metal: a thin line along the way each one flies during a frame, never thinner than a pixel
layout(push_constant,scalar) uniform Push { Frame f; Words at; };
layout(location=0) out vec2 T; layout(location=1) flat out vec3 C;
void main(){
  uint i=gl_InstanceIndex*7u; vec3 P=vec3(word(at,i),word(at,i+1u),word(at,i+2u))-f.eye, V=vec3(word(at,i+3u),word(at,i+4u),word(at,i+5u)); float hot=word(at,i+6u), far=length(P), px=far*2.*length(f.ry)/f.size.y, r=.006, w=max(r,px*1.1);
  T=vec2(gl_VertexIndex&1,gl_VertexIndex>>1)*2.-1.; vec3 x=normalize(cross(V,P)+vec3(0.,1e-6,0.)); C=mix(vec3(1.,.22,.03),vec3(1.,.72,.34),hot*hot)*(75.*hot*hot*min(r/w*2.2,1.)); vec4 p=f.vp*vec4(P+V*(T.y*.5)+x*(T.x*w),1.); gl_Position=p; gl_Position.xy+=f.jitter*p.w;
}
