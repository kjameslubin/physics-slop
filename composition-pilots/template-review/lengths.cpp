struct Rule {
    int left,right;
    set<int> matches;
};
struct Shape{
    string mask;
    int n;
    vector<Rule> options;
};
struct Flexible{
    vector<Shape> shapes;
    vector<unsigned char> data[6][6];
    vector<Word> part[6][6];
    int best=-1,choice=-1;
    List active;
    int count()const{return best<0?0:int(shapes[best].options[choice].matches.size());}
    string label() const{
        if(best<0)return "-";
        auto &r=shapes[best].options[choice];
        return shapes[best].mask+to_string(r.left)+to_string(r.right);
    }
    void init(const vector<Word>& past,int hint){
        map<Word,set<Word>> known;
        for(auto &p:past)for(int j:{0,1})known[canon(p.substr(j,6))].insert(canon(p));
        for(int n=1;n<=5;++n){
            if(hint && n!=hint && 6-n!=hint)continue;
            int size=1;
            for(int i=0;i<n;++i)size*=6;
            for(int j=0;j<=6-n;++j){
                data[n][j].assign(size,0);
                for(auto &group:known)if(group.second.size()>=3){
                    for(auto &p:{group.first,exchange(group.first)}){
                        Word slice=p.substr(j,n);
                        int key=0;
                        for(char x:slice)key=key*6+(x-'0');
                        if(!data[n][j][key])part[n][j].push_back(slice);
                        data[n][j][key]=1;
                    }
                }
            }
        }
        int size=0;
        for(int n=1;n<=3;++n){
            if(hint && n!=hint)continue;
            string m=string(n,'A')+string(6-n,'B')+"X";
            do{
                if(n==3 && m[m.find_first_not_of('X')]!='A')continue;
                Shape s{m,n,{}};
                for(int l=0;l<=6-n;++l)for(int r=0;r<=n;++r){
                    s.options.push_back({l,r,{}});++size;
                }
                shapes.push_back(std::move(s));
            }while(next_permutation(m.begin(),m.end()));
        }
        if(size!=(hint==0?3199:hint==1?504:hint==2?1575:1120))throw runtime_error("shape count");
    }
    void observe(const Word &p){
        int old=best,previous=choice;
        for(int j=0;j<int(shapes.size());++j){
            auto &s=shapes[j];
            int u=0,v=0;
            for(int k=0;k<7;++k){
                if(s.mask[k]=='A')u=u*6+(p[k]-'0');
                if(s.mask[k]=='B')v=v*6+(p[k]-'0');
            }
            for(int i=0;i<int(s.options.size());++i){
                auto &r=s.options[i];
                if(!data[s.n][r.left][u]||!data[6-s.n][r.right][v])continue;
                r.matches.insert(u*7776+v);
                if(r.matches.size()>=4 && int(r.matches.size())>count()){
                    best=j; choice=i;
                }
            }
        }
        if(best==old && previous==choice)return;
        auto &s=shapes[best];
        auto &r=s.options[choice];
        set<Word> words;
        for(auto &u:part[s.n][r.left])for(auto &v:part[6-s.n][r.right])for(char fill='0';fill<='5';++fill){
            int a=0,b=0;
            Word q;
            for(char c:s.mask)q.push_back(c=='A'?u[a++]:c=='B'?v[b++]:fill);
            words.insert(q);
        }
        active=List{};
        active.make(words);
    }
};
