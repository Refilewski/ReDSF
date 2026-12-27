#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
struct Puff { vec3 pos; float size, turn, kind, alpha; };
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Puffs { Puff p[]; };
layout(push_constant,scalar) uniform Push { Frame f; Puffs puffs; uint tex; };
layout(location=0) in vec2 T; layout(location=1) in float A; layout(location=2) in vec3 R; layout(location=0) out vec4 o;
void main(){ vec4 t=textureLod(TEX(tex,SMOOTH),T,0.); float a=t.a*A; vec3 lit=PLAIN&&!CLOSED&&f.night<=0.?vec3(1.):min((f.air.around+f.air.sun*.22)/1.0+f.night*.02,vec3(1.3)); o=vec4(vec3(.5)*lit*mix(.75,1.,t.r)*a,a); }
