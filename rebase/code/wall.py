"""From driver root: python -B ../ReDSF-gpt17/wall.py [recording stem]
Offline sensitivity test. Requires NumPy and the existing wall.calls.
R and F label negative and positive local z, respectively.
"""
import sys
sys.path.insert(0,'rebase/code')
from record import Calls,OUT,np
from collections import Counter
stem=sys.argv[1] if len(sys.argv)>1 else 'wall'
t=Calls(OUT/(stem+'.calls'))
rows=[];b=0
for f,h,k in t.all:
    if not h['run']:continue
    v=[x.view('f') for x in k.values()]
    if f['name']=='car.step': b+=1;car=v[-1]
    if f['name']=='contact.change':
        c,d,_,_,e=v; ok=h['answer']==4
        rows.append([b,h['run'],car,c,d,e,ok,None])
    if f['name']=='contact.solve':
        if not rows or rows[-1][-1] is not None or not rows[-1][6]:
            raise ValueError('Record a quiet wall drive with change, solve and step together')
        rows[-1][-1]=v
if not rows or any(a[6]!=(a[-1] is not None) for a in rows):
    raise ValueError('Check callback pairing and run markers')
B,R,A,C,D,E,O=map(np.stack,zip(*(x[:7] for x in rows)))
def mat(x):return x[:,:12].reshape(-1,3,4)[:,:,:3]
def mul(m,v):return np.einsum('nij,nj->ni',m,v)
def world(x,i):return mul(mat(x),x[:,i:i+3])
def own(x,i=32):return mul(mat(A),world(x,i))
S,F,J,H,K,M,U=map(np.stack,zip(*(x[-1] for x in rows if x[6])))
x=E[O].astype(float); T=mat(A[O]).astype(float)@mat(x)
r=mul(T,x[:,32:35]); n=T[:,:,2]; v=mul(T,x[:,24:27]); w=mul(T,x[:,28:31])
k=T@mat(K)@T.transpose(0,2,1)
im=np.median(np.linalg.eigvalsh(k)[:,0])
def skew(a):
    i,j,l=a
    return np.array([[0,-l,j],[l,0,-i],[-j,i,0]])
L=np.stack([skew(a) for a in r])
G=np.stack([L@np.diag(d)@L.transpose(0,2,1) for d in np.eye(3)],-1)
ii=np.linalg.lstsq(G.reshape(-1,3),(k-im*np.eye(3)).ravel(),rcond=None)[0]
u=mul(T,U[:,:3]); spin=np.cross(r,u)*ii
groups=[np.where(B[O]==b)[0] for b in np.unique(B[O])]
cars=[(k['this','before'].view('f'),k['this','after'].view('f')) for f,h,k in t.all if h['run'] and f['name']=='car.step']
slide=[g for g in groups if abs(n[g[0],2])<.02 and B[O][g[0]]<len(cars)]
def obs(g):
    i=g[0];b=B[O][i]; a=cars[b-1][1]; d=cars[b][0]; e=cars[b][1]; y=a[4:7]
    return np.degrees([a[21],w[i,1],w[g[-1],1]+spin[g[-1],1],d[21],e[21],d[21]-a[21],e[21]-d[21],w[i,1]-a[21],d[21]-w[g[-1],1]-spin[g[-1],1]])

def impulse(speed, normal, matrix, material):
    rub,bounce,hold=material
    if speed@normal>=0: return np.zeros(3)
    whole=np.linalg.solve(matrix,-speed)
    first=-(speed@normal)/(normal@matrix@normal)
    tangent=whole-normal*(whole@normal)
    side=np.linalg.norm(tangent)
    push=whole@normal-first
    back=(1+bounce)*first
    part=hold
    if side*hold>abs(rub*(push*hold+back)):
        d=side-rub*push
        if abs(d)<=1e-5: return np.zeros(3)
        part=back*rub/d
    return tangent*part+normal*(push*part+back)

material=np.column_stack((F,J,H))
check=np.array([impulse(a,np.array([0.,0.,1.]),b,c) for a,b,c in zip(S[:,:3].astype(float),mat(K).astype(float),material.astype(float))])
error=np.linalg.norm(check-U[:,:3],axis=1)/np.maximum(1,np.linalg.norm(U[:,:3],axis=1))
print('maximum relative impulse error',error.max())
if (stem=='wall' and len(x)!=433) or not np.all(error<=1e-4): raise ValueError('Check wall.calls runs, frame and impulse law')
def simulate(g,mode):
    i=g[0]
    vel,ang=v[i].copy(),w[i].copy()
    old=ang[1]
    turns=[]
    shift=np.zeros(3)
    for j in g[::-1] if mode=='reverse' else g[1:2] if mode.startswith('single') else g:
        p=r[j].copy()
        normal=n[j]
        depth=x[j,192]
        if mode in ('ours','shift'):
            shift+=normal*min(depth,.3)
            p-=shift
        if mode in ('ours','level'):
            up=mat(A[O][j:j+1])[0,:,1]
            p-=up*(p@up)
        if mode=='third': p[2]*=1/3
        if mode=='raw': p=T[j]@mat(x[j:j+1])[0].T@world(C[O][j:j+1],32)[0]
        if mode=='same': vel,ang=v[i].copy(),w[i].copy()
        if mode=='reset': vel,ang=v[j].copy(),w[j].copy()
        speed=vel+np.cross(ang,p)
        if mode not in ('ours','no bias','single plain'): speed-=normal*min(25*depth,1.5)
        matrix=im*np.eye(3)-skew(p)@np.diag(ii)@skew(p)
        if mode=='tape K': matrix=k[j]
        force=impulse(speed,normal,matrix,material[j])
        vel+=im*force
        delta=ii*np.cross(p,force)
        if mode in ('limit','ours'):
            delta[1]=np.clip(ang[1]+delta[1],min(old,0)-.35,max(old,0)+.35)-ang[1]
        ang+=delta
        turns.append(delta[1])
    return np.degrees(turns)

sample=[g for g in slide if len(g)==3 and tuple(np.sign(r[g,2]))==(-1,1,-1)]
def report(label,values):
    a=np.asarray(values)
    print(label,np.round(np.median(np.column_stack((a,a[:,:2].sum(1),a.sum(1))),0),3))
if not sample: raise ValueError('No alternating side triples. Check drive and contact order')
print('solves per active step',Counter(map(len,groups)))
print('median point shift',np.median(own(E)[O]-own(C)[O],axis=0))
print('slide, RFR',len(slide),len(sample),'mass, inertia',1/im,1/ii)
print('median deg/s: first second third first-two net')
report('recorded impulses',[np.degrees(spin[g,1]) for g in sample])
for mode in ('reset','sequential','no bias','shift','level','raw','third','reverse','same','tape K','limit','ours'):
    report(mode,[simulate(g,mode) for g in sample])
print('step exit, first contact, last plus impulse, next entry and exit, gap, step, pre, post')
print(np.round(np.median([obs(g) for g in sample],0),3))

for run in np.unique(R):
    subset=[g for g in sample if R[O][g[0]]==run]
    if subset: report('run '+str(run),[np.degrees(spin[g,1]) for g in subset])
for mode in ('single','single plain'):
    print(mode,np.median([simulate(g,mode) for g in sample]))
for damping in (0,.25,.5,1):
    print('post damping fraction and net',damping,np.median([
        np.degrees((w[g[0],1]+spin[g,1].sum())*(1-damping)-w[g[0],1]) for g in sample]))

