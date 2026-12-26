#version 460
#extension GL_GOOGLE_include_directive : require
#extension GL_ARB_shader_draw_parameters : require
#include "common.glsl"
layout(push_constant,scalar) uniform Push { Frame f; uint piece; };
#define RAYS_
#include "surface.glsl"
layout(location=0) out vec3 P; layout(location=1) out vec3 N; layout(location=2) out vec4 T; layout(location=3) out vec2 T3; layout(location=4) out vec4 L; layout(location=5) out float H; layout(location=6) flat out uint D; layout(location=7) out vec4 was; layout(location=8) out vec4 is;
void main(){
  Piece p=Pieces(f.pieces).p[piece]; D=gl_InstanceIndex; Material m=Materials(f.materials).m[p.draws.d[D].material]; Vertex v=point(p.verts,gl_VertexIndex);
  P=v.pos; T=v.uv; T3=v.uv3; N=v.nrm; H=v.h; L=v.light;
  if((m.flags&LEAF)!=0) P+=v.uv.w*(cos(v.uv.z)*f.right+sin(v.uv.z)*f.up);   // leaf turned towards the camera
  is=f.vp*vec4(P-f.eye,1.); was=f.old*vec4(P-f.eyeOld,1.); gl_Position=is; gl_Position.xy+=f.jitter*is.w; gl_Position.z+=m.push*is.w;
}
