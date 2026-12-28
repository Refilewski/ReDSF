#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
#ifdef SOLID
void main(){}
#else
// Holes in fences and leaves let the sun through
layout(push_constant,scalar) uniform Push { Frame f; uint piece; };
layout(location=0) in vec4 T; layout(location=1) in vec4 L; layout(location=2) flat in uint D;
void main(){
  Material m=Materials(f.materials).m[Pieces(f.pieces).p[piece].draws.d[D].material]; if(m.alphaRef<0.||m.diffuse==NONE) return; vec2 x=dFdx(T.xy), y=dFdy(T.xy);
  float a=(m.flags&ATLAS)!=0?textureGrad(TEX(m.diffuse,REPEAT),fract(T.xy)*112./4096.+floor(L.zw*255.+.5)/32.+1./512.,x*112./4096.,y*112./4096.).a:textureGrad(TEX(m.diffuse,REPEAT),T.xy,x,y).a; if(a<m.alphaRef) discard;
}
#endif
