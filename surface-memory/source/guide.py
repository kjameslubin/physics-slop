from reportlab.pdfgen import canvas
from reportlab.lib.colors import HexColor
from reportlab.lib.styles import ParagraphStyle
from reportlab.platypus import Paragraph
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from pathlib import Path
from math import exp
import sys
fonts=Path(sys.argv[1]) if len(sys.argv)>1 else Path('fonts')
for tag,name in [('S','Georgia'),('SB','Georgia Bold'),('Sans','Arial'),('B','Arial Bold')]:
    pdfmetrics.registerFont(TTFont(tag,str(fonts/(name+'.ttf'))))
pdfmetrics.registerFontFamily('S',normal='S',bold='SB')
pdfmetrics.registerFontFamily('Sans',normal='Sans',bold='B')
c=canvas.Canvas('illustrated-guide.pdf',pagesize=(612,792),invariant=True)
c.setTitle('What one round cannot tell us | Surface-code memory')
c.setAuthor('')
ink='#102F43'
body='#173749'
teal='#006B63'
rust='#A04321'
muted='#426073'
def text(x,y,s,font='Sans',size=10,color=ink,align=0):
    c.setFillColor(HexColor(color))
    c.setFont(font,size)
    [c.drawString,c.drawCentredString,c.drawRightString][align](x,792-y,s)
def rule(y,x=44,w=524,col='#ACC3C7',thick=.6):
    c.setStrokeColor(HexColor(col))
    c.setLineWidth(thick)
    c.line(x,792-y,x+w,792-y)
def para(s,y,x=44,w=524,sz=11.1,lead=15.2,col=body,font='S'):
    p=Paragraph(s,ParagraphStyle('body',fontName=font,fontSize=sz,leading=lead,textColor=HexColor(col)))
    _,h=p.wrap(w,750)
    p.drawOn(c,x,792-y-h)
    return y+h
def rect(x,y,w,h,col):
    c.setFillColor(HexColor(col))
    c.rect(x,792-y-h,w,h,fill=1,stroke=0)
text(44,37,'QUANTUM ERROR CORRECTION     /     READER’S GUIDE','B',9.1,teal)
text(568,37,'WORKING DRAFT     •     DEC 2026','B',8.8,muted,2)
rule(48,col=teal,thick=1.4)
text(43,83,'What one round cannot tell us','SB',24,ink)
y=para('A surface code stores one logical qubit across a square of physical qubits. Each round, the device checks for signs of errors. Imagine a map that gives each qubit’s chance of a phase flip. Two labs draw their first map from exactly the same distribution. Then they do different things.',99)
print('intro',y)
base=y+14
rect(44,base,524,166,'#F0F6F5')
def grid(x,y,k):
    pts=[[(1,5),(5,1)],[(0,1),(3,6)],[(2,2),(4,4)],[(6,4),(1,0)],[(6,6),(5,2)]][k]
    for j in range(7):
        for i in range(7):
            v=max(exp(-((i-a)**2+(j-b)**2)/3.8) for a,b in pts)
            col=['#D1E6E3','#B0D7D2','#86BEB6','#559E96','#277F78'][int(v*4)]
            if k==2 and abs(i-(3+int(j in [1,2])-int(j in [5,6])))<=1:
                col=('#A54220' if (i+j)%3==1 else '#D57C4A')
            rect(x+5.85*i,y+5.85*j,5.29,5.29,col)
for j in range(5):
    xx=160+58*j
    text(xx+20,base+17,'ROUND '+str(j+1),'B',7.4,muted,1)
    grid(xx,base+25,0)
    grid(xx,base+84,j)
text(57,base+42,'Fixed rates','B',11.7,teal)
text(57,base+56,'One draw per run','Sans',9.4,muted)
text(57,base+101,'New rates','B',11.7,rust)
text(57,base+115,'One draw per round','Sans',9.4,muted)
for l,line in enumerate(['Most runs keep','a typical map.']):
    text(455,base+42+13*l,line,'B',9.65,teal)
for l,line in enumerate(['A rare noisy strip','can appear later.']):
    text(455,base+101+13*l,line,'B',9.65,rust)
rule(base+74,57,497,'#C7DBD9')
text(57,base+150,'Each square shows probabilities. The actual flips are random in every round. Orange shows high risk.','Sans',9.75,muted)
y=base+193
text(44,y,'Why can a fixed map be better?','SB',14.3,ink)
y=para('Suppose one map in a million is dangerous. With fixed rates, one run in a million draws such a map, however long the run lasts. With fresh independent maps, a million rounds give about a 63% chance of seeing one. That 63% counts encounters only.',y+9)
y=para('A noisy strip can hide a chain of flips across the patch. Two error patterns can then give identical check results and require opposite corrections. The paper shows when even the best decoder can do little better than guess.',y+5)
print('why',y)
y+=23
text(44,y,'What does that cost in storage time?','SB',14.3,ink)
y=para('Let <i>d</i> be the number of data qubits along one side. Call the memory’s lifetime the first round count at which the chance of a wrong final logical phase reaches 10%, averaged over runs. Two logical phase flips cancel. The paper accounts for that cancellation.',y+9)
y=para('Take the case where the correlation between log dephasing rates falls as one divided by the square root of distance. With a fixed map, the logarithm of lifetime grows in proportion to <i>d</i>, up to constant factors. With fresh maps, it grows only as the square root of <i>d</i>. Giving the decoder every rate map leaves these growth laws unchanged.',y+6)
print('cost',y)
y+=23
text(44,y,'What can a small experiment establish?','SB',14.3,ink)
y=para('Choose any fixed patch and test duration. The paper constructs four environments that give identical statistics inside that window, even if the lab can see every rate and every flip. On larger codes, the predicted lifetimes range from bounded to exponential. To tell the models apart, measure beyond the window or justify an assumption about how the correlations continue.',y+9)
print('patch',y)
y+=15
rule(y)
y=para('<b>Scope.</b> The model assumes Gaussian log rates, perfect checks, phase errors only and weak average noise. The bound is too conservative to predict a lifetime for current hardware. The diagram and the one-in-a-million example are illustrations.',y+10,sz=9.7,lead=12.5,col=muted,font='Sans')
print('end',y)
assert y<761
c.showPage()
c.save()
