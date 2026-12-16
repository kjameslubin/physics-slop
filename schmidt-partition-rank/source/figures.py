"""Regenerate the two vector figures using ReportLab 4."""
from reportlab.pdfgen import canvas
from reportlab.lib.colors import HexColor
from math import hypot

ink="#142D43"
blue="#036D72"
rust="#A34322"
quiet="#41586D"
mist="#EDF5F5"

def text(x,y,s,col=ink,size=10,b=False):
    c.setFillColor(HexColor(col))
    c.setFont("Helvetica-Bold" if b else "Helvetica",size)
    c.drawCentredString(x,y,s)

def line(p,q,col=blue,w=1.8):
    c.setStrokeColor(HexColor(col))
    c.setLineWidth(w)
    c.line(*p,*q)

def node(p,s,col=ink):
    c.setFillColor(HexColor(col))
    c.circle(*p,10,stroke=0,fill=1)
    text(p[0],p[1]-3,s,"#FFFFFF",9,True)

def panel(x,w,h,s):
    c.setFillColor(HexColor(mist))
    c.roundRect(x+2,3,w-4,h-6,7,fill=1,stroke=0)
    text(x+w/2,h-21,s,ink,10,True)

c=canvas.Canvas("swapping.pdf",pagesize=(492,162),invariant=1)
c.setTitle("From four quadrants to three entangled bundles")
for idx,s in enumerate(["1    Square lattice", "2    Boundary pairs", "3    After the measurement"]):
    panel(idx*164,164,162,s)
for ix in range(6):
    for iy in range(6):
        x=42+ix*16
        y=41+iy*16
        if ix<5:
            line((x,y),(x+16,y),rust if ix==2 else "#92ACB5",2.7 if ix==2 else 1.3)
        if iy<5:
            line((x,y),(x,y+16),rust if iy==2 else "#92ACB5",2.7 if iy==2 else 1.3)
        c.setFillColor(HexColor(ink))
        c.circle(x,y,2.05,stroke=0,fill=1)
for ix in range(6):
    for iy in range(6):
        c.setFillColor(HexColor(ink))
        c.circle(42+ix*16,41+iy*16,2.15,stroke=0,fill=1)
c.setDash(2,3)
line((82,32),(82,130),blue,.9)
line((33,81),(131,81),blue,.9)
c.setDash()
for p,s in zip([(26,115),(138,115),(26,42),(138,42)],"ABCD"):
    text(*p,s,blue,10,True)
for idx in [1,2]:
    x=idx*164+82
    pts=[(x-36,117),(x+36,117),(x-36,46),(x+36,46)]
    for i,j in ([(0,1),(0,2),(1,3),(2,3)] if idx==1 else [(0,1),(0,2),(1,2)]):
        a,b=pts[i],pts[j]
        dx,dy=b[0]-a[0],b[1]-a[1]
        norm=hypot(dx,dy)
        for u in (-3.5,0,3.5):
            offset=(u*dy/norm,-u*dx/norm)
            line((a[0]+offset[0],a[1]+offset[1]),(b[0]+offset[0],b[1]+offset[1]),
                 rust if i+j==3 and idx==2 else blue,1.5)
    for j,p in enumerate(pts):
        if j!=3 or idx==1: node(p,"ABCD"[j],rust if j==3 else ink)
    if idx==2:
        text(x+30,65,"new link",rust,9,True)
        text(x+30,51,"B to C",rust,9)
for i,s in enumerate(["Keep the middle bonds","Measure D in a Bell basis","Every register has two links"]):
    text(i*164+82,14,s,quiet,9)
c.showPage()
c.save()

c=canvas.Canvas("cuts.pdf",pagesize=(492,115),invariant=1)
c.setTitle("All three balanced divisions of four registers")
for i,(title,groups) in enumerate([
    ("AB | CD", [(0,1),(2,3)]),
    ("AC | BD", [(0,2),(1,3)]),
    ("AD | BC", [(0,3),(1,2)])]):
    panel(i*164,164,115,title)
    x=82+i*164
    pts=[(x-34,71),(x+34,71),(x-34,27),(x+34,27)]
    for (j,k),col in zip(groups,[blue,rust]):
        line(pts[j],pts[k],"#FFFFFF",6)
        line(pts[j],pts[k],col,2.5)
        for h in (j,k): node(pts[h],"ABCD"[h],col)
c.showPage()
c.save()
