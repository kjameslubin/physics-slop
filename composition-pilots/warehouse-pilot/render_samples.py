"""Draw the three warehouse comparisons directly from the simulator. No web dependencies."""
from functools import lru_cache
from PIL import Image, ImageDraw, ImageFont
from warehouse import replay, move, unpack, STEP
from push import load, readmodel, estimates, reach, solve, HOME, inputs, np
import push, csv

CASES = [
    (516,'One square away','',0,1,10,160,3937),
    (11,'A dead end','LFLFFFRFFF',0,0,33,4363,241),
    (409,'A lucky error','FFFLFRFLFFLFF',1,1,43,661,2209)
]
INK='#142e3f'
QUIET='#405a65'
BG='#f7f6f1'
GRID='#b5c4c6'
WALL='#556c76'
BLUE='#1551ae'
PALE='#e2efff'
GREEN='#08694d'
MINT='#c4f1df'
RUST='#a03c1f'
YELLOW='#ffcd68'
GOLD='#9b5f09'
WHITE='#ffffff'
S=2

@lru_cache(None)
def font(n,weight):
    try: return ImageFont.truetype('Avenir Next.ttc',n*S,index={400:5,500:2,700:0}[weight])
    except OSError: return ImageFont.truetype('DejaVuSans-Bold.ttf' if weight>400 else 'DejaVuSans.ttf',n*S)

def canvas(width,height):
    global im,pen
    im=Image.new('RGB',(width*S,height*S),BG)
    pen=ImageDraw.Draw(im)

def text(x,y,s,n=20,color=INK,weight=500,anchor='mm'):
    f=font(n,weight)
    rect=pen.textbbox((x*S,y*S),str(s),font=f,anchor=anchor)
    assert rect[0]>=0 and rect[2]<=im.width and rect[1]>=0 and rect[3]<=im.height, (s,rect)
    pen.text((x*S,y*S),str(s),fill=color,font=f,anchor=anchor)

def box(x,y,w,h,r,fill,edge=None,width=1):
    pen.rounded_rectangle((x*S,y*S,(x+w)*S,(y+h)*S),r*S,fill,edge,width*S)

def line(coords,color,w=1):
    pen.line([(a*S,b*S) for a,b in coords],fill=color,width=w*S,joint='curve')

