#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
// Bits that fly off a hit thing: a picture that looks at the eye, one field of a sheet
layout(push_constant,scalar) uniform Push { Frame f; Words at; uint tex, cols, rows, glow, axial; };
layout(location=0) out vec2 T; layout(location=1) flat out vec4 C;
void main(){
  uint i=gl_InstanceIndex*14u, k=uint(word(at,i+6u)); vec3 P=vec3(word(at,i),word(at,i+1u),word(at,i+2u))-f.eye, v=vec3(word(at,i+11u),word(at,i+12u),word(at,i+13u)); float a=word(at,i+5u); if(axial!=0u) a=atan(dot(v,f.up),dot(v,f.right)); float s=sin(a), c=cos(a); vec2 e=vec2(gl_VertexIndex&1,gl_VertexIndex>>1), q=mat2(c,s,-s,c)*((e*2.-1.)*vec2(word(at,i+3u),word(at,i+4u)));
  T=(vec2(k%cols,k/cols)+vec2(e.x,1.-e.y))/vec2(cols,rows); C=vec4(word(at,i+7u),word(at,i+8u),word(at,i+9u),word(at,i+10u)); vec4 p=f.vp*vec4(P+f.right*q.x+f.up*q.y,1.); gl_Position=p; gl_Position.xy+=f.jitter*p.w;
}
