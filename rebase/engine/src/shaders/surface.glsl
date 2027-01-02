// What a point of the city or the car is made of. The formulas are written from how the game's GPU programs behave; the light constants come from
// the game's mood (f.air), which ones is known from driversf-forza (MIT), research/paint-re.md. Used by drawing and by rays: with RAYS_ the textures get an explicit level.
#ifdef RAYS_
float lod_=0.; // for a texture one pixel wide
// Functions, not macros: a choice (a?b:c) in what they are given would else be made between a texture and its use. That is not allowed in SPIR-V, and glslang before 15 writes it all the same
vec4 TAP(uint t, int s, vec2 uv){ float l=max(0.,lod_+log2(float(textureSize(tex2[nonuniformEXT(t)],0).x))); return textureLod(TEX(t,s),uv,l); }
#define TAPS(t,s,uv,b) TAP(t,REPEAT,uv)
#else
#define TAP(t,s,uv) texture(TEX(t,s),uv,f.bias)
#define TAPS(t,s,uv,b) taps(f,t,int(s),uv,b)
vec4 taps(Frame f, uint t, int s, vec2 uv, float b){ int k=PLAIN?s:REPEAT; float l=f.bias+(PLAIN?b:0.); return texture(sampler2D(tex2[nonuniformEXT(t)],smp[nonuniformEXT(k)]),uv,l); } // the original look: as sharp as in the game. A function for the same reason
vec2 gx_, gy_; // how the place in a facade tile changes from pixel to pixel
#endif
struct Vertex { vec3 pos, nrm; vec4 uv; vec2 uv3; vec4 light; float h; };
Vertex point(Words v, uint i, bool leaf){
  Vertex o; i*=8; o.pos=vec3(uintBitsToFloat(v.w[i]),uintBitsToFloat(v.w[i+1]),uintBitsToFloat(v.w[i+2]));
  o.uv=vec4(unpackHalf2x16(v.w[i+3]),unpackHalf2x16(v.w[i+4])); o.uv3=unpackHalf2x16(v.w[i+5]); 
  if(leaf){ vec4 n=unpackSnorm4x8(v.w[i+6]); o.nrm=n.xyz; o.h=n.w; } else { vec2 q=unpackSnorm2x16(v.w[i+6]); vec3 n=vec3(q.x,1.-abs(q.x)-abs(q.y),q.y); float k=max(-n.y,0.); n.x+=n.x<0.?k:-k; n.z+=n.z<0.?k:-k; o.nrm=normalize(n); o.h=0.; }
   o.light=unpackUnorm4x8(v.w[i+7]); return o;
}
// A leaf comes with its place from the middle of the crown; from it the normal and h, the height in the crown
void crown(Material m, inout Vertex v){ vec3 d=v.nrm*v.h*127.; float k=m.detailUv.y; v.nrm=normalize(d+vec3(0.,1e-4,0.)); v.h=clamp((d.y+k)/max(k,.1),0.,1.); }
#define ASPHALT ((m.flags&(GROUND|STAINED|WATER|LEAF))==GROUND&&m.lines!=NONE)
struct Surface { vec3 albedo, n; float gloss, amb, sun, extra, alpha, pane; bool cut; }; // sun: with the angle already in it when light is 0 or 1; extra: height in a tree's crown, in the original look how much a window reflects; pane: how much this pane differs from the others
#ifndef RAYS_
// The two maps of waves of the game, 10 and 167 m wide, that drift. Sizes and paces read from the running game (constants of its program water/sea_01, 2026-12-27)
vec3 ripples(Frame f, Material m, vec2 q){
  if(m.lines==NONE||m.marks==NONE) return vec3(0.,1.,0.); float t=f.sea.x; vec2 a=TAP(m.lines,REPEAT,q*.1+fract(t*vec2(-.02,.004))).ga*2.-1., b=TAP(m.marks,REPEAT,q*.006+fract(t*vec2(-.0016,.0016))).ga*2.-1.;
  return normalize(vec3(a.x+b.x,sqrt(max(1.-dot(a,a),0.))+sqrt(max(1.-dot(b,b),0.))+.1,a.y+b.y));
}
#endif
#ifndef RAYS_
float dice2(vec2 q){ vec3 a=fract(q.xyx*vec3(.1031,.1030,.0973)); a+=dot(a,a.yzx+33.33); return fract((a.x+a.y)*a.z); }
float knolls(vec2 q){ vec2 i=floor(q), r=q-i; r*=r*(3.-2.*r); return mix(mix(dice2(i),dice2(i+vec2(1.,0.)),r.x),mix(dice2(i+vec2(0.,1.)),dice2(i+1.),r.x),r.y); }
// What years of use leave on asphalt: darker and paler places, oil, thin cracks. All of it dry
vec3 road(vec2 q){
  float wide=length(fwidth(q)), a=knolls(q*.09)*.6+knolls(q*.31+7.)*.4, b=knolls(q*1.7+3.); vec3 c=mix(vec3(.60,.62,.66),vec3(.92,.91,.89),smoothstep(.25,.75,a))*(.92+.16*b);
  float oil=smoothstep(.66,.80,knolls(q*vec2(.55,.55)+31.))*smoothstep(.45,.75,b); c*=1.-.28*oil;
  if(wide<.12){ vec2 u=q+vec2(knolls(q*2.3),knolls(q*2.3+17.))*.55+vec2(knolls(q*9.),knolls(q*9.+5.))*.10; float r=abs(knolls(u*.42+50.)-.5), w=.0035+wide*.35, where=smoothstep(.50,.66,knolls(q*.05+90.)); c*=1.-.55*where*(1.-smoothstep(w*.4,w*1.6,r))*min(1.,.02/max(wide,1e-4)); }
  return c;
}
#endif
// P in the world, n: the interpolated one, front: seen from the front
Surface city(Frame f, Material m, Cell c, vec3 P, vec4 T, vec2 T3, vec4 L, float H, vec3 N, bool front){
  Surface s; vec4 t=vec4(.17,.16,.13,1.); s.cut=false; bool atlas=(m.flags&ATLAS)!=0;
  int one=int(m.filters&255u), two=int(m.filters>>8);
  if(atlas){                         // tile of 128 px with an 8 px border, repeated inside
    vec2 at=fract(T.xy)*112./4096.+floor(L.zw*255.+.5)/32.+1./512.;
#ifdef RAYS_
    float more=log2(float(textureSize(tex2[nonuniformEXT(m.diffuse)],0).x)/4096.); t=textureLod(TEX(m.diffuse,REPEAT),at,clamp(lod_+log2(112.)+more,0.,3.+more)); // larger textures have more versions
#else
    if(PLAIN){ // three readings along the longer side of the pixel
      float a=128.*(abs(gx_.x)+abs(gx_.y)), b=128.*(abs(gy_.x)+abs(gy_.y)), l=.5*log2(max(a*b,1e-8))+m.sharper+f.bias; vec2 d=(a>=b?gx_:gy_)*(112./4096./3.);
      t=(textureLod(TEX(m.diffuse,TILES),at,l)+textureLod(TEX(m.diffuse,TILES),at+d,l)+textureLod(TEX(m.diffuse,TILES),at-d,l))/3.;
    } else {
    float k=exp2(f.bias); t=textureGrad(TEX(m.diffuse,REPEAT),at,gx_*(k*112./4096.),gy_*(k*112./4096.)); }
#endif
  } else if(m.diffuse!=NONE) t=TAPS(m.diffuse,one,T.xy,m.sharper);
  if(m.alphaRef>=0. && t.a<m.alphaRef) s.cut=true;
  if(m.diffuse2!=NONE) t=mix(t,TAPS(m.diffuse2,two,T3,0.),L.z);
  float gloss=(m.flags&SHAPED)!=0?t.r:t.a, key=gloss;
  if(atlas&&f.night>0.&&(f.rooms==NONE||texelFetch(tex2[HELD(f.rooms)],ivec2(L.zw*255.+.5)&31,0).r<.5)) gloss=min(gloss,.4); // no light behind it, see room()
  if(m.marks!=NONE) t.rgb*=TAPS(m.marks,one,T.zw,0.).rgb*4.;
  if(m.lines!=NONE){ vec3 l=TAPS(PLAIN?m.lines2:m.lines,one,T3,0.).rgb; t.rgb=mix(t.rgb,l.r*m.tint,l.b); gloss=mix(gloss,l.g,l.b); }
  s.n=normalize(N+vec3(0.,1e-4,0.)); if((m.flags&TWO)!=0 && !front && !PLAIN) s.n=-s.n; // the game does not turn anything over
  vec2 M=(P.xz-c.corner+44.)/600.;    // light map of the cell seen from above: 528 texels for 600 m, 44 m more on each side than the cell
  bool leaf=(m.flags&LEAF)!=0; s.amb=1.; s.sun=1.; s.extra=H; s.pane=0.;
  if(m.light==0){ s.amb=L.x; s.sun=L.y; }                                                                           // baked into the vertices
  else if(m.light==1){ vec4 q=textureLod(TEX(c.walls,EDGE),T.zw,0.); s.amb=q.g; s.sun=q.a; }                        // baked onto the walls
  else if(m.light==2||m.light==3){ vec2 q=textureLod(TEX(c.top,EDGE),m.light==2||leaf?M:T3,0.).rg; s.amb=q.r; s.sun=min(q.g*2.,1.); if(PLAIN&&m.light==2&&T.z<-900.) s.amb=s.sun=1.; } // projected from above; one sample for the whole thing
  else if(m.light==6){ vec2 q=textureLod(TEX(c.walls,EDGE),T.zw,0.).rg; s.amb=q.r; s.sun=q.g; }                     // the hills around the city
#ifndef RAYS_
  // The sea of the original game (its program water/sea_01). The picture is the bottom of the whole bay, laid once over the whole city; over it two maps of waves that drift
  if(PLAIN&&(m.flags&WATER)!=0){ s.albedo=TAPS(m.diffuse,EDGE,P.xz*9.3005954e-5+.5,0.).rgb; s.n=ripples(f,m,P.xz); s.gloss=1.; s.alpha=1.; s.extra=0.; return s; }
#endif
  if((m.flags&ABOVE)!=0){ vec2 q=P.xz*9.3005954e-5+.5; t=vec4(TAPS(m.lines2,TILES,q,0.).rgb,0.); vec2 l=textureLod(TEX(m.filters,REPEAT),q,0.).rg; s.amb=l.r; s.sun=l.g; return Surface(t.rgb,s.n,0.,s.amb,s.sun,0.,1.,0.,false); }
  if(leaf) s.sun=min(textureLod(TEX(c.top,EDGE),M,0.).g*2.,1.);
  if(m.light==3){ s.amb=L.z; s.sun=L.w; } // the game has these numbers ready for every tree and bush
  if(m.detail!=NONE){
    vec2 at=((m.flags&(PLAIN?WORLD:GROUND))!=0?P.xz:T.xy)*m.detailUv.xy; float g=TAPS(m.detail,TILES,at,0.).g; if(!PLAIN&&ASPHALT) g=mix(.5,g,.38)*(.76+.48*TAPS(m.detail,TILES,at.yx*2.7+.31,0.).g); if((m.flags&MASKED)!=0) g=mix(g,.5,clamp(key*2.-.5,0.,1.)); t.rgb*=2.*g;
    { if(PLAIN) gloss*=2.*g; if((m.flags&STAINED)!=0){ float k=textureLod(TEX(f.stains,REPEAT),at*.0015,0.).r; t.rgb*=k; gloss*=k; } } // in the game it lies on the highlight too
  }
  { // .0312: the game's own number, not quite 1/32; the card rounds it to 1/256 of a dot
    if((m.flags&TINTED)!=0) t.rgb*=L.xxy;
    if((m.flags&DULL)!=0) t.rgb=t.rgb*.7+.03; // paper of the billboards
    if(leaf) t.rgb*=L.xyy; // every leaf and every tree has its own shade
    if((m.flags&WINDOW)!=0){ float g=clamp(t.a-.5,0.,.5); s.pane=2.*g*texelFetch(tex2[f.panes],ivec2(floor(T.xy))&31,0).r; s.extra=2.*g; if(PLAIN) t.rgb*=1.+2.*s.pane; gloss*=1.+2.*s.pane; }
    if(!PLAIN){
      if(leaf){ float y=luma(t.rgb); t.rgb=mix(vec3(y),t.rgb,1.15)*vec3(.74,.95,.56); } // living leaves instead of dry ones
#ifndef RAYS_
      else if(ASPHALT) t.rgb*=road(P.xz);
#endif
    }
  }
  s.albedo=t.rgb; s.gloss=gloss; s.alpha=t.a; return s;
}
// How much of the sun falls on it, from the light baked by the game
float baked(Material m, Surface s){
  if(PLAIN&&(m.flags&(EVEN|FACING))!=0) return s.sun;
  if((m.flags&LEAF)!=0) return s.sun*clamp(dot(s.n,SUNDIR)*.5+.4,0.,1.)*s.extra;
  return m.light==0||m.light==1||m.light==6||PLAIN&&(m.flags&ABOVE)!=0?s.sun:m.light==4?1.:s.sun*max(dot(s.n,SUNDIR),0.);
}
// What the windows and the water of the original game reflect: always the same picture, on six sides of a cube
vec3 pictured(uint tex, vec3 d){
  vec3 a=abs(d); float side, k; vec2 q; if(a.x>=a.y&&a.x>=a.z){ side=d.x>0.?0.:1.; k=a.x; q=vec2(d.x>0.?-d.z:d.z,-d.y); } else if(a.y>=a.z){ side=d.y>0.?2.:3.; k=a.y; q=vec2(d.x,d.y>0.?d.z:-d.z); } else { side=d.z>0.?4.:5.; k=a.z; q=vec2(d.z>0.?d.x:-d.x,-d.y); }
  float e=.5/float(textureSize(tex2[tex],0).y); q=clamp(q/k*.5+.5,e,1.-e); return textureLod(TEX(tex,SMOOTH),vec2((side+q.x)/6.,q.y),0.).rgb;
}
// The whole light of the original game
vec3 original(Material m, Surface s, vec3 E){
  if(m.light==4) return s.albedo;
  if(PLAIN&&(m.flags&WATER)!=0){ // the light on the bottom of the bay, dimmed a little by what the water mirrors: seen flat the picture of the frame (here the sky), else always the same clouds
    float e=clamp(dot(s.n,E),0.,1.), r=max(dot(reflect(-CITYSPEC,s.n),E),1e-4); vec3 d=reflect(-E,s.n), c=(s.amb*ambient(s.n)+s.sun*max(dot(s.n,SUNDIR),0.)*SUN)*s.albedo+s.sun*SPEC*(pow(r,m.spec.x)+m.spec.y*pow(r,m.spec.z));
    return c*(.5+.5*mix(m.detail==NONE?vec3(.5):pictured(m.detail,d),.5+.5*(.651+.349*min(dome(f,normalize(vec3(d.x,abs(d.y)+.02,d.z)),.05),1.)),pow(1.-e,8.)));
  }
  bool window=PLAIN&&(m.flags&WINDOW)!=0; vec3 n=s.n, up=n; if(window){ up=normalize(n+vec3(0.,2.*s.pane,0.)); n=normalize(12.*n+up); }
  float sun=baked(m,s); vec3 c=(s.amb*(PLAIN&&(m.flags&EVEN)!=0?f.air.half_+f.air.around:ambient(up))+sun*SUN)*s.albedo;
  if(m.spec.x>0.){ float r=max(dot(reflect(-(PLAIN?CITYSPEC:SPECDIR),n),E),1e-4); c+=s.gloss*(PLAIN&&m.light>1?s.sun:sun)*SPEC*((PLAIN&&(m.flags&SHAPED)!=0?m.shine:1.)*pow(r,m.spec.x)+m.spec.y*pow(r,m.spec.z)); }
  if(window) c+=clamp(pictured(f.cube,reflect(-E,n))*s.extra*(1.-dot(n,E))*f.air.pane,0.,1.);
  return c;
}
// The original look: far is the depth and the haze grows evenly to the distance from the mood, as in the game
const float HAZED=200.; // the most metres that go into the picture, see deep_ in city.frag
vec3 haze(Frame f, vec3 c, float far, vec3 d){ if(PLAIN) { float k=pow(max(f.fog,1.),.72), most=f.fog>1.?mix(1.,f.air.hazeMost,1./k):f.fog*f.air.hazeMost; return mix(c,mix(vec3(luma(f.air.haze))*vec3(.97,1.,1.03),f.air.haze,f.fog>1.?.15:1.),most*clamp(far*f.air.hazeNear*.001*k,0.,1.)); } return misty(f,c,d,far); }

