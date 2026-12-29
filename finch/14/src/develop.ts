import type {Lexicon} from "./encode"
import {fold,tokens} from "./types"
import {Binding,Kind as K,hash,Work} from "./plastic"
import {clean,cap,Plan} from "./realize"
import {article,bare,content,perspective,dot} from "./syntax"
import {has,op,policy,sense,Thread,valence} from "./effect"
import {associative} from "./association"
import {scene,addr,open,concept} from "./attentionRoles"

const direct=/^(?:what (?:is|are|was|were|does|did|happened)|who (?:is|does|was|has|will|can|did)|when|where (?:is|are|was|did)|how (?:many|much|long|far|old|do you know)|why did|which .* (?:first|last)|tell me about|define|explain|is (?:it|a|the)|are (?:you|we|they)|does|did|if |suppose |instead|actually|remember|my name|please|let's stop)\b/i
const veto=/\b(?:thanks for|thank you for|time to go|be going|got to go|leave it|stop here|goodbye|have to run|that's all|that's enough|that's it|change the subject)\b/i
const withArticle=(x:string)=>"the "+bare(x)
const unhelpful=/^(?:the |a |an )?(?:it|you|there|this|that|thing|one|much|something|maybe|why|how|yes|me|very|more|us|we|favorite|way|idea|today|choice|anything|first|next|something else|different|another|place|then|where|everyone|everything|everybody|anyone|here|some|quite|your|what|sort|kind|really|who|time|day|do|new|would|good|pretty)$/i
function focus(lex:Lexicon,s:string){
 const ctx=scene(lex,s)
 for(const label of ["phrase last","object last","actor 0","noun last"]){
    const v=ctx.roles.get(addr(label))?.surface
    if(!v||unhelpful.test(v)||/[,.'?!]|^(?:my|your|her|his|their|our|I|in|to|from)\b/i.test(v)||tokens(v).length>4)continue
    const word=tokens(v).at(-1)!
    if(!open(word)||unhelpful.test(word)||concept(lex,word)?.pos!==0)continue
    return withArticle(v)
 }
}
export function develop(lex:Lexicon,state:Work,text:string,question:boolean,data:Binding[],plans:Plan[],cues:[string,number][]){
 const w=lex.m.dialogue!,q=clean(fold(text)),history=state.focus.experience?.past??[],last=history.at(-1)
 if(!w.imagination||veto.test(q)&&!question||q.length<4||plans.some(p=>p.fact?.kind===K.Name))return
 const {x,score,support}=policy(lex,state,text),m=sense(lex,text)
 const old=state.focus.topicPath
 const moved=valence(lex,state,text)
 const reject=moved<0
 const ctx=content(text),invited=/\b(?:how about you|what about you|what do you think|can you imagine|do you ever|do you like|do you enjoy|what would|what if|your turn|any (?:ideas|thoughts)|you pick|you choose|what might|what else|what could|have you ever|next|imagine|let's)\b/i.test(q)
 if(/^(?:no[, ]|i meant|i mean|say |you (?:said|told)|try (?:saying|asking)|a better|when i |if i |how do i teach|how do you know|what do you mean|my name|(?:a|an) [\w'-]+ (?:is|means) )/i.test(q))return
 if(plans.some(p=>/^(?:learned move|learned question|bound roles|elicited|coached|apply |retriev|rule|choose |time |follow |decision|problem|next step|ask constraint|instruction)/.test(p.move)&&p.score>6))return
 if(state.focus.decision||/\b(?:deciding|decide|choosing|choose) between\b/i.test(q)&&!invited)return
 if(plans.some(p=>p.score>13&&/^(?:feedback |learn|revision|correction|rehearse|follow instruction|draft message|use answer|bound roles|recall|sit with|continue listening|offer company|story beat|pursue idea|answer|teach)/.test(p.move)))return
 if(direct.test(q)&&!invited&&!old)return
 // A previously chosen thought is an obligation. A partner can end it,
 // ask for its basis or take it somewhere else.
 const related=old&&last&&(dot(last.reply,text)>.09||moved>0||/\b(?:then|that|there|this|next|why|what about|go on|tell me more|what else|how so|you mean|what happens|your idea|your turn|keep going)\b/.test(q))
 const offer=(k:string,s:string,z:number,thread?:Thread)=>{
    if(!s||history.some(h=>fold(clean(h.reply))===fold(clean(s))))return
    if(history.slice(-4).some(h=>h.move==="explore "+k)&&!related)z-=4.8
    const p=score(k),votes=support(k)
    const strength=(z+p)*w.imagination
    const plan:Plan={move:"explore "+k,text:cap(s),score:strength,behavior:{family:k,key:op(k),context:[...x]},topicPath:thread,
      basis:votes>=2?"I recognized a pattern in how you responded on other occasions. I'm trying it here.":"I was following an association. It's a possibility, not something I know happened."}
    if(strength>4)plans.push(plan)
 }
 const cue=/\b(?:it|this|that|them|us|here|our|we|there|one|you|they|he|she)\b/i.test(text)
 const initial=associative(lex,text,data)
 const nearby=history.slice(-3).reverse().flatMap(h=>associative(lex,h.user,data))
 const scene=initial[0]??nearby[0]
 const archive=history.slice(-4)
 const lastWords=archive.map(h=>h.user+" "+h.reply).join(" ")
 const motif=nearby.find(t=>lastWords.includes(t.detail))
 if(w.continuity&&last&&question&&/^(?:when|where) did (?:it|he|she|they)\b/.test(q)){
    const event=archive.map(t=>t.user).reverse().find(s=>!s.includes("?")&&/\b(?:at|on|in|near|during|after|before|around)\b/i.test(s))
    const link=event?.match(/\b(?:at|on|in|near|during|after|before|around) [^.!?,]{2,52}/i)?.[0]
    if(link&&(/^when/.test(q)===/\b(?:before|after|during|dawn|dusk|noon|night|morning|evening|afternoon|yesterday|sunset|midnight|day|week|minute|hour|\d+)\b/i.test(link))){
       offer("detail",perspective(link)+".",15)
       return
    }
 }
 if(motif&&w.continuity&&question&&(/\b(?:what's|what is|tell me about|what was|what did|how does|how did|what would|what else|what might)\b/.test(q))&&
    (dot(motif.detail+" "+motif.action,text)>0||has(x,"shared")&&dot(last?.reply??"",text)>.08)){
    const detail=withArticle(motif.detail)
    const rival=nearby.find(t=>t.actor!==motif.actor&&t.detail!==motif.detail)
    const actor=article(motif.actor)
    const theme=rival?.detail??motif.detail
    offer("extend","Maybe it's about "+actor+" trying to "+motif.action+". I'd put "+theme+" right at the center of it.",14.8,
      {operation:"extend",topic:motif.topic,detail,next:"What if "+detail+" meant something completely different to someone else?",step:0})
    return
 }
 if(invited&&/waiting for|looking for|hoping to see|looking out for/.test(q)&&nearby.length){
   const thing=nearby[0]
   offer("hypothesis","My guess is "+article(thing.actor)+". Maybe they always leave "+thing.detail+" "+thing.place+".",15,
    {operation:"hypothesis",topic:thing.topic,detail:thing.detail,next:"I'd look "+thing.place+" for a sign that they've been there before.",step:0})
   return
 }
 if(old&&question&&/\bwhere (?:would|could|should|will|might) (?:we|he|she|it|they)\b/.test(q)&&nearby.length){
    offer("extend","I'd send them "+nearby[0].place+". That's where they could "+nearby[0].action+".",16)
    return
 }
 if(scene&&question&&/\b(?:do you (?:like|enjoy|love)|how do you feel about|what do you like about|what's good about)\b/.test(q)){
    offer("personal","What interests me about "+withArticle(scene.topic)+" is how "+scene.detail+" can help someone "+scene.action+". What draws you to it?",13.8,
      {operation:"personal",topic:scene.topic,detail:scene.detail,next:"If I could visit, I'd look "+scene.place+" first.",step:0})
    return
 }
 if((old||scene)&&question&&/\b(?:call|name|title)\b/.test(q)&&/\b(?:could|should|would|let's|shall|give|suggest)\b/.test(q)&&!/\b(?:my|your) name\b/.test(q)){
    const detail=old?.detail??scene.detail
    const name=bare(detail).split(" ").map(cap).join(" ")
    const affix=nearby.find(t=>!t.detail.includes(detail)&&t.topic!==scene?.topic)
    const title="The "+name+(affix?" and the "+bare(affix.detail).split(" ").map(cap).join(" "):"")
    offer("connect","I'd call it “"+title+".” That leaves a little room for a mystery.",21)
    return
 }
 if(scene&&/\b(?:what would you do|would you try|what would you try|how would you start)\b/.test(q)&&!has(x,"feeling")){
   offer("sequence","I'd start "+scene.place+". I'd be looking for "+scene.detail+" to help me "+scene.action+".",15.5)
   return
 }
 if(related&&old&&w.continuity){
    if(reject){
       offer("clarify","I took us off on a tangent about "+old.detail+". What part of your question did I miss?",12)
       return
    }
    if(old.step===0&&old.next&&(question||invited||moved>0||has(x,"shared"))&&(!direct.test(q)||question&&dot(text,last!.reply)>.1||invited)){
       offer("extend",old.next,17*w.continuity,{...old,step:1})
       return
    }
 }
 if(reject||has(x,"feeling")||direct.test(q)&&!invited||question&&plans.some(p=>p.fact&&p.score>=10))return
 if(question&&!invited&&!has(x,"dilemma")&&!has(x,"story")&&!has(x,"playful"))return
 if(!question&&!invited&&ctx.length<2)return
 const start=plans.length,actors=initial.length?initial:cue&&invited?nearby:[]
 const personal=has(x,"past")&&has(x,"self")
 const free=personal||has(x,"story")||has(x,"playful")||has(x,"unusual")||invited
 const subject=focus(lex,text)
 const theme=subject??(actors.length?withArticle(actors[0].topic):undefined)
 if(!free&&history.length===0&&ctx.length<=3&&!has(x,"habit")&&!has(x,"friction"))return
 if(theme&&has(x,"habit")&&support("change")>1){
    offer("change","What would be different if you changed just one thing about "+theme+"?",8)
 }
 const two=text.match(/\b(?:between|(?:rather|prefer|like|choose|pick)) (.{2,45}?) (?:or|and|over|to) (.{2,40}?)(?:[.?!,]|$)/i)
 if(two&&invited&&question){
    const [a,b]=two.slice(1).map(s=>perspective(s))
    const pick=hash(a+b)%2?a:b
    offer("choice","I'd start with "+pick+". Would you miss "+(pick===a?b:a)+" if you had to give it up?",12)
 }
 for(const [rank,idea] of actors.slice(0,3).entries()){
    const a=article(idea.actor),d=idea.detail,def=withArticle(d),v=idea.action,loc=idea.place
    if(history.slice(-5).some(h=>fold(h.reply).includes(fold(d))))continue
    const strength=(invited?10.8:free?8.9:6.9)+Math.min(1.6,idea.score*.65)-rank*.58
    const suggest=(k:string,opening:string,follow:string,gain=0)=>{
       const plan:Thread={operation:k,topic:theme??idea.topic,detail:d,next:follow,step:0}
       offer(k,opening,strength+gain,plan)
    }
    const prior=actors.find(t=>t!==idea&&t.actor!==idea.actor&&t.detail!==idea.detail&&t.score>=idea.score*.7)
    const join="I'd let "+a+" discover it first. They might be the only one who could "+v+"."
    if(personal){
       suggest("personal","I wonder if a small detail like "+d+" could bring it all back. What's the part you remember best?",
       "You've given me a picture of it. I'd want to keep that detail, even if the rest got a little blurry.",1)
    }
    if(free){
       suggest("imagine","I'm picturing "+d+" "+loc+". What if that was the first clue?",join)
       suggest("play","I'd give "+a+" a secret mission. They have to "+v+" without anyone noticing.",
        "The giveaway would be "+d+" "+loc+". Would anyone work it out?",has(x,"playful")?.7:-1.2)
       suggest("extend",cap(article(idea.actor))+" notices "+d+" "+loc+". It's just enough to "+v+".",join,-.25)
       if(prior)suggest("connect","I'm trying to fit "+d+" and "+prior.detail+" into one scene. Who would notice both?",
         "I'd pick "+a+". They might use "+withArticle(prior.detail)+" to "+v+".",-.35)
    }
    if(theme&&has(x,"unusual")||invited){
       suggest("hypothesis","Maybe there's a way to "+v+" with nothing more than "+d+".",
       "I'd start by looking "+loc+". That's where I'd expect to find "+def+".",-.6)
    }
    if(!free&&has(x,"describe")||personal||support("detail")>=2){
       suggest("detail","I keep thinking about "+d+" "+loc+". What did you notice first?",
        "I was wondering if "+def+" might help someone "+v+".",-.45)
    }
    if(theme&&support("reverse")>=2)suggest("reverse","What if we looked at "+theme+" through the eyes of "+a+"?",
     "They might notice "+d+" before anyone else.",-1)
    if(theme&&support("omit")>=2)suggest("omit","Imagine taking "+theme+" out of the picture. What would be left?",
       "I'd look for "+d+". It might tell us how things used to be.",-1)
 }
 if(start<plans.length)cues.push(["situational proposals",plans.length-start],["analogous demonstrations",Math.max(0,...plans.slice(start).map(p=>support(p.behavior!.family)))])
}
