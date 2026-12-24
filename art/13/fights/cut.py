"""Cuts the paintings of the fights lab into game files under out/ : python3 cut.py   (figures with poses go through tools/cut.py)"""
import os, subprocess, numpy as np
from PIL import Image, ImageFilter
from scipy import ndimage
R,O='raw/','out/'
LAB=os.path.abspath('../../labs/fights')
def save(im,n): os.makedirs(os.path.dirname(O+n),exist_ok=True); im.save(O+n,optimize=True); print(n,im.size)
def bleed(im):
    a=np.array(im.convert('RGBA')); a[a[...,3]<10]=0; i=ndimage.distance_transform_edt(a[...,3]<8,return_distances=False,return_indices=True); a[...,:3]=a[i[0],i[1],:3]; return Image.fromarray(a)
for k in ['wind','herd','edge','sleeper','packs','burrow','duel']:
    save(Image.open(f'{R}scene-{k}.png').convert('RGB').resize((768,512),Image.LANCZOS),f'icons/scene-{k}.png')
im=Image.open(R+'burrow.png').convert('RGBA'); w=round(im.width*.63)
for x0,x1,n,wide in [(0,w,'burrow',420),(w,im.width,'burrow-shut',300)]:
    p=im.crop((x0,0,x1,im.height)); b=Image.fromarray((np.array(p)[...,3]>30).astype(np.uint8)*255).getbbox(); p=p.crop(b); save(bleed(p.resize((wide,round(p.height*wide/p.width)),Image.LANCZOS)),f'props/{n}.png')
# a pit is a fill and six rims, like every hole in the kit (yapim-11/art-lab/cutkit.py)
im=Image.open(R+'pits.png').convert('RGBA'); a=np.array(im)
for nm,left in [('frost-pit',True),('grotto-pit',False)]:
    off=0 if left else im.width//2; sub=a[:,off:off+im.width//2]; ys,xs=np.nonzero(sub[...,3]>60)
    p=im.crop((off+xs.min(),ys.min(),off+xs.max()+1,ys.max()+1)).resize((378,291),Image.LANCZOS); W,H=p.size; y,x=np.mgrid[0:H,0:W]; u=(x+.5)/W-.5; v=((y+.5)/H-.5)*2/3**.5
    ang=np.degrees(np.arctan2(v,u)); edge=np.max([abs(np.cos(k*np.pi/3)*u+np.sin(k*np.pi/3)*v) for k in range(3)],0); q=np.array(p).astype(float)
    core=np.pad(np.asarray(p.crop((int(W*.24),int(H*.40),int(W*.76),int(H*.84))).resize((W,H),Image.BICUBIC).filter(ImageFilter.GaussianBlur(1)).convert('RGB')).astype(float),((H,H),(W,W),(0,0)),'reflect')
    f=np.zeros((H,W,4)); tot=0
    for ty in (-1,0,1):
        for tx in (-1,-.5,0,.5,1):
            if (tx*2)%2!=abs(ty): continue
            U,V=u-tx,v-ty*.75*2/3**.5; E=np.max([abs(np.cos(k*np.pi/3)*U+np.sin(k*np.pi/3)*V) for k in range(3)],0); wt=np.clip((.60-E)/.20,0,1)**2
            f[...,:3]+=core[(y-round(ty*.75*H)+H).astype(int),(x-round(tx*W)+W).astype(int)]*wt[...,None]; tot=tot+wt
    f[...,:3]/=tot[...,None]; f[...,3]=255*np.clip((.512-edge)/.012,0,1)
    out=Image.new('RGBA',(W*7,H)); out.paste(Image.fromarray(f.clip(0,255).astype(np.uint8)),(0,0))
    for d in range(6):
        dd=abs((ang-d*60+180)%360-180); t=q.copy(); t[...,3]*=np.clip((33-dd)/6,0,1)*np.clip((edge-.17)/.12,0,1); out.paste(Image.fromarray(t.clip(0,255).astype(np.uint8)),(W*(d+1),0))
    save(out,f'kit/{nm}.png')
os.makedirs(O+'props',exist_ok=True)
for n in ['sleeper','herd']:
    if os.path.exists(R+n+'.png'): print(subprocess.run(['python3',LAB+'/tools/cut.py',R+n+'.png',O+f'props/{n}.png','--grid','2x2','--cell','640x512','--fill',{'sleeper':'.62','herd':'.8'}[n]],capture_output=True,text=True))
