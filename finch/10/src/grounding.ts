import {Lexicon} from "./encode"
import {Binding,Kind as K,Meaning,Sparse,hash} from "./plastic"
import {content,root,key} from "./syntax"
import {fold} from "./types"
type Vector=Map<number,number>
const add=(x:Vector,i:number,v:number)=>x.set(i,Math.max(v,x.get(i)??0))
const axis=0x71000000
const token=(s:string)=>hash("word:"+s)
const sense=(i:number)=>hash("sense:"+i)
const cache=new WeakMap<Lexicon,Map<string,Vector>>()
const light=new Set(content("might shall want wish try trying need like get say tell ask give reply respond make feel think know would could always often also please important talk question help someone somebody person something another need anything everything really good new sometimes bad better particular example option different things one two today about now"))
function lexeme(lex:Lexicon,k:string){
 let bank=cache.get(lex)
 if(!bank){bank=new Map();cache.set(lex,bank)}
 const saved=bank.get(k)
 if(saved)return saved
 const v:Vector=new Map(),m=lex.m
 add(v,token(k),1)
 const index=Object.hasOwn(m.aliases,k)?m.aliases[k]:0
 for(const [rank,id] of (m.senses[index]??[]).slice(0,4).entries()){
    const gain=.9/(1+.24*rank)
    add(v,sense(id),gain)
    for(const j of m.concepts[id].parents){
       add(v,sense(j),gain*.64)
       for(const h of m.concepts[j].parents)add(v,sense(h),gain*.34)
    }
 }
 bank.set(k,v)
 return v
}
function firing(lex:Lexicon,s:string,links:Binding[],signal:number[]){
 const v:Vector=new Map()
 const keys=[...new Set(content(s))]
 const active=keys.filter(t=>!light.has(t))
 for(const k of active.length?active:keys){
   for(const [i,a] of lexeme(lex,k))add(v,i,a)
   for(const p of links)if(p.kind===K.Category&&key(p.a)===k){
      for(const term of content(p.b))for(const [i,a] of lexeme(lex,term))add(v,i,.95*a)
   }
 }
 signal.forEach((x,i)=>{if(x)add(v,hash("context:"+i),(i===0||i===3||i===4?2.4:1.1)*Math.sqrt(x))})
 return v
}
// Outer product of a sparse prototype and one local move unit.
// The saved row is normalized at write time. The retrieval gain measures
// coverage of the lesson rather than the length of the current utterance.
export function associate(lex:Lexicon,frame:Sparse,m:Meaning,links:Binding[],signal:number[]){
 const features=firing(lex,m.a,links,signal)
 let norm=0
 for(const value of features.values())norm+=value*value
 for(const [i,a] of features)frame.push(axis,i,Math.fround(a/(norm||1)))
}
export function activation(lex:Lexicon,q:string,links:Binding[],signal:number[]){
 const x=firing(lex,q,links,signal)
 return (frame:Sparse)=>{
   let y=0
   for(let i=0;i<frame.length;i+=3)if(frame[i]===axis)y+=frame[i+2]*(x.get(frame[i+1])??0)
   return Math.min(1.08,y)
 }
}
export function lexicalBreadth(lex:Lexicon,x:string,y:string){
 const a=lexeme(lex,root(fold(x))),b=lexeme(lex,root(fold(y)))
 let v=0
 for(const [i,n] of a)v=Math.max(v,n*(b.get(i)??0))
 return v
}
