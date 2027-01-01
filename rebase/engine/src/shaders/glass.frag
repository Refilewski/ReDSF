#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
// A piece of thick glass over the finished picture (glass.rs): what lies behind is soft, bent along the rounded edge, a little split into colours there, with light on the rim. Drawn by sprite.vert.
// tex: the picture behind, half as large, with smaller versions; k: pixels for one unit; place: width and height in pixels; front: the radius of the corners and how far the upper edge lies to the right; zoom: how much it is there; tint: the colour of the glass, a: how much of it
layout(push_constant,scalar) uniform Push { uint tex; float k; vec2 screen, at; vec4 turn, part; vec2 place, front; float zoom; uint wide; vec4 tint; };
layout(location=0) in vec2 T; layout(location=0) out vec4 o;
float away(vec2 p){ vec2 q=abs(p)-place*.5+front.x; return length(max(q,0.))+min(max(q.x,q.y),0.)-front.x; }
// 9 places around one of a smaller version: without them its coarse points would show
vec3 soft(vec2 uv, float lod){ vec2 e=exp2(lod)*.75/vec2(textureSize(TEX(tex,EDGE),0)); vec3 c=vec3(0.); for(int y=-1;y<=1;y++) for(int x=-1;x<=1;x++) c+=textureLod(TEX(tex,EDGE),clamp(uv+vec2(x,y)*e,0.,1.),lod).rgb*float((2-abs(x))*(2-abs(y))); return c/16.; }
void main(){
  vec2 p=(T-.5)*place; float d=away(p), e=.75; vec2 n=vec2(away(p+vec2(e,0.))-away(p-vec2(e,0.)),away(p+vec2(0.,e))-away(p-vec2(0.,e))); n/=max(length(n),1e-4);
  float rim=min(min(place.x,place.y)*.45,16.*k), t=clamp(1.+d/rim,0.,1.), bend=1.-sqrt(max(1.-t*t,0.)), lod=mix(log2(max(5.*k,1.)),log2(max(1.6*k,1.)),t);
  vec2 uv=gl_FragCoord.xy/screen, by=-n*bend*rim*1.5/screen;
  vec3 c=vec3(soft(uv+by*1.12,lod).r,soft(uv+by,lod).g,soft(uv+by*.88,lod).b);
  c=max(mix(vec3(dot(c,vec3(.2126,.7152,.0722))),c,1.35),0.); c=mix(c,tint.rgb,tint.a*mix(1.,.8,bend));
  // the light comes from the upper left, and a weaker one leaves at the lower right
  float line=smoothstep(-2.2*k,-.6*k,d), lit=dot(n,normalize(vec2(-.45,-.9))); c+=line*(.5*pow(max(lit,0.),2.)+.22*pow(max(-lit,0.),2.)+.05); c+=.07*bend*max(lit,0.)+.035*(1.-T.y)*(1.-t);
  float there=clamp(.5-d,0.,1.)*zoom; o=vec4(clamp(c,0.,1.)*there,there);
}
