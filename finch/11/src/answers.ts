import type {Lexicon} from "./encode"
import {Kind as K,Binding,Focus,Meaning} from "./plastic"
import {Plan,cap,clean} from "./realize"
import {article,bare,content,key,render,root,perspective,resolve,namedSubject,explain} from "./syntax"
import {participants} from "./relations"
import {relationOf} from "./space"
import {fold} from "./types"

const isType=(p:Meaning)=>p.kind===K.Category
const target=(s:string)=>key(s.replace(/^(?:an? |the )?(?:(?:kind|type|sort|example) of )?/i,""))
function trail(data:Binding[],start:string,wanted:string){
 const path=new Map<string,Binding[]>([[key(start),[]]])
 const queue=[key(start)]
 for(const from of queue){
    for(const p of data){
      if(p.scope==="inferred"||!isType(p)||key(p.a)!==from)continue
      const to=target(p.b)
      if(path.has(to)||data.some(x=>x.kind===K.Exclusion&&key(x.a)===key(start)&&target(x.b)===to))continue
      const proof=path.get(from)!.concat(p)
      if(to===target(wanted))return proof
      path.set(to,proof);queue.push(to)
    }
 }
 return undefined
}
function baseName(data:Binding[],q:string,f:Focus){
 const value=resolve(q,f)
 if(/^(?:i|we|me)$/i.test(value))return "you"
 const p=data.find(b=>b.kind===K.Name&&b.a!=="you"&&key(b.a)===key(value))
 return p?.b||value
}
function classQuestion(q:string){
 if(/\b(?:whether|if)\b/i.test(q))return
 if(/\b(?:true|real|right|wrong|correct|false)\b/i.test(q))return
 return q.match(/^(?:why|how come|how (?:do|can|did) (?:you|we) (?:know|tell|decide) (?:that )?)\s*(?:is|are|was|were) (.+?) ((?:an?|the) .+)$/i)
   ??q.match(/^(?:how (?:do|can|did) (?:you|we) (?:know|tell|decide)|why (?:do|would) you (?:think|say)) (?:that )?(.+?) (?:is|are|was|were) (.+)$/i)
   ??q.match(/^what makes (.+?) ((?:an?|the) .+)$/i)
}
function agrees(lex:Lexicon,p:Binding,s:string){
 if(isType(p))return target(p.b)===target(s)
 if(p.kind===K.Property)return key(p.b)===key(s)
 if(p.kind!==K.Location)return false
 for(let i=1;i<=3;i++){
    const v=s.split(" ").slice(0,i).join(" ")
    const obj=s.split(" ").slice(i).join(" ")
    if(relationOf(lex,fold(v))===relationOf(lex,p.v)&&key(obj)===key(p.b))return true
 }
 return false
}
const positive=(p:Binding)=>p.kind!==K.Exclusion&&!/never|n't|\bnot\b/.test(p.extra??"")
function proofText(seq:Binding[]){
 return seq.map((p,i)=>i&&isType(p)?"every "+root(bare(p.a))+" is "+article(/s$/.test(p.b)?root(bare(p.b)):bare(p.b)):render(p)).join(" and ")
}
export function supported(lex:Lexicon,q:string,f:Focus,old:Focus,data:Binding[]){
 const out:Plan[]=[],w=lex.m.dialogue!
 const add=(text:string,move:string,score:number,fact?:Meaning)=>out.push({text,move,score,fact})
 const why=classQuestion(q)
 if(why){
   const a=baseName(data,why[1],f),b=target(why[2])
   const type=data.find(p=>key(p.a)===key(a)&&target(p.b)===b&&(isType(p)||p.kind===K.Exclusion))
   const path=trail(data,a,b)
   if(type?.kind===K.Exclusion)add("I have the opposite information. "+explain(type),"disputed premise",w.reason+2,type)
   else if(type?.why)add(explain(type),"stored explanation",w.reason+1,type)
   else if(path&&path.length>1){
      const proof=proofText(path),claim={kind:K.Category,a,v:"is",b:article(b),why:proof}
      add("Because "+proof,"membership path",w.reason,claim)
   }else if(type)add("You told me that "+render(type)+". What makes it so?","attribution",w.reason,type)
   else add("I don't know that "+render({kind:K.Category,a,v:"is",b:article(b)})+". What connects the two?","unsupported premise",w.reason-1)
   return out
 }
 const polar=q.match(/^(?:is|are) (.+?) ((?:a|an|the) .+)$/i)
 if(polar){
   const a=baseName(data,polar[1],f),b=target(polar[2])
   const neg=data.find(p=>p.kind===K.Exclusion&&key(p.a)===key(a)&&target(p.b)===b)
   const path=trail(data,a,b)
   if(neg)add("No. "+explain(neg),"negative premise",w.reason+2,neg)
   else if(path?.length){
      const claim:Meaning={a,kind:K.Category,v:"is",b:article(b),why:path.length>1?proofText(path):path[0].why}
      add("Yes. "+cap(render(claim)),"member",w.answer+2,claim)
   }
 }
 const nearest=q.match(/^(?:give (?:me )?|name |show me |what (?:is|would be) |can you give me )?(?:an? |another |one )?(?:more )?(?:example|instance) of (.+)$/i)
 if(nearest){
    const cls=target(nearest[1]),example=data.find(p=>isType(p)&&target(p.b)===cls&&(!/another/.test(q)||old.claim?.a!==p.a))
    if(example)add(explain(example),"example",w.answer,example)
 }
 const seek=q.match(/^(?:which|what) (?:of (?:these|the) )?([a-z][a-z'-]*) (?:is|are|was|were) (?:still |now |currently )?(.+)$/i)
 const verb=q.match(/^which ([\w'-]+) (?:will |can |could )?([a-z'-]+) (.+)$/i)
 const test=seek??verb
 if(test&&!/^(?:one|person|thing|way|color|colour|shape|age|price|size|kind|name|time|date|day|year|place|number|flavor|height|weight|material|texture|sort|type|else|option|many|much|do|will|should|does|can|would|could|did|object|item|happened)$/i.test(test[1])){
    const limit=key(test[1]),loc=seek?.[2].replace(/ (?:now|currently|still)$/i,""),predicate=verb&&root(verb[2])
    const matches=data.filter(p=>positive(p)&&(loc?agrees(lex,p,loc):p.kind===K.Action&&p.v===predicate&&key(p.b)===key(verb![3])))
    const choices=matches.map(p=>({p,path:trail(data,p.a,limit)}))
    const hits=choices.filter(({p,path})=>!!path?.length||key(p.a)===limit)
    if(hits.length){
       const {p,path}=hits[0],proof=path?.length?proofText(path):undefined
       const answer=hits.length===1?cap(render(p)):hits.slice(0,3).map(({p})=>cap(render(p))).join(". ")
       const item={...p,why:proof}
       add(answer,"joined constraints",w.answer+w.condition+1,item)
    }else if(choices.length||data.some(t=>isType(t)&&target(t.b)===limit)){
       add("I don't know which "+limit+" fits both clues.","incomplete constraint",w.answer+w.condition)
    }
 }
 const where=q.match(/^where (?:is|are|was|were|do|does|did) (.+?)(?: (?:live|stay|before|earlier|now|currently|previously))?$/i)
 if(where){
    const a=baseName(data,where[1].replace(/ (?:just )?before .+$/i,""),f)
    const m=data.find(p=>p.kind===K.Location&&key(p.a)===key(a))
    if(m)add(cap(render(m)),"known place",w.answer,m)
    else if(!data.some(p=>p.kind===K.Action&&key(p.a)===key(a)&&content(q).includes(p.v))&&!/^(?:it|that|there|this|he|she|they)$/i.test(a)&&!/\b(?:put|take|bring|leave|send|move|give|find|go|carry|kept|get|hide|meet|work|play|sit|buy)\b/i.test(q)){
       const who=/^(?:i|we)$/i.test(where[1])?"you":perspective(where[1])
       add("I don't know where "+who+(/^(?:i|we|you)$|[^s]s$/i.test(who)?" are":" is")+" yet.","unresolved location",w.answer)
    }
 }
 const complement=q.match(/^(who|what|whom|which \w+) (?:did|do|does|will|can) (.+?) ([\w'-]+) (.+?)(?: to| for)?$/i)
 if(complement){
    const [,what,a,verb,noun]=complement
    const subject=baseName(data,a,f),person=/^who/i.test(what)
    for(const p of data){
       const args=participants(p)
       if(!args||key(p.a)!==key(subject)||p.v!==root(verb)||!positive(p))continue
       if(key(person?args.item:args.person)===key(noun)){
          add(explain(p),"recipient and item",w.answer+w.condition,p)
          break
       }
    }
 }
 const who=q.match(/^who (?:can |will |could )?([a-z'-]+) (.+)$/i)
 if(who&&!/^(?:does|did|do|was|is|were|are|has|have|should|would|wouldn't|might|must|could|can|will)$/i.test(who[1])){
   const v=root(who[1]),o=key(who[2])
   const matches=data.filter(p=>p.v===v&&p.kind===K.Action&&positive(p)&&o&&(key(p.b)===o||key(p.b).startsWith(o+" ")))
   const p=matches.find(t=>key(t.b)===o)??matches[0]
   if(p)add(explain(p),"actor with matching patient",w.answer+4,p)
   else if(o&&!/\b(?:it|he|she|they|them|him|her|us|me|one|who)\b/.test(fold(who[2])))add("I\x27m not sure "+perspective(q.replace(/^who /i,"who "))+".","unknown actor",w.answer-2)
 }
 return out
}
