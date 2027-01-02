#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
layout(location=0) in vec2 T; layout(location=1) in float A; layout(location=2) flat in float Z; layout(location=3) flat in vec3 C; layout(location=0) out vec4 o;
layout(push_constant,scalar) uniform Push { Frame f; uint dust, each; };
void main(){ // on the finished picture, like the rain; it only adds light
  ivec2 p=min(ivec2(gl_FragCoord.xy/f.full*f.size),ivec2(f.size)-1); if(texelFetch(tex2[f.depth],p,0).r>Z) discard; float d=dot(T,T); if(d>=1.) discard; float a=A*(1.-d)*(1.-d*.4); o=vec4(C*a,a*.1);
}
