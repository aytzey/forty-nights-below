"""Draws four hexes broken into slabs, dark cracks with light in the depth: python3 cracks.py out/props/cracks.png"""
import sys, numpy as np
from PIL import Image, ImageFilter
from scipy import ndimage
S=3; W,H=308,236; sheet=Image.new('RGBA',(W*4,H)); yy,xx=np.mgrid[0:H*S,0:W*S]/float(S)
blur=lambda m,k:ndimage.gaussian_filter(m,k*S)
for n in range(4):
    r=np.random.default_rng(7+n); noise=lambda k,a:(lambda z:z/abs(z).max()*a)(ndimage.gaussian_filter(r.normal(size=(H*S,W*S)),k*S))
    x,y=xx+noise(5,9)+noise(1.6,2.2),(yy+noise(5,7)+noise(1.6,1.8))/.77
    a=r.uniform(0,6.28); pts=[(W/2+r.uniform(-16,16),H/2/.77+r.uniform(-12,12))]+[(W/2+np.cos(a+i*2.094/1.+r.uniform(-.3,.3))*r.uniform(70,96),H/2/.77+np.sin(a+i*2.094+r.uniform(-.3,.3))*r.uniform(70,96)) for i in range(3)]+[(W/2+np.cos(a+1.05+i*2.094+r.uniform(-.3,.3))*r.uniform(112,140),H/2/.77+np.sin(a+1.05+i*2.094+r.uniform(-.3,.3))*r.uniform(112,140)) for i in range(3)]
    d=np.sort(np.stack([np.hypot(x-px,y-py) for px,py in pts]),0); gap=d[1]-d[0]
    u=(xx-W/2)/(W/2); v=(yy-H/2)/(H/2); edge=np.maximum(abs(u),abs(u)*.5+abs(v)); fade=np.clip((.99-edge)/.04,0,1)
    wide=4.2+noise(16,2.6); m=np.clip((wide-gap)/1.4+.5,0,1)*fade; lit=np.clip((wide+3.4-gap)/1.6+.5,0,1)*fade; glow=np.clip(blur(m,8)*1.3,0,.5)*fade
    # The upper lip of each slab catches the light, the lower one lies in shade.
    lip=np.clip(ndimage.shift(lit,(-1.4*S,0))-lit,0,1)*fade
    c=np.zeros((H*S,W*S,3)); c[...]=(255,122,30); c=c*(1-lit[...,None])+np.array((226,142,64))*lit[...,None]; c=c*(1-m[...,None])+np.array((12,5,4))*m[...,None]
    al=np.maximum(np.maximum(lit*.95,m),np.maximum(glow,lip*.3)); im=Image.fromarray(np.dstack([c,al*255]).clip(0,255).astype(np.uint8)).resize((W,H),Image.LANCZOS); sheet.paste(im,(n*W,0))
sheet.save(sys.argv[1],optimize=True)
b=Image.new('RGB',sheet.size,(62,56,78)); b.paste(sheet,(0,0),sheet); b.save('/tmp/claude-1000/dipkok-work/shots/fights-cut.png')
