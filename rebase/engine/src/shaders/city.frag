#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
layout(push_constant,scalar) uniform Push { Frame f; uint piece; };
#include "surface.glsl"
#include "waves.glsl"
layout(location=0) in vec3 P; layout(location=1) in vec3 N; layout(location=2) in vec4 T; layout(location=3) in vec2 T3; layout(location=4) in vec4 L; layout(location=5) in float H; layout(location=6) flat in uint D; layout(location=7) in vec4 was; layout(location=8) in vec4 is; layout(location=9) in float deep_; // deep_: depth for the haze, never below 0 at a corner, so a big triangle that goes under the camera has more of it, as in the game
#ifdef FORWARD
layout(location=0) out vec4 o;
#else
layout(location=0) out vec4 o0; layout(location=1) out vec4 o1; layout(location=2) out vec4 o2; layout(location=3) out vec2 o3; layout(location=4) out uint o4;
#endif
#ifndef FORWARD
// The relief of a wall: a ray goes down through the height map (src/relief.rs) to the first thing it meets, then from there to the sun. Depth counts from the highest point
const float RELIEF=.22; // metres from the highest to the deepest
struct Wall { vec2 at; vec3 n; float shade, open; }; // open: how much of the light from around gets there
Wall wall(Material m, vec3 R, vec3 N, float far){
  Wall w; w.at=T.xy; w.n=N; w.shade=0.; w.open=1.; vec3 E=-R/far, dx=dFdx(R), dy=dFdy(R), a=cross(dy,N), b=cross(N,dx); float det=dot(dx,a), k=f.relief*(1.-smoothstep(90.,170.,far)); if(abs(det)<1e-12||k<=0.) return w;
  vec3 U=(a*gx_.x+b*gy_.x)/det, V=(a*gx_.y+b*gy_.y)/det; float ne=max(dot(E,N),.12), size=RELIEF*k, lod=clamp(.5*log2(max(dot(gx_,gx_),dot(gy_,gy_)))+log2(112.),0.,3.); vec2 tile=floor(L.zw*255.+.5)/32.+1./512.;
  #define DEEP(q) textureLod(TEX(m.height,REPEAT),fract(q)*112./4096.+tile,lod).r
  vec3 t=(-E+N*dot(E,N))/ne*size; vec2 all=vec2(dot(t,U),dot(t,V)); float n=mix(28.,10.,ne), h=0., was=0., s=0.; vec2 q=T.xy;
  // the wall itself lies .10 m under the highest point: start above it, so that things stand out and the windows go in
  vec2 from=T.xy-all*(.10/RELIEF); for(int i=0;i<30;i++){ q=from+all*s; h=DEEP(q); if(h<=s||s>=1.) break; was=h-s; s+=1./n; }
  float c=clamp((s-h)/max(s-h+was,1e-4),0.,1.); s-=c/n; q=from+all*s; h=DEEP(q); w.at=q;
  float e=exp2(lod)/112.; vec2 grad=vec2(DEEP(q+vec2(e,0.))-DEEP(q-vec2(e,0.)),DEEP(q+vec2(0.,e))-DEEP(q-vec2(0.,e)))*size/(2.*e); vec3 slope=U*grad.x+V*grad.y; slope*=.75/max(1.,length(slope)); w.n=normalize(N+slope);
  float nl=dot(SUNDIR,N); if(nl>.03){ vec3 l=(SUNDIR-N*nl)/nl*size; vec2 step_=vec2(dot(l,U),dot(l,V)); float r=h; for(int i=1;i<=10;i++){ float p=float(i)/10.*h; w.shade=max(w.shade,clamp((h-p-DEEP(q+step_*p))*size*60.,0.,1.)); } }
  float wide=max(h-textureLod(TEX(m.height,REPEAT),fract(q)*112./4096.+tile,3.).r,0.); w.open=1.-.6*clamp(wide*2.,0.,1.)*min(k,1.); return w;
}
#endif
void main(){
  Piece p=Pieces(f.pieces).p[piece]; uint id=p.draws.d[D].material; Material m=Materials(f.materials).m[id]; Cell c=Cells(f.cells).c[p.cell];
  gx_=dFdx(T.xy); gy_=dFdy(T.xy); vec4 T_=T;
  if(PLAIN&&!gl_FrontFacing&&(m.flags&LEAF)==0) discard; // the game never draws the back of anything in the city, fences have a sheet for each side
#ifndef FORWARD
  bool deep=m.height!=NONE&&f.relief>0.; Wall w; if(deep){ w=wall(m,P-f.eye,normalize(N),distance(P,f.eye)); T_.xy=w.at; }
#endif
  if(!PLAIN&&(m.flags&WATER)!=0&&abs(P.y)<.7&&distance(P.xz,f.eye.xz)<SEA_FAR*.985) discard; // there the sea has waves, see sea.vert
  Surface s=city(f,m,c,P,T_,T3,L,H,N,gl_FrontFacing); if(s.cut) discard;
  if(PLAIN&&distance(P.xz,f.eye.xz)>8500.-.153*(P.y-f.eye.y+85.)) discard; // the game's sky is a dome with a radius of 8.5 km and hides what is behind it
#ifdef FORWARD
  float far=distance(f.eye,P), a=s.alpha*(m.fade.y>0.?1.-smoothstep(m.fade.x,m.fade.y,far):1.); if(PLAIN&&m.fade.y>0.) a=clamp((m.fade.y-far)/(m.fade.y-m.fade.x),0.,1.); // wires in the game: only the distance counts
  o=vec4(min(haze(f,original(m,s,normalize(f.eye-P)),PLAIN?deep_:far,normalize(P-f.eye)),6.)*a,a);
#else
  vec3 g=normalize(cross(dFdx(P-f.eye),dFdy(P-f.eye))); if(dot(g,f.eye-P)<0.) g=-g;
  if(!PLAIN&&(m.flags&(ATLAS|WINDOW))!=0){ vec3 a=normalize(N); if(dot(a,g)>.999) g=a; } // a flat wall: the same direction in every pixel, or the rooms behind its windows fall apart, see room()
  float shade=s.pane; if(deep){ s.n=w.n; shade=w.shade; s.extra=w.open; }
  if(PLAIN&&(m.flags&(WINDOW|LEAF))==0) s.extra=clamp((deep_-is.w)/HAZED,0.,1.);
  o0=vec4(s.albedo,s.gloss); o1=vec4(oct(s.n),oct(g)); o2=vec4(s.amb,s.sun,s.extra,shade); o3=(is.xy/is.w-was.xy/was.w)*.5; o4=id;
#endif
}
