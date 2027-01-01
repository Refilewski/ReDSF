#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
layout(push_constant,scalar) uniform Push { Frame f; };
layout(location=0) in vec4 T; layout(location=1) flat in vec4 C; layout(location=2) flat in uvec2 K; layout(location=3) in vec4 S; layout(location=0) out vec4 o;
void main(){
  vec4 t=mix(texture(TEX(K.x,SMOOTH),T.xy),texture(TEX(K.x,SMOOTH),T.zw),S.w); float a=t.a*C.a;
  if((K.y&4u)!=0u){ float z=texelFetch(tex2[f.depth],ivec2(gl_FragCoord.xy),0).r; if(z>0.) a*=clamp((f.near/z-f.near/gl_FragCoord.z)/.45,0.,1.); } // over how many metres is ours
  if((K.y&8u)!=0u){ o=vec4(t.rgb*C.rgb*a*1.5,0.); return; } // beyond the original: it adds light
  if(a<.01) discard; o=vec4(t.rgb*C.rgb*S.rgb*a,min(a,1.));
}
