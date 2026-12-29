import {Trace} from "./types"
import {Kind as K,project,unpack,Work,Meaning,hash,Sparse} from "./plastic"
import {clean} from "./realize"
import {content,dot} from "./syntax"
import {align,instantiate} from "./construction"
import type {Lexicon} from "./encode"

// Two utterances can request the same operation with different words.
// Store a binding template with a separate signed feature for the direction
// of transfer. A successful restatement can be used on another subject.
const gate=0x7c000000
const pref=/^(?:(?:okay|well|now|right|and|then|but|so|yes|good|please|let me try again|in other words|put another way|let me rephrase|another way to ask|i meant|i asked|what i mean is|i was asking|let me ask (?:it )?differently)[,.:! ]+)+/i
const interrogative=/^(what|who|how|when|where|which|why|does|do|can|is|was|would|could|has|did|are|will)\b/i
function prompt(s:string){
 const q=clean(s).split(/[.!?]\s+/).at(-1)!.replace(pref,"").trim()
 return interrogative.test(q)?q:""
}
export function restatement(s:string){
 if(!s.includes("?")||!pref.test(s))return s
 const core=s.replace(pref,"")
 return interrogative.test(core)&&/\b(?:in other words|put another way|rephrase|another way to ask|ask (?:it )?differently)\b/i.test(s.slice(0,s.length-core.length))?core:s
}
const uncertain=(s:string)=>/don't (?:know|have|understand)|not sure|can't (?:tell|answer)|don't see|would (?:you|be)|what would|could you|what makes|^\W*which|did i misunderstand|[?]$/i.test(s)
const earned=(t:Trace)=>t.analysis?.support.length&&t.analysis.support.length>=3&&!uncertain(t.reply)&&!/^inspect|^feedback|^recall example/.test(t.analysis.task)

function questionProjection(r:Sparse,m:Meaning){
 const anchors=content(m.a).filter(t=>!/[α-θ]/.test(t))
 if(!anchors.length)return
 const keys=new Set(anchors.map(hash))
 for(const id of keys)r.push(gate,id,1/keys.size)
}
function write(lex:Lexicon,t:Trace,left:string,right:string){
 const a=prompt(left),b=prompt(right)
 if(!a||!b||a===b||a.includes("n't")!==b.includes("n't")||/\b(not|never|except|instead)\b/i.test(a+" "+b))return
 const form=align(a,b)
 if(!form||!/[α-θ]/.test(form.a)||!/[α-θ]/.test(form.b))return
 if(!content(form.a).some(w=>!/[α-θ]/.test(w)))return
 const m={...form,scope:"question"}
 const r=project(lex,m)
 questionProjection(r,m)
 if(!r.some((x,i)=>i%3===0&&x===gate))return
 ;(t.updates??=[]).push(r)
 t.cues.push(["aligned requests",1])
 t.analysis?.support.push("Learned a route between the two questions")
}
export function afterReply(lex:Lexicon,state:Work,input:string,t:Trace){
 const past=state.focus.experience?.past??[]
 const previous=past.at(-1),first=past.at(-2)
 if(!previous)return
 if(earned(t)&&uncertain(previous.reply)&&prompt(previous.user)&&
    (pref.test(input)||/\b(?:rephrase|another way|in other words|ask (?:it )?differently)\b/i.test(input))&&dot(previous.user,input)>0){
   write(lex,t,previous.user,input)
 }else if(first&&/^(yes|right|exactly|correct|perfect|that's right|that's it|you got it)\b/i.test(input)&&
    uncertain(first.reply)&&!uncertain(previous.reply)&&previous.source!==undefined&&prompt(previous.user)&&
    dot(first.user,previous.user)>.3){
   write(lex,t,first.user,previous.user)
 }
}
export function alternative(lex:Lexicon,state:Work,input:string,base:Trace,attempt:(s:string)=>Trace){
 const old=base.alignment&&base.alignment.from<(state.focus.start??state.blocks.length)
 if(!lex.m.dialogue!.rephrase||!input.includes("?")||(!old&&!uncertain(base.reply))||base.analysis?.task.startsWith("inspect"))return base
 const q=prompt(input)
 const head=input.slice(0,input.lastIndexOf(q))
 if(!q||!input.includes(q)||head.includes("?")||head.length>360)return base
 const query=new Set(content(q).map(hash))
 if(/\b(?:not|except|never|unless|rather than|instead)\b/i.test(q))return base
 for(let i=state.blocks.length-1;i>=0;i--){
   const r=state.blocks[i]
   if(r[1]!==K.Expression)continue
   const rule=unpack(lex,r)
   if(rule.scope==="continuation"||!interrogative.test(rule.a)||!interrogative.test(rule.b))continue
   if(rule.scope==="question"){
     let strength=0
     for(let j=3;j<r.length;j+=3)if(r[j]===gate&&query.has(r[j+1]))strength+=r[j+2]
     if(strength*lex.m.dialogue!.rephrase<.95)continue
   }
   const narrow=(s:string)=>s.replace(/\b(?:the|an?)\s+/gi,"").replace(/\s+/g," ").trim()
   const text=instantiate(rule,q)??(rule.scope==="question"?instantiate({...rule,a:narrow(rule.a)},narrow(q)):undefined)
   if(!text||text===q||!interrogative.test(text))continue
   const alt=attempt((/[.!]/.test(head)?head:"")+text+"?")
   if(!earned(alt)||!alt.analysis)continue
   if(JSON.stringify(alt.updates??[])!==JSON.stringify(base.updates??[]))continue
   if(old&&(!alt.alignment||alt.alignment.from<(state.focus.start??state.blocks.length)))continue
   alt.analysis={...alt.analysis,task:"learned rephrasing"}
   alt.cues.push(["rephrased request",1])
   alt.cues.push(["question route",i+1])
   return alt
 }
 return base
}
