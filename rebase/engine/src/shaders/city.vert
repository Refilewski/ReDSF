#version 460
#extension GL_GOOGLE_include_directive : require
#extension GL_ARB_shader_draw_parameters : require
#include "common.glsl"
#ifdef WHOLE
// Near walls without holes in the light of the original game (City::sifted): where their points lie is told, not looked up for each, and what city.frag can work out itself is not handed over
layout(push_constant,scalar) uniform Push { Frame f; uint piece, pad; Words verts; Draws draws; };
#else
layout(push_constant,scalar) uniform Push { Frame f; uint piece; };
#endif
invariant gl_Position; // what lies on a wall is drawn by the other version of this, and has to meet it exactly
#define RAYS_
#include "surface.glsl"
layout(location=0) out vec3 P; layout(location=1) out vec3 N; layout(location=2) out vec4 T; layout(location=3) out vec2 T3; layout(location=4) out vec4 L; layout(location=6) flat out uint D; layout(location=9) out float deep_;
#ifdef WHOLE
void main(){
  // The draw already knows the depth bias. Pass the material itself to the pixel instead of having it follow the draw again.
  Draw d=draws.d[gl_InstanceIndex]; D=d.material; Vertex v=point(verts,gl_VertexIndex,false); P=v.pos; T=v.uv; T3=v.uv3; N=v.nrm; L=v.light;
  vec4 is=f.vp*vec4(P-f.eye,1.); deep_=max(is.w,0.); gl_Position=is; gl_Position.xy+=f.jitter*is.w; gl_Position.z+=d.move!=0u?is.z*.0101:0.; // the game: 1 % closer
}
#else
layout(location=5) out float H; layout(location=7) out vec4 was; layout(location=8) out vec4 is;
// The wind in the crown of a tree: the whole crown leans slowly with the gusts that go over the city, and each bunch of leaves trembles a little by itself. high: 0 at its lowest leaves, 1 at the top
vec3 swayed(vec3 P, float high, float t){
  float blow=(f.mode&STORM)!=0?2.6:(f.mode&(RAIN|SNOW))!=0?1.5:1., gust=.5+.5*sin(t*.55+P.x*.021+P.z*.013+1.7*sin(t*.23+P.z*.011)), s=dot(P,vec3(1.7,2.3,1.1)); vec2 lean=vec2(.8,.45)*(.035+.11*gust)*high*high*(1.+.35*sin(t*1.7+P.x*.05));
  return blow*(vec3(lean.x,0.,lean.y)+vec3(sin(t*2.9+s),.7*sin(t*3.7+s*1.3),cos(t*3.3+s*.7))*(.008+.028*gust)*(.35+.65*high));
}
void main(){
  Piece p=Pieces(f.pieces).p[piece]; D=gl_InstanceIndex; Material m=Materials(f.materials).m[p.draws.d[D].material]; Vertex v=point(p.verts,gl_VertexIndex,(m.flags&LEAF)!=0);
  P=v.pos; vec3 went=vec3(0.);
  if((m.flags&LEAF)!=0){ // leaf turned towards the camera
    float a=v.uv.z, r=v.uv.w;
    if(PLAIN){ // as in the game: each one turned and enlarged a little, lit at every corner, and the wind moves its upper ones
      a+=v.uv3.x; r*=v.uv3.y; vec3 o=r*(sin(a)*f.right+cos(a)*f.up), d=v.nrm*v.h*127.; P+=o; if(cos(a)>0.) P.xz+=sin(f.time*m.detailUv.z+d.x)*m.detailUv.w;
      d+=o; v.nrm=normalize(d); v.h=clamp(1.+d.y/m.detailUv.y,0.,1.);
    } else { // the leaves that the game does not have (map.rs, more_leaves) are marked with the size 0, so they fold up in the older looks; here from Medium up
      if(v.uv3.y==0.&&f.detail==0u) r=0.; P+=r*(cos(a)*f.right+sin(a)*f.up); crown(m,v); vec3 now=swayed(v.pos,v.h,f.time); went=now-swayed(v.pos,v.h,f.timeOld); P+=now; }
  }
  T=v.uv; T3=v.uv3; N=v.nrm; H=v.h; L=v.light;
  is=f.vp*vec4(P-f.eye,1.); deep_=max(is.w,0.); was=f.old*vec4(P-went-f.eyeOld,1.); gl_Position=is; gl_Position.xy+=f.jitter*is.w; gl_Position.z+=PLAIN?(m.push>0.?is.z*.0101:0.):m.push*is.w; // the game: 1 % closer
}
#endif
