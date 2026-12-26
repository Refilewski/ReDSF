// What a point of the city or the car is made of. The formulas are written from how the game's GPU programs behave; the light constants come from
// the game's mood (f.air), which ones is known from driversf-forza (MIT), research/paint-re.md. Used by drawing and by rays: with RAYS_ the textures get an explicit level.
#ifdef RAYS_
float lod_=0.; // for a texture one pixel wide
#define TAP(t,s,uv) textureLod(TEX(t,s),uv,max(0.,lod_+log2(float(textureSize(tex2[nonuniformEXT(t)],0).x))))
#else
#define TAP(t,s,uv) texture(TEX(t,s),uv,f.bias)
vec2 gx_, gy_; // how the place in a facade tile changes from pixel to pixel
#endif
struct Vertex { vec3 pos, nrm; vec4 uv; vec2 uv3; vec4 light; float h; };
Vertex point(Words v, uint i){
  Vertex o; i*=8; o.pos=vec3(uintBitsToFloat(v.w[i]),uintBitsToFloat(v.w[i+1]),uintBitsToFloat(v.w[i+2]));
  o.uv=vec4(unpackHalf2x16(v.w[i+3]),unpackHalf2x16(v.w[i+4])); o.uv3=unpackHalf2x16(v.w[i+5]); vec4 n=unpackSnorm4x8(v.w[i+6]); o.nrm=n.xyz; o.h=n.w; o.light=unpackUnorm4x8(v.w[i+7]); return o;
}
struct Surface { vec3 albedo, n; float gloss, amb, sun, extra, alpha; bool cut; }; // sun: with the angle already in it when light is 0 or 1; extra: height in a tree's crown
// P in the world, n: the interpolated one, front: seen from the front
Surface city(Frame f, Material m, Cell c, vec3 P, vec4 T, vec2 T3, vec4 L, float H, vec3 N, bool front){
  Surface s; vec4 t=vec4(.17,.16,.13,1.); s.cut=false; bool atlas=(m.flags&ATLAS)!=0;
  if(atlas){                         // tile of 128 px with an 8 px border, repeated inside
    vec2 at=fract(T.xy)*112./4096.+floor(L.zw*255.+.5)/32.+1./512.;
#ifdef RAYS_
    float more=log2(float(textureSize(tex2[nonuniformEXT(m.diffuse)],0).x)/4096.); t=textureLod(TEX(m.diffuse,REPEAT),at,clamp(lod_+log2(112.)+more,0.,3.+more)); // larger textures have more versions
#else
    float k=exp2(f.bias); t=textureGrad(TEX(m.diffuse,REPEAT),at,gx_*(k*112./4096.),gy_*(k*112./4096.));
#endif
  } else if(m.diffuse!=NONE) t=TAP(m.diffuse,REPEAT,T.xy);
  if(m.alphaRef>=0. && t.a<m.alphaRef) s.cut=true;
  if(m.diffuse2!=NONE) t=mix(t,TAP(m.diffuse2,REPEAT,T3),L.z);
  float gloss=t.a;
  if(m.marks!=NONE) t.rgb*=TAP(m.marks,REPEAT,T.zw).rgb*4.;
  if(m.lines!=NONE){ vec3 l=TAP(m.lines,REPEAT,T3).rgb; t.rgb=mix(t.rgb,l.r*m.tint,l.b); gloss=mix(gloss,l.g,l.b); }
  s.n=normalize(N+vec3(0.,1e-4,0.)); if((m.flags&TWO)!=0 && !front) s.n=-s.n;
  vec2 M=(P.xz-c.corner+44.)/600.;    // light map of the cell seen from above: 528 texels for 600 m, 44 m more on each side than the cell
  bool leaf=(m.flags&LEAF)!=0; s.amb=1.; s.sun=1.; s.extra=H;
  if(m.light==0){ s.amb=L.x; s.sun=L.y; }                                                                           // baked into the vertices
  else if(m.light==1){ vec4 q=textureLod(TEX(c.walls,EDGE),T.zw,0.); s.amb=q.g; s.sun=q.a; }                        // baked onto the walls
  else if(m.light==2||m.light==3){ vec2 q=textureLod(TEX(c.top,EDGE),m.light==2||leaf?M:T3,0.).rg; s.amb=q.r; s.sun=min(q.g*2.,1.); } // projected from above; one sample for the whole thing
  if(leaf) s.sun=min(textureLod(TEX(c.top,EDGE),M,0.).g*2.,1.);
  if(m.detail!=NONE){
    float g=TAP(m.detail,REPEAT,(m.light==2?P.xz:T.xy)*m.detailUv.xy).g; if(atlas) g=mix(g,.5,clamp(t.a*2.-.5,0.,1.)); t.rgb*=2.*g;
  }
  s.albedo=t.rgb; s.gloss=gloss; s.alpha=t.a; return s;
}
// How much of the sun falls on it, from the light baked by the game
float baked(Material m, Surface s){
  if((m.flags&LEAF)!=0) return s.sun*clamp(dot(s.n,SUNDIR)*.5+.4,0.,1.)*s.extra;
  return m.light==0||m.light==1?s.sun:m.light==4?1.:s.sun*max(dot(s.n,SUNDIR),0.);
}
// The whole light of the original game
vec3 original(Material m, Surface s, vec3 E){
  if(m.light==4) return s.albedo;
  float sun=baked(m,s); vec3 c=(s.amb*ambient(s.n)+sun*SUN)*s.albedo;
  if(m.spec.x>0.){ float r=max(dot(reflect(-SPECDIR,s.n),E),1e-4); c+=s.gloss*sun*SPEC*(pow(r,m.spec.x)+m.spec.y*pow(r,m.spec.z)); }
  return c;
}
vec3 haze(Frame f, vec3 c, float far){ return mix(c,f.air.haze,min(f.fog*f.air.hazeMost*smoothstep(60.,1900.,far*f.air.hazeNear),1.)); }

