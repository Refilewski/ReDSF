#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
const float CARD=2.; // the same as in above.rs: the car on Shift's card is seen by a camera of its own, narrower than the one of the city
layout(push_constant,scalar) uniform Push { Frame f; uint piece, id; };
layout(location=0) out vec3 R; layout(location=1) out vec3 N; layout(location=2) out vec2 T; layout(location=3) out float A; layout(location=4) flat out uint D; layout(location=5) out vec4 was; layout(location=6) out vec4 is; layout(location=7) out vec4 H; layout(location=8) flat out uint G; layout(location=9) out vec3 O;
void main(){
  uint first=id&0x7fffffffu;
  Piece p=Pieces(f.pieces).p[piece]; Draw d=p.draws.d[gl_InstanceIndex]; CarMaterial m=CarMaterials(f.carMaterials).m[d.material+p.car-1u]; Move w=Moves(f.moves).m[first+d.move]; Words v=p.verts; uint i=gl_VertexIndex*9;
  vec4 q=vec4(uintBitsToFloat(v.w[i]),uintBitsToFloat(v.w[i+1]),uintBitsToFloat(v.w[i+2]),1.); vec3 n=vec3(uintBitsToFloat(v.w[i+3]),uintBitsToFloat(v.w[i+4]),uintBitsToFloat(v.w[i+5]));
  uint k=v.w[i+8];
  if(m.prog==4){ uint b=v.w[i+7]; float s=float(b>>16&255u)/255.; Move x=Moves(f.moves).m[first+(b&255u)], y=Moves(f.moves).m[first+(b>>8&255u)]; w.now=x.now*s+y.now*(1.-s); w.old=x.old*s+y.old*(1.-s); } // people: two bones move a point
  O=q.xyz; R=(w.now*q).xyz; N=mat3(w.now)*n; if(id>>31!=0u){ vec3 z=normalize(f.rz); N+=z*(dot(N,z)*(CARD*length(f.ry)-1.)); } T=unpackHalf2x16(v.w[i+6]); A=float(k&255u)/255.; G=k>>8&255u; H=vec4(unpackHalf2x16(v.w[i+7]),float(k>>16&255u)/255.,float(k>>24)/255.); D=d.material+p.car-1u;
  is=f.vp*vec4(R,1.); was=f.old*(w.old*q); gl_Position=is; gl_Position.xy+=f.jitter*is.w; gl_Position.z-=m.push*is.w;
}
