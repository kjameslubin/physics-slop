import type {Lexicon} from "./encode"
import {fold,tokens,Trace} from "./types"
import {hash,Kind as K,project,Work,Sparse,Binding} from "./plastic"
import {content,dot,root,bare,perspective,article,named} from "./syntax"
import {op,has,context,sense,reaction} from "./effect"
import {cap,Plan,clean} from "./realize"
import {details,pairFocus,frame,roleId,ref,clauses,related} from "./frame"
import {continueAgenda} from "./agenda"
import {powers} from "./powers"
import {associative} from "./association"

const axis=0x72600000
export type Change={actor:string,literal:string,verb:string}
export type Point={changes?:Change[],signals:number[],newTerms:string[],mode:string,scene:string[],source:number}
type Sample={x:number[],y:number,src:number}
const cache=new WeakMap<Sparse,Sample>()
const code=(s:string)=>hash("turn "+s)
const hasText=(s:string,t:string)=>content(s).includes(root(t))
const address=(s:string)=>code("move "+s)
const rejection=/\b(?:what do you mean|confusing|not what|i meant|i mean|didn't ask|you keep|already|off topic|why did you|lost me|not sure what|doesn't make sense|misunderstood|stop|nothing to do with|rather talk|asked you|going in circles|again and again)\b/i
const end=/\b(?:let's (?:end|leave|stop|finish)|i'll leave (?:it|you)|head(?:ing)? (?:out|off)|call it a (?:night|day)|have to (?:run|go)|time (?:for me )?to go|talk later|enough for (?:now|today)|end (?:it|here)|goodnight|good night|thanks for (?:playing|the chat|chatting|listening|your help|talking|keeping)|see you (?:later|soon)|goodbye)\b/i
const role=(v:string)=>v.replace(/^explore /,"").replace(/\d+$/,"*")
function vector(lex:Lexicon,text:string,history:string[],p:Plan){
 const x=context(lex,text)
 const features=new Set<number>([...x.keys()])
 const family=role(p.behavior?.family??p.move)
 const detail=content(p.text),question=p.text.includes("?")
 const known=new Set(content(history.slice(-4).join(" ")))
 features.add(address(family))
 features.add(code("form "+(question?"query":"contribution")))
 features.add(code("time "+Math.min(2,history.length)))
 features.add(code("anchor "+Number(detail.some(k=>known.has(k)))))
 features.add(code("echo "+Number(dot(p.text,text)>.64)))
 features.add(code("relation "+Number(!!p.fact)))
 features.add(code("size "+Math.floor(Math.min(3,tokens(p.text).length/9))))
 features.add(code("new "+Number(detail.some(k=>!known.has(k)&&!content(text).includes(k)))))
 return [...features]
}
function read(r:Sparse){
 const found=cache.get(r)
 if(found)return found
 const x:number[]=[]
 let y=0,src=0
 for(let i=3;i<r.length;i+=3){
   if(r[i]===axis&&r[i+2])x.push(r[i+1])
   if(r[i]===axis+1)y+=r[i+2]
   if(r[i]===axis+2&&r[i+2])src=r[i+1]
 }
 const s={x,y,src}
 cache.set(r,s)
 return s
}
// The prior has two votes of neutrality. Similarity depends on the act,
// the situation and choices such as whether a new idea joined an old one.
function prediction(x:number[],bank:Sample[],family:string){
 const set=new Set(x),seen=new Set<number>()
 let sum=0,mass=2
 const vote=bank.map(b=>{
    const n=b.x.filter(i=>set.has(i)).length
    const same=b.x.includes(address(family))
    const q=n/Math.sqrt(Math.max(1,b.x.length*x.length))
    return {b,w:Math.pow(q,3)*(same?3:.18)}
 }).filter(t=>t.w>.08).sort((a,b)=>b.w-a.w)
 for(const {b,w} of vote){
    if(!b.src||seen.has(b.src))continue
    seen.add(b.src)
    sum+=b.y*w;mass+=w
    if(seen.size>=16)break
 }
 return sum/mass
}
export function consequence(lex:Lexicon,state:Work,input:string,t:Trace){
 const old=state.focus.exchange,w=lex.m.dialogue!
 if(!t.focus)return
 if(t.focus.exchange===old)delete t.focus.exchange
 if(!w.collect||!old||!w.consequences||!w.education||/^(?:how do you know|where did you (?:get|hear|learn)|what do you mean)[?.! ]*$/i.test(input))return
 const partner=sense(lex,input)
 const explicit=reaction(lex,state,input)
 const signals=new Map<string,number>()
 const repair=rejection.test(input)||[...explicit.values()].some(v=>v<0)
 const pickup=old.newTerms.filter(k=>hasText(input,k))
 const fresh=content(input).filter(w=>!old.newTerms.includes(w)&&!old.scene.includes(w))
 if(repair)signals.set("repair",-2.8)
 else {
   if(has(partner,"delight")&&explicit.size)signals.set("delight",1.6)
   if(has(partner,"resolution")&&explicit.size)signals.set("resolution",2.1)
   if(has(partner,"approval")&&explicit.size)signals.set("approval",.85)
   if(pickup.length&&fresh.length>=2&&!/^you (?:said|asked)/i.test(input))signals.set("pursuit",1.75)
   else if(has(partner,"uptake"))signals.set("interest",1.1)
   if(!signals.size&&end.test(input))signals.set("ending",0)
 }
 if(!signals.size)return
 const r=project(lex,{kind:K.Reward,a:old.mode,v:"preceded",b:[...signals.keys()].join(" ")})
 for(const k of old.signals)r.push(axis,k,1)
 for(const [k,v] of signals)r.push(axis+1,code(k),v)
 r.push(axis+2,old.source,1)
 ;(t.updates??=[]).push(r)
 t.cues.push(["new details pursued",pickup.length],["alternative interpretation",+repair])
}
const request=/\b(?:what (?:would|could|might|do you|if|about|else|happens|should|makes|next|sort)|how (?:might|about|would|could|should)|why (?:would|might|do you)|can (?:we|you)|imagine|suppose|any (?:ideas|thoughts)|tell me (?:more|something)|your turn|let's|you pick|would you|who (?:might|would|could)|where (?:would|might|could)|keep going|what's next|do you ever)\b/i
const askDirect=/^(?:which|who|where|when|what|does|is|has|are|did|how|why|can|tell me|would you|was|define|remember|do you)\b/i
const factPlan=/^(?:answer|recall|name binding|learn |revision|repair|apply|rehearse|remember|acknowledge|instruction|learned move|learned question|time |decision|direction|story beat|clarif|confirm|request|preference|bound|rule|revision|coached|quantity|why |reason |attribute|argument|retrieve|induced|meeting|role|example|condition|settle|meet|introduction)/
const session=(text:string)=>/\b(?:tale|story|storytelling|invent|imagine|fantasy|ending|character|mystery|clue|scene|narrator|plot|pretend)\b/i.test(text)
const firstName=(s:string)=>s.split(" ").map(cap).join(" ")
const definite=(s:string)=>ref(s.replace(/^(?:the|an?)/i,m=>m.toLowerCase()))
export function assess(lex:Lexicon,state:Work,input:string,question:boolean,plans:Plan[],cues:[string,number][],data:Binding[]){
 const w=lex.m.dialogue!
 if(!w.ground||!input)return
 const hist=state.focus.experience?.past??[],last=hist.at(-1),h=hist.slice(-6),user=h.map(e=>e.user)
 const contextWords=h.flatMap(e=>[e.user,e.reply]),prior=contextWords.join(" ")
 const q=clean(fold(clauses(input).at(-1)??input)),all=fold(input)
 const x=sense(lex,input)
 const invite=request.test(q),direct=question&&askDirect.test(q)&&!invite
 const fiction=session(user.join(" ")+" "+input)||h.some(t=>/^(?:engage (?:cross|inscription|pursue|character|trade)|explore (?:imagine|play|extend))/.test(t.move)&&t.reply.includes("clue"))||!!(state.focus.exchange?.mode==="imagine"&&last&&dot(input,last.reply)>.1)
 const past=state.focus.exchange
 const adoption=(past?.newTerms??[]).filter(t=>hasText(input,t))
 const correction=rejection.test(input)
 const active=last&&!!(adoption.length||dot(last.reply,input)>.14||/\b(?:that|it|those|what next|go on|that's|then|exactly|the same|why|there|another|would you|that idea|you said|tell me more)\b/.test(all))
 const evidence=pairFocus(lex,input,user)
 const current=details(lex,input)
 // An idea can be adopted several exchanges after it was proposed.
 // A correction that quotes an idea supplies no positive evidence.
 const accepted=h.flatMap((v,i)=>{
   const following=[...h.slice(i+1).map(e=>e.user),input].filter(s=>!rejection.test(s))
   const before=[...h.slice(0,i).map(e=>e.user),v.user].join(" ")
   return details(lex,v.reply).filter(d=>!hasText(before,d.head)&&following.some(s=>hasText(s,d.head)))
 })
 const prompt=content(input),bank=state.blocks.filter(b=>b[1]===K.Reward).map(read)
 const interesting=(s:string)=>!!s&&content(s).length>0&&!/^(?:nothing|other|its|me|that|something|there|here|when|maybe|perhaps|probably|more|well|we|only|i|him|her|they|it|do|today|what|tell|any|else|you|a lot|both|she|he|neither|either|yes|no|how|always|something|very|could|guess|got|if|actually|yourself|think|okay|is|now|oh|let's|be|exactly|hi|hello|instead)\b/i.test(s)
 const add=(k:string,s:string,z:number,why?:string)=>{
    if(!s||h.some(v=>fold(v.reply)===fold(s)))return
    plans.push({move:"engage "+k,text:cap(s),score:z*w.ground,basis:why??"I was connecting details from the conversation. I could be wrong."})
 }
 powers(lex,state,input,plans)
 const topFact=plans.some(p=>(p.fact&&p.score>=11||p.score>=15&&factPlan.test(p.move))&&!/^paraphrase|follow-up|learned move/.test(p.move))
 const priorChange=past?.changes?.length?past.changes:undefined
 const thread=accepted.at(-1)
 const focus=current.at(-1)??evidence.terms[0]
 const distinct=evidence.terms.filter(t=>interesting(t.surface)&&t.head!==focus?.head)
 const second=thread&&thread.head!==focus?.head?thread:distinct.find(t=>t.head!==focus?.head)
 const term=focus?definite(focus.entity):"",other=second?definite(second.entity):""
 const known=new Set(content(user.join(" ")+" "+input))
 const left=state.focus.topicPath
 const matched=!!(thread||left&&hasText(input,roleId(left.detail)))
 const protectedInput=/^(?:if|when|actually|instead|try saying|a better|reply|i meant|correct|remember|you (?:said|should|could|just)|my name|i'm (?:called|named)|tell me a story|write|teach|i prefer|say |don't |thanks|thank you)/i.test(input)
 const pass=frame(lex,clauses(input).find(s=>!s.includes("?"))??"")
 if(priorChange&&priorChange.length&&last){
    const options=priorChange.slice().sort((a,b)=>dot(b.actor+" "+b.verb,q)-dot(a.actor+" "+a.verb,q))
    const a=options[0],b=options[1]
    const theme=current.find(d=>!options.some(c=>roleId(c.actor)===d.head||hasText(c.verb,d.head)))
    const previous=options.map(c=>c.actor+" can "+c.literal).join(", and ")
    if(correction||/\b(?:really|real life|actual|actually|normally|difference|can (?:a|the)|which|what did i|what do you know)\b/i.test(q)){
       add("separate",cap(previous)+". The rest was my invention.",21)
    }else if(/\b(?:why|mean|how did you|where did you get)\b/.test(q)){
       add("explain","I started with what "+a.actor+" can do, then imagined it could "+a.verb+" instead. I wanted to see what would change.",20)
    }else if((invite||active||question)&&b){
       const link=theme?ref(theme.entity):b.actor
       if(/\b(?:about|title|call it|name|subject|theme)\b/.test(q)){
          add("subject","How about “"+firstName(bare(link))+"”? I'd have "+a.actor+" tell the story of the day it forgot how to "+a.literal+".",19)
       }else if(/\b(?:where|place|send|go|travel)\b/.test(q)){
          const place=associative(lex,a.actor+" "+a.verb+" "+b.actor,data)[0]?.place
          if(place)add("place","I'd put "+a.actor+" "+place+". Imagine seeing it "+a.verb+" there for the first time.",18)
       }else{
          add("trade","What if "+a.actor+" can still "+a.literal+", but only when "+b.actor+" starts to "+b.verb+"? Now they need each other.",18.5)
       }
    }
 }
 if(end.test(q)&&!question)add("close",fiction?"I'm glad we made that story together. See you next time!":"Thanks for spending some time with me. Take care!",34)
 if(/^(?:would you like|want|do you want|can i|may i) (?:to hear|tell you|share|run|show you)\b/i.test(q))add("invite","Yes, I'd like to hear it. Where should we start?",20)
 if(question&&/^(?:who|what|which)\b/.test(q)){
   for(const f of [pass,...evidence.fields]){
     if(!f.verb||!f.agent||!f.patient||!/\b(?:was|were|is|got) [a-z]+ by\b/i.test(f.text))continue
     const actor=/^(?:who|what) (?:[a-z]+ed|[a-z]+s |did the |was responsible|did it)|\bby whom\b/i.test(q)
     if(!content(q).includes(f.verb)&&!actor&&!/\bwho\b/.test(q))continue
     add("identify",cap(perspective(actor?f.agent:f.patient))+".",16)
     break
   }
 }
 if(!protectedInput&&!topFact&&!correction&&!state.focus.decision){
   const grounding=anchor(lex,input,user,accepted.map(t=>t.head))
   if(grounding&&w.continuity&&last){
     const {a,b,lead,place}=grounding
     const story=fiction||session(input)
     const opinion=/\b(?:think of (?:that|it)|make of (?:it|that|this)|any theories|think (?:it|that) means|what could it mean|why do you think|how do you explain|what's going on|what do you make)\b/.test(q)
     if(opinion&&!has(x,"advise")&&!has(x,"feeling")&&b){
        add("interpret","What catches my attention is "+a+". I wonder if someone wanted you to connect it with "+b+".",15.8)
     }
     if(story&&/^(?:who|what|how|where|why)\b/i.test(q)&&!/^what (?:is a|is an|does .* mean)|^where (?:did|is|are|was|were) (?:my|the) |^who (?:did|was|is|has|said|made|gave)\b/.test(q)){
        const spot=place??"where nobody would think to look"
        const consequence=b?" That's how they'd know to look for "+b+".":" I'd let them work out what it means."
        const subject=lead?ref(lead):"the last person to see "+a
        if(/^who\b/.test(q))add("witness","I'd choose "+subject+"."+consequence,16.3)
        else if(/^where\b/.test(q))add("stage","I'd put "+a+" "+spot+". "+cap(subject)+" would find it first.",15.2)
        else if(/^(?:why|how)|cause|explain|reason|makes?|happen(?:ed)? to/.test(q)&&b){
           add("motive","What if "+a+" is a signal? Maybe "+subject+" is trying to warn someone about "+b+".",16.1)
        }else if(/(?:inside|behind|beyond|other side|on the|through|out of|in the|underneath|hidden|across)\b/.test(q)&&b){
           add("across","Imagine finding a second copy of "+b+" there. This one has a date on it. Tomorrow.",16.3)
        }else if(/(?:next|happens?|more|where|saw|see|change|guess|discover|try)\b/.test(q)&&b){
           add("scene","I'd have "+subject+" recognize "+a+". They saw it once before, in a dream about "+b+".",15.8)
        }
     }
     if(story&&!question&&/let's (?:make|use|imagine|begin|start)|how about|what if we|our (?:story|beginning)/.test(all)&&b){
        add("begin","Let's start with "+a+". Every day it moves a little closer to "+b+", but nobody ever sees it move.",15)
     }
   }
   const link=clauses(input).slice(0,-1).join(" ")
   const fields=[...(link?[frame(lex,link)]:[]),...evidence.fields].filter(f=>f.verb&&f.patient)
   const a=fields[0],b=fields.slice(1).find(t=>t.verb===a?.verb&&t.agent!==a.agent)
   if(a&&b&&/\b(?:common|similar|alike|same|both|connection|connects|difference|contrast)\b/i.test(q)&&interesting(a.patient)&&interesting(b.patient)){
      add("parallel",cap(perspective(b.agent))+" and "+perspective(a.agent)+" both "+a.verb+" things. One chose "+perspective(b.patient)+", the other "+perspective(a.patient)+".",16)
   }
   if(thread&&term&&other&&fiction&&(active||question&&focus&&hasText(user.join(" "),focus.head))&&(invite||/^(?:what's|what is) (?:inside|in|on|behind)/.test(q))&&!/^(?:what does|which|who is)\b/.test(q)){
      const t=ref(thread.entity),detail=t===term?other:term
      const about=term===t?other:t
      if(/^(?:what(?:'s| is)|who(?:'s| is)) (?:inside|in|on|behind|under)\b/.test(q)&&!data.some(b=>b.kind===K.Location&&dot(b.b,term)>.5)){
         add("reveal","I'd put a drawing of "+about+" there. On the back, in tiny letters, it says “Look again.”",17)
      }
      const person=evidence.terms.find(v=>v.tag===18)
      const who=person?ref(person.entity):"the person who found "+t // the participant remains hypothetical
      if(/\b(?:end|ending|last|final|finish)\b/.test(q)){
         add("return","I'd end where we started, with "+t+". Only this time "+who+" knows what to do with it.",17)
      }else if(/\b(?:what if|what (?:is|was|would be) inside|opening|inside|hiding|find|reveal|discover|say|read|written|message|name|called|first word)\b/.test(q)){
         const name=roleId(detail)
         add("inscription","What if there's a tiny drawing of "+detail+" inside "+t+"? Someone knew to put it there.",14.9)
         if(/\b(?:word|message|read|written|say)\b/.test(q))add("voice","Just one word, “"+cap(name)+".” I'd give "+who+" a reason to recognize it.",16)
      }else if(/\b(?:why|reason|how come|explain)\b/.test(q)){
         add("motive","Maybe "+who+" wants us to notice "+detail+". What if "+t+" was left there on purpose?",16.3)
      }else if(/\b(?:who|whose)\b/.test(q))add("character","I'd bring in someone who recognizes "+t+" at once. They know what happened to "+detail+", too.",15.8)
      else{
        add("cross","What if "+who+" had seen "+detail+" before, but only in a picture of "+t+"?",14)
        add("pursue","I'd let "+who+" leave with "+detail+". The next morning, "+t+" is gone.",13.6)
      }
   }
   if(thread&&active&&question&&/\b(?:why did you|why that|what made you|what about|why would you|how come|mean by)\b/.test(q)&&last){
      const nearby=associative(lex,last.user,data).find(i=>hasText(i.detail,thread.head))
      if(nearby)add("explain","I connected "+ref(thread.entity)+" with "+article(nearby.actor)+" trying to "+nearby.action+". Is that close to what you had in mind?",15.3)
   }
   if(last&&active&&term&&other&&!fiction&&!direct&&/^(?:what (?:would|could|do you think|else)|how (?:would|about)|any ideas|what comes to mind)\b/.test(q)){
      const old=associative(lex,user.slice(-3).join(" "),data)[0]
      if(old&&old.topic!==focus?.head&&!hasText(old.detail,focus!.head))add("build","I'd start with "+term+" and see if it could help someone "+old.action+". Where does "+other+" fit in?",10)
   }
   if(helpful(all)&&!question&&!has(x,"feeling")&&!fiction&&term&&other&&last&&!active&&prompt.length>4){
      const issue=frame(lex,input)
      if(issue.goal&&issue.goal.length<55)add("obstacle","What would make it easier to "+perspective(issue.goal)+"? Is "+other+" part of that?",8.8)
   }
   if(last&&term&&active&&thread&&!question&&!fiction&&adoption.length&&prompt.length>4&&!has(x,"feeling")){
      if(other)add("anchor","Now I'm curious about "+term+". Was that what made you think of "+other+"?",9.4)
   }
   if(termsReady(term,other)&&last&&question&&/^(?:what.?s (?:your|a)|would you|how do you|can you|do you|what do you)/.test(q)&&invite&&/^(?:what (?:about|do you think)|your turn|how about you|any ideas|what would you ask)/.test(q)){
     add("select","I'd pick "+term+". It's the connection with "+other+" that makes me curious.",9)
   }
 }
 continueAgenda(lex,state,input,data,plans,cues)
 // Estimate effects on all candidates before the shared word decoder.
 const turns=h.map(t=>t.reply)
 for(const p of plans){
   if(p.move==="engage close")continue
   const lexemes=content(p.text),fresh=Array.from(new Set(lexemes.filter(k=>k.length>=4&&!known.has(k)&&!hasText(prior,k))))
   const inherited=role(p.behavior?.family??p.move)
   const z=vector(lex,input,contextWords,p)
   const forecast=w.consequences&&bank.length?prediction(z,bank,inherited)*w.consequenceRead:0
   const scene=Array.from(new Set([...prompt,...lexemes]))
   p.exchange={changes:p.changes,mode:inherited,signals:z,scene,newTerms:fresh,source:hash(content(input).sort().join(" ")+"/"+inherited)}
   if(factPlan.test(p.move)&&!/^learned move/.test(p.move)||protectedInput)continue
   if(p.move==="learned move"&&p.fact&&dot(input,p.fact.a)===0&&!has(x,"dilemma")&&!state.focus.decision&&content(p.fact.a).length>=2&&!p.fact.extra)p.score-=6
   if(/^offer |^explore |^engage |^story |^pursue |^discovered |^learned (?:continuation|move)|^invite /.test(p.move)){
      const overlap=lexemes.filter(t=>known.has(t)).length
      if(turns.some(s=>s===p.text))p.score-=9
      if(/first clue|secret mission/.test(p.text)&&turns.some(s=>s.includes("first clue")||s.includes("secret mission")))p.score-=8
      if(last&&dot(p.text,last.reply)>.52&&dot(input,p.text)<.45)p.score-=5
      if(!overlap&&active&&matched&&fresh.length>2&&!p.fact)p.score-=3.1
      if(direct&&!overlap&&!p.fact)p.score-=3
      if(!fiction&&!invite&&/\b(?:first clue|mission|hidden door)\b/i.test(p.text)&&!has(x,"playful"))p.score-=3.4
      if(fiction&&thread&&hasText(p.text,thread.head))p.score+=.5
      if(forecast)p.score+=Math.min(2.7,Math.max(-3.5,forecast))
      if(p.move==="learned continuation"&&!overlap&&fresh.length>=3)p.score-=6
   }
   if(/could you still (?:the|a|an|my|your|his|her|it) |\b(?:a|an|the) (?:a|an|the) /i.test(p.text))p.score-=15
   if(/listen|sit with|company/.test(p.move)&&!/\b(?:i|me|myself|we|i'm|i've)\b/i.test(input)&&!has(x,"feeling"))p.score-=9
 }
 if(bank.length)cues.push(["conversational outcomes",bank.length])
 if(adoption.length)cues.push(["shared details",adoption.length])
}
const helpful=(x:string)=>/\b(?:goal|hoping|trying|need|want|would like|how can|aim)\b/.test(x)
const termsReady=(a:string,b:string)=>!!a&&!!b&&a!==b

// Score candidate referents across the discourse. Both speakers contribute
// terms, but a suggestion needs independent acknowledgement to become shared.
function anchor(lex:Lexicon,s:string,past:string[],agreed:string[]){
 const scenes=new Map<string,{n:number,value:string,head:string}>()
 let lead="",place=""
 const lines=[...past,s]
 const mentions=new Set(agreed)
 for(const [i,line] of lines.entries()){
    const relative=lines.length-i-1
    const eligible=details(lex,line)
    for(const [j,term] of eligible.entries()){
       const k=term.head
       if(!k||/^(?:question|possibility|theory|one|place|other|side|mine|idea|first|beginning|bit|picture|lot|way|example|start|end|happen|guess|second|that|next|let|part|story|word|person|anything|reason|really|right|explain|scene|day|week|time|tell|chapter|price|copy|signal|name|now|line|thought|try|find|mean|cause|change|thing|case|example|bit|sound|matter|character|use|new|imagine|nice|conversation|point)$/.test(k))continue
       if(term.tag===18){if(!lead||i>1)lead=term.entity;continue}
       if(![0,5,6,8,10,11,13,15,17,19,20,22,23,24,27].includes(term.tag))continue
       if(term.tag===15)place="near "+ref(term.entity)
       const old=scenes.get(k)
       const n=1.35/(relative+.84)+(j===0?.34:0)+Number(mentions.has(k))*.6
       scenes.set(k,{value:old&&term.surface===k?old.value:ref(term.entity),n:(old?.n??0)+n,head:k})
    }
 }
 const items=[...scenes.values()].sort((x,y)=>y.n-x.n)
 if(!items.length)return
 const first=items.find(t=>hasText(s,t.head))??items[0]
 const b=items.find(t=>t!==first)
 return {a:first.value,b:b?.value,lead,place:place&&!place.includes(first.value)?place:undefined}
}
