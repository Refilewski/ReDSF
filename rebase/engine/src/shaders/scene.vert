#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
// The game's own interface (scenes.rs). A corner: place, place in the picture, colour
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Numbers { float v[]; };
layout(push_constant,scalar) uniform Push { Numbers at, masks; vec2 screen; float k; uint tex, count, light; };
layout(location=0) out vec2 P; layout(location=1) out vec2 T; layout(location=2) out vec4 C;
void main(){ int i=gl_VertexIndex*8; P=vec2(at.v[i],at.v[i+1]); T=vec2(at.v[i+2],at.v[i+3]); C=vec4(at.v[i+4],at.v[i+5],at.v[i+6],at.v[i+7]); vec2 p=P*k; gl_Position=vec4(p.x/screen.x*2.-1.,1.-p.y/screen.y*2.,0.,1.); }
