import {Lexicon} from "./encode"
import {fold,tokens} from "./types"

// A learned unit is a sparse matrix from semantic roles and their relative
// positions to vocabulary neurons. For open spellings a second projection
// maps a prefix and a word address to next-character neurons. Inference
// reads exactly these same coefficients after history-free restart.
export enum Kind {Category=1,Property,Action,Preference,Location,Cause,Exclusion,Name,Expression,Selection,Similarity,Prevention,Practice,Method,Story,Reading,Implication,Form,Credit,Contrast,Query,Quantity,Change,View,Feedback,Example,Extraction,Comparison,Edit,Link,Reply,Condition,Inquiry,Interest,Voice,Sequence,Outcome,Demonstration,Effect,Path,Schema,Reward}
export type Meaning={kind:Kind,a:string,v:string,b:string,scope?:string,form?:string,why?:string,extra?:string}
export type Sparse=number[] // triples (input,output,weight)
export type Binding=Meaning&{index:number,confidence:number}
export type Focus={exchange?:import("./audience").Point,behavior?:import("./effect").Decision,topicPath?:import("./effect").Thread,production?:import("./voice").Production,idea?:import("./initiative").Idea,request?:import("./curiosity").Request,experience?:import("./experience").Experience,count?:import("./quantity").CountState,patient?:string,start?:number,justified?:Meaning,draft?:string,trial?:import("./evidence").Trial,activity?:string,thread?:import("./situation").Topic,topic?:string,who?:string,awaiting?:Meaning,previous?:string,claim?:Meaning,decision?:import('./deliberation').Decision,choice?:string[],goal?:string,theme?:string,asked?:string,place?:string,action?:string,reply?:string,subjects?:string[],scene?:import("./story").Scene,step?:number}
export type Work={blocks:Sparse[],focus:Focus}
export const empty=():Work=>({blocks:[],focus:{}})
export const names=["","class","attribute","event","preference","place","reason","exception","name","construction","choice","similarity","prevention","practice","method","story","reading","inference","form","selection","contrast","question","quantity","change","view","feedback","example","extraction","comparison","edit","link","response pattern","condition","question form","conversation preference","observed speech","learned continuation","response credit","demonstration","consequence","role path","shared form","outcome forecast"]
export const hash=(s:string)=>{let y=2166136261;for(const c of s)y=Math.imul(y^c.codePointAt(0)!,16777619);return (y^(y>>>16))>>>0}
const novel=0x40000000, chars=0x80000000, roleSize=65536
const ctx=(w:number,p:string)=>((hash(p)^w)|chars)>>>0
export function readSpelling(w:number,at:(n:number)=>number|undefined,limit:number){
 let s=""
 for(let i=0;i<=limit;i++){
   const n=at(ctx(w,s))
   if(!n||n>1114112)break
   s+=String.fromCodePoint(n-1)
 }
 return s
}
export function encode(lex:Lexicon,t:string,r:Sparse){
 const id=lex.ids.get(fold(t))
 if(id!==undefined&&lex.m.words[id]===t)return id
 const w=((hash(t)&(novel-1))|novel)>>>0
 let s=""
 for(const c of [...t,""]){
    r.push(ctx(w,s),c?c.codePointAt(0)!+1:0,1)
    s+=c
 }
 return w
}
export function project(lex:Lexicon,f:Meaning){
 const r:Sparse=[0,f.kind,1]
 for(const [j,s] of [f.a,f.v,f.b,f.why,f.extra,f.scope,f.form].entries()){
   if(!s)continue
   const parts=tokens(s)
   if(parts.length>=roleSize)throw Error("Phrase too long")
   for(const [i,t] of parts.entries()){
      const w=encode(lex,t,r)
      r.push((j+1)*roleSize+i,w,1)
      // A second projection associates content with the role irrespective
      // of position. Noun overlap can retrieve a frame in either direction.
      r.push(16+j,hash(fold(t)),1/Math.sqrt(parts.length))
   }
 }
 return r
}
export function join(t:string[]){
 return t.join(" ").replace(/\$ (?=\d)/g,"$").replace(/\s+([.,;!?:)])/g,"$1").replace(/\( /g,"(").replace(/“ /g,"“").replace(/ ”/g,"”")
}
const decoded=new WeakMap<Sparse,Meaning>()
export function unpack(lex:Lexicon,r:Sparse):Meaning{
 const saved=decoded.get(r);if(saved)return saved
 const top=new Map<number,[number,number]>()
 for(let i=0;i<r.length;i+=3){
   const [a,b,c]=[r[i],r[i+1],r[i+2]]
   if(c>(top.get(a)?.[1]??0))top.set(a,[b,c])
 }
 const read=(w:number)=>{
   if(w<novel)return lex.m.words[w]??""
   return readSpelling(w,i=>top.get(i)?.[0],r.length/3)
 }
 const phrase=(j:number)=>{
    const words:string[]=[]
    for(let i=j*roleSize;top.has(i);i++)words.push(read(top.get(i)![0]))
    return join(words)
 }
 const f={kind:top.get(0)?.[0]??0,a:phrase(1),v:phrase(2),b:phrase(3),why:phrase(4)||undefined,extra:phrase(5)||undefined,scope:phrase(6)||undefined,form:phrase(7)||undefined}
 decoded.set(r,f)
 return f
}
export function activate(lex:Lexicon,blocks:Sparse[],query:string):Binding[]{
 const keys=new Set(tokens(fold(query)).map(hash))
 return blocks.map((w,index)=>{
   if(w[1]===Kind.Reading||w[1]===Kind.Feedback||w[1]>=Kind.Example)return undefined
   let confidence=0
   for(let i=0;i<w.length;i+=3)if(w[i]>=16&&w[i]<21&&keys.has(w[i+1]))confidence+=w[i+2]*(w[i]===16?2:1)
   return {...unpack(lex,w),index,confidence}
 }).filter((item):item is Binding=>item!==undefined)
}
// F8S1 consists of block widths and sparse COO projections. No journal,
// prompts, cached spellings, chat context or tokenizer changes.
export function exportBlocks(blocks:Sparse[]){
 const buf=Buffer.alloc(8+blocks.reduce((n,r)=>n+4+4*r.length,0))
 buf.writeUInt32LE(0x31533846,0);buf.writeUInt32LE(blocks.length,4)
 let j=8
 for(const r of blocks){
   buf.writeUInt32LE(r.length/3,j);j+=4
   for(let i=0;i<r.length;i++,j+=4){
     if(i%3===2)buf.writeFloatLE(r[i],j);else buf.writeUInt32LE(r[i],j)
   }
 }
 return buf
}
export function readBlocks(b:Buffer){
 if(b.length<8||b.readUInt32LE(0)!==0x31533846)throw Error("Wrong Finch snapshot format")
 const rows:Sparse[]=[]
 let p=8
 for(let i=0;i<b.readUInt32LE(4);i++){
   const n=b.readUInt32LE(p);p+=4
   if(!n||p+n*12>b.length)throw Error("Invalid block length")
   const r:Sparse=[]
   for(let j=0;j<n;j++,p+=12){
     const x=b.readUInt32LE(p),y=b.readUInt32LE(p+4),v=b.readFloatLE(p+8)
     if(!Number.isFinite(v)||Math.abs(v)>1024||!j&&(x!==0||y<1||y>=names.length))throw Error("Invalid projection")
     r.push(x,y,v)
   }
   rows.push(r)
 }
 if(p!==b.length)throw Error("Unexpected data after projections")
 return rows
}
