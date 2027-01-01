// Dust low on the body and drops of rain on paint and glass, for the modern look. O: the place on the car
float hash_(vec2 p){ vec3 q=fract(vec3(p.xyx)*.1031); q+=dot(q,q.yzx+33.33); return fract((q.x+q.y)*q.z); }
float cloud_(vec2 p){ vec2 i=floor(p), k=fract(p); k=k*k*(3.-2.*k); return mix(mix(hash_(i),hash_(i+vec2(1.,0.)),k.x),mix(hash_(i+vec2(0.,1.)),hash_(i+vec2(1.,1.)),k.x),k.y); }
// Standing drops, at most one to a square of this size, but the squares do not show: each lies anywhere in its own, reaches into the next, has its own size (many small, few large) and its own life, after which another one falls elsewhere. Gives the slope of the water and in z how high it stands [m]
vec3 drops(vec2 u, float size, float much, float t){
  vec2 p=u/size, c=floor(p-.5); vec3 best=vec3(0.);
  for(int i=0;i<4;i++){ vec2 k=c+vec2(i&1,i>>1); float h=hash_(k+.7), life=t/(5.+13.*hash_(k+41.))+h*9., n=floor(life), age=life-n; vec2 s=k+n*vec2(7.3,3.1); if(hash_(s+2.9)>much) continue;
    float e=hash_(s+5.1), r=(.10+.42*e*e*e)*smoothstep(0.,.05,age)*(1.-smoothstep(.85,1.,age)); if(r<.02) continue; vec2 d=p-k-.5-(vec2(hash_(s+11.3),hash_(s+17.9))-.5)*.9; float turn=hash_(s+23.)*6.28, lean=.25*hash_(s+29.); vec2 a=vec2(cos(turn),sin(turn)); d+=a*dot(d,a)*lean; /* none is quite round */
    float q=dot(d,d)/(r*r), z=r*size*.55*(1.-q); if(z>best.z) best=vec3(d/r*1.1,z); }
  return best; }
// Drops that have grown heavy run down (u.y is up): each in a lane of its own, along a crooked way, now slow, now fast. Behind it stays a film that thins out and breaks up; `swept`: it has taken the standing drops with it
vec3 runs(vec2 u, float much, float t, out float swept){
  swept=0.; const float WIDE=.042, LONG=1.15; float l=floor(u.x/WIDE), a=hash_(vec2(l,3.)), y=u.y/LONG+a*5., cell=floor(y); vec2 s=vec2(l,cell); float life=t/(3.+8.*hash_(s+13.))+hash_(s+1.7)*7., n=floor(life), age=life-n; s+=n*vec2(5.3,9.7); if(hash_(s+6.1)>much) return vec3(0.);
  float r=.0035+.0045*hash_(s+8.3), way=age+.038*sin(age*25.+a*6.)+.3*age*(age-1.), d=(y-cell-(1.-hash_(s+19.)*.5)+way*1.02)*LONG, x=(u.x/WIDE-l-.5-(cloud_(vec2(u.y*13.,l*3.7+n))-.5)*.55-(cloud_(vec2(u.y*47.,l+n*2.3))-.5)*.14)*WIDE, gone=1.-smoothstep(.88,1.,age); r*=smoothstep(0.,.06,age)*gone; if(r<.0008) return vec3(0.);
  vec2 h=vec2(x,d>0.?d*.42:d); float q=dot(h,h)/(r*r); if(q<1.){ swept=1.; return vec3(h/r*1.2,r*.6*(1.-q)); }
  if(d<0.) return vec3(0.); float old=exp(-d*4.5); swept=step(abs(x),r*1.15)*step(.18,old); float thick=old*smoothstep(.25,.6,cloud_(vec2(l*9.+n,u.y*95.))+old*.55), w=r*(.35+.4*thick); q=x*x/(w*w); return q>=1.?vec3(0.):vec3(x/w*.75*thick,0.,r*.3*thick*(1.-q)); }
