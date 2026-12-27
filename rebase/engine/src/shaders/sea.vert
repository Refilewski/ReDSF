#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
// Rings around the camera, closer to each other near it, moved up and down by the waves
layout(push_constant,scalar) uniform Push { Frame f; };
#include "waves.glsl"
layout(location=0) out vec3 P; layout(location=1) out vec4 was; layout(location=2) out vec4 is;
void main(){
  const uvec2 C[6]=uvec2[6](uvec2(0,0),uvec2(1,0),uvec2(0,1),uvec2(1,0),uvec2(1,1),uvec2(0,1)); uvec2 c=C[gl_VertexIndex%6]; float r=gl_InstanceIndex+c.y==0?0.:.3*pow(SEA_FAR/.3,float(gl_InstanceIndex+c.y)/280.), a=float(gl_VertexIndex/6+c.x)*6.2831853/400., wide=max(r*.028,.02);
  P=vec3(f.eye.x+cos(a)*r,0.,f.eye.z+sin(a)*r); P.y=swell(P.xz,wide)*(1.-smoothstep(.6*SEA_FAR,SEA_FAR,r)); is=f.vp*vec4(P-f.eye,1.); was=f.old*vec4(P-f.eyeOld,1.); gl_Position=is; gl_Position.xy+=f.jitter*is.w;
}
