#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
struct Puff { vec3 pos; float size, turn, kind, alpha; };
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Puffs { Puff p[]; };
layout(push_constant,scalar) uniform Push { Frame f; Puffs puffs; uint tex; };
#ifdef TRACE
#define RAYS_
#include "surface.glsl"
#include "trace.glsl"
#endif
layout(location=0) out vec2 T; layout(location=1) out float A; layout(location=2) out vec3 R; layout(location=3) flat out float W; layout(location=4) out vec3 C; // W: 1 water or snow, whiter than smoke; 2 a burning engine, darker. C: its light in the modern look
void main(){
  Puff u=puffs.p[gl_InstanceIndex]; vec2 c=vec2(gl_VertexIndex&1,gl_VertexIndex>>1), q=c*2.-1.; float s=sin(u.turn), k=cos(u.turn); q=mat2(k,s,-s,k)*q*u.size;
  W=step(3.5,u.kind)+step(7.5,u.kind); T=vec2((mod(u.kind,4.)+mix(.03,.97,c.x))*.25,1.-c.y); A=u.alpha*(W<.5?mix(1.,.45,f.night):1.); R=u.pos-f.eye+f.right*q.x+f.up*q.y; gl_Position=f.vp*vec4(R,1.); gl_Position.xy+=f.jitter*gl_Position.w; C=vec3(0.);
#ifdef TRACE
  if(!PLAIN){ // each corner asks whether the sun gets there, so a cloud of smoke goes dark in the shade of a house; against the sun it shines
    vec3 P=R+f.eye, d=normalize(R), no; P.y=max(P.y,u.pos.y-.05); float sun=CLOSED?1.:shut(P,SUNDIR,600.)?0.:shade(f,P); vec3 up=f.air.around; C=mix(vec3(luma(up)),up,.3)*1.1+f.air.sun*(.05+sun*(.20+.45*pow(max(dot(d,SUNDIR),0.),5.)))+f.night*.02+lamps(f,P,vec3(0.,1.,0.),-d,2.,no)*mix(.22,.10,f.night); C=min(C,vec3(1.5)); }
#endif
}
