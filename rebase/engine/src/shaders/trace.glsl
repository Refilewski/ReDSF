// Rays through the city and the car. Before it: common.glsl, #define RAYS_, surface.glsl, and f, the frame.
// Things that are hit show the light baked by the game, so one ray brings light that has already bounced many times.
#extension GL_EXT_ray_query : require
#ifdef METAL // no structure can be made from an address there: metal.m binds the one of this frame
layout(set=1,binding=0) uniform accelerationStructureEXT world_;
#define WORLD_ world_
#else
#define WORLD_ accelerationStructureEXT(f.world)
#endif
const uint CITY=1, CAR=2, OTHERS=4; // CAR: every car, OTHERS: all but the player's
vec3 up_(vec3 P, bool wet){ if(wet&&P.y<.05) P.y=.05; return P; } // for the rays the sea is flat: they start above it
uvec3 corners(Piece p, Draw d, uint prim){ uint i=d.first+prim*3; return p.car!=0?uvec3(i,i+1,i+2):uvec3(p.index.w[i],p.index.w[i+1],p.index.w[i+2]); }
bool hole(uint piece, uint geo, uint prim, vec2 b, bool front){
  Piece p=Pieces(f.pieces).p[piece]; Draw d=p.draws.d[geo]; Material m=Materials(f.materials).m[d.material]; if(PLAIN&&!front&&p.car==0&&(m.flags&LEAF)==0) return true; if(m.alphaRef<0.||m.diffuse==NONE) return false;
  uvec3 c=corners(p,d,prim)*8+3; vec2 u=unpackHalf2x16(p.verts.w[c.x])*(1.-b.x-b.y)+unpackHalf2x16(p.verts.w[c.y])*b.x+unpackHalf2x16(p.verts.w[c.z])*b.y;
  return textureLod(TEX(m.diffuse,TILES),u,PLAIN?0.:1.).a<m.alphaRef; // wire fences vanish in the smaller versions
}
#define WALK(q) while(rayQueryProceedEXT(q)) if(!hole(rayQueryGetIntersectionInstanceCustomIndexEXT(q,false),rayQueryGetIntersectionGeometryIndexEXT(q,false),rayQueryGetIntersectionPrimitiveIndexEXT(q,false),rayQueryGetIntersectionBarycentricsEXT(q,false),rayQueryGetIntersectionFrontFaceEXT(q,false))) rayQueryConfirmIntersectionEXT(q)
// How far something is that stands in the way, -1: nothing
float blocked(vec3 P, vec3 d, float from, float to, uint mask){
  rayQueryEXT q; rayQueryInitializeEXT(q,WORLD_,gl_RayFlagsTerminateOnFirstHitEXT,mask,P,from,d,to); WALK(q);
  return rayQueryGetIntersectionTypeEXT(q,true)==gl_RayQueryCommittedIntersectionNoneEXT?-1.:rayQueryGetIntersectionTEXT(q,true);
}
// The same, faster and rougher: leaves count as whole
bool shut(vec3 P, vec3 d, float to){ rayQueryEXT q; rayQueryInitializeEXT(q,WORLD_,gl_RayFlagsTerminateOnFirstHitEXT|gl_RayFlagsOpaqueEXT,CITY,P,0.,d,to); rayQueryProceedEXT(q); return rayQueryGetIntersectionTypeEXT(q,true)!=gl_RayQueryCommittedIntersectionNoneEXT; }
// The sun on a thing that a ray has met. The light baked by the game is only right for the hour of the game
bool shine_=false; // in a mirror of the cabin: the lamps and sirens of the cars behind are lit
bool rough_=false; // in a reflection on a weak card: no second ray to the sun, as if most of it got there
float sunny(vec3 P, vec3 n){ float nl=dot(n,SUNDIR); if(rough_) return max(nl,0.)*.6; if(CLOSED&&f.flash.w<=.04) return max(nl,0.)*.5; /* behind thick clouds nothing throws a shadow */ return nl<=0.||shut(P+n*.06+SUNDIR*.04,SUNDIR,600.)?0.:nl; }
struct Hit { float t; vec3 P, n, albedo, light, glow; bool sign_; }; // t: -1 when there is only the sky
// cone: how much wider the ray gets with each metre
Hit trace(vec3 P, vec3 d, float from, float to, float cone, uint mask){
  Hit h; h.t=-1.; h.n=-d; h.albedo=vec3(0.); h.light=vec3(0.); h.glow=vec3(0.); h.sign_=false; rayQueryEXT q; rayQueryInitializeEXT(q,WORLD_,gl_RayFlagsNoneEXT,mask,P,from,d,to); WALK(q);
  if(rayQueryGetIntersectionTypeEXT(q,true)==gl_RayQueryCommittedIntersectionNoneEXT) return h;
  h.t=rayQueryGetIntersectionTEXT(q,true); h.P=P+d*h.t; Piece p=Pieces(f.pieces).p[rayQueryGetIntersectionInstanceCustomIndexEXT(q,true)]; Draw r=p.draws.d[rayQueryGetIntersectionGeometryIndexEXT(q,true)];
  uvec3 c=corners(p,r,rayQueryGetIntersectionPrimitiveIndexEXT(q,true)); vec2 b=rayQueryGetIntersectionBarycentricsEXT(q,true); vec3 w=vec3(1.-b.x-b.y,b); bool front=rayQueryGetIntersectionFrontFaceEXT(q,true);
  if(p.car!=0){
    CarMaterial m=CarMaterials(f.carMaterials).m[r.material+p.car-1u]; Words v=p.verts; vec3 n=vec3(0.); vec2 T=vec2(0.); float ao=0.; vec4 H=vec4(0.);
    for(int k=0;k<3;k++){ uint i=c[k]*9; n+=w[k]*vec3(uintBitsToFloat(v.w[i+3]),uintBitsToFloat(v.w[i+4]),uintBitsToFloat(v.w[i+5])); T+=w[k]*unpackHalf2x16(v.w[i+6]); uint q=v.w[i+8]; ao+=w[k]*float(q&255u)/255.; H+=w[k]*vec4(unpackHalf2x16(v.w[i+7]),float(q>>16&255u)/255.,float(q>>24)/255.); }
    h.n=normalize(mat3(rayQueryGetIntersectionObjectToWorldEXT(q,true))*n); if(dot(h.n,d)>0.) h.n=-h.n; lod_=log2(max(h.t*cone,1e-4)*.3); vec4 t=m.tex!=NONE?TAP(m.tex,REPEAT,T):vec4(m.base,1.); Skin s=car(f,m,t,max(dot(h.n,-d),0.)); scratch(f,m,H,t.r,s);
    Cell e=Cells(f.cells).c[m.cell]; vec2 l=textureLod(TEX(e.top,EDGE),(h.P.xz-e.corner+44.)/600.,0.).rg; h.albedo=s.albedo; h.light=clamp(ao,0.,1.)*l.r*ambient(h.n)+(PLAIN?max(dot(h.n,SUNDIR),0.)*min(l.g*2.,1.):sunny(h.P,h.n))*SUN*shade(f,h.P); vec3 no; h.light+=lamps(f,h.P,h.n,-d,1.,no); if(shine_&&m.lamp!=0){ uint G=v.w[c.x*9+8]>>8&255u; h.glow=LAMPS[min(tint(G),5u)]*min(t.a*lamp(f,m,G),8.); } return h;
  }
  Material m=Materials(f.materials).m[r.material]; bool leaf=(m.flags&LEAF)!=0; Vertex A=point(p.verts,c.x,leaf), B=point(p.verts,c.y,leaf), C=point(p.verts,c.z,leaf);
  if((m.flags&LEAF)!=0){ lod_=-7.; crown(m,A); crown(m,B); crown(m,C); } else { vec2 u=B.uv.xy-A.uv.xy, v=C.uv.xy-A.uv.xy; lod_=.5*log2(max(abs(u.x*v.y-u.y*v.x),1e-9)/max(length(cross(B.pos-A.pos,C.pos-A.pos)),1e-9)); }
  lod_+=log2(max(h.t*cone,1e-4)/max(.2,abs(dot(d,normalize(A.nrm+vec3(0.,1e-4,0.))))));
  Surface s=city(f,m,Cells(f.cells).c[p.cell],h.P,A.uv*w.x+B.uv*w.y+C.uv*w.z,A.uv3*w.x+B.uv3*w.y+C.uv3*w.z,A.light*w.x+B.light*w.y+C.light*w.z,A.h*w.x+B.h*w.y+C.h*w.z,A.nrm*w.x+B.nrm*w.y+C.nrm*w.z,front);
  h.n=dot(s.n,d)>0.?-s.n:s.n; if((f.mode&SNOW)!=0&&m.light!=4&&(m.flags&WATER)==0) s.albedo=mix(s.albedo,vec3(.80,.84,.90),(leaf?.35:ASPHALT?.45:.9)*smoothstep(.35,.75,s.n.y)*smoothstep(.15,.45,s.amb)); h.albedo=s.albedo; h.light=m.light==4?vec3(1.):s.amb*ambient(s.n)+(PLAIN?baked(m,s):leaf?clamp(dot(s.n,SUNDIR)*.5+.4,0.,1.)*s.extra*step(.01,sunny(h.P,SUNDIR)):sunny(h.P,h.n))*SUN*shade(f,h.P);
  if(!PLAIN){
    if((m.flags&WATER)!=0){ h.albedo=vec3(.05,.09,.10); h.n=vec3(0.,1.,0.); }
    if(f.night>0.){ vec3 no; if(m.light==4){ h.light*=.45; h.sign_=true; } else h.light+=lamps(f,h.P,h.n,-d,1.,no); if(abs(h.n.y)<.5){ if((m.flags&ATLAS)!=0&&s.gloss>.42) h.glow=room(f,h.P,h.n,.42,d,h.t+60.)*smoothstep(.42,.8,s.gloss)*(.35+2.2*luma(s.albedo)); else if((m.flags&WINDOW)!=0) h.glow=room(f,h.P,h.n,.7,d,h.t+60.)*s.extra; } }
  } return h;
}
// What is seen in a mirror. P: on the surface, g: its real direction, cone: how much the mirror spreads the picture, for example because it is bent
vec3 mirror(vec3 P, vec3 g, vec3 d, float far, float cone, uint mask){
  if(dot(d,g)<0.02) d=normalize(d+g*(.02-dot(d,g))); rough_=THRIFT; Hit h=trace(P+g*(.004+far*.0008),d,.02,THRIFT?300.:1200.,cone,mask); rough_=false; return h.t<0.?heaven(f,vec3(d.x,max(d.y,0.),d.z),max(cone,.005)):haze(f,h.albedo*h.light+h.glow,h.t,d);
}
