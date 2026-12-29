import type {Lexicon} from "./encode"
import {Trace,fold,tokens} from "./types"
import {Kind as K,Work,project,Sparse,hash,join,encode,readSpelling} from "./plastic"
import {Plan,cap} from "./realize"
import {clause,bare,root,third,named,content,dot} from "./syntax"
import {concept} from "./attentionRoles"
import {context,has,op,policy} from "./effect"

// Semantic paths use attention to fields of an event. The variables and
// their order are learned independently from intervening function words.
const start=0x72400000,symbol=start+128,field=start+256,condition=start+384
const tags=["story","playful","unusual","past","dilemma","feeling","advise","habit","friction","wish"]
const clauses=(x:string)=>x.split(/(?<=[?.!;])\s+|:\s+(?=[A-Z"“])|\s+[—–]\s+/).map(s=>s.trim().replace(/^["“]|[”"]$/g,""))
function event(input:string){
 const line=input.replace(/^(?:imagine |suppose |let's say |once |here's (?:an? |the )?[a-z]+[.,:] |yesterday |maybe |then |now )+/i,"")
 const m=clause(line,{})
 if(!m||!m.a||!m.b||![K.Action,K.Location,K.Property,K.Category].includes(m.kind)||m.a==="you"||!content(m.a).length||!content(m.b).length)return
 if(/^(?:i|you|he|she|we|it|they|there|this|that|here|let|what|how|why|where|when|who|try|yes|no|do|could|can|did|is|are|would|then)\b/i.test(m.a)||tokens(m.a).length>5)return
 const pieces=m.b.split(/\s+(?=(?:at|in|on|after|before|from|by|with|to|under|over|beside|near|for|because|until|inside|during) )/i)
 const b=pieces[0].replace(/^(?:to|for|at|from) /i,"")
 if(!content(b).length||tokens(b).length>5||/[.,:?!;]/.test(b)||/^(?:it|that|there|your|my|her|he|you|me|his|him|them|yourself)\b/i.test(b))return
 const fields=[m.a,b,m.kind===K.Action?m.v:"",pieces.slice(1).join(" ").replace(/^\w+ /,""),m.why??""]
 return {kind:m.kind,fields,source:hash(content(input).join(" "))}
}
function domain(lex:Lexicon,v:string){
 const c=concept(lex,tokens(v).at(-1)??"")
 return c?.pos===0&&c.domain!==undefined?([5,18].includes(c.domain)?1:2):0
}
const ref=(s:string)=>named(s)?s:"the "+bare(s)
const past=(v:string)=>({run:"ran",win:"won",take:"took",see:"saw",give:"gave",find:"found",sing:"sang",teach:"taught",buy:"bought",hold:"held",make:"made",bring:"brought",write:"wrote",catch:"caught",choose:"chose",eat:"ate",bring_back:"brought back",lead:"led",build:"built",leave:"left",read:"read",tell:"told",hide:"hid",ride:"rode",meet:"met",hear:"heard",keep:"kept",sell:"sold",draw:"drew",send:"sent"} as Record<string,string>)[v]??(/e$/.test(v)?v+"d":/[^aeiou]y$/.test(v)?v.slice(0,-1)+"ied":v+"ed")
const form=(s:string,i:number,mode:number)=>i===2?[s,third(s),past(s)][mode]:[s,bare(s),ref(s)][mode]
type Arc={field:number,mode:number,word:string}
function align(frame:NonNullable<ReturnType<typeof event>>,reply:string){
 const xs=tokens(reply),arcs:Arc[]=[]
 if(xs.length>45||xs.length<4)return
 for(let j=0;j<xs.length;){
    let width=0,best:Arc|undefined
    for(const [i,s] of frame.fields.entries())if(s){
       for(const mode of (i===2?[0,1,2]:named(s)?[0]:[2,0,1])){
          const slot=tokens(form(s,i,mode))
          if(slot.length>width&&slot.every((v,k)=>xs[j+k]&&fold(v)===fold(xs[j+k]))){
             width=slot.length;best={field:i,mode,word:""}
          }
       }
    }
    if(best){arcs.push(best);j+=width}
    else{arcs.push({field:-1,mode:0,word:xs[j]});j++}
 }
 const path=arcs.filter(a=>a.field!==-1).map(a=>a.field)
 if(!path.includes(0)||!path.includes(1)||path.length>6)return
 if(path.join(",")==="0,2,1"&&!reply.includes("?")&&!/\b(?:if|without|instead|perhaps|might|could|before|after|because)\b/i.test(reply))return
 const meaning=hash([frame.kind,...path].join("/"))
 return {arcs,meaning}
}
function read(lex:Lexicon,b:Sparse){
 const heads:Arc[]=[],classes=new Set<number>(),spelling=new Map<number,number>()
 let id=0,kind=0,source=0,actor=0,patient=0
 for(let j=3;j<b.length;j+=3)if(b[j]>=0x80000000&&b[j+2]>0)spelling.set(b[j],b[j+1])
 for(let j=3;j<b.length;j+=3){
    const [k,y,w]=[b[j],b[j+1],b[j+2]]
    if(w<=0)continue
    if(k===start)id=y
    if(k===start+1)kind=y
    if(k===start+2)source=y
    if(k===start+3)actor=y
    if(k===start+4)patient=y
    if(k===condition)classes.add(y)
    if(k>=field&&k<field+64)heads[k-field]={field:y,mode:w-1,word:""}
    if(k>=symbol&&k<symbol+64)heads[k-symbol]={field:-1,mode:0,word:lex.m.words[y]??readSpelling(y,k=>spelling.get(k),spelling.size)}
 }
 return {heads,classes,id,kind,source,actor,patient}
}
export function demonstrate(lex:Lexicon,state:Work,input:string,t:Trace){
 if(!lex.m.dialogue!.education)return
 const last=state.focus.experience?.past.at(-1)
 const segments=clauses(input),writes=t.updates??=[]
 const candidates=[...(last?clauses(last.user).slice(-2):[])]
 for(const s of segments){
    if((!last||dot(s,last.reply)<.76)&&(/\?/.test(s)||/\b(?:suppose|imagine|perhaps|instead|what if|might|could|would|wonder)\b/i.test(s))){
       for(const c of candidates.slice(-3).reverse()){
          const f=event(c)
          if(!f||s===c)continue
          const pattern=align(f,s)
          if(!pattern)continue
          const b=project(lex,{kind:K.Path,a:"partner",v:"linked",b:pattern.arcs.filter(a=>a.field!==-1).map(a=>["subject","object","action","setting","reason"][a.field]).join(" ")})
          b.push(start,pattern.meaning,1,start+1,f.kind,1,start+2,f.source,1,start+3,domain(lex,f.fields[0]),1,start+4,domain(lex,f.fields[1]),1)
          for(const [j,a] of pattern.arcs.entries()){
             if(a.field<0)b.push(symbol+j,encode(lex,a.word,b),1)
             else b.push(field+j,a.field,a.mode+1)
          }
          const x=context(lex,c)
          for(const k of tags)if(has(x,k))b.push(condition,hash(k),1)
          writes.push(b)
          break
       }
    }
    candidates.push(s)
 }
}
export function transpose(lex:Lexicon,state:Work,text:string,plans:Plan[],cues:[string,number][]){
 const w=lex.m.dialogue!
 if(!w.education||!w.generate||!w.induce||!w.mapping)return
 if(/\b(?:mean|remember|how many|who is|please|my name|i meant|i feel|i'm sorry|who did|why did|how did)\b/i.test(text))return
 const utterances=clauses(text)
 if(utterances.length>1&&!/^(?:what (?:do you think|if|else)|your turn|any ideas|and then|imagine)/i.test(utterances.at(-1)!))return
 const frame=event(utterances[0])
 if(!frame||utterances[0].includes("?"))return
 const x=context(lex,text)
 if(/^(?:need|require|hurt|suffer|fear|miss|mourn|lose|die)$/.test(frame.fields[2])&&!has(x,"playful")&&!has(x,"story"))return
 if(has(x,"feeling")||has(x,"advise")||has(x,"negative"))return
 const examples=state.blocks.filter(b=>b[1]===K.Path).map(b=>read(lex,b)).filter(p=>p.kind===frame.kind&&p.id&&p.source!==frame.source&&Array.from(p.heads).every(Boolean))
 const {score,credit}=policy(lex,state,text)
 const groups=new Set<number>()
 for(const p of examples.slice().reverse()){
    if(groups.has(p.id))continue
    const related=examples.filter(t=>t.id===p.id)
    if(new Set(related.map(t=>t.source)).size<2)continue
    if(related.every(t=>t.actor===1)&&domain(lex,frame.fields[0])===2)continue
    if(related.every(t=>t.patient===1)&&domain(lex,frame.fields[1])===2)continue
    const shared=tags.filter(k=>related.every(t=>t.classes.has(hash(k))))
    if(shared.length&&!shared.some(k=>has(x,k)))continue
    // A token with no input role needs confirmation from a different
    // example. Preserve grammatical material on alternate phrasings.
    const words=p.heads.filter(t=>t.field<0).map(t=>fold(t.word))
    const specific=words.filter(v=>/^[a-z]/.test(v)&&!/^(?:i|wonder|what|if|the|were|a|an|might|could|would|perhaps|can|be|then|do|just|for|that|instead|imagine|suppose|question|when|where|which|to|really|wouldn't|how|about|and|was|it|maybe|try|why|you|did|does|will|let's|us|so|have|is|didn't|would|now|this|at|or|from|think|as|rather|of|had|your|also|other|let|on|we|not|with|than|by|even|again|before|after|should|too|ever|under|there)$/.test(v))
    if(specific.some(v=>!related.some(r=>r.source!==p.source&&r.heads.some(n=>fold(n.word)===v))))continue
    if(!p.heads.some(t=>t.field===2)&&specific.length>0)continue
    if(p.heads.some(t=>t.field>=0&&!frame.fields[t.field]))continue
    const surface=p.heads.map(t=>t.field<0?t.word:form(frame.fields[t.field],t.field,t.mode))
    const sentence=cap(join(surface))
    if(!sentence||fold(text).includes(fold(sentence))||state.focus.experience?.past.slice(-3).some(e=>dot(e.reply,sentence)>.53||e.move==="mapped response"))continue
    const family="mapping "+p.id
    if(credit(family)<-.65)continue
    groups.add(p.id)
    plans.push({move:"mapped response",text:sentence,score:(13.4+Math.min(2,related.length*.35)+score(family))*w.mapping,
       topicPath:{operation:family,topic:frame.fields[0],detail:frame.fields[1],step:0,
        next:"I'd watch "+ref(frame.fields[0])+" first. Would they welcome the change, or would they try to get things back to normal?"},
       basis:"I followed the pattern of roles in two or more examples you gave me.",behavior:{family,key:op(family),context:[...x]}})
    cues.push(["aligned role paths",related.length])
 }
}
