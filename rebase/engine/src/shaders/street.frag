#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
// mask: the part of the city that is open in a mission (locks.rs), 0: all of it. REST: what the game gives its shader for the small map (0xD97E70), a colour and how much is left of the street; that the four numbers go together like this is a guess
layout(push_constant,scalar) uniform Push { uvec2 at, order; vec3 pos; vec2 look; vec4 view, frame; vec3 alley; uint mask; };
layout(location=0) in vec3 C; layout(location=1) in vec2 at2; layout(location=0) out vec4 o;
const vec4 REST=vec4(0.,0.,.0225,.23);
void main(){ o=vec4(mask==0?C:mix(mix(REST.rgb,C,REST.a),C,texture(TEX(mask-1,EDGE),at2).r),1.); }
