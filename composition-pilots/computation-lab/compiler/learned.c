#include "walk.h"

id query0(Walk *w,id q,id *out) {
    if (!q || q>w->maxid) return 0;
    add(&w->v[0],q,1);
    save(w,&w->v[0]);
    fused(w,&w->v[0],&w->v[1],2,1);
    fused(w,&w->v[1],&w->v[0],1,2);
    mask(w,&w->v[0]);
    negate(&w->v[0]);
    id n=select_k(&w->v[0],out,5);
    reset(&w->v[0]);
    return n;
}
