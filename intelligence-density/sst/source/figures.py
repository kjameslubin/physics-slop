"""Generate the two vector figures in the note with ReportLab 4."""
from pathlib import Path
from reportlab.pdfgen.canvas import Canvas
from reportlab.lib.colors import HexColor
import csv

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