struct Skin { vec3 albedo; float gloss, back, alpha; }; // gloss: strength of the highlight, back: of the reflection (paint: how much of it is paint)
Skin car(Frame f, CarMaterial m, vec4 t, float ne){
  Skin s; s.gloss=t.g; s.back=t.b; s.alpha=1.;
  if(m.prog==0){ float k=f.paint.y+(1.-f.paint.y)*pow(max(1e-4,1.-ne),f.paint.x); s.albedo=t.r*(1.+t.b*(mix(f.c2,f.c3,k)-1.)); }
  else if(m.prog==1){ s.albedo=vec3(t.r*t.b); s.back=t.g; s.alpha=t.b; }
  else { s.albedo=m.packed_!=0?t.rrr:t.rgb; s.gloss=m.spec.z<.5?1.:(m.spec.z<1.5?t.g:t.a); s.back=t.g; s.alpha=m.prog==3?t.a:1.; }
  return s;
}
// Paint rubbed off a dented panel. H: place on the game's sheet of scratches, damage of the panel. The sheet is the game's; how the damage brings it out and the colour of the metal are mine
void scratch(Frame f, CarMaterial m, vec3 H, inout Skin s){
  uint tex=floatBitsToUint(f.coat.w); if(m.prog!=0 || H.z<=.004 || tex==NONE) return; vec4 t=TAP(tex,REPEAT,H.xy); float bare=max(1.-t.a,clamp(1.-2.*t.b,0.,1.)*.7)*min(H.z*2.5,1.); // alpha 1: whole paint, blue 0: fine scratches
  s.albedo=mix(s.albedo,vec3(.2,.2,.205),bare); s.gloss*=1.-.75*bare; s.back*=1.-bare;
}
// ao, dir: the baked light of the city under the car already in them. env: what is seen in the reflection
vec3 carLight(Frame f, CarMaterial m, Skin s, vec3 n, vec3 E, float ao, float dir, vec3 light, vec3 env){
  float ne=clamp(dot(n,E),0.,1.), RL=max(dot(reflect(-E,n),SPECDIR),1e-4);
  if(m.prog==0){
    vec3 h=dir*CARSPEC*s.gloss*(pow(RL,1500.)+f.coat.x*pow(RL,f.coat.y)*s.back*s.albedo); float fr=max(.025,pow(1.-ne,f.paint.w)-.5);
    return min(light*s.albedo+h+clamp(s.gloss*fr*f.paint.z*(.638*dir+.112*ao+.25)*3.*env,0.,1.),6.);
  }
  if(m.prog==1) return light*s.albedo+env*s.back*max(.02,.25*((1.-ne)*(1.-ne)+.1))+CARSPEC*s.back*pow(RL,1500.);
  float fr=m.reflect_.y+(1.-m.reflect_.y)*pow(1.-ne,m.reflect_.z);
  return min(light*s.albedo+dir*CARSPEC*m.spec.x*s.gloss*pow(RL,m.spec.y)+env*fr*m.reflect_.x*s.back*mix(.35,1.,ao),6.);
}
