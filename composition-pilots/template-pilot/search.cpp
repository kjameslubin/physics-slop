// Exact, forward-only search. No generator labels or test data enter this file.
#include <algorithm>
#include <array>
#include <chrono>
#include <cmath>
#include <cstdint>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <map>
#include <numeric>
#include <set>
#include <stdexcept>
#include <string>
#include <vector>
using namespace std;
using Clock=chrono::steady_clock;
using Word=string;
struct State {int a,b,d;};
struct Row {State x; int u,v; State y;};
static_assert(sizeof(Row)==32);
using Task=array<Row,64>;
struct Count {long long steps=0,screen=0,checked=0;};
inline State applyOp(State x,int t,const Row &r){
    int c=t%2?r.v:r.u;
    int h=t<2?x.a/2+x.b+c:t<4?max(0,x.a)-x.d+c:
                  clamp(x.a,-500000,500000)+(x.b>0?x.d:-x.d)-c;
    return {x.b,x.d,h};
}
inline bool eq(State a,State b){return a.a==b.a && a.b==b.b && a.d==b.d;}
struct Solver{
    const Task &task;
    Count bill;
    Word word=Word(7,'0');
    explicit Solver(const Task &r):task(r){}
    bool verify(const Word &p){
        ++bill.checked;
        for(int i=1;i<64;i++){
            State x=task[i].x;
            for(char a:p) x=applyOp(x,a-'0',task[i]);
            bill.steps+=7;
            if(!eq(x,task[i].y))return false;
        }
        word=p;
        return true;
    }
    template<int d> bool raw(State h){
        if constexpr(d==7){
            ++bill.screen;
            return eq(h,task[0].y) && verify(word);
        }else{
            for(int t=0;t<6;t++){
                word[d]=char('0'+t);
                ++bill.steps;
                if(raw<d+1>(applyOp(h,t,task[0])))return true;
            }
            return false;
        }
    }
};
Word exchange(Word p){
    for(auto &t:p)if(t!='?') t=char(t^1);
    return p;
}
Word canon(const Word &p){return min(p,exchange(p));}
struct List{
    vector<Word> seq;
    vector<int> common;
    int work=0;
    void make(const set<Word>& words){
        seq.assign(words.begin(),words.end());
        Word prev;
        for(const auto &p:seq){
            int j=0;
            while(j<7 && j<int(prev.size()) && p[j]==prev[j])++j;
            common.push_back(j);
            work+=7-j;
            prev=p;
        }
    }
    bool has(const Word &p) const {return binary_search(seq.begin(),seq.end(),p);}
    bool run(Solver &s) const {
        array<State,8> path;
        path[0]=s.task[0].x;
        for(size_t i=0;i<seq.size();i++){
            auto &p=seq[i];
            int k=common[i];
            for(int j=k;j<7;j++) path[j+1]=applyOp(path[j],p[j]-'0',s.task[0]);
            s.bill.steps+=7-k;
            ++s.bill.screen;
            if(eq(path[7],s.task[0].y) && s.verify(p))return true;
        }
        return false;
    }
};

