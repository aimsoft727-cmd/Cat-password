#!/usr/bin/env python3
"""Render our original Cat brand mark into platform icon assets using Pillow."""
from pathlib import Path
from PIL import Image, ImageDraw
r=Path(__file__).resolve().parents[1]/"src-tauri/icons"
S=4
im=Image.new("RGBA",(512*S,512*S));d=ImageDraw.Draw(im)
def box(coords):return tuple(round(i*S) for i in coords)
d.rounded_rectangle(box((18,18,494,494)),radius=120*S,fill="#17243f")
d.rounded_rectangle(box((23,23,489,489)),radius=116*S,outline="#344664",width=3*S)
def point(t):return (round((76+t[0]*11.25)*S),round((76+t[1]*11.25)*S))
def cubic(p0,p1,p2,p3):
 return [tuple((1-t)**3*p0[j]+3*(1-t)**2*t*p1[j]+3*(1-t)*t*t*p2[j]+t**3*p3[j] for j in (0,1)) for t in [i/30 for i in range(1,31)]]
line=[(5.5,14.5),(5.5,6),(13,11),(19,11),(26.5,6),(26.5,14.5)]
line+=cubic(line[-1],(27.7,20.2),(24,26.2),(16,26.5))
line+=cubic(line[-1],(8,26.2),(4.3,20.2),(5.5,14.5))
w=round(2.1*11.25*S)
d.line([point(p) for p in line],fill="#f1f5ff",width=w,joint="curve")
for p in line[:6]:
 x,y=point(p);d.ellipse((x-w//2,y-w//2,x+w//2,y+w//2),fill="#f1f5ff")
for a,b in [((10,16.8),(12.1,16.8)),((19.9,16.8),(22,16.8))]:
 w2=round(2.2*11.25*S);d.line([point(a),point(b)],fill="#f1f5ff",width=w2)
 for pt in [a,b]:
  x,y=point(pt);d.ellipse((x-w2//2,y-w2//2,x+w2//2,y+w2//2),fill="#f1f5ff")
a=point((14,19));b=point((18,23));d.ellipse((*a,*b),fill="#a5bdff")
d.polygon([point(q) for q in [(15.1,22.4),(16.9,22.4),(17.3,24.8),(14.7,24.8)]],fill="#a5bdff")
for n,name in [(32,"32x32.png"),(128,"128x128.png"),(256,"128x128@2x.png"),(512,"icon.png")]:
 im.resize((n,n),Image.Resampling.LANCZOS).save(r/name)
im.resize((512,512),Image.Resampling.LANCZOS).save(r/"icon.icns",sizes=[(16,16),(32,32),(64,64),(128,128),(256,256),(512,512)])
