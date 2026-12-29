import type {Lexicon} from "./encode"
import {associate,activation} from "./grounding"
import {Sparse} from "./plastic"
import {align,instantiate} from "./construction"
import {supplied} from "./deliberation"
import {Binding,Focus,Kind as K,Meaning} from "./plastic"
import {fold} from "./types"
import {content,dot,perspective,article,root,key,render} from "./syntax"
import {Plan,cap,clean} from "./realize"

// Reusable features of a discussion. Scores project *goals*, candidate
// attributes and demonstrated conversational moves onto a common space.
const dims=[
 "choose between option decide undecided decision compare recommend advice which pick torn rather either alternative",
 "idea plan schedule hope travel tomorrow weekend going project trip",
 "help explain mean why learn teach confused understand wonder question reason",
 "lonely lost anxious worried fear awful terrible sad tired upset angry nervous miss alone stress disappointed hard frustrated rough difficult",
 "good happy excited wonderful delighted glad love great news pleased fun amazing proud proud",
 "writing message note write email letter text say tell reply words sound warm respond",
 "hello hi hey morning afternoon evening greetings",
 "correct correction misunderstood mistake wrong sorry meant instead true change",
 "ask information need know detail more missing find clarification",
 "story tale imagine fictional invent pretend character adventures",
 "puzzle solution solve improve trouble problem broken fix stuck handle challenge struggling",
 "like prefer enjoy favorite interested interest love taste important value care priority matter",
 "gift present birthday friend family sister brother mother father parent wife husband girlfriend boyfriend partner",
 "cost budget expensive pay cheap afford price money time available hour limit constraint distance ability"
].map(content)
const signal=(s:string)=>{
 const bag=new Set(content(s))
 return dims.map(xs=>Math.min(1,xs.filter(k=>bag.has(k)).length*.65))
}
// Keep several realizations of the same request. A demonstration associates
// the number of its open phrase with that surface variant. It can therefore
// affect which auxiliary wins without a table of replacements.
const agreement=0x76000000
function number(s:string){
 const word=fold(clean(s)).split(" ").at(-1)||""
 if(/^(?:children|men|women|teeth|people|mice|feet|geese)$/.test(word))return 2
 if(/[^s]s$/.test(word)&&!/(?:ous|us|is|news|gas|lens)$/.test(word))return 2
 return 1
}
function alignNumber(p:Meaning){
 return p.extra&&p.why&&/[α-θ]$/.test(p.extra)&&/[α-θ]$/.test(p.why)?number(p.b):0
}
function matchNumber(p:Meaning,row:Sparse,s:string){
 let has=false,gain=0
 if(row)for(let i=0;i<row.length;i+=3)if(row[i]===agreement){
   has=true
   if(row[i+1]===number(s))gain+=row[i+2]
 }
 return has?gain:+(alignNumber(p)===number(s))
}
export function recordMove(lex:Lexicon,r:Sparse,m:Meaning,links:Binding[]){
 associate(lex,r,m,links,signal(m.a))
 const shape=alignNumber(m)
 if(shape)r.push(agreement,shape,1)
}
export function instruction(q:string,old:Focus):Meaning|undefined{
 let m=q.match(/^(?:when|if|whenever) (.+?)(?:, | then )(?:please |always |just |try to |you (?:should|can) )?(ask|say|respond|reply|tell|suggest|answer)(?: me| them| someone)?(?: with)?[ :,]+(.+)/i)
 const resp=q.match(/^(?:a (?:useful|better|good) (?:reply|answer|question|follow-up question|response|way (?:to say|of saying) (?:that|it)) (?:would be|is)|you (?:could|should) (?:say|ask)(?: me)?|next time (?:please )?(?:ask|say)|i would say|try (?:asking|saying))[,: ]+(.+)/i)
 if(!m&&resp&&old.previous)m=[q,old.asked?.startsWith("skill:")?old.asked.slice(6):old.previous,"reply",resp[1]] as RegExpMatchArray
 if(!m)return
 const a=m[1],raw=clean(m[3].replace(/["“”]/g,"").replace(/^'|'[.!]?$/g,"").replace(/\s+(before|instead of|rather than)\s+.*/i,""))
 if(!raw)return
 const target=/^ask/i.test(m[2])?raw
   .replace(/^(who|what|where|how|why|when|which) (?:I|we|they)'d (?:like|want|prefer) /i,"$1 would you like ")
   .replace(/^(what|where|how|why|when) (?:I'm|I am|they are|we're) /i,"$1 are you ")
   .replace(/^(how (?:much|many) [\w -]+?|what(?: [\w-]+)?|which(?: [\w-]+)?|where|why|when|how) (?:I|they|we) (have|get|spend|use|bring|plan|need|like|want|prefer|value|care|expect|live|enjoy|think)\b/i,"$1 do you $2")
   .replace(/^(whether|if) (?:I|they|we) /i,"do you ")
   .replace(/\b(do you (?:want|need|expect|prefer)) you to /i,"$1 me to ")
   .replace(/ or (?:if|whether) (?:they|I|we|you) (?:want|need) /i," or ")
   .replace(/^(what|which|where|when|how) (?:my|their|our) (.+?) (is|are|was|were)$/i,"$1 $3 your $2")
   .replace(/\b(my|their|our)\b/gi,"your"):raw
 const act=/^ask/i.test(m[2])||!target.includes("?")&&/^(how|why|who|where|what|when|which|do|did|does|are|can|could|would|is)\b/i.test(target)?"ask":"offer"
 const short=content(a).filter(w=>!["ask","respond","reply"].includes(w)).join(" ")
 if(!short)return
 const pattern=align(a.replace(/^I say /i,"").replace(/["“”]/g,""),target)
 return {kind:K.Practice,a:short,v:act,b:target,extra:pattern?.a,why:pattern?.b}
}
export function moves(lex:Lexicon,blocks:Sparse[],q:string,f:Focus,old:Focus,links:Binding[],weights:Record<string,number>){
 const plans:Plan[]=[],s=fold(q),v=signal(q)
 const add=(text:string,move:string,score:number,fact?:Meaning)=>plans.push({text,move,score,fact})
 const activate=activation(lex,q,links,v)
 const targets=links.filter(p=>p.kind===K.Practice)
 const taken=new Set<string>()
 if(!/^(when|whenever|if) /.test(s)&&!old.asked?.startsWith("skill:"))for(const p of targets){
   const k=p.extra?p.extra+" ∣ "+p.why:p.a
   if(taken.has(k)||supplied(q,p.b)||old.decision&&Object.keys(old.decision.evidence).length&&!/between|either/i.test(q))continue
   const variant=p.extra&&p.why?instantiate({...p,a:p.extra,b:p.why},q):undefined
   if(p.extra&&p.why&&!variant)continue
   // A role learned in one example need not name the same person in a
   // later episode. Free proper names need support from the current chat.
   if(weights.grounding&&!variant){
      const local=[q,...(old.experience?.past??[]).flatMap(e=>[e.user])].join(" ")
      const literal=[...p.b.matchAll(/(?:^|[^A-Za-z])([A-Z][a-z]{1,})\b/g)].filter(m=>m.index&&!/[.!?]\s*$/.test(p.b.slice(0,m.index!)))
      if(literal.some(m=>!/\b(?:I|Finch|English|Monday|Tuesday|Wednesday|Thursday|Friday|Saturday|Sunday)\b/.test(m[1])&&!local.split(/[^a-z'-]/i).includes(m[1])))continue
   }
   const score=variant?1.3:activate(blocks[p.index])
   if(score<weights.scope)continue
   taken.add(k)
   const target=(variant||p.b).replace(/^(?:what|which|why|how|where|who|when)\b/i,x=>cap(x))
      .replace(/\bi (like|want|need|prefer|care|enjoy|hope|think|value)\b/gi,"you $1")
      .replace(/\bmy\b/ig,"your").replace(/\bthey (like|want|need|prefer|care|enjoy|hope|think|value)\b/gi,"you $1")
   const want=variant&&target.match(/^where (?:is|are) (.+)$/i)
   const known=want&&links.find(t=>t.kind===K.Location&&key(t.a)===key(want[1]))
   if(known){
      add(cap(render(known)),"already known",weights.answer+weights.condition,known);continue
   }
   const grammar=variant?matchNumber(p,blocks[p.index],target)*weights.agreement:0
   add(target+(p.v==="ask"?"?":"."),"learned move",weights.expression+score*weights.coverage+grammar-.02*targets.indexOf(p),p)
 }
 if(v[3]&&/\b(?:i|we|me|my|i'm|i've|feel|feeling|feels|myself|really|so|it's|life)\b/.test(s)&&!/^what|^why|^who/.test(s)){
   const x=q.match(/\b(?:about|over|miss) (.+)/i)
   const a=/\b(?:miss|moved away|lonely|alone|far away)\b/i.test(s)
   add(a?"That sounds lonely. Would you like to talk about it, or think of a way to reach out?":"That sounds hard. What's been the most difficult part?","reflect",8.7)
   if(x&&a)add("What do you miss most about "+perspective(x[1])+"?","invite detail",9.2)
   if(/feel|tired|stress|nervous|anxious|upset|lonely/.test(s))f.theme="feeling"
 }
 if(/\b(writ(e|ing)|message|text|note|letter|email|reach out|say to)\b/.test(s)&&/\b(help|want|suggest|should|trying|need|please|draft|compose|what (?:could|can|do|should)|how (?:could|can|do|should)|(?:can|could|will|would) (?:you|we|i))\b/.test(s)&&!/\b(?:book|story|poem|code|list)\b/.test(s)){
    f.theme="message"
    add("What's the main thing you want them to know?","communicative intent",9)
    if(/miss|catch up|reconnect/.test(s+ " "+fold(old.previous??"")))add("How about “I've been thinking about you. I'd love to catch up. Are you free for a call this week?”","suggest wording",10)
 }
 if(old.theme==="message"&&/\b(warm|friendly|short|simple|sentimental|less|more|brief|casual)\b/.test(s))add("Maybe something simple like “Hey, I thought of you today. How have you been?”","revise",11)
 if(v[4]&&!v[3]&&/\b(excited|happy|glad|delighted|great news|proud)\b/.test(s))add("I'm glad to hear that. What are you most excited about?","celebrate",8.2)
 if(/\b(?:conversation|question)\b/.test(s)&&/^(?:ask|give) me/.test(s)){
   const a=old.claim
   if(a&&a.a==="you"&&a.b)add("What surprised you most about "+perspective(a.b)+"?","invite detail",7.3)
   add("What's something you've changed your mind about recently?","invite reflection",7)
 }
 if(/^(?:i'm|i am|call me) ([a-z]+)\b/i.test(q)&&/^(?:I'm|I am|call me) [A-Z][a-z]+$/.test(q)){
   const n=q.split(" ").pop()!;add("Hi, "+n+"! I'm Finch. How's it going?","meet",9)
 }
 if(/^(?:what (?:should|can|could|would) we (?:talk about|discuss)|can we (?:chat|talk)|what do you want to talk about|i'm bored)/.test(s)){
    const favorite=links.find(p=>p.kind===K.Preference&&p.a==="you")
    if(favorite)add("You once told me your favorite "+favorite.v+" was "+favorite.b+". What's the story behind that?","revisit a preference",10)
    add("What's something small that made your day better recently?","open conversation",9)
 }
 if(/^how (is it going|are things|have you been)|^what is up|^how (is|was) (it|your day)/.test(s))add("I'm doing well, thanks. What's been happening with you?","return greeting",7.2)
 if(/\b(are you my friend|friends with me)\b/.test(s))add("I can keep you company and remember things you tell me. I don't experience friendship the way a person does.","describe limits",12)
 if(/^(?:what|why) (?:do|would) you (?:think|enjoy|want|love|like|prefer|feel)\b/.test(s)){
    const item=q.match(/\b(?:of|about) (.+)$/i)?.[1]
    add(item?"I don't have my own tastes, but I'd like to hear what stands out to you about "+item+".":"I don't have personal preferences. What about you?","speaker roles",11)
 }
 if(/^(?:would you like|do you (enjoy|like|have a favorite|want|love)|what do you (enjoy|like))\b/.test(s))add("I don't have personal tastes. What draws you to "+(old.topic?article(old.topic):"it")+"?","preference",6.1)
 if(/\b(?:how (?:can|do|would) you (?:know|tell|decide|check)|how do you tell) (?:if|whether|what|when|that)\b/i.test(q)&&/\b(?:wrong|mistake|evidence|correct|trust|true|right|false|learned|sure)\b/i.test(q))add("I often take what you tell me at face value. You can ask me why I think something, then point out a premise I got wrong.","limits of evidence",21)
 if(/^(?:would you like to hear|can i tell|do you want to hear) (?:you )?(?:a |my |the )?(?:story|joke|something|idea|opinion)/i.test(q))add("Yes, go ahead. I'm listening.","invite story",15)
 if(/^(?:can i|how (?:do|can) i) (?:correct you|tell you .+wrong|fix .+mistake)/i.test(q))add("Yes. State the correction in a full sentence. Then ask me again to see if I understood.","reflect on errors",16)
 if(/^(?:how were you made|how (?:were you built|do you work|do you learn)|what are you made of)/.test(s))add("People designed my starting weights by hand. When you teach me, I change small groups of connections. I can still misunderstand the lesson.","model",10)
 if(/^(?:how big|how large) are you/.test(s))add("My starting weights take about 35 MB. The things you teach me use additional space.","model",9)
 return plans
}
