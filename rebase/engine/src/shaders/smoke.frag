#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
struct Puff { vec3 pos; float size, turn, kind, alpha; };
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Puffs { Puff p[]; };
layout(push_constant,scalar) uniform Push { Frame f; Puffs puffs; uint tex; };
layout(location=0) in vec2 T; layout(location=1) in float A; layout(location=2) in vec3 R; layout(location=3) flat in float W; layout(location=4) in vec3 C; layout(location=0) out vec4 o;
void main(){ vec4 t=textureLod(TEX(tex,SMOOTH),T,0.); float a=t.a*A; { float z=texelFetch(tex2[f.depth],ivec2(gl_FragCoord.xy),0).r; if(z>0.){ float d=f.near/z-f.near/gl_FragCoord.z; a*=PLAIN?clamp(d*4.,0.,1.):smoothstep(0.,.45,d); } } /* no hard line where it meets the road; the game fades it over the last 0.25 m (basicParticles.fx, saturate(distance*4)) */ vec3 lit=!PLAIN?C:!CLOSED&&f.night<=0.?vec3(1.):min((f.air.around+f.air.sun*.22)/1.0+f.night*.02,vec3(1.3)); o=vec4((W>1.5?vec3(.022,.020,.019):mix(vec3(.5),vec3(.80,.85,.90),W))*lit*mix(.75,1.,t.r)*a,a); }
