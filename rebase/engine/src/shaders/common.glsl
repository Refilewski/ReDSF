// Shared by all shaders: every picture in one list, buffers by address, the frame's numbers, the sky.
#extension GL_EXT_demote_to_helper_invocation : require // build.rs turns every "discard" into "demote", as Vulkan 1.3 does by itself: so one set of shaders fits 1.2 too
#extension GL_EXT_buffer_reference2 : require
#extension GL_EXT_scalar_block_layout : require
#extension GL_EXT_nonuniform_qualifier : require
#extension GL_EXT_buffer_reference_uvec2 : require
#extension GL_EXT_samplerless_texture_functions : require
layout(set=0,binding=0) uniform sampler smp[10];
layout(set=0,binding=1) uniform texture2D tex2[];
layout(set=0,binding=1) uniform texture3D tex3[];
layout(set=0,binding=1) uniform utexture2D texu[];
layout(set=0,binding=2) uniform writeonly image2D img2[]; // what is read back names its format where it is read: most Intel cards cannot do without
layout(set=0,binding=2) uniform writeonly image3D img3[];
const int REPEAT=0, EDGE=1, SMOOTH=2, POINT=3, TILES=4, TILES_POINT=5; // samplers: 0, 1 with smaller versions and anisotropy; 4, 6, 7: smaller versions, anisotropy 0, 4 and 8 as in the game; 8, 9: anisotropy 4 and 8, no blending of the smaller versions; 2, 3: none
const uint NONE=0xFFFFFFFFu, LAST=16383u; // LAST: the end of the list of pictures (TEXTURES in gpu.rs)
// A driver may fetch the entry of a picture before it knows whether the shader wants it. With NONE that lies 4 billion entries behind the list, so every number is kept inside it (issue 5: "wrong read" at night on RDNA 2)
#define HELD(t) min(uint(t),LAST)
#define TEX(t,s) sampler2D(tex2[nonuniformEXT(HELD(t))],smp[s])

layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Words { uint w[]; };
struct Draw { uint material, first, move, count; };
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Draws { Draw d[]; };
struct Piece { Words verts, index; Draws draws; uint cell, car; }; // car: its points are laid out in another way
layout(buffer_reference,scalar,buffer_reference_align=8) readonly buffer Pieces { Piece p[]; };
struct Cell { uint top, walls; vec2 corner; }; // light maps
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Cells { Cell c[]; };
const uint LEAF=1, ATLAS=2, TWO=4, BLEND=8, GROUND=16, SHADOWED=32, WINDOW=64, STAINED=128, TINTED=256, WORLD=512, ABOVE=1024, EVEN=2048, DULL=4096, MASKED=8192, SHAPED=16384, FACING=32768, WATER=65536, SIGNAL=131072; // SHADOWED: the game puts its shadow map on it, WINDOW: glass that reflects a picture, STAINED: large spots on the ground, TINTED: its points have a colour, ABOVE: the plain ground far away, in the original look with the picture of the whole city from above in lines2 and its light in filters, EVEN: leaves (grass) that the game lights without asking where they are turned
struct Material { uint diffuse, diffuse2, lines, marks, detail, flags; int light; float alphaRef; vec4 detailUv; vec3 tint; float push; vec3 spec; float shine; vec2 fade; uint height, lines2, filters; float sharper; uint map, kinds; float often; }; // lines2: the lines read as the game does it, as sRGB. Leaves have in detailUv: height of the middle of the crown, how much higher it is than the lowest leaves, wind: pace and metres
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Materials { Material m[]; };
struct CarMaterial { uint tex, prog, packed_, inside; vec4 spec; vec3 reflect_; float push; vec3 base; uint lamp; vec4 shine, sharp; uint filters; float sharper; vec3 c2; uint cell; vec3 c3; uint marks; vec4 paint; vec4 coat; vec4 soil; uint grime; }; // prog: 0 paint, 1 glass, 2 the rest, 3 decal, 4 people. From c2 on it belongs to one car on the road: its paint, the light map it stands in (cell), the sheet of scratches; coat: sheen, its power, brake lights (3: on), reverse; soil: how dusty (0-1), height of its lowest point, snow that lies on it (0.5 while driving, 1.2 snowed under), drops of water (0-1)
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer CarMaterials { CarMaterial m[]; };
struct Move { mat4 now, old; }; // places of the car's body and wheels, seen from the camera now and a frame ago
layout(buffer_reference,scalar,buffer_reference_align=4) readonly buffer Moves { Move m[]; };
// Light, sky, haze and picture of a mood of the game, see Air in render.rs. Of the ambient light: the middle, and half of the way from the side in the shade
struct Air { vec3 sun; float skyUp; vec3 spec; float skyMix; vec3 carSpec; float hazeNear; vec3 around; float hazeMost; vec3 half_; uint lut; vec3 haze; float grain; vec3 skyTo; float grainFrom; vec3 bloom; float glowFrom; vec4 tone; vec2 border; uint sky; float skyTurn; vec3 skySun; float skyGrey; uint clear; vec3 mirror; float boost, pane; };
struct Veil { uint map, shade; vec3 from; }; // clouds: the sky seen from a point, and the sun that gets to the ground around it
layout(buffer_reference,scalar,buffer_reference_align=8) readonly buffer Frame {
  mat4 vp, old;                                                    // from the camera (without its place) to the screen; a frame ago
  vec3 rx; float near; vec3 ry; float time; vec3 rz; uint frame;    // the ray of a pixel: x*rx + y*ry + rz
  vec3 eye; float bias; vec3 eyeOld; float sunSize; vec3 right; float fog; vec3 up; uint mode;
  vec2 size, full, jitter, jitterOld;                              // size: what is drawn, full: the window
  uvec2 pieces, cells, materials, moves, carMaterials, world;
  vec3 c2; uint carCell; vec3 c3; float relief; vec4 paint; vec4 coat;    // paint: power, bias, reflection, its power; coat: sheen, its power
  uint albedo, normal, baked, motion, id, depth, noise, colour;    // pictures of this frame
  vec3 rxOld; uint depthOld; vec3 ryOld; uint normalOld; vec3 rzOld; uint blue; // the last frame
  uint shadow, bounce, shaft, detail;                              // finished light from the rays; how many rays, 0 to 3; 4: a film
  vec4 set0, set1, set2, set3;                                     // strengths of the effects, see render.rs
  Air air; Veil veil[2]; float veilMix;                            // clouds a moment ago and now
  uint scene;                                                      // the last picture before the picture effects, small; NONE: there is none
  uint cube, panes, stains; float reach; vec3 sunDir;
  vec4 flash, sea, carAt, carFwd, carGo; float night; uint wet, seaId, lampsAt; Words lamps; uint rooms, idOld, lit; Words others, signs; uint othersN, signsN; vec4 pick; float ring; vec4 sunX, sunY, sunZ, sunAt[2]; uvec4 sunMaps; vec4 carLamp; vec3 aim[3]; uint aft; mat4 aftVp; float beam; uint beaconsN; Words beacons; float timeOld; /* Shift: the car that is meant, where and how bright (0: not shown); ring: how far its light reaches [m]. others: cars near the camera with their lamps on, 9 numbers each: middle, half its length, direction, brake, how far each headlight is from the middle. signs: crossings with lights, 6 each: x, z, the first direction (x, z), what it shows, what the other one shows (0 red, 1 green, 2 yellow) */ // the modern look. rooms: which facade tiles have windows; flash: where a lightning is, how bright; sea: time, how rough, a floating car (0: none, 1: it leans far, 2: upright), its speed; carAt: middle of the car, a number of the storm; carFwd: its heading (x, z), half of its length and width; carGo: its way since the last frame; night: 0-1; wet: map of the sea; lamps: the street lamps in squares of 32 m
  // sunX, sunY: to the right and up as the sun sees it, sunZ: towards it, times and plus what makes the depth in its maps; sunAt: middle and half of the width of the two maps, near and far; sunMaps: the city, near and far, the cars the same (shadow.rs)
  // sunDir: where the sun is; the rest only for the original look: what the windows reflect (six sides of a cube in a row), how much each pane differs, spots on the ground, how far shadows are thrown from [m]
};
const uint RAYS=1, SHAFTS=2, PATHS=4, FLARE=8, FRINGE=16, FOCUS=32, SHARP=64, FXAA=128, CLOUDS=256, RAIN=512, STORM=1024, SNOW=2048, MAPS=4096, THRIFTY=8192, STEADY=16384, LACQUER=32768; // mode, the same in render.rs

