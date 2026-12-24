"""Cuts the paintings of the beasts lab: python3 cut.py <assets folder>. Writes a new file and moves it over the name."""
import os, sys, numpy as np
from PIL import Image
from scipy import ndimage
A=sys.argv[1]
def save(im,name):
    p=f'{A}/{name}'; im.save(p+'.new',format='PNG',optimize=True); os.replace(p+'.new',p); print(name,im.size)
def bleed(im):
    a=np.array(im.convert('RGBA')); a[a[...,3]<10]=0; i=ndimage.distance_transform_edt(a[...,3]<8,return_distances=False,return_indices=True); a[...,:3]=a[i[0],i[1],:3]; return Image.fromarray(a)
def trim(a):
    ys,xs=np.nonzero(a[...,3]>10); return a[ys.min():ys.max()+1,xs.min():xs.max()+1]
def small(a,wide):
    p=bleed(Image.fromarray(trim(a))); k=wide/max(p.size); return p.resize((round(p.width*k),round(p.height*k)),Image.LANCZOS)
for n in ['life','stones']: save(Image.open(f'{n}.png').convert('RGB'),f'fields/{n}.png')
m=np.array(Image.open('marks.png').convert('RGBA')); h,w=m.shape[0]//2,m.shape[1]//3
for k,(n,wide) in enumerate([('heart',128),('heart-off',128),('heart-broken',128),('scar',192),('hand',224),('bubble',384)]):
    c=m[k//3*h:(k//3+1)*h,k%3*w:(k%3+1)*w].copy()
    if n=='heart-off': c[...,:3]=np.clip(c[...,:3]*1.5,0,255)  # it must show on dark plates
    save(small(c,wide),f'ui/{n}.png')
if os.path.exists('stone.png'): save(small(np.array(Image.open('stone.png').convert('RGBA')),512),'props/stone.png')
