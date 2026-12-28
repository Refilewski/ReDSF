#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
layout(push_constant,scalar) uniform Push { Frame f; Words at; uint tex, cols, rows, glow, axial; };
layout(location=0) in vec2 T; layout(location=1) flat in vec4 C; layout(location=0) out vec4 o;
void main(){ vec4 t=texture(TEX(tex,SMOOTH),T); float a=t.a*C.a; if(glow!=0u){ o=vec4(t.rgb*C.rgb*a*2.,0.); return; } if(a<.01) discard; vec3 lit=PLAIN&&!CLOSED&&f.night<=0.?vec3(.9):min(f.air.around+f.air.sun*.35+f.night*.03,vec3(1.3)); o=vec4(t.rgb*C.rgb*lit*a,a); }