enum Arm{Plain,Whole,Fragments,Edit,Learned,Open,Bandit,Neural};
const string names[]={"plain","whole","fragments","edit","learned","open","bandit","neural"};
struct Library{
    array<List,3> sets;
    int blocks=0,holes=0,examined=0;
    void build(const vector<Word>& past,Arm arm){
        if(arm==Plain)return;
        set<Word> known;
        for(auto &p:past)known.insert(canon(p));
        map<Word,int> count;
        map<Word,set<char>> fills;
        array<set<Word>,3> pools;
        for(const Word &p:known){
            if(arm==Edit){
                for(int i=0;i<7;i++)for(char a='0';a<='5';a++)if(a!=p[i]){
                    Word q=p;
                    q[i]=a;
                    pools[0].insert(q);
                    pools[0].insert(exchange(q));
                    ++examined;
                }
                continue;
            }
            set<Word> spans;
            for(int k=(arm==Fragments?2:6);k<=6;k++)for(int i=0;i+k<=7;i++){
                spans.insert(canon(p.substr(i,k)));
                ++examined;
            }
            for(auto &w:spans)++count[w];
            if(arm>=Learned)for(int i=1;i<6;i++){
                Word key=p;
                key[i]='?';
                fills[key].insert(p[i]);
                ++examined;
            }
        }
        vector<Word> pieces;
        for(const auto &pair:count)if(pair.second>=3){
            const Word &a=pair.first;
            if(a.size()==6)++blocks;
            for(const auto &w:{a,exchange(a)}){
                if(arm==Fragments)pieces.push_back(w);
                if(w.size()==6)for(char t='0';t<='5';t++){
                    pools[0].insert(t+w);
                    pools[0].insert(w+t);
                    if(arm>=Open)for(int j=1;j<6;j++)
                        pools[2].insert(w.substr(0,j)+t+w.substr(j));
                }
            }
        }
        if(arm==Fragments)for(auto &a:pieces)for(auto &b:pieces){
            ++examined;
            if(a.size()+b.size()==7)pools[0].insert(a+b);
            if(a.size()+b.size()==6)for(char t='0';t<='5';t++){
                pools[0].insert(a+b+t);
                pools[0].insert(a+t+b);
                pools[0].insert(t+a+b);
            }
        }
        for(const auto &pair:fills)if(pair.second.size()>=3){
            ++holes;
            for(char a='0';a<='5';a++){
                Word w=pair.first;
                w[w.find('?')]=a;
                pools[1].insert(w);
                pools[1].insert(exchange(w));
            }
        }
        for(int i=0;i<3;i++){
            for(int j=0;j<i;j++)for(const auto &p:pools[j])pools[i].erase(p);
            sets[i].make(pools[i]);
        }
    }
    int family(const Word &p)const{
        for(int i=0;i<3;i++)if(sets[i].has(p))return i;
        return 3;
    }
};

