"""Compute work to first fit on fresh data, including costs of failures."""
from order import *
def first(*args):
    args=list(args)
    args[7]=1
    return g.solve(*args)
if __name__=='__main__':
    run({k:(v,first,{}) for k,v in policies().items()},'early',train=530779,test=764753)
