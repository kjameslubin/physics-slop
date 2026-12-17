// Compile after the declarations in search.cpp via build.sh.
struct Hyp{
    string mask;
    int a,b;
    set<int> evidence;
};
int index3(const Word &w,int start){
    return (w[start]-48)*36+(w[start+1]-48)*6+w[start+2]-48;
}
struct Arrangement{
    vector<Hyp> h;
    vector<Word> parts[4];
    bool dict[4][216]{};
    int winner=-1,updates=0,probes=0;
    List active;
    void init(const vector<Word>& past){
        map<Word,set<Word>> count;
        for(auto &p:past)for(int start=0;start<2;start++)
            count[canon(p.substr(start,6))].insert(canon(p));
        for(auto &pair:count)if(pair.second.size()>=3)
            for(auto &p:{pair.first,exchange(pair.first)})for(int k=0;k<4;k++){
                int id=index3(p,k);
                if(!dict[k][id])parts[k].push_back(p.substr(k,3));
                dict[k][id]=true;
            }
        string m="AAABBBX";
        do{
            if(m[m.find_first_not_of('X')]!='A')continue;
            for(int a=0;a<4;a++)for(int b=0;b<4;b++)
                h.push_back({m,a,b,{}});
        }while(next_permutation(m.begin(),m.end()));
        if(h.size()!=1120)throw runtime_error("mask count");
    }
    string label() const{
        if(winner<0)return "-";
        auto &w=h[winner];
        return w.mask+to_string(w.a)+to_string(w.b);
    }
    void observe(const Word &p){
        int best=winner;
        for(int j=0;j<int(h.size());j+=16){
            auto &m=h[j].mask;
            int u=0,v=0;
            for(int k=0;k<7;k++){
                if(m[k]=='A')u=6*u+(p[k]-48);
                if(m[k]=='B')v=6*v+(p[k]-48);
            }
            for(int i=j;i<j+16;i++){
                auto &e=h[i];
                ++probes;
                if(!dict[e.a][u]||!dict[e.b][v])continue;
                e.evidence.insert(u*216+v);
                if(e.evidence.size()>=4 && (best<0||e.evidence.size()>h[best].evidence.size()))best=i;
            }
        }
        if(best==winner)return;
        winner=best;
        ++updates;
        auto &w=h[winner];
        set<Word> proposed;
        for(auto &a:parts[w.a])for(auto &b:parts[w.b])for(char t='0';t<='5';t++){
            int l=0,r=0;
            Word p;
            for(char m:w.mask)p.push_back(m=='A'?a[l++]:m=='B'?b[r++]:t);
            proposed.insert(p);
        }
        active=List{};
        active.make(proposed);
    }
};
List remove_insert(const vector<Word>& past){
    set<Word> all;
    for(Word p:past)for(int i=0;i<7;i++){
        Word k=p.substr(0,i)+p.substr(i+1);
        for(auto &q:{k,exchange(k)})for(int j=0;j<=6;j++)for(char a='0';a<='5';a++)
            all.insert(q.substr(0,j)+a+q.substr(j));
    }
    List result;
    result.make(all);
    return result;
}
int main(){
    ifstream input("layout.bin",ios::binary);
    ofstream scores("layout-runs.csv");
    scores<<"seed,arm,rep,i,result,steps,screen,checks,family,order,attempt,ns,build_ns,before,after,changes,probes\n";
    int seeds[8]={17,29,43,61,83,101,127,149};
    const string policy[4]={"plain","remove","open","layout"};
    for(int s=0;s<8;s++){
        vector<Task> data(256);
        if(!input.read((char*)data.data(),256*sizeof(Task)))throw runtime_error("train file");
        for(int rep=0;rep<3;rep++)for(int idx=0;idx<4;idx++){
            int method=(rep+s)%2?3-idx:idx;
            vector<Word> past;
            Library lib;
            Arrangement layout;
            long long duration=0;
            for(int i=0;i<256;i++){
                string before=layout.label();
                auto start=Clock::now();
                Solver solver(data[i]);
                int family=3,attempt=0;
                long long build=0;
                if(i>=64 && method){
                    for(int k=0;k<3;k++)if(!lib.sets[k].seq.empty()){
                        attempt|=1<<k;
                        if(lib.sets[k].run(solver)){family=k;break;}
                    }
                    if(method==3 && family==3 && layout.winner>=0){
                        attempt|=8;
                        if(layout.active.run(solver))family=4;
                    }
                }
                if(family==3 && !solver.raw<0>(data[i][0].x))throw runtime_error("no solution");
                if(i<64 && method)past.push_back(solver.word);
                if(i==63 && method){
                    auto t=Clock::now();
                    if(method==1)lib.sets[0]=remove_insert(past);
                    if(method>=2)lib.build(past,Open);
                    if(method==3)layout.init(past);
                    build=elapsed(t);
                }
                if(i>=64 && method==3 && family>=3)layout.observe(solver.word);
                long long ns=elapsed(start);
                duration+=ns;
                scores<<seeds[s]<<','<<policy[method]<<','<<rep<<','<<i+1<<','<<solver.word<<','
                      <<solver.bill.steps<<','<<solver.bill.screen<<','<<solver.bill.checked<<','
                      <<family<<",0,"<<attempt<<','<<ns<<','<<build<<','<<before<<','<<layout.label()<<','
                      <<layout.updates<<','<<layout.probes<<'\n';
            }
            if(rep==1)cout<<seeds[s]<<" "<<policy[method]<<" "<<duration*1e-6<<" "<<layout.label()<<endl;
        }
    }
}
