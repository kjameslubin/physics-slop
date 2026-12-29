import type {Lexicon} from "./encode"
import {fold,tokens} from "./types"
import {hash,Kind,readSpelling,encode,Sparse} from "./plastic"

// Local conditional association. Each observed token connects to several
// simultaneous context features. Lexical identity, preceding form and
// grammatical class back off to more widely shared contexts.
const base=0x10000000
const key=(tag:number,value:string)=>base*(tag+1)+(hash(value)&0x0fffffff)
function channels(seq:string[],classes:number[]){
 const a=seq.at(-1)??"^", b=seq.at(-2)??"^", c=seq.at(-3)??"^"
 const i=classes.at(-1)??-1,j=classes.at(-2)??-1
 return [key(0,a),key(1,b+" "+a),key(2,c+" "+b+" "+a),key(3,j+" "+i),key(4,b+" "+i),key(5,j+" "+a)]
}
export function exposure(lex:Lexicon,text:string,frame:Sparse=[0,Kind.Reading,1]){
 const cells=new Map<number,Map<number,number>>(),dynamic=new Map<string,number>()
 const store=(x:number,y:number)=>{
    let row=cells.get(x)
    if(!row){row=new Map();cells.set(x,row)}
    row.set(y,Math.min(1024,(row.get(y)??0)+1))
 }
 function train(line:string){
    const sequence:string[]=[],classes:number[]=[]
    for(const word of tokens(fold(line)).concat("∎")){
       let id=lex.ids.get(word)??dynamic.get(word)
       if(id==null){id=encode(lex,word,frame);dynamic.set(word,id)}
       for(const x of channels(sequence,classes))store(x,id)
       sequence.push(word);classes.push(lex.m.net.classes[id]??3)
    }
 }
 for(const line of text.split(/(?<=[.!?])\s+|\n+/))if(line.trim())train(line)
 for(const [x,row] of cells)for(const [y,n] of row)frame.push(x,y,n)
 return frame
}
type Weights=Map<number,Map<string,number>>
const indexed=new WeakMap<Sparse,Weights>()
function decode(lex:Lexicon,r:Sparse){
 const prev=indexed.get(r);if(prev)return prev
 const mat:Weights=new Map(),symbols=new Map<number,number>(),cache=new Map<number,string>()
 for(let i=0;i<r.length;i+=3)if(r[i]>=0x80000000)symbols.set(r[i],r[i+1])
 for(let i=0;i<r.length;i+=3){
    const x=r[i],id=r[i+1],n=r[i+2];if(x<base||x>=7*base)continue
    let word=cache.get(id)
    if(word===undefined){
       word=lex.m.words[id]??readSpelling(id,k=>symbols.get(k),symbols.size)
       cache.set(id,word)
    }
    if(!word)continue
    let row=mat.get(x)
    if(!row){row=new Map();mat.set(x,row)}
    row.set(word,n)
 }
 indexed.set(r,mat)
 return mat
}
export type LexicalReadout={blocks:Sparse[],words:Set<string>,read:(seq:string[])=>Map<string,number>}
export function readout(lex:Lexicon,blocks:Sparse[]):LexicalReadout{
 const weights=blocks.map(b=>decode(lex,b))
 const words=new Set<string>()
 for(const m of weights)for(const row of m.values())for(const w of row.keys())if(!lex.ids.has(fold(w)))words.add(w)
 const read=(prefix:string[])=>{
    const seq=prefix.slice(-3).map(fold),ids=seq.map(s=>lex.m.net.classes[lex.ids.get(s)??-1]??3)
    const ks=channels(seq,ids)
    const result=new Map<string,number>()
    for(const [j,k] of ks.entries()){
       const counts=new Map<string,number>()
       let z=0
       for(const m of weights){
         const row=m.get(k);if(!row)continue
         for(const [w,v] of row){counts.set(w,(counts.get(w)??0)+v);z+=v}
       }
       if(z===0)continue
       const gain=[3.4,4.8,7,.6,1.25,1.5][j]
       for(const [word,count] of counts){
          const delta=gain*Math.sqrt(count/z)*Math.min(1.5,.8+.3*Math.log2(1+count))
          result.set(fold(word),(result.get(fold(word))??0)+delta)
       }
    }
    return result
 }
 return {blocks,words,read}
}
