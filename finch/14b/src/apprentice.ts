import type {Lexicon} from "./encode"
import {Kind as K,hash,join,project,unpack,Meaning,Sparse,Work} from "./plastic"
import {tokens,fold} from "./types"
import {Plan,clean,cap} from "./realize"
import {clause,bare,perspective} from "./syntax"
import {examples} from "./surface"

// A demonstration ties a question asked in one conversational role
// to slots of a proposition from another. Numerical units encode the
// direction of the event, the open slots and the evidence for reuse.
const lane=0x72e00000
type Frame={verb:string,object:string,base:string,name:string,past:string}
function family(lex:Lexicon,v:string){
 const m=lex.m,x=new Map<number,number>()
 const meanings=(m.senses[m.aliases[fold(v)]]??[]).map(i=>m.concepts[i]).filter(t=>t.pos===1).slice(0,8)
 for(const [i,t] of meanings.entries())if(t.domain!==undefined)x.set(t.domain,(x.get(t.domain)??0)+1/Math.sqrt(1+i))
 return x
}
function frame(lex:Lexicon,s:string):Frame|undefined{
 const t=clean(s).replace(/^(?:well|actually|so|okay|also|then|yesterday|today|this time)[, ]+/i,"")
 if(t.includes("?")||!/^I [a-z'-]+ .+/i.test(t)||tokens(t).length>14)return
 const m=clause(t,{})
 if(!m||m.kind!==K.Action||!m.b||/^(?:do|need|can|try|think|want|call|mean|know|tell|say|ask|guess|like|hope|suggest|prefer|believe|understand|see_that)$/.test(m.v))return
 const object=perspective(m.b).replace(/^(.*?)(?: (?:in|at|on|while|after|for|because|yesterday|this morning|last night)\b.*)$/i,"$1")
 if(!object||/^(?:to |that |if |when |something$|it$|you |myself$|because |you$|what |how |her$|him$)/i.test(object)||tokens(object).length>6)return
 const base=bare(object.replace(/^(?:your|my|our) /i,""))
 if(!base)return
 const name=tokens(base).at(-1)!
 let verb=m.v
 const can=(v:string)=>!!family(lex,v).size
 const recorded=lex.m.exceptions[fold(m.extra??"")]
 if(recorded&&can(recorded))verb=recorded
 else if(!can(verb)&&can(verb+"e"))verb+="e"
 return {verb,object,base,name,past:m.extra||m.v}
}
const symbols=["α","β","γ","δ","ε"] as const
type SymbolKey=typeof symbols[number]
function roles(t:Frame):Record<SymbolKey,string>{
 return {"α":t.verb,"β":t.object,"γ":t.base,"δ":t.name,"ε":t.past}
}
function bind(s:string,m:Frame){
 const parts=tokens(clean(s)),used=new Set<string>()
 const rules=Object.entries(roles(m)).map(([key,word])=>({key,x:tokens(fold(word))})).sort((a,b)=>b.x.length-a.x.length)
 const out:string[]=[]
 for(let i=0;i<parts.length;){
    const rule=rules.find(({x})=>x.length&&x.every((w,k)=>i+k<parts.length&&fold(parts[i+k])===w))
    if(!rule){out.push(parts[i++]);continue}
    out.push(rule.key);used.add(rule.key)
    i+=rule.x.length
 }
 if(![...used].some(k=>/^[βγδ]$/.test(k))||out.length<3||out.length>22)return
 if(out.some((t,i)=>i>0&&/^[A-Z][a-z]+/.test(t)&&!/^(?:I|I'm)$/.test(t)))return
 if(out.some(t=>/^(?:me|mine|yesterday|tomorrow|tonight|here|there)$/i.test(t)))return
 return join(out)
}
const feature=(s:string)=>hash("response/"+fold(s))
export function responseDemo(lex:Lexicon,state:Work,input:string){
 if(!lex.m.dialogue!.modeling||!/\b(?:say|ask|reply|try|question|answer|respond|could|instead|rather|better)\b/i.test(input))return
 const last=state.focus.experience?.past.at(-1)
 const m=last&&frame(lex,last.user)
 if(!m||!last)return
 for(const example of examples(input)){
    if(!/^(?:who|what|where|which|why|when|how|do|did|will|have|would|is|can|are|was|were|could)\b/i.test(example))continue
    const form=bind(example,m)
    if(!form)continue
    const r=project(lex,{kind:K.Reply,a:m.verb,v:"ask",b:form,scope:"event"})
    const id=hash(form)
    r.push(lane,feature(m.verb),5,lane+1,id,1,lane+2,feature("owner"),2)
    for(const [domain,mass] of family(lex,m.verb))r.push(lane+4,domain,mass)
    for(const symbol of symbols)if(form.includes(symbol))r.push(lane+3,hash(symbol),1)
    return {form,model:cap(clean(example))+"?",record:r}
 }
}
function signal(r:Sparse,a:number,b:number){
 let value=0
 for(let i=3;i<r.length;i+=3)if(r[i]===a&&r[i+1]===b)value+=r[i+2]
 return value
}
export function byDemonstration(lex:Lexicon,state:Work,input:string,cues:[string,number][]):Plan[]{
 const t=frame(lex,input),strength=lex.m.dialogue!.modeling
 if(!t||!strength)return []
 const groups=new Map<string,{rows:Sparse[],verbs:Set<string>,m:Meaning,index:number}>()
 const seen=new Set<string>()
 for(let i=state.blocks.length-1;i>=0;i--){
    const r=state.blocks[i]
    if(r[1]!==K.Reply)continue
    const m=unpack(lex,r)
    if(m.scope!=="event"||seen.has(m.a)||signal(r,lane+1,hash(m.b))<=0)continue
    seen.add(m.a)
    const g=groups.get(m.b)??{rows:[],verbs:new Set<string>(),m,index:i}
    g.rows.push(r);g.verbs.add(m.a);groups.set(m.b,g)
 }
 const plans:Plan[]=[]
 for(const [form,g] of groups){
   const exact=Math.max(...g.rows.map(r=>signal(r,lane,feature(t.verb))))
   const evidence=new Map<number,{n:number,mass:number}>()
   for(const row of g.rows)for(let k=3;k<row.length;k+=3){
     if(row[k]!==lane+4||row[k+2]<=0)continue
     const h=evidence.get(row[k+1])??{n:0,mass:0}
     h.n++;h.mass+=row[k+2]
     evidence.set(row[k+1],h)
   }
   const domain=Array.from(evidence.entries()).filter(([,h])=>h.n>=2).sort((a,b)=>b[1].n-a[1].n||b[1].mass-a[1].mass)[0]?.[0]
   const shared=domain!==undefined&&family(lex,t.verb).has(domain)&&form.includes("α")&&t.verb!==t.past
   if(!exact&&!shared)continue
   const how=roles(t),r=g.rows[0]
   if(symbols.some(k=>form.includes(k)&&!signal(r,lane+3,hash(k))))continue
   const text=form.replace(/[α-ε]/g,c=>how[c as SymbolKey])+"?"
   if(!text||/[α-ε]/.test(text)||/\b(?:the|your|an?) (?:the|your|an?) /i.test(text))continue
   const score=(exact+signal(r,lane+2,feature("owner"))+(shared?3:0))*strength
   if(score<3)continue
   plans.push({move:"learned event question",text,score:9+score,fact:g.m,basis:"I used a question you showed me and changed the words for the new situation."})
   cues.push(["question pattern",g.index+1],["matched verb",exact],["different examples",g.verbs.size])
 }
 return plans
}
