#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, deterministic)."""
import pathlib
from PIL import Image, ImageDraw
ROOT=pathlib.Path(__file__).resolve().parent.parent
ACCENT="#38bdf8"; TITLE="Measurement and Units Lab"; N="1643"; LAYOUT="ruler"
def rgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
def frame(score,step):
    im=Image.new("RGB",(1200,675),(7,11,18)); d=ImageDraw.Draw(im,"RGBA"); ac=rgb(ACCENT)
    d.ellipse((-200,-220,520,300),fill=ac+(46,)); d.ellipse((820,-180,1400,320),fill=(29,78,216,52))
    d.rounded_rectangle((48,42,300,84),21,outline=ac,width=2); d.text((70,54),f"ARA {N}  ·  127.0.0.1",fill=ac)
    d.text((48,110),TITLE,fill=(238,244,255))
    d.rounded_rectangle((48,160,1152,400),28,fill=(255,255,255,18),outline=(255,255,255,50),width=2)
    if LAYOUT=="diamond":
        for i,c in enumerate([(56,189,248),(248,113,113),(250,204,21),(226,232,240)]):
            x=430+i*95; d.polygon([(x,205),(x+52,272),(x,339),(x-52,272)],fill=c)
    elif LAYOUT=="flow":
        for i,s in enumerate(["?","H","exp","data","ok"]):
            x=300+i*135; d.rounded_rectangle((x,225,x+92,317),20,outline=ac,width=4); d.text((x+34,262),s,fill=(238,244,255))
            if i<4: d.text((x+102,262),"->",fill=ac)
    elif LAYOUT=="ruler":
        for i in range(28):
            x=250+i*26; h=40+(i%5)*24; d.rounded_rectangle((x,350-h,x+12,350),5,fill=ac)
        d.text((470,362),"mm   cm   m   km",fill=(203,213,225))
    elif LAYOUT=="lens":
        d.ellipse((430,185,760,385),outline=ac,width=8); d.text((500,262),"12.30",fill=(238,244,255)); d.text((800,262),"0.00450",fill=(203,213,225))
    else:
        pts=[(250+i*7,350-190*2.718**(-((i-50)/22)**2)) for i in range(101)]
        d.line(pts,fill=ac,width=6); d.line((600,160,600,350),fill=ac,width=2)
    d.text((48,438),"Score",fill=(174,189,210)); d.text((48,468),str(score),fill=ac)
    d.rounded_rectangle((300,500,1152,532),16,fill=(255,255,255,26))
    d.rounded_rectangle((300,500,300+int(852*step/11),532),16,fill=ac)
    for i in range(4):
        x=300+i*218; d.rounded_rectangle((x,562,x+196,632),18,fill=(255,255,255,18),outline=(255,255,255,44))
    d.text((48,640),"EN · PT · ES   |   local & private   |   zero dependencies",fill=(147,165,189))
    return im
def main():
    assets=ROOT/"assets"; assets.mkdir(exist_ok=True)
    frame(83,11).save(assets/"print.png")
    frames=[frame(round(83*i/11),i) for i in range(12)]
    frames[0].save(assets/"demo.gif",save_all=True,append_images=frames[1:],duration=140,loop=0)
if __name__=="__main__": main()
