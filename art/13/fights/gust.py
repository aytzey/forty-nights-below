"""Draws the ribbons of the wind: python3 gust.py out/props/gust.png"""
import sys, numpy as np
from PIL import Image, ImageFilter
S=3; W,H=768*S,224*S
im=np.zeros((H,W),np.float32); yy,xx=np.mgrid[0:H,0:W]
def dab(x,y,r,a):
    x0,x1,y0,y1=int(max(0,x-r)),int(min(W,x+r+1)),int(max(0,y-r)),int(min(H,y+r+1))
    d=np.hypot(xx[y0:y1,x0:x1]-x,yy[y0:y1,x0:x1]-y)
    im[y0:y1,x0:x1]=np.maximum(im[y0:y1,x0:x1],a*np.clip((r-d)/2.5,0,1))
def strand(x0,x1,y,amp,wide,turn,a):
    n=1400; pts=[]
    for i in range(n):
        k=i/n; x=x0+(x1-x0)*k; pts.append((x,y+amp*np.sin(k*np.pi*1.5)))
    if turn: # the end rolls up like a wave
        cx,cy=pts[-1][0],pts[-1][1]-turn
        for i in range(900):
            t=np.pi/2-i/900*np.pi*1.75; r=turn*(1-.62*i/900); pts.append((cx+r*np.cos(t),cy+r*np.sin(t)))
    m=len(pts)
    for i,(x,yv) in enumerate(pts):
        k=i/m; dab(x*S,yv*S,max(.4,wide*S*np.sin(np.pi*k**.8)**.8),a*min(1,k*5))
strand(20,610,150,16,5.2,46,1.)
strand(110,560,186,12,3.4,0,.75)
strand(60,470,112,14,3.,0,.6)
strand(330,720,196,8,2.2,0,.5)
a=Image.fromarray((im*255).astype(np.uint8)).resize((768,224),Image.LANCZOS)
soft=a.filter(ImageFilter.GaussianBlur(7)); A=np.maximum(np.asarray(a).astype(float),np.asarray(soft)*.55)
o=np.zeros((224,768,4),np.uint8); o[...,:3]=255; o[...,3]=A.clip(0,255); Image.fromarray(o).save(sys.argv[1],optimize=True)
b=Image.new('RGB',(768,224),(30,60,60)); b.paste(Image.fromarray(o),(0,0),Image.fromarray(o)); b.save('/tmp/claude-1000/dipkok-work/shots/fights-cut.png')
