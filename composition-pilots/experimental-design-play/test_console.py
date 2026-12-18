"""Run with python3 -B test_console.py in this folder."""
import contextlib
import io
import random
import unittest
from unittest.mock import patch

import play as p
import console_ops as ui


class ConsoleTests(unittest.TestCase):
    def test_saved_programs(self):
        for step in (0,7,8):
            data = p.example(step)
            with p.fixture(step) as (disk,_,_):
                for i,code in enumerate(p.CODES):
                    self.assertEqual(ui.resolve(p.LIB,p.CODES,0,str(i+1)),code)
                    self.assertEqual(ui.resolve(p.LIB,p.CODES,0,' → '.join(code)),code)
                    expected = p.ex.vm.execute(disk,p.PROGS[i])
                    for trace in (True,False):
                        _,result = ui.execute(p.ex.vm,p.LIB,disk,code,trace)
                        self.assertEqual(expected,result)
                        self.assertEqual(data['pred'][i], None if result is None else result[1])

    def test_trace_and_types(self):
        with p.fixture(7) as (disk,_,_):
            code = ui.resolve(p.LIB,p.CODES,0,'f2 |> first |> chars |> first')
            lines,s = ui.execute(p.ex.vm,p.LIB,disk,code,True)
            self.assertEqual(s[:2],('S','0'))
            self.assertIn('first  →  "0extra3"',lines)
            self.assertEqual(lines[-1],'first  →  "0"')
        self.assertFalse(any(op[2]=='chars' for op in p.ex.PAIR['S']))
        for expr in ('0','108','f8 chars','f7 count reverse','f2 filter(resolve dir','ls /'):
            with self.assertRaises(ValueError):
                ui.resolve(p.LIB,p.CODES,0,expr)

    def test_user_example(self):
        r=p.initial()
        with self.assertRaisesRegex(ValueError,'learn "0"'):
            r.filter(0)
        self.assertEqual(len(r.state[0]),107)
        with contextlib.redirect_stdout(io.StringIO()):
            learned=p.change(r,'learn','"0"')
            numeric=p.change(r,'learn','0')
        self.assertTrue(all(v==0 for v in numeric.data['pred']))
        self.assertTrue(all(v=='0' for v in learned.data['pred']))
        self.assertEqual(learned.codes[0],['f2','first','chars','first'])
        for step,edits,want in [(0,(),'a'),(7,(('file','!note'),),'!'),(7,(('dir','-test'),),'-')]:
            example=learned.change(step,edits)
            self.assertEqual(example.data['pred'][0],want)
            self.assertIn(0,example.filter(want).state[0])

    def test_tree_and_completion(self):
        r=p.initial()
        listing=ui.tree(r.data['names'])
        self.assertIn('├── 0extra3/\n│   └── b5633.txt\n├── G2747.TXT',listing)
        self.assertIn('f8487.txt␠',listing)
        # The displayed slash must not affect lexical order.
        self.assertLess(ui.tree(['a!', 'a/']).index('a/'),ui.tree(['a!', 'a/']).index('a!'))
        def tab(before,word):
            return ui.completions(p.LIB,before,word,r.data['names'],r.state[0])
        self.assertEqual(tab('', 'ru'),['run'])
        self.assertEqual(tab('run f7 ','cou'),['count'])
        self.assertEqual(tab('trace f2 first ','cha'),['chars'])
        self.assertEqual(tab('run f2 filter(resolve ','fi'),['file)'])
        self.assertEqual(tab('file ','0e'),['0extra3/'])
        self.assertNotIn('count',tab('run f7 count ',''))
        self.assertEqual(tab('run ','#107'),['#107'])

    def test_teaching_and_undo(self):
        buf=io.StringIO()
        commands='manual\n0\nlearn "0"\nfile !note\nrun\nundo\nrun\nundo\n10\n\n10\nrun 1\nq\n'
        with contextlib.redirect_stdout(buf),patch('sys.stdin',io.StringIO(commands)):
            p.play()
        out=buf.getvalue()
        self.assertIn('first  =  "!"',out)
        self.assertIn('first  =  "0"',out)
        self.assertIn('Candidates 45/107',out)
        self.assertIn('Candidates 30/107',out)
        self.assertIn('f8 → count  =  5',out)

    def transcript(self,commands):
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf),patch('sys.stdin',io.StringIO(commands)),patch.object(ui,'COLOR',False):
            p.play()
        return buf.getvalue()

    def test_program_browser(self):
        out = self.transcript('programs\nlibrary f7\nprograms all\nops all\nq\n')
        self.assertEqual([op[2] for op in ui.saved(p.LIB)], [f'f{i}' for i in range(16)])
        self.assertEqual(set(ui.SUMMARIES),{op[2] for op in ui.saved(p.LIB)})
        for name in ui.SUMMARIES:
            self.assertIn(ui.SUMMARIES[name],out)
        self.assertLess(out.index('f7    10 paths'),out.index('f10   ../'))
        self.assertIn('closure(entries) → filter(dir not) → sort',out)
        self.assertIn('#107',out)
        self.assertIn('fill(nul)',out)
        out = self.transcript('empty\nprograms f7\nlibrary bogus\nq\n')
        self.assertIn('f7    0 paths',out)
        self.assertIn('Unknown function',out)
        self.assertEqual(ui.completions(p.LIB,'library ','f7',[],[]),['f7'])
        self.assertIn('charAt',ui.completions(p.LIB,'run f7 map(read) enumerate ','ch',[],[]))

    def test_sample_navigation(self):
        start = p.initial()
        r = start.learn('z').followup().defer().freeze()
        day = p.change(r,'sample','day')
        edit = p.change(day,'write','start.cfg "routes/night.txt"')
        self.assertNotEqual(day.evidence_key,edit.evidence_key)
        self.assertEqual(p.change(edit,'reset',''),day)
        home = p.change(edit,'home','')
        self.assertEqual(home.evidence_key,start.evidence_key)
        self.assertEqual(home.observations,r.observations)
        self.assertEqual(home.deferred,r.deferred)
        self.assertIs(home.state,r.state)
        self.assertTrue(home.frozen)
        self.assertEqual(p.change(home,'sample',''),day)
        self.assertEqual(ui.completions(p.LIB,'sample ','ni',[],[]),['night'])
        self.assertEqual(ui.completions(p.LIB,'cat ','routes/d',day.tree_key,[]),['routes/day.txt'])

    def test_sample_dispatch(self):
        day = p.change(p.initial(),'sample','day')
        night = p.change(day,'sample','night')
        a,b = dict(day.data['contents']),dict(night.data['contents'])
        self.assertEqual(a.keys(),b.keys())
        self.assertEqual([path for path in a if a[path]!=b[path]],['start.cfg'])
        r = day.learn(('READY 3 gears','HOLD 7 bolts','READY 3 gears'))
        self.assertEqual(r.codes[r.top],'f14 read lines map(resolve) map(read)'.split())
        q = r.followup()
        self.assertEqual(q.step,night.step)
        self.assertEqual(q.guess,('HOLD 2 belts','READY 12 washers'))
        edited = p.change(q,'write','orders/417.txt "READY 5 belts"')
        self.assertEqual(edited.guess,('READY 5 belts','READY 12 washers'))
        self.assertEqual(p.change(edited,'reset','').guess,q.guess)
        last = q.filter(q.guess).followup()
        self.assertEqual(last.guess,('READY 12 washers','READY 3 gears','HOLD 7 bolts','HOLD 2 belts'))
        self.assertTrue(last.filter(last.guess).frozen)

    def test_structured_files(self):
        out = self.transcript('samples\nsample logs\ncat ./start.cfg runs/west.log\n'
                              'run f14 read lines unique count\nsample inbox\n'
                              'run f5\nrun join0 read lines filter(resolve file) unique\nhome\nq\n')
        self.assertIn('sample rush',out)
        self.assertIn('  5  08:03 DONE job-12',out)
        self.assertIn('unique → count  =  4',out)
        self.assertIn('f5  =  5',out)
        self.assertIn('["mail/blue.txt", "mail/readme.md", "mail/late.txt.bak", "mail/gold.txt"]',out)
        self.assertIn('0extra3/',out.split('Starting folder')[-1])
        for name,base in p.samples.SAMPLES.items():
            with self.subTest(name=name):
                questions = set(p.samples.questions(base))
                self.assertIn(base,questions)
                self.assertGreaterEqual(len(questions),4)
                self.assertTrue(all(q.paths==base.paths for q in questions))

    def test_sample_inspection_stays_local(self):
        r = p.initial()
        for arg in ['../start.cfg','/tmp','absent.txt','0extra3/']:
            with self.assertRaises(ValueError):
                p.show_contents(r,arg)
        with self.assertRaises(ValueError):
            p.change(r,'sample','../logs')
        out = self.transcript('sample day\nreset\nundo\nq\n')
        self.assertIn('0extra3/',out.split('Sample  ·  day')[-1])

    def test_pasted_comment_and_identifiers(self):
        out = self.transcript('run f7 map(read)     # read all files\nrun #1 # test\nfile foo #1\nfiles\nq\n')
        self.assertNotIn('Cannot use',out)
        self.assertIn(r'map(read)  =  ["data\n"',out)
        self.assertIn('f8 → count  =  5',out)
        self.assertIn('foo␠#1',out)

    def test_string_list_answers(self):
        for answer in [(), ('a','b'), ('\n','\0',r'\0',r'\u0000','🙂',"'","a,b",'"','')]:
            self.assertEqual(p.parse_answer(p.display(answer)),answer)
        self.assertEqual(p.parse_answer(r"""['it\'s', 'c"d']"""),("it's",'c"d'))
        for bad in ('[x]', '[1]', '[false]', '["a" "b"]', '[f()]', '[[]]', '["a",,]'):
            with self.assertRaises(ValueError):
                p.parse_answer(bad)

    def test_diagonal_transcript(self):
        pasted = r'''learn "['d', 'a', 't', 'a', '\n', '\0', '\0', '\0', '\0', '\0']"'''
        out = self.transcript('\n'+pasted+'\ntrace\n\n\nq\n')
        self.assertIn('run f7 map(read) enumerate charAt fill(nul)',out)
        self.assertIn('charAt  →  ["R", "l", null, "t"]',out)
        self.assertIn(r'My prediction  ["R", "l", "\0", "t"]',out)
        self.assertIn('Frozen  ·  2 correct predictions',out)

    def test_changing_contents_is_new_evidence(self):
        r = p.initial().learn(tuple('data\n'+'\0'*5))
        self.assertEqual(r.codes[r.top],'f7 map(read) enumerate charAt fill(nul)'.split())
        changed = p.change(r,'write','G2747.TXT "VAR"')
        self.assertEqual(changed.tree_key,r.tree_key)
        self.assertNotEqual(changed.evidence_key,r.evidence_key)
        self.assertEqual(changed.guess[1],'A')
        accepted = changed.filter(changed.guess)
        self.assertEqual(len(accepted.observations),2)
        self.assertEqual(accepted.streak,1)
        returned = p.change(accepted,'write',r'G2747.TXT "data\n"')
        self.assertIs(returned,returned.filter(r.guess))
        self.assertEqual(p.change(accepted,'empty','').guess,())

    def test_indexed_read_on_64_new_trees(self):
        r = p.initial().learn(tuple('data\n'+'\0'*5))
        rng = random.Random(334)
        for case in range(64):
            n = rng.randrange(1,20) if case else 0
            paths = tuple(rng.choice(['','Z/','nested/k/','a/','a-/'])+str(j)+
                          rng.choice(['.txt','.md','.TXT','']) for j in range(n))
            data = tuple(''.join(rng.choices('aB0!z \n😀π',k=rng.randrange(0,18))) for _ in paths)
            files = dict(zip(paths,data))
            order = sorted(files,key=lambda path:path.split('/'))
            expected = tuple(files[path][i:i+1] or '\0' for i,path in enumerate(order))
            trial = r.change(p.practice.Folder(paths,data),())
            self.assertEqual(trial.guess,expected,case)

    def test_write_and_undo(self):
        out = self.transcript('empty\nwrite "a b" "hi #1"\nwrite "a b" "X"\nundo\nfiles\nq\n')
        self.assertIn('a␠b  "hi #1"',out.rsplit('Files in f7 order',1)[1])
        r = p.initial()
        for bad in ['../outside "x"','/tmp/file "x"','0extra3 "x"','bad unquoted']:
            with self.assertRaises(ValueError):
                p.change(r,'write',bad)

    def test_bare_letter_and_correction(self):
        output = self.transcript('z\nm\nhistory\nundo\nrun\nq\n')
        self.assertNotIn('Step 7/8', output)
        self.assertIn('Take the first character of the last name',output)
        self.assertIn('"znew6" → "z"',output)
        self.assertIn('river.txt  ← selected',output)
        self.assertIn('My prediction  "r"',output)
        self.assertIn('Take the first character of the last folder name',output)
        self.assertIn('"moss" → "m"',output)
        self.assertIn('2 answers',output)
        self.assertIn('first  =  "r"',output)

    def test_confirmation_skip_and_color(self):
        output = self.transcript('color on\nlearn "z"\n\nnext\nhistory\ncolor off\nstep\nq\n')
        self.assertIn('Prediction confirmed.',output)
        self.assertIn('Test folder 3',output)
        self.assertIn('from 2 answers',output)
        self.assertIn('eight edits',output)
        self.assertIn('\033[1;36m',output)
        self.assertIn('\033[1;32mMy prediction',output)
        self.assertNotIn('\033[',output.rsplit('Test folder 3',1)[1])

    def test_numeric_question_and_consistency(self):
        r = p.initial().learn(10)
        s = r.followup()
        self.assertGreater(len(set(s.data['pred'])),1)
        corrected = s.filter(s.guess)
        self.assertEqual(len(corrected.observations),2)
        self.assertTrue(all(s.data['pred'][i]==s.guess for i in corrected.state[0]))
        with self.assertRaisesRegex(ValueError,'Two answers'):
            corrected.filter(s.guess+1)

    def test_failed_correction_keeps_old_state(self):
        r = p.initial().learn('z').followup()
        with self.assertRaisesRegex(ValueError,'Previous answers kept'):
            r.filter('a value absent from both examples')
        self.assertEqual(len(r.observations),1)
        self.assertEqual(r.guess,'r')

    def test_deeper_search_after_empty_folder_correction(self):
        r = p.initial().learn('t').followup()
        self.assertEqual(r.step,p.practice.QUESTIONS[6])
        self.assertFalse(r.path_search)
        # A pre-existing seven-step program already explained both answers.
        old = 'entries first closure(entries) last base chars last'.split()
        code = p.ex.vm.compile_words(p.LIB,old)
        self.assertFalse(any(op[3] in ('depth','fallback') for op in code))
        for step,answer in ((7,'t'),(r.step,'a')):
            with p.fixture(step) as (disk,_,_):
                self.assertEqual(ui.evaluate(p.ex.vm,disk,code),('S',answer))
        self.assertNotIn('a',r.data['pred'])
        repaired = r.filter('a')
        self.assertTrue(repaired.path_search)
        self.assertGreater(repaired.proposals,24000)
        self.assertLessEqual(repaired.proposals,48000)
        self.assertIn(old,repaired.codes)
        first = 'entries first orSelf(f7) maxDepth base chars last'.split()
        folder = ['entries','filter(dir)',*first[1:]]
        for code in (first,folder):
            self.assertIn(code,repaired.codes)
        trial = p.change(repaired,'world','top/apple.txt top/zoo/bird.md')
        self.assertIn('t',trial.data['pred'])
        self.assertEqual(trial.data['pred'][trial.codes.index(folder)],'d')
        learned = trial.filter('d')
        self.assertIn(learned.codes.index(folder),learned.state[0])
        self.assertEqual([x[-1] for x in learned.observations],list('tad'))

    def test_teach_and_freeze_deep_file_rule(self):
        # Start with the first two labels, then answer the actual questions
        # using an independent rule over the visible names.
        r = p.initial().learn('t').followup().filter('a')
        for _ in range(10):
            q = r.followup()
            top = min(s for s in q.tree_key if s.endswith('/') and s.count('/')==1)
            files = sorted(s for s in q.tree_key if s.startswith(top) and not s.endswith('/'))
            selected = max(files,key=lambda s:s.count('/'),default=top[:-1])
            r = q.filter(selected[-1])
            if r.frozen:
                break
        self.assertTrue(r.frozen)
        for tree,name in (
            ('top/apple.txt top/zoo/bird.md','top/zoo/bird.md'),
            ('delta/ elsewhere/latest.txt','delta'),
            ('a.mp3 box/old/old/empty/ box/x/a.py box/x/b.md','box/x/a.py'),
            ('"a b/with space.csv"','a b/with space.csv'),
            ('bin/empty/sub/ code/src/run','bin'),
        ):
            q = p.change(r,'world',tree)
            self.assertEqual(q.guess,name[-1])
            self.assertEqual(p.selected_name(q),name)
        self.assertIsNone(p.change(r,'empty','').guess)
        self.assertIsNone(p.change(r,'world','apple.txt').guess)

    def test_deep_file_cli_and_limits(self):
        out = self.transcript('t\na\nworld top/apple.txt top/zoo/bird.md\nd\nhistory\nq\n')
        self.assertIn('deeper path search found a match',out)
        self.assertIn('bird.md  ← selected',out)
        self.assertIn('"top/zoo/bird.md" → "d"',out)
        self.assertIn('from 3 answers',out)
        cmd = 'entries filter(dir) first orSelf(f7) maxDepth base chars last'
        out = self.transcript(f'world x/report.txt x/y/end.zz\ntrace {cmd}\nworld nova/\nrun {cmd}\nq\n')
        self.assertIn('maxDepth  →  x/y/end.zz',out)
        self.assertIn('last  →  "z"',out)
        self.assertIn('last  =  "a"',out)
        self.assertNotIn('maxDepth',[op[2] for op in p.ex.PAIR['PP']])
        self.assertIn('orSelf(f7)',ui.completions(p.LIB,'run entries first ','orS',[],[]))
        self.assertEqual(ui.completions(p.LIB,'run f7 ','max',[],[]),['maxDepth'])
        self.assertIn('Other programs may fit',self.transcript('learn "an impossible label"\nq\n'))

    def test_freeze_on_two_fresh_predictions(self):
        r = p.initial().learn('z')
        self.assertEqual(r.streak,0)
        first = r.followup()
        accepted = first.filter(first.guess)
        self.assertEqual(accepted.streak,1)
        self.assertFalse(accepted.frozen)
        self.assertIs(accepted.filter(accepted.guess),accepted)
        again = accepted.change(7,())
        self.assertIs(again.filter('z'),again)
        skipped = accepted.followup()
        second = skipped.followup()
        self.assertEqual(second.streak,1)
        frozen = second.filter(second.guess)
        self.assertTrue(frozen.frozen)
        self.assertEqual(len(frozen.observations),3)
        self.assertEqual(frozen.top,r.top)
        with self.assertRaisesRegex(ValueError,'frozen'):
            frozen.filter(second.guess)

    def test_edited_tree_and_correction_after_freeze(self):
        r = p.initial().learn('z')
        # Reproduce the old z/r/w inputs, then override the new warning by hand.
        for folder in (p.practice.QUESTIONS[1],p.practice.QUESTIONS[0]):
            question = r.change(folder,())
            r = question.filter(question.guess)
        self.assertEqual(r.streak,2)
        self.assertFalse(r.frozen)
        self.assertGreater(r.check.conflicts,0)
        probe = r.followup()
        self.assertGreater(len({probe.data['pred'][i] for i in probe.state[0]}),1)
        r = r.freeze()
        self.assertTrue(r.frozen)
        probe = r.change(r.step,(('file','Éclair.txt'),))
        self.assertEqual(probe.guess,'É')
        self.assertEqual(probe.observations,r.observations)
        self.assertEqual(probe.state,r.state)
        self.assertTrue(probe.frozen)
        resumed = probe.resume()
        self.assertEqual(resumed.streak,0)
        repaired = resumed.filter('é')
        self.assertFalse(repaired.frozen)
        self.assertEqual(repaired.streak,0)
        self.assertNotEqual(repaired.top,r.top)
        self.assertEqual(repaired.guess,'é')
        self.assertEqual(repaired.observations[:-1],r.observations)

    def test_stops_asking_and_can_resume(self):
        out = self.transcript('z\n\n\n\nrun\nhistory\nq\n')
        self.assertIn('Frozen  ·  2 correct predictions',out)
        self.assertIn('other programs still fit',out)
        self.assertNotIn('Test folder 3',out)
        self.assertIn('River.txt',out)
        self.assertIn('first  =  "R"',out)
        self.assertIn('No disagreement on',out)
        out = self.transcript('z\nr\nR\nresume\nq\n')
        self.assertIn('Teaching resumed',out)
        self.assertIn('Test folder 3',out)
        self.assertIn('0 correct in a row',out.split('Teaching resumed')[-1])

    def test_defer_and_revisit(self):
        r = p.initial().learn('z').followup()
        r = r.filter('r').followup()
        self.assertEqual(r.guess,'R')
        parked = r.defer()
        self.assertNotEqual(r.tree_key,parked.tree_key)
        self.assertEqual(parked.state,r.state)
        self.assertEqual(parked.observations,r.observations)
        self.assertEqual(parked.streak,1)
        custom = p.change(parked,'world','alpha.md willow/')
        checked = custom.filter('w')
        self.assertEqual(checked.streak,2)
        self.assertFalse(checked.frozen)
        self.assertEqual(checked.check.pending,1)
        returned = checked.revisit(1)
        self.assertEqual(returned.tree_key,r.tree_key)
        self.assertEqual(returned.state,checked.state)
        answer = returned.filter('r')
        self.assertEqual(answer.streak,0)
        self.assertFalse(answer.deferred)
        self.assertNotEqual(answer.top,checked.top)

    def test_teacher_edits_and_undo(self):
        r = p.initial().learn('z')
        tree = p.change(r,'world','"My file.txt" box/sub/note.md vacant/')
        self.assertEqual(tree.data['counts'],[3,1,2,1])
        moved = p.change(tree,'mv','box folder')
        moved = p.change(moved,'mv','"My file.txt" folder/doc.txt')
        self.assertIn('folder/sub/note.md',moved.tree_key)
        removed = p.change(moved,'rm','folder')
        self.assertEqual(removed.tree_key,('vacant/',))
        self.assertEqual(removed.state,r.state)
        self.assertEqual(removed.observations,r.observations)
        self.assertEqual(p.change(removed,'empty','').tree_key,())
        self.assertEqual(tree.change(tree.step,tree.additions).tree_key,tree.tree_key)
        out=self.transcript('world leaf.md\nmv leaf.md pond.md\nundo\ntree\nq\n')
        self.assertIn('leaf.md',out.split('Your folder')[-1])

    def test_teacher_paths_are_local(self):
        r = p.initial()
        for op, arg in [('world','../outside'), ('world','dir//name'),
                        ('world','/tmp/name'),('world','a a/b'),('world','./'),
                        ('rm','..'),('mv','znew5 ../sibling'),('mv','znew6 znew5'),
                        ('mv','0extra3 0extra3/child'), ('rm','/')]:
            with self.subTest(op=op,arg=arg), self.assertRaises(ValueError):
                p.change(r,op,arg)

    def test_manual_freeze_and_undo(self):
        out = self.transcript('z\nfreeze\nundo\nm\nq\n')
        self.assertIn('Frozen  ·  by request',out)
        self.assertIn('Corrected.',out)
        self.assertIn('Test folder 2',out)

    def test_miss_resets_streak(self):
        r = p.initial().learn(10)
        # A top-level file raises both the entry and file counts by one.
        first = r.change(7,(('file','extra.txt'),))
        self.assertEqual(first.guess,11)
        lead = first.filter(11)
        self.assertEqual(lead.streak,1)
        # An empty folder now separates those two rules.
        alternate = lead.change(8,())
        self.assertEqual(alternate.guess,10)
        other = alternate.filter(11)
        self.assertFalse(other.frozen)
        self.assertEqual(other.streak,0)
        self.assertNotEqual(other.top,r.top)

    def test_disposable_edits(self):
        for path in ['..','dir/../test','./x','/tmp','x//y']:
            with self.assertRaises(ValueError):
                p.example(7,[('file',path)])
        with p.fixture(7,[('file','abc/test.txt')]) as (_,home,_):
            self.assertTrue((home/'abc/test.txt').exists())
        self.assertFalse(home.exists())


if __name__=='__main__':
    unittest.main()
