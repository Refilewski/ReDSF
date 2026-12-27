#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
// The shadow under the car in the original look: a sheet laid on the ground
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Sheet { float v[]; };
layout(push_constant,scalar) uniform Push { Frame f; Sheet s; float push; vec2 half_, sweep; uint soft; float wide, from, to; uint sunny; };
layout(location=0) out vec2 L; layout(location=1) out vec3 R; layout(location=2) out float A;
void main(){ int i=gl_VertexIndex*6; R=vec3(s.v[i],s.v[i+1],s.v[i+2]); L=vec2(s.v[i+3],s.v[i+4]); A=s.v[i+5]; gl_Position=f.vp*vec4(R,1.); gl_Position.xy+=f.jitter*gl_Position.w; gl_Position.z+=push*gl_Position.w; }
