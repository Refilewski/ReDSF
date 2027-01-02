#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
layout(location=0) in vec2 T; layout(location=1) in float A; layout(location=2) flat in float Z; layout(location=3) flat in vec3 C; layout(location=0) out vec4 o;
layout(push_constant,scalar) uniform Push { Frame f; float dt, bright; };
void main(){ // on the finished picture, which may be larger than what was drawn
  ivec2 p=min(ivec2(gl_FragCoord.xy/f.full*f.size),ivec2(f.size)-1); if(texelFetch(tex2[f.depth],p,0).r>Z) discard; bool snow=(f.mode&SNOW)!=0; float x=T.x*T.x, a=A*(1.-x)*(snow?smoothstep(0.,.25,T.y)*smoothstep(1.,.6,T.y):(.45+.55*smoothstep(.0,.5,x))*smoothstep(0.,.75,T.y)*smoothstep(1.,.86,T.y)); /* a drop: bright at its head, thin behind, clearer in the middle like a lens */ o=vec4(C*a,snow&&f.night>0.?a*.15:a); // a flake at night only adds light, it is never darker than what is behind it
}
