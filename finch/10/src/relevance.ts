import {Meaning,hash,Binding,Work,Kind as K,Sparse} from "./plastic"
import {Plan,clean} from "./realize"
import {fold} from "./types"
import {content,key} from "./syntax"

// Compare roles in an earlier answer with details that the current
// speaker actually supplied. The feedback channel is independent of
// chronological row numbers and the identities of particular people.
type Relation="participant"|"predicate"|"object"|"reason"|"older"|"specific"|"bound"|"supplied"|"generic"|"category"|"locate"|"name"|"unanchored"
export type Evidence={signal:number[],strength:number,from:number}
const names:Relation[]=["participant","predicate","object","reason","older","specific","bound","supplied","generic","category","locate","name","unanchored"]
const axis=0x7d000000
export function priors(){
 return Object.fromEntries(names.map((k,i)=>[hash(k),[2,1.5,2,2,-2,-1,4,.5,-1,1,1.5,3,-15][i]]))
}
const intersects=(s:string,words:Set<string>)=>content(s).some(t=>words.has(t))
export function alignment(input:string,fact:Meaning,index:number,first:number,weights:Record<number,number>):Evidence{
 const q=clean(input).split(/[.!?]\s+/).at(-1)!,words=new Set(content(q))
 const a=intersects(fact.a,words),b=intersects(fact.b,words),v=intersects(fact.v,words)
 const why=intersects(fact.why??"",words)
 const prior=index<first
 const generic=/^(?:i|you|we|it|they|that|someone|anyone)$/i.test(fact.a)
 const specific=/^(?:why|what|who|how|which|does|did|do|is|has|can|could|would|should|where|when|tell|give)\b/i.test(q)
 const direct=/^(?:(?:can|could|would) you )?(?:tell me about|what (?:is|are|do you (?:know|remember) about)|what's|who (?:is|are)|who's|where (?:is|are)|where's|define|describe|do you (?:know|remember)|what color is) /i
 const addressed=direct.test(q)&&key(q.replace(direct,""))===key(fact.a)
 const localLink=a||b||why||intersects(fact.a+" "+fact.b,new Set(content(input)))
 const weak=prior&&!addressed&&(
   (generic&&!b&&!why)||(!generic&&!localLink)||
   (specific&&a&&!b&&!v&&!why&&words.size>1&&
     !/^(?:who (?:is|are)|what (?:does .+ do|color|kind|type)|where|when|tell me about|do you remember)\b/i.test(q)))
 const checks=[a,v,b,why,prior,specific,addressed,localLink,generic,fact.kind===K.Category,fact.kind===K.Location,fact.kind===K.Name,weak]
 const signal=names.filter((_,i)=>checks[i]).map(hash)
 return {signal,strength:signal.reduce((n,k)=>n+(weights[k]??0),0),from:index}
}
export function recordFit(r:Sparse,e:Evidence,sign:number){
 const size=Math.sqrt(e.signal.length||1)
 for(const id of e.signal)r.push(axis,id,Math.fround(sign/size))
}
function adjustment(state:Work,e:Evidence){
 let sum=0
 for(const row of state.blocks)if(row[1]===K.Feedback){
   let n=0,d=0
   for(let i=3;i<row.length;i+=3)if(row[i]===axis){
     if(e.signal.includes(row[i+1]))n+=row[i+2]
     d+=row[i+2]**2
   }
   const similarity=n/Math.sqrt(d*e.signal.length||1)
   if(Math.abs(similarity)>=.8&&!e.signal.includes(hash("bound")))sum+=similarity*Math.sqrt(d)
 }
 return Math.min(6,Math.max(-16,sum))
}
export function weigh(plan:Plan,input:string,state:Work,weights:Record<number,number>,gain:number){
 const p=plan.fact as Binding|undefined
 if(!p||p.index==null||p.kind===K.Name||p.kind===K.Preference||p.kind===K.Example||p.kind>K.Exclusion&&p.kind!==K.View)return
 const e=alignment(input,p,p.index,state.focus.start??state.blocks.length,weights)
 const delta=adjustment(state,e)
 plan.score+=gain*(Math.min(.6,e.strength*.13)+(e.strength< -4?-22:0)+delta)
 if(delta)plan.fit=delta
 plan.evidence=e
}
export function redirect(input:string){
 const s=fold(input)
 return /^(?:well,? |no[, ]+|sorry[, ]+|actually[, ]+)?(?:let's (?:leave|go back|return|stay|stick|focus|talk about)|i(?:'m| am| was) (?:talking|asking|wondering) about|we(?:'re| are| were) (?:talking|speaking|discussing)|back to|my question (?:is|was)|i asked (?:about|you)|you changed the subject|stay (?:with|on)|why (?:bring up|are you talking about)|that's (?:unrelated|a different|not what)|what does .+ have to do with|i don't remember)\b/.test(s)
}
