"""Draw the two theory figures and the companion rates plot with ReportLab 4."""
from pathlib import Path
from reportlab.pdfgen.canvas import Canvas
from reportlab.lib.colors import HexColor
import csv
import sys

here = Path(__file__).parent
ink, slate = "#142D43", "#41586D"
teal, rust = "#006E69", "#AA4224"
line, light, pale = "#C1D4D7", "#EFF4F5", "#708593"


def begin(name, height):
    c = Canvas(str(here/name), pagesize=(472, height), invariant=1)
    c.setTitle(name.split(".")[0].capitalize())
    c.setAuthor("Intelligence density")
    return c


def text(x, y, s, size=10, color=ink, align="center", bold=False):
    c.setFillColor(HexColor(color))
    c.setFont("Helvetica-Bold" if bold else "Helvetica",size)
    {"center": c.drawCentredString, "left": c.drawString, "right": c.drawRightString}[align](x,y,s)


def stroke(x, y, a, b, color=line, width=.6):
    c.setLineWidth(width)
    c.setStrokeColor(HexColor(color))
    c.line(x,y,a,b)


c = begin("swap.pdf",151)
for x0, perm, color, label in [(0,[0,1,2,3],teal,"Original"),(242,[0,3,2,1],rust,"Swapped")]:
    text(x0+7,136,label,12,color,"left",True)
    text(x0+220,136,"free column "+str(perm[-1]+1),10,color,"right")
    stroke(x0+6,129,x0+220,129)
    text(x0+197,115,"Head",9,slate,bold=True)
    for j in range(4):
        text(x0+25+41*j,115,"x"+str(j+1),9,slate,bold=True)
    for i in range(4):
        y=84-26*i
        text(x0+197,y+7,["1/4","1/3","1/2","1"][i],11,ink)
        for j in range(4):
            x=x0+6+41*j
            on = j==perm[i]
            free = on and i==3
            fill = color if free else ("#D9E5E9" if on else light)
            c.setFillColor(HexColor(fill))
            c.rect(x,y,38,23,stroke=0,fill=1)
            text(x+19,y+7,str(4-i) if on else "0",11,"#FFFFFF" if free else (ink if on else pale),bold=on)
c.save()

# On task A the weaker old margin is 0.4-u. The new margin is -3+4u+v.
# Only show the first quadrant, which contains the two training paths.
c = begin("margins.pdf", 179)
x0, y0, w, h = 24, 34, 231, 124
def point(u, v):
    return x0 + w*u, y0 + h*v/4


def region(vertices, fill):
    p = c.beginPath()
    p.moveTo(*point(*vertices[0]))
    for uv in vertices[1:]:
        p.lineTo(*point(*uv))
    p.close()
    c.setFillColor(HexColor(fill))
    c.drawPath(p, stroke=0, fill=1)


region([(0,3),(0,4),(.4,4),(.4,1.4)], "#BCE6DE")
region([(0,0),(1,0),(1,1)], "#F6D7C7")
for v in (0,1,2,3,4):
    stroke(*point(0,v),*point(1,v),line if v else slate)
    text(x0-7,point(0,v)[1]-3,str(v),9,slate,"right")
for u in (0,.4,.6,1):
    stroke(*point(u,0),*point(u,-.1),slate)
    text(point(u,0)[0],y0-14,str(u),9,slate)
text(x0,168,"Gain on input 4  (v)",10,ink,"left",True)
text(x0+w/2,3,"Reduction on input 1  (u)",10,ink,bold=True)
stroke(*point(0,3),*point(.75,0),ink,1.3)
c.setDash(3,2)
stroke(*point(.4,0),*point(.4,4),slate,1)
c.setDash()
stroke(*point(0,0),*point(1,1),rust,1.6)
stroke(*point(0,0),*point(0,3.78),teal,2.5)
region([(-.019,3.69),(0,3.99),(.019,3.69)],teal)
for u,v,color in [(0,0,ink),(.6,.6,rust)]:
    c.setFillColor(HexColor(color))
    c.circle(*point(u,v),2.7,stroke=0,fill=1)
text(*point(.207,3.37),"All correct",10,teal,bold=True)
text(*point(.465,3.25),"Old answer lost",9.5,slate,"left")
text(*point(.68,1.5),"4u + v = 3",9.5,ink,"left")
text(*point(.12,.41),"v = u",9.5,rust)
for y,col,ttl,desc,desc2 in [
        (154,teal,"Keep both old answers","Stay left of the dashed line and","cross above the dark line."),
        (99,rust,"Ordinary Adam","Every iterate lies on or below","the sloping red line."),
        (44,teal,"Subspace tuning","The update goes straight up.","It crosses the boundary at v = 3.")]:
    text(282,y,ttl,11,col,"left",True)
    text(282,y-15,desc,10,ink,"left")
    text(282,y-28,desc2,10,ink,"left")
c.save()

# The proof figures never require experiment records.
if "--rates" not in sys.argv:
    raise SystemExit(0)

with (here.parent/"cases/results/repeat/qwen.csv").open() as f:
    data=list(csv.DictReader(f))
c = begin("rates.pdf",148)
for x0,k,title,top,labels in [(0,"hits","New orders correct",128,[0,64,128]),
                            (240,"retained","Old fact hits retained",19,[0,10,19])]:
    text(x0+3,134,title,11,ink,"left",True)
    for val in labels:
        y=41+77*val/top
        stroke(x0+27,y,x0+224,y)
        text(x0+20,y-3,str(val),9,slate,"right")
    for i,r in enumerate(["10","20","50","100","200","500","1000"]):
        text(x0+31+i*31.2,26,r,8.8,slate)
    for method, color in [("sft",rust),("sst90",teal)]:
        pts=[r for r in data if r["name"].startswith(method+"-") and not r["name"].endswith("strict")]
        assert [float(r["lr"]) for r in pts]==[1e-5,2e-5,5e-5,1e-4,2e-4,5e-4,1e-3]
        prev=None
        for i,r in enumerate(pts):
            x=x0+31+i*31.2
            y=41+77*float(r[k])/top
            if prev:
                stroke(*prev,x,y,color,2.7 if method=="sft" else 1.6)
            prev=x,y
    for method,color in [("sft",rust),("sst90",teal)]:
        pts=[r for r in data if r["name"].startswith(method+"-") and not r["name"].endswith("strict")]
        for i,r in enumerate(pts):
            x=x0+31+i*31.2
            y=41+77*float(r[k])/top
            if method=="sft":
                c.setFillColor(HexColor("#FFFFFF"))
                c.setStrokeColor(HexColor(color))
                c.setLineWidth(1.5)
                c.circle(x,y,3.8,stroke=1,fill=1)
            else:
                c.setFillColor(HexColor(color))
                c.rect(x-2.35,y-2.35,4.7,4.7,fill=1,stroke=0)
text(4,5,"SFT   (circles)",9,rust,"left",True)
text(88,5,"SST 90%   (squares)",9,teal,"left",True)
text(466,5,"Learning rate in millionths, equal spacing between trials",9,slate,"right")
c.save()
