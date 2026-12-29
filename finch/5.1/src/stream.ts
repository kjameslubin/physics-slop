// Causal hard attention. Nothing in this module reads text. The sparse key
// index implements a dot product of one-hot vectors. Values are numeric
// tensors from the model plus the user's local associative memory.
import {Frame,Fact,Feature as X,Model,Noun,Path,Slot as P} from "./types"
import {Recurrent,Vector} from "./model"
// Suppress superseded values at the readout of the fixed memory. This
// mask is shared by raw attention, conversation and relation propagation.
export function masked(m:Model,ref:Fact,local:Fact[]){
 const [s,r,o]=ref
 return local.some(([a,f,b])=>s===a&&((f===r&&(b===o||m.rel[r].features[2]))||
   b===o&&(f===m.cues.negate[r]||m.cues.negate[f]===r)))
}
export function bind(m:Model,A:Noun,B:Noun,ref:Fact,flags:number[]):Vector{
 const rel=m.rel[ref[1]],v=rel.forms[A.agree]
 const ports:number[]=[],x=Array<number>(X.N).fill(0)
 for(const [j,t] of m.lm.constants)ports[j]=t
 A.words.forEach((t,j)=>ports[P.S+j]=t);B.words.forEach((t,j)=>ports[P.O+j]=t)
 x[X.SLast+A.words.length-1]=1
 if(B.words.length)x[X.OLast+B.words.length-1]=1
 else x[X.Empty]=1
 ports[P.SDet]=A.det;ports[P.ODet]=B.det;ports[P.Pronoun]=A.pro
 ports[P.V]=v[0];ports[P.V2]=v[1];ports[P.V3]=v[2];ports[P.Stem]=rel.forms[1][0]
 x[X.Modal]=rel.features[0];x[X.Adverb]=rel.features[1]
 x[X.Strength]=ref[3];x[X.SDet]=+!!A.det;x[X.ODet]=+!!B.det
 x.splice(X.Question,flags.length,...flags)
 return {inputs:x,destinations:ports}
}
export function ordering(vector:Vector,frame:Frame,i:number,count:number,causal:boolean){
 const x=vector.inputs,p=vector.destinations
 x[X.Chain]=1;x[X.Next]=+(i===1);x[X.Last]=+(i===2);x[X.Final]=+(i===count-1)
 x[X.LinkPronoun]=frame.pro;x[X.HasReason]=+(i===0&&causal)
 x[X.Modal]=0;x[X.Adverb]=0
 p[P.V]=frame.v;p[P.V2]=p[P.V3]=0
 return vector
}
export class Stream {
 net:Recurrent
 private last=0
 private keys=new Map<number,Path[]>()
 private activated=false
 offset=0
 active:Path[]=[]
 constructor(private m:Model,private noun:(id:number)=>Noun,private size:number,memory:Fact[],personal:Path[]=[]){
   this.net=new Recurrent(m.net,[],size,m.lm)
   for(const row of personal){
     const k=row.key[0]
     if(!this.keys.has(k))this.keys.set(k,[])
     this.keys.get(k)!.push(row)
   }
   for(const ref of memory){
     const key=noun(ref[0]).words
     if(!this.keys.has(key[0]))this.keys.set(key[0],[])
     this.keys.get(key[0])!.push({ref,key})
   }
 }
 feed(id:number){
   const m=this.m,lm=m.lm
   if(!this.activated||this.net.inspect(id).link<0){
     const lexical=lm.back[id],learned=this.keys.get(id)??[]
     const local=learned.map(p=>p.ref)
     const spans=learned.filter(x=>x.frame)
     const hits=spans.length?spans:learned.concat((lm.first[id]??[]).map(i=>lm.channels[i]).filter(p=>!masked(m,p.ref,local)))
     if(!hits.length&&lexical)hits.push({key:[id],ref:lexical})
     if(hits.length){
       this.offset=this.active.length
       const selection=hits.slice(0,lm.capacity)
       this.active.push(...selection)
       const rows=selection.map(({ref,shape,frame,sequence:seq,count,causal})=>{
         if(frame&&seq)return ordering(bind(m,this.noun(frame.a),this.noun(frame.b),ref,[]),frame,seq,count!,!!causal)
         const a=shape??this.noun(ref[0]),b=this.noun(ref[2])
         const ix=b.words.length-1,p=lm.inflect[b.words[ix]]
         const from={...a,det:a.det===this.last?this.last:0}
         const to=a.agree&&shape&&m.rel[ref[1]].features[2]&&b.det&&p?
           {...b,det:0,words:b.words.slice(0,ix).concat(p)}:b
         const v=bind(m,from,to,ref,[])
         return frame?ordering(v,frame,0,count!,!!causal):v
       })
       this.net=new Recurrent(m.net,rows,this.size,lm)
       if(this.last&&selection.some(p=>(p.shape??this.noun(p.ref[0])).det===this.last)){this.net.distribution(0);this.net.feed(this.last)}
       this.net.distribution(0)
       this.activated=true
     }
   }
   this.net.feed(id)
   this.last=id
 }
}
