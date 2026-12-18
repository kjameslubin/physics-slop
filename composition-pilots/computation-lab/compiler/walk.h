/* Back end for sparse table walks. No application-specific column numbers. */
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

typedef uint32_t id;
typedef int64_t score;
typedef struct { id n, *key; score *w; } Vec;
typedef struct {
    id n, width, maxid, *t;
    id **off, **post, *saved, ns;
    unsigned char *mark;
    Vec v[2];
} Walk;

void release(Walk *w) {
    if (!w) return;
    for (id c=0;c<w->width;c++) {
        if (w->off) free(w->off[c]);
        if (w->post) free(w->post[c]);
    }
    for (int i=0;i<2;i++) { free(w->v[i].w); free(w->v[i].key); }
    free(w->off); free(w->post); free(w->saved); free(w->mark); free(w);
}

/* Input is borrowed from a Python array which stays alive for this handle. */
Walk *prepare(id *t, id n, id width, id maxid, id columns) {
    Walk *w=calloc(1,sizeof(Walk));
    if (!w) return NULL;
    w->t=t; w->n=n; w->maxid=maxid; w->width=width;
    id capacity=(maxid>n?maxid:n)+2;
    w->saved=malloc(sizeof(id)*capacity);
    w->mark=calloc(capacity,1);
    w->off=calloc(width,sizeof(id*)); w->post=calloc(width,sizeof(id*));
    if (!w->saved || !w->mark || !w->off || !w->post) goto fail;
    for (int i=0;i<2;i++) {
        w->v[i].key=malloc(sizeof(id)*capacity);
        w->v[i].w=calloc(capacity,sizeof(score));
        if (!w->v[i].key || !w->v[i].w) goto fail;
    }
    for (id c=0;c<width;c++) if (columns & (1u<<c)) {
        id *o=w->off[c]=calloc(maxid+2,sizeof(id));
        id *idx=w->post[c]=malloc(sizeof(id)*n);
        if (!o || !idx) goto fail;
        for (id r=0;r<n;r++) o[t[r*width+c]+1]++;
        for (id j=1;j<=maxid+1;j++) o[j]+=o[j-1];
        id *pos=malloc(sizeof(id)*(maxid+1));
        if (!pos) goto fail;
        memcpy(pos,o,sizeof(id)*(maxid+1));
        for (id r=0;r<n;r++) idx[pos[t[r*width+c]]++]=r;
        free(pos);
    }
    return w;
fail:
    release(w); return NULL;
}

static inline void reset(Vec *a) {
    for (id i=0;i<a->n;i++) a->w[a->key[i]]=0;
    a->n=0;
}
static inline void add(Vec *a,id key,score x) {
    if (!a->w[key]) a->key[a->n++]=key;
    a->w[key]+=x;
}
static inline void save(Walk *w,Vec *a) {
    w->ns=a->n;
    for(id i=0;i<a->n;i++) { id k=a->key[i]; w->mark[k]=1; w->saved[i]=k; }
}
static inline void mask(Walk *w,Vec *a) {
    id stop=0;
    for(id i=0;i<a->n;i++) {
        id k=a->key[i];
        if(w->mark[k]) a->w[k]=0;
        else a->key[stop++]=k;
    }
    a->n=stop;
    for(id i=0;i<w->ns;i++) w->mark[w->saved[i]]=0;
    w->ns=0;
}
static inline void rows(Walk *w,Vec *a,Vec *b,id col) {
    id *off=w->off[col], *post=w->post[col];
    for(id i=0;i<a->n;i++) {
        id k=a->key[i]; score x=a->w[k];
        for(id j=off[k];j<off[k+1];j++) add(b,post[j],x);
    }
    reset(a);
}
static inline void values(Walk *w,Vec *a,Vec *b,id col) {
    for(id i=0;i<a->n;i++) {
        id r=a->key[i];
        add(b,w->t[r*w->width+col],a->w[r]);
    }
    reset(a);
}
static inline void fused(Walk *w,Vec *a,Vec *b,id from,id to) {
    id *off=w->off[from], *post=w->post[from];
    for(id i=0;i<a->n;i++) {
        id k=a->key[i];score x=a->w[k];
        for(id j=off[k];j<off[k+1];j++) add(b,w->t[post[j]*w->width+to],x);
    }
    reset(a);
}
static inline void negate(Vec *a) {
    for(id i=0;i<a->n;i++) a->w[a->key[i]] *= -1;
}
static inline int before(Vec *a,id x,id y) {
    return a->w[x]<a->w[y] || (a->w[x]==a->w[y] && x<y);
}
/* Equivalent to repeatedly removing the minimum and writing its key. */
static inline id pops(Vec *a,id *out,id k) {
    id n=0;
    while (a->n && n<k) {
        id p=0;
        for(id j=1;j<a->n;j++) if(before(a,a->key[j],a->key[p])) p=j;
        id t=a->key[p];
        out[n++]=t; a->w[t]=0;
        a->key[p]=a->key[--a->n];
    }
    return n;
}
/* Maintain a sorted prefix of at most k entries in one pass. */
static inline id select_k(Vec *a,id *out,id k) {
    id n=0;
    for(id i=0;i<a->n;i++) {
        id x=a->key[i];
        if(n==k && !before(a,x,out[k-1])) continue;
        id pos=n<k ? n++ : k-1;
        while(pos && before(a,x,out[pos-1])) {out[pos]=out[pos-1];pos--;}
        out[pos]=x;
    }
    return n;
}
