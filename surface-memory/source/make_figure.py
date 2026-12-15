"""Draw the extraction in Section 4. All coordinates are lattice units."""
from pathlib import Path
walk = [(1,0),(1,2),(6,2),(6,3),(3,3),(3,5),(7,5),(7,7),(4,7),(4,8)]
halves = [(1,0,4),(3,4,4)]
quarters = [(1,0,2),(3,1,2),(3,4,2),(5,5,2)]
units = [(1,0,1),(1,1,1),(3,1,1),(4,1,1),(3,4,1),(4,4,1),(6,5,1),(6,6,1)]
votes = [(1,0),(1,2),(3,2),(5,2),(3,5),(5,5),(7,5),(7,7)]
for j,k in zip([[(0,0,8)], halves, quarters],[halves,quarters,units]):
    for i,(x,y,s) in enumerate(j):
        pair=k[2*i:2*i+2]
        assert all(2*r==s and x<=a<=x+r and y<=b<=y+r for a,b,r in pair)
        assert max(abs(pair[0][t]-pair[1][t]) for t in (0,1))==s//2
edges=list(zip(walk,walk[1:]))
for (x,y),(a,b,_) in zip(votes,units):
    assert a<=x<=a+1 and b<=y<=b+1
    assert any(min(u,i)<=x<=max(u,i) and min(v,j)<=y<=max(v,j)
               for (u,v),(i,j) in edges)
svg=['<svg viewBox="0 0 420 150" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="A winding chain in a square is covered at progressively smaller scales by two, four and eight squares. One site is selected in each of the eight unit squares.">']
colors={'ink':'#102f43','sea':'#006b63','rust':'#a04321','pale':'#e3f3f0','grid':'#d7e1e6','soft':'#7896a6'}
tex=[r'\begingroup\setlength{\unitlength}{1pt}']
for k in ['pale','grid','soft']:
    tex.append(r'\definecolor{%s}{HTML}{%s}'%(k,colors[k][1:]))
tex.append(r'\begin{picture}(420,150)')
def put(x,y,item):
    tex.append(r'\put(%g,%g){%s}'%(x,150-y,item))
def line(x,y,u,v,c,w):
    if u<x or v<y:x,y,u,v=u,v,x,y
    assert u==x or y==v
    svg.append(f'<path d="M{x} {y} L{u} {v}" stroke="{colors[c]}" stroke-width="{w}" stroke-linecap="square"/>')
    # TeX rules grow upward from their lower edge. SVG coordinates grow down.
    assert 0 <= y-w/2 <= v+w/2 <= 150
    put(x-w/2,v+w/2,r'\color{%s}\rule{%gpt}{%gpt}'%(c,u-x+w,v-y+w))
def rect(x,y,s,c,w):
    a,b=X(x),Y(y)
    r=14*s
    if not w:
        svg.append(f'<rect x="{a}" y="{b}" width="{r}" height="{r}" fill="{colors[c]}"/>')
        put(a,b+r,r'\color{%s}\rule{%gpt}{%gpt}'%(c,r,r))
    else:
        for dx,dy,ex,ey in [(0,0,r,0),(0,r,r,r),(0,0,0,r),(r,0,r,r)]:
            line(a+dx,b+dy,a+ex,b+ey,c,w)
def X(x):return base+14*x
def Y(y):return 11+14*y
for i,group in enumerate((halves,quarters,units)):
    base=14+140*i
    for square in group:rect(*square,'pale',0)
    for j in range(1,8):
        line(X(0),Y(j),X(8),Y(j),'grid',.42)
        line(X(j),Y(0),X(j),Y(8),'grid',.42)
    rect(0,0,8,'soft',.7)
    if i==0:line(X(0),Y(4),X(8),Y(4),'soft',.9)
    for square in group:rect(*square,'sea',1.1)
    for (u,v),(x,y) in edges:line(X(u),Y(v),X(x),Y(y),'ink',1.7)
    if i==2:
        for u,v in votes:
            put(X(u),Y(v),r'\color{rust}\circle*{6}')
            svg.append(f'<circle cx="{X(u)}" cy="{Y(v)}" r="3.4" stroke="white" stroke-width=".8" fill="{colors["rust"]}"/>')
    title=['Two halves','Four subsquares','Eight representatives'][i]
    put(X(4),139,r'\makebox(0,0){\footnotesize %s}'%title)
    svg.append(f'<text x="{X(4)}" y="141" text-anchor="middle" font-family="sans-serif" font-size="8.3" fill="{colors["ink"]}">{title}</text>')
tex.append(r'\end{picture}\endgroup')
svg.append('</svg>')
Path('tree.tex').write_text('\n'.join(tex)+'\n')
Path('tree.svg').write_text('\n'.join(svg)+'\n')
