#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import os, math
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACCENT="#34d399"; ACCENT2="#0ea5a4"; HERO="veins"; TITLE="ARA 2095 · Self Healing Materials Lab"
def font(s,b=False):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if b else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p,s) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def frame(t=0.0):
    W,H=1200,750; img=Image.new("RGB",(W,H),(7,12,22)); d=ImageDraw.Draw(img,"RGBA")
    for y in range(H): d.line([(0,y),(W,y)],fill=(7+8*y//H,12+14*y//H,22+20*y//H))
    d.ellipse([-160,-200,420,320],fill=hx(ACCENT)+(48,)); d.ellipse([820,430,1360,900],fill=hx(ACCENT2)+(40,))
    d.rounded_rectangle([48,34,780,92],28,fill=(255,255,255,16),outline=(255,255,255,45))
    d.text((72,48),TITLE,font=font(25,True),fill=(238,248,255))
    for i,lab in enumerate(["EN","PT","ES"]):
        x=930+i*72; d.rounded_rectangle([x,34,x+60,92],28,fill=hx(ACCENT) if i==0 else (255,255,255,20))
        d.text((x+15,50),lab,font=font(20,True),fill=(5,16,22) if i==0 else (220,240,250))
    d.rounded_rectangle([48,128,760,690],32,fill=(255,255,255,14),outline=(255,255,255,48),width=2)
    if HERO=="veins":
        pts=[(120,600),(300,430),(430,520),(650,240)]
        d.line(pts,fill=(226,232,240,230),width=14,joint="curve")
        for i,(x,y) in enumerate(pts):
            for ang in (-0.9,-0.3,0.5,1.1):
                L=60+70*t; d.line([(x,y),(x+L*math.cos(ang+i),y+L*math.sin(ang+i))],fill=hx(ACCENT)+(220,),width=6)
            d.ellipse([x-14,y-14,x+14,y+14],fill=hx(ACCENT))
        d.text((90,160),"crack → healing veins",font=font(34,True),fill=(240,255,248))
    elif HERO=="tiles":
        for r in range(6):
            for c in range(9):
                on=(r==2 or c in (1,7) or (r==4 and 2<c<7))
                lift=math.sin(t*6.28+(r+c)*0.7)*6 if on else 0
                x,y=110+c*70,220+r*70+lift
                d.rounded_rectangle([x,y,x+56,y+56],14,fill=hx(ACCENT)+(235,) if on else (51,65,85,160))
        d.text((90,160),"tiles morph: bridge",font=font(34,True),fill=(255,244,230))
    else:
        d.rounded_rectangle([90,300,720,500],100,fill=hx(ACCENT)+(38,),outline=hx(ACCENT)+(180,),width=3)
        for i in range(26):
            x=110+((i*97+int(t*260))%580); y=340+((i*53)%120)
            d.ellipse([x,y,x+18,y+18],fill=(244,114,182,190))
        x=180+t*420; y=400+math.sin(t*12)*36
        d.ellipse([x-34,y-34,x+34,y+34],fill=hx(ACCENT)); d.ellipse([x-10,y-12,x+14,y+12],fill=(255,255,255))
        d.line([(x-30,y+22),(x-78,y+52+math.sin(t*20)*14)],fill=hx(ACCENT2),width=9)
        d.line([(x+30,y+22),(x+78,y+52-math.sin(t*20)*14)],fill=hx(ACCENT2),width=9)
        d.text((90,160),"bloodstream swimmer",font=font(34,True),fill=(230,248,255))
    labels=[("score","88"),("demo","4"),("local","127.0.0.1")]
    for i,(k,v) in enumerate(labels):
        y=150+i*170; d.rounded_rectangle([800,y,1152,y+140],28,fill=(255,255,255,16),outline=(255,255,255,45))
        d.text((832,y+22),k,font=font(22),fill=(180,205,225)); d.text((832,y+56),v,font=font(46,True),fill=hx(ACCENT))
    return img
os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
frame(0.55).save(os.path.join(ROOT,"assets","print.png"))
frames=[frame(i/17) for i in range(18)]
frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=110,loop=0)
print("assets ok")
