#include <algorithm>
#include <cmath>
#include <cstdio>
#include <random>
#include <cstdlib>
using namespace std;
int col[32], countw[4096][4], score, n, r, limit;
inline void change(int x,int w,int f) {
    for(int l=w;l<=min(r==12?3:2,3);++l) {
        auto &c=countw[x][l];
        if (f==1) score+=!c++;
        else score-=!--c;
    }
}
void toggle(int i,int f){
    int x=col[i];
    change(x,1,f);
    for(int j=0;j<n;j++)if(j!=i) {
        int y=x^col[j]; change(y,2,f);
        if(r==12) for(int k=0;k<j;k++) if(k!=i) change(y^col[k],3,f);
    }
}
int main(int argc,char**argv) {
  if(argc!=4) return 2;
  int nt=atoi(argv[1]),tries=atoi(argv[2]),steps=atoi(argv[3]); r=nt-20; limit=1<<r;
  if (nt!=32 && nt!=29 && nt!=26) return 2;
  int best=0; mt19937 gen(42021);
  for(int rep=0;rep<tries;rep++){
    score=0;
    for (auto &row:countw) for(auto &c:row) c=0;
    change(0,0,1);
    for(n=0;n<nt;) {
        int i=n++; col[i]=(gen()%(limit-1))+1; toggle(i,1);
    }
    for (int a=0;a<steps;a++){
        int i=gen()%n,old=col[i],before=score;
        toggle(i,-1);
        col[i]=(gen()%(limit-1))+1;
        toggle(i,1);
        double T=(r==12?4.0:1.6)*pow(.02,double(a)/steps);
        if (score<before && gen()/4294967296. > exp((score-before)/T)){
            toggle(i,-1); col[i]=old; toggle(i,1);
        }
        if(score>best){
            best=score; printf("%d %.9f",best,(r==12?4.:3.)-best/double(limit));
            for(int k=0;k<nt;k++)printf(" %d",col[k]);puts("");fflush(stdout);
        }
    }
  }
}
