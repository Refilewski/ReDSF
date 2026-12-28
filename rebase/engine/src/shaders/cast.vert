#version 460
#extension GL_GOOGLE_include_directive : require
#extension GL_ARB_shader_draw_parameters : require
#include "common.glsl"
// What the sun sees, for the shadows of cards without rays (shadow.rs). The frame here is the sun's own: vp, right and up are those of its view
#ifdef BODY
// The simple body of a car that throws the game's shadow: three numbers a corner, in the car's own space
layout(push_constant,scalar) uniform Push { Frame f; Words at; uint move; };
void main(){ uint i=gl_VertexIndex*3; vec4 q=vec4(uintBitsToFloat(at.w[i]),uintBitsToFloat(at.w[i+1]),uintBitsToFloat(at.w[i+2]),1.); gl_Position=f.vp*vec4((Moves(f.moves).m[move].now*q).xyz,1.); }
#else
layout(push_constant,scalar) uniform Push { Frame f; uint piece; };
#define RAYS_
#include "surface.glsl"
layout(location=0) out vec4 T; layout(location=1) out vec4 L; layout(location=2) flat out uint D;
void main(){
  Piece p=Pieces(f.pieces).p[piece]; D=gl_InstanceIndex; Material m=Materials(f.materials).m[p.draws.d[D].material]; Vertex v=point(p.verts,gl_VertexIndex,(m.flags&LEAF)!=0); vec3 P=v.pos;
  if((m.flags&LEAF)!=0){ float a=v.uv.z+v.uv3.x, r=v.uv.w*v.uv3.y; P+=r*(sin(a)*f.right+cos(a)*f.up); if(cos(a)>0.) P.xz+=sin(f.time*m.detailUv.z+v.nrm.x*v.h*127.)*m.detailUv.w; } // a leaf is turned towards who looks, here the sun; the wind as in city.vert
  T=v.uv; L=v.light; gl_Position=f.vp*vec4(P-f.eye,1.);
}
#endif
