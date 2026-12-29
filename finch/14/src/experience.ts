import {admission} from "./context"
import {request,continueTurn,demonstrate} from "./follow"
import {Evidence,weigh,redirect,recordFit,priors} from "./relevance"
import {example,compare} from "./analogy"
import type {Lexicon} from "./encode"
import {fold,tokens,Trace} from "./types"
import {Kind as K,hash,join,Work,Binding,Sparse,unpack,project,Meaning,Focus} from "./plastic"
import {Plan,cap,clean,realize} from "./realize"
import {content,perspective,render,key,dot,explain,clause} from "./syntax"
import {align} from "./construction"

// Offsets in the COO wire format. The two small namespaces below are
// independent of the token, spelling, next-word and role projections.
const source=0x78000000, origin=source+1, veto=0x79000000, trust=veto+1, policy=veto+2
type Link=[number,number,number]
type Feature=[number,number]
export type Weights={fit:Record<number,number>,lexical:Link[],policy:Link[],threshold:number}
type Event={basis?:string,alignment?:Evidence,user:string,reply:string,move:string,answerTo?:string,features:Feature[],subject:string,source?:number,selected?:string,frame?:number[],why?:string}
export type Experience={past:Event[],dispute?:Event,excluded?:number[],scene?:number,span?:number,subject?:string,question?:string,answered?:boolean}
const acts=["clarify","contrast","illustrate","reason","hear","next","choice","apply","detail"] as const
type Act=typeof acts[number]
const name=(k:string)=>hash("move "+k)
const feature=(k:string)=>hash("input "+k)
const seq=(s:string)=>tokens(fold(s)).filter(t=>/[\p{L}\p{N}]/u.test(t))
const concepts:Record<string,string>={
 definition:"define meaning means definition what_is what's refers",
 uncertain:"unsure unclear puzzled lost confused understand follow confused puzzled baffled confusing unclear puzzling stuck grasp",
 explore:"curious wonder puzzling confusing confused understand question think",
 personal:"i i've i'm my we our myself us me",
 worry:"afraid worried nervous guilt guilty afraid dread worry disappointed unsure miss hurt frustrated anxious restless embarrassed tense uncomfortable exhausted struggling scared lonely upset",
 delight:"excited thrilled delighted pleased proud relieved wonderful glad happy accepted won",
 conflict:"but though although however except despite yet torn instead",
 plan:"organize organise design plan build make start begin preparing arrange create project practice improve learn new trying host run",
 desire:"hope want wish trying need like love enjoy",
 ask:"should could would advice ideas suggest help how_can what_can what_should how_should",
 explain:"why reason because how_come explain evidence makes",
 writing:"write reply draft respond email note message text wording",
 example:"case instance sample example illustrate for_instance",
 alternatives:"either choose compare between decide difference differ versus distinguish different",
 story:"story fable imagine pretend fictional tale storybook character act_out example suppose role pretend imagine let's_imagine scene play part",
 quotation:"said says wrote called told claims quoted reports told",
 limit:"only can't cannot unable too enough limited without nobody",
 detail:"which where who whose when how_much how_many",
 answer:"because mostly especially part thing hardest difficult problem",
 people:"friend sister parent father mother family brother coworker colleague boss neighbor team partner daughter son cousin uncle aunt someone teacher",
 possibility:"maybe possible might perhaps could possibly suppose guess mean",
 change:"actually changed change correction instead meant now moved earlier",
 situation:"happened got went spent thought saw did found took started arrived asked",
}
const prior:Record<Act,Record<string,number>>={
 clarify:{uncertain:4.2,explore:1,definition:1.8,question:1.1},
 contrast:{alternatives:3.2,conflict:1.8,personal:1.2,question:1},
 illustrate:{definition:2.7,explore:1.5,example:3,uncertain:1.4},
 reason:{explain:3.5,question:1.5,continuation:1},
 hear:{worry:4,personal:2.4,conflict:1.2,people:1,question:-2,ask:-2},
 next:{plan:3.7,personal:1.8,ask:2,desire:1,question:.7,limit:1},
 choice:{worry:1.6,personal:2,conflict:2,alternatives:1,ask:.7},
 apply:{writing:4,personal:1.3,people:1,ask:2,continuation:1},
 detail:{personal:1.5,delight:3.4,situation:2.4,explore:.7,story:1.8}
}
export function conversationWeights():Weights{
 const lexical:Link[]=[],policy:Link[]=[]
 for(const [group,list] of Object.entries(concepts)){
    for(const w of new Set(list.split(" ")))lexical.push([hash(w),feature(group),1])
 }
 for(const act of acts)for(const [k,v] of Object.entries(prior[act]))policy.push([feature(k),name(act),v])
 return {fit:priors(),lexical,policy,threshold:4.6}
}
function cues(lex:Lexicon,q:string,old:Focus){
 const t=seq(q),x=new Set(t.concat(t.slice(1).map((s,i)=>t[i]+"_"+s)).map(hash))
 const found=new Map<number,number>()
 for(const [i,j,w] of lex.m.conversation!.lexical)if(x.has(i))found.set(j,Math.max(found.get(j)??0,w))
 if(q.includes("?")||/^(what|why|how|when|who|where|do|does|is|can|could)\b/i.test(q))found.set(feature("question"),1)
 if(old.reply)found.set(feature("continuation"),1)
 for(const word of new Set(content(q)))found.set(hash("word "+word),.55)
 return found
}
const has=(x:Map<number,number>,s:string)=>x.has(feature(s))
const stable=(k:K)=>[K.Practice,K.Implication,K.Method,K.Expression,K.Query,K.Form,K.Credit,K.Contrast,K.Change].includes(k)
const stamp=(r:Sparse)=>{for(let i=r.length-3;i>=0;i-=3)if(r[i]===origin)return r[i+1];return hash("row "+r.join(","))}
const labels=(r:Sparse)=>{
 const xs:number[]=[]
 for(let i=3;i<r.length;i+=3)if(r[i]===source)xs.push(r[i+1])
 return xs
}
const wordsFor=(xs:number[])=>xs.includes(feature("story"))?"an imagined situation or example":xs.includes(feature("quotation"))?"a report of what someone said":"an earlier statement"
function projection(rows:Sparse[],axis:number){
 const m=new Map<number,number>()
 for(const row of rows)if(row[1]===K.Feedback)
   for(let j=3;j<row.length;j+=3)if(row[j]===axis)m.set(row[j+1],(m.get(row[j+1])??0)+row[j+2])
 return m
}
export function visible(lex:Lexicon,state:Work,input:string,all:Binding[]){
 const w=lex.m.dialogue!,start=state.focus.start??state.blocks.length
 const dropped=projection(state.blocks,veto),scope=projection(state.blocks,trust)
 const context=input+" "+(state.focus.topic??"")
 const allow=admission(lex,state,input,all)
 return all.filter(p=>{
    const row=state.blocks[p.index]
    if(state.focus.experience?.excluded?.includes(p.index))return false
    if((dropped.get(stamp(row))??0)*w.revision<-.5)return false
    if(p.index>=start||stable(p.kind))return true
    if(!allow(p))return false
    if(row.some((v,i)=>i%3===0&&v===0x7f000006)&&!/remember|last time|earlier|before|did i say/i.test(input))return false
    const evidence=labels(row)
    const strength=evidence.reduce((v,id)=>v+(scope.get(id)??0),0)
    if(strength*w.revision<-.5)return false
    // Keep facts addressable by the entities involved. A shared function
    // word or a very common action alone supplies little identity evidence.
    if(w.relevance>0&&p.a==="you"&&p.kind===K.Action&&dot(context,p.b+" "+(p.why??""))===0)return false
    return true
 })
}
const normalize=(s:string)=>clean(fold(s)).replace(/^(ok(?:ay)?|actually|well|so|but|hey|wait|sorry)[, ]+/,"")
const about=(s:string)=>clean(s).replace(/^(?:and |but |so |now )?(?:(?:i'm|i am|i've been|i was|i feel) (?:a little |really |very |so )?[\w'-]+ (?:about|over|that) |(?:i|we) (?:really )?(?:want|need|hope|plan|would like|'d like) to |(?:what's|what (?:is|are)|explain|define|tell me about) (?:an? |the )?)/i,"").split(/[,?.!]/)[0].trim().split(" ").slice(0,16).join(" ")
function subject(q:string,old:Focus){
 const cleaned=q.match(/^(?:i\x27m not sure i understand|i(?:'m| am) (?:puzzled|confused|curious|unsure) (?:about|by)|i (?:don't|can't|cannot|do not)(?: quite)? (?:understand|get|follow|grasp)|what (?:does|do)) (.+?)(?: mean)?[?.!]*$/i)
 if(cleaned)return cleaned[1]
 const s=about(q)
 return s&&!/^(that|this|it|one|you|me|i|us|why|how|what|again|yes|no|really|ok)$/i.test(s)&&s.split(" ").length<=9?s:old.experience?.subject||old.topic||"that"
}
const cited=(s:string)=>"“"+clean(s).replace(/[“”"]/g,"'")+"”"
function evidence(p:Meaning){
 if(p.kind===K.Name&&p.a==="you")return "your name was "+p.b
 if(p.kind===K.View)return render(p)
 if(stable(p.kind))return "a pattern you taught me"
 return render(p)
}
const ok=/^(?:yes|exactly|right|that's it|that's right|correct|good|great|perfect|that helps|that helped|much better|that's better|helpful|nice|thanks)\b/
const issue=/^(?:no\b|nope\b|wrong\b|not (?:quite|really|exactly|what|so|that)|you (?:got|have|are|didn't|don't|keep|missed|misunderstood|repeated|ignored|forgot)|that (?:doesn't|didn't|isn't|wasn't)|that's (?:not|wrong|off)|i (?:didn't|don't|never|already|meant|was only)|try again|please don't|stop |don't )/
const feedback=/\b(?:not (?:right|true|correct|helpful|what i)|wrong|incorrect|mistake|misunderstood|misread|mixed up|mixing up|not my|made (?:that|it) up|off topic|unrelated|irrelevant|missed (?:my|the) point|that was (?:just|only)|that (?:doesn't|didn't) help|isn't (?:true|correct|right|helpful)|you keep|you just|you (?:said|assumed|asked|called|defined|repeated|chose|suggested|told me|claimed|answered)|i never (?:told|said)|you've (?:got|called|said)|too (?:vague|formal|long|personal|generic))\b/
const reason=/^(?:why (?:did|do|would|are|were|have) you (?:think|say|ask|believe|call|tell|assume|use|choose|mention|bring|answer|suggest|decide|give|take|make|expect|conclude)|how (?:do|did|would) you (?:know|decide|conclude|get|come|reach|arrive)|what (?:did you|makes you|made you|are you basing|was your reason)|where did (?:that|you)|what's your evidence|on what basis|how so|are you sure|can you (?:justify|explain) (?:that|your))\b/
const disown=/\b(?:not (?:me|mine|my|true|real|right|correct)|isn't (?:my|true|right|real)|wasn't (?:my|me|true|real)|wrong (?:name|person|place|one)|i (?:never|didn't) (?:say|tell)|i'm not|i am not|forget that|take that back|made (?:that|it) up|mistook|you misunderstood|i was (?:only |just )?(?:pretending|joking|acting)|that was (?:only |just )?(?:a |an |the |part of|for |from |in )|only (?:a|an|in) |just (?:a story|an example|pretend)|false|incorrect|not the case)\b/
function responseType(s:string):Act|undefined{
 if(/\b(example|instance|illustrate|show me one|concrete)\b/.test(s))return "illustrate"
 if(/\b(difference|distinguish|contrast|compare|comparing|different)\b/.test(s))return "contrast"
 if(/\b(listen|hear me|empathy|how i feel|sympathy|comfort|just talk)\b/.test(s))return "hear"
 if(/\b(reason|explain|why|because|justify|evidence)\b/.test(s))return "reason"
 if(/\b(rephrase|message|wording|write|draft)\b/.test(s))return "apply"
 if(/\b(ask|clarify|question|missing)\b/.test(s))return "clarify"
 if(/\b(advice|suggest|suggestion|step|solution|idea|propose|plan)\b/.test(s))return "next"
 return undefined
}

function score(lex:Lexicon,state:Work,x:Map<number,number>,a:string){
 let n=0,change=0
 const j=name(a)
 for(const [i,k,v] of lex.m.conversation!.policy)if(k===j)n+=v*(x.get(i)??0)
 for(const r of state.blocks)if(r[1]===K.Feedback){
   let product=0,energy=0,demand=0
   for(let t=3;t<r.length;t+=3)if(r[t]>=policy&&r[t]<0x7b000000&&r[t+1]===j){
     product+=r[t+2]*(x.get(r[t]-policy)??0)
     energy+=r[t+2]**2
   }
   if(!energy)continue
   for(const v of x.values())demand+=v*v
   const cosine=Math.abs(product)/Math.sqrt(energy*demand||1)
   if(cosine>=lex.m.dialogue!.similarity)change+=product
 }
 if(Math.abs(change)<1)return {n,delta:0}
 return {n,delta:Math.max(-12,Math.min(12,change*lex.m.dialogue!.transfer))}
}
// Only active input features take part in the local signed outer product.
function reinforce(r:Sparse,e:Event,a:string,value:number){
 const norm=Math.max(1,e.features.reduce((sum,[,w])=>sum+w*w,0))
 for(const [x,w] of e.features)if(w>.15)r.push(policy+x,name(a),Math.fround(w*value/norm))
}
const broad=new Set(["question","continuation","personal","people","detail","ask"].map(feature))
const live=(xs:Map<number,number>)=>{
 const out=new Map<number,number>()
 for(const [id,w] of xs)out.set(id&0x00ffffff,broad.has(id)?.12:w)
 return out
}
function topicOf(input:string,old:Focus){
 const t=subject(input,old)
 const aboutInput=clean(input).match(/\b(?:about|with|of|over|for|because of|trying to|learn to) (.+?)(?:[.!?]|$)/i)
 return aboutInput?.[1]??t
}
function turnPhrase(a:Act,s:string,e:Event|undefined){
 const short=perspective(s)
 const topic=cited(s)
 switch(a){
  case "hear":return "That sounds hard. What part of it has been weighing on you?"
  case "contrast":return "Could we compare two cases? When would you use "+topic+", and when would it be a poor fit?"
  case "illustrate":return "Could you give me an example of "+topic+" so I can try to explain it back?"
  case "clarify":return "What would you like me to understand about "+topic+"?"
  case "reason":return e?.why?"Because "+e.why+".":"What makes you think "+topic+" fits here?"
  case "choice":return "Would it help to think through your options, or would you like to talk about how it feels?"
  case "apply":return "Who are you writing to, and what would you like them to understand?"
  case "detail":return "What stands out most to you about "+short+"?"
  case "next":return "What would a good first step look like to you? We could start with what you have and what's missing."
 }
}
function recall(old:Focus,input:string){
 const past=old.experience?.past??[]
 const weight=(e:Event,i:number)=>dot(e.reply,input)*3+dot(e.user,input)+.12*i
 return past.map((e,i)=>({e,n:weight(e,i)})).sort((a,b)=>b.n-a.n)[0]?.e
}
function bindNegative(e:Event,r:Sparse,scene:boolean){
 if(e.source!==undefined)r.push(veto,e.source,-1)
 if(scene)for(const id of e.frame??[])r.push(trust,id,-1)
}
// Discourse control observes who said what. A request for a reason causes
// no durable write. A denial or demonstration can change a later decision.
export function instance(lex:Lexicon,state:Work,input:string,prefix:string,temp:number,start:number):Trace|undefined{
 const old=state.focus,goal=old.experience?.past.at(-1)?.subject
 const s=normalize(input)
 const given=input.match(/^(?:(?:an?|another) (?:good |simple |clear |real )?(?:counter)?example of (.+?) (?:is|would be)|(?:for example|for instance|like|say|consider)[, :]) (.+)$/i)
 const ask=s.match(/\b(?:example|instance|case) of (.+?)(?: please)?$/)||s.match(/^(?:how would you illustrate|what is|what's|explain|what does) (.+?)(?: mean)?$/)
 const target=given?.[1]??(ask?.[1]&&!/^(?:that|this|it)$/.test(ask[1])?ask[1]:goal)
 const reject=projection(state.blocks,veto)
 const prompted=old.experience?.question==="illustrate"
 const answer=clean(given?.[2]??input)
 const respond=(text:string,move:string,change:Sparse[],meaning:Meaning)=>{
    const focus:Focus={...old,previous:clean(input),topic:target,experience:{...old.experience,past:old.experience?.past??[],dispute:undefined}}
    return realize(lex,[{text,move,score:18,fact:meaning}],focus,change,old,start,prefix,temp,[["example",1]])
 }
 const analogy=compare(lex,state,input,r=>!reject.get(stamp(r)))
 if(analogy)return respond(analogy.reply,"compare examples",[],analogy.fact)
 if(!target||target.split(" ").length>7)return
 if((prompted||given)&&!input.includes("?")&&seq(answer).length>=3&&!/^(?:try|another topic|anyway|let me|ask|no|don't|i don't|i can't|what|how|that was|please|you|who|why|my name|forget|stop|hi|hello|when i say|thanks|let's|actually|that's|i meant|instead|yes)\b/.test(s)){
    const negative=/counterexample/i.test(input)
    const m={kind:K.Example,a:target,v:negative?"exception":"example",b:answer}
    const row=example(lex,m),updates=[row]
    const prior=old.experience?.past.at(-1)
    if(prior&&prompted&&prior.features.length){
       const r:Sparse=[0,K.Feedback,1]
       reinforce(r,prior,"illustrate",2.5)
       if(r.length>3)updates.push(r)
    }
    if(negative)return respond("That gives me a contrast. I'll count "+cited(answer)+" as a counterexample.","distinguish an example",updates,m)
    return respond("So "+cited(answer)+" is an example of "+cited(target)+". What would make it a close call?", "ground an example",updates,m)
 }
 if(!ask&&!/^(?:can you |could you )?(?:(?:give|show|tell) me )?(?:an? )?example/.test(s))return
 for(const row of [...state.blocks].reverse()){
   if(row[1]!==K.Example||reject.get(stamp(row)))continue
   const m=unpack(lex,row)
   if(m.v==="example"&&key(m.a)===key(target))return respond("One example of "+cited(m.a)+" you gave me was "+cited(m.b)+".","recall example",[],m)
 }
}
export function adapt(lex:Lexicon,state:Work,input:string,prefix:string,temp:number,start:number):Trace|undefined{
 const old=state.focus,history=old.experience
 if(!history?.past.length)return
 const prior=history.past.at(-1)!,s=normalize(input)
 const quote=/^(?:what did (i|you) (?:just )?(?:ask|say|tell)(?: me| you)?(?: last| earlier| before| just now)?|what was (my|your) (?:last |previous )?(?:question|reply|answer)|repeat (my|your) (?:last )?(?:reply|answer|question))$/.exec(s.replace(/^and /,""))
 const asks=reason.test(s)&&!/^why do you (?:think|believe) (?:people|we|they|some|the world)\b/.test(s)&&!/^what did you (?:do|like|learn|remember)\b/.test(s)
 const notices=/^(?:you (?:just )?(?:called me|told me|said|defined|asked me|claimed|used|answered|keep|repeated)|did you (?:just )?(?:say|call|ask)|you(?:'re| are) (?:going|talking|arguing|repeating|assuming)|that sounds|sounds |that seems|you've (?:said|used|called))\b/.test(s)
 const demonstrated=clean(input).match(/(?:^|[.,!] )(?:(?:you (?:could|should|might|can)(?: have)?|please|instead|try to|next time) (?:say|ask|reply|respond|have said|have asked|use)|(?:a |the )?(?:better|more helpful|good) (?:response|reply|answer|question) (?:would be|is)|try (?:saying|asking)|i(?:'d| would) (?:say|ask))[: ,]+[“"']?(.+?)[”"']?$/i)
 const advice=/\b(?:should|could|would|please|try|better|instead|helpful|prefer|rather|next time|want you to|wanted you to|need you to|it helps|can you just)\b/.test(s)&&/\b(ask|show|give|offer|listen|explain|tell|respond|suggest|answer|example|question|clarify|saying|compare|comparing|help)\b/.test(s)
 const challenge=feedback.test(s)||notices||/^(?:no|wrong|not really|not quite|that's wrong|nope|try again|you misunderstood|that didn't help)$/.test(s)
 const aside=history.dispute&&/^(?:it |i |that |you |we |no|right|yes|because|just|only|actually|the |this )/.test(s)
 const caseLabel=/\b(?:story|pretend|fictional|character|role|playing|game|imagined|example|quoting|hypothetical|scenario|made up|acting)\b/.test(s)
 const target=(aside||challenge||asks||demonstrated?history.dispute:undefined)??(notices||asks?recall(old,input):undefined)??prior
 const preference=s.split(/,\s*(?=(?:please |try |could |can |ask |give |offer |compare |show |explain |instead ))/).at(-1)??s
 const intent=responseType(preference.split(/(?:\binstead,?\s+|\.\s+|\bbut\s+)/).at(-1)!.replace(/^.*(?:don't|do not) .+?[,;] /,""))
 const orient=!!(advice&&intent&&!/\b(?:what (?:can|should|could|do|would)|why (?:do|did)|can (?:you|we)|will (?:you|we)|do you|how (?:do|can|would|should)|could (?:you|we))\b/.test(s)&&!/^(what|how|where|when|who|why|if|when i|could you tell me|can you tell me)\b/.test(s))
 const reject=disown.test(s)||/^you (?:got|have) .+ wrong$/.test(s)||/^(?:no|nope|wrong|that's wrong|not true|incorrect)$/.test(s)
 const yes=ok.test(s)&&s.split(" ").length<=5&&!s.includes("?")
 const patch:Sparse=[0,K.Feedback,1],events:Sparse[]=[]
 const next:Focus={...old,previous:clean(input),experience:{...history,dispute:undefined}}
 const finish=(text:string,move:string,keep=false)=>{
   if(keep)next.experience!.dispute=target
   if(patch.length>3)events.push(patch)
   const t=realize(lex,[{text,move,score:12}],next,events,old,start,prefix,temp,[["feedback connections",(patch.length-3)/3]])
   t.analysis={task:move,terms:[],support:["You · "+target.user,"Finch · "+target.reply],from:"earlier turn"}
   return t
 }
 if(prior.basis&&(asks||/^(why|how come|what makes you think so|why is that|how can you tell|explain|can you explain that|what do you mean)\b/.test(s)&&s.split(" ").length<=6)){
   return finish(prior.basis,"inspect reasoning",true)
 }
 if(/^(what was (?:my|your) first (?:message|question|reply)|how did (?:we|i) (?:start|begin))$/.test(s)){
   const first=history.past[0]
   return finish("The earliest exchange I can see starts with "+cited(first.user)+". I replied "+cited(first.reply)+".","speaker recall")
 }
 if(/^(?:what (?:about|did you mean by) that|what did you just mean|could you explain that|can you explain that|how come|what do you mean by that|why do you say that)$/.test(s)&&prior.why){
   return finish("Because "+perspective(prior.why)+".","inspect reason",true)
 }
 if(quote){
    const whose=quote.slice(1).find(Boolean)
    return finish(whose==="i"||whose==="my"?"You said "+cited(prior.user)+".":"I said "+cited(prior.reply)+".","speaker recall")
 }
 if(redirect(input)&&target.alignment&&!input.includes("?")){
    next.experience!.excluded=[...(history.excluded??[]).slice(-7),target.alignment.from]
    if(!target.alignment.signal.includes(hash("bound")))recordFit(patch,target.alignment,-11)
    const subject=clean(input).match(/\b(?:about|back to|return to|stick (?:to|with)|focus on|talking about|stay with) (.+?)(?:[.!?]|$)/i)?.[1]
    next.topic=subject
    delete next.claim;delete next.thread;delete next.decision;delete next.asked
    return finish(subject?"I went off track. Let's get back to "+perspective(subject)+". What would you like to figure out?":"That was a different situation. Can we go back to your question?","feedback redirect")
 }
 if(asks&&!demonstrated&&!reject){
   const why=target.selected==="a pattern you taught me"?"I followed a pattern you taught me.":target.why && target.selected?"I thought "+target.selected+" because "+target.why+".":target.why?"My reason was "+cited(target.why)+".":target.selected?
    "I used "+wordsFor(target.frame??[])+" as evidence that "+target.selected+".":"I was responding to "+cited(target.user)+". I don't have independent evidence for that."
   return finish(why+" Did I misunderstand something?","inspect support",true)
 }
 if(yes&&!history.dispute&&!prior.move.startsWith("feedback ")&&prior.features.length&&/^(?:yes,? (?:that |it )?(?:helps|helped)|much better|that helps|that's helpful|that worked|that's better|perfect|great question|good question|that's a good question|that was helpful)/.test(s)){
   reinforce(patch,prior,prior.move,4)
   if(prior.alignment)recordFit(patch,prior.alignment,3)
   return finish("I'm glad that helped. What would you like to try next?","feedback confirmation")
 }

 // A replacement that shares arguments with an earlier utterance can
 // teach an interpretation. Both directions use the existing role decoder.
 const gloss=clean(input).match(/^(?:(?:no|nope|sorry|well|actually|not quite)[,!. ]+)?(?:what I meant (?:was|is)|I meant|I mean|that means|what that means is|in other words)[,: ]+(?:that )?(.+)$/i)
 if(gloss){
   const form=align(target.user,clean(gloss[1]))
   if(form&&!target.user.includes("?")&&!/^(my|your|i|you|the|a|an|it|that|this)\b/i.test(form.a)&&form.a.split(" ").length>=3){
     const m=clause(gloss[1],{})
     events.push(project(lex,form))
     if(m)events.push(project(lex,m))
     if(target.source!==undefined)bindNegative(target,patch,false)
     return finish("I see. You used "+cited(clean(target.user))+" to mean "+cited(clean(gloss[1]))+".","feedback interpretation")
   }
 }
 if(demonstrated&&!/^(?:when|if|whenever) /.test(s)){
    const answer=clean(demonstrated[1].split(/(?:[.!?][’”"']|[”"])\s+(?=[A-Z])/)[0].replace(/[”"]$/,""))
    const form=align(target.user,answer)
    const ask=/\bask(?:ed|ing)?\b/i.test(demonstrated[0].slice(0,-demonstrated[1].length))||/^(?:who|what|when|why|where|which|how|do|did|can|could|are|is|would|have|was|will)\b/i.test(answer)||/\?[”"]?$/.test(input)
    const bound=target.answerTo&&demonstrate(lex,target.answerTo,target.user,answer,ask)
    if(bound){
       events.push(bound)
       return finish("Let me try that. "+cap(answer)+(ask?"?":"."),"feedback continuation")
    }
    if(form&&form.a.split(" ").length>=2){
       const m:Meaning={kind:K.Practice,a:form.a,b:form.b,v:ask?"ask":"offer",extra:form.a,why:form.b}
       events.push(project(lex,m))
       reinforce(patch,target,target.move,-5)
       return finish("Let me try that. "+cap(answer)+(ask?"?":"."),"feedback demonstration")
    }
 }
 if(orient&&intent&&!/^(?:can|could|will|would) you (?:please )?(?:write|give me|explain|show|describe)\b/.test(s)&&!/^(?:please )?(?:do not|don't|stop) [^.]+$/.test(s)&&!/^(?:when|if|whenever) /.test(s)&&!/\b(?:i need to|i want to|could you help|can you help)\b/.test(s)){
   const turn=turnPhrase(intent,target.subject,target)
   const wrong=target.move.replace(/^feedback /,"")
   if(intent!==wrong)reinforce(patch,target,wrong,-15)
   reinforce(patch,target,intent,13)
   next.experience!.question=intent
   return finish(turn,"feedback "+intent)
 }
 if(aside&&target.source!==undefined&&(/\b(?:actually|instead|wrong|correction|really|meant)\b/i.test(input)||/^no[, ]/.test(s))){
    const row=state.blocks.find(b=>stamp(b)===target.source)
    const fact=row&&unpack(lex,row)
    if(fact&&!stable(fact.kind)){
       const piece=clean(input.split(/[.!?]/)[0]).replace(/^(?:no|actually|correction|sorry)[, ]+/i,"").replace(/^(it|that|he|she)(?:'s| is) /i,()=>fact.a+" is ")
       const m=clause(piece,{topic:fact.a})
       if(m&&key(m.a)===key(fact.a)&&m.kind!==K.Exclusion&&key(m.b)!==key(fact.b)){
          bindNegative(target,patch,false)
          events.push(project(lex,m));next.claim=m
          return finish("Thanks for correcting me. "+explain(m)+".","feedback revision")
       }
    }
 }
 if((challenge||aside)&&!input.includes("?")){
   // Try substituting a corrected premise of the previous inference.
   // Only an explicit same-subject statement can replace its support.
   const parts=input.split(/[.!?]+/).map(t=>t.trim()).filter(Boolean)
   const replacement=parts.map(t=>clause(t,{})).find(p=>p&&p.b&&p.a!=="you"&&key(p.a)!=="you"&&p.v!=="say"&&p.v!=="mean"&&p.v!=="call")
   if(replacement&&target.why){
      for(const r of [...state.blocks].reverse()){
         if(r[1]!==replacement.kind)continue
         const p=unpack(lex,r)
         if(key(p.a)!==key(replacement.a)||p.v!==replacement.v||!fold(target.why).includes(fold(render(p))))continue
         if(fold(render(p))===fold(render(replacement)))break
         patch.push(veto,stamp(r),-1)
         events.push(project(lex,replacement));next.claim=replacement
         return finish("I was relying on "+cited(render(p))+". I'll reconsider that conclusion. "+explain(replacement)+".","feedback premise")
      }
   }
 }
 if((challenge||aside||reject&&issue.test(s))&&!(input.includes("?")&&!asks&&!notices&&!history.dispute&&!/^you /.test(s))){
   if(reject||challenge&&caseLabel){
     if(target.source!==undefined)bindNegative(target,patch,caseLabel||/\bpretend|fiction/.test(s))
     else reinforce(patch,target,target.move,-5)
     if(target.source!==undefined){
       return finish("I took "+cited(target.selected??target.reply)+" as given. I'll set that aside."+(caseLabel?" I'll be more careful about using that kind of example outside its context.":" What should I use instead?"),"feedback retraction")
     }
   }
   if(!challenge&&!reject&&!caseLabel)return
   if(!notices&&challenge)reinforce(patch,target,target.move,-4.5)
   if(target.alignment&&challenge&&/wrong|off topic|unrelated|irrelevant|mix|point/.test(s))recordFit(patch,target.alignment,-11)
   const own=cited(target.reply)+"."
   if(notices&&target.selected)return finish("I said "+own+" I was relying on "+wordsFor(target.frame??[]) +". Does it apply here?","inspect response",true)
   if(notices||/repeat|again|same|terms of|another|each other|one.*other/.test(s)){
      const previous=history.past.filter(e=>e!==target&&!/inspect|feedback/.test(e.move)).at(-1)
      return finish("I said "+own+(previous?" Before that I said "+cited(previous.reply)+".":"")+" Could you show me a case that would help us tell the difference?","inspect exchange",true)
   }
   if(target.why)return finish("I based that on "+cited(target.why)+". Which part should I reconsider?","inspect reason",true)
   return finish("I may have misunderstood. What should I change about "+cited(target.reply)+"?","inspect response",true)
 }
}
export function decide(lex:Lexicon,state:Work,input:string,plans:Plan[],signals:[string,number][]){
 const f=state.focus,m=lex.m.conversation!,w=lex.m.dialogue!,x=cues(lex,input,f),old=f.experience?.past.at(-1)
 const y=live(x)
 const theme=topicOf(input,f)
 const s=normalize(input)
 const open=!!f.experience?.question||has(x,"personal")||has(x,"explore")||has(x,"definition")||has(x,"ask")||has(x,"story")
 const boundary=state.focus.start??state.blocks.length
 for(const p of plans){
   weigh(p,input,state,m.fit,w.alignment)
   const index=(p.fact as Binding|undefined)?.index
   if(index!==undefined&&index<boundary&&p.fact&&!stable(p.fact.kind)&&![K.Name,K.Preference].includes(p.fact.kind)){
     // Information about a participant alone is weak evidence of an
     // answer to a different question. Discount unsupported retrieval.
     const context=input+" "+(f.topic??"")
     const overlap=dot(context,[p.fact.a,p.fact.v,p.fact.b].join(" "))
     if(overlap===0)p.score-=w.relevance*16
   }
   const d=score(lex,state,y,p.move).delta
   p.score+=d
   if(d)signals.push(["feedback on "+p.move,d])
 }

 const focus=subject(input,f)
 const prior=f.experience?.question
 const goal=old?.subject
 if(old&&prior&&goal&&!has(x,"question")&&s.split(" ").length>1&&!has(x,"change")){
    const part=perspective(clean(input))
    if((prior==="contrast"||prior==="clarify")&&!redirect(input)&&!/^(?:hi|thanks|no|yes|let|want|what|how|why|which|who|tell|i want|please)\b/.test(s)){
       if(goal!=="that"&&seq(input).length<22&&dot(goal,input)>0)plans.push({move:"use answer",text:"So the important detail about "+cited(goal)+" is "+cited(part)+". Have I got that right?",score:9.7})
    }
 }
 continueTurn(lex,state,input,plans)
 const previous=f.experience?.past??[]
 const follow=previous.at(-1)
 if(/\b(?:want to hear|would you like to hear|can i (?:share|tell|read)|let me (?:share|tell|read)|can we read|can you follow)\b/.test(s)&&/\b(?:story|poem|tale|mystery|first line|something|idea|together)\b/.test(s)){
    plans.push({move:"invite story",text:"Yes, go ahead. I'll follow along.",score:16})
 }
 if(follow?.move==="invite story"&&!has(x,"question")){
    plans.push({move:"listen to story",text:"I'm following. What happens next?",score:11})
 }
 if(has(x,"conflict")&&has(x,"personal")&&!has(x,"question")){
    const sides=clean(input).split(/[.!?] +/).at(-1)!.split(/,?\s+(?:but|yet|though|however)\s+/i)
    if(sides.length===2&&sides.every(v=>seq(v).length>2)&&!/\b(?:if|either|between|choose)\b/.test(s)){
       const [left,right]=sides.map(v=>perspective(v).replace(/^You /,"you "))
       plans.push({move:"hold alternatives",text:"So "+left+", and at the same time "+right+". Which part is on your mind most?",score:w.conversation*11})
    }
 }
 if(follow?.move==="hold alternatives"&&!has(x,"question")){
    plans.push({move:"listen",text:"What would you like to happen next?",score:w.conversation*10})
 }
 if(!open||/^(when|if|whenever|who|how many|where|goodbye|bye|hey|hello|hi|thanks|thank you|call me|my name|what is my|what's my|what's your|what is your|i am [a-z]+$)/.test(s))return
 for(const a of acts){
   const {n}=score(lex,state,x,a),delta=score(lex,state,y,a).delta
   const total=w.conversation*n+delta
   if(total<m.threshold||a==="clarify"&&!delta&&!has(x,"uncertain")||(!delta&&(a==="reason"||a==="illustrate"&&!has(x,"example")||a==="detail"&&!has(x,"delight"))))continue
   let text=turnPhrase(a,has(x,"uncertain")?focus:theme,old)
   if(a==="detail"&&has(x,"delight"))text="That's exciting! What part of it means the most to you?"
   if(a==="hear"&&has(x,"conflict"))text="It sounds like you have mixed feelings about this. What's pulling you in each direction?"
   if(a==="next"){
      const project=clean(input).match(/\b(?:want|need|hope|trying|plan|like) to (.+?)(?:[.?!]|$)/i)?.[1]
      text=project?"You want to "+perspective(project)+". What do you already have to work with?":text
   }
   if(a==="clarify"&&has(x,"definition")&&has(x,"alternatives"))text="Which sense of "+cited(focus)+" do you have in mind?"
   if(delta)signals.push(["feedback on "+a,delta])
   if(f.experience?.past.slice(-3).some(e=>e.reply===text))continue
   plans.push({move:a,text,score:total+2.2})
 }
}

export function remember(lex:Lexicon,state:Work,input:string,t:Trace):Trace{
 const x=cues(lex,input,state.focus),old=state.focus.experience
 const frame=t.focus??{}
 const history=frame.experience
 const context=has(x,"story")?2:Math.max(0,(old?.span??0)-1)
 const scope=[...(context?[feature("story")]:[]),...(has(x,"quotation")?[feature("quotation")]:[])]
 const updates=t.updates??[]
 const ix=t.selection,move=t.analysis?.task??"answer"
 const candidate=ix===undefined?undefined:t.relations[ix]
 // Attach a stable identity to statements. It survives removal of unrelated
 // blocks. Learned rules remain portable and have no episode labels.
 for(const [i,row] of updates.entries()){
    if(row[1]===K.Feedback||row[1]===K.Reading||row[1]>=K.Extraction||stable(row[1]))continue
    const id=hash([state.blocks.length+i,hash(input),hash(row.join(","))].join("/"))
    row.push(origin,id,1)
    for(const tag of scope)row.push(source,tag,1)
 }
 const addressed=move.startsWith("feedback ")?old?.dispute??old?.past.at(-1):undefined
 const ev:Event={basis:t.basis,answerTo:old?.question,alignment:t.alignment,user:input,reply:t.reply,move,features:addressed?.features??[...live(x)],subject:addressed?.subject??subject(input,state.focus)}
 if(candidate&&t.analysis&&t.analysis.support.length>=3&&t.analysis.from!=="earlier turn"){
   const rows=state.blocks.concat(updates)
   for(let i=rows.length-1;i>=0;i--){
      const row=rows[i]
      if(row[1]===K.Feedback||row[1]===K.Reading)continue
      const p=unpack(lex,row)
      if(p.a!==candidate.a||p.b!==candidate.b||p.v!==candidate.r)continue
      ev.source=stamp(row);ev.frame=labels(row);ev.selected=p.kind>=K.Extraction?"a pattern you taught me":evidence(p)
      if(p.kind<K.Extraction&&p.why&&![K.View,K.Practice,K.Expression,K.Implication].includes(p.kind))ev.why=p.why
      break
   }
 }
 if(!ev.why&&/\bbecause /i.test(t.reply))ev.why=clean(t.reply.split(/ because /i).at(-1)!)
 const asking=t.reply.includes("?")?(request(move)??acts.find(a=>move===a||move==="feedback "+a)):undefined
 const past=[...(old?.past??[]).slice(-7),ev]
 frame.experience={past,excluded:history?.excluded,subject:ev.subject,span:context,question:asking,dispute:move.startsWith("inspect ")?history?.dispute:undefined}
 t.focus=frame
 if(t.analysis){
   if(t.basis)t.analysis.support.push(t.basis)
   if(ev.source!==undefined)t.analysis.support.push("Source · "+wordsFor(ev.frame??[]))
   for(const [label,d] of t.cues)if(label.startsWith("feedback on "))t.analysis.support.push(label+" · "+d.toFixed(2))
 }
 return t
}