def finish():
    return im.resize((im.width//S,im.height//S),Image.Resampling.LANCZOS)

def trace(row,path):
    s,g,w=unpack(row)
    pos=list(s[2])
    frames=[(s[0],s[1],tuple(pos))]
    for a in path:
        ns=move(s,a,w)
        assert ns is not None
        if ns[2]!=s[2]:
            which=pos.index(ns[0])
            pos[which]+=STEP[s[1]]
        assert sorted(pos)==list(ns[2])
        s=ns
        frames.append((s[0],s[1],tuple(pos)))
    return frames

def data():
    rows=load('push-test')
    weights=readmodel(17,'push')
    with (HOME/'push.csv').open() as f:
        saved={int(r['puzzle']):r for r in csv.DictReader(f) if r['seed']=='17' and r['method']=='learned'}
    result=[]
    for i,name,branch,k,t,loc,c0,c1 in CASES:
        row=rows[i]
        s,g,w=unpack(row)
        view=trace(row,branch)[-1]
        assert view[2][k]==loc
        bad,_=estimates('learned',g,w,weights)
        pred=loc not in bad[t]
        actual=loc in reach(w,g[t])[0]
        x,free=inputs(w,g)
        a,b,c,d=weights
        z=(np.maximum(x@a+b,0)@c+d).reshape(2,32)[t,free.index(loc)]
        score=100/(1+np.exp(-float(z)))
        assert (score>=50)==pred
        plans=[]
        for flip,expected in enumerate([c0,c1]):
            push.BUDGET=1000
            attempt,cost=solve(s,g,w,bad)
            if not flip:
                assert saved[i]['path']==attempt and int(saved[i]['calls'])==cost
            push.BUDGET=10000
            path,count=solve(s,g,w,bad)
            assert count==expected and (count<=1000)==bool(attempt)
            replay(row,path)
            plans.append(trace(row,path))
            bad[t].symmetric_difference_update({loc})
        result.append(dict(i=i,name=name,row=row,view=view,marks=(loc,g[t]),plans=plans,
                           pred=pred,truth=actual,score=score,calls=[c0,c1],
                           question=f'Can crate {"AB"[k]} reach goal {t+1}?'))
    push.BUDGET=1000
    return result

def draw_board(case,state,cx,y,cell,mark):
    p,d,crates=state
    goals=case['row']['goals']
    x=cx-3*cell
    box(x-2,y-2,6*cell+4,6*cell+4,6,GRID,INK,2)
    for r in range(6):
        for c in range(6):
            lx,ly=x+c*cell,y+r*cell
            k=8*(r+1)+c+1
            a,b=lx+cell/2,ly+cell/2
            wall=k in case['row']['walls']
            box(lx+1,ly+1,cell-2,cell-2,2,WALL if wall else WHITE)
            if wall:
                for off in range(-16,17,8):
                    line([(a-9+off/2,b+9+off/2),(a+9+off/2,b-9+off/2)],'#8497a0',2)
            if k in goals:
                box(lx+8,ly+8,cell-16,cell-16,cell,PALE,BLUE,2)
                if k!=p and k not in crates: text(a,b+1,goals.index(k)+1,22,BLUE,700)
            if k in crates:
                delivered=k in goals
                border=GREEN if delivered else GOLD
                box(lx+7,ly+7,cell-14,cell-12,6,border)
                box(lx+7,ly+6,cell-14,cell-14,6,MINT if delivered else YELLOW,border,2)
                text(a,b,'AB'[crates.index(k)],23,GREEN if delivered else INK,700)
                if delivered:
                    box(lx+cell-21,ly+1,20,20,10,GREEN)
                    line([(lx+cell-16,ly+11),(lx+cell-12,ly+15),(lx+cell-6,ly+7)],WHITE,2)
            if k==p:
                def rot(dx,dy):
                    for _ in range(d):dx,dy=-dy,dx
                    return (a+dx,b+dy)
                box(a-16,b-16,32,32,11,INK)
                pts=[rot(*z) for z in ((0,-11),(10,8),(0,4),(-10,8))]
                pen.polygon([(i*S,j*S) for i,j in pts],fill=WHITE)
            if mark and k in case['marks']:
                box(lx+2,ly+2,cell-4,cell-4,5,None,INK,3)

def yn(v):return 'Yes' if v else 'No'

def summary(cases):
    canvas(1188,708)
    text(28,38,'Can one crate reach its goal?',31,INK,700,'lm')
    text(28,78,'A and B are crates. The arrow is the robot. The outlines mark the two squares in each question.',21,QUIET,400,'lm')
    for n,c in enumerate(cases):
        mid=n*390+204
        if n:line([(mid-195,113),(mid-195,644)],GRID)
        text(mid,133,str(c['i'])+'   /   '+c['name'],22,INK,700)
        draw_board(c,c['view'],mid,164,54,True)
        text(mid,519,c['question'],21,INK,500)
        text(mid,552,'Model   '+yn(c['pred'])+'      Exact   '+yn(c['truth']),20,GREEN if c['pred']==c['truth'] else RUST,700)
        line([(mid-162,578),(mid+162,578)],GRID)
        for x,title,calls in zip((mid-82,mid+82),('Model','Reversed'),c['calls']):
            text(x,601,title,17,QUIET,500)
            text(x,632,f'{calls:,}',26,INK,700)
    text(594,680,'Simulated commands tried before solving both crates. “Reversed” changes just the answer shown.',20,QUIET,400)
    finish().save(HOME/'three-boards.png')

def animate(c):
    maxstep=max(map(len,c['plans']))-1
    frames=[]
    times=[]
    for index in range(maxstep+1):
        canvas(928,684)
        text(464,38,f"{c['i']}   /   {c['name']}",30,INK,700)
        text(464,80,'A and B are crates. The robot pushes them onto goals 1 and 2.',20,QUIET,400)
        line([(464,112),(464,610)],GRID)
        for n,plan in enumerate(c['plans']):
            mid=236+n*456
            calls=c['calls'][n]
            step=min(index,len(plan)-1)
            text(mid,131,'Model answer' if not n else 'One answer reversed',23,INK,700)
            text(mid,167,f'{calls:,} commands tried in search',20,GREEN if calls<=1000 else RUST,500)
            draw_board(c,plan[step],mid,202,58,False)
            done=step==len(plan)-1
            text(mid,588,('Solved in '+str(step)+' moves') if done else f'Move {step} of {len(plan)-1}',22,GREEN if done else INK,700 if done else 500)
        line([(40,620),(888,620)],GRID)
        text(464,651,'Each replay shows the final route. The original search limit was 1,000 commands.',18,QUIET,400)
        frames.append(finish())
        times.append(1500 if index==0 else 3200 if index==maxstep else 260)
    dst=HOME/f"board-{c['i']}.gif"
    frames[0].save(dst,save_all=True,append_images=frames[1:],duration=times,loop=0,optimize=False,disposal=1)
    with Image.open(dst) as f:
        assert f.n_frames==len(frames)
        for j in range(f.n_frames):
            f.seek(j)
            assert f.info['duration']==times[j]
            px=np.asarray(f.convert('RGB'),dtype=np.float32)
            target=np.asarray(frames[j],dtype=np.float32)
            assert np.abs(px-target).mean()<2
        print(dst.name,f.n_frames,'frames checked',dst.stat().st_size,flush=True)

if __name__=='__main__':
    cases=data()
    summary(cases)
    for c in cases: animate(c)

def build_page():
    from base64 import b64encode
    html=(HOME/'replay_template.html').read_text()
    for name in ('three-boards.png','board-516.gif','board-11.gif','board-409.gif'):
        marker='@'+name+'@'
        assert html.count(marker)==1
        kind=name.split('.')[-1]
        src='data:image/'+kind+';base64,'+b64encode((HOME/name).read_bytes()).decode('ascii')
        html=html.replace(marker,src)
    (HOME/'warehouse-replays.html').write_text(html)

if __name__=='__main__': build_page()
