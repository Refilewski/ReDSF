#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
layout(push_constant,scalar) uniform Push { Frame f; };
#include "waves.glsl"
layout(location=0) in vec3 P; layout(location=1) in vec4 was; layout(location=2) in vec4 is;
layout(location=0) out vec4 o0; layout(location=1) out vec4 o1; layout(location=2) out vec4 o2; layout(location=3) out vec2 o3; layout(location=4) out uint o4;
void main(){
  if(!wetAt(P.xz)) discard; vec2 l=P.xz-f.carAt.xz; vec2 q=vec2(dot(l,vec2(f.carFwd.y,-f.carFwd.x)),dot(l,f.carFwd.xy)); if(f.sea.z>1.&&all(lessThan(abs(q),vec2(f.carFwd.w*.74,f.carFwd.z*.62)*(f.sea.z-1.)))) discard; // the cabin stays dry; a car that leans far has no hole in the water, it would be seen beside the body
  vec3 g=normalize(cross(dFdx(P-f.eye),dFdy(P-f.eye))); if(g.y<0.) g=-g; o0=vec4(.02,.06,.06,0.); o1=vec4(oct(g),oct(vec3(0.,1.,0.))); o2=vec4(1.,1.,1.,0.); o3=(is.xy/is.w-was.xy/was.w)*.5; o4=f.seaId;
}
