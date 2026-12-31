"""Chase TikTok. Revision two is a review cut only. Leave draft.mp4 intact.
Build ReDSF offline from engine/ with CARGO_TARGET_DIR=films/ChaseTikTok/_work/cargo.
Run enter, scout2, record2, gold, lights, assemble last, then notes. All video is local.
The original draft and its old render settings are retained as reference only.
The footage stays local. The roof camera follows the takeoff at 12.60 in scene 6.
Two staggered copies of the downhill path replace the contact in n-police.
"""
import os,sys,subprocess as sp, pathlib,time,struct
sys.dont_write_bytecode=True
R=pathlib.Path(__file__).resolve().parents[2]
E=R/'engine'
OUT=E/'films/ChaseTikTok'
D=OUT/'_work'
D.mkdir(parents=True,exist_ok=True)
sys.path[:0]=[str(R/'common'),str(R/'film')]
import mute,psutil,numpy as np
from PIL import Image,ImageDraw
os.environ.update(DSF_LOGS='0',DSF_CACHE=str(D/'cache'),PYTHONDONTWRITEBYTECODE='1',DSF_SOUND='0')
def run(*args):
    if any((p.info['name'] or '').lower() in ('resolve.exe','redsf.exe','ffmpeg.exe') for p in psutil.process_iter(['name'])): raise SystemExit('Resolve or render in progress')
    mute.mine()
    result=sp.run([E/'target/release/ReDSF.exe',*args],cwd=E,capture_output=True,timeout=600)
    if result.returncode:raise SystemExit((result.stdout+result.stderr)[-800:])
def records(name):
    with (E/'films/takes'/(name+'.take')).open('rb') as f:
        header=f.readline()
        frames=[f.read(4*int.from_bytes(f.read(4),'little')) for _ in range(int(header.split()[4]))]
    return header,frames
