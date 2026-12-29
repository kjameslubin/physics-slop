import {Lexicon} from "./encode"
import {tokens,fold,Trace,Step,Candidate} from "./types"
import {join,Focus,Sparse,Meaning,names} from "./plastic"

export type Plan={basis?:string,text:string,move:string,score:number,fact?:Meaning,evidence?:import("./relevance").Evidence,fit?:number}
export const cap=(s:string)=>s.replace(/^\p{Ll}/u,c=>c.toUpperCase())
export const clean=(s:string)=>s.replace(/\s+/g," ").trim().replace(/[.,?!;:]+$/,"")
export const punctuation=(s:string)=>/[.!?]”?$/.test(s)?s:s+"."

// A conditional word model over competing clause plans. Attention is
// constrained by the words already emitted, including any forced prefix.
export function realize(lex:Lexicon,plans:Plan[],focus:Focus,updates:Sparse[],before:Focus,start:number,forced:string,temp:number,cues:[string,number][],learned?:import("./exposure").LexicalReadout):Trace{
 const w=lex.m.dialogue!,prefix=tokens(forced),steps:Step[]=[],made:string[]=[]
 const sequences=plans.map(p=>tokens(punctuation(cap(p.text))).concat("∎"))
 let active=plans.map((p,i)=>({i,score:p.score-(!p.fact&&clean(fold(p.text))===clean(fold(before.reply??""))?Math.min(1,w.repeat):0)}))
 const seen=new Map<string,number>()
 const id=(word:string)=>{
   const k=lex.ids.get(fold(word))
   if(k!==undefined)return k
   if(!seen.has(word))seen.set(word,lex.m.words.length+seen.size)
   return seen.get(word)!
 }
 let chosenPlan=0
 for(let i=0;i<Math.max(...sequences.map(s=>s.length),prefix.length)+1;i++){
   if(!active.length)break
   const distribution=learned?.read(made)
   const pool=new Map<string,Candidate&{id:number}>()
   for(const a of active){
     const word=sequences[a.i][i]??"∎",prev=i?lex.ids.get(fold(made[i-1])):0
     const old=pool.get(word)
     const lexical=prev?(lex.m.lm.next[prev]??[]).find(x=>x[0]===id(word))?.[1]??0:0
     const logit=(a.score+Math.max(-.35,Math.min(.35,w.lexical*(lexical+(distribution?.get(fold(word))??0)))))/(temp||1)
     if(!old||logit>old.logit)pool.set(word,{word,id:id(word),logit,link:a.i,feature:plans[a.i].move,p:0})
   }
   const alts=[...pool.values()].sort((a,b)=>b.logit-a.logit)
   const z=alts.reduce((s,c)=>s+Math.exp(c.logit-alts[0].logit),0)
   let entropy=0
   for(const c of alts){c.p=Math.exp(c.logit-alts[0].logit)/z;if(c.p)entropy-=c.p*Math.log2(c.p)}
   let c=alts[0],draw=Math.random()
   if(temp)for(const alt of alts){draw-=alt.p;if(draw<=0){c=alt;break}}
   if(i<prefix.length)c=alts.find(a=>fold(a.word)===fold(prefix[i]))??{word:prefix[i],id:id(prefix[i]),p:0,logit:-50,feature:"forced",link:-1}
   const token=c.word
   steps.push({token,id:c.id,forced:i<prefix.length,entropy,chosen:c,alternatives:alts.slice(0,8),
      rest:Math.max(0,1-alts.slice(0,8).reduce((s,a)=>s+a.p,0)),signals:[["plans",active.length],["step",i],["new blocks",updates.length]]})
   if(c.link>=0)chosenPlan=c.link
   if(token==="∎")break
   made.push(token)
   const compatible=active.filter(a=>sequences[a.i][i]===token)
   if(compatible.length)active=compatible
 }
 const reply=join(made),winner=plans[chosenPlan]
 if(winner.fact&&winner.fact.kind<=12)focus.claim=winner.fact
 if(winner.move==="learned move"){
    focus.asked="skill:"+winner.fact?.a
    const ask=reply.match(/^Where (?:is|are) (?:an? |the )?(.+)\?$/i)
    if(ask)focus.topic=ask[1]
 }
 else if(before.asked?.startsWith("skill:")&&focus.asked===before.asked)delete focus.asked
 focus.reply=reply
 if(winner.fit)cues.push(["feedback on evidence",winner.fit])
 return {basis:winner.basis,alignment:winner.evidence,selection:chosenPlan,reply,focus,updates,steps,cues,words:lex.m.words.length+seen.size-1,finished:steps.at(-1)?.id===1,ms:performance.now()-start,
  analysis:{task:winner.move,from:winner.fact?names[winner.fact.kind]:"dialogue",terms:focus.topic?[focus.topic]:[],support:winner.fact?[winner.fact.a,winner.fact.v,winner.fact.b]:[]},
  relations:plans.map(p=>({a:p.fact?.a||focus.topic||"speaker",r:p.fact?.v||p.move,b:p.fact?.b||p.text,strength:p.score,source:p.move}))}
}
