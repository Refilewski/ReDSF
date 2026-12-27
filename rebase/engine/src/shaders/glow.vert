#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
// The street lamps themselves at night: small balls of light, never smaller than a pixel, so the far ones make the lights of the city
layout(push_constant,scalar) uniform Push { Frame f; Words at; };
layout(location=0) out vec2 T; layout(location=1) flat out vec3 C;
void main(){
  uint i=gl_InstanceIndex*3; vec3 R=vec3(uintBitsToFloat(at.w[i]),uintBitsToFloat(at.w[i+1]),uintBitsToFloat(at.w[i+2]))-f.eye; float far=length(R), px=far*2.*length(f.up)*.55/f.size.y, r=.62, w=max(r,px*1.3); vec4 p=f.vp*vec4(R,1.); T=vec2(gl_VertexIndex&1,gl_VertexIndex>>1)*2.-1.;
  C=lampColour(gl_InstanceIndex)*f.night*9.*min(r*r/(w*w)*3.,1.)*exp(-far*f.air.hazeMost*1.6e-4)*(1.-smoothstep(3500.,6000.,far)); if(p.w<.3||C.g<.002){ gl_Position=vec4(2.,2.,2.,1.); return; }
  p=f.vp*vec4(R-R/far*.5+(f.right*T.x+f.up*T.y)*w,1.); gl_Position=p; gl_Position.xy+=f.jitter*p.w;
}
