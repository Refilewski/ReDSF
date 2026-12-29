#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
layout(push_constant,scalar) uniform Push { uint tex; float k; vec2 screen, at; vec4 turn, part; vec2 place, front; float zoom; uint wide; vec4 tint; };
layout(location=0) in vec2 T; layout(location=0) out vec4 o;
#ifdef CHART // the round map over the picture of its streets (street.vert). T: units of the 1280 wide screen from the player's arrow. tint: radius, middle of the disc, flat top (Dial in hud.rs)
void over(inout vec4 a, vec4 c, float cover){ c.a*=cover; a=vec4(c.rgb*c.a,c.a)+a*(1.-c.a); }
void main(){
  // Measured on the finished picture of the running game (2026-12-28): 0.6 black, towards the rim over 8 units all black; the rim 2.9 units wide, also along the top, lighter above than below. Unfolded all of it grows with the dial
  float R=tint.x, s=R/88.4, d=distance(T,vec2(0.,tint.y)), low=clamp((T.y-tint.z)/(120.*s),0.,1.), inside=clamp((R-d)*k+.5,0.,1.)*clamp((T.y-tint.z)*k+.5,0.,1.), outside=clamp((R+2.9*s-d)*k+.5,0.,1.)*clamp((T.y-tint.z+3.5*s)*k+.5,0.,1.);
  o=vec4(0.); over(o,vec4(vec3((177.-39.*low*low)/255.),1.),outside*(1.-inside)); over(o,vec4(0.,0.,0.,.6),inside);
  vec4 s_=textureLod(TEX(tex,EDGE),(T-part.xy)/part.zw,0.)*inside; o=s_+o*(1.-s_.a);
  over(o,vec4(0.,0.,0.,max(clamp((d-R)/(8.*s)+1.,0.,1.),clamp(1.-(T.y-tint.z)/(8.*s),0.,1.))),inside); o*=zoom; // zoom: how far the map has faded in
}
#else
// How much of a sign that hangs in the city is seen past what is nearer. wide - 1: the depth of the picture, which is drawn smaller than the screen; zoom: how near the sign is
float free(){ ivec2 most=textureSize(tex2[wide-1],0)-1; vec2 q=gl_FragCoord.xy/screen*vec2(most+1)-.5, part=fract(q); ivec2 b=ivec2(floor(q)); vec4 see; for(int i=0;i<4;i++) see[i]=step(texelFetch(tex2[wide-1],clamp(b+ivec2(i&1,i>>1),ivec2(0),most),0).r,zoom); return mix(mix(see.x,see.y,part.x),mix(see.z,see.w,part.x),part.y); }
void main(){ o=tint.a>0.?texture(TEX(tex,EDGE),T)*tint:textureLod(TEX(tex,SMOOTH),T,0.); if(wide>0) o*=free(); }
#endif
