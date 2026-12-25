// Hamowanie w skręcie i wychodzenie z poślizgu, wszystkie z logów: `python odtworz.py poslizg [auto:krok]`; z krokiem wypisuje przebieg gra / nasze.
const fs=require("fs"),path=require("path");const {D,dot,poslizg:sl,auto,start,krok}=require("./wspolne.js");
const med=(a)=>{a=[...a].sort((x,y)=>x-y);return a.length?a[a.length>>1]:NaN},f=(x,n=0)=>x.toFixed(n);
const kick=(s)=>s.findIndex((q,i)=>i&&(q.n<4||Math.hypot(...q.V.map((x,k)=>x-s[i-1].V[k]))>1.6||q.t-s[i-1].t>.09));
for(const file of fs.readdirSync(process.argv[2]).filter(x=>/^log.*json$/.test(x)).sort()){const id=parseInt(file.slice(3)),name=file.slice(3,-5),R=JSON.parse(fs.readFileSync(path.join(process.argv[2],file)));
const car=auto(id);
const S=R.map(r=>sl(r.V,r.X,r.Z)),v=R.map(r=>Math.hypot(...r.V)*3.6),jobs=[];
for(let i=1;i<R.length-20;i++){ // hamowanie nożne w skręcie: od chwili, gdy są naraz hamulec i skręt
  const on=(k)=>R[k].brake>.5&&!R[k].hand&&Math.abs(R[k].dc)>.3&&R[k].gear>0;if(on(i)&&!on(i-1)&&v[i]>45&&Math.abs(S[i])<15&&dot(R[i].V,R[i].Z)>0){let j=i;while(j<R.length-1&&R[j].brake>.5&&v[j]>25)j++;if(j-i>5)jobs.push(["hamulec",i,Math.min(j+8,i+35)]);i=j}}
for(let i=5;i<R.length-30;i++)if(Math.abs(S[i])>20&&Math.abs(S[i])<70&&v[i]>30&&Math.abs(S[i])>=Math.max(...S.slice(i-5,i+30).map(Math.abs))){ // wyjście: od największego poślizgu do 6 st.
  let j=i;while(j<R.length-1&&j<i+50&&Math.abs(S[j])>6)j++;if(Math.abs(S[j])<=6&&v[j]>20){const h=R.slice(Math.max(0,i-25),i).some(r=>r.hand);jobs.push([h?"wyjscie po recznym":"wyjscie",i,j+4]);i=j}}
const sum={};
for(const [kind,a,b] of jobs){let s=R.slice(a,b+1);const k=kick(s);if(k>0)s=s.slice(0,k);if(s.length<8)continue;const r=s[0];
const c=start(car,r);const T=[],G=[S[a]],O=[S[a]];for(let i=0;i<s.length-1;i++){const q=s[i+1];krok(c,s[i],q);
G.push(sl(q.V,q.X,q.Z));O.push(sl(c.vel,c.X,c.Z));T.push([a+i+1,"pos",f(G.at(-1),1),f(O.at(-1),1),"obr",f(dot(q.W,q.Y)*D),f(dot(c.ang,c.Y)*D),"kola",f(-q.steer*D,1),f(c.steer*D,1),"kier",f(-q.dc,2),"v",f(Math.hypot(...q.V)*3.6),f(Math.hypot(...c.vel)*3.6),"bal",f(q.bal,3),f(c.bal,3),"side",f(q.side,2),f(c.side,2),"wal",f(q.shaft),f(c.shaft),"rpm",f(q.rpm),f(c.rpm),"bieg",q.gear,c.gear,"spr",f(q.clutch,1),f(c.clutch,1),"auto",+c.auto,"shift",c.shift,"g/h/r",f(s[i].gas,1)+"/"+f(s[i].brake,1)+"/"+(+s[i].hand),"heat",f(q.ht[1],2),f(c.wheels.find(w=>!w.front).heat,2),"typ",q.typ.join(",")].join(" "))}
const mid=G.length>>1,rate=(y)=>(Math.abs(y.at(-1))-Math.abs(y[0]))/(y.length*.04);(sum[kind]??=[]).push({e:Math.abs(O.at(-1)-G.at(-1)),d:Math.abs(O.at(-1))-Math.abs(G.at(-1)),rg:rate(G),ro:rate(O)});
if(process.argv[3]===name+":"+a)console.log(T.join("\n"));
if(!process.argv[3])console.log(name.padEnd(5),kind.padEnd(19),"krok",String(a).padEnd(5),f(v[a]).padStart(4),"km/h",f(s.length*.04,1),"s | poslizg start",f(G[0]).padStart(4),"| srodek gra",f(G[mid]).padStart(4),"nasz",f(O[mid]).padStart(4),"| koniec gra",f(G.at(-1)).padStart(4),"nasz",f(O.at(-1)).padStart(4),"| podloze",r.typ.join(","))}
for(const k in sum)console.log("==",name,k,"n",sum[k].length,"| zmiana poslizgu st./s gra",f(med(sum[k].map(x=>x.rg)),1),"nasza",f(med(sum[k].map(x=>x.ro)),1),"| blad na koncu",f(med(sum[k].map(x=>x.e)),1),"| nasz wiekszy o",f(med(sum[k].map(x=>x.d)),1))}
