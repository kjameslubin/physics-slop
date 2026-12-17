"""Compare the next character for a given prompt. Requires only NumPy and the saved weights."""
import argparse
from measure import decode
import experiment as e
from experiment import np, Path

def compare(prompt,root,seed=17,factor=4):
    # Keep end spaces because they change what comes next.
    encoded = e.normalize(prompt+'a')[:-1]
    if len(encoded)<e.C:
        raise ValueError(f'Provide at least {e.C} characters after normalization.')
    x = np.frombuffer(encoded[-e.C:],'u1').reshape(1,e.C)
    k,bits = 256//factor, 32//factor
    folder = root/f'seed-{seed}'
    answers=[]
    cases = [('original',256),(f'int{bits}',256),('pruned',k),('tuned',k)]
    if factor>=4:
        cases.append((f'mixed{2*bits}',128))
    for stage,width in cases:
        blob = (folder/f'{stage}-{width}.bin').read_bytes()
        if stage.startswith('mixed'):
            p = decode(blob,2*bits,width)
        else:
            p = decode(blob,bits) if stage.startswith('int') else e.unpack(blob,width)
        z = e.activations(p,x)[2][0].astype(float)
        q = np.exp(z-z.max())
        q /= q.sum()
        top = [(e.VOCAB[i],round(100*float(q[i]),2)) for i in np.argsort(-q)[:3]]
        answers.append(dict(stage=stage,width=width,top=top))
    return ''.join(e.VOCAB[i] for i in x[0]),answers

if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('prompt',nargs='?',default='up in the sk')
    parser.add_argument('--factor',type=int,choices=[2,4,8],default=4)
    parser.add_argument('--seed',type=int,choices=e.SEEDS,default=17)
    parser.add_argument('--output',type=Path,default=Path('results'))
    args=parser.parse_args()
    try:
        context,preds=compare(args.prompt,args.output,args.seed,args.factor)
    except ValueError as ex:
        parser.error(str(ex))
    print('Context',repr(context))
    for row in preds:
        print(f"{row['stage']:9s} {row['width']:3d}  " + '    '.join(f"{c!r} {v:.2f}%" for c,v in row['top']))
