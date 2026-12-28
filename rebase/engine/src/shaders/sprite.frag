#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
layout(push_constant,scalar) uniform Push { uint tex; float k; vec2 screen, at; vec4 turn, part; vec2 place, front; float zoom; uint wide; vec4 tint; };
layout(location=0) in vec2 T; layout(location=0) out vec4 o;
#ifdef MAP // T: units of the 270 wide canvas
const vec2 C=vec2(135.,69.6); const float R=88.4, TOP=37.5, ME=107.;
void over(inout vec4 a, vec4 c, float cover){ c.a*=cover; a=vec4(c.rgb*c.a,c.a)+a*(1.-c.a); }
void main(){
  float d=distance(T,C), below=clamp((T.y-TOP)*k+.5,0.,1.), disc=clamp((96.-d)*k+.5,0.,1.), inside=clamp((R-d)*k+.5,0.,1.)*below;
  o=vec4(0.); over(o,vec4(0.,0.,0.,46./255.),disc);
  float t=clamp((d-R)/(96.-R),0.,1.); vec4 mid=vec4(vec3(160.),176.)/255.; // grey rim, only beside and below the map
  over(o, t<.6 ? mix(vec4(vec3(150./255.),1.),mid,t/.6) : mix(mid,vec4(vec3(160./255.),0.),(t-.6)/.4), disc*below);
  o*=1.-inside; over(o,vec4(58.,58.,60.,204.)/255.,inside);
  vec2 q=T-vec2(C.x,ME), m=(place+zoom*vec2(-front.y*q.x-front.x*q.y, front.x*q.x-front.y*q.y))/2048.;
  { vec4 s=(wide!=0?texture(TEX(tex,TILES),m,-2.):textureLod(TEX(tex,TILES),m,0.))*inside; o=s+o*(1.-s.a); }
  over(o,vec4(0.,0.,0.,240./255.*clamp((d-R+9.)/9.,0.,1.)),inside);
  if(T.y<TOP+9.) over(o,vec4(0.,0.,0.,240./255.*clamp(1.-(T.y-TOP)/9.,0.,1.)),inside);
}
#elif defined CHART // the whole city, seen from zoom metres above the player with the camera leaning 10 degrees forward, as the game does (minimapSupport.lua). tint: how far it is unfolded, width and height
void main(){
  vec2 q=vec2(T.x*2.-1.,1.-T.y*2.)*.7400*vec2(1.,tint.z/tint.y); const float C=.98481, S=.17365;
  float t=zoom/(C-q.y*S), ahead=t*(S+q.y*C), side=t*q.x; vec2 m=place+ahead*front+side*vec2(-front.y,front.x), uv=(m-vec2(-6820.,-5420.))/10240.;
  float road=any(greaterThan(abs(uv-.5),vec2(.5)))?0.:texture(TEX(tex,EDGE),uv).r;
  vec2 b=(.5-abs(T-.5))*tint.yz; float edge=min(b.x,b.y), in_=clamp((edge-2.)*k+.5,0.,1.), shade=clamp((edge-2.)/26.,0.,1.);
  vec3 c=mix(vec3(58.,58.,60.)/255.*.62,vec3(1.),road)*mix(.45,1.,shade); float a=mix(.86,1.,road); vec4 rim=vec4(vec3(160./255.),1.);
  o=mix(rim,vec4(c*a,a),in_)*min(1.,tint.x*4.);
}
#else
void main(){ o=tint.a>0.?texture(TEX(tex,EDGE),T)*tint:textureLod(TEX(tex,SMOOTH),T,0.); }
#endif
