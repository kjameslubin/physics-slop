"""Small exact-rational LP feasibility driver using Z3's simplex solver."""
import re
from fractions import Fraction as F
from subprocess import run


class LP:
    def __init__(self):
        self.names, self.rows = [], []

    def variables(self, label, count):
        out = [label + str(i) for i in range(count)]
        self.names.extend(out)
        return out

    @staticmethod
    def literal(x):
        x = F(x)
        s = str(abs(x.numerator))
        if x.denominator != 1:
            s = f'(/ {s} {x.denominator})'
        return f'(- {s})' if x < 0 else s

    def bound(self, var, row, offset, tol):
        terms = [f'(* {self.literal(c)} {v})' for v,c in zip(var,row,strict=True) if c]
        lhs = '(+ 0 ' + ' '.join(terms) + ')'
        self.rows.extend([f'(assert (<= {lhs} {self.literal(tol-offset)}))',
                          f'(assert (>= {lhs} {self.literal(-tol-offset)}))'])

    def solve(self):
        src = ['(set-logic QF_LRA)', '(set-option :pp.decimal false)']
        src += [f'(declare-const {x} Real)' for x in self.names]
        src += self.rows + ['(check-sat)', '(get-value (' + ' '.join(self.names) + '))']
        p = run(['z3','-in'],input='\n'.join(src),text=True,capture_output=True,timeout=12)
        if p.stdout.startswith('unsat\n'):
            return None
        if p.returncode or not p.stdout.startswith('sat\n'):
            raise ValueError((p.stdout[:500],p.stderr))
        items = re.findall(r'\(|\)|[^()\s]+',p.stdout[4:].replace('.0',''))[::-1]
        def read():
            a = items.pop()
            if a != '(':
                return a
            parts = []
            while items[-1] != ')':
                parts.append(read())
            items.pop()
            return parts
        def number(x):
            if isinstance(x,str):
                return F(x)
            if x[0] == '-':
                return -number(x[1])
            assert x[0] == '/'
            return number(x[1])/number(x[2])
        result = {name:number(val) for name,val in read()}
        assert set(result) == set(self.names)
        return result
