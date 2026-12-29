import type {Lexicon} from "./encode"
import {hash,Kind as K,Work,Binding,project,unpack,Sparse,Meaning} from "./plastic"
import {fold,tokens} from "./types"
import {clean,cap,Plan} from "./realize"
import {key,content,root,perspective,named,bare} from "./syntax"

// Speaker demonstrations can be implicit. Bind an ordinary question
// to the arguments of a recent event. An event in another dialogue
// can then supply the words for a new question.
export type Request={mode:string,a:string,v:string,b:string,word:string}
const drive=0x72c00000
const qWords=/^(?:who|where|how|why|what|when|which|can|could|did|does|do|is|was|would)\b/i
const risky=/\b(?:me|we|my|us|I|you|your|he|she|they|it|here|there|his|her|this|that|now|then|myself|our|him|them|you've|they're|she's)\b/i
const useful=(t:Binding)=>!!t.a&&!!t.b&&t.b.length<60&&t.a.length<32&&![K.Cause,K.Name].includes(t.kind)&&
 !/^(the answer|it|this|someone|here|there|that|something|nothing|everyone|nobody|he|she|they|what|how|why|yes|no|maybe|we|i|today|now|later|then|earlier|instead|first|next|thank|let)$/i.test(t.a)&&!t.a.includes("'")&&
 !/[.?!“”"]/.test(t.a+t.b)&&!risky.test(t.b)
const targets=(data:Binding[],state:Work)=>data.filter(p=>p.index>=(state.focus.start??state.blocks.length)&&useful(p)&&[K.Action,K.Location,K.Property,K.Category].includes(p.kind))
const role=(x:string)=>x==="you"?"you":named(x)?x:/^(?:my|your|the|her|his|our|their|an?) /i.test(x)?perspective(x):"the "+x
function substitute(sentence:string[],v:string,slot:string){
 const query=tokens(v).map(fold)
 if(!query.length)return false
 const i=sentence.findIndex((_,i)=>query.every((x,k)=>!!sentence[i+k]&&fold(sentence[i+k])===x))
 if(i<0)return false
 sentence.splice(i,query.length,slot)
 return true
}
function abstract(q:string,p:Binding){
 if(p.a==="you")return
 const parts=tokens(clean(q))
 const subject=substitute(parts,p.a,"α")
 if(!subject)return
 const b=bare(p.b)
 const patient=b.length>1&&substitute(parts,b,"β")
 let verb=false
 if(p.kind===K.Action&&p.v.length>2)verb=substitute(parts,p.v,"γ")
 if(!patient&&!verb&&p.kind===K.Action)return
 if(!patient&&p.kind!==K.Action&&!/^(?:what|how|where|why|who) (?:is|was|does|did|would|could|should|will) α(?: [a-z'-]+){0,4}$/i.test(parts.join(" ")))return
 const other=parts.filter(t=>!/[αβγ]/.test(t)).join(" ")
 if(risky.test(other)||/\b[A-Z][a-z]+/.test(other.slice(1)))return
 if(content(other).filter(t=>!/^(?:else|should|could|think|feel|happen|why|do|how|go|know|next|first|last|look|want|change|mind|believe|about|would|still|might|say|did|will|just|have|take|tell|suppose|mean|different|find|before|right|wrong|again|learn|like|expect|plan|try|need|see|ask|choose|only|wish|when|where|what)$/.test(t)).length)return
 if(parts.length<3||parts.length>16)return
 const body=parts.join(" ")
 if(/^what (?:is|was) α$/i.test(body)||/^where (?:is|was) α$/i.test(body))return
 return body
}
function rowScore(b:Sparse,x:number,y:number){
 let z=0
 for(let i=3;i<b.length;i+=3)if(b[i]===x&&b[i+1]===y)z+=b[i+2]
 return z
}
function read(lex:Lexicon,state:Work,local:Binding[]){
 const result:{index:number,plan:Plan}[]=[]
 for(let j=state.blocks.length-1;j>=0;j--){
   const r=state.blocks[j]
   if(r[1]!==K.Inquiry)continue
   const m=unpack(lex,r)
   for(const p of local.slice(0,6)){
     const shape=rowScore(r,drive,p.kind),same=rowScore(r,drive+1,hash(p.v))
     if(!shape||!same&&p.kind===K.Action&&!m.b.includes("γ"))continue
     if(/\b(?:where|when|why)\b/i.test(m.b)&&/\b(?:in|on|at|from|into|during|before|after)\b/i.test(p.b))continue
     if(p.kind===K.Action&&/^(?:say|ask|think|want|need|know|love|have|tell|be)$/.test(p.v)&&!same)continue
     if(p.kind===K.Location&&/^where (?:is|was)/i.test(m.b))continue
     if(lex.m.dialogue!.grounding&&p.kind===K.Category&&/\b(?:feel|hope|think|want|decide|believe|wish|try|say|ask|promise|know)\b/i.test(m.b)){
        const isActor=named(p.a)||/^(?:my |our |your )/i.test(p.a)||/\b(?:person|animal|teacher|friend|man|woman|boy|girl|child|worker|human|people)\b/i.test(p.b)||local.some(t=>key(t.a)===key(p.a)&&t.kind===K.Action)
        if(!isActor)continue
     }
     const person=role(p.a),patient=bare(p.b),verb=p.v
     const t=m.b.replace(/(?:the |a |an )?α/gi,()=>person).replace(/β/g,()=>patient).replace(/γ/g,()=>verb)+"?"
     if(tokens(t).length>22||/α|β|γ|(?:the|an?) (?:the|an?) /i.test(t)||state.focus.experience?.past.some(e=>fold(e.reply)===fold(t)))continue
     const score=(shape+same+rowScore(r,drive+2,hash(m.b)))*lex.m.dialogue!.modeling
     if(score>0)result.push({index:j,plan:{move:"learned inquiry",text:cap(t),score,prompt:{mode:fold(t.split(" ")[0]),a:p.a,v:p.v,b:p.b,word:p.extra||p.v},basis:"I adapted a question from an earlier conversation."}})
   }
 }
 return result.sort((a,b)=>b.plan.score-a.plan.score)
}
export function fill(state:Work,s:string):Meaning|undefined{
 const slot=state.focus.request
 if(!slot||s.includes("?")||s.length>110)return
 const detail=clean(s)
 if(!detail||/^(?:i don't|because of that|ask me|yes|no|maybe|can we|tell me|thanks|possibly|actually|let's)/i.test(detail))return
 const event:Meaning={kind:K.Action,a:slot.a,v:slot.v,b:slot.b,extra:slot.word}
 if(slot.mode==="why"&&/^because /i.test(detail))return {...event,why:detail.slice(8)}
 if(slot.mode==="where"&&/^(?:in|on|by|at|under|above|beside|next to|outside|across|near|inside|behind|between|below|over|underneath) /i.test(detail)||
    slot.mode==="when"&&/^(?:next|last|at|on|by|during|before|after|in|since|yesterday|just|today|tomorrow|this)\b/i.test(detail))
   return {...event,scope:slot.mode,b:slot.b+" "+detail.replace(/^./,s=>s.toLowerCase())}
 return
}
export function inquiries(lex:Lexicon,state:Work,q:string,data:Binding[],prompt:boolean,updates:Sparse[],cues:[string,number][]):Plan[]{
 if(!lex.m.dialogue!.modeling)return []
 const local=targets(data,state)
 if(!local.length)return []
 const gain=lex.m.dialogue!.modeling
 const probe=q.match(/^(where|when) (?:did|does|do) (.+?) ([a-z'-]+) (.+)$/i)
 if(probe){
    const thing=bare(probe[4].replace(/^(?:her|his|their|your|my) /i,""))
    const hit=data.find(p=>p.kind===K.Action&&key(p.a)===key(/^(i|we)$/i.test(probe[2])?"you":probe[2])&&root(probe[3])===p.v&&
       key(p.b).startsWith(key(thing)+" ")&&
       (p.scope===fold(probe[1])||/ (?:in|at|on|by|under|behind|near|next to) /i.test(p.b)))
    if(hit)return [{text:cap(role(hit.a))+" "+(hit.extra||hit.v)+" "+perspective(hit.b)+".",move:"recall role",score:24*gain,fact:hit}]
 }
 if(qWords.test(q)&&!prompt&&q.length<130){
    for(const p of local.slice(0,8)){
      const form=abstract(q,p)
      if(!form)continue
      const m=project(lex,{kind:K.Inquiry,a:String(p.kind),v:p.v,b:form})
      m.push(drive,p.kind,1.5,drive+1,hash(p.v),2,drive+2,hash(form),1.5)
      updates.push(m);break
    }
 }
 if(!prompt){
    if(qWords.test(q)||/[?]/.test(q)||/^(?:no|yes|so|actually|if|when|please|because|for example|suppose|but|then|instead|remember|now|let)\b/i.test(q))return []
    const event=local.filter(p=>p.index>=state.blocks.length&&p.kind===K.Action&&!p.why&&p.extra&&!/not|never|can|will|should|n't/i.test(p.extra))
    const last=state.focus.experience?.past.at(-1)
    if(event.length!==1||last?.move==="learned inquiry")return []
    const match=read(lex,state,event).find(t=>t.plan.score>=4.8&&/^(?:why|where|when|how) did /i.test(t.plan.text))
    if(!match)return []
    cues.push(["inquiry row",match.index+1],["inquiry support",match.plan.score])
    return [{...match.plan,score:gain*11.8}]
 }
 const mention=q.match(/\babout (.+)/i)?.[1]
 const selected=mention?local.filter(p=>key(p.a)===key(mention)||key(p.b)===key(mention)):local
 const picked=read(lex,state,selected)
 const best=picked[0]
 if(!best)return []
 cues.push(["inquiry row",best.index+1],["inquiry support",best.plan.score])
 return picked.slice(0,3).map(t=>({...t.plan,score:gain*19+t.plan.score}))
}
