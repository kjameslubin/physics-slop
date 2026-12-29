import type {Lexicon} from "./encode"
import {fold,tokens} from "./types"
import {root,bare,named,clause,content,perspective} from "./syntax"
import {Kind as K,join} from "./plastic"
import {concept} from "./attentionRoles"

const ignore=new Set(("it my own his her our if him who what how at that that's this why then next first which here some anything and today something another someone person part whole even way say better same anything else near tomorrow now idea clue kind thing sort time really sure much new any more ever every everything tell could would might should know again maybe have someone somehow both before after mine anyway you understand oh yet though simply without already really going want need make one two also too people like through let's day place want help note probably side question use phrase example everyone suppose imagine enough happen happens think thought went said way while instead just back very little much only actually does find try please really talk yes name think take get gets got thanks still anything right there from different great good again remember seems interesting detail guess wondering wonder exactly enough mean story reason answer movie try asking ask chapter word line open different sounds follow prefer help anything saying begin start something look looks feeling think choice plan end can point bit about time mind minute lot sort way things sure question sentence together already other one well what's i'm you we they us yourself within reply much else option point something happening comes come starts").split(" "))
const prep=/^(?:the|an?|my|his|her|our|this|that|their|your|its|some|each|two|those|these|any|another|one|every)$/i
const det=(s:string)=>s.replace(/^(?:a|an|some|my|the|our|that|this) /i,"")
export type Detail={surface:string,head:string,tag:number,index:number,modifier:string,entity:string}
export type Frame={text:string,things:Detail[],agent:string,patient:string,verb:string,where:string,goal:string,why:string}
export const ref=(s:string)=>/^(?:you|yours?|it|his|her|their|this|our|my|we|he|they|she)\b/i.test(s)?perspective(s):named(s)?s:"the "+det(s)
const eventWord=/^(?:am|do|does|did|are|is|you|we|him|i|was|were|has|had|as|went|got|said|where|because|she|he|that|which|must|will|might|can|could|would|how|please|what|who|let's|if|thanks|now|here|there|they|or|but|when|why|it|yes|no|and|maybe|i'm|should|want|need|think|i'd|i've|then|again|instead|same|remember|never|once|much|too|to|be|by|under|on|at|in|from|for|without|about|toward|behind|beside|between|beyond|of|off|more|out|while|really|just|not|so|very|where|answer|into|with|through|over|during|near|after|before|as|still|inside|outside|back|most|only|up|down|always|perhaps)$/i
export function details(lex:Lexicon,s:string){
 const list:Detail[]=[],words=tokens(s),seen=new Set<string>()
 for(let i=0;i<words.length;i++){
   const w=words[i],k=fold(w),r=root(k),prev=words[i-1]??"",mod=words[i-2]??""
   if(!/^\p{L}[\p{L}-]+$/u.test(w)||ignore.has(r)||ignore.has(k)||prep.test(k)||eventWord.test(k)||seen.has(r))continue
   const adjective=(s:string)=>!!((lex.m.pos[lex.m.aliases[fold(s)]]??0)&4)||/^(?:favou?rite|big|small|tiny|old|young|new|myriad)$/i.test(s)
   const compound=prep.test(mod)&&adjective(prev)||prep.test(words[i-3]??"")&&(/ed$/.test(mod)||adjective(mod))&&adjective(prev)
   const proper=named(w)&&i>0&&!/^[.!?]$/.test(prev)
   const c=concept(lex,k)
   if(!compound&&!proper&&!prep.test(prev)&&(/ing$/.test(k)&&(/^(?:is|was|are|were|be|'s|it's)$/i.test(prev)||c?.domain!==6)||/s$|ed$/.test(k)&&!eventWord.test(prev)&&i>0&&!!((lex.m.pos[lex.m.aliases[r]]??0)&2)))continue
   const strong=prep.test(prev)||prep.test(mod)&&!eventWord.test(prev)&&/^[a-z-]+$/.test(prev)
   if(!strong&&!proper&&(c?.pos!==0||/^(?:ed|ing)$/.test(w.slice(-2))&&c.domain!==6))continue
   if(!strong&&!proper&&/^(?:to|will|can|might|could|would|should|must|wouldn't|let's|did|do|does|i|we|you|they|he|she|it)$/i.test(prev))continue
   if(c&&c.pos!==0&&!strong&&!proper)continue
   const next=words[i+1]
   if(next&&!eventWord.test(next)&&!prep.test(next)&&/^[a-z-]+$/.test(next)&&!ignore.has(root(next))&&concept(lex,next)?.pos===0&&
    (c?.pos===2||adjective(w)&&!/ed$/.test(next)||prep.test(prev)&&![5,18].includes(c?.domain??0)&&!/s$|ed$/.test(next)))continue
   const modifier=compound?(prep.test(mod)?prev:mod+" "+prev):!prep.test(prev)&&!(concept(lex,prev)?.pos===0&&/s$|ed$/.test(k))&&!eventWord.test(prev)&&/^[a-z-]+$/.test(prev)&&prep.test(mod)?prev:""
   const surface=modifier?modifier+" "+k:proper?w:k
   if(words[i+2]&&prep.test(prev)&&(/ed$/.test(k)||adjective(k))&&adjective(next)&&concept(lex,words[i+2])?.pos===0)continue
   list.push({head:r,surface,index:i,modifier,entity:proper?surface:(/^(?:my|our|his|their|her|your)$/i.test(modifier?mod:prev)?fold(modifier?mod:prev) :"the")+" "+surface,tag:c?.domain??(proper?18:0)})
   seen.add(r)
 }
 return list
}
const trim=(s:string)=>s.replace(/^(?:yes|but|well|so|then|yesterday|actually|imagine|suppose|finally|maybe|now|of course)[, ]+/i,"").trim().replace(/[.!?,;]+$/,"")
export function frame(lex:Lexicon,text:string):Frame{
 const t=trim(text),things=details(lex,t)
 const passive=t.match(/^(.{1,40}?) (?:am|is|was|were|are|been|got) (?:being )?([a-z]+) by (.{1,40}?)(?: (?:on|in|at|after|since|before|during) .+)?$/i)
 const event=passive?undefined:clause(t,{})
 const action=event?.kind===K.Action
 const agent=passive?.[3]??event?.a??""
 const patient=passive?.[1]??event?.b?.split(/ (?:with|because|while|after|before|when|near|at|inside|beside|from|by|between|on|under|into|in|and|but|for) /i)[0]??""
 const verb=passive?root(passive[2]):action?event.v:""
 const goal=t.match(/\b(?:want|wants|wanted|need|needs|trying|like|trying|hope|hoping|plan|plans|meant|have|wish|wished) to ([^.,!?]{3,64}?)(?=,|$|[.!?]| but | because )/i)?.[1]??""
 const where=t.match(/\b(?:at|in|on|by|behind|inside|near|under|beside|outside|above|from|into|through|below) (?:the |a |my |an |his |her |our |their |that )?[\w'-]+(?: (?!was |is |to |we |I |they |which |that |and |or |because |but |with |it |so |he |she )[\w'-]+)?/i)?.[0]??""
 return {text,things,agent,patient,verb,goal,where,why:event?.why??""}
}
export function clauses(s:string){
 return s.split(/(?<=[.!?;])\s+|[\n—]|:\s+(?=[A-Z“"])/).map(x=>x.replace(/^[“" ]+|["” ]+$/g,"").trim()).filter(Boolean)
}
export const roleWord=(s:string)=>det(s).replace(/^(?:your|their|our|her|his) /i,"").split(/\s+/).at(-1)??""
export const roleId=(s:string)=>root(fold(roleWord(s)))
export function related(lex:Lexicon,term:string){
 const name=(i:number)=>lex.m.nouns[i]?.words.map(w=>lex.m.words[w]).join(" ")
 const ids=lex.m.senses[lex.m.aliases[term]]??lex.m.senses[lex.m.aliases[root(term)]]??[]
 const types=new Map<string,number>()
 let todo=ids.slice(0,2),level=1
 for(let j=0;j<4&&todo.length;j++,level*=.65){
   const next:number[]=[]
   for(const i of todo){
     const c=lex.m.concepts[i]
     if(!c||c.pos!==0)continue
     for(const id of c.names.slice(0,2)){
       const q=name(id)
       if(q&&!types.has(q))types.set(q,level)
     }
     next.push(...c.parents.slice(0,2))
   }
   todo=next
 }
 return types
}
export function pairFocus(lex:Lexicon,s:string,history:string[]){
 const previous=history.slice(-5).reverse().flatMap(x=>clauses(x).reverse()).filter(x=>!x.endsWith("?"))
 const fields=previous.slice(0,8).map(t=>frame(lex,t))
 const terms=new Map<string,Detail>()
 for(const d of [...details(lex,s),...fields.flatMap(f=>f.things.slice().reverse())])if(!terms.has(d.head))terms.set(d.head,d)
 return {terms:[...terms.values()],fields}
}
// A causal next-word projection shared by plain continuation and dialogue.
// The reader only sees finished words to the left of the next position.
export function completion(lex:Lexicon,words:string[]){
 const s=join(words),parts=clauses(s)
 const output=new Map<string,number>()
 if(parts.length<2||/[.?!]$/.test(s))return output
 const q=parts.pop()!,scope=parts.slice(-6).filter(x=>!x.includes("?")).reverse()
 if(!scope.length||!/\b(?:the|my|his|our|their|her|an?|is|was|are|were|with|to|of|in|on|from|for|been|be|at|by|because|as|before|after|than|had|has|not|who|which)$/i.test(q))return output
 const seen=new Set(content(q)),asked=fold(q)
 const add=(t:string,v:number)=>{
    const k=fold(roleWord(t))
    if(!k||eventWord.test(k)||prep.test(k)||seen.has(root(k))||!lex.ids.has(k))return
    output.set(k,Math.max(v,output.get(k)??0))
 }
 for(const [j,item] of scope.entries()){
    const e=frame(lex,item),same=content(item).filter(k=>seen.has(k)).length
    const attn=5.2+(same?3.8:0)-.55*j
    const reverse=/\b(?:by|actor|person who|one who|agent|responsible)\b/.test(asked)
    const target=/\b(?:subject|recipient|object|patient|victim|one that|one whom)\b/.test(asked)||/ (?:was|is|were) \w+ed/.test(asked)
    if(e.verb){
       if(reverse||!target&&same)add(e.agent,attn+3)
       if(target||e.agent&&content(e.agent).some(k=>seen.has(k)))add(e.patient,attn+3)
    }
    if(e.where&&/\b(?:in|on|at|inside|near|under)$/.test(asked)&&same)add(e.where,attn+4)
    for(const d of e.things){
       if(d.modifier&&seen.has(d.head))add(d.modifier,attn+3)
       if(d.modifier&&seen.has(d.modifier))add(d.surface,attn+2)
       if(d.tag===18&&/\b(?:who|one|person|man|woman)\b/.test(asked))add(d.surface,attn)
    }
    if(e.agent&&e.patient&&same&&/\b(?:is|are|was|were|has|had|have) (?:an? |the |my )?$/.test(asked+" ")){
       add(e.agent,attn);add(e.patient,attn)
    }
 }
 return output
}
