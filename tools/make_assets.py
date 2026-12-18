#!/usr/bin/env python3
"""Generate print.png and demo.gif with PIL (dark UI, agent palette)."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
PAL="#fbbf24"; TITLE="School Rights Planner"; N="1543"; SCORE=54
def rgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
def font(s,bold=False):
 for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
  if os.path.exists(p): return ImageFont.truetype(p,s)
 return ImageFont.load_default()
def frame(progress=1.0):
 im=Image.new("RGB",(1200,750),(11,15,23)); d=ImageDraw.Draw(im,"RGBA"); pal=rgb(PAL)
 d.ellipse([850,-220,1350,280],fill=pal+(46,))
 d.rounded_rectangle([50,50,1150,250],28,fill=(255,255,255,18),outline=(255,255,255,45),width=2)
 d.text((85,80),"ARA "+N+"  ·  EN | PT | ES",font=font(26,True),fill=pal)
 d.text((85,125),TITLE[:44],font=font(46,True),fill=(238,242,247))
 d.text((85,190),"Local only · 127.0.0.1 · trilingual",font=font(26),fill=(203,213,225))
 for i in range(3):
  x=50+i*375; d.rounded_rectangle([x,290,x+350,660],24,fill=(255,255,255,14),outline=(255,255,255,38),width=2)
 d.text((85,325),str(round(SCORE*progress)),font=font(110,True),fill=pal)
 d.text((90,455),"score / 100",font=font(28),fill=(203,213,225))
 labels=["health","rights","evidence","next step"]
 for i,lab in enumerate(labels):
  y=340+i*72; d.text((455,y),lab,font=font(24),fill=(226,232,240))
  d.rounded_rectangle([455,y+34,745,y+50],8,fill=(255,255,255,30))
  d.rounded_rectangle([455,y+34,455+int((120+i*42)*progress),y+50],8,fill=pal+(255,))
 for i in range(4):
  y=335+i*78; d.ellipse([835,y,865,y+30],fill=pal+(255,)); d.rounded_rectangle([885,y+4,1105,y+24],10,fill=(255,255,255,55))
 return im
def main():
 os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
 frame(1.0).save(os.path.join(ROOT,"assets","print.png"))
 frames=[frame((i+1)/12) for i in range(12)]
 frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=180,loop=0)
if __name__=="__main__": main()
