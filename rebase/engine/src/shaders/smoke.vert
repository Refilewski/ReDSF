#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
struct Puff { vec3 pos; float size, turn, kind, alpha; };
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Puffs { Puff p[]; };
layout(push_constant,scalar) uniform Push { Frame f; Puffs puffs; uint tex; };
layout(location=0) out vec2 T; layout(location=1) out float A; layout(location=2) out vec3 R;
void main(){
  Puff u=puffs.p[gl_InstanceIndex]; vec2 c=vec2(gl_VertexIndex&1,gl_VertexIndex>>1), q=c*2.-1.; float s=sin(u.turn), k=cos(u.turn); q=mat2(k,s,-s,k)*q*u.size;
  T=vec2((u.kind+mix(.03,.97,c.x))*.25,1.-c.y); A=u.alpha; R=u.pos-f.eye+f.right*q.x+f.up*q.y; gl_Position=f.vp*vec4(R,1.); gl_Position.xy+=f.jitter*gl_Position.w;
}
