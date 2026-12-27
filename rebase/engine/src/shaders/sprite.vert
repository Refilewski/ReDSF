#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
layout(push_constant,scalar) uniform Push { uint tex; float k; vec2 screen, at; vec4 turn, part; vec2 place, front; float zoom; uint wide; vec4 tint; };
layout(location=0) out vec2 T;
void main(){ vec2 c=vec2(gl_VertexIndex&1,gl_VertexIndex>>1), p=mat2(turn.xy,turn.zw)*c+at; T=part.xy+part.zw*c; gl_Position=vec4(p.x/screen.x*2.-1.,1.-p.y/screen.y*2.,0.,1.); }
