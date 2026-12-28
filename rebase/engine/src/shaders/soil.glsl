// Dust low on the body and drops of rain on paint and glass, for the modern look. O: the place on the car
float hash_(vec2 p){ vec3 q=fract(vec3(p.xyx)*.1031); q+=dot(q,q.yzx+33.33); return fract((q.x+q.y)*q.z); }
float cloud_(vec2 p){ vec2 i=floor(p), k=fract(p); k=k*k*(3.-2.*k); return mix(mix(hash_(i),hash_(i+vec2(1.,0.)),k.x),mix(hash_(i+vec2(0.,1.)),hash_(i+vec2(1.,1.)),k.x),k.y); }
// Round drops in squares of this size. Gives the slope of the water and in z how much of it there is
vec3 drops(vec2 u, float size, float much){ vec2 c=floor(u/size), l=u/size-c; float a=hash_(c), b=hash_(c+17.3), r=.16+.24*hash_(c+5.1); if(a>much) return vec3(0.); vec2 d=l-mix(vec2(r+.02),vec2(.98-r),vec2(b,hash_(c+3.7))); float q=dot(d,d)/(r*r); return q>=1.?vec3(0.):vec3(d/r*2.2*(1.-q*.4),smoothstep(1.,.75,q)); }
// Snow that lies on a car: most on the roof and the boot, thin and broken on the warm bonnet, none on its sides. N: the interpolated direction in the world
void dusted(Frame f, CarMaterial m, vec3 O, vec3 R, inout vec3 n, inout Skin s){
  float lies=m.soil.z, deep=max(lies-.5,0.); if(lies<.02||m.inside!=0||m.prog>1||m.prog==1&&lies<.75||n.y<.5-.35*deep) return; /* the glass is warm: snow stays on it only when the car has stood long */ float a=cloud_(O.xz*vec2(4.3,1.3)+7.), b=cloud_(O.xz*vec2(11.,3.7)+O.zx*1.3), c=cloud_(O.xz*vec2(29.,13.)+O.zx*5.), fine=smoothstep(50.,12.,length(R)); // drawn out along the car by the wind
  float place=O.z>.45?-.38+.4*min(deep*1.5,1.):O.z<-1.15?.02:.20, v=(n.y-.90)*5.+place+(lies-.5)*(lies<.5?2.6:1.8)-(m.prog==1?1.55-.9*lies:0.)+((a-.5)*.9+(b-.5)*.42)*(1.-.6*min(deep,1.))+(c-.5)*.30*fine, cover=smoothstep(-.10,.34,v)*.94; if(cover<=.01) return;
  s.albedo=mix(s.albedo,(PLAIN?vec3(.86,.865,.87):vec3(.80,.84,.90)),cover); s.gloss*=1.-.95*cover; s.back*=1.-.97*cover; s.alpha=mix(s.alpha,1.,cover); n=normalize(n+vec3(b-.5,0.,a-.5)*.25*cover);
}
void soil(Frame f, CarMaterial m, vec3 O, vec3 R, inout vec3 n, inout Skin s){
  vec3 ox=dFdx(O), oy=dFdy(O), g=abs(normalize(cross(ox,oy)+1e-9)); float far=length(R), up=O.y-m.soil.y; float wet=m.soil.w; bool rain=wet>.02;
  if(m.soil.x>0.&&far<140.){ float k=m.soil.x*(rain?.45:1.), c=cloud_(O.zy*vec2(3.,5.)+O.x)*.6+cloud_(O.zy*vec2(17.,11.)+O.x*9.)*.4; float low=smoothstep(.95,.18,up+.30*(c-.5)), d=k*(low*.85+.10+.10*g.y)*(.55+.75*c); if(m.prog==1) d*=.35; d=clamp(d,0.,.8); s.albedo=mix(s.albedo,vec3(.20,.165,.125),d*.75); s.gloss*=1.-.8*d; s.back*=1.-.85*d; }
  if(!rain) return; float px=max(length(ox),length(oy)), fine=smoothstep(.0075,.003,px); if(fine<=0.) return; bool top=g.y>.55; vec2 u=top?O.xz:g.x>g.z?O.zy:O.xy, ux=top?ox.xz:g.x>g.z?ox.zy:ox.xy, uy=top?oy.xz:g.x>g.z?oy.zy:oy.xy; vec3 w;
  if(top) { w=drops(u,.030,.80*wet); if(w.z<=0.) w=drops(u+7.7,.014,.65*wet); }
  else { float lane=floor(u.x/.034), a=hash_(vec2(lane,3.)), go=f.time*(.03+.09*a)*step(.45,a); vec2 v=vec2(u.x+.004*sin(u.y*40.+a*20.),(u.y+go)*.42); w=drops(v,.034,.48*wet); if(w.z<=0.) w=drops(u+3.3,.013,.60*wet); }
  if(w.z<=0.) return; w*=fine; vec3 vx=dFdx(R), vy=dFdy(R), r1=cross(vy,n), r2=cross(n,vx); float det=dot(vx,r1); vec2 slope=-w.xy*.55; vec3 grad=sign(det)*(dot(slope,ux)*r1+dot(slope,uy)*r2); n=normalize(abs(det)*n-grad); s.albedo*=1.-.12*w.z; s.gloss=mix(s.gloss,1.,.6*w.z);
}