struct Skin { vec3 albedo; float gloss, back, alpha; }; // gloss: strength of the highlight, back: of the reflection (paint: how much of it is paint)
Skin car(Frame f, CarMaterial m, vec4 t, float ne){
  Skin s; s.gloss=t.g; s.back=t.b; s.alpha=1.;
  if(m.prog==0){ float k=m.paint.y+(1.-m.paint.y)*pow(max(1e-4,1.-ne),m.paint.x); s.albedo=t.r*(1.+t.b*(mix(m.c2,m.c3,k)-1.)); }
  else if(m.prog==1){ s.albedo=vec3(PLAIN?t.r:t.r*t.b); s.back=t.g; s.alpha=t.b; }
  else { s.albedo=m.packed_!=0?t.rrr:t.rgb; float k=PLAIN?m.sharp.z:m.spec.z; s.gloss=k<.5?1.:(k<1.5?t.g:t.a); s.back=t.g; s.alpha=m.prog==3?t.a:1.; }
  return s;
}
// Dents and scraped paint as the game's own shader of the paint does it (read in dngvehicles.sp). H: place on the sheet of dents, damage, how much is scraped off. key: red of the paint's picture
// The sheet: red makes a dent lighter and darker, green is the bare metal, blue and alpha say where paint goes first. Bare metal comes from scraping alone
void scratch(Frame f, CarMaterial m, vec4 H, float key, inout Skin s){
  uint tex=m.marks; if(m.prog!=0||max(H.z,H.w)<=.002||tex==NONE) return; vec4 q=TAP(tex,REPEAT,H.xy); float left=2.*(1.-H.w), alpha=left>=1.?1.:clamp(q.a+left,0.,1.), blue=clamp(q.b+max(left,1.)-1.,0.,1.);
  float mask=min(alpha,blue), shift=1.+2.*min(4.*H.z,1.)*(q.r-.5); s.albedo=mix(vec3(mix(q.g,q.g*key*shift,mask)),s.albedo*shift,mask); s.gloss*=mask*shift; s.back*=mask;
}
// How bright a lamp of the original game is by day: its running lights are always on. The numbers are from Driver.exe (driversf-forza, research/lights.md), times the mood's vehColourBoost
// Sirens, numbered by `lamp` in cars.rs. Their rhythms from 0x8E6F00 of Driver.exe: seconds a round, parts of it, a bit for each part in which it is lit, how fast it gets brighter and darker a second (0x8E6640)
struct Beat { float round_, parts; uint lit; float fast; };
const Beat BEATS[16]=Beat[16](Beat(1.,1.,1u,3.6),Beat(1.,1.,1u,120.),Beat(1.,2.,1u,3.6),Beat(1.,2.,1u,120.),Beat(.6,2.,1u,3.6),Beat(.6,2.,1u,120.),Beat(2.,10.,1u,24.),Beat(2.,10.,0x20u,24.),Beat(1.,6.,1u,24.),Beat(1.,6.,8u,24.),
  Beat(.5,4.,1u,24.),Beat(.5,4.,4u,24.),/* 0x10, 0x11 */Beat(2.,20.,0x115u,120.),Beat(2.,20.,0x45400u,120.),Beat(2.,20.,5u,120.),Beat(2.,20.,0x1400u,120.));
