#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
#ifdef VEIL // the layer before the sign of a token: at: its middle, r: its radius in pixels (Waves in hud.rs)
struct Corner { vec2 at; vec4 tint; vec2 uv; }; layout(buffer_reference,scalar) readonly buffer Corners { Corner c[]; };
layout(push_constant,scalar) uniform Waves { Corners from; vec2 screen, at; float r, clear, time, near; uvec4 tex; uint depth, rest; };
layout(location=0) out vec2 T; layout(location=1) out vec4 tint; layout(location=2) out vec2 Q;
void main(){ Corner c=from.c[gl_VertexIndex]; T=c.uv; tint=c.tint; Q=c.at; vec2 p=at+vec2(c.at.x,-c.at.y)*r; gl_Position=vec4(p.x/screen.x*2.-1.,1.-p.y/screen.y*2.,0.,1.); }
#else
layout(push_constant,scalar) uniform Push { uint tex; float k; vec2 screen, at; vec4 turn, part; vec2 place, front; float zoom; uint wide; vec4 tint; };
layout(location=0) out vec2 T;
void main(){ vec2 c=vec2(gl_VertexIndex&1,gl_VertexIndex>>1), p=mat2(turn.xy,turn.zw)*c+at; T=part.xy+part.zw*c; gl_Position=vec4(p.x/screen.x*2.-1.,1.-p.y/screen.y*2.,0.,1.); }
#endif
