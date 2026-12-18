"""Read-only feasibility check. Report counts only. Call with a repository directory."""
import collections as C
import json, re, subprocess, sys

def git(*args):
    return ['git','--no-optional-locks','-C',sys.argv[1],'--no-pager',*args]

def counts():
    tip=subprocess.check_output(git('rev-parse','--verify','HEAD^{commit}')).strip().decode('ascii')
    stats={'all_commits':int(subprocess.check_output(git('rev-list','--count',tip))),
           'merges':int(subprocess.check_output(git('rev-list','--count','--merges',tip)))}
    options=['log','--no-show-signature','--no-ext-diff','--no-textconv','--no-color',
             '--no-renames','--max-parents=1','--min-parents=1','--diff-filter=M']
    languages=['hs','js','ts','tsx','sol']
    by_type=C.Counter()
    totals=C.Counter()
    selected=set()
    stream=subprocess.check_output(git(*options,'--format=@@%H','--numstat','-z',tip,'--',
                                       *['*.'+ext for ext in languages]))
    for part in re.split(rb'(?:^|\x00)@@',stream)[1:]:
        sha,*files=part.split(b'\x00')
        group=C.defaultdict(C.Counter)
        for f in files:
            if not f:continue
            a,d,path=f.lstrip(b'\n').split(b'\t',2)
            if a==b'-' or d==b'-':continue
            ext=path.rsplit(b'.',1)[-1].decode('ascii')
            a,d=int(a),int(d)
            if 1<=a+d<=40:group[ext][a,d]+=1
        hits={k for k,c in group.items() if sum(c.values())>=5}
        if not hits:continue
        by_type.update(hits)
        totals['five_or_more']+=1
        totals['ten_or_more']+=any(sum(c.values())>=10 for c in group.values())
        totals['same_line_counts']+=any(max(c.values())>=5 for c in group.values())
        totals['one_line_replaced']+=any(c[1,1]>=5 for c in group.values())
        if 'hs' in hits:selected.add(sha.strip())
    stats.update(totals)
    stats['by_extension']=dict(by_type)
    # Restrict the second pass to import declarations. The filter never emits bodies,
    # file names, paths, authors, or any other source lines to the analysis process.
    # One output record per changed file with the set of changed import lines.
    command=git(*options,'--format=commit:%H','--unified=0',
                '--no-prefix',tip,'--','*.hs')
    awk=r'''
    /^commit:[0-9a-f]+$/ {print $0; patch=0; next}
    /^diff --git / {print "F"; patch=0; next}
    /^@@ / {patch=1; next}
    patch && /^[+-]/ {
        if ($0 ~ /^[+-]import[ \t]+(qualified[ \t]+)?[A-Z][a-zA-Z0-9._]*(.*)$/ &&
            $0 ~ /^[+-]import[ \t]+[a-zA-Z0-9._(), '\t]+$/)
                print $0
        else print "L"
    }'''
    # Process the two passes in the same order. Counts ignore non-import edits
    # except for the 40-line budget. A file supplying several changes has one vote.
    with subprocess.Popen(command,stdout=subprocess.PIPE) as history:
        with subprocess.Popen(['awk',awk],stdin=history.stdout,stdout=subprocess.PIPE) as imports:
            history.stdout.close()
            table=C.Counter()
            unique=set()
            buckets=C.Counter()
            pairs=C.Counter()
            swaps=[]
            def finish_file():
                if active and 1<=edits<=40 and changes:
                    plus=C.Counter(x[1:] for x in changes if x.startswith(b'+'))
                    minus=C.Counter(x[1:] for x in changes if x.startswith(b'-'))
                    key=tuple(sorted([b'+'+x for x in (plus-minus).elements()]+[b'-'+x for x in (minus-plus).elements()]))
                    if not key:return
                    table[key]+=1
                    if len(key)==2 and key[0].startswith(b'+') and key[1].startswith(b'-'):
                        pairs[key]+=1
            def finish_commit():
                best=max(table.values(),default=0)
                if best>=5:
                    buckets['commits_with_repeat']+=1
                    buckets['files_in_largest_groups']+=best
                    unique.update(k for k,v in table.items() if v>=5)
                if max(pairs.values(),default=0)>=5:
                    buckets['one_import_out_one_in']+=1
                    pair,n=sorted(pairs.items(),key=lambda kv:(-kv[1],kv[0]))[0]
                    swaps.append((current,pair[1][1:],pair[0][1:],n))
                buckets['largest_matching_group']=max(best,buckets['largest_matching_group'])
                table.clear();pairs.clear()
            current=None;active=False;edits=0;changes=[]
            for line in imports.stdout:
                if line.startswith(b'commit:') or line==b'F\n':
                    finish_file()
                    if line.startswith(b'commit:'):
                        finish_commit()
                        current=line[7:].strip().decode('ascii')
                        active=line[7:].strip() in selected
                    edits=0;changes=[]
                elif active:
                    edits+=1
                    if line!=b'L\n':changes.append(line.rstrip(b'\n'))
            finish_file();finish_commit()
            assert imports.wait()==0 and history.wait()==0
    # One representative substitution per commit. Compare the same file paths
    # containing the old line on both sides of the commit, including untouched files.
    def matches(sha,pattern):
        result=subprocess.run(git('grep','--no-textconv','-z','-G','-l','-e',
                                  '^'+pattern.decode('ascii').replace('.',r'\.')+'$',sha,'--','*.hs'),stdout=subprocess.PIPE)
        if result.returncode not in (0,1):raise RuntimeError('history search failed')
        return {name.split(b':',1)[1] for name in result.stdout.split(b'\0') if name}
    cases=[]
    checks=[]
    for sha,old,new,n in swaps:
        prior=matches(sha+'^',old)
        after=matches(sha,old)
        cases.append((n,len(prior),len(prior & after)))
        if len(prior & after) and n+len(prior & after)==len(prior):
            # Confirm old-only to new-only at the very same paths, and unchanged
            # membership of the other files. Test an optimistic single-folder rule.
            before_new=matches(sha+'^',new)
            now_new=matches(sha,new)
            changed=prior-after
            if (now_new-before_new)&prior!=changed:continue
            folders={p[:i+1] for p in prior for i,b in enumerate(p) if b==47}
            folders.add(b'')
            simple=any({p for p in prior if p.startswith(d)}==changed or
                       {p for p in prior if not p.startswith(d)}==changed for d in folders)
            checks.append(dict(original=len(prior),replaced=len(changed),retained=len(prior & after),
                               one_folder_or_complement=simple))
    buckets['old_line_retained_elsewhere']=sum(kept>0 for n,before,kept in cases)
    stats['paired_checks']=checks
    stats['swaps_replaced_before_retained']=sorted(cases, reverse=True)
    stats['haskell_import_subset']=dict(buckets,distinct_import_changes=len(unique))
    print(json.dumps(stats,indent=2,sort_keys=True))
if __name__=='__main__':counts()
