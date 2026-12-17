"""Print a test board, the classifier predictions and the path one push at a time."""
import sys
from push import load, unpack, readmodel, estimates, solve, replay, move, CELLS

def show(state,goals,walls):
    pos,heading,boxes=state
    for y in range(1,7):
        line=''
        for p in range(y*8+1,y*8+7):
            if p in walls: c='#'
            elif p==pos: c='^>v<'[heading]
            elif p in boxes: c='*' if p in goals else '$'
            else: c='o' if p in goals else '.'
            line+=c
        print(line)

def demo(number=94,seed=17):
    data=load('push-test')
    row=data[number]
    start,goals,walls=unpack(row)
    params=readmodel(seed,'push')
    print('Board',number,'   Training seed',seed,'   Minimum commands',row['shortest'])
    print('The arrow is the robot.  # wall   $ crate   o goal   * crate on a goal')
    show(start,goals,walls)
    xy=lambda p:(p%8,p//8)
    for method in ('fixed','corners','exact','learned'):
        blocked,work=estimates(method,goals,walls,params)
        path,calls=solve(start,goals,walls,blocked)
        print(method,'   tried',calls,'commands   ',path or 'no solution in budget')
        if path: replay(row,path)
    print('One-crate predictions for each (column, row) from top left')
    for box in start[2]:
        for goal,bad in zip(goals,blocked):
            print(xy(box),'to',xy(goal),'unreachable' if box in bad else 'possible')
    state=start
    for i,c in enumerate(path):
        nxt=move(state,c,walls)
        if nxt[2]!=state[2]:
            print('After command',i+1)
            show(nxt,goals,walls)
        state=nxt
if __name__=='__main__':
    demo(*map(int,sys.argv[1:]))
