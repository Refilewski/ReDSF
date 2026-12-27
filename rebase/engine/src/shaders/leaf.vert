#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
// Leaves and scraps of paper, one square each
layout(push_constant,scalar) uniform Push { Frame f; Words at; uint skin; };
layout(location=0) out vec2 T; layout(location=1) out vec3 R; layout(location=2) flat out float K; layout(location=3) out vec4 was; layout(location=4) out vec4 is; layout(location=5) flat out vec3 U;
void main(){
  uint i=gl_InstanceIndex*12u; vec3 P=vec3(word(at,i),word(at,i+1u),word(at,i+2u)), O=vec3(word(at,i+4u),word(at,i+5u),word(at,i+6u)); U=vec3(word(at,i+8u),word(at,i+9u),word(at,i+10u)); K=word(at,i+11u); float a=word(at,i+7u);
  T=vec2(gl_VertexIndex&1,gl_VertexIndex>>1)*2.-1.; vec3 x=normalize(cross(U,vec3(sin(a),.01,cos(a)))), z=cross(x,U), d=(x*T.x+z*T.y)*word(at,i+3u)+U*.012*T.y*T.y; R=P+d-f.eye; is=f.vp*vec4(R,1.); was=f.old*vec4(O+d-f.eyeOld,1.); gl_Position=is; gl_Position.xy+=f.jitter*is.w;
}
