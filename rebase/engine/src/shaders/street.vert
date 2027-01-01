#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
// The streets of the game's map, seen from above (Streets in hud.rs). view: height of the camera, how strongly it narrows, sine and cosine of how far it leans forward; frame: the picture in units of the 1280 wide screen, from the player's arrow
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Corners { vec4 v[]; }; layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Order { uint v[]; };
layout(push_constant,scalar) uniform Push { Corners at; Order order; vec3 pos; vec2 look; vec4 view, frame; vec3 alley; uint mask; };
layout(location=0) out vec3 C; layout(location=1) out vec2 at2;
void main(){
  vec4 q=at.v[order.v[gl_VertexIndex]]; C=unpackUnorm4x8(floatBitsToUint(q.w)).rgb; if(alley.x>0. && C.r>0.1 && C.r<0.9 && abs(C.r-C.b)<0.1) C=alley; // the large map shows the alleys in a colour of their own
  at2=q.xz/14848.+.5; vec3 p=q.xyz-pos; float s=view.z, c=view.w, ahead=dot(p.xz,look)/view.x, side=(p.z*look.x-p.x*look.y)/view.x, low=1.-p.y/view.x, w=c*low+ahead*s;
  vec2 to=vec2(view.y*side,-view.y*(ahead*c-s*low+w*s/c)); // times w
  gl_Position=vec4((to.x-frame.x*w)/frame.z*2.-w, w-(to.y-frame.y*w)/frame.w*2., (q.y+200.)/1500.*w, w); // the higher street covers the lower one, and a street its own dark edge, 2 mm lower
}