#define CLOSED ((f.mode&(RAIN|SNOW))!=0) // clouds from one end of the sky to the other
#define THRIFT ((f.mode&THRIFTY)!=0) // weak cards: half of the rays, simpler reflections, fewer steps
#define SKIPPED(p) (THRIFT&&(((p).x+(p).y+int(f.frame))&1)!=0) // then every frame has rays only for every second pixel, like a chessboard; calm.comp fills in the others
#ifdef ORIGINAL_LIGHT
#define PLAIN true
#else
#define PLAIN ((f.mode&RAYS)==0) // the light of the original game
#endif
#define SUN f.air.sun
#define SPEC f.air.spec
#define CARSPEC f.air.carSpec
#define MIRROR ((f.air.mirror.x*dir+f.air.mirror.y*ao+.25)*f.air.mirror.z) // how much a car shows of the picture around it: less in the shade (g_vecShadowModifier), times the mood's vehEnvmapmultiplier
#define SUNTINT (f.air.sun/vec3(3.,2.923,2.554)) // against the clear day the colours of the effects were chosen for
#define SUNDIR f.sunDir // of the game, in the modern look of the chosen hour (sky.rs)
#define SPECDIR (PLAIN?PLAINSPEC:f.sunDir)
const vec3 AMBDIR=normalize(vec3(.25,.76,.6)), PLAINSPEC=normalize(vec3(.384,.768,-.512)), CITYSPEC=normalize(vec3(1.5,.9,-4.)); // SPECDIR: for cars in the game
#define ambient(n) (f.air.half_*dot(n,PLAIN?AMBDIR:vec3(0.,1.,0.))+f.air.around) // the modern look: more from above
float turn(vec3 d){ return atan(d.x,d.x==0.&&d.z==0.?1.:d.z)/6.283185; } // straight up there is no direction, and every graphics card would answer something else
float luma(vec3 c){ return dot(c,vec3(.2125,.7154,.0721)); }
// The sky of the game: a dome with a picture. Its shape and formula are in skies.sp (Sky_PS), what a mood does to it in Driver.exe (0x595260). d: at the horizon or above it, cone: how wide the seen part is
vec3 dome(Frame f, vec3 d, float cone){
  const vec3 R[5]=vec3[5](vec3(.3090,.9511,0.),vec3(.5878,.8090,.1917),vec3(.8090,.5878,.4127),vec3(.9511,.3090,.6912),vec3(1.,-.01,1.)); // rings: how far to the side, how high, row of the picture
  float v=0., lod=max(0.,log2(cone*326.)); vec2 q=vec2(length(d.xz),d.y);
  if(d.y<.9511){ int i=d.y>.8090?0:d.y>.5878?1:d.y>.3090?2:3; float a=R[i].x*q.y-R[i].y*q.x, b=R[i+1].x*q.y-R[i+1].y*q.x; v=mix(R[i].z,R[i+1].z,clamp(a/(a-b),0.,1.)); } else lod=max(lod,6.*smoothstep(.9511,1.,d.y)); // straight up there is only one row, blurred here
  float edge=.5*exp2(lod)/512.; vec3 c=textureLod(TEX(f.air.sky,TILES),vec2(turn(d)+f.air.skyTurn,clamp(v,edge,1.-edge)),lod).rgb;
  c=mix(c,f.air.skyTo,f.air.skyMix)*f.air.skyUp; return min(mix(c,vec3(luma(c)),f.air.skyGrey),6.);
}
// The same sky without the clouds that are painted on it
vec3 clearDome(Frame f, vec3 d){
  if(!PLAIN&&CLOSED) return vec3(.94,1.,1.08)*luma(f.air.around)*(.50+.75*clamp(d.y,0.,1.)); // a closed sky is brightest straight up
  if(!PLAIN) return textureLod(TEX(f.air.clear,TILES),vec2(turn(d)+f.air.skyTurn,clamp(sqrt(asin(clamp(d.y,0.,1.))/1.570796),.5/64.,1.-.5/64.)),0.).rgb*f.air.skyTo; // worked out from the air, sky.rs; skyTo: what the mood makes of it
  vec3 c=textureLod(TEX(f.air.clear,TILES),vec2(turn(d)+f.air.skyTurn,clamp(asin(clamp(d.y,0.,1.))/1.570796,.5/64.,1.-.5/64.)),0.).rgb;
  c=mix(c,f.air.skyTo,f.air.skyMix)*f.air.skyUp; return min(mix(c,vec3(luma(c)),f.air.skyGrey),6.);
}
const float CLOUDS_LOW=950., CLOUDS_HIGH=2300., CLOUDS_WIDE=9000.;
// Light of the clouds in a direction and how much is seen through them. The maps were made from other places: the direction is moved as for something in the middle of the clouds
vec4 veil(Frame f, vec3 d, float cone){
  vec4 o[2]; float lod=max(0.,log2(cone*652.)), edge=.5*exp2(lod)/1024.; vec3 eye=vec3(f.eye.x,min(f.eye.y,600.),f.eye.z); /* above the clouds, in Shift, the direction would turn round; clouds.rs does the same */ for(int i=0;i<2;i++){ vec3 q=normalize(d*((1400.-eye.y)/max(d.y,.01))+eye-f.veil[i].from); o[i]=textureLod(TEX(f.veil[i].map,TILES),vec2(turn(q),clamp(sqrt(asin(clamp(q.y,0.,1.))/1.570796),edge,1.-edge)),lod); }
  return mix(o[0],o[1],f.veilMix);
}
// The sun on a point of the world after the clouds
float shade(Frame f, vec3 P){
  if((f.mode&CLOUDS)==0) return 1.; float s[2]; for(int i=0;i<2;i++){ vec2 q=(P.xz-SUNDIR.xz/SUNDIR.y*P.y-f.veil[i].from.xz)/CLOUDS_WIDE; s[i]=mix(textureLod(TEX(f.veil[i].shade,EDGE),q+.5,0.).r,1.,smoothstep(.4,.5,max(abs(q.x),abs(q.y)))); }
  return mix(1.,mix(s[0],s[1],f.veilMix),f.set2.y);
}
// ---- night. A sky full of stars, and the light of street lamps, of windows and of the car's own lamps
float dice3(vec3 q){ q=fract(q*vec3(.1031,.1030,.0973)); q+=dot(q,q.yzx+33.33); return fract((q.x+q.y)*q.z); }
vec3 stars(Frame f, vec3 d){
  vec3 q=d*190., i=floor(q), r=q-i-.5; float h=dice3(i), k=step(.985,h), s=k*exp(-dot(r,r)*26.)*(.15+pow(fract(h*917.),6.)*2.5); return mix(vec3(.7,.8,1.),vec3(1.,.85,.65),fract(h*3571.))*s*.16*smoothstep(.02,.35,d.y);
}
vec3 lampColour(uint i){ return mix(vec3(1.,.56,.22),vec3(1.,.80,.56),float((i*2654435761u)>>31)); } // old lamps and new ones
// Light of the lamps on a surface, or on the air when rough is 2. shine: what shines back towards E, on something with this roughness
vec3 lamps(Frame f, vec3 P, vec3 n, vec3 E, float rough, out vec3 shine){
  shine=vec3(0.); vec3 sum=vec3(0.); ivec2 c=ivec2(floor(P.xz/32.))+160; if(f.night<=0.||any(lessThan(c,ivec2(0)))||any(greaterThanEqual(c,ivec2(320)))) return sum; uint k=uint(clamp(c.y,0,319)*320+clamp(c.x,0,319)), end=f.lamps.w[k+1]; /* inside the list also when the driver reads before the question above is answered */ float a2=rough*rough; a2*=a2;
  for(uint j=f.lamps.w[k];j<end;j++){
    uint i=f.lamps.w[j], w=f.lampsAt+i*3u; vec3 L=vec3(uintBitsToFloat(f.lamps.w[w]),uintBitsToFloat(f.lamps.w[w+1]),uintBitsToFloat(f.lamps.w[w+2]))-P; float d2=dot(L,L); if(d2>1024.) continue; float d=sqrt(d2), q=1.-d2/1024.; L/=max(d,1e-3);
    vec3 e=lampColour(i)*(f.night*62.*q*q/(d2+6.)*(.12+.88*smoothstep(-.05,.65,L.y))); float nl=max(dot(n,L),0.); sum+=e*(rough>1.5?1.:nl); if(rough<1.&&nl>0.){ vec3 h=normalize(L+E); float nh=max(dot(n,h),0.), t=nh*nh*(a2-1.)+1.; shine+=e*nl*min(a2/(12.566*t*t*max(dot(n,E),.15)*max(nl,.15)),40.); }
  } return sum;
}
// One of the lamps that light a place, the brighter ones more often. u: a random number; air: a place in the air, without a direction. to: the way to it; the result: its light divided by how often it is chosen, 0: none
vec3 oneLamp(Frame f, vec3 P, vec3 n, bool air, float u, out vec3 to){
  to=vec3(0.); vec3 best=vec3(0.); float sum=0., own=0.; ivec2 c=ivec2(floor(P.xz/32.))+160; if(f.night<=0.||any(lessThan(c,ivec2(0)))||any(greaterThanEqual(c,ivec2(320)))) return best; uint k=uint(clamp(c.y,0,319)*320+clamp(c.x,0,319)), end=f.lamps.w[k+1]; /* inside the list also when the driver reads before the question above is answered */
  for(uint j=f.lamps.w[k];j<end;j++){
    uint i=f.lamps.w[j], w=f.lampsAt+i*3u; vec3 L=vec3(uintBitsToFloat(f.lamps.w[w]),uintBitsToFloat(f.lamps.w[w+1]),uintBitsToFloat(f.lamps.w[w+2]))-P; float d2=dot(L,L); if(d2>1024.) continue; float q=1.-d2/1024., y=L.y/max(sqrt(d2),1e-3), nl=air?1.:max(dot(n,L),0.)/max(sqrt(d2),1e-3);
    vec3 e=lampColour(i)*(f.night*62.*q*q/(d2+6.)*(.12+.88*smoothstep(-.05,.65,y))*nl); float much=luma(e); if(much<=0.) continue; sum+=much; float p=much/sum; if(u<p){ best=e; own=much; to=L; u/=p; } else u=(u-p)/max(1.-p,1e-6);
  } return own>0.?best*(sum/own):vec3(0.);
}
#define word(b,i) uintBitsToFloat((b).w[i])
// A dipped headlight: how bright it shines so far to the side (h) and up (v), as tangents. Most of it goes just below the horizon and little down to the road close by, so that the road is lit evenly from a few metres to forty and not burnt out before the bumper
float dipped(float h, float v){ float down=max(-v-.015,0.); return (exp(-h*h*5.)*.55+exp(-h*h*20.)*.6)*(exp(-down*26.)+.035*exp(-down*3.))*mix(.03,1.,smoothstep(.02,-.02,v))+.05*exp(-down*.9)*smoothstep(.02,-.25,v)/(1.+h*h*1.2); } // the last part is the light that spills out of the lamp, down to the bumper
const vec3 TAIL=vec3(1.,.075,.035); // what a red lamp throws on the street
// The headlights and tail lights of the other cars at night, one beam for both lamps of a pair. to: the way to the strongest one, best: its part
vec3 beams(Frame f, vec3 P, vec3 n, out vec3 to, out vec3 best){
  vec3 sum=vec3(0.); best=vec3(0.); to=vec3(0.); float top=0.;
  for(uint i=0u;i<f.othersN;i++){
    uint k=i*9u; vec3 at=vec3(word(f.others,k),word(f.others,k+1u),word(f.others,k+2u)), L=P-at; float l2=dot(L,L); if(l2>4200.) continue; float half_=word(f.others,k+3u), brake=word(f.others,k+7u); vec3 z=vec3(word(f.others,k+4u),word(f.others,k+5u),word(f.others,k+6u)); float fwd=dot(L,z); vec3 c=vec3(0.), from;
    if(fwd>half_*.85){ vec3 x=normalize(vec3(z.z,0.,-z.x)), y=cross(z,x); from=at+z*(half_+.05); float side=word(f.others,k+8u); for(int j=0;j<2;j++){ vec3 d=P-(from+x*(j==0?side:-side)); float e2=dot(d,d), e=sqrt(e2); d/=max(e,1e-3); float a=max(dot(d,z),.05), h=dot(d,x)/a, v=dot(d,y)/a; c+=vec3(1.,.95,.86)*(max(dot(n,-d),0.)*dipped(h,v)*820./(e2+14.)*smoothstep(62.,30.,e)); } } // one light from each headlight, half as strong
    else if(fwd<0.&&l2<64.){ from=at-z*(half_+.05); vec3 x=normalize(vec3(z.z,0.,-z.x)); float side=word(f.others,k+8u); for(int j=0;j<2;j++){ vec3 d=from+x*(j==0?side:-side)-P; float e2=dot(d,d); c+=TAIL*((.16+.62*brake)*max(dot(n,d)/sqrt(e2),0.)*.8/(e2+1.3)*smoothstep(.55,1.25,-fwd/half_)); } } else continue;
    sum+=c; float m=luma(c); if(m>top){ top=m; best=c; to=from-P; }
  } return sum*f.beam;
}
// What the beacons of the police throw on the walls and the street. to: the way to the strongest one, best: its part
vec3 beacons(Frame f, vec3 P, vec3 n, out vec3 to, out vec3 best){
  vec3 sum=vec3(0.); best=vec3(0.); to=vec3(0.); float top=0.;
  for(uint i=0u;i<f.beaconsN;i++){ uint k=i*6u; vec3 d=vec3(word(f.beacons,k),word(f.beacons,k+1u),word(f.beacons,k+2u))-P; float l2=dot(d,d); if(l2>2500.) continue; float l=sqrt(l2); vec3 c=vec3(word(f.beacons,k+3u),word(f.beacons,k+4u),word(f.beacons,k+5u))*(max(dot(n,d)/l,0.)*46./(l2+5.)*smoothstep(50.,25.,l)); sum+=c; float m=c.r+c.g+c.b; if(m>top){ top=m; best=c; to=d; } }
  float k=1.+2.5*max(f.beam-f.night,0.); best*=k; return sum*k;
}
// Is there light behind this glass. Rooms are squares of the wall, each with its own number; g: which way the wall is turned
// The direction goes in steps of 5 degrees. Measured in each pixel it differs a little, and thousands of metres from the middle of the map that was enough to put neighbouring pixels in different rooms: the windows flickered
vec3 room(Frame f, vec3 P, vec3 g, float much, vec3 V, float far){ // V: the way one looks, far: from how far [m]
  if(f.night<=0.) return vec3(0.); float turn=(floor(atan(g.z,g.x)/.0872665+.37)+.13)*.0872665; vec2 w=vec2(cos(turn),sin(turn)), q=vec2(dot(P.xz,vec2(-w.y,w.x))/3.9,P.y/3.3); vec3 i=vec3(floor(q),floor(turn*11.4592)); /* where along the wall, how high, which way it is turned. Not how deep: a wall can lie right on such a border */ if(much>.5) i.y=0.; /* a shop is one room, however high its window is */ float h=dice3(i+vec3(7.,3.,11.)), b=dice3(vec3(floor(q.x/15.),i.z,1.)); if(h>much*(.35+1.3*b)) return vec3(0.);
  float t=dice3(vec3(i.x,floor(i.y/3.),i.z)+vec3(31.,5.,2.)), office=step(.74,t), power=.25+1.1*fract(t*37.); vec3 lamp=mix(vec3(1.,.60,.27),vec3(.82,.92,1.),office); vec3 even=lamp*(power*.45); if(far>220.) return even*f.night;
  // A look into the room (interior mapping, van Dongen 2008): the ray goes on behind the glass to a wall, the floor or the ceiling. x along the wall, y up, z into the house
  const vec2 S=vec2(3.9,3.3); vec3 p=vec3(fract(q)*S,0.), d=vec3(dot(V.xz,vec2(-w.y,w.x)),V.y,max(-dot(V.xz,w),.06)); d+=vec3(lessThan(abs(d),vec3(1e-4)))*1e-3; float deep=much>.5?5.5:3.2+2.*fract(t*91.);
  vec3 to=vec3(d.x>0.?S.x:0.,d.y>0.?S.y:0.,deep), k=(to-p)/d; float e=min(k.x,min(k.y,k.z)), u=dice3(i+vec3(3.,17.,29.)); vec3 H=p+d*e, L=vec3(S.x*.5,S.y-.35,deep*.5), paint=mix(mix(vec3(.80,.70,.55),vec3(.55,.62,.60),fract(u*7.)),vec3(.80,.80,.78),office), c=paint, n=vec3(0.,0.,-1.);
  if(e==k.y){ n=vec3(0.,-sign(d.y),0.); c=d.y>0.?vec3(.85):mix(vec3(.32,.20,.12),vec3(.30,.31,.33),office); }
  else { if(e==k.x) n=vec3(-sign(d.x),0.,0.); float a=e==k.x?H.z:H.x; vec2 r=vec2(fract(a*.62+u),H.y); vec3 thing=mix(vec3(.24,.13,.07),vec3(.20,.28,.36),step(.5,fract(u*13.+floor(a*.62+u)*.37))); // pictures, shelves and doors on the walls
    float s=fract(u*29.+floor(a*.62+u)*.61); if(s<.38){ if(abs(r.x-.5)<.30&&abs(r.y-1.75)<.36) c=thing*1.5; } else if(s<.62){ if(abs(r.x-.5)<.36&&r.y<2.05) c=mix(thing,vec3(dice3(vec3(floor(a*14.),floor(r.y*3.1),u))*.6+.08),step(.12,fract(r.y*3.1))); } else if(s<.74&&abs(r.x-.5)<.28&&r.y<2.1) c=thing*.7; }
  float l2=dot(L-H,L-H), lit=.20+1.5*max(dot(normalize(L-H),n),0.)/(1.+.55*l2)+.10; vec3 o=c*lamp*lit; if(e==k.y&&d.y>0.){ vec2 b=abs(H.xz-L.xz); o=lamp*(office>0.?(abs(fract(H.x/1.3)-.5)<.22&&b.y<.9?3.2:.5):.45+2.6*smoothstep(.45,.10,length(b))); }
  for(int j=0;j<2;j++){ float z=j==0?deep*.35:deep*.68, x=(p.x+d.x*z/d.z), y=p.y+d.y*z/d.z, m=floor(x*1.1+u*9.+float(j)*3.), v=dice3(vec3(m,u*50.,float(j))), top=v<.35?0.:.55+.55*v+(v>.86?.75:0.); if(z/d.z<e&&y<top&&y>0.&&abs(fract(x*1.1+u*9.)-.5)<(v>.86?.24:.46)){ o=mix(vec3(.17,.10,.06),vec3(.09,.12,.17),fract(v*17.))*lamp*(.35+.45*y); break; } } // sofas, tables, somebody standing
  float a=fract(u*53.), side=abs(p.x/S.x-.5)*2.; if(office<.5&&a>.30){ float open=a>.86?0.:.45+.35*fract(a*9.); if(side>open) o=mix(o,lamp*mix(vec3(.62,.50,.36),vec3(.55,.24,.16),step(.6,fract(a*31.)))*(.42+.16*sin(p.x*34.+sin(p.x*9.)*2.)),.88); } // curtains with the light behind them
  else if(office>.5&&a>.5&&p.y>S.y*(.35+.4*fract(a*9.))) o=mix(o,lamp*.55,.55+.45*step(.35,fract(p.y*13.))); // blinds
  return mix(o*power*.95,even,smoothstep(110.,220.,far))*f.night;
}
// A lightning: a broken line from the clouds to the ground, with branches
float jag(float y, float n){ float s=0., a=1., k=9.; for(int i=0;i<5;i++){ float x=y*k+n*(3.1+float(i)), j=floor(x); s+=a*(mix(dice3(vec3(j,n,float(i))),dice3(vec3(j+1.,n,float(i))),x-j)-.5); a*=.52; k*=2.3; } return s; }
vec3 bolt(Frame f, vec3 d){
  vec2 b=normalize(f.flash.xz); float n=f.carAt.w, c=dot(normalize(d.xz+1e-6),b); if(c<.8||d.y<0.) return vec3(0.); float x=d.x*b.y-d.z*b.x, y=d.y/max(length(d.xz),.05), s=0., top=.42; if(y>top) return vec3(0.);
  for(int i=0;i<4;i++){ float from=i==0?top:top*(.35+.55*fract(n*(1.7+float(i)))), to=i==0?0.:from*.45; if(y>from||y<to) continue; float lean=i==0?0.:(fract(n*(5.3+float(i)))-.5)*1.1, at=.16*jag(y,n)+(i==0?0.:.16*(jag(from,n)-jag(y,n))+lean*(from-y)+.05*jag(y,n+float(i)*7.)), w=(i==0?.0026:.0013), q=abs(x-at); s+=(i==0?1.:.4)*(exp(-q*q/(w*w))*26.+exp(-q/.02)*.8); }
  return vec3(.72,.80,1.)*s*min(f.flash.w,1.5);
}
// All that is above the city
vec3 heaven(Frame f, vec3 d, float cone){
  if(PLAIN) return dome(f,d,cone)+(f.night>0.&&!CLOSED?(cone<.02?stars(f,d)*2.2:vec3(0.))+vec3(.085,.056,.036)*exp(-max(d.y,0.)*7.):vec3(0.))+(f.flash.w>.04?bolt(f,d)*.35:vec3(0.)); /* the lights of the city in the air over the horizon */ vec4 v=(f.mode&CLOUDS)!=0?veil(f,d,CLOSED?max(cone,.018):cone):vec4(0.,0.,0.,1.); if(CLOSED) v.rgb*=clamp(pow(luma(v.rgb)/max(luma(f.air.around)*.62*(1.-v.a),1e-4),.6),.55,1.2)*((f.mode&STORM)!=0&&f.night<=0.?vec3(.56,.60,.66):vec3(1.)); /* rain clouds have dark bellies */ float s=max(dot(d,SUNDIR),0.);
  return (clearDome(f,d)+SUN*(.10*pow(s,220.)+12.*(f.night>0.?2.5*smoothstep(.99984,.99988,s):smoothstep(.99994,.99998,s))*v.a*step(cone,.004))+(f.night>0.&&!CLOSED&&cone<.02?stars(f,d):vec3(0.)))*v.a+v.rgb*(1.+f.flash.w*(1.2+9.*pow(max(dot(d,f.flash.xyz),0.),14.)))+(f.flash.w>.04?bolt(f,d):vec3(0.));
}
#define sky(d) dome(f,vec3((d).x,max((d).y,0.),(d).z),.01)
vec2 oct(vec3 n){ n/=abs(n.x)+abs(n.y)+abs(n.z); return n.y>=0.?n.xz:(1.-abs(n.zx))*vec2(n.x>=0.?1.:-1.,n.z>=0.?1.:-1.); }
vec3 unoct(vec2 e){ vec3 n=vec3(e.x,1.-abs(e.x)-abs(e.y),e.y); if(n.y<0.) n.xz=(1.-abs(n.zx))*vec2(n.x>=0.?1.:-1.,n.z>=0.?1.:-1.); return normalize(n); }