if __name__=='__main__' and sys.argv[1]=='music':
    import song
    x,r=song.read('Let Go Of The Fear')
    t,(b,s,k),at,_=song.beats(x,r)
    print(t,b,s,k)
    y=x[:len(x)//(r//100)*(r//100)].reshape(-1,r//100,2)
    power=np.mean(y*y,axis=(1,2))
    hits=np.maximum(0,np.diff(np.log(.002+power)))
    grid=np.arange(s,len(x)/r-31,60/b)
    def score(i):
        j=round(i*100)
        return power[j:j+3000].mean()**.5*sum(hits[round(q*100)-3:round(q*100)+4].max() for q in np.arange(i,i+30,60/b) if q>.1)
    print(sorted([(score(i),i) for i in grid],reverse=True)[:5])


park="""actor ride car=62 by=3,3.8,0,0
actor joe person=1 by=3,5.25,-1.7,0
actor ann person=3 by=3,7,3,180
cue 0 joe walk 5.25,0.1 speed=1.5
cue 0 ann walk 7,-5 speed=1.4
cue 0.1 ride open left 0.53
cue 1.48 ride shut left 0.45
"""
def prepare():
    import shutil
    td=D/'takes'
    td.mkdir(exist_ok=True)
    os.environ['DSF_FILMS']=str(D)
    for n in ('sf-downhill','sf-bridge','sf-downtown','n-police','n-jump'):
        if not (td/(n+'.take')).exists(): shutil.copyfile(E/'films/takes'/(n+'.take'),td/(n+'.take'))
    # Park the camera donor out of view. Its original first pose anchors the cast at t=3.
    h,f=records('sf-downtown')
    with (td/'parked.take').open('wb') as out:
        out.write(h.replace(h.split()[4],b'241',1))
        for j in range(241):
            a=np.frombuffer(f[0],'<f4').copy()
            a[0]=j/60
            if j<170:a[2:7:2]-=a[13:16]*42
            out.write(struct.pack('<I',len(a))+a.tobytes())
    h,f=records('sf-downhill')
    for num,delay,left in [(1,25,1.55),(2,43,-1.65)]:
        with (td/f'unit{num}.take').open('wb') as out:
            out.write(h.replace(b' 62 ',b' 271 '))
            for j,b in enumerate(f):
                a=np.frombuffer(f[max(0,j-delay)],'<f4').copy()
                a[0]=j/60
                a[2:7:2]+=a[7:10]*left
                out.write(struct.pack('<I',len(a))+a.tobytes())
cops="""actor first take=unit1
actor second take=unit2
cue 0 first siren on
cue 0 second siren on
"""
B=30/62
def frame(b):return round(b*B*60)
def dur(i,j):return (frame(j)-frame(i))/60
def shot(i,j,start,end,cam):
    return f'shot from={start:.7f} to={end:.7f} speed={(end-start)/dur(i,j):.8f} cam={cam} ease=1\n'
def scenes():
    yield 'flight',35,47,'n-jump','golden','',[
        (35,38,.06,1.51,'quarter angle=184,180 far=7.6,8.8 high=0.85,1.55 lens=31'),
        (38,47,1.51,2.536,'side angle=-51,-91 far=7.6,7.1 high=0.08,0.8 lens=18 stop=4 aim=0.25,0')]
    yield 'pursuit',12,35,'sf-downhill','golden',cops+''.join(f'change {dur(12,b)-.14:.5f} wipe 0.28 hour={h} weather={w}\n' for b,h,w in [(16,'afternoon','storm'),(21,'night','rain'),(26,'day','snow'),(31,'golden','dry')]),[
        (12,19,3.05,6.45,'front angle=8,-5 far=9.4,10.2 lens=33 high=1.2,1.6 aim=0.35,0'),
        (19,24,6.45,8.87,'quarter angle=151,177 far=7,6 high=5.6,4.8 lens=25 aim=0.25,0'),
        (24,30,8.87,11.77,'front angle=-8,4 far=9.7,8.3 high=0.7,1.3 lens=35 aim=0.35,0'),
        (30,35,11.77,14.2,'quarter angle=177,201 far=8.5,10 high=1,2.3 lens=32 aim=0.2,0')]
    yield 'exit',47,59,'sf-bridge','golden','',[
        (47,51,5,6.94,'quarter angle=184,193 far=7.6,9 high=0.45,1.2 lens=32'),
        (51,59,6.94,10.81,'quarter angle=193,209 far=10,22 high=1.6,6.4 lens=32 aim=0.45,0')]
    yield 'start',6,9,'sf-downtown','afternoon','',[
        (6,9,0,1.45,'wheel angle=69,55 high=-0.16 far=2.45 lens=46 aim=-0.22,1.48 stop=3')]
    yield 'blues',9,12,'sf-downhill','sunset',cops,[
        (9,12,9.42,10.87,'front on=first angle=15,4 far=6,5.6 high=1.48 lens=44 aim=0.78,0')]
    yield 'roofcut',4,6,'scene:6','golden','',[(4,6,12.49,13.43,'free')]
    yield 'street',0,2,'parked','afternoon',park.replace('5.25,0.1','5.25,-0.25').replace('0.1 ride','0.01 ride'),[
        (0,2,0,1.2,'side angle=131,111 far=5.8 high=0.9 lens=58 on=ride stop=2 aim=0.5,-0.25')]
    yield 'shut',2,4,'parked','afternoon',''.join(line for line in park.replace('car=62','car=62 driver=1').replace('7,3','7,4.6').splitlines(True) if 'joe' not in line),[
        (2,4,1.2,1.95,'side angle=113,105 far=4.9 high=0.69 lens=54 on=ride stop=2 aim=0.35,0.3')]
    yield 'return',59,62,'parked','afternoon',park.replace('7,3','7,5.03').replace('0.1 ride open','1.7 ride open').replace('1.48 ride shut','2.5 ride shut').replace('5.25,-1.7','5.25,-3.88'),[(59,62,0,1.45,'side angle=152,131 far=6.9,5.8 high=1.1,0.9 lens=58 on=ride stop=2 aim=0.5,-0.25')]
def render(final=False):
    prepare()
    for name,i,j,t,h,actors,shots in scenes():
        if len(sys.argv)>2 and name not in sys.argv[2:]:continue
        k=2 if final else 1
        width=540
        style='best' if final else 'high'
        cfg=f'size {width*k}x{960*k}\nfps 60\nsamples 1\ntake {t}\nstyle look=modern2 quality={style} hour={h}\nlabels 0\nhud 0\nsound 1\nmovies 0\n'+actors+''.join(shot(*a) for a in shots)
        dest=D/(('hq-' if final else 'd-')+name+'.mp4')
        if name=='roofcut':cfg+='key 12.49 -263 87 175 0.79 -0.07 39\nkey 13.43 -263 87 175 0.76 0.18 39\n'
        p=dest.with_suffix('.film')
        if dest.exists() and p.exists() and p.read_text()==cfg:continue
        recipe=p
        p=p.with_name('work-'+p.name)
        p.write_text(cfg)
        tmp=dest.with_name('work-'+dest.name)
        start=time.time()
        print('Rendering',name,flush=True)
        run('--film',p,'--out',tmp)
        tmp.replace(dest)
        p.replace(recipe)
        print(name,round(time.time()-start,1),flush=True)
if __name__=='__main__' and sys.argv[1] in ('draft','final'):render(sys.argv[1]=='final')
def mix(files):
    import song
    from scipy import signal
    r=48000
    N=30*r
    music,sr=song.read('Let Go Of The Fear')
    a=round(242.892494709*sr)
    music=signal.resample_poly(music[a:a+30*sr],r//np.gcd(sr,r),sr//np.gcd(sr,r),axis=0)[:N]
    t=np.arange(N)/r
    def at(b):return frame(b)/60
    def env(*pairs):return np.interp(t,*zip(*pairs))[:,None]
    music*=env((0,.63),(at(38)-.13,.63),(at(38)+.04,0),(at(47)-.006,0),(at(47),.74),(at(51),.64),(29.94,.64),(30,.61))
    sound=np.zeros_like(music)
    for p,i,j,name in files:
        y=np.frombuffer(sp.check_output(['ffmpeg','-v','error','-i',p,'-vn','-ar',str(r),'-ac','2','-f','f32le','-']),np.float32).reshape(-1,2)
        n=frame(i)*800
        m=(frame(j)-frame(i))*800
        level={'street':.024,'shut':.025,'roofcut':.015,'return':.024,'exit':.067,'flight':.112,'pursuit':.089,'blues':.123}.get(name,.11)
        sound[n:n+m]=y[:m]*(level/max(.01,np.sqrt((y*y).mean())))
    rng=np.random.default_rng(42)
    def noise(low,high):
        y=signal.sosfilt(signal.butter(3,[low,high],btype='bandpass',fs=r,output='sos'),rng.normal(size=(N,2)),axis=0)
        return y/y.std()
    wind=noise(65,480)
    sound+=wind*env((0,0),(at(35),0),(at(38),.033),(at(43),.063),(at(47),.033),(at(48),0))
    hiss=noise(1100,4300)
    for b,g in [(0.12,.16),(4,.55),(47,.61)]:
        u=np.maximum(0,t-at(b))[:,None]
        sound+=(np.sin(2*np.pi*(93*u+3*(1-np.exp(-58*u))))*g+.33*wind*g)*np.exp(-22*u)*(u>0)+hiss*g*.42*np.exp(-95*u)*(u>0)
    u=np.maximum(0,t-at(6))[:,None]
    sound+=.075*(wind+.4*hiss)*np.exp(-4*u)*(u>0)*(.55+.45*np.cos(2*np.pi*12*u))
    y=music+sound
    song.save(D/'mix.wav',np.tanh(y*1.35)*.96,r)
def title(n,a,b):
    import captions
    art=captions.logo.logo(a,'')
    if b:
        mark=captions.logo.logo(a,'')
        sub=captions.logo.logo(b,'')
        mark=captions.scaled(mark,(530 if a=='REDSF' else 835)/mark.width)
        sub=captions.scaled(sub,min(850/sub.width,94/sub.height))
        art=Image.new('RGBA',(850,mark.height+sub.height+16))
        art.alpha_composite(mark,((850-mark.width)//2,0))
        art.alpha_composite(sub,((850-sub.width)//2,mark.height+16))
    art=captions.scaled(art,min(865/art.width,288/art.height))
    art.save(D/f'title{n}.png')
    return art.size


def finish(final=False):
    files=[(D/(('hq-' if final else 'd-')+n+'.mp4'),i,j,n) for n,i,j,*_ in sorted(scenes(),key=lambda x:x[1])]
    mix(files)
    args=['ffmpeg','-hide_banner','-v','error','-y']
    vf=[]
    for z,(p,i,j,n) in enumerate(files):
        args+=['-i',p]
        vf.append(f'[{z}:v]trim=end_frame={frame(j)-frame(i)},setpts=PTS-STARTPTS,setsar=1[v{z}]')
    vf+=[''.join(f'[v{x}]' for x in range(len(files)))+f'concat=n={len(files)}:v=1:a=0,scale=1080:1920:flags=lanczos,eq=gamma=1.09:saturation=1.07,unsharp=5:5:0.35:3:3:0[c0]']
    labels=[(0,4,'NO PARKING','NO PROBLEM',291),(9,14,'WRONG CAR','OFFICER',302),(20,26,'SAME CHASE','DIFFERENT WEATHER',300),(52,59,'REDSF','DRIVER SAN FRANCISCO REBUILT',310)]
    for z,(i,j,a,b,y) in enumerate(labels):
        w,h=title(z,a,b)
        args+=['-i',D/f'title{z}.png']
        vf.append(f"[c{z}][{len(files)+z}:v]overlay=x={(1080-w)//2}:y={y}:enable='between(n,{frame(i)},{frame(j)-1})'[c{z+1}]")
    out=OUT/('final.mp4' if final else 'draft.mp4')
    sp.run(args+['-i',D/'mix.wav','-filter_complex',';'.join(vf),'-map','[c4]','-map',f'{len(files)+4}:a','-r','60','-t','30','-c:v','libx264','-preset','fast' if final else 'veryfast','-crf','15' if final else '18','-pix_fmt','yuv420p','-c:a','aac','-b:a','256k','-movflags','+faststart',out],check=True)
    sheet(out)
def sheet(out):
    import cv2
    from PIL import ImageFont
    cap=cv2.VideoCapture(str(out))
    assert cap.get(7)==1800 and cap.get(5)==60
    im=Image.new('RGB',(7*196,4*378),'#111318')
    draw=ImageDraw.Draw(im)
    font=ImageFont.truetype('arialbd.ttf',17)
    shots=sorted(a[:2] for *_,group in scenes() for a in group)
    for k,(i,j) in enumerate(shots):
        for m,q in enumerate([.17,.81]):
            f=round(frame(i)+q*(frame(j)-frame(i)))
            if k==0 and m==0:f=0
            x,y=(k*2+m)%7*196,((k*2+m)//7)*378
            cap.set(1,f)
            ok,a=cap.read()
            assert ok
            im.paste(Image.fromarray(cv2.resize(a,(192,342),interpolation=cv2.INTER_AREA)[:,:,::-1]),(x+2,y))
            draw.text((x+10,y+347),f'{k+1:02}    {f/60:05.2f} s',font=font,fill='#efbf68')
    cap.release()
    im.save(OUT/'sheet.jpg',quality=92)
if __name__=='__main__' and sys.argv[1] in ('edit','final','draft') and len(sys.argv)==2:finish(sys.argv[1]=='final')

V=D/'native'
V.mkdir(exist_ok=True)
os.environ['DSF_FILMS']=str(D)
old=sorted((i,j,a,b,c,n,t,h,ac) for n,_,_,t,h,ac,group in scenes() for i,j,a,b,c in group)
def testcams(name,t,cams,actors='',hour='golden',marks=(.04,.35,.64,.96)):
    p=V/(name+'.film')
    cfg=f'size 432x768\nfps 60\ntake {t}\nstyle look=modern2 quality=high hour={hour}\nhud 0\nsound 0\n'+actors
    times=[]
    for i,(a,b,c) in enumerate(cams):
        cfg+=shot(0,2,a,b,c)
        times.extend(f'{(i+m)*dur(0,2):.5f}' for m in marks)
    p.write_text(cfg)
    run('--film',p,'--out',V/name,'--still',','.join(times),'--draft')
    out=Image.new('RGB',(len(marks)*180,len(cams)*320))
    for k in range(len(times)):
        out.paste(Image.open(V/f'{name}-{k+1}.png').resize((180,320)),(180*(k%len(marks)),320*(k//len(marks))))
    out.save(D/(name+'.jpg'),quality=92)
if __name__=='__main__' and sys.argv[1]=='options':
    testcams('air','n-jump',[(1.51,2.52,c) for c in [
    'side angle=-47,-75 far=6.9 high=-1.05,-0.36 lens=22 aim=0.1,0',
    'side angle=-80,-99 far=6.3 high=-0.32 lens=21',
    'front angle=18,30 far=7.5 high=-1.3,-0.3 lens=29',
    'quarter angle=161,143 far=6.8 high=-1.4,-0.32 lens=28',
    'side angle=60,85 far=7 high=-0.75,-0.2 lens=23']])
    testcams('close','n-jump',[(.06,1.51,'quarter angle=184,180 far=7,6.6 high=0.53,1.15 lens=35'),(.06,1.51,'quarter angle=197,187 far=7.5 high=0.3,1.2 lens=34'),(1.51,2.52,'side angle=-62,-93 far=6.6 high=-0.65,-0.25 lens=22')])
    testcams('night','sf-downhill',[(6.45,8.87,'quarter angle=159,178 far=7,6.5 high=4.8,4 lens=29'),(8.87,11.77,'front angle=-5,6 far=8.2,7.8 high=0.45,0.65 lens=34'),(11.77,14.2,'quarter angle=182,194 far=7.2,8 high=0.45,0.73 lens=38')],cops,'night weather=rain')
    testcams('sun','parked',[(0,1.2,'side angle=138,127 far=7.6 high=0.86 lens=49 on=ride stop=2 aim=0.4,-0.1'),(0,1.2,'side angle=42,52 far=8.2 high=0.75 lens=48 on=ride stop=2 aim=0.4,0')],old[0][-1],'day')
    testcams('hub','sf-downhill',[(a,a+1.45,c) for a,c in [(0,'wheel angle=78,66 high=-0.26 far=2.1 lens=57 aim=-0.29,1.5'),(1.25,'wheel angle=97,110 high=-0.26 far=2.3 lens=57 aim=-0.29,-1.5'),(3.1,'wheel angle=-76,-68 high=-0.27 far=2.1 lens=57 aim=-0.28,1.5')]])
    testcams('wide','sf-bridge',[(5,6.94,'quarter angle=184,191 far=7.3,7.1 high=0.28,0.58 lens=37'),(6.94,8.88,'quarter angle=191,204 far=7.1,13 high=0.58,2.2 lens=37')])
style2='look=modern2 quality=film rays=1 paths=1 simple=0 maps=1 dlss5=1 twice=0 blur=0'
def config(t,h,ac,body):
    return f'size 1080x1920\nfps 60\nsamples 64\nshutter 270\nblend 1\ntake {t}\nstyle {style2} hour={h}\nlabels 0\nhud 0\nsound 1\nmovies 0\n'+ac+body
def native(n,cfg,extra=()):
    p=V/(n+'.film')
    out=V/(n+'.mov')
    if out.exists() and p.exists() and p.read_text()==cfg:return
    q=V/(n+'-run.film')
    q.write_text(cfg)
    if any((x.info['name'] or '').lower() in ('resolve.exe','redsf.exe') for x in psutil.process_iter(['name'])):raise SystemExit('Resolve or engine already running')
    mute.mine()
    start=time.time()
    print(n,cfg.splitlines()[6],flush=True)
    proc=sp.Popen([E/'target/release/ReDSF.exe','--film',q,'--out',out,*extra],cwd=E,stdout=sp.PIPE,stderr=sp.STDOUT)
    with (V/(n+'.log')).open('wb') as log:
        for line in proc.stdout:log.write(line);log.flush()
    if proc.wait():raise SystemExit((V/(n+'.log')).read_text(errors='replace')[-950:])
    q.replace(p)
    with (V/'times.txt').open('a') as f:print(n,round(time.time()-start,2),file=f)
    print(n,round(time.time()-start,2),flush=True)
if __name__=='__main__' and sys.argv[1]=='bench':
    native('bench',config('sf-downhill','night weather=rain',cops,'shot from=7.65 to=8.65 cam=quarter angle=159,178 far=7,6.5 high=4.8,4 lens=29 aim=0.25,0 ease=1\n'))
if __name__=='__main__' and sys.argv[1]=='people':
    for n,s in [(73,11.46),(64,21.2),(18,10.72),(25,7.04),(79,12.12)]:
        testcams('scene'+str(n),'scene:'+str(n),[(s*k/3,s*(k+1)/3,'game') for k in range(3)],marks=(.05,.26,.49,.73,.96))
EXE=D/'cargo/release/ReDSF.exe'
def run2(*args):
    if any((p.info['name'] or '').lower() in ('resolve.exe','redsf.exe') for p in psutil.process_iter(['name'])):raise SystemExit('Resolve or render running')
    assert EXE.stat().st_mtime>max((E/'src'/n).stat().st_mtime for n in ('cast.rs','troupe.rs','crew.rs'))
    mute.mine()
    result=sp.run([EXE,*args],cwd=E,capture_output=True,timeout=600)
    if result.returncode:raise SystemExit((result.stdout+result.stderr)[-700:])
def save_take(name,h,frames):
    with (D/'takes'/(name+'.take')).open('wb') as out:
        words=h.split(b' ',5);words[4]=str(len(frames)).encode()
        out.write(b' '.join(words))
        for i,b in enumerate(frames):
            a=np.frombuffer(b,'<f4').copy();a[0]=i/60
            out.write(struct.pack('<I',len(a))+a.tobytes())
def park2():
    h,f=records('sf-downtown')
    a=np.frombuffer(f[0],'<f4').copy();a[2:7:2]-=a[13:16]*42
    save_take('stage',h,[a]*351+[f[0]]*20)
entrance="""actor ride car=62 by=6,3.8,0,0
actor joe person=1 by=6,5.25,-1.7,0
actor ann person=3 by=6,-1.2,4,180
actor bob person=2 by=6,-1.9,-4,0
cue 0 joe enter ride left
cue 0 ann walk -1.2,-6 speed=1.2
cue 0 bob walk -1.9,5 speed=1.15
"""
cams=['side angle=43,49 far=6.9,6.45 high=0.68,0.59 lens=44 on=ride stop=3 aim=0.32,0','side angle=134,116 far=7.4,6.6 high=0.72 lens=45 on=ride stop=3 aim=0.36,-0.1']
def tile(path,pics,cols,w=112):
    h=round(w*16/9)
    im=Image.new('RGB',(cols*w,h*((len(pics)+cols-1)//cols)))
    for i,p in enumerate(pics):
        im.paste((Image.open(p) if isinstance(p,pathlib.Path) else p).resize((w,h),Image.Resampling.LANCZOS),(i%cols*w,i//cols*h))
    im.save(path,quality=92)
if __name__=='__main__' and sys.argv[1]=='enter':
    park2()
    p=V/'enter.film'
    p.write_text('size 576x1024\nfps 60\ntake stage\nstyle look=modern2 quality=high hour=day\nhud 0\nsound 0\n'+entrance+''.join(f'shot from=0 to=5 cam={c} ease=1\n' for c in cams))
    run2('--film',p,'--out',V/'enter','--still',','.join(str(i/10) for i in range(100)),'--draft')
    for s in range(2):tile(D/f'view{s}.jpg',[V/f'enter-{i+1}.png' for i in range(50*s,50*s+50)],10,109)
W=D/'review'
W.mkdir(exist_ok=True)
def unit_tracks():
    h,f=records('sf-downhill')
    lead=[np.frombuffer(b,'<f4').copy() for b in f]
    # A controlled yaw on the long snowy descent, keeping the recorded path.
    for j,a in enumerate(lead):
        t=j/60
        if 19<t<22.6:
            yaw=.45*np.sin(np.pi*(t-19)/3.6)**2
            c,s=np.cos(yaw),np.sin(yaw)
            a[7:10],a[13:16]=a[7:10]*c-a[13:16]*s,a[13:16]*c+a[7:10]*s
            a[22]=-.52*np.sin(np.pi*(t-19)/3.6)
    save_take('snowline',h,lead)
    for k in (0,1):
        track=[]
        for j,b in enumerate(f):
            v=max(10,np.linalg.norm(lead[j][16:19]))
            q=max(0,j-round((7.7+3.9*k)*60/v))
            a=np.frombuffer(f[q],'<f4').copy()
            a[2:7:2]+=a[7:10]*((1.68-1.11*np.exp(-((j/60-10.69)/.59)**2)) if not k else -1.78)
            track.append(a)
        save_take('patrol'+str(k),h.replace(b' 62 ',b' 271 '),track)
    crossing=[]
    for j in range(840):
        q=max(0,min(len(f)-1,round(10.47*60-(j-10.47*60)*.59)))
        a=np.frombuffer(f[q],'<f4').copy()
        a[2:7:2]+=a[7:10]*3.08
        a[7:10]*=-1;a[13:16]*=-1;a[16:19]*=-.59
        crossing.append(a)
    save_take('crossing',h.replace(b' 62 ',b' 171 '),crossing)
    # Both units brake on the approach and stay below the deck, never on a flight path.
    h,f=records('n-jump')
    for k in (0,1):
        track=[]
        for j in range(len(f)):
            t=j/60
            u=min(max(t-.35,0),1.2)
            move=min(t,.35)+u-u*u/2.4-(.26+.2*k)
            a=np.frombuffer(f[min(49,max(0,round(move*60)))],'<f4').copy()
            a[2:7:2]+=a[13:16]*(min(move,0)*28)+a[7:10]*(1.48 if not k else -1.54)
            a[16:19]*=1-u/1.2
            track.append(a)
        save_take('stop'+str(k),h.replace(b' 62 ',b' 271 '),track)
patrol="""actor first take=patrol0
actor second take=patrol1
cue 2.15 first siren on
cue 2.0 second siren on
"""
stops=patrol.replace('patrol','stop').replace('2.15','0').replace('2.0','0')+'cue 0.35 first brake on\ncue 0.35 second brake on\n'
def list2():
    # first/last music beats, drive, light, cast, source seconds and lens
    yield 0,4,'scene:6','golden','',11.61,13.42,'free\nkey 11.61 -263 87 175 0.79 -0.085 29\nkey 12.59 -263 87 175 0.79 -0.085 29\nkey 13.42 -263 87 175 0.76 0.18 39'
    yield 4,14,'stage','day',entrance,0,4.84,cams[0]
    yield 14,18,'sf-downhill','golden','',1.04,2.79,'wheel angle=98,108 high=-0.26 far=2.25 lens=62 aim=-0.29,-1.5'
    yield 18,23,'snowline','golden',patrol,1.89,3.05,'front on=second angle=-13,-3 far=6 high=1.67 lens=42 aim=0.62,0'
    yield 23,34,'snowline','golden',patrol,3.05,8.35,chase_lens()
    yield 34,44,'snowline','afternoon weather=storm',patrol+'actor oncoming take=crossing\ncue 0 oncoming brake off\n',8.35,13.2,'front angle=-3,-7 far=8.3,8.2 high=1.36,1.52 lens=35 aim=0.27,0'
    yield 44,54,'snowline','night weather=rain',patrol,13.2,18.05,'front angle=-7,6 far=8.2,8 high=1.48,1.52 lens=34 aim=0.24,0'
    yield 54,65,'snowline','day weather=snow',patrol,18.05,23.36,'front angle=6,0 far=8,8.3 high=1.52,1.58 lens=35 aim=0.3,0'
    yield 65,69,'n-jump','golden',stops,0,.62,'front angle=2,-9 far=8.2 high=1.35 lens=34 aim=0.35,0'
    yield 69,73,'n-jump','golden',stops,.62,1.51,'quarter on=first angle=194,187 far=6.9 high=2.1,3.55 lens=32 aim=0.41,2.4'
    yield 73,78,'n-jump','golden',stops,1.51,1.97,'front angle=-14,-35 far=7 high=-1.2,-2.35 lens=34 aim=0.05,0'
    yield 78,84,'n-jump','golden',stops,1.97,2.562,'side angle=-60,-79 far=6.9 high=-2.3,-0.21 lens=32 aim=0.1,0'
    yield 84,88,'n-jump','golden',stops,2.562,3.27,'quarter on=first angle=189,196 far=7.8 high=1.16,2.24 lens=32 aim=0.1,0.9'
    yield 88,93,'sf-bridge','golden','',5,7.44,'quarter angle=184,191 far=7.1,6.8 high=0.33,0.59 lens=39'
    yield 93,100,'sf-bridge','golden','',7.44,10.81,'quarter angle=191,203 far=6.8,14 high=0.59,2.55 lens=39 aim=0.18,0'
    yield 100,104,'scene:6','golden','',9.7,11.61,'free\nkey 9.7 -263 87 175 0.80 -0.06 32\nkey 11.61 -263 87 175 0.79 -0.085 29'
def recipe2(row,preview=False):
    i,j,t,h,ac,a,b,c=row
    size='432x768' if preview else '1080x1920'
    parts=c.split('\n')
    changes={23:'hour=afternoon weather=storm fog=0',34:'hour=night weather=rain fog=0',44:'hour=day weather=snow fog=0',54:'hour=golden weather=dry fog=0'}
    if i in changes:
        h+=' fog=0'
        ac+=f'change {dur(i,j)-.79:.4f} wipe 0.39 {changes[i]}\n'
    return f'size {size}\nfps 60\nsamples {1 if preview else 2}\nshutter 210\ntake {t}\nstyle look=modern2 quality=high hour={h} blur=0 frame=0\nhud 0\nsound 1\nmovies 0\n'+ac+shot(i,j,a,b,parts[0])+''.join(q+'\n' for q in parts[1:])
def record2(preview):
    import hashlib
    park2();unit_tracks()
    for n,row in enumerate(list2(),1):
        if len(sys.argv)>2 and str(n) not in sys.argv[2:]:continue
        name=('prev' if preview else 'take')+str(n)
        cfg=recipe2(row,preview)
        p=W/(name+'.film')
        out=W/(name+'.mp4')
        stamp=W/(name+'.ok')
        token=hashlib.sha256(cfg.encode()).hexdigest()
        if stamp.exists() and stamp.read_text()==token and (out.exists() or preview and (D/(name+'.jpg')).exists()):continue
        p.write_text(cfg)
        print(name,flush=True)
        if preview:
            run2('--film',p,'--out',W/name,'--still',','.join(str(dur(*row[:2])*q) for q in [.01,.23,.49,.77,.99]),'--draft')
            tile(D/(name+'.jpg'),[W/f'{name}-{k}.png' for k in range(1,6)],5,156)
        else:
            run2('--film',p,'--out',out)
        stamp.write_text(token)

cards=[
 (0,5,[('NO PARKING',810),('NO PROBLEM',735)]),
 (18,23,[('WRONG CAR',824),('OFFICER',618)]),
 (46,52,[('SAME CHASE',832),('NEW FORECAST',839)]),
 (93,100,[('REDSF',528),('DRIVER:',416),('SAN FRANCISCO,',862),('REBUILT',438),('FAN PROJECT',350)])]
def titles2():
    import captions
    from PIL import ImageFilter
    g=captions.logo
    g.LETTERS.update({':':(30,[[(0,j),(26,j),(26,j+24),(0,j+24)] for j in [17,69]],[]),
        ',':(28,[[(0,77),(28,77),(28,97),(9,114),(0,114),(9,99),(0,99)]],[]),
        'J':(96,[[(64,0),(96,0),(96,79),(76,100),(20,100),(0,80),(0,58),(29,58),(29,73),(35,79),(57,79),(64,72)]],[])})
    for i,(_,_,labels) in enumerate(cards):
        if len(sys.argv)>2 and str(i) not in sys.argv[2:]:continue
        art=Image.new('RGBA',(960,1150))
        top=5
        for txt,w in labels:
            line=captions.scaled(g.logo(txt,''),1)
            line=captions.scaled(line,w/line.width)
            x=(960-w)//2
            art.alpha_composite(line,(x,top))
            top+=round(line.height*(.82 if i==3 else .85))
        shadow=Image.new('RGBA',art.size)
        shadow.putalpha(art.getchannel('A').filter(ImageFilter.MaxFilter(13)).filter(ImageFilter.GaussianBlur(8)).point(lambda x:int(x*.88)))
        shadow.alpha_composite(art)
        shadow.crop((0,0,960,min(top+52,1150))).save(W/f'gold{i}.png')
if __name__=='__main__' and sys.argv[1]=='gold':titles2()
def grab2(p,marks,width=180):
    import cv2
    cap=cv2.VideoCapture(str(p))
    images=[];last=-1
    for f in marks:
        if f<=last or f-last>28:cap.set(1,f)
        else:
            for _ in range(last+1,f):cap.grab()
        ok,pic=cap.read()
        if not ok:raise RuntimeError((str(p),f,cap.get(7)))
        last=f
        if width:pic=cv2.resize(pic,(width,round(width*16/9)),interpolation=cv2.INTER_AREA)
        images.append(Image.fromarray(pic[:,:,::-1]))
    cap.release()
    return images
if __name__=='__main__' and sys.argv[1]=='detail':
    pics=grab2(W/'take2.mp4',[0,54,75,97,113,139,155,168,181,198,219,277],0)
    im=Image.new('RGB',(1200,690))
    for k,p in enumerate(pics):
        im.paste(p.crop((350,640,1050,1177)).resize((300,230)),(300*(k%4),230*(k//4)))
    im.save(D/'closeup.jpg',quality=96)
def mix2():
    import song
    from scipy import signal
    r=48000;N=frame(104)*800
    x,sr=song.read('Let Go Of The Fear')
    a=round(211.94*sr)
    music=signal.resample_poly(x[a:a+51*sr],160,147,axis=0)[:N] if sr==44100 else signal.resample_poly(x[a:a+51*sr],r,sr,axis=0)[:N]
    t=np.arange(N)/r
    def at(b):return frame(b)/60
    def env(*pairs):return np.interp(t,*zip(*pairs))[:,None]
    music*=env((0,.68),(at(14),.65),(at(18),.78),(at(23),.77),(at(72),.78),(at(73),0),(at(84)-.003,0),(at(84),.84),(at(94),.76),(at(103),.65),(at(104),.1))
    sound=np.zeros_like(music)
    for k,(i,j,*_) in enumerate(list2(),1):
        a,b=frame(i)*800,frame(j)*800
        y=np.frombuffer(sp.check_output(['ffmpeg','-v','error','-i',W/f'take{k}.mp4','-vn','-ar',str(r),'-ac','2','-f','f32le','-']),np.float32).reshape(-1,2)
        level=[.022,.021,.129,.114,.093,.092,.097,.088,.117,.107,.079,.077,.077,.068,.054,.018][k-1]
        m=min(len(y),b-a)
        sound[a:a+m]=y[:m]*(level/max(.014,np.sqrt((y*y).mean())))
    rng=np.random.default_rng(42)
    def noise(low,high):
        y=signal.sosfilt(signal.butter(3,[low,high],btype='bandpass',fs=r,output='sos'),rng.normal(size=(N,2)),axis=0)
        return y/y.std()
    wind=noise(65,480);hiss=noise(1350,4700)
    sound+=wind*env((0,.012),(at(4),.004),(at(65),.006),(at(73),.04),(at(79),.063),(at(84),.036),(at(85),0),(at(100),.012))
    for moment,g in [(at(4)+1.18,.19),(at(4)+4.46,.57),(at(84),.74)]:
        u=np.maximum(0,t-moment)[:,None]
        sound+=(np.sin(2*np.pi*(93*u+3*(1-np.exp(-58*u))))*g+.33*wind*g)*np.exp(-22*u)*(u>0)+hiss*g*.42*np.exp(-95*u)*(u>0)
    u=np.maximum(0,t-at(14))[:,None]
    sound+=.075*(wind+.4*hiss)*np.exp(-4*u)*(u>0)*(.55+.45*np.cos(2*np.pi*12*u))
    # Carry the wail over the camera changes, with a descending pitch as the units stop.
    phase=np.cumsum(820+255*np.sin(2*np.pi*.49*t)-165*np.clip((t-at(72))/3,0,1))/r
    sound+=np.sin(phase*2*np.pi)[:,None]*env((0,0),(at(19),0),(at(20),.034),(at(35),.014),(at(47),.026),(at(66),.016),(at(71),.026),(at(74),.004),(at(82),.001),(at(84),.017),(at(88),.003),(at(89),0))
    sound+=hiss*env((0,0),(at(54),0),(at(57),.009),(at(61),.012),(at(64),0),(at(69),0),(at(70),.022),(at(73),0))
    for cut in (65,88):sound+=wind*(.044*np.exp(-((t-at(cut))/.086)**2))[:,None]
    song.save(W/'mix2.wav',np.tanh((music+sound)*1.3)*.855,r)
def edit2(name):
    args=['ffmpeg','-hide_banner','-v','error','-y','-filter_complex_threads','6']
    vf=[]
    for k,(i,j,*_) in enumerate(list2(),1):
        args+=['-threads','2','-i',W/('lit.mp4' if k==7 else f'take{k}.mp4')]
        grade={7:'eq=gamma=0.76:contrast=1.1:saturation=1.48,colorbalance=bs=0.065:bm=0.06:rs=-0.04',6:'eq=gamma=1.03:contrast=1.04:saturation=1.17',8:'eq=gamma=1.01:saturation=1.09',11:'eq=gamma=1.18:saturation=1.17',12:'eq=gamma=1.12:saturation=1.16',13:'eq=gamma=1.19:saturation=1.22'}.get(k,'eq=gamma=1.08:saturation=1.1')
        base=f'[{k-1}:v]trim=end_frame={frame(j)-frame(i)},setpts=PTS-STARTPTS,setsar=1'
        if k in (6,7):
            # Two grades of the same instant, matched across the approaching weather.
            night='eq=gamma=0.76:contrast=1.1:saturation=1.48,colorbalance=bs=0.065:bm=0.06:rs=-0.04'
            storm='eq=gamma=1.03:contrast=1.04:saturation=1.17'
            snow='eq=gamma=1.01:saturation=1.09'
            first,last=(storm,night) if k==6 else (night,snow)
            vf.extend([base+f',split=2[a{k}][b{k}]',f'[a{k}]{first}[p{k}]',f'[b{k}]{last}[q{k}]',
                f"[p{k}][q{k}]blend=all_expr='A+(B-A)*clip((T-{dur(i,j)-.79})/0.39,0,1)'[v{k}]"])
        else:vf.append(base+f',{grade}[v{k}]')
    vf+=[''.join(f'[v{x}]' for x in range(1,17))+'concat=n=16:v=1:a=0[road]']
    blur=[]
    for cut in [65,88]:
        for radius,spread in [(7,6),(18,4),(48,2)]:
            blur.append(f"gblur=sigma={radius}:sigmaV=0.4:enable='between(n,{frame(cut)-spread},{frame(cut)+spread-1})'")
    vf.append('[road]'+','.join(blur)+'[c0]')
    for z,(i,j,_) in enumerate(cards):
        args+=['-i',W/(f'card{z}.png')]
        vf.append(f"[c{z}][{16+z}:v]overlay=x=(W-w)/2:y={246 if z==3 else 288}:enable='between(n,{frame(i)},{frame(j)-1})'[c{z+1}]")
    sp.run(args+['-i',W/'mix2.wav','-filter_complex',';'.join(vf),'-map','[c4]','-map','20:a','-r','60','-t',str(frame(104)/60),'-c:v','libx264','-preset','veryfast','-crf','17','-pix_fmt','yuv420p','-colorspace','bt709','-color_trc','bt709','-color_primaries','bt709','-c:a','aac','-b:a','256k','-movflags','+faststart',name],check=True)
def review2(src,tag):
    marks=list(range(0,frame(104),15))
    pics=grab2(src,marks,144)
    for k in range(0,len(marks),50):tile(D/f'{tag}{k//50}.jpg',pics[k:k+50],10,106)
    cuts=[(frame(row[0])+j)%frame(104) for row in list2() for j in [-3,-2,-1,0,1,2]]
    pics=grab2(src,cuts,123)
    for k in range(2):tile(D/f'{tag}c{k}.jpg',pics[48*k:48*k+48],6,100)
def deliver(src):
    from PIL import ImageFont
    font=ImageFont.truetype('arialbd.ttf',18)
    pics=grab2(src,list(range(0,frame(104),60)),156)
    im=Image.new('RGB',(9*158,6*310),'#12151a')
    draw=ImageDraw.Draw(im)
    for i,p in enumerate(pics):
        x,y=i%9*158+(237 if i>=45 else 0),i//9*310
        im.paste(p,(x,y))
        draw.text((x+14,y+282),f'00:{i:02}',font=font,fill='#f8c763')
    im.save(OUT/'sheet2.jpg',quality=94)
    pics=grab2(W/'take2.mp4',[0,42,71,91,117,138,157,174,191,217,248,283],0)
    detail=Image.new('RGB',(3*522,4*310),'#12151a')
    for i,p in enumerate(pics):
        detail.paste(p.crop((0,613,1080,1253)).resize((518,307),Image.Resampling.LANCZOS),(i%3*522,i//3*310))
    detail.save(OUT/'enter.jpg',quality=95)
def assembly():
    tag=sys.argv[2]
    path=OUT/'draft2.mp4' if tag=='last' else W/f'{tag}.mp4'
    for z,ratio in enumerate([.91,.83,.8,.75]):
        art=Image.open(W/f'gold{z}.png')
        art.resize(tuple(round(d*ratio) for d in art.size),Image.Resampling.LANCZOS).save(W/f'card{z}.png')
    mix2();edit2(path);review2(path,tag)
    if tag=='last':deliver(path)
def wet_lights():
    # Expand only illuminated bar pixels into a lens halo. Preserve the underlying rain.
    import cv2
    src=W/'take7.mp4'
    cap=cv2.VideoCapture(str(src))
    process=sp.Popen(['ffmpeg','-v','error','-y','-f','rawvideo','-pix_fmt','bgr24','-s','1080x1920','-r','60','-i','-','-c:v','libx264','-preset','veryfast','-crf','13','-pix_fmt','yuv420p',W/'lit.mp4'],stdin=sp.PIPE)
    j=0
    while True:
        ok,p=cap.read()
        if not ok:break
        phase=np.clip((frame(54)-frame(44)-j-25)/24,0,1)
        if phase>0:
            s=p[650:940,20:1060].astype(np.int16)
            blue,green,red=cv2.split(s)
            for raw,col in [(red-np.maximum(green,blue),[12,19,255]),(blue-red,[255,88,9])]:
                mask=np.uint8((raw>38)*255)
                count,_,boxes,centroids=cv2.connectedComponentsWithStats(mask)
                for k in range(1,count):
                    x,y,w,h,area=boxes[k]
                    if not (6<=area<=250 and w>=1.55*h and h<=10 and w>4):continue
                    cx,cy=map(round,centroids[k]);cx+=20;cy+=650
                    if 365<cx<725 and cy>850:continue
                    y0,y1=cy-130,cy+131;x0,x1=max(0,cx-160),min(1080,cx+161)
                    yy,xx=np.ogrid[y0-cy:y1-cy,x0-cx:x1-cx]
                    halo=.36*np.exp(-((xx/72)**2+(yy/48)**2))+.72*np.exp(-((xx/26)**2+(yy/9)**2))
                    roi=p[y0:y1,x0:x1]
                    cv2.add(roi,np.uint8(np.clip(halo[:,:,None]*col*phase*min(area/24,1),0,255)),dst=roi)
        process.stdin.write(p.tobytes());j+=1
    cap.release();process.stdin.close()
    assert process.wait()==0 and j==frame(54)-frame(44)
if __name__=='__main__' and sys.argv[1]=='lights':wet_lights()
if __name__=='__main__' and sys.argv[1]=='braking':
    run=run2
    testcams('slip','n-jump',[(.62,1.51,'front angle=-13,-4 far=8 high=2.2,3.8 lens=33 aim=0.1,-0.5'),(.62,1.51,'quarter on=first angle=197,187 far=6.9 high=2.1,3.7 lens=32 aim=0.41,2.4'),(1.51,1.97,'front angle=-14,-35 far=7 high=-1.2,-2.35 lens=34 aim=0.1,0'),(1.97,2.61,'side angle=-60,-79 far=6.9 high=-2.3,-0.15 lens=32 aim=0.1,0'),(2.545,3.08,'quarter on=first angle=192,200 far=7.6 high=1.0,2.2 lens=32 aim=0.1,0.9')],stops)
    testcams('drift','snowline',[(3.05,8.35,'front angle=-4,6 far=9.6 high=2.5 lens=35 loose=1 aim=0.3,0'),(3.05,8.35,'front angle=4,0 far=10 high=2.5 lens=36 aim=0.3,0'),(8.35,13.2,'front on=first angle=10,-3 far=14 high=2.4 lens=31 aim=0.3,5')],patrol,marks=(.04,.23,.42,.6,.75,.9))
def animation_audit():
    from paths import GAME
    from collections import Counter
    import re
    for name in ['character_global.fchunk','character_globalsplit.fchunk','cutscenes.sp','Challenges.sp']:
        b=(GAME/'Install'/name).read_bytes()
        starts=set()
        for off in range(0,16,4):
            n=(len(b)-off)//16-6
            def col(dtype,delta):return np.ndarray((n,),dtype,b,off+delta,(16,))
            count=col('<u2',58);seconds=col('<f4',36);size=col('<u4',52)
            valid=(count>0)&(count<=64)&(seconds>.001)&(seconds<600)&(size>=104)&(size<len(b))
            for j in np.flatnonzero(valid):
                i=int(j)*16+off; end=i+int(size[j]);p=i+80+b[i+62]*8
                if end>len(b):continue
                for _ in range(int(count[j])):
                    if p+24>end:break
                    q,r,u,_,pt,qs,qt,ps=struct.unpack_from('<4H4I',b,p)
                    d=24+((6*q+3)&~3)+6*((r+3)&~3)+((q+r+3)&~3)
                    if u or max(pt+r,qt+q,qs+q*6,ps+r*6)>d:break
                    p+=d
                else:
                    if p==end:starts.add(i)
        print(name,len(starts),Counter(struct.unpack_from('<H',b,j+58)[0] for j in starts))
        if name=='cutscenes.sp':
            import ast
            forms=ast.literal_eval(next(l for l in (E/'src/cutscene.rs').read_text().splitlines() if l.startswith('const TRACKS')).split(' = ')[1].replace('&','').strip(';'))
            seen=Counter(); found=[]
            for mark in re.finditer(b'CTSN',b):
                scene,_,n=struct.unpack_from('<IfI',b,mark.start()+4)
                p=mark.start()+16;people=[]
                for _ in range(n):
                    kind,who,l=struct.unpack_from('<3I',b,p);p+=12+4*l
                    seen[kind]+=1
                    for chan,w in enumerate(forms[kind]):
                        m=struct.unpack_from('<I',b,p)[0];p+=4
                        if kind in (12,15) and chan==1 and w>=2:
                            for q in range(m):
                                t,_,k,idx=struct.unpack_from('<fIiI',b,p+q*(8+4*w))
                                if k==-1:people.append((who,t,idx))
                        p+=m*(8+4*w)
                for who,t,idx in people:
                    clip=b[p+4+idx:p+4+idx+110].split(b'\0')[0]
                    if re.search(rb'(?i)outofcar|grabdoor|carenter|enter_car|exit_car|get_in',clip):found.append((scene,who,round(t,1),clip.decode(errors='replace')))
            print('Scenes',b.count(b'CTSN'),'rider and foot tracks',seen[12],seen[15],found[:16])
if __name__=='__main__' and sys.argv[1]=='audit':animation_audit()
def cut_notes():
    reasons=[
    'The same camera holds on the same roof across the loop. The caption returns with the beat.',
    'The wingbeat leads down to the street. The camera now stays with the driver for the whole entry.',
    'The door has latched. The rear wheel picks up the movement as the motor catches.',
    'Follow the tyre smoke back to the patrol car and its first flash.',
    'The police close-up opens to the Challenger ahead on the same slope at drive time 3.05.',
    'Same downhill path at 8.35. The storm has moved through before the camera moves closer.',
    'Keep the grille centred at 13.20. Both police cars continue through rain into night.',
    'Stay ahead of the same car at 18.05 as the slide starts. The snow crosses before the cut.',
    'A short horizontal blur bridges two roads and matches the approaching grille. This is a location change.',
    'Look past the braking units up the ramp, continuing the same drive at 0.62.',
    'The low front view catches the wheels leaving the transporter at 1.51. The head-on ramp view is the axis.',
    'Track the car from the same side at 1.97. Keep the wheels moving until ground contact.',
    'After tyre contact, look past the brake lights. Both units stay back as the transporter recedes.',
    'A second whip from stopped police to the departing Challenger reveals the bridge tower.',
    'Continue the bridge drive at 7.44 and pull back for the sign.',
    'The skyline leads to the rooftop and back to the first camera.']
    text=['Chase TikTok | Draft 2 | 60 fps','Edit points in seconds. Six frames checked per join, including the loop.','']
    for n,((i,j,*_),why) in enumerate(zip(list2(),reasons),1):
        text.append(f'{n:02}  {frame(i)/60:05.2f} - {frame(j)/60:05.2f}  {why}')
    text+=['','Review at 0.25 s intervals','Pass one',
        '00.00 Roof too wide. Tightened the lens around the bird.',
        '08.72 Patrol buried in tyre smoke. Moved the camera and delayed the police reveal.',
        '18.57 Empty middle stretch. Added the approaching silver car on its own track.',
        '40.65 Cut away too early. Included suspension compression and held the stopped units.',
        '45.00 Sign over the roof. Reduced the stack and retained the fan credit.',
        '', 'Pass two',
        '13.25 The spinning camera lost the patrol. Its path now follows the line between the three cars.',
        '18.73 Oncoming traffic passed the patrol too closely. Gave the first unit room.',
        '21.28 Brightness stepped at the cut. The night grade now changes across the weather sweep.',
        '31.45 Sudden change of street. Added a short horizontal blur with a sound cue, repeated at 42.58.',
        '40.65 First contact preceded the drum. Moved contact to the last few frames before the cut and checked the loop lens.']
    (OUT/'cuts2.txt').write_text('\n'.join(text)+'\n')

def chase_lens():
    # Keep the first cruiser on the line of sight during the pendulum drift.
    def track(n):
        with (D/'takes'/(n+'.take')).open('rb') as f:
            count=int(f.readline().split()[4]);rows=[]
            for _ in range(count):
                v=np.frombuffer(f.read(4*int.from_bytes(f.read(4),'little')),'<f4')
                rows.append(v[1:7:2]*64+v[2:7:2])
            return np.array(rows)
    from scipy.ndimage import gaussian_filter1d
    lead=track('snowline')
    behind=track('patrol0')*.7+track('patrol1')*.3
    way=gaussian_filter1d(lead-behind,8,axis=0)
    way/=np.linalg.norm(way,axis=1)[:,None]
    cams=lead+way*9.5+np.array([0,2.52,0])
    look=lead+np.array([0,.45,0])-cams
    yaw=np.unwrap(np.arctan2(look[:,0],look[:,2]))
    pitch=np.arcsin(look[:,1]/np.linalg.norm(look,axis=1))
    return 'free'+''.join('\nkey '+' '.join(f'{v:.6f}' for v in [j/60,*cams[j],yaw[j],pitch[j],36]) for j in range(183,502,3))
if __name__=='__main__' and sys.argv[1]=='follow':
    row=list(list2())[4];cfg=recipe2(row,True)
    p=W/'follow.film';p.write_text(cfg)
    run2('--film',p,'--out',W/'follow','--still',','.join(str(q*.24) for q in range(23)),'--draft')
    tile(D/'follow.jpg',[W/f'follow-{j}.png' for j in range(1,24)],6,135)
if __name__=='__main__':
    if sys.argv[1] in ('scout2','record2'):record2(sys.argv[1]=='scout2')
    if sys.argv[1]=='assemble':assembly()
    if sys.argv[1]=='notes':cut_notes()

Z=D/'three'
Z.mkdir(exist_ok=True)
def rows3():
    rows=dict(enumerate(list2(),1))
    close='-260.4 86.47 177.94 0.78 -0.07 16'
    for k,c in {1:f'free\nkey 11.61 {close}\nkey 12.59 {close}\nkey 13.42 -260.4 86.47 177.94 0.75 0.39 35',
        2:'side angle=108,87 far=5.1 high=0.46 lens=61 on=ride aim=0.33,-0.65',
        7:'quarter angle=176,186 far=17 high=4.2 lens=33 aim=0.3,-4',
        8:'front angle=8,0 far=8.3 high=1.6 lens=35 aim=0.3,0',
        9:'front angle=16,8 far=8.4 high=0.47 lens=32 aim=0.15,0',
        16:f'free\nkey 9.7 -260.4 86.47 177.94 0.82 -0.06 20\nkey 11.61 {close}'}.items():rows[k]=(*rows[k][:-1],c)
    rows[14]=(88,96,'sf-bridge','day','',7,10.87,'quarter angle=191,204 far=6.9,11 high=0.57,1.9 lens=39 aim=0.22,0')
    del rows[15]
    return rows
def shoot3(k,cfg,marks=None):
    p=Z/f'{k}.film';out=Z/f'{k}.mp4'
    if marks is None and p.exists() and p.read_text()==cfg and out.exists() and out.stat().st_mtime>p.stat().st_mtime:return
    print(k,flush=True);p.write_text(cfg)
    if marks is None:run2('--film',p,'--out',out)
    else:
        run2('--film',p,'--out',Z/str(k),'--still',','.join(map(str,marks)),'--draft')
        tile(Z/f'{k}.jpg',[Z/f'{k}-{j+1}.png' for j in range(len(marks))],min(6,len(marks)),154)
if __name__=='__main__' and sys.argv[1] in ('try3','take3'):
    for k in map(int,sys.argv[2:]):
        row=rows3()[k];preview=sys.argv[1]=='try3'
        shoot3(('try' if preview else 'take')+str(k),recipe2(row),[dur(*row[:2])*q for q in [.01,.23,.38,.55,.72,.95]] if preview else None)

