#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
layout(push_constant,scalar) uniform Push { Frame f; Words at; uint skin, tone; };
layout(location=0) in vec3 C; layout(location=1) in vec3 N; layout(location=2) in vec3 G; layout(location=3) in vec4 was; layout(location=4) in vec4 is; layout(location=5) in float H;
layout(location=0) out vec4 o0; layout(location=1) out vec4 o1; layout(location=2) out vec4 o2; layout(location=3) out vec2 o3; layout(location=4) out uint o4;
void main(){ vec3 n=normalize(N); o0=vec4(C,.12+.10*H); o1=vec4(oct(n),oct(normalize(G))); o2=vec4(1.,1.,mix(.55,1.,H),0.); o3=(is.xy/is.w-was.xy/was.w)*.5; o4=0x8000u|skin; }
