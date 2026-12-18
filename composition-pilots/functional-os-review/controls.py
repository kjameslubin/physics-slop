"""Additional task-order and low-budget controls with no weight updates."""
from order import *
def low(*args):
    args=list(args)
    args[5]=10000
    return g.solve(*args)
def forward():
    pols=policies()
    for pp in pols.values():
        # Stable original call order, then original primitive order.
        pp.lib['P'].sort(key=lambda a:int(a[2][1:]) if a[3]=='call' else 1000)
    return {k.replace('recent','forward'):v for k,v in pols.items()}
if __name__=='__main__':
    run(forward(),'forward')
    pols=policies()
    run({**pols,**{k+'_10k':(v,low,{}) for k,v in pols.items()}},'fresh',train=530779,test=764753)
