// Dowolny odcinek z logu odtworzony ciągiem w vehicle.js: `python odtworz.py przebieg 62-2:1804:1918 [co ile kroków]`. Wypisuje gra / nasze.
const fs=require("fs"),path=require("path");const {D,dot,poslizg:sl,auto,start,krok}=require("./wspolne.js");const f=(x,n=0)=>x.toFixed(n).padStart(5+n);
const [name,a,b]=process.argv[3].split(":"),id=parseInt(name),every=+(process.argv[4]||5),R=JSON.parse(fs.readFileSync(path.join(process.argv[2],`log${name}.json`))).slice(+a,+b+1);
const c=start(auto(id),R[0]);console.log("krok  | v wprzod     | poslizg      | obrot st/s   | kola st      | kierunek st  | wal       | obr/min     | bieg spr  | bal          | gaz ham reczny kier (typ)");
let hg=0,ho=0;const wrap=(x)=>(x+540)%360-180,head=(Z)=>Math.atan2(Z[0],Z[2])*D;let pg=head(R[0].Z),po=head(c.Z),err=[];
for(let i=0;i<R.length-1;i++){const s=R[i],q=R[i+1];krok(c,s,q);
hg+=wrap(head(q.Z)-pg);pg=head(q.Z);ho+=wrap(head(c.Z)-po);po=head(c.Z);
if(i%every===0||i===R.length-2)console.log(String(+a+i+1).padEnd(5),"|",f(dot(q.V,q.Z)*3.6),f(c.speed*3.6),"|",f(sl(q.V,q.X,q.Z)),f(sl(c.vel,c.X,c.Z)),"|",f(dot(q.W,q.Y)*D),f(dot(c.ang,c.Y)*D),"|",f(-q.steer*D),f(c.steer*D),"|",f(hg),f(ho),"|",f(q.shaft).trim(),f(c.shaft).trim(),"|",f(q.rpm).trim(),f(c.rpm).trim(),"|",q.gear,c.gear,f(q.clutch,1).trim(),f(c.clutch,1).trim(),"|",f(q.bal,2),f(c.bal,2),"|",f(s.gas,1).trim(),f(s.brake,1).trim(),+s.hand,f(-q.dc,1).trim(),q.typ.join(","))}