// Online next-family scorer. On each verified solution infer membership retrospectively.
using Vec=array<double,4>;
struct Router{
    Vec recent{.2,.2,.2,.4},prob{};
    double x[26]{},h[16]{},W[16][26]{},V[4][16]{};
    Router(){
        for(int j=0;j<16;j++)for(int k=0;k<26;k++)
            W[j][k]=.15*sin(271*(j+1)+37*(k+1));
    }
    Vec predict(const Task &task,bool neural){
        Vec ans=recent;
        if(!neural)return ans;
        fill_n(x,26,0.);
        for(auto &r:task){
            int a[5]={r.x.a,r.x.b,r.x.d,r.u,r.v};
            int b[3]={r.y.a,r.y.b,r.y.d};
            for(int j=0;j<3;j++){
                for(int k=0;k<5;k++)x[5*j+k]+=double(a[k])*b[j]/64e12;
                x[15+j]+=b[j]/64e6;
                x[18+j]+=abs(b[j])/64e6;
            }
        }
        for(int i=0;i<4;i++)x[21+i]=recent[i];
        x[25]=1;
        for(int j=0;j<16;j++){
            double u=0;
            for(int k=0;k<26;k++)u+=W[j][k]*x[k];
            h[j]=tanh(u);
        }
        double sum=0;
        for(int i=0;i<4;i++){
            double z=0;
            for(int j=0;j<16;j++)z+=V[i][j]*h[j];
            sum+=ans[i]=(recent[i]+.00001)*exp(clamp(z,-8.,8.));
        }
        for(double &p:ans)p/=sum;
        prob=ans;
        return ans;
    }
    void feedback(int solved,bool neural){
        if(neural){
            for(int j=0;j<16;j++){
                double delta=0;
                for(int i=0;i<4;i++){
                    double err=prob[i]-(i==solved);
                    delta+=err*V[i][j];
                    V[i][j]-=.05*err*h[j];
                }
                for(int k=0;k<26;k++)W[j][k]-=.05*delta*(1-h[j]*h[j])*x[k];
            }
        }
        for(int i=0;i<4;i++)recent[i]=.82*recent[i]+.18*(i==solved);
    }
    array<int,4> order(const Library &lib,const Task& task,bool neural){
        Vec p=predict(task,neural);
        // Rank predicted probability per estimated traversal cost. Primitive solver
        // expected to examine half the full tree, plus a final verification.
        for(int i=0;i<3;i++)p[i]=lib.sets[i].work?p[i]/(lib.sets[i].work+441):-1.;
        p[3]/=167961+441;
        array<int,4> q{0,1,2,3};
        stable_sort(q.begin(),q.end(),[&](int a,int b){return p[a]>p[b];});
        return q;
    }
};
long long elapsed(Clock::time_point t){return chrono::duration_cast<chrono::nanoseconds>(Clock::now()-t).count();}
struct Record{
    Word result;
    Count cost;
    int family=3,order=0,attempt=0;
    long long ns=0,build=0;
};
int main(int argc,char**argv){
    const int seeds[8]={17,29,43,61,83,101,127,149};
    ifstream input("training.bin",ios::binary);
    ofstream scores("runs.csv"),catalog("catalog.csv"),patterns("candidates.csv");
    scores<<"seed,arm,rep,i,result,steps,screen,checks,family,order,attempt,ns,build_ns\n";
    catalog<<"seed,arm,rep,blocks,holes,proposals,n0,n1,n2,work0,work1,work2,build_ns\n";
    patterns<<"seed,arm,group,program\n";
    for(int s=0;s<8;s++){
        vector<Task> data(256);
        if(!input.read((char*)data.data(),256*sizeof(Task)))throw runtime_error("train file");
        for(int rep=0;rep<3;rep++)for(int ordinal=0;ordinal<8;ordinal++){
            Arm arm=Arm((s+rep)%2?7-ordinal:ordinal);
            vector<Record> stats(256);
            vector<Word> past;
            Library lib;
            Router router;
            for(int i=0;i<256;i++){
                auto &r=stats[i];
                auto start=Clock::now();
                Solver solver(data[i]);
                bool ok=false;
                if(i>=64 && arm!=Plain){
                    array<int,4> q{0,1,2,3};
                    if(arm>=Bandit)q=router.order(lib,data[i],arm==Neural);
                    for(int g:q)r.order=r.order*10+g+1;
                    for(int g:q){
                        if(g==3)break;
                        if(lib.sets[g].seq.empty())continue;
                        r.attempt|=1<<g;
                        if(lib.sets[g].run(solver)){
                            ok=true;
                            r.family=g;
                            break;
                        }
                    }
                }
                if(!ok)ok=solver.raw<0>(solver.task[0].x);
                if(!ok)throw runtime_error("no matching program");
                if(i<64 && arm!=Plain)past.push_back(solver.word);
                if(i>=64 && arm>=Bandit)router.feedback(lib.family(solver.word),arm==Neural);
                if(i==63 && arm!=Plain){
                    auto t=Clock::now();
                    lib.build(past,arm);
                    r.build=elapsed(t);
                }
                r.ns=elapsed(start);
                r.result=solver.word;
                r.cost=solver.bill;
            }
            long long total=0;
            for(int i=0;i<256;i++){
                auto &r=stats[i];
                total+=r.ns;
                scores<<seeds[s]<<','<<names[arm]<<','<<rep<<','<<i+1<<','<<r.result<<','
                      <<r.cost.steps<<','<<r.cost.screen<<','<<r.cost.checked<<','<<r.family<<','
                      <<r.order<<','<<r.attempt<<','<<r.ns<<','<<r.build<<'\n';
            }
            catalog<<seeds[s]<<','<<names[arm]<<','<<rep<<','<<lib.blocks<<','<<lib.holes<<','<<lib.examined;
            for(auto &l:lib.sets)catalog<<','<<l.seq.size();
            for(auto &l:lib.sets)catalog<<','<<l.work;
            catalog<<','<<stats[63].build<<'\n';
            if(rep==0)for(int k=0;k<3;k++)for(const auto &p:lib.sets[k].seq)
                patterns<<seeds[s]<<','<<names[arm]<<','<<k<<','<<p<<'\n';
            if(rep==1)cout<<seeds[s]<<" "<<names[arm]<<" "<<total*1e-6<<" ms"<<endl;
        }
    }
}
