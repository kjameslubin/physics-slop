
int main(int argc,char**argv){
    if(argc!=3)return 1;
    ifstream input(argv[1],ios::binary);
    ofstream scores(argv[2]);
    scores<<"stream,mode,rep,i,result,steps,screen,checks,family,ns,build_ns,before,after\n";
    for(int s=0;s<8;++s){
        vector<Task> data(256);
        if(!input.read((char*)data.data(),256*sizeof(Task)))throw runtime_error("input missing");
        for(int rep=0;rep<5;++rep)for(int idx=0;idx<3;++idx){
            int method=(s+rep)%2?2-idx:idx;
            vector<Word> past;
            Library lib;
            Arrangement layout;
            for(int i=0;i<256;++i){
                string before=layout.label();
                auto start=Clock::now();
                Solver solver(data[i]);
                int family=3;
                long long build=0;
                if(i>=64 && method){
                    for(int k=0;k<3;k++)if(!lib.sets[k].seq.empty()){
                        if(lib.sets[k].run(solver)){family=k;break;}
                    }
                    if(method==2 && family==3 && layout.winner>=0){
                        if(layout.active.run(solver))family=4;
                    }
                }
                if(family==3 && !solver.raw<0>(data[i][0].x))throw runtime_error("no solution");
                if(i<64 && method)past.push_back(solver.word);
                if(i==63 && method){
                    auto t=Clock::now();
                    lib.build(past,Open);
                    if(method==2)layout.init(past);
                    build=elapsed(t);
                }
                if(i>=64 && method==2 && family>=3)layout.observe(solver.word);
                long long duration=elapsed(start);
                scores<<s<<','<<method<<','<<rep<<','<<i+1<<','<<solver.word<<','
                      <<solver.bill.steps<<','<<solver.bill.screen<<','<<solver.bill.checked<<','
                      <<family<<','<<duration<<','<<build<<','<<before<<','<<layout.label()<<'\n';
            }
        }
    }
}
