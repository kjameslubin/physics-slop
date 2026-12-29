import {Kind,project,hash,unpack} from "./plastic"
import type {Work,Meaning,Sparse} from "./plastic"
import type {Lexicon} from "./encode"
import {fold,tokens} from "./types"
import {clause,content,key,root} from "./syntax"
import {clean} from "./realize"

// An example adds signed connections from lexical and relational features
// to its label. A new situation can share a predicate, agent, object,
// relation between the agent and object, or an ordered pair of words.
const axis=0x7b000000
function features(s:string){
 const f=new Map<number,string>()
 const link=(type:string,t:string,label=t)=>f.set(axis+(hash(type+":"+t)&0xffffff),label)
 const words=content(s)
 for(const w of words)link("word",w)
 for(let i=1;i<words.length;i++)link("pair",words[i-1]+" "+words[i])
 const m=clause(s,{})
 if(m){
   if(m.kind===Kind.Action){
     const v=m.extra&&!/not|n't|never/.test(m.extra)?m.extra:m.v
     const neg=/not|n't|never/.test(m.extra??"")
     const action=(neg?"not ":"")+m.v
     link("relation",action,neg?action:v)
     for(const w of content(m.b))link("object",action+":"+w,v+" … "+w)
     if(content(m.b).includes(root(m.a)))link("same",action,"the same person on each side of "+v)
   }
   for(const w of content(m.b))link("role",m.kind+":"+w,w)
 }
 return f
}
export function example(lex:Lexicon,m:Meaning){
 const r=project(lex,m)
 for(const [i] of features(m.b))r.push(i,hash(key(m.a)),m.v==="exception"?-1:1)
 return r
}
type Vote={y:string,t:string,sign:number,demo:Meaning}
export function compare(lex:Lexicon,state:Work,input:string,active:(r:Sparse)=>boolean){
 const group=clean(input).match(/^(.+?)[.!,]\s*(?:(?:would|does|is|could) (?:that|this|it) (?:be |count as |qualify as |show )?(?:(?:an? )?(?:example|case|instance) of )?(.+?)|(?:what|which) (?:is|would you call|does) (?:that|this|it)(?: illustrate| show| mean)?)\??$/i)
 const follow=clean(input).match(/^(?:would|does|is|could) (?:that|this|it) (?:be |count as |qualify as |show )?(?:(?:an? )?(?:example|case|instance) of )?(.+?)\??$/i)
 if(!group&&!follow)return
 const text=group?.[1]??state.focus.experience?.past.at(-1)?.user
 if(!text)return
 const want=group?.[2]??follow?.[1],x=features(clean(text)),possible:Vote[]=[]
 const seen=new Set<string>(),scores=new Map<string,{v:number,n:number,m:Meaning}>()
 for(const row of [...state.blocks].reverse()){
   if(row[1]!==Kind.Example||!active(row))continue
   const m=unpack(lex,row),label=key(m.a)
   if(want&&key(want)!==label)continue
   const id=label+"|"+key(m.b)
   if(seen.has(id))continue
   seen.add(id)
   for(let i=3;i<row.length;i+=3){
     const k=row[i]
     if(!x.has(k)||row[i+1]!==hash(label)||!row[i+2])continue
     const a=label+"|"+k,old=scores.get(a)
     scores.set(a,{v:(old?.v??0)+row[i+2],n:(old?.n??0)+1,m})
   }
 }
 for(const [k,{v,n,m}] of scores){
    const id=Number(k.slice(k.lastIndexOf("|")+1))
    if(Math.abs(v)>=lex.m.dialogue!.examples&&Math.abs(v)===n)
       possible.push({y:m.a,t:x.get(id)!,sign:Math.sign(v),demo:m})
 }
 const best=possible.sort((a,b)=>b.t.length-a.t.length)[0]
 if(!best||possible.some(p=>p.sign!==best.sign||p.y!==best.y)){
    if(want){
       const shared=[...scores.values()].find(a=>a.n>1)
       const same=[...state.blocks].reverse().find(r=>r[1]===Kind.Example&&active(r)&&key(unpack(lex,r).a)===key(want))
       if(same)return {fact:unpack(lex,same),reply:shared?"I see something in common, but it also occurred in a counterexample. What would decide whether this counts?":"I don't see enough in common with what you showed me. Which feature matters here?"}
    }
    return
 }
 const t=tokens(text).find(w=>root(w)===best.t)??best.t
 const sign=best.sign>0?"examples":"counterexamples"
 return {fact:best.demo,reply:"I'd tentatively "+(best.sign>0?"call that ":"rule out ")+best.y+". It shares “"+fold(t)+"” with the "+sign+" you gave me. Is that the important detail?"}
}