// how bright, 0-1; t: seconds since the siren was switched on, begins anew after 6; the last part of every rhythm is dark
float beat(uint i, float t){
  Beat b=BEATS[i]; if(b.parts<1.5) return 1.; float one=b.round_/b.parts, at=t/one, part=mod(floor(at),b.parts); bool now=(b.lit>>uint(part)&1u)!=0u, was=(b.lit>>uint(mod(part+b.parts-1.,b.parts))&1u)!=0u;
  if(now==was) return now?1.:0.; float k=min(fract(at)*one*b.fast,1.); return now?k:1.-k;
}
// Which of LAMPS
uint tint(uint kind){ if(kind<192u) return kind>>5; kind-=192u; uint c=kind&3u; return kind>>2==1u?1u:kind>>2==3u?3u:c==0u?5u:c==1u?0u:c+1u; }
float lamp(Frame f, CarMaterial m, uint kind){
  if(m.coat.z<0.) return 0.; // the car on the card of Shift
  float brake=clamp(m.coat.z/3.,0.,1.); int w=int(m.coat.w); // reverse 1, indicators: lit on the left 2, right 4, blinking there 8, 16, the siren 32 and behind the point where it is in its 6 s
  if(kind>=192u){ kind-=192u; uint i=kind>>2, c=kind&3u; bool runs=i==3u; if(i==1u) i=c==0u?0u:5u+c; else if(runs) i=10u+c; float on=(w&32)!=0?beat(i,fract(m.coat.w)*6.):0.; return f.air.boost*(runs?max(1.,10.*on):10.*on); }
  kind&=31u;
  int side=kind==4u||kind==6u||kind==20u||kind==25u||kind==27u?1:kind==5u||kind==7u||kind==21u||kind==26u||kind==28u?2:0; if((w>>3&side)!=0) return (w>>1&side)!=0?f.air.boost*4.:0.; // which kinds are indicators: seen from where they sit on the cars; how bright is mine
  return f.air.boost*(kind==2u?brake:kind==3u?2.:kind==6u||kind==7u?.5*brake:kind==8u?float(w&1):kind==18u?3.:kind==19u?10.:kind>=20u&&kind<=23u?1.:kind>=24u&&kind<=28u?max(.2,brake):kind==29u?1.:0.);
}
const vec3 LAMPS[6]=vec3[6](vec3(.588,0.,0.),vec3(1.,.229,.001),vec3(1.,.361,0.),vec3(1.,.958,.76),vec3(.876,.892,1.),vec3(0.,.068,.586)); // the last one: the blue of sirens, 0 75 200 in the program (0x8E6F00)
// What the player's car reflects in the original game: the picture of the scene, laid on half a ball turned to the camera (paint-re.md)
vec3 shown(Frame f, vec3 r){
  if(f.scene==NONE) return sky(r); vec2 q=vec2(dot(r,f.right)*.5+.5,.5-dot(r,f.up)*.5-.5*clamp(-normalize(f.rz).y,0.,1.)); return min(textureLod(TEX(f.scene,EDGE),q,1.).rgb,6.);
}
// ao, dir: the baked light of the city under the car already in them. env: what is seen in the reflection
vec3 carLight(Frame f, CarMaterial m, Skin s, vec3 n, vec3 E, float ao, float dir, vec3 light, vec3 env, vec3 about){
  float ne=clamp(dot(n,E),0.,1.), RL=max(dot(reflect(-E,n),SPECDIR),1e-4);
  // The driver adapts to a dark cabin. Recover shadow detail only on
  // the seated player's opaque materials. Keep texture and normal contrast.
  if(m.inside==3u){
    light=max(light,vec3(.16+.12*max(n.y,0.)+.09*ne));
    s.albedo=mix(s.albedo,sqrt(max(s.albedo,vec3(0.))),.65);
  }
  if(!PLAIN&&m.prog<2){ // the modern look: colour with fine metal in it, under a clear coat that reflects like glass; and glass itself
    float F=.04+.96*pow(1.-ne,5.); vec3 sun=dir*SUN*(90.*F*pow(RL,2600.)+1.2*F*pow(RL,140.));
    if(m.prog==1) return light*s.albedo+(env*min(F*1.35+.03,1.)+sun)*s.back;
    // The colour: half of it fine metal flakes, which mirror the light softly in the colour of the paint, half pigment. Seen flat the flakes get darker, so the shape of the body shows
    // They lie at all angles, so what they show of the surroundings is blurred: a sharp picture in them made grey cars look plated with chrome in the shade (until 2026-12-30, with three quarters of the sun's highlight there as well)
    vec3 around=(f.mode&LACQUER)==0?env:about.r+about.g+about.b>0.?mix(about,min(env,about*1.5),.2):env*.6; bool dull=(f.mode&LACQUER)!=0; float flakes=(dull?.42:.55)*s.back; vec3 deep=s.albedo*mix(vec3(1.),s.albedo/max(max(s.albedo.r,max(s.albedo.g,s.albedo.b)),1e-3),.85); F=.05+.95*pow(1.-ne,5.);
    if(dull){ F=.035+.50*pow(1.-ne,5.); env=mix(around,min(env,vec3(4.)),.75); sun*=.6; } // between real lacquer, which shone too much, and satin (.02+.20, half blurred, sun .3), which was too dull (naymapl, 2026-12-30)
    vec3 metal=deep*flakes*(dir*SUN*(.55*pow(RL,14.)+.5*pow(RL,60.))+.55*about+.45*around)*mix(.55,1.25,ne); return min(light*deep*(1.-F*smoothstep(0.,.3,s.gloss))*(1.-.45*flakes)+metal+(env*F+sun)*s.gloss,24.);
  }
  if(m.prog==0){
    vec3 h=dir*CARSPEC*s.gloss*(pow(RL,1500.)+m.coat.x*pow(RL,m.coat.y)*s.back*s.albedo); float fr=max(.025,pow(1.-ne,m.paint.w)-.5);
    return min(light*s.albedo+h+clamp(s.gloss*fr*m.paint.z*MIRROR*env,0.,1.),6.);
  }
  if(PLAIN&&m.prog==2) return min(light*s.albedo+dir*CARSPEC*m.sharp.x*s.gloss*pow(RL,m.sharp.y)+clamp(s.back*max(m.shine.y,m.shine.z+pow(1.-ne,m.shine.w))*m.shine.x*MIRROR*env,0.,1.),6.); // one formula of the game for bumpers, lamps and wheels, only the numbers differ
  if(m.prog==4) return min(light*s.albedo+dir*SPEC*m.sharp.x*s.gloss*pow(RL,m.sharp.y),6.); // people: the game's formula. Only where the picture's alpha says so do they shine, those on the street nowhere
  if(PLAIN&&m.prog==1) return light*s.albedo+dir*CARSPEC*s.back*pow(RL,1500.)+clamp(s.back*max(.2,.9-ne)*.25*MIRROR*env,0.,1.); // the game's glass
  if(m.prog==1) return light*s.albedo+env*s.back*max(.02,.25*((1.-ne)*(1.-ne)+.1))+CARSPEC*s.back*pow(RL,1500.);
  float fr=m.reflect_.y+(1.-m.reflect_.y)*pow(1.-ne,m.reflect_.z);
  if(!PLAIN&&m.lamp==0){ float chrome=smoothstep(.10,.45,m.reflect_.x*s.back); // chrome is a mirror, not grey paint
    return min(light*s.albedo*(1.-.85*chrome)+dir*CARSPEC*m.spec.x*s.gloss*pow(RL,m.spec.y)+env*mix(vec3(fr*m.reflect_.x*s.back),vec3(.80,.81,.80)*(.75+.25*pow(1.-ne,5.)),chrome)*mix(.45,1.,ao),24.); }
  return min(light*s.albedo+dir*CARSPEC*m.spec.x*s.gloss*pow(RL,m.spec.y)+env*fr*m.reflect_.x*s.back*mix(.35,1.,ao),6.);
}
