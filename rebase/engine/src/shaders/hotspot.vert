#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
struct Corner { vec3 p; vec4 colour; vec2 uv; };
layout(buffer_reference,scalar) readonly buffer Mesh { Corner c[]; };
layout(push_constant,scalar) uniform GarageDraw {
    mat4 vp; Mesh vertices; uvec3 images; uint depth;
    float time, alpha; vec4 scroll, effect;
};
layout(location=0) out vec4 tint;
layout(location=1) out vec2 uv;
layout(location=2) out vec3 projected;
void main() {
    Corner v = vertices.c[gl_VertexIndex];
    gl_Position = vp * vec4(v.p * 9., 1.);
    projected = gl_Position.xyw;
    tint = v.colour;
    uv = v.uv;
}
