#version 460
#extension GL_GOOGLE_include_directive : require
#ifdef WHOLE
#define ORIGINAL_LIGHT
#endif
#include "common.glsl"
layout(push_constant,scalar) uniform Push { Frame f; uint piece; };
#include "surface.glsl"
#include "waves.glsl"
layout(location=0) in vec3 P; layout(location=1) in vec3 N; layout(location=2) in vec4 T; layout(location=3) in vec2 T3; layout(location=4) in vec4 L; layout(location=6) flat in uint D; layout(location=9) in float deep_; // deep_: depth for the haze, never below 0 at a corner, so a big triangle that goes under the camera has more of it, as in the game
#ifdef WHOLE
const float H=0.; vec4 was, is; // see city.vert
#else
layout(location=5) in float H; layout(location=7) in vec4 was; layout(location=8) in vec4 is;
#endif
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
#ifndef FORWARD
// Small unevenness close to the camera, from the game's own pictures: what is brighter lies higher (bricks over their joints, stones in the asphalt, blades of grass). The way from heights to a direction: M. Mikkelsen, 2010
float rise(Material m, vec3 P, vec2 at){
  int one=int(m.filters&255u); float h=0.; if((m.flags&ATLAS)!=0||m.diffuse==NONE) return 0.; h=luma(textureGrad(TEX(m.diffuse,one),at,gx_,gy_).rgb)*.030;
  if(m.detail!=NONE){ vec2 d=((m.flags&GROUND)!=0?P.xz:at)*m.detailUv.xy; h+=textureGrad(TEX(m.detail,TILES),d,dFdx(d),dFdy(d)).g*(ASPHALT?.009:.012); } return h;
}
vec3 uneven(Material m, vec3 P, vec2 at, vec3 n, float far){
  vec3 x=dFdx(P), y=dFdy(P); float wide=max(length(x),length(y)), k=(1.-smoothstep(.012,.05,wide))*(1.-smoothstep(25.,60.,far)); if(k<=0.) return n;
  float h=rise(m,P,at), a=rise(m,P+x,at+gx_)-h, b=rise(m,P+y,at+gy_)-h; vec3 u=cross(y,n), v=cross(n,x); float det=dot(x,u); vec3 g=sign(det)*(a*u+b*v)*k; float most=abs(det)*.9, l=length(g); if(l>most) g*=most/l; return normalize(abs(det)*n-g);
}
// Roughness and small slopes of a real material (src/maps.rs), laid by the place in the world: on the ground from above, on a wall along it. What gets too small to be seen as a slope makes the surface rougher instead. 0: there is no map
float real(Material m, vec3 P, vec3 g, inout vec3 n){
  uint k=m.map; float often=m.often; if(k==NONE) return 0.; if(m.kinds!=NONE){ uint w=uint(texelFetch(tex2[HELD(m.kinds)],ivec2(L.zw*255.+.5)&31,0).r*5.1+.5); if(w==0u) return 0.; k+=w-1u; often=w==1u||w==5u?.333:w==3u?.5:.417; }
  bool flat_=abs(g.y)>.7; vec3 a=flat_?vec3(1.,0.,0.):normalize(vec3(g.z,0.,-g.x)), b=flat_?vec3(0.,0.,1.):vec3(0.,1.,0.), x=dFdx(P-f.eye), y=dFdy(P-f.eye); vec2 q=vec2(dot(P,a),dot(P,b))*often; float s=often*exp2(f.bias);
  vec4 t=textureGrad(TEX(k,REPEAT),q*vec2(1.,-1.),vec2(dot(x,a),-dot(x,b))*s,vec2(dot(y,a),-dot(y,b))*s); float wide=textureGrad(TEX(k,REPEAT),q.yx*.23+.37,vec2(dot(x,b),dot(x,a))*s*.23,vec2(dot(y,b),dot(y,a))*s*.23).r; // a second, wider reading hides that it repeats
  vec2 d=(t.gb-.5)*2.; n=normalize(n-(a*d.x+b*d.y)*max(dot(n,g),0.)); float r=clamp(t.r*.6+wide*.4,.2,1.); r*=r; r=sqrt(sqrt(min(r*r+2.*max(t.a*t.a-dot(d,d),0.),1.))); return flat_?mix(r,1.,.45):r; // the ground must look dry: against a low sun a road as smooth as the map says shines like a wet one
}
#endif
void main(){
  Piece p=Pieces(f.pieces).p[piece];
#ifdef WHOLE
  uint id=D;
  is=f.vp*vec4(P-f.eye,1.); was=f.old*vec4(P-f.eyeOld,1.);
#else
  uint id=p.draws.d[D].material;
#endif
  Material m=Materials(f.materials).m[id]; Cell c=Cells(f.cells).c[p.cell];
  gx_=dFdx(T.xy); gy_=dFdy(T.xy); vec4 T_=T;
#ifndef WHOLE // a wall without holes, seen from the front, near: nothing to leave out, so the card can skip early what is behind another wall. City::sifted chooses
  if(PLAIN&&!gl_FrontFacing&&(m.flags&LEAF)==0) discard; // the game never draws the back of anything in the city, fences have a sheet for each side
#endif
#ifndef FORWARD
  bool deep=!PLAIN&&m.height!=NONE&&f.relief>0.; Wall w; if(deep){ w=wall(m,P-f.eye,normalize(N),distance(P,f.eye)); T_.xy=w.at; }
#endif
#ifndef WHOLE
  if(!PLAIN&&(m.flags&WATER)!=0&&abs(P.y)<.7&&distance(P.xz,f.eye.xz)<SEA_FAR*.985) discard; // there the sea has waves, see sea.vert
#endif
  Surface s=city(f,m,c,P,T_,T3,L,H,N,gl_FrontFacing);
#ifndef WHOLE
  if(s.cut) discard;
  if(PLAIN&&distance(P.xz,f.eye.xz)>8500.-.153*(P.y-f.eye.y+85.)) discard; // the game's sky is a dome with a radius of 8.5 km and hides what is behind it
#endif
#ifdef FORWARD
  float far=distance(f.eye,P), a=s.alpha*(m.fade.y>0.?1.-smoothstep(m.fade.x,m.fade.y,far):1.); if(PLAIN&&m.fade.y>0.) a=clamp((m.fade.y-far)/(m.fade.y-m.fade.x),0.,1.); // wires in the game: only the distance counts
  o=vec4(min(haze(f,original(m,s,normalize(f.eye-P)),PLAIN?deep_:far,normalize(P-f.eye)),6.)*a,a);
#else
  vec3 g=normalize(cross(dFdx(P-f.eye),dFdy(P-f.eye))); if(dot(g,f.eye-P)<0.) g=-g;
  if(!PLAIN&&(m.flags&(ATLAS|WINDOW))!=0){ vec3 a=normalize(N); if(dot(a,g)>.999) g=a; } // a flat wall: the same direction in every pixel, or the rooms behind its windows fall apart, see room()
  float shade=s.pane; if(!PLAIN&&!deep&&(m.flags&(LEAF|WATER|WINDOW))==0&&m.light!=4) s.n=uneven(m,P,T.xy,s.n,distance(P,f.eye)); if(deep){ s.n=w.n; shade=w.shade; s.extra=w.open; }
  if(PLAIN&&(m.flags&(WINDOW|LEAF))==0) s.extra=clamp((deep_-is.w)/HAZED,0.,1.);
  if((m.flags&SIGNAL)!=0&&f.signsN>0u){ // which lamp of the traffic light is on: strips of the picture are red, yellow, green
    float near=5600.; uint k=~0u; for(uint i=0u;i<f.signsN;i++){ vec2 d=P.xz-vec2(word(f.signs,i*6u),word(f.signs,i*6u+1u)); if(dot(d,d)<near){ near=dot(d,d); k=i*6u; } }
    if(k!=~0u){ uint which=fract(T.x)<.344?0u:fract(T.x)<.75?2u:1u, shows=uint(word(f.signs,k+(abs(dot(normalize(g.xz+1e-5),vec2(word(f.signs,k+2u),word(f.signs,k+3u))))>.7?4u:5u))); s.albedo*=which==shows?(PLAIN?1.6:6.):.06; } }
  if((f.mode&SNOW)!=0&&ASPHALT){ // where wheels go, for snowed() in light.comp: the second pair of coordinates runs across the lanes
vec3 x=dFdx(P-f.eye), y=dFdy(P-f.eye), a=cross(x,y); vec3 grad=(cross(y,a)*dFdx(T3.x)+cross(a,x)*dFdy(T3.x))/max(dot(a,a),1e-14); float wide=1./max(length(grad),1e-3), lanes=wide>5.4?2.:1., u=(abs(fract(T3.x*lanes)-.5)*wide/lanes-.78)/.30; /* the wheels are 1.56 m apart */ shade=.02+.98*exp(-u*u); }
  float rough=0.; if(!PLAIN&&(f.mode&MAPS)!=0&&m.light!=4&&(m.flags&(LEAF|WATER|WINDOW))==0&&!((m.flags&ATLAS)!=0&&s.gloss>.25)) rough=real(m,P,g,s.n);
  if(rough>0.) s.gloss=-1.-floor(clamp(s.gloss,0.,1.)*15.+.5)-rough*.98; // both in one number, see light.comp
  o0=vec4(s.albedo,s.gloss); o1=vec4(oct(s.n),oct(g)); o2=vec4(s.amb,s.sun,s.extra,shade); o3=(is.xy/is.w-was.xy/was.w)*.5; o4=id;
#endif
}
