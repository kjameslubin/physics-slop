import {supplied} from "./deliberation"
import {Binding,Focus,Kind as K,Meaning} from "./plastic"
import {fold} from "./types"
import {content,dot,perspective,article} from "./syntax"
import {Plan,cap,clean} from "./realize"

// Reusable features of a discussion. Scores project *goals*, candidate
// attributes and demonstrated conversational moves onto a common space.
const dims=[
 "choose between option decide undecided decision compare recommend advice which pick torn rather either alternative",
 "idea plan schedule hope travel want trying next tomorrow weekend tomorrow going project trip",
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
function cosine(a:number[],b:number[]){
 const norm=(x:number[])=>Math.sqrt(x.reduce((s,v)=>s+v*v,0))
 return a.reduce((s,v,i)=>s+v*b[i],0)/(norm(a)*norm(b)||1)
}
export function instruction(q:string,old:Focus):Meaning|undefined{
 let m=q.match(/^(?:when|if|whenever) (.+?)(?:, | then )(?:please |always |try to |you (?:should|can) )?(ask|say|respond|reply|tell|suggest|answer)(?: me| them| someone)?(?: with)?[ :,]+(.+)/i)
 const resp=q.match(/^(?:a (?:useful|better|good) (?:reply|answer|question|follow-up question|response) (?:would be|is)|you (?:could|should) (?:say|ask)(?: me)?|next time (?:please )?(?:ask|say)|i would say|try (?:asking|saying))[,: ]+(.+)/i)
 if(!m&&resp&&old.previous)m=[q,old.previous,"reply",resp[1]] as RegExpMatchArray
 if(!m)return
 const a=m[1],raw=clean(m[3].replace(/["“”]/g,"").replace(/^'|'[.!]?$/g,"").replace(/\s+(before|instead of|rather than)\s+.*/i,""))
 if(!raw)return
 const target=/^ask/i.test(m[2])?raw
   .replace(/^(what|where|how|why|when) (?:I'm|I am|they are|we're) /i,"$1 are you ")
   .replace(/^(how (?:much|many) [\w -]+?|what(?: [\w-]+)?|which(?: [\w-]+)?|where|why|when|how) (?:I|they|we) (have|need|like|want|prefer|value|care|expect|live|enjoy|think)\b/i,"$1 do you $2")
   .replace(/^(whether|if) (?:I|they|we) /i,"do you ")
   .replace(/^(what|which|where|when|how) (?:my|their|our) (.+?) (is|are|was|were)$/i,"$1 $3 your $2")
   .replace(/\b(my|their|our)\b/gi,"your"):raw
 const act=/^ask/i.test(m[2])||!target.includes("?")&&/^(how|why|who|where|what|when|which|do|are|can|would|is)\b/i.test(target)?"ask":"offer"
 const short=content(a).filter(w=>!["ask","respond","reply"].includes(w)).join(" ")
 if(!short)return
 return {kind:K.Practice,a:short,v:act,b:target}
}
export function moves(q:string,f:Focus,old:Focus,links:Binding[],weights:Record<string,number>){
 const plans:Plan[]=[],s=fold(q),v=signal(q)
 const add=(text:string,move:string,score:number,fact?:Meaning)=>plans.push({text,move,score,fact})
 const targets=links.filter(p=>p.kind===K.Practice)
 const taken=new Set<string>()
 if(!/^(when|whenever|if) /.test(s)&&!old.asked?.startsWith("skill:"))for(const p of targets){
   const k=signal(p.a).map(x=>Number(x>0)).join("")
   if(taken.has(k)||supplied(q,p.b)||old.decision&&Object.keys(old.decision.evidence).length&&!/between|either/i.test(q))continue
   const score=Math.min(1.2,cosine(v,signal(p.a))+1.1*dot(q,p.a))
   if(score<.63)continue
   taken.add(k)
   const target=p.b.replace(/^(?:what|which|why|how|where|who|when)\b/i,x=>cap(x))
      .replace(/\bi (like|want|need|prefer|care|enjoy|hope|think|value)\b/gi,"you $1")
      .replace(/\bmy\b/ig,"your").replace(/\bthey (like|want|need|prefer|care|enjoy|hope|think|value)\b/gi,"you $1")
   add(target+(p.v==="ask"?"?":"."),"learned move",weights.expression+score*6,p)
 }
 if(v[3]&&!/^what|^why|^who/.test(s)){
   const x=q.match(/\b(?:about|over|miss) (.+)/i)
   const a=/\b(?:miss|moved away|lonely|alone|far away)\b/i.test(s)
   add(a?"That sounds lonely. Would you like to talk about it, or think of a way to reach out?":"That sounds hard. What's been the most difficult part?","reflect",8.7)
   if(x&&a)add("What do you miss most about "+perspective(x[1])+"?","invite detail",9.2)
   if(/feel|tired|stress|nervous|anxious|upset|lonely/.test(s))f.theme="feeling"
 }
 if(/\b(writ(e|ing)|message|text|note|letter|email|reach out|say to)\b/.test(s)&&/\b(help|want|suggest|could|can|how|should|trying|need|please|write|what)\b/.test(s)&&!/\b(?:book|story|poem|code|list)\b/.test(s)){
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
 if(/^how (is it going|are things|have you been)|^what is up|^how (is|was) (it|your day)/.test(s))add("I'm doing well, thanks. What's been happening with you?","return greeting",7.2)
 if(/\b(are you my friend|friends with me)\b/.test(s))add("I can keep you company and remember things you tell me. I don't experience friendship the way a person does.","describe limits",12)
 if(/^(?:would you like|do you (enjoy|like|have a favorite|want|love)|what do you (enjoy|like))\b/.test(s))add("I don't have personal tastes. What draws you to "+(old.topic?article(old.topic):"it")+"?","preference",6.1)
 if(/^(?:how were you made|how (?:were you built|do you work|do you learn)|what are you made of)/.test(s))add("People designed my starting weights by hand. When you teach me, I change small groups of connections. I can still misunderstand the lesson.","model",10)
 if(/^(?:how big|how large) are you/.test(s))add("My starting weights take about 35 MB. The things you teach me use additional space.","model",9)
 return plans
}
