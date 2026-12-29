import {Binding,Focus,Kind as K,Meaning} from "./plastic"
import {fold} from "./types"
import {clean,cap,Plan} from "./realize"
import {key,content,perspective,render} from "./syntax"

// These dimensions hold temporary commitments. They are not consulted
// after a conversation reset or copied into a numerical snapshot.
export type Topic={mode:"listen"|"plan"|"reflect"|"compose"|"teach",focus:string,detail?:string,ask?:string,turns:number}

// Remove incompatible readings before surface realization. Only the active
// margin changes. The prior block is still available for undo and recall.
export function current(rows:Binding[],q:string){
 const seen=new Set<string>(),past=/\b(?:before|formerly|previous|previously|originally|used to|earlier|first|last time)\b/i.test(q)
 const stale=new Set<string>()
 return rows.filter(p=>{
    const id=key(p.a),exclusive=
       p.kind===K.View?"view "+key(p.scope||"")+" "+p.extra:
       p.kind===K.Name?"name":p.kind===K.Location?"place":
       p.kind===K.Action?"event "+p.v+" "+key(p.b):
       p.kind===K.Property||p.kind===K.Exclusion||p.kind===K.Category?"assert "+key(p.b):
       p.kind===K.Practice?"reply "+(p.extra?String(p.why):""):p.kind===K.Form?"form "+p.v:
       p.kind===K.Implication?"infer "+p.extra+" "+p.b.replace(/^.*? ∣ !?/,""):
       p.kind===K.Expression?"expression":""
    if(!exclusive)return true
    const k=id+"/"+exclusive
    if(past&&(p.kind===K.Location||p.kind===K.Name)&&!stale.has(k)){
       stale.add(k)
       if(rows.some(t=>t.index<p.index&&t.kind===p.kind&&key(t.a)===id))return false
    }
    if(seen.has(k))return false
    seen.add(k)
    return true
 })
}
const salient=(s:string)=>clean(s).replace(/^(?:(?:well|so|oh|actually|yeah|you know|honestly|um|I guess|I think|maybe|mostly|just|I mean|probably)[, ]+)+/i,"").replace(/,? (?:I guess|I think|mostly|I suppose|probably|to be honest|really|I suppose|I would say)$/i,"")
const talk=(s:string)=>perspective(s).replace(/\byou've\b/gi,"you've").replace(/\bI’ll\b/g,"you'll")
const tone=/\b(?:lonely|alone|awful|upset|nervous|hurt|scared|unhappy|stressed|anxious|worried|frightened|sad|angry|exhausted|frustrated|afraid|discouraged|tired|overwhelmed|terrified|rough|terrible|struggling|confused|bored|miss|difficult|hard)\b/i
const helpful=/\b(?:what (?:can|should|could|would|do)|how (?:can|should|could|would|do)|any (suggestions|ideas|advice)|help me|advice|suggestions|can you help)\b/i
const soundsLikeQuestion=/^(?:who|what|which|how|why|where|can|could|would|have|do|did|will|when|is|are|tell me|please|does|should)\b/i
const compose=/\b(?:write|send|draft|word|compose|text|email|message)\b/i
function active(s:string,old:Focus){
 const next=old.thread
 if(!next||/^(?:change|switch|let's move|something else|never mind|forget it|anyway|thanks|thank you|bye|different topic)\b/i.test(s))return
 if(/^(?:who is|what is (?:a |an |the |my |your )|tell me (?:a|about)|can you (?:tell|explain)|what did |who (?:did|does)|where (?:is|does))\b/i.test(s))return
 return {...next,turns:next.turns+1}
}
export function converseAbout(input:string,q:string,f:Focus,old:Focus,links:Binding[],writes:Meaning[]){
 const s=fold(q),out:Plan[]=[]
 const add=(text:string,move:string,score=9.5)=>out.push({text,move,score})
 const question=soundsLikeQuestion.test(q)||input.endsWith("?")
 const x=salient(q),text=talk(x)
 const recent=f.thread=active(q,old)
 const last=old.claim
 const event=writes.at(-1)
 if(!/\b(?:name|called)\b/i.test(input)&&/^((what (?:have|did) i (?:just )?(say|tell you|mention)(?: just now| again)?)$|(?:can you )?(?:repeat|remember|recall|tell me) (?:what i (?:just )?(?:said|told you|asked)|the last thing i said))/.test(fold(input))&&old.previous){
    const line=old.previous
    add("You "+(soundsLikeQuestion.test(line)?"asked":"said")+", “"+line+(soundsLikeQuestion.test(line)?"?":".")+"”","reflect words",16)
 }
 const name=links.find(p=>p.kind===K.Name&&p.a==="you")
 if(name&&/^(?:do you (?:remember|know) me|remember me|who am i|what(?:'s| is) my name)/i.test(input))add("Your name is "+name.b,"identify",12)
 if(/\b(?:keep me company|could use a friend|someone to talk to|talk (?:to|with) me|stay (?:here )?and talk|chat (?:with me|for a while)|just talk|listen to me|need a friend)\b/i.test(input)){
    f.thread={mode:"listen",focus:"",turns:0}
    add("Of course"+(name?", "+name.b:"")+". I'm here. What's on your mind?","offer company",10.1)
 }
 if(/\b(?:just (?:listen|want you to listen)|only listen|need you to listen|no advice|don't (?:try to )?(?:fix|solve|give))\b/.test(s)){
    f.thread={mode:"listen",focus:recent?.focus||"",turns:0}
    add("I'm listening. Take your time.","listen",12)
 }
 const stand=q.match(/^(?:I'm|I am|I've been|I have been|I feel|I'm feeling|I was feeling|I felt|I get|I'm getting) (?:feeling |a (?:little|bit) |really |so |pretty |very |quite )?(\w+)(?: (?:of|about|over|by|with|at|that|because|since|after|from|when) (.+))?$/i)
 if(!question&&stand&&tone.test(stand[1])){
    const topic=stand[2]??""
    f.thread={mode:recent?.mode==="listen"?"listen":"reflect",focus:topic,turns:0,detail:stand[1]}
    if(!topic)add("When did you start feeling "+stand[1]+"?","invite detail",9.7)
    else if(!/\b(i|we|it|he|she|they|you|is|was|has|had|will)\b/i.test(topic))add("What about "+talk(topic)+" makes you feel "+stand[1]+"?","invite a reason",9.8)
    else add("I can see why that might be hard. What would you like to be different?","invite intention",9.6)
 }
 if(!question&&/^(?:i miss |i've (?:barely|hardly)|i haven|i don't (?:get to|see|know)|i moved|nobody |i wish |i used to|i keep |i'm having trouble )/.test(s)&&recent?.mode==="listen"){
    const focus=text.replace(/^you /i,"")
    f.thread={...recent,focus}
    const why=x.match(/\b(?:since|after|when) (.+)/i)
    add(why?"It sounds like things changed "+talk(x.slice(why.index))+". What's different now?":"So "+text+". What's that been like?","listen",11)
 }
 if(recent&&!question&&!writes.length&&/^(?:listen|reflect)$/.test(recent.mode)&&x&&content(x).length&&!/^(i want|a |an |my name|if |when |no|yes|hello|hi|tell |explain |help |ask |let's|write |please |thanks|goodbye|something else|sorry|well)/i.test(x)){
    f.thread={...recent,focus:recent.focus||x,detail:x}
    if(recent.mode==="listen")add("I'm still here. Tell me more about that.","listen",8.6)
    else if(recent.turns===1)add(cap(text)+". What do you imagine might happen?","explore worry",9.4)
    else add("What would help most right now?","invite intention",8.6)
 }
 if(recent&&/^(reflect|listen)$/.test(recent.mode)&&helpful.test(s)){
    const idea=recent.focus||recent.detail
    add("I'd start with one thing you can influence"+(idea&&idea.split(" ").length<5?" about "+talk(idea):"")+". What's the smallest step you could take today?","break down concern",10.3)
 }
 if(recent&&/^(reflect|listen)$/.test(recent.mode)&&/get(?:s)? (?:any )?(?:easier|better)|always (?:feel|be) (?:this|like)/.test(s))add("It can get easier. I can't tell you when. Has anything helped, even a little?","support",11)
 const intent=q.match(/^(?:I (?:really )?(?:want|need|hope|plan|would like)|I'd like|I'm (?:thinking of|hoping|trying|going|planning)|I am (?:trying|planning)|help me|I could use help) (?:to |with )?(.+)/i)
 if(intent&&!compose.test(q)&&!/\b(?:between|choose|decide|pick|listen|friend|talk|help you|advice|either|or|something else|story)\b/i.test(q)){
    const aim=clean(intent[1]).replace(/^how to /i,"")
    f.thread={mode:"plan",focus:aim,turns:0}
    const doing=/^\w+ing\b/.test(aim)
    if(!doing&&/^(?:a |an |some |the |another )/i.test(aim))add("What sort of "+aim.replace(/^(?:a |an |some |the |another )/i,"")+" do you have in mind?","clarify aim",8.8)
    else if(!doing)add("What have you tried so far to "+talk(aim)+"?","explore aim",9.1)
    else add("What appeals to you about "+talk(aim)+"?","explore aim",9)
 }
 if(recent?.mode==="plan"&&f.thread===recent&&recent.turns<5){
   if(/^(nothing|not (?:much|yet|a lot|sure)|no idea|i haven't|i don't know)/i.test(s)||helpful.test(s)){
     add("Let's start small. What would count as a first success for you?","set goal",9.4)
   }else if(!question&&!writes.some(m=>m.kind!==K.Action&&m.kind!==K.Property)&&!compose.test(s)&&!f.decision){
      f.thread={...recent,detail:x}
      if(recent.turns===1)add("So "+text+". What's the hardest part so far?","plan follow-up",9)
      else if(recent.turns===2)add("What would make that easier?","identify obstacle",8.7)
   }
 }
 if(last&&last.a==="you"&&old.reply&&/^what (?:do you (?:think|suggest)|should i do|would you do)/.test(s)&&!f.decision&&last.kind===K.Action){
   add("You mentioned that "+render(last)+". What's the outcome you're hoping for?","orient",6.7)
 }
 if(event&&event.kind===K.Action&&event.a==="you"&&!question&&/^(enjoy|love|like|play|read|collect|prefer|practice|study|learn)$/.test(event.v)&&!event.why&&event.b){
    const topic=event.b
    add(/^to /i.test(topic)?"What do you like most about that?":"What got you interested in "+talk(topic)+"?","pursue interest",9)
 }
 if(old.asked?.startsWith("skill:")&&!question&&!old.decision&&!writes.length&&!/^(anyway|thanks|no|bye|hello|hi|let's|i want|i need|what|how|when|if|new|forget|change|ask|could|tell|help)/i.test(x)){
    const detail=salient(x)
    const context=old.previous?.replace(/^(?:I (?:want|would like|need|plan)|I'm trying) to /i,"")
    const topic=context&&!/^\w+ /.test(context)?"":context
    if(detail&&topic)add("I'll keep that in mind. What else should I know?","take an answer",6)
 }
 return out
}