// Snow that lies on a car: most on the roof and the boot, thin and broken on the warm bonnet, none on its sides. N: the interpolated direction in the world
void dusted(Frame f, CarMaterial m, vec3 O, vec3 R, inout vec3 n, inout Skin s){
  float lies=m.soil.z, deep=max(lies-.5,0.); if(lies<.02||m.inside!=0||m.prog>1||m.prog==1&&lies<.75||n.y<.5-.35*deep) return; /* the glass is warm: snow stays on it only when the car has stood long */ float a=cloud_(O.xz*vec2(4.3,1.3)+7.), b=cloud_(O.xz*vec2(11.,3.7)+O.zx*1.3), c=cloud_(O.xz*vec2(29.,13.)+O.zx*5.), fine=smoothstep(50.,12.,length(R)); // drawn out along the car by the wind
  float place=O.z>.45?-.38+.4*min(deep*1.5,1.):O.z<-1.15?.02:.20, v=(n.y-.90)*5.+place+(lies-.5)*(lies<.5?2.6:1.8)-(m.prog==1?1.55-.9*lies:0.)+((a-.5)*.9+(b-.5)*.42)*(1.-.6*min(deep,1.))+(c-.5)*.30*fine, cover=smoothstep(-.10,.34,v)*.94; if(cover<=.01) return;
  s.albedo=mix(s.albedo,(PLAIN?vec3(.86,.865,.87):vec3(.80,.84,.90)),cover); s.gloss*=1.-.95*cover; s.back*=1.-.97*cover; s.alpha=mix(s.alpha,1.,cover); n=normalize(n+vec3(b-.5,0.,a-.5)*.25*cover);
}
void soil(Frame f, CarMaterial m, vec3 O, vec3 R, inout vec3 n, inout Skin s){
  vec3 ox=dFdx(O), oy=dFdy(O), g=abs(normalize(cross(ox,oy)+1e-9)); float far=length(R), up=O.y-m.soil.y; float wet=m.soil.w; bool rain=wet>.02;
  if(m.soil.x>0.&&far<140.){ float k=m.soil.x*(rain?.45:1.), c=cloud_(O.zy*vec2(3.,5.)+O.x)*.6+cloud_(O.zy*vec2(17.,11.)+O.x*9.)*.4; float low=smoothstep(.95,.18,up+.30*(c-.5)), d=k*(low*.85+.10+.10*g.y)*(.55+.75*c); if(m.prog==1) d*=.35; d=clamp(d,0.,.8); s.albedo=mix(s.albedo,vec3(.20,.165,.125),d*.75); s.gloss*=1.-.8*d; s.back*=1.-.85*d; }
  if(!rain) return; float px=max(length(ox),length(oy)); if(px>.008) return; bool top=g.y>.94, side=g.y<.55; /* between them: windscreens and lids, where water runs too */ bool across=g.x>g.z; float up_=side?1.:1.9; vec3 pu=top?vec3(0.):across?vec3(0.,0.,1.):vec3(1.,0.,0.); vec2 u=top?O.xz:vec2(dot(O,pu),O.y*up_), ux=top?ox.xz:vec2(dot(ox,pu),ox.y*up_), uy=top?oy.xz:vec2(dot(oy,pu),oy.y*up_);
  u+=m.c2.xy*3.7+(top?0.:across?sign(O.x)*5.3:sign(O.z)*8.1); /* other cars and the other side have other drops */ vec2 bent=u+(vec2(cloud_(u*61.),cloud_(u.yx*61.+9.))-.5)*.006; float thick=.35+1.1*cloud_(u*3.1+4.); vec3 w=vec3(0.), v; float swept=0., show=0.;
  if(!top){ w=runs(u,wet*(side?.55:.75),f.time,swept); show=smoothstep(.0075,.004,px); }
  if(w.z<=0.&&swept<.5) for(int i=0;i<3;i++){ float size=i==0?.030:i==1?.0155:.0075, seen=smoothstep(.30,.12,px/size); if(seen<=0.) break; v=drops(mat2(.8,.6,-.6,.8)*bent*(i==1?1.:-1.)+float(i)*3.3,size,wet*thick*(i==0?(top?.60:.38):.75),f.time); v.xy=v.xy*mat2(.8,.6,-.6,.8)*(i==1?1.:-1.); if(v.z>w.z){ w=v; show=seen; } }
  if(w.z<=0.) return; w=vec3(w.xy,smoothstep(0.,.0008,w.z))*show; vec3 vx=dFdx(R), vy=dFdy(R), r1=cross(vy,n), r2=cross(n,vx); float det=dot(vx,r1); vec2 slope=-w.xy; vec3 grad=sign(det)*(dot(slope,ux)*r1+dot(slope,uy)*r2); n=normalize(abs(det)*n-grad); s.albedo*=1.-.14*w.z; s.gloss=mix(s.gloss,1.,.6*w.z);
}
