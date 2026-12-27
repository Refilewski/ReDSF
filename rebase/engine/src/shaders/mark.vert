#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
// Marks of sliding tyres: a strip for each piece, a little above the road
layout(push_constant,scalar) uniform Push { Frame f; Words at; };
layout(location=0) out vec4 T; // across, along in metres, how dark, how far away
void main(){
  uint i=gl_InstanceIndex*16u, k=(gl_VertexIndex>>1)*4u; float x=float(gl_VertexIndex&1)*2.-1.; vec3 P=vec3(word(at,i+k),word(at,i+k+1u),word(at,i+k+2u)), s=vec3(word(at,i+k+8u),word(at,i+k+9u),word(at,i+k+10u));
  vec3 R=P+s*x+vec3(0.,.012,0.)-f.eye; float far=length(R); T=vec4(x,word(at,i+k+11u),word(at,i+k+3u),far); gl_Position=f.vp*vec4(R*(1.-.003*min(1.,far*.1)),1.); gl_Position.xy+=f.jitter*gl_Position.w;
}
