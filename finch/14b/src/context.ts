import type {Lexicon} from "./encode"
import {Binding,hash,Kind as K,Work} from "./plastic"
import {content,key} from "./syntax"
import {fold} from "./types"
import {clean} from "./realize"

// Separate identity of a previous situation from usefulness of a taught
// operation. Use the same cue bank for direct recall and for inference.
export function contextWeights(){
 const cues={
   topic:1.7,patient:1.45,predicate:1.7,observer:1.8,direct:2.25,
   role:2.5,kind:1.4,class:1.45,owner:1.6,explicit:4,conflict:-5,
   grounded:-1.9,change:-3,unbound:-2.4,personOnly:-1.1,
   support:4,familiar:.85,statement:-1.6,link:2,scene:-3,otherSpeaker:-8
 }
 return Object.fromEntries(Object.entries(cues).map(([k,v])=>[hash(k),v]))
}
const remember=/\b(?:remember (?:our|my|the|when|that|what)|last (?:time|chat)|told you (?:about|before)|earlier (?:conversation|chat|story)|what (?:did (?:i tell|we talk)|do you (?:remember|know) about)|remind me|recap|sum up our|have we (?:ever |already )?(?:talked|met))\b/i
const grammar=/^(?:who|what|why|where|when|which|how|do|does|is|was|did|has|would|will|have|should|could|can|tell|explain|describe|define|give)\b/i
const oldKinds=new Set([K.Action,K.Category,K.Exclusion,K.Property,K.Location,K.View,K.Cause,K.Prevention,K.Story,K.Selection])
function units(x:string){return new Set(content(x))}
const has=(x:Set<string>,s:string)=>{const t=content(s);return !!t.length&&t.every(w=>x.has(w))}
const any=(x:Set<string>,s:string)=>content(s).some(w=>x.has(w))
export function admission(lex:Lexicon,state:Work,input:string,all:Binding[]){
 const prior=state.focus.start??state.blocks.length
 const m=lex.m.context!,gain=lex.m.dialogue!.admission
 const raw=clean(input).split(/[.!?]\s+/)
 const q=raw.pop()!.replace(/^(?:(?:but|so|then|again|also|and|now|okay|well|actually)[, ]+)+/i,"")
 const x=units(q),s=fold(q)
 const ask=grammar.test(q)||input.includes("?")
 const recall=remember.test(q)||/what (?:is|was) (?:our|my|the) story about/.test(s)
 const about=/^(?:(?:would|can|could) you )?(?:tell me about|describe|define|explain|what (?:is|was|are|were)|what's|who (?:is|was)|who's|where (?:is|was|are)|where's|what (?:color|kind|type) is|what (?:did|does)) /i
 const direct=key(q.replace(about,"").replace(/ (?:again|now|do|did|have)$/i,""))
 const current=all.filter(b=>b.index>=prior)
 const recent=units([...raw,...current.slice(0,24).flatMap(t=>[t.a,t.b,t.scope||""])].join(" "))
 const local=units([...raw,...current.flatMap(p=>[p.a,p.b,p.scope||""])].join(" "))
 const owners=/\b(i|i'm|i've|we|me|my|our|mine)\b/.test(s)
 const places=/^where\b/i.test(q)
 const actions=/^(?:who|what) (?:does|did|do|will|would)? ?/i.test(q)
 const pending=state.focus.experience?.past.at(-1)
 const shift=/\b(?:new|different|another|unrelated|next) (?:story|situation|example|chat|game|person|case|topic)\b/i.test(input+" "+(pending?.user??""))
 const topics=units((state.focus.topic??"")+" "+(state.focus.who??""))
 // Pull in a premise when both the requested relation and the
 // entity in the matching slot of its consequence are present.
 const support=new Set<string>()
 if(ask)for(const rule of all)if(rule.kind===K.Implication){
   const result=rule.b.split(" ∣ ")
   if(result.length<3||!has(x,result[1]))continue
   for(const premise of [rule.a,rule.extra]){
     if(!premise)continue
     const parts=premise.split(" ∣ ")
     for(const j of [0,2])if(/^[α-θ]$/.test(parts[j])&&result.includes(parts[j]))support.add(j+" "+parts[1])
   }
 }
 const linkable=new Set<string>()
 for(const t of all)if((t.kind===K.Category||t.kind===K.Name)&&
    (has(x,t.a)||has(recent,t.a)||has(x,t.b)||t.index>=prior))linkable.add(key(t.b))
 const score=(names:string[])=>names.reduce((v,k)=>v+(m[hash(k)]??0),0)
 return (p:Binding)=>{
   if(!gain||p.index>=prior||!oldKinds.has(p.kind))return true
   if(!recall&&p.kind===K.Action&&p.why&&p.a==="you"){
      const recent=[...raw,...(state.focus.experience?.past??[]).slice(-3).map(t=>t.user)]
      const subjects=units(p.b+" "+p.why)
      for(const t of ["ask","question","think","change","say","know","want","need","plan","mind","help","see","why","tell"])subjects.delete(t)
      const continuity=recent.some(t=>any(subjects,t))
      const reference=[...subjects].some(t=>x.has(t))
      if(!reference&&!continuity)return false
   }
   const owner=/^(?:you|i|me|we|they|she|he|it|that|this)$/i.test(p.a)
   const speaker=p.a==="You"
   const a=!owner&&has(x,p.a),b=has(x,p.b)
   const v=any(x,p.v)||any(x,p.extra??"")&&p.kind===K.Action
   const kind=p.kind===K.Category||p.kind===K.Exclusion||p.kind===K.Property
   const view=p.kind===K.View
   const place=p.kind===K.Location
   const person=/^[A-Z][a-z'-]*$/.test(p.a)
   const addressed=!owner&&about.test(q)&&direct===key(p.a)
   const own=owner&&owners&&!speaker&&/^(?:what|where|who|when|why|did|do|how|does|have|am)\b/i.test(q)
   const seen=has(local,p.a)
   const scope=view&&has(x,p.scope??"")
   const active=a||has(topics,p.a)&&/\b(?:he|she|they|it|there|him|her|that)\b/.test(s)
   const named=active||scope||own
   const generic=kind&&!person&&!owner
   const link=generic&&linkable.has(key(p.a))
   const conflict=(seen||person&&kind&&raw.length>0)&&(person||place||view)&&!recall&&(!addressed||person||place||view)
   const targets=addressed&&(place?places:!places&&!view)
   const f:string[]=[]
   if(a)f.push("topic")
   if(b&&!owner&&(!person||v||kind||recall||place))f.push("patient")
   if(v)f.push("predicate")
   if(scope)f.push("observer")
   if(targets)f.push("direct")
   if(active&&(places&&place||view&&/\b(?:think|believe|expect|look|assume|know|remember|say)\b/.test(s)))f.push("role")
   if(generic)f.push("kind")
   if(kind&&(named||b)&&!person&&!owner)f.push("class")
   if(own&&(v||b||place&&places))f.push("owner")
   if(recall)f.push("explicit")
   if(conflict)f.push("conflict")
   if(seen&&!generic&&!recall&&!addressed&&!conflict)f.push("grounded")
   if(!named&&!b&&!link&&!recall)f.push("unbound")
   if(person&&a&&!v&&!b&&!targets&&!view&&!place)f.push("personOnly")
   if(actions&&b&&v)f.push("familiar")
   if(!ask&&!recall&&!generic)f.push("statement")
   if(link)f.push("link")
   if(a&&support.has("0 "+p.v)||b&&support.has("2 "+p.v))f.push("support")
   if(shift&&!generic&&!recall)f.push("scene")
   if(speaker||owner&&!own&&!recall)f.push("otherSpeaker")
   const evidence=score(f)
   return evidence>=2.85*gain
 }
}
