#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
// Bits that fly off a hit thing: a picture that looks at the eye, or a streak along its way. As in the game's basicParticles.fx
struct Bit { vec3 p; uint kind; vec2 size; float turn; vec2 field; float row, next; vec4 tint; vec3 v; };
struct Kind { uint tex; uvec2 cut; uint how; vec2 shade; }; // how: 1 a streak, 2 the light of the city falls on it, 4 no hard line at the ground
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Bits { Bit b[]; };
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Kinds { Kind k[]; };
layout(push_constant,scalar) uniform Push { Frame f; Bits bits; Kinds kinds; };
layout(location=0) out vec4 T; layout(location=1) flat out vec4 C; layout(location=2) flat out uvec2 K; layout(location=3) out vec4 S; // T: its place on the two fields; S: the light that falls on it, how far on the way to the next field
// What the city lets through: its light map from above, r the sky, g the sun. In the original picture the numbers of the game's pixel shader, without a flat part: so bits in the shade of a house are dark. The rest is ours
vec3 light(vec3 p, float shade){
  Cell c=Cells(f.cells).c[f.carCell]; vec2 l=textureLod(TEX(c.top,EDGE),(p.xz-c.corner+44.)/600.,0.).rg;
  return PLAIN&&!CLOSED&&f.night<=0.?l.r*f.air.around+l.g*shade*f.air.sun:min(l.r*f.air.around+min(l.g*2.,1.)*.35*f.air.sun+f.night*.03,vec3(1.3))*.75*shade;
}
void main(){
  Bit b=bits.b[gl_InstanceIndex]; Kind k=kinds.k[b.kind]; vec2 e=vec2(gl_VertexIndex&1,gl_VertexIndex>>1), c=e*2.-1.; vec3 P=b.p-f.eye; float up;
  if((k.how&1u)!=0u&&dot(b.v,b.v)>1e-8){ vec3 x=normalize(b.v), y=normalize(cross(x,normalize(P))); P+=x*c.x*b.size.x+y*c.y*b.size.y; up=c.y*2.-abs(c.x); }
  else { c*=.70710678; float s=sin(b.turn), o=cos(b.turn); c=vec2(c.x*o+c.y*s,c.y*o-c.x*s); up=c.y-abs(c.x); P+=f.right*c.x*b.size.x+f.up*c.y*b.size.y-normalize(P)*min(b.size.x*.5,length(P)*.5); } // the corners lie on a circle of its size; it stands half of that nearer to the eye
  vec2 n=vec2(k.cut), q=vec2(e.x,1.-e.y); T=vec4((vec2(b.field.x,b.row)+q)/n,(vec2(b.field.y,b.row)+q)/n); C=b.tint; K=uvec2(k.tex,k.how); S=vec4((k.how&2u)==0u?vec3(1.):light(P+f.eye,clamp(clamp((up+k.shade.x+2.)*.25,0.,1.)+k.shade.y,0.,1.)),b.next);
  gl_Position=f.vp*vec4(P,1.); gl_Position.xy+=f.jitter*gl_Position.w;
}
