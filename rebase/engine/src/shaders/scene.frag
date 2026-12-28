#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Numbers { float v[]; };
layout(push_constant,scalar) uniform Push { Numbers at, masks; vec2 screen; float k; uint tex, count, light; };
layout(location=0) in vec2 P; layout(location=1) in vec2 T; layout(location=2) in vec4 C; layout(location=0) out vec4 o;
void main(){
  o=clamp(C,0.,1.); if(tex!=~0u) o*=texture(TEX(tex,EDGE),T);
  if(count>0){ // seen only where one of the masks is: 6 numbers from the screen to the mask, 4 its part of the picture, 1 the picture
    float seen=0.; for(int i=0;i<count;i++){ int m=i*11; vec2 q=vec2(masks.v[m]*P.x+masks.v[m+1]*P.y+masks.v[m+2],masks.v[m+3]*P.x+masks.v[m+4]*P.y+masks.v[m+5]); if(any(lessThan(q,vec2(0.)))||any(greaterThan(q,vec2(1.)))) continue;
      uint t=floatBitsToUint(masks.v[m+10]); seen=max(seen,t==~0u?1.:smoothstep(.35,.65,textureLod(TEX(t,EDGE),mix(vec2(masks.v[m+6],masks.v[m+7]),vec2(masks.v[m+8],masks.v[m+9]),q),0.).a)); }
    o.a*=seen;
  }
  o.rgb*=o.a; if(light!=0) o.a=0.; // light is added to what is behind it
}
