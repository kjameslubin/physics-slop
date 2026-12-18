"""Replay held-out commands on named fixtures. The shell runs only in a child process."""
import json
from learner import Observer, run
from trials import load
from world import sample, teacher, model_digest

def name(path):
    return '<none>' if path is None else json.dumps('/'+'/'.join(path),ensure_ascii=False)[1:-1]

def format_result(value):
    return ('ok' if value.ok else 'error')+' '+name(value.state.here)

def main():
    saved = load('frozen.json')
    stronger = load('control-frozen.json')
    assert saved['sha256'] == stronger['sha256'] == model_digest()
    assert saved['policy'] == stronger['policy']
    guards = {r['arm']:r['guard'] for group in (saved,stronger) for r in group['logs']
              if r['seed']==0 and r['arm'] in ('scratch','ls','parts','simple')}
    scope, _ = sample(0)
    # Each block starts in /base0 with /storage0 as the previous directory.
    # Keep all operands in the fixture. The leading slash denotes its own root.
    with scope as (root,g):
        for commands in (['portal','..','missing/..','-'], ['channel','-'], ['line\nbreak','-']):
            answers = teacher(root,g,commands)
            states = {a:g.start for a in guards}
            obs = Observer(g)
            print('Start in /base0. The previous directory is /storage0.')
            for cmd, truth in zip(commands,answers):
                print('  cd',json.dumps(cmd),'=>',format_result(truth),
                      'previous',name(truth.state.last),'physical',name(truth.physical))
                matches = []
                for arm,guard in guards.items():
                    out = run(g,obs,guard,saved['policy'],states[arm],cmd)
                    states[arm] = out.state
                    if out == truth:
                        matches.append(arm)
                    else:
                        print('   ',arm,'predicted',format_result(out),
                              'previous',name(out.state.last),'physical',name(out.physical))
                print('    exact matches:',', '.join(sorted(matches)))
            print()

if __name__ == '__main__':
    main()
