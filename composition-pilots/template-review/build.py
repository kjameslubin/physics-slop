"""Build a review executable in a temporary directory. Leave source files unchanged."""
from pathlib import Path
import subprocess,sys
D=Path(__file__).resolve().parent
BASE=D.parent/'template-pilot'
raw=(BASE/'search.cpp').read_text().split('int main(')[0]
layout=(BASE/'layout.cpp').read_text().split('int main(')[0]
def substitute(a,b):
    global raw
    assert raw.count(a)==1
    raw=raw.replace(a,b)

substitute('if(raw<d+1>(applyOp(h,t,task[0])))return true;', '''State next=applyOp(h,t,task[0]);
                if constexpr(d==4){ if(next.d!=task[0].y.a) continue; }
                if constexpr(d==5){ if(next.d!=task[0].y.b) continue; }
                if(raw<d+1>(next))return true;''')
substitute('vector<int> common;', 'vector<int> common,after5,after6;')
substitute('            prev=p;\n        }','''            prev=p;
        }
        int n=int(seq.size());
        after5.resize(n);
        after6.resize(n);
        for(int i=n-1;i>=0;--i){
            after5[i]=i+1<n && common[i+1]>=5 ? after5[i+1] : i+1;
            after6[i]=i+1<n && common[i+1]>=6 ? after6[i+1] : i+1;
        }''')
substitute('''for(size_t i=0;i<seq.size();i++){
            auto &p=seq[i];
            int k=common[i];
            for(int j=k;j<7;j++) path[j+1]=applyOp(path[j],p[j]-'0',s.task[0]);
            s.bill.steps+=7-k;
            ++s.bill.screen;
            if(eq(path[7],s.task[0].y) && s.verify(p))return true;
        }''','''for(int i=0;i<int(seq.size());){
            const auto &p=seq[i];
            const Row &r=s.task[0];
            int k=common[i];
            for(int j=k;j<5;++j)path[j+1]=applyOp(path[j],p[j]-'0',r);
            s.bill.steps+=max(5-k,0);
            if(path[5].d!=r.y.a){ i=after5[i];continue; }
            if(k<=5){path[6]=applyOp(path[5],p[5]-'0',r);++s.bill.steps;}
            if(path[6].d!=r.y.b){ i=after6[i];continue; }
            path[7]=applyOp(path[6],p[6]-'0',r);
            ++s.bill.steps;
            ++s.bill.screen;
            if(eq(path[7],r.y) && s.verify(p))return true;
            ++i;
        }''')
body=(D/'driver.cpp').read_text()
subprocess.run(['clang++','-std=c++17','-O3','-ffp-contract=off','-x','c++','-','-o',sys.argv[1]],input=raw+layout+body,text=True,check=True)
