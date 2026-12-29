import type {Lexicon} from "./encode"
import {Trace,tokens,fold} from "./types"
import {join,Meaning,Kind as K,encode,readSpelling,Work,Sparse,project,hash} from "./plastic"
import {content,dot,root,third} from "./syntax"
import {clauses,ref,frame,details,related} from "./frame"
import {ability} from "./powers"
import {cap,Plan} from "./realize"
import {has,context,op,sense,policy,channels,valence} from "./effect"

// Project each partner utterance twice. One address describes what it
// selects from the situation. Other addresses describe how it says it.
// Utterance and context are never retrieved by a transcript index.
const plane=0x72500000,word=plane+128,point=plane+256,feature=plane+512
const coords=["subject","object","relation","setting","motive","earlier","later","qualifier","other qualifier","kind","request","source detail","partner detail","first action","second action"]
type Field={id:number,s:string,form:number}
type Node={slot:number,mode:number,s:string}
type Pattern={steps:Node[],id:number,source:number,question:boolean,act:Set<number>,cues:Set<number>,words:string[],origin:number}
const signals="wish feeling friction dilemma playful past advise story invite describe habit uncertain unusual".split(" ")
const unroll=(lex:Lexicon,state:Work,s:string,earlier="")=>{
 const f=frame(lex,s),d=f.things.filter(t=>t.surface.length>2)
 const distinct=d.length>=2
 const prior=earlier?details(lex,earlier).filter(t=>!d.some(k=>k.head===t.head)).at(-1):undefined
 const fields=[f.agent,f.patient,f.verb,f.where,f.why,distinct?d[0].surface:"",distinct?d.at(-1)!.surface:"",d[0]?.modifier,d[1]?.modifier,
   d.length===1?[...related(lex,d[0].head)].find(([k,g])=>g<.99&&g>.5&&k.split(" ").length<3)?.[0]:"",f.goal,prior?.surface,d.length===1?d[0].surface:"",
   distinct?ability(lex,state,d[0].head):"",distinct?ability(lex,state,d.at(-1)!.head):""]
 const result:Field[]=[]
 // A noun phrase can be selected as a whole or via its head. Use the
 // same transformation in a new situation, even if it has more words.
 for(const i of [7,8,5,6,12,11,13,14,2,9,0,1,3,4,10]){
   const v=fields[i]
   if(!v||!content(v).length||tokens(v).length>6||/[,.!?;]/.test(v)||/^(?:that|you|they|this|if|because|i|we|what|who|how|why)\b/i.test(v))continue
   const bare=v.replace(/^(?:a|an|the|my|our|your|his|her) /i,"")
   const forms=i>=13?[v,v.split(" ")[0],third(v.split(" ")[0])]:i===2?[v,third(v)]:[3,4,7,8,10].includes(i)?[v]:[ref(v),bare,bare.split(" ").at(-1)!]
   for(const [form,s] of forms.entries())result.push({id:i,s,form})
   // Additional senses can explain a demonstration. They vote for the
   // same role, but the present input selects its own preferred sense.
   if(i>=13&&distinct){
      const noun=i===13?d[0].head:d.at(-1)!.head
      for(const words of lex.m.powers?.[hash(noun)]??[]){
         const action=join(words.map(k=>lex.m.words[k]))
         if(action===v)continue
         result.push({id:i,s:action,form:0},{id:i,s:third(action.split(" ")[0]),form:2})
      }
   }
 }
 return result
}
const hints=(s:string)=>/^((?:hey|yes|okay|right|exactly|no|so|now|well|hmm)[,! ]+)+/i.test(s)?s.replace(/^((?:hey|yes|okay|right|exactly|no|so|now|well|hmm)[,! ]+)+/i,""):s
function mapFields(fields:Field[],reply:string){
 const a=tokens(reply),steps:Node[]=[]
 for(let j=0;j<a.length;){
   let best:Field|undefined,width=0
   for(const f of fields){
     const w=tokens(f.s)
     if(w.length>width&&w.every((s,i)=>a[j+i]&&fold(a[j+i])===fold(s))){best=f;width=w.length}
   }
   if(best){steps.push({slot:best.id,mode:best.form,s:""});j+=width}
   else steps.push({slot:-1,mode:0,s:a[j++]})
 }
 return steps
}
const axes=(s:Node[])=>s.filter(w=>w.slot>=0).map(w=>w.slot)
const memo=new WeakMap<Sparse,Pattern>()
function read(lex:Lexicon,r:Sparse){
 const found=memo.get(r);if(found)return found
 const spells=new Map<number,number>(),steps:Node[]=[],act=new Set<number>(),cues=new Set<number>()
 let source=0,id=0,question=false,origin=0
 for(let j=3;j<r.length;j+=3)if(r[j]>=0x80000000&&r[j+2]>0)spells.set(r[j],r[j+1])
 for(let j=3;j<r.length;j+=3){
   const x=r[j],y=r[j+1],w=r[j+2];if(w<=0)continue
   if(x===plane)id=y
   if(x===plane+1)source=y
   if(x===plane+2)origin=y
   if(x===plane+3)question=true
   if(x===feature)act.add(y)
   if(x===feature+1)cues.add(y)
   if(x>=word&&x<word+72)steps[x-word]={slot:-1,mode:0,s:lex.m.words[y]??readSpelling(y,i=>spells.get(i),spells.size)}
   if(x>=point&&x<point+72)steps[x-point]={slot:y,mode:w-1,s:""}
 }
 const words=steps.filter(x=>x&&x.slot<0&&/^[a-z]/i.test(x.s)).map(t=>root(fold(t.s)))
 const model={id,origin,source,steps,act,cues,question,words}
 memo.set(r,model)
 return model
}
const instruction=/^(?:repeat|can you|please|try to|ask me|learn|tell me|do you know|answer|what did|never|remember|you said|your (?:answer|response)|instead of|wrong|why did you|no[, ]|the answer is|i (?:mean|said|asked)|can we|how do you know|are you|that's|let's try)\b/i
export function see(lex:Lexicon,state:Work,input:string,t:Trace){
 const w=lex.m.dialogue!
 if(!w.bridge||!w.education||!w.imitate||input.length>1800||/^(?:how do you know|where did you learn|what do you mean)/i.test(input))return
 if(t.updates?.some(r=>[K.Implication,K.Expression,K.Practice,K.Condition].includes(r[1])))return
 const last=state.focus.experience?.past.at(-1)
 const parts=clauses(input),rows=t.updates??=[]
 const store=(s:string,target:string,prior:string,origin:number)=>{
   if(!s||!target||target.length>245||target.length<10||s.length<8||!content(s).length||s===target)return
   let reply=hints(target).replace(/^(?:you (?:could|can|might|should)|i (?:could|might|would)|try to) (?:say|ask)[,: ]+[“"']?/i,"").replace(/^["'“]|["'”]$/g,"")
   if(!reply||instruction.test(reply)||last&&dot(reply,last.reply)>.72||/\b(?:Finch|example|answer|response|learn|teaching)\b/i.test(reply))return
   const y=sense(lex,reply),question=reply.includes("?")
   const act=channels.filter(k=>has(y,k)&&k!=="question").map(op)
   if(!act.length&&!question&&!/^(?:i wonder|suppose|consider|let's|try|could|what|how|if|it seems|there|look|think|notice)/i.test(reply))return
   const nodes=mapFields(unroll(lex,state,s,prior),reply)
   const ids=axes(nodes)
   // Pure two-argument sequences have their own induction channel.
   if(ids.length===2&&ids.every(i=>[0,1,5,6].includes(i)))return
   if(!ids.length||ids.length>6||nodes.length<4||nodes.length>58||ids.every(n=>n===2||n===3||n>=13))return
   if(ids.length===1&&nodes.length>29||nodes.length<=ids.length+1)return
   const src=hash(content(s+" "+(ids.includes(11)?prior:"")).join(" "))
   const id=hash(ids.join(" ")+"/"+Number(question&&!ids.some(i=>i>=13)))
   if(rows.some(r=>r[1]===K.Schema&&read(lex,r).source===src&&read(lex,r).id===id))return
   const r=project(lex,{kind:K.Schema,a:"partner",v:question?"asks about":"relates",b:ids.map(i=>coords[i]).join(" ")})
   r.push(plane,id,1,plane+1,src,1,plane+2,origin,1)
   if(question)r.push(plane+3,1,1)
   for(const [j,n] of nodes.entries()){
      if(n.slot>=0)r.push(point+j,n.slot,n.mode+1)
      else r.push(word+j,encode(lex,n.s,r),1)
   }
   const x=context(lex,s)
   for(const k of signals)if(has(x,k))r.push(feature+1,hash(k),1)
   for(const k of act)r.push(feature,k,1)
   rows.push(r)
 }
 for(const [i,part] of parts.entries()){
    if(i)store(parts[i-1],part,parts[i-2]??last?.user??"",1)
    else if(last){
      const correction=/\b(?:could|might|should|instead|better|try)\b/i.test(part)
      if(correction||valence(lex,state,input)>=0)store(last.user,part,"",2)
      if(!correction&&dot(part,last.reply)>0)store(last.reply,part,last.user,3)
    }
 }
}
const closed=new Set("the they that my what where why when how who have here should would might instead with without like were done more first last whether could think this there does would make seem guess want only let's look than which really both wonder still also don't about notice before after next then from same between other under call name feel imagine find some them your just another start different into maybe work happen thing rather suppose using change mean even feels sure prefer wish give going someone someone else come every again learn learn sort more much part point never know always case".split(" ").map(root))
function matches(x:Pattern,y:Pattern){
 if(x.source===y.source||x.id!==y.id)return false
 const common=x.words.filter(k=>y.words.includes(k))
 if(axes(x.steps).filter(i=>i>=13).length>=2)return true
 if([...x.act].some(k=>y.act.has(k)))return true
 return common.length>=Math.max(2,.34*Math.min(x.words.length,y.words.length))||new Set(axes(x.steps)).size>=2&&x.question
}
const bounded=(s:string)=>!/\b(?:my|our|we've|i've|yesterday|tomorrow|he|she|they|her|him|said)\b/i.test(s)
export function weave(lex:Lexicon,state:Work,text:string,plans:Plan[],cues:[string,number][]){
 const w=lex.m.dialogue!
 if(!w.bridge||!w.education||!w.generate||!w.induce||!w.mapping)return // role weights
 if(instruction.test(text)||/\b(?:your name|my name|what (?:is|does|was)|tell me|i'm sorry|which of|how do i|i feel|thanks|please|need to|don't want)\b/i.test(text))return
 if(plans.some(p=>p.score>=12&&/^(?:mapped|learn|answer|name|rule|apply|feedback|recall|revision|correction|bound|decision|resolve|instruction|rehearse|story beat)/.test(p.move)))return
 const sentences=clauses(text),q=sentences.at(-1)!
 if(q.includes("?")&&!/\b(?:what (?:if|would|could|do you think|else)|your turn|any ideas|what about|how about|can you imagine)\b/i.test(q))return
 const before=state.focus.experience?.past??[],prev=before.at(-1)
 const s=sentences.filter(t=>!t.includes("?")).at(-1)??prev?.user
 if(!s||instruction.test(s)||s.length>225)return
 const bank=state.blocks.filter(r=>r[1]===K.Schema).map(r=>read(lex,r)).filter(m=>m.source&&m.id&&m.steps.length&&Array.from(m.steps).every(Boolean))
 if(bank.length<2)return
 const {x,credit}=policy(lex,state,text)
 if(has(x,"feeling")||has(x,"negative")||has(x,"advise"))return
 const extended=sentences.filter(k=>!k.includes("?")).length>1
 if(extended&&!has(x,"playful")&&!has(x,"story")&&!has(x,"invite"))return
 const fields=unroll(lex,state,s,s===prev?.user?before.at(-2)?.user??"":prev?.user??"")
 const offered=new Set<number>()
 for(const m of bank.slice(-190).reverse()){
    if(offered.has(m.id))continue
    const ids=axes(m.steps),others=bank.filter(n=>matches(m,n))
    if(!others.length||!ids.length||ids.some(i=>!fields.find(f=>f.id===i)))continue
    const common=signals.filter(k=>m.cues.has(hash(k))&&others.every(n=>n.cues.has(hash(k))))
    const agreement=common.filter(k=>has(x,k)).length
    if(common.length&&!agreement)continue
    const independent=new Set(others.map(n=>n.source)).size
    const anchors=new Set(ids)
    if(anchors.size===1&&!agreement&&independent<2)continue
    if(!m.words.every(k=>k.length<=3||closed.has(k)||others.some(t=>t.words.includes(k))))continue
    const fn="assembly "+m.id
    if(credit(fn)<-.5)continue
    const words=m.steps.map(n=>n.slot<0?n.s:fields.find(f=>f.id===n.slot&&f.form===n.mode)?.s)
    if(!words.every(Boolean))continue
    const message=cap(join(words as string[]))
    if(!bounded(message)||before.slice(-4).some(h=>dot(h.reply,message)>.45||h.move==="discovered assembly"))continue
    if(dot(text,message)>.79||/(\bthe|\ba|\ban) (the|a|an|your) /i.test(message))continue
    const activated=ids.filter(i=>i>=13)
    if(activated.length&&!/\b(?:and|or|with|meets?|beside|next to|together|imagine|suppose|picture|pair|between|versus)\b/i.test(s))continue
    const points=10.2+Number(ids.some(n=>n>=13))*3+Math.min(2,independent*.8)+Math.min(2,anchors.size*.78)+agreement*1.4+Math.max(-3,Math.min(2,credit(fn)))-Number(m.origin===3)*.8
    const changes=ids.flatMap((id,j)=>{
       if(id<13||!j||![5,6].includes(ids[j-1]))return []
       const actor=fields.find(v=>v.id===ids[j-1]&&v.form===0)?.s
       const literal=fields.find(v=>v.id===(ids[j-1]===5?13:14)&&v.form===0)?.s
       const verb=fields.find(v=>v.id===id&&v.form===0)?.s
       return actor&&literal&&verb?[{actor,literal,verb}]:[]
    })
    plans.push({changes,move:"discovered assembly",score:points*w.bridge,behavior:{family:fn,key:op(fn),context:[...x]},
       basis:"I noticed the same arrangement of details in different examples and tried to use it here.",text:message})
    offered.add(m.id)
    cues.push(["supporting examples",independent+1],["shared roles",anchors.size])
 }
}
