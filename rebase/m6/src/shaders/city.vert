#version 460
#extension GL_GOOGLE_include_directive : require
#extension GL_ARB_shader_draw_parameters : require
#include "common.glsl"
layout(push_constant,scalar) uniform Push { Frame f; uint piece; };
#define RAYS_
#include "surface.glsl"
layout(location=0) out vec3 P; layout(location=1) out vec3 N; layout(location=2) out vec4 T; layout(location=3) out vec2 T3; layout(location=4) out vec4 L; layout(location=5) out float H; layout(location=6) flat out uint D; layout(location=7) out vec4 was; layout(location=8) out vec4 is; layout(location=9) out float deep_;
void main(){
  Piece p=Pieces(f.pieces).p[piece]; D=gl_InstanceIndex; Material m=Materials(f.materials).m[p.draws.d[D].material]; Vertex v=point(p.verts,gl_VertexIndex,(m.flags&LEAF)!=0);
  P=v.pos;
  if((m.flags&LEAF)!=0){ // leaf turned towards the camera
    float a=v.uv.z, r=v.uv.w;
    if(PLAIN){ // as in the game: each one turned and enlarged a little, lit at every corner, and the wind moves its upper ones
      a+=v.uv3.x; r*=v.uv3.y; vec3 o=r*(sin(a)*f.right+cos(a)*f.up), d=v.nrm*v.h*127.; P+=o; if(cos(a)>0.) P.xz+=sin(f.time*m.detailUv.z+d.x)*m.detailUv.w;
      d+=o; v.nrm=normalize(d); v.h=clamp(1.+d.y/m.detailUv.y,0.,1.);
    } else { P+=r*(cos(a)*f.right+sin(a)*f.up); crown(m,v); }
  }
  T=v.uv; T3=v.uv3; N=v.nrm; H=v.h; L=v.light;
  is=f.vp*vec4(P-f.eye,1.); deep_=max(is.w,0.); was=f.old*vec4(P-f.eyeOld,1.); gl_Position=is; gl_Position.xy+=f.jitter*is.w; gl_Position.z+=PLAIN?(m.push>0.?is.z*.0101:0.):m.push*is.w; // the game: 1 % closer
}
