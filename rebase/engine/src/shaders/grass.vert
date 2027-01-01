#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
// Tufts of ten blades, no points in memory (src/grass.rs). A blade: three pairs of points, the last pair is its tip, and two more that join it to the next one
layout(push_constant,scalar) uniform Push { Frame f; Words at; uint skin, tone; };
layout(location=0) out vec3 C; layout(location=1) out vec3 N; layout(location=2) out vec3 G; layout(location=3) out vec4 was; layout(location=4) out vec4 is; layout(location=5) out float H;
float dice1(float x){ return fract(sin(x*127.1)*43758.5453); }
void main(){
  uint i=gl_InstanceIndex*8u, v=gl_VertexIndex, blade=v>>3, k=clamp(int(v&7u)-1,0,5), row=k>>1; // the first and the last point twice: nothing is seen between two blades
  vec3 P=vec3(word(at,i),word(at,i+1u),word(at,i+2u)); vec2 n=vec2(word(at,i+3u),word(at,i+4u)); float tall=word(at,i+5u), seed=word(at,i+6u), keep=word(at,i+7u), s=seed*91.7+float(blade)*7.31, a=dice1(s)*6.2832, r=.17*sqrt(dice1(s+1.))*(1.+.5*(1.-keep));
  G=normalize(vec3(n.x,sqrt(max(1.-dot(n,n),.05)),n.y)); vec2 o=vec2(cos(a*3.7),sin(a*3.7))*r; vec3 foot=P+vec3(o.x,-(o.x*G.x+o.y*G.z)/max(G.y,.3),o.y); float far=distance(foot,f.eye), t=float(row)*.5;
  tall*=.65+.7*dice1(s+2.); tall*=1.-smoothstep(38.,51.,far); // it grows in, nothing springs up
  if((f.mode&SNOW)!=0) tall*=.45;
  // pressed down under the car, and by what has just gone over it
  vec3 L=foot-f.carAt.xyz; vec2 z=f.carFwd.xy, x=vec2(z.y,-z.x), q=vec2(dot(L.xz,x),dot(L.xz,z)); vec2 e=abs(q)-vec2(f.carFwd.w,f.carFwd.z); float under=(1.-smoothstep(-.1,.35,max(e.x,e.y)))*step(abs(L.y),1.6); tall*=1.-.72*under;
  float time=f.sea.x, gust=.5+.5*sin(P.x*.35+time*1.3+sin(P.z*.21+time*.7)*1.5), sway=(.10+.22*gust)*(.6+.4*sin(time*4.+s)); vec3 lean=vec3(cos(a),0.,sin(a))*(.28+.45*dice1(s+3.))+vec3(.8,0.,.45)*sway+vec3(x.x,0.,x.y)*sign(q.x)*under*1.5;
  vec3 side=normalize(vec3(-sin(a),0.,cos(a))+cross(normalize(f.eye-foot),vec3(0.,1.,0.))*1.2), up=normalize(G*.4+vec3(0.,1.,0.)); float wide=mix(.0042,.0085,dice1(s+4.))*(1.+far*.055)/sqrt(keep)*(1.-t*.55)*(row==2u?.12:1.);
  vec3 p=foot+up*tall*t*(1.-.18*t)+lean*tall*t*t*.9+side*wide*(float(k&1u)*2.-1.);
  vec2 m=P.xz*9.3005954e-5+.5; vec3 c=textureLod(TEX(tone,EDGE),m,1.).rgb; float y=luma(c); float dry=smoothstep(.35,.8,fract(seed*13.3)*.45+.55*(.5+.5*sin(P.x*.071+sin(P.z*.053)*2.))); vec3 own=mix(vec3(.060,.105,.022),vec3(.185,.165,.062),dry); c=mix(own,c*vec3(.95,1.08,.72),clamp(.35+.3*step(c.b,c.g),0.,.65)); c*=.75+.5*dice1(s+5.); if(dice1(s+6.)>.86) c=mix(c,vec3(.27,.22,.10),.7);
  if((f.mode&SNOW)!=0) c=mix(c,vec3(.62,.64,.68),.55+.4*t);
  C=c*mix(.42,1.25,t); H=t; N=normalize(G+lean*.35+side*(float(k&1u)*2.-1.)*.35); is=f.vp*vec4(p-f.eye,1.); was=f.old*vec4(p-f.eyeOld,1.); gl_Position=is; gl_Position.xy+=f.jitter*is.w;
}
