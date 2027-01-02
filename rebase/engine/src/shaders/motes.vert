#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
// Small things in dry air, only in the Modern look. By day pollen and dust, seen where the sun reaches them and most of all against it; by night the same in the light of lamps, and moths around the street lamps.
// Like the rain all of it is worked out here from the number of the piece and the time: nothing is remembered, the processor does nothing
layout(push_constant,scalar) uniform Push { Frame f; uint dust, each; }; // dust: how many of the pieces are dust, each: moths for one lamp
#define RAYS_
#include "surface.glsl"
#ifndef FLAT
#include "trace.glsl"
#define HIDDEN(P) shut(P,SUNDIR,70.)
#else
#define HIDDEN(P) (textureLod(TEX(Cells(f.cells).c[f.carCell].top,EDGE),(P.xz-Cells(f.cells).c[f.carCell].corner+44.)/600.,0.).g<.3)
#endif
layout(location=0) out vec2 T; layout(location=1) out float A; layout(location=2) flat out float Z; layout(location=3) flat out vec3 C;
float dice(uint n){ n=(n<<13)^n; n=n*(n*n*15731u+789221u)+1376312589u; return float(n&0xFFFFFFu)/16777215.; }
void main(){
  gl_Position=vec4(2.,2.,2.,1.); T=vec2(gl_VertexIndex&1,gl_VertexIndex>>1)*2.-1.; A=0.; Z=1.; C=vec3(0.); uint n=gl_InstanceIndex, i=n*7u+5u; vec3 P; float size, t=f.time;
  if(n<dust){
    const vec3 BOX=vec3(17.,8.5,17.); float a=dice(i+4u)*6.28, w=.35+.5*dice(i+5u); P=vec3(dice(i),dice(i+1u),dice(i+2u))*BOX+vec3(.42,-.035+.05*dice(i+3u),.2)*t+vec3(sin(t*w+a),.5*sin(t*w*1.6+a),cos(t*w*.8+a))*.45;
    vec3 mid=f.eye+normalize(f.rz)*6.5; P=mid+mod(P-mid+BOX*.5,BOX)-BOX*.5; size=.0028+.0075*dice(i+6u)*dice(i+3u); vec3 R=P-f.eye; if(dot(R,f.rz)<.5) return; vec3 d=normalize(R);
    if(f.night<1.&&!HIDDEN(P)){ float c=dot(d,SUNDIR), g=.72; C=SUN*shade(f,P)*(.22+.55*(1.-g*g)/pow(1.+g*g-2.*g*c,1.5)); }
    if(f.night>0.){ vec3 no; C+=lamps(f,P,vec3(0.),vec3(0.,1.,0.),2.,no)*.8; }
  } else { // a moth flies loops around the lamp, now and then quickly to the other side
    if(f.night<=.3) return; n-=dust; ivec2 c=ivec2(floor(f.eye.xz/32.))+160; if(any(lessThan(c,ivec2(0)))||any(greaterThanEqual(c,ivec2(320)))) return; uint k=uint(c.y*320+c.x), j=f.lamps.w[k]+n/each; if(j>=f.lamps.w[k+1]) return; uint q=f.lamps.w[j], at=f.lampsAt+q*3u; i=q*31u+(n%each)*7u;
    float w=2.2+2.6*dice(i+1u), a=dice(i+2u)*6.28, r=.22+.75*dice(i+3u)*(.6+.4*sin(t*.7+a)); P=vec3(uintBitsToFloat(f.lamps.w[at]),uintBitsToFloat(f.lamps.w[at+1u]),uintBitsToFloat(f.lamps.w[at+2u]))+vec3(cos(t*w+a+sin(t*1.9+a))*r,-.10+.35*sin(t*w*.63+a*2.)*r+.10*sin(t*7.+a),sin(t*w*1.13+a)*r);
    size=.020+.014*dice(i+4u); size*=.55+.45*abs(sin(t*23.+a)); C=lampColour(q)*f.night*3.;
  }
  vec3 R=P-f.eye; float far=length(R), px=far*2.*length(f.up)*.55/f.full.y, w=max(size,px*.75); vec4 p=f.vp*vec4(R+(f.right*T.x+f.up*T.y)*w,1.); if(p.w<.3||luma(C)<1e-3) return;
  A=min(size*size/(w*w),1.)*smoothstep(.5,1.6,far)*(n<dust&&gl_InstanceIndex<dust?1.-smoothstep(9.,15.,far):1.-smoothstep(35.,60.,far)); C=C/(1.+luma(C)*.7); Z=f.near/max(far-size,.01); gl_Position=p;
}