// ---- places on the screen
vec2 ndc(Frame f, vec2 p){ vec2 q=p/f.size*2.-1.; return vec2(q.x,-q.y)-f.jitter; }                    // p: in pixels, the middle of the first one is .5
vec3 look(Frame f, vec2 p){ vec2 q=ndc(f,p); return q.x*f.rx+q.y*f.ry+f.rz; }
vec3 place(Frame f, ivec2 p, float z){ return look(f,vec2(p)+.5)*(f.near/z); }                       // from the camera
vec3 placeOld(Frame f, ivec2 p, float z){ vec2 q=(vec2(p)+.5)/f.size*2.-1.; q=vec2(q.x,-q.y)-f.jitterOld; return (q.x*f.rxOld+q.y*f.ryOld+f.rzOld)*(f.near/z)+f.eyeOld-f.eye; }
// How far the thing in this pixel has moved on the screen since the last frame. The sky has no depth, so it comes from the camera
vec2 moved(Frame f, ivec2 p, float z){ if(z>0.) return texelFetch(tex2[f.motion],p,0).xy; vec2 a=ndc(f,vec2(p)+.5); vec4 w=f.old*vec4(look(f,vec2(p)+.5),0.); return w.w>0.?(a-w.xy/w.w)*.5:vec2(0.); }
// The shadow of the player's car goes with the car, not with the road. Does the way from this place to the sun pass the car, or is it right beside it. P: from the camera
bool byCar(Frame f, vec3 P, float more){
  vec3 L=P+f.eye-f.carAt.xyz, z=vec3(f.carFwd.x,0.,f.carFwd.y), x=vec3(z.z,0.,-z.x), q=vec3(dot(L,x),L.y,dot(L,z)), d=vec3(dot(SUNDIR,x),SUNDIR.y,dot(SUNDIR,z)), h=vec3(f.carFwd.w+more,1.1+more,f.carFwd.z+more); if(dot(L,L)>2500.) return false;
  d+=vec3(lessThan(abs(d),vec3(1e-4)))*1e-3; vec3 a=(-h-q)/d, b=(h-q)/d, lo=min(a,b), hi=max(a,b); return max(max(lo.x,lo.y),max(lo.z,0.))<=min(hi.x,min(hi.y,hi.z));
}
// Where on the screen (0-1, y down) a place is now
vec2 spot(mat4 vp, vec3 P){ vec4 w=vp*vec4(P,1.); return w.w>0.?vec2(w.x,-w.y)/w.w*.5+.5:vec2(-9.); }
vec3 fold(vec3 c){ return c/(1.+luma(c)); } vec3 unfold(vec3 c){ return c/max(1.-luma(c),1e-3); }        // very bright things must not win over the rest
vec3 crisp(uint t, vec2 q, vec2 s){ // a sharp sample of a picture of the size s, Catmull-Rom from 5 samples
  vec2 p=q*s, c=floor(p-.5)+.5, r=p-c, w0=r*(-.5+r*(1.-.5*r)), w1=1.+r*r*(-2.5+1.5*r), w2=r*(.5+r*(2.-1.5*r)), w3=r*r*(-.5+.5*r), w=w1+w2, m=(c+w2/w)/s, a=(c-1.)/s, b=(c+2.)/s; vec4 o=vec4(0.);
  #define ADD(x,y,k) o+=vec4(textureLod(TEX(t,SMOOTH),vec2(x,y),0.).rgb,1.)*(k)
  ADD(m.x,a.y,w.x*w0.y); ADD(a.x,m.y,w0.x*w.y); ADD(m.x,m.y,w.x*w.y); ADD(b.x,m.y,w3.x*w.y); ADD(m.x,b.y,w.x*w3.y); return max(o.rgb/o.a,0.);
}
ivec2 quarter(uint frame){ return ivec2(frame&1u,(frame>>1u^frame)&1u); }                            // which pixel of 2x2 stands for all four
#define QUARTER ((f.mode&STEADY)!=0?ivec2(0):quarter(f.frame)) // of the light from around: always the same one for NRD, which takes thin things for others when it changes
// Evenly spread random numbers, other ones for each pixel, frame and use
vec4 dots(Frame f, ivec2 p, uint use){ return fract(texelFetch(tex2[f.blue],(p+ivec2(use*19u,use*37u))&63,0)+float(f.frame&1023u)*vec4(.8566749,.7338919,.6287067,.5385973)); }
mat3 around(vec3 n){ float s=n.z>=0.?1.:-1., a=-1./(s+n.z), b=n.x*n.y*a; return mat3(vec3(1.+s*n.x*n.x*a,s*b,-s*n.x),vec3(b,s+n.y*n.y*a,-n.y),n); }
// The light a ray brings when it meets nothing: the sky with an even veil of cloud, below it the sunlit ground
vec3 skyLight_(Frame f, vec3 d){ vec3 up=f.air.around+f.air.half_, g=(up+SUN*SUNDIR.y)*.16; return mix(g,mix(clearDome(f,d),vec3(1.08,1.,.88)*luma(up)*1.2,.5),smoothstep(-.04,.04,d.y)); }
#define skyLight(d) skyLight_(f,d)
// Banks of fog that drift in from the bay, when fog was chosen: how thick the air is on the way, about 1 on average
float knot(vec2 c){ vec3 q=fract(vec3(c.xyx)*.1031); q+=dot(q,q.yzx+33.33); return fract((q.x+q.y)*q.z); }
float puff(vec2 u){ vec2 c=floor(u), k=u-c; k=k*k*(3.-2.*k); return mix(mix(knot(c),knot(c+vec2(1.,0.)),k.x),mix(knot(c+vec2(0.,1.)),knot(c+vec2(1.,1.)),k.x),k.y); }
float banks(Frame f, vec3 d, float far){ float s=0., reach=min(far,1600.); for(int i=0;i<4;i++){ vec2 p=f.eye.xz+d.xz*reach*(float(i)+.5)*.25-f.time*vec2(5.5,2.); s+=puff(p/210.)*.65+puff(p/71.)*.35; } return .25+1.5*smoothstep(.25,.75,s*.25); }
// The air of the modern look: thicker close to the ground, bright towards the sun. d: from the camera, far: metres
vec3 misty(Frame f, vec3 c, vec3 d, float far){
  float up=clamp(d.y*far/220.,-6.,60.), low=abs(up)<1e-3?1.:(1.-exp(-up))/up, deep=f.fog*f.air.hazeMost*far*(2.4e-5+7.5e-5*exp(-max(f.eye.y,0.)/220.)*low), s=dot(d,SUNDIR);
  if(f.fog>1.) deep*=mix(1.,banks(f,d,far),smoothstep(1.,4.,f.fog));
  vec3 lit=clearDome(f,normalize(vec3(d.x,max(d.y,0.)+.06,d.z))); lit=mix(lit,vec3(1.10,1.,.86)*luma(lit),.45)*f.air.haze; if(f.fog>1.) lit=mix(lit,vec3(.97,1.,1.03)*luma(lit)*.95,1.-1./f.fog); lit+=SUN*(.030*(1.-.45)/pow(1.+.45-1.342*s,1.5)*.6);
  return mix(lit,c,exp(-deep*vec3(.80,1.,1.22)));
}
