#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
layout(push_constant,scalar) uniform Push { Frame f; uint piece; };
layout(location=0) out vec3 R; layout(location=1) out vec3 N; layout(location=2) out vec2 T; layout(location=3) out float A; layout(location=4) flat out uint D; layout(location=5) out vec4 was; layout(location=6) out vec4 is; layout(location=7) out vec3 H; layout(location=8) flat out uint G;
void main(){
  Piece p=Pieces(f.pieces).p[piece]; Draw d=p.draws.d[gl_InstanceIndex]; CarMaterial m=CarMaterials(f.carMaterials).m[d.material]; Move w=Moves(f.moves).m[d.move]; Words v=p.verts; uint i=gl_VertexIndex*9;
  vec4 q=vec4(uintBitsToFloat(v.w[i]),uintBitsToFloat(v.w[i+1]),uintBitsToFloat(v.w[i+2]),1.); vec3 n=vec3(uintBitsToFloat(v.w[i+3]),uintBitsToFloat(v.w[i+4]),uintBitsToFloat(v.w[i+5]));
  R=(w.now*q).xyz; N=mat3(w.now)*n; T=unpackHalf2x16(v.w[i+6]); uint k=v.w[i+8]; A=float(k&255u)/255.; G=k>>8&255u; H=vec3(unpackHalf2x16(v.w[i+7]),float(k>>16)/65535.); D=d.material;
  is=f.vp*vec4(R,1.); was=f.old*(w.old*q); gl_Position=is; gl_Position.xy+=f.jitter*is.w; gl_Position.z-=m.push*f.coat.z*is.w;
}
