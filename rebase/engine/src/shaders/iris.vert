#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
// A ring of the eye in Shift (iris.rs)
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Numbers { float v[]; };
layout(push_constant,scalar) uniform Push { Numbers at; vec4 turn; vec2 give, run; vec4 by, often, time; float light; uint seen, tex[3], bends, mask; float hole; };
layout(location=0) out vec2 T; layout(location=1) out vec4 C;
void main(){ int i=gl_VertexIndex*8; vec2 p=vec2(at.v[i],-at.v[i+1]); T=vec2(at.v[i+2],at.v[i+3]); C=vec4(at.v[i+4],at.v[i+5],at.v[i+6],at.v[i+7]); gl_Position=vec4(mat2(turn.x,turn.z,turn.y,turn.w)*p+give,0.,1.); }
