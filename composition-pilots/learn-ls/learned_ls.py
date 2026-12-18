#!/usr/bin/env python3
"""Run the frozen program. Only the adapter, interpreter and model file are required."""
import argparse,json,sys
from pathlib import Path
from language import apply
from stream import stream

def listing(path,ids):
    m=json.loads(Path(__file__).with_name('model.json').read_text())
    source=stream(path)
    try:return apply(m,ids,source)
    finally:source.close()

if __name__=='__main__':
    parser=argparse.ArgumentParser(description='Print a single directory in the learned byte format.')
    flags='arSp'
    for flag in flags:parser.add_argument('-'+flag,action='store_true')
    parser.add_argument('directory',nargs='?',default='.')
    cfg=parser.parse_args()
    sys.stdout.buffer.write(listing(cfg.directory,''.join(str(i) for i,f in enumerate(flags) if getattr(cfg,f))))
