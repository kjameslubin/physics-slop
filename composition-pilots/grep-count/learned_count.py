#!/usr/bin/env python3
"""Run a single frozen program. The -F switch selects which task to use."""
import argparse
import json
from pathlib import Path
import re
import sys
from engine import ROOT,execute

def selected(bundle,mode):
    ids=bundle['summary'][mode]['uniform']['both']['programs']
    if len(ids)!=1:raise ValueError('No unique saved program for this arm')
    return bundle['policies'][ids[0]]

def main():
    parser=argparse.ArgumentParser(description='Count lines in one plain text file. Use -F for literal matching. Basic regex mode supports only the tested common subset.')
    parser.add_argument('-F',action='store_true')
    parser.add_argument('-e',dest='pattern',required=True)
    parser.add_argument('path',type=Path)
    # argparse otherwise interprets e.g. "-e -a" as two option names.
    argv=sys.argv[1:]
    if '-e' in argv:
        i=argv.index('-e')
        if i+1<len(argv):argv[i:i+2]=['-e='+argv[i+1]]
    args=parser.parse_args(argv)
    if '\n' in args.pattern:parser.error('expected one pattern')
    if args.path.exists() and not args.path.is_file():parser.error('expected a regular text file')
    if not args.F:
        try:re.compile(args.pattern.encode())
        except re.error:parser.error('pattern outside supported subset')
    bundle=json.loads((ROOT/'frozen.json').read_text())
    policy=selected(bundle,'fixed' if args.F else 'basic')
    (stdout,status),_,_=execute(policy,args.pattern,path=args.path)
    sys.stdout.buffer.write(stdout)
    return status

if __name__=='__main__':sys.exit(main())
