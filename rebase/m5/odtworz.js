// Uruchamia odtworz.py. Argumenty: folder z log62.json i log276.json, opcjonalnie auto:rodzaj:numer.
const fs=require("fs"),path=require("path");
const {D,dot,auto,start,krok}=require("./wspolne.js");
const verbose=process.argv[3];
const hd=(Z)=>Math.atan2(Z[0],Z[2]),wr=(a)=>Math.atan2(Math.sin(a),Math.cos(a));
const slipOf=(V,X,Z)=>Math.atan2(V[0]*X[0]+V[1]*X[1]+V[2]*X[2],Math.abs(V[0]*Z[0]+V[1]*Z[1]+V[2]*Z[2]));
const med=(a)=>{a=[...a].sort((x,y)=>x-y);return a.length?a[a.length>>1]:NaN},N=37;
for(const file of fs.readdirSync(process.argv[2]).filter(f=>/^log.*json$/.test(f)).sort()){const id=parseInt(file.slice(3)),name=file.slice(3,-5),R=JSON.parse(fs.readFileSync(path.join(process.argv[2],file)));
const car=auto(id);
const out={};
for(let a=0;a+N<R.length;a+=8){const s=R.slice(a,a+N+1),v0=Math.hypot(...s[0].V);if(v0<8)continue;
if(s.some((r,i)=>r.n<4||Math.abs(r.Z[1])>.1||r.Y[1]<.98||(i&&(Math.hypot(...r.V.map((q,k)=>q-s[i-1].V[k]))>1.6||r.t-s[i-1].t>.09))))continue;
const c=start(car,s[0]);
let slipG=0,slipO=0;
const T=[];
for(let i=0;i<N;i++){const r=s[i];
krok(c,r,s[i+1]);
const g=slipOf(s[i+1].V,s[i+1].X,s[i+1].Z),o=slipOf(c.vel,c.X,c.Z);if(Math.abs(g)>Math.abs(slipG))slipG=g;if(Math.abs(o)>Math.abs(slipO))slipO=o;T.push([g*D,o*D,Math.hypot(...s[i+1].V)*3.6,Math.hypot(...c.vel)*3.6,-s[i+1].steer*D,c.steer*D,s[i+1].bal,c.bal,r.gas,r.brake,+r.hand,(s[i+1].wv[1]+s[i+1].wv[3])/2,c.axle].map(x=>+x.toFixed(2)));}
const yG=wr(hd(s[N].Z)-hd(s[0].Z)),yO=wr(hd(c.Z)-hd(s[0].Z));
const kind=s.some(r=>r.typ.some(x=>![1,3,5,21].includes(x)))?"inne podl":s.some(r=>r.hand)?"reczny":Math.abs(slipG)>.35?"drift":Math.max(...s.map(r=>Math.abs(r.dc)))>.3?"skret":"prosto";
(out[kind]??=[]).push({a,yG:yG*D,yO:yO*D,sG:slipG*D,sO:slipO*D,vG:Math.hypot(...s[N].V)*3.6,vO:Math.hypot(...c.vel)*3.6,T});}
for(const k in out){const q=out[k];console.log(name.padEnd(4),k.padEnd(9),"n",q.length,"| obrot 1,5 s |gra|",med(q.map(e=>Math.abs(e.yG))).toFixed(0),"nasz",med(q.map(e=>Math.abs(e.yO))).toFixed(0),"blad",med(q.map(e=>Math.abs(wr((e.yG-e.yO)/D)*D))).toFixed(1),"| poslizg maks gra",med(q.map(e=>Math.abs(e.sG))).toFixed(0),"nasz",med(q.map(e=>Math.abs(e.sO))).toFixed(0),"blad",med(q.map(e=>Math.abs(e.sG-e.sO))).toFixed(1),"| predkosc blad",med(q.map(e=>e.vO-e.vG)).toFixed(1));}
if(verbose){const k=verbose.split(":");if(k[0]===name){const q=out[k[1]][+k[2]];console.log("start",q.a,"slip g/o, v g/o, skret g/o, bal g/o, gaz ham reczny, kolo g/o");q.T.forEach((r,i)=>i%2||console.log(r.join(" ")))}}}
