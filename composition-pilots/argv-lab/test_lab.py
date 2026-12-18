"""Checks run on separate data. No teaching from the user's lesson."""
from collections import Counter
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
import shlex
import tempfile
import unittest
from unittest.mock import patch

import lab
import learner
import judge

SCRATCH={'set': 'one\ntwo\nthree\none\n', 'other': 'one\nbone\nOne\n'}
REQUESTS = [
    ('grep one set', 'one\none\n'),
    ('grep -i one set', 'two\nthree\n'),
    ('grep -c one set', 'one\none\n'),
    ('grep -v one other', 'one\nbone\n'),
]


class Tests(unittest.TestCase):
    def setUp(self):
        self.output=StringIO()
        self.redirect=redirect_stdout(self.output)
        self.redirect.__enter__()
        self.addCleanup(self.redirect.__exit__,None,None,None)

    def test_factored_updates_against_exhaustive(self):
        # On a small vocabulary explicitly instantiate every single AST.
        with patch.multiple(learner,KEYS=('raw','lower'),TESTS=('equal','contains'),
                            OUTPUTS=('lines','reverse')):
            space=learner.Space('icv')
            pool=[learner.Program(*r,*c) for r in space.rows for c in space.columns]
            self.assertEqual(len(pool),space.initial.count)
            state=space.initial
            for command,answer in REQUESTS:
                req=lab.parse(shlex.split(command)[1:],SCRATCH)
                votes=Counter(p.predict(req) for p in pool)
                self.assertEqual(space.votes(state,req),votes)
                pool=[p for p in pool if p.predict(req)==answer]
                self.assertTrue(pool)
                state=space.fit(state,req,answer)
                self.assertEqual(len(pool),state.count)
                self.assertIn(state.lead,pool)
                def price(p):
                    return learner.num_guards((p.key,p.test,p.sense,p.output))
                self.assertEqual(price(state.lead),min(map(price,pool)))
            combined=lab.parse(['-vic','one','other'],SCRATCH)
            self.assertEqual(space.votes(state,combined),Counter(p.predict(combined) for p in pool))

    def test_meanings_can_be_reversed(self):
        s=lab.Lab(SCRATCH)
        s.handle('teach grep one set => ["one", "one"]')
        s.handle('teach grep -i one set => ["two", "three"]')
        self.assertIn('if -i then reject',' '.join(s.state.lead.describe()))
        self.assertEqual(s.state.lead.predict(lab.parse(['-i','one','other'],SCRATCH)),'bone\nOne\n')
        s.handle('teach grep -c one set => ["one", "one"]')
        self.assertEqual(s.state.lead.predict(lab.parse(['-c','one','set'],SCRATCH)),'one\none\n')

    def test_arbitrary_roles_and_flag_aliases(self):
        s=lab.Lab(SCRATCH)
        s.handle('teach grep set one => ["one", "one"]')
        self.assertEqual(s.state.lead.source,0)
        a=lab.parse(['-ivc','a','b'],SCRATCH)
        b=lab.parse(['-c','-vi','-c','a','b'],SCRATCH)
        self.assertEqual(a,b)
        self.assertEqual(lab.parse(['--','-i','set'],SCRATCH).args,('-i','set'))
        for args in (['-q','a','b'],['one'],['one','two','three']):
            with self.assertRaises(ValueError):
                lab.parse(args,SCRATCH)

    def test_no_fit_duplicate_and_undo(self):
        s=lab.Lab(SCRATCH)
        init=s.state
        s.handle('teach grep -vi one set => ["one", "one"]')
        self.assertLess(s.state.count,init.count)
        state=s.state
        for sample in ('teach grep -i -v one set => ["one", "one"]',
                       'teach grep -v -i one set => 7',
                       'teach grep one set => ["impossible value"]'):
            s.handle(sample)
            self.assertIs(s.state,state)
            self.assertEqual(len(s.steps),1)
        s.handle('undo')
        self.assertIs(s.state,init)

    def test_stdout_and_blanks(self):
        self.assertEqual(lab.label('0'),lab.label('["0"]'))
        self.assertEqual(lab.label('[]'),'')
        self.assertEqual(lab.label('[""]'),'\n')
        self.assertEqual(learner.records(' a \n\n'),(' a ',''))
        self.assertEqual(learner.records(''),())
        for x in ('null','false','-1','"oops"','[2]',r'["x\ny"]'):
            with self.assertRaises(ValueError):
                lab.label(x)

    def test_lesson_key_only(self):
        # Compare the supplied text to the system utility without creating a learner.
        files=lab.bundled()
        count=0
        for line in (lab.HERE/'lesson.txt').read_text().splitlines():
            if not line.strip() or line.startswith('#'):
                continue
            request,sep,label=line.partition('=>')
            self.assertTrue(sep)
            cmd=shlex.split(request)
            self.assertEqual(cmd[:2],['teach','grep'])
            flags=cmd[2:-2]
            self.assertIn(flags,([],['-i'],['-c'],['-v']))
            pattern,filename=cmd[-2:]
            self.assertEqual(lab.label(label.strip()),judge.reference(flags,pattern,files[filename]))
            count+=1
        self.assertEqual(count,11)

    def test_exam_inventory_only(self):
        totals=Counter()
        for flags,pattern,name,text in judge.cases():
            req=lab.parse([*flags,pattern,name],{name:text})
            self.assertNotIn(name,lab.FILES)
            self.assertNotIn(text,lab.bundled().values())
            totals[len(req.flags)]+=1
        self.assertEqual(totals,{0:8,1:24,2:24,3:8})

    def test_exam_and_inspection_do_not_teach(self):
        with tempfile.TemporaryDirectory() as root:
            s=lab.Lab(SCRATCH,Path(root))
            s.handle('teach grep one set => ["one","one"]')
            state=s.state
            sample=[([], 'bar','temp','bar\nfoo\n'),(['-v'],'bar','temp','bar\nfoo\n')]
            with patch.object(judge,'cases',return_value=sample):
                for cmd in ('history','votes grep one set','ask','grep -v one set',
                            'trace grep -i one set','exam','misses'):
                    s.handle(cmd)
            self.assertIs(s.state,state)
            self.assertEqual(len(s.steps),1)
            self.assertTrue((s.run.path/'exam-01.tsv').is_file())
            for path in s.run.path.iterdir():
                self.assertNotIn('one',path.read_text())
            first=s.run.path
            s.handle('new')
            s.handle('teach grep one set => ["one","one"]')
            self.assertNotEqual(first,s.run.path)

    def test_writes_are_virtual_and_replayable(self):
        s=lab.Lab(SCRATCH)
        s.handle('teach grep one set => ["one", "one"]')
        s.handle(r'write set "one\n"')
        s.handle('teach grep one set => ["one"]')
        self.assertEqual(len(s.steps),2)
        self.assertEqual(s.steps[0].request.data[1],SCRATCH['set'])
        with self.assertRaises(ValueError):
            s.handle('cat ../lab.py')
        with self.assertRaises(ValueError):
            s.handle('write ../outside "x"')

    def test_no_calls_during_prediction_or_teaching(self):
        with patch.object(judge.subprocess,'run',side_effect=AssertionError('reference used')):
            s=lab.Lab(SCRATCH)
            s.handle('# harmless comment')
            s.handle('')
            s.handle('teach grep one set => ["one","one"]')
            s.handle('trace grep -iv one set')
            s.handle('votes grep -c one set')
            with self.assertRaises(ValueError):
                s.handle('grep one set => 1')


if __name__=='__main__':
    unittest.main()
