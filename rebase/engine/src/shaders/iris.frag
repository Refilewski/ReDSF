#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
// A ring of the eye in Shift is added to the picture. One that bends adds the picture once more, moved by the bumps, with its own colours and sparks. The game's picture has 8 bits, so what is added is cut off at 1 before it is multiplied
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Numbers { float v[]; };
layout(push_constant,scalar) uniform Push { Numbers at; vec4 turn; vec2 give, run; vec4 by, often, time; float light; uint seen, tex[3], bends, mask; float hole; };
layout(location=0) in vec2 T; layout(location=1) in vec4 C; layout(location=0) out vec4 o;
void main(){
  float light_=light;
  vec4 own=texture(TEX(tex[0],bends!=0?EDGE:REPEAT),T+run); float gap=1.-own.a*C.a; own*=C; vec3 c=own.rgb;
  if(bends!=0){
    vec2 bump=texture(TEX(tex[1],REPEAT),T*often.xy+time.xy).rg*2.-1., q=gl_FragCoord.xy/vec2(textureSize(tex2[seen],0));
    c=(textureLod(TEX(seen,SMOOTH),q+bump*by.x,0.).rgb+texture(TEX(tex[2],REPEAT),T*often.zw+time.zw).rgb*gap*by.w)*by.y+own.rgb*by.z;
  }
  if(hole>0.){ // for the car on the card, in the lower right corner of a wider window too
    vec2 s=vec2(textureSize(tex2[seen],0)), p=(gl_FragCoord.xy-vec2(s.x,s.y*.5))/s.y; light_*=1.-hole*texture(TEX(mask,EDGE),.5+vec2(p.x*9./16.+.5,p.y)/1.035).a;
  }
  o=vec4(clamp(c,0.,1.)*clamp(own.a*light_,0.,1.),0.);
}
