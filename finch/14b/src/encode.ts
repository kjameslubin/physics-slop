import {completion} from "./frame"
import {project} from "./attention"
import {Frame,Speech,Kind,Target,Path,Head as H,Input as X,Model,Memory,FactText,MAX,Noun,tokens,fold,Trace,Step,Fact,Candidate} from "./types"
import {Recurrent,Choice} from "./model"
import {bind,Stream,masked,ordering} from "./stream"
type Link={s:number,r:number,o:number,w:number,source:string,frame?:Frame}
const get=(t:Record<string,number>,s:string)=>Object.hasOwn(t,s)?t[s]:0
export class Lexicon {
 readonly ids=new Map<string,number>()
 readonly facts=new Map<number,Fact[]>()
 readonly inverse=new Map<number,Fact[]>()
 constructor(readonly m:Model){
   m.words.forEach((v,i)=>this.ids.set(fold(v),i))
   for(const f of m.rows){
     if(!this.facts.has(f[0]))this.facts.set(f[0],[])
     if(!this.inverse.has(f[2]))this.inverse.set(f[2],[])
     this.facts.get(f[0])!.push(f);this.inverse.get(f[2])!.push(f)
   }
 }
 stats(){const m=this.m
   return {version:m.version,words:m.words.length-1,nouns:m.nouns.length-1,senses:m.concepts.length,
     descriptions:Object.keys(m.semantic.gloss).length,associations:m.semantic.bank.length,encoder:m.attention.layers.length,features:m.net.calc.length,memory:m.net.carry.length,relations:m.rel.length,edges:m.rows.length,notice:m.license}
 }
}
export class Context {
 private novel:string[]=[]
 private ids=new Map<string,number>()
 private dynamic:Noun[]=[]
 private concepts=new Map<string,number>()
 private rows:Link[]=[]
 private learned:Link[]=[]
 private overrides=new Map<number,Fact[]>()
 private signals:number[]
 private idsIn:number[]=[]
 private m:Model
 private prior=0
 private agree=0
 private salute=false
 private question=false
 private topic=0
 private other=0
 private update?:FactText
 private unknown=0
 constructor(private lex:Lexicon,private memory:Memory){
   this.m=lex.m;this.signals=Array(this.m.cues.size).fill(0)
   for(const l of memory.lessons){
     const s=this.entity(l.a)
     if(l.parent){
       const k=this.entity(l.parent)
       if(k){
         this.learned.push({s,r:this.m.cues.rel.be,o:k,w:10,source:"definition head"})
         if(!this.overrides.has(s))this.overrides.set(s,[])
         this.overrides.get(s)!.push([s,this.m.cues.rel.be,k,10])
       }
     }
     if(l.spoken){this.voice(l.spoken);if(l.reason)this.voice(l.reason);continue}
     const o=this.entity(l.b)
     if(s&&o&&this.m.rel[l.r]){
       this.learned.push({s,r:l.r,o,w:12,source:"lesson"})
       if(!this.overrides.has(s))this.overrides.set(s,[])
       this.overrides.get(s)!.push([s,l.r,o,12])
     }
   }
   if(memory.topic)this.prior=this.entity(memory.topic)
 }
 private visible(f:Fact){return !masked(this.m,f,this.overrides.get(f[0])??[])}
 private word(i:number){return this.m.words[i]??this.novel[i-this.m.words.length]}
 private literal(s:string){
   const at=this.novel.indexOf(s),id=this.m.words.length+(at<0?this.novel.push(s)-1:at)
   this.ids.set(fold(s),id);return id
 }
 private id(s:string){
   const t=fold(s),i=this.lex.ids.get(t)??this.ids.get(t)
   if(i!==undefined)return i
   const j=this.m.words.length+this.novel.length;this.novel.push(s);this.ids.set(t,j);return j
 }
 private noun(i:number){return this.m.nouns[i]??this.dynamic[i-this.m.nouns.length]}
 private text(i:number){return this.noun(i).words.map(t=>this.word(t)).join(" ")}
 private resolve(q:string){
   const {aliases,exceptions}=this.m
   const direct=this.concepts.get(q)||get(aliases,q)||get(aliases,Object.hasOwn(exceptions,q)?exceptions[q]:"")
   if(direct)return direct
   for(const t of this.m.cues.closed){
     const suf=this.word(t)
     if(q.endsWith(suf)){const hit=this.concepts.get(q.slice(0,-suf.length));if(hit)return hit}
   }
   return 0
 }
 private entity(text:string,det?:number){
   const val=fold(text),named=this.m.cues.names
   if(text.startsWith("#")&&Object.hasOwn(named,text.slice(1)))return named[text.slice(1)]
   if(text.startsWith("@"))return this.label(text.slice(1))
   const found=this.resolve(val);if(found)return found
   const words=tokens(text).filter(x=>/\p{L}|\p{N}/u.test(x)).slice(0,MAX)
   if(!words.length)return 0
   const {special}=this.m.cues
   const novel:Noun={words:words.map(x=>this.id(x)),det:det??(/^\p{Lu}/u.test(words[0])?0:this.m.cues.attention.includes(val.charCodeAt(0))?special.an:special.a),pro:special.it,agree:0}
   const id=this.m.nouns.length+this.dynamic.length;this.dynamic.push(novel);this.concepts.set(val,id);return id
 }
 private label(text:string){
   const val=fold(text),prior=this.concepts.get(val)
   if(prior&&this.text(prior)===text&&this.noun(prior).det===0)return prior
   const id=this.m.nouns.length+this.dynamic.length
   this.dynamic.push({words:tokens(text).map(t=>this.literal(t)),det:0,agree:0,pro:0});this.concepts.set(val,id)
   return id
 }
 private save(i:number){
   const special=Object.entries(this.m.cues.names).find(([,v])=>v===i)
   return special?"#"+special[0]:i>=this.m.nouns.length&&!this.noun(i).det?"@"+this.text(i):this.text(i)
 }
 private heads:number[]=[]
 private target?:Target
 private analysis?:Trace["analysis"]
 private serial=false
 private includeReason=false
 private phrase(words:number[]){
   if(!words.length)return 0
   if(words.length>MAX)throw Error("This phrase exceeds the 24 word limit.")
   return this.m.nouns.length+this.dynamic.push({words,det:0,pro:0,agree:0})-1
 }
 private spell(i:number){
   const a=this.noun(i)
   return a.det?[a.det,...a.words]:a.words
 }
 private asFrame(s:number,r:number,o:number):Frame{
   return {a:s,v:this.m.rel[r].forms[this.noun(s).agree][0],b:o,pro:0}
 }
 private voice(f:Speech):Frame{
   const slot=(s:string)=>this.phrase(tokens(s).map(t=>this.id(t)))
   return {a:slot(f.left),v:this.id(f.verb),b:slot(f.right),pro:0}
 }
 private frameText(x:Frame){
   return [this.spell(x.a).map(i=>this.word(i)).join(" "),this.word(x.v),this.spell(x.b).map(i=>this.word(i)).join(" ")].filter(Boolean).join(" · ")
 }
 private present(items:Frame[],because:boolean,task:string,from:string,topic:number,keys:number[]=[],against=0,seen?:string[]){
   if(!items.length||items.some(x=>!x.a||!x.v))return false
   this.serial=true;this.includeReason=because
   this.topic=topic;this.other=against
   const terms=Array.from(new Set(keys.map(i=>this.word(i)).filter(Boolean)))
   this.analysis={task,terms,from,support:items.map(x=>this.frameText(x))}
   this.target={terms,focus:this.save(topic),against:against?this.save(against):undefined,seen}
   this.rows=items.map((t,i)=>({s:t.a,r:this.m.cues.rel.be,o:t.b,w:11-i*.4,source:i===1&&because?"reason":from,frame:t}))
   return true
 }
 private surfaceLesson(raw:string[],v:number[],out:number[]){
   const m=this.m,c=m.cues,g=c.special
   const start=out[H.Start]-1,at=out[H.At]-1,j=out[H.Join]-1,second=out[H.RightAt]-1
   const end=j<0?raw.length:j
   const left=raw.slice(start,at)
   if(!left.length&&at===start&&c.refs.includes(v[start]))left.push(raw[start])
   if(!left.length||at<start||left.length>MAX||!raw[at])return false
   const bare=c.arts.includes(v[start])?left.slice(1):left
   const ref=c.refs.includes(v[start])&&this.prior
   const s=ref||this.entity(bare.join(" "))
   if(!s||at===start&&!ref)return false
   const head=ref?this.spell(s).map(i=>this.word(i)):left
   const term=out[H.Term],tail=raw.slice(term||at+1,end)
   const r=term?c.rel.mean:c.verbs[v[at]]??c.rel.describe
   const spoken={left:head.join(" "),verb:term?this.word(g.means):ref&&at===start?this.word(g.is):raw[at],right:tail.join(" ")}
   if((!tail.length&&j<0)||tail.length>MAX||head.length>MAX)return false
   const reason=j>=0?{left:raw.slice(j+1,second).join(" "),verb:raw[second],right:raw.slice(second+1).join(" ")}:undefined
   if(reason&&(!reason.left||!reason.verb||second-j-1>MAX||raw.length-second-1>MAX))return false
   const offset=term||at+1
   let parent:string|undefined
   if(!reason&&c.arts.includes(v[offset])&&v[offset]!==g.the){
     const options:number[][]=[]
     for(let i=1;i<tail.length&&i<=6;i++){
       if(m.semantic.stopHead.includes(v[offset+i]))break
       for(let j=i+1;j<=Math.min(tail.length,i+5);j++){
         if(m.semantic.stopHead.includes(v[offset+j-1]))break
         const id=this.resolve(fold(tail.slice(i,j).join(" ")))
         if(!id||s===id)continue
         options.push([id,+!!(m.pos[id]&1),+!!(m.pos[id]&4),i,j-i-1,+(j===tail.length||m.semantic.stopHead.includes(v[offset+j])),+this.lex.facts.has(id),+this.overrides.has(id)])
       }
     }
     if(options.length){
       const [winner]=project(m.semantic.category,options)
       if(winner)parent=this.save(winner)
     }
   }
   const l:FactText={a:this.save(s),r,b:spoken.right,spoken,reason,parent}
   const frames=[this.voice(spoken)]
   if(reason)frames.push(this.voice(reason))
   this.update=l
   return this.present(frames,!!reason,reason?"Learn a reason":"Learn a definition","new lesson",s,[...this.noun(s).words,v[at]])
 }
 private premise(raw:string[],v:number[],head:number[]){
   const {cues:c,semantic:z}=this.m,h=c.special
   const index=head[H.Aux]-1,begin=head[H.AskStart]-1,bound=head[H.AskAt]-1
   const end=raw.length-Number(v.at(-1)===h.question)
   if(index<0||begin<0||begin>=end||bound>end||!v[begin]||bound<=begin)return
   const aux=v[index]
   const linking=c.verbs[aux]===c.rel.be
   if(!linking&&aux!==h.do&&aux!==h.does)return
   if(c.personal.includes(v[begin])||c.objects.includes(v[begin])||c.stop.includes(v[begin])&&!c.refs.includes(v[begin]))return
   const s=c.refs.includes(v[begin])&&this.prior||this.entity(raw.slice(begin,bound).join(" "))
   if(!s)return
   const ref=c.refs.includes(v[begin])&&!!this.prior
   const left=ref?this.spell(s).map(i=>this.word(i)):raw.slice(index+1,bound)
   const right=raw.slice(bound+Number(!linking),end)
   if(!left.length||!linking&&bound>=end||right.length>MAX-1||left.length>MAX||linking&&!right.length)return
   const finite=linking?aux:v[bound]
   let verb=this.word(finite)
   if(aux===h.does){
     const known=z.inflect[finite]
     verb=known?this.word(known):verb+this.word(z.suffix[0])
   }
   const claim:Speech={left:left.join(" "),verb,right:right.join(" ")}
   return {s,claim}
 }
 private admit(raw:string[],v:number[],keys:number[]){
   const proof=this.premise(raw,v,this.heads),m=this.m,h=m.cues.special
   if(!proof)return false
   const {s,claim}=proof
   const f=this.voice(claim)
   const words=[h.know,h.why,...this.spell(f.a),f.v,...this.spell(f.b)]
   if(words.length>MAX)return false
   this.present([{a:m.cues.names.speaker,v:h.dont,b:this.phrase(words),pro:0}],false,"Missing explanation","unresolved",s,keys)
   this.target!.pending=claim
   this.analysis!.support=[this.frameText(f)]
   return true
 }
 private answer(raw:string[],out:number[]){
   const old=this.memory.target
   if(!old?.pending||!out[H.Answer])return false
   const j=out[H.RightAt]-1
   if(!raw[j]||j<2||j>MAX||raw.length-j-1>MAX)return false
   const reason={left:raw.slice(1,j).join(" "),verb:raw[j],right:raw.slice(j+1).join(" ")}
   const f=this.voice(old.pending)
   const s=this.entity(old.focus)
   this.update={a:old.focus,r:this.m.cues.verbs[f.v]??this.m.cues.rel.describe,b:old.pending.right,spoken:old.pending,reason}
   return this.present([f,this.voice(reason)],true,"Complete an explanation","new lesson",s,old.terms.map(x=>this.id(x)))
 }
 private direction(t:number){
   const m=this.m,sem=m.semantic
   if(sem.base[t])return sem.base[t]
   const s=fold(this.word(t))
   for(const suffix of sem.suffix){
     const q=this.word(suffix)
     if(s.length<=q.length+2||!s.endsWith(q))continue
     const a=s.slice(0,-q.length)
     const key=this.lex.ids.get(a)??this.ids.get(a)
     if(key)return key
   }
   return t
 }
 private associations(raw:string[],v:number[],a:number,b:number,mentions:number[]){
   const m=this.m,c=m.cues,z=m.semantic,h=this.heads
   const on=(s:string)=>!!this.signals[c.modes[s]]
   const why=!!h[H.Explain],example=!!h[H.Example],detail=!!h[H.More],evidence=on("evidence")
   const defining=!!h[H.Define]||on("meaning")||on("explicit")
   const again=on("restatement")
   const active=v.filter(i=>!z.ignore.includes(i)&&i!==c.special.question)
   const prior=this.memory.target
   const resume=!!prior&&(again||(why||example||detail||on("continued")||evidence)&&(!active.length||active.every(i=>z.common.includes(i))))
   if(resume){
     a=this.entity(prior!.focus);b=prior!.against?this.entity(prior!.against):0
     mentions=[a,b].filter(Boolean)
   }
   const keys=resume?(why&&!evidence&&prior!.next||prior!.terms).map(t=>this.id(t)):active
   const topic=resume?a:h[H.Subject]||a
   const includes=(id:number)=>mentions.includes(id)||this.noun(id).words.every(i=>keys.includes(i))
   const words=new Set(keys.flatMap(i=>[i,this.direction(i)]))
   const attested=(i:number)=>words.has(i)||words.has(this.direction(i))
   const modelKeys=[...z.bank]
   const inherited=new Map<number,string>()
   const inheritedTerms=topic&&(why||h[H.Action])?this.parents(topic):[]
   const personal=modelKeys.length
   if(h[H.Ask]||v.length<=5||resume)for(const item of this.memory.lessons){
     if(!item.spoken)continue
     const s=this.entity(item.a)
     const transfer=!!item.reason&&inheritedTerms.includes(s)&&!includes(s)&&s!==a
     if(!includes(s)&&s!==a&&!transfer&&!h[H.Reverse])continue
     const f=this.voice(item.spoken)
     if(transfer){
       if(this.learned.some(x=>x.s===topic&&x.r===c.negate[item.r]))continue
       f.a=topic;inherited.set(modelKeys.length,this.save(s))
     }
     const cue=[f.v,...this.noun(f.b).words].filter(i=>!z.common.includes(i))
     const reverse=!!h[H.Reverse]&&cue.filter(attested).length>=Math.min(2,cue.length)&&cue.length>0
     if(h[H.Reverse]&&!reverse)continue
     modelKeys.push({focus:transfer?[topic]:reverse?[s,topic]:[s],keys:cue,fact:f,reason:item.reason?this.voice(item.reason):undefined,kind:item.reason?Kind.Observation:Kind.Definition})
     if(item.parent&&h[H.Relation]===c.rel.have+1){
       const words=this.noun(f.b).words,cut=words.indexOf(c.special.with)
       if(cut>0&&cut<words.length-1){
         const found=this.asFrame(s,c.rel.have,this.phrase(words.slice(cut+1)))
         modelKeys.push({focus:[s],keys:[found.v,c.special.with],fact:found,kind:Kind.Definition})
       }
     }
     if(item.reason){
       const r=this.voice(item.reason)
       const linked=c.refs.includes(this.noun(r.a).words[0])
       if(linked)r.a=f.a
       const d=linked?(transfer?topic:s):this.resolve(fold(this.text(r.a)))
       if(d&&attested(r.v))modelKeys.push({focus:[d],keys:[r.v],fact:r,kind:Kind.Definition})
     }
   }
   const old=resume?prior!.seen??[]:[]
   const rows:number[][]=[]
   const history:string[]=[]
   const phraseOnly=!why&&!example&&!detail&&!evidence
   const statement=!h[H.Ask]&&!!h[H.WriteS]&&!h[H.Reject]
   if(!statement){
     for(const [i,t] of modelKeys.entries()){
       const local=i>=personal
       const direct=t.focus.includes(topic),hit=t.focus.some(includes)
       if(!direct&&!hit)continue
       const focusWords=new Set(t.focus.flatMap(f=>this.noun(f).words))
       const match=Number(!!h[H.Relation]&&c.verbs[t.fact.v]===h[H.Relation]-1)+new Set(t.keys.filter(k=>attested(k)&&!focusWords.has(k)&&!z.common.includes(k))).size
       const def=t.kind===Kind.Definition,obs=t.kind===Kind.Observation
       const ex=t.kind===Kind.Example,ev=t.kind===Kind.Evidence
       const selected=local&&defining&&(!h[H.Action]||on("explicit"))&&t.fact.v===c.special.means
       const skip=(resume&&why&&!evidence&&!match&&!!prior?.next)||(!local&&why&&h[H.Classify]&&!direct&&!!h[H.Subject])||(h[H.Test]&&!defining&&!example&&!evidence)||(!local&&h[H.Reverse])||example&&!ex||evidence&&!ev&&!ex||why&&!evidence&&!obs||
         phraseOnly&&(!def&&!local||!defining&&!local&&active.length>2)||
         obs&&!match&&!resume&&(!local||active.length>1&&(!defining||!!h[H.Action]))||
         !local&&defining&&mentions.some(id=>id!==topic&&id===a&&!t.focus.includes(id))&&!direct||
         !local&&phraseOnly&&h[H.Test]!==0&&!defining||
         !local&&phraseOnly&&active.length>1&&!t.focus.includes(a)&&!direct
       const key=this.frameText(t.fact)
       history[i]=key
       rows.push([i+1,+direct,+hit,Math.min(4,match),+(resume&&old.includes(key)&&!example),-i*.01,+obs,+def,+ex,+ev,+why,+(defining||phraseOnly),+example,+evidence,+(resume&&detail),+local+(+selected),+skip])
     }
   }
   const id=rows.length?project(z.judge,rows)[0]-1:-1
   if(id>=0){
     const t=modelKeys[id],subject=t.focus[0],picked=id>=personal
     const frames=[t.fact]
     if(t.reason)frames.push(t.reason)
     if(why&&!evidence&&!picked&&t.reason){
       const next=z.bank.find(u=>u.focus[0]===subject&&u.kind===Kind.Evidence&&u.keys.some(k=>k===c.special.details)&&!old.includes(this.frameText(u.fact)))
       if(next)frames.push(next.fact)
     }
     const result=this.present(frames,!!t.reason,example?"Give an example":evidence?"Find evidence":why?"Explain a claim":detail?"Add detail":"Define a term",inherited.has(id)?"inherited lesson":picked?"lesson":"association",subject,keys,0,[...old,history[id]])
     if(t.reason)this.target!.next=[t.reason.v,...this.noun(t.reason.b).words].filter(t=>!z.common.includes(t)).map(i=>this.word(i))
     if(inherited.has(id))this.analysis!.support.unshift(this.text(subject)+" → "+inherited.get(id))
     return result
   }
   if(statement)return false
   if(h[H.Reverse]&&keys.length<MAX-5){
     const t=c.special
     const complement=[t.know,t.a,t.word,t.for,...keys.filter(i=>i!==t.word&&i!==t.means&&i!==t.mean)]
     return this.present([{a:c.names.speaker,v:t.dont,b:this.phrase(complement),pro:0}],false,"Find a word","unresolved",a,keys)
   }
   if((h[H.Classify]||resume&&why&&b)&&!on("negQ")){
     const from=resume?a:h[H.Subject],to=resume?b:h[H.Target]
     if(from&&to&&this.classify(from,to,keys))return true
     if(from&&to&&this.certify(from,c.rel.be,to)<0){
       const f=this.asFrame(from,c.rel.beNot,to)
       const parent=this.parents(from)[0]
       return this.present(parent?[f,{...this.asFrame(from,c.rel.be,parent),pro:+!!this.noun(from).pro}]:[f],false,"Check the premise","category conflict",from,keys,to)
     }
   }
   if(why&&!on("negQ")&&!evidence&&!resume&&!v.includes(c.special.need)&&this.admit(raw,v,keys))return true
   if(resume&&(why||evidence)&&!on("negQ")){
     const z=c.special
     const what=[z.no,z.further,evidence?z.evidence:z.information,z.about,...this.spell(a)]
     if(what.length<=MAX){
       const link=this.asFrame(c.names.speaker,c.rel.have,this.phrase(what))
       return this.present([link],false,evidence?"Missing evidence":"Missing explanation","unresolved",a,keys)
     }
   }
   if(example&&topic){
     const x=this.instances(a,mentions,keys,old)
     if(x)return true
   }
   if(defining&&!why&&!example&&!h[H.Test]&&a&&!this.learned.some(t=>t.s===a)&&!this.lex.facts.get(a)?.some(x=>x[3]>=8)){
     const sense=this.nearby(a),index=sense?this.m.senses[a]?.find(i=>this.m.concepts[i]===sense):undefined
     const phrase=index===undefined?undefined:z.gloss[index]
     if(phrase&&phrase.length<=MAX)return this.present([this.asFrame(a,c.rel.be,this.phrase(phrase))],false,"Define a term","WordNet description",a,keys)
   }
   return false
 }
 private parents(s:number){
   const m=this.m,r=m.cues.rel.be
   const local=this.learned.filter(t=>t.s===s&&t.r===r).map(t=>t.o)
   const direct=(this.lex.facts.get(s)??[]).filter(f=>f[1]===r&&this.visible(f)).map(t=>t[2])
   const lex=(m.senses[s]??[]).slice(0,2).flatMap(i=>m.concepts[i].parents.map(j=>m.concepts[j].names[0])).filter(o=>this.visible([s,r,o,1]))
   return [...new Set(local.length?local:direct.length?direct:lex)].filter(o=>s!==o)
 }
 private instances(a:number,mentions:number[],keys:number[],old:string[]){
   const {m}=this,r=m.cues.rel.be
   for(const id of [...new Set([...mentions.filter(x=>this.noun(x).words.some(t=>keys.includes(t))),a])]){
     const refs=[...this.learned.filter(x=>x.o===id&&x.r===r).map(x=>x.s),...(this.lex.inverse.get(id)??[]).filter(f=>f[1]===r&&this.visible(f)).map(f=>f[0])]
     for(const s of refs){
       const item=this.asFrame(s,r,id),label=this.frameText(item)
       if(old.includes(label))continue
       const frames=[item]
       const extra=this.lex.facts.get(s)?.find(f=>f[1]!==r&&f[3]>7&&this.visible(f))
       if(extra)frames.push({...this.asFrame(s,extra[1],extra[2]),pro:1})
       return this.present(frames,false,"Give an example","category member",id,keys,0,[...old,label])
     }
   }
   return false
 }
 private classify(s:number,o:number,keys:number[]){
   const m=this.m,r=m.cues.rel.be
   const queue:number[][]=[[s]],seen=new Set<number>()
   while(queue.length&&seen.size<80){
     const path=queue.shift()!,x=path.at(-1)!
     if(seen.has(x))continue
     seen.add(x)
     if(x===o&&path.length>=3){
       const mid=path[1]
       const frames=[this.asFrame(s,r,o),{...this.asFrame(s,r,mid),pro:+!!this.noun(s).pro},this.asFrame(mid,r,o)]
       const steps=path.map(x=>this.text(x))
       this.present(frames,true,"Trace a category","category path",s,keys,o)
       this.analysis!.support=[steps.join(" → ")]
       return true
     }
     if(x===o){
       const note=this.memory.lessons.find(t=>t.a===this.save(s)&&(t.r===r&&t.b===this.save(o)||t.parent===this.save(o)))
       if(note&&this.spell(s).length+this.spell(o).length<MAX-3)return this.present([this.asFrame(m.cues.names.listener,m.cues.rel.taught,this.phrase([m.cues.special.me,m.cues.special.that,...this.spell(s),m.cues.special.is,...this.spell(o)]))],false,"Recall a premise","lesson",s,keys,o)
       const f=this.lex.facts.get(s)?.find(f=>f[1]!==r&&f[3]>=8&&this.visible(f))
       if(f)return this.present([this.asFrame(s,r,o),{...this.asFrame(s,f[1],f[2]),pro:+!!this.noun(s).pro}],false,"Describe a member","related property",s,keys,o)
       break
     }
     if(path.length<=8)for(const p of this.parents(x))if(!seen.has(p))queue.push([...path,p])
   }
   return false
 }
 private perceive(input:string){
   const raw=tokens(input).filter(x=>/[\p{L}\p{N}?]/u.test(x))
   const v=this.idsIn=raw.map(t=>this.id(t)),{cues:c}=this.m
   const excite=(j:number,w:number)=>this.signals[j]=Math.min(1,this.signals[j]+w)
   for(const [j,t] of v.entries()){
     for(const [k,w] of c.tokens[t]??[])excite(k,w)
     for(const [seq,out] of c.grams)if(seq.every((t,d)=>t===v[j+d]))for(const [k,w] of out)excite(k,w)
   }
   const {rel,names:n}=c
   const spans:number[][]=[],marker=this.m.nouns.length+this.dynamic.length+raw.length+1024
   const last=this.memory.other?this.entity(this.memory.other):0,missing=this.memory.unknown?this.entity(this.memory.unknown):0
   let finish=0
   for(let i=0;i<v.length;i++){
     let concept=0,width=0
     if(i>=finish){
       for(let j=Math.min(v.length,i+MAX);j>i;j--){
         const id=this.resolve(fold(raw.slice(i,j).join(" ")))
         if(id){concept=id;width=j-i;break}
       }
       if(!concept){concept=this.entity(raw[i]);width=1}
       finish=i+width
     }
     spans.push([v[i],concept,marker+i,+/^\p{Lu}/u.test(raw[i]),this.m.pos[concept]&1,
       +this.lex.facts.has(concept),width,i+1,this.prior,last,missing,v.length,...this.signals])
   }
   if(!spans.length)spans.push([...Array(X.End).fill(0),...this.signals])
   const out=this.heads=project(this.m.attention,spans)
   const read=(h:H)=>out[h]>=marker?this.label(raw[out[h]-marker]):out[h]
   const a=read(H.Topic),b=read(H.Other),s=read(H.WriteS),o=read(H.WriteO),r=out[H.WriteR]
   const queryRel=out[H.Relation]?out[H.Relation]-1:undefined
   this.salute=!!out[H.Greet]
   for(const [weights,edges] of c.social){
     const drive=weights.reduce((sum,[i,w])=>sum+w*this.signals[i]-Math.max(0,w),0)
     if(drive>=0)for(const [s,r,o,w] of edges)this.add(s,r,o,w,"identity")
   }
   if(this.rows.length){this.topic=this.rows[0].s;return}
   if(this.answer(raw,out))return
   if(out[H.Span]&&this.surfaceLesson(raw,v,out))return
   const mentions=spans.map(z=>z[X.Concept]).filter(Boolean)
   if(this.associations(raw,v,a,b,mentions))return
   if(s&&o&&!out[H.Reject]&&!out[H.Span]){
     this.update={a:this.save(s),r,b:this.save(o)}
     this.topic=s;this.other=o;this.add(s,r,o,11,"new lesson")
     return
   }
   this.topic=a;this.other=b
   if(out[H.Invert]){
     for(const u of this.learned)if(u.r===queryRel&&u.o===a)this.add(u.s,u.r,u.o,12,"lesson")
     for(const [s,r,o,w] of (this.lex.inverse.get(a)??[]).filter(f=>this.visible(f)))if(r===queryRel)this.add(s,r,o,w+2,"incoming")
     if(this.rows.length)return
   }
   if(b&&out[H.Test]&&!out[H.Define]&&!out[H.Example]){
     const test=queryRel??rel.be
     const value=this.certify(a,test,b)
     if(value!==0){
       this.agree=value
       this.add(a,value>0?test:c.negate[test]??test,b,12,"category path");return
     }
     const query=this.premise(raw,v,out)
     if(query){
       const g=c.special,t=this.voice(query.claim)
       const right=[g.know,g.whether,...this.spell(t.a),t.v,...this.spell(t.b)]
       if(right.length<=MAX){
         this.present([{a:n.speaker,v:g.dont,b:this.phrase(right),pro:0}],false,"Unverified claim","unresolved",a,[...this.noun(a).words,...this.noun(b).words])
         return
       }
     }
   }
   this.expand(a,queryRel,0)
   if(b&&b!==a){
     this.expand(b,undefined,.3)
     const left=this.rows.filter(x=>x.s===a&&x.r===rel.be)
     for(const u of left)for(const v of this.rows)if(v.s===b&&v.o===u.o&&v.r===u.r){u.w+=2;v.w+=2}
   }
   if(b&&out[H.Compare]){
     const pair=[a,b].map(id=>this.rows.filter(x=>x.s===id).sort((x,y)=>y.w-x.w)[0])
     if(pair.every(Boolean)){this.rows=pair;this.rows[0].w=11;this.rows[1].w=9.8}
   }
   if(this.rows.length&&out[H.Compare]&&b){
     for(const t of this.rows)if(t.s===b)t.w+=.4
   }
   if(!this.rows.length||Math.max(...this.rows.map(x=>x.w))<4){
     this.rows=[]
     this.question=true
     this.unknown=a
     if(out[H.Ask]&&a&&!Object.values(n).includes(a)&&this.spell(a).length<=MAX-3){
       const g=c.special
       this.present([{a:n.speaker,v:g.dont,b:this.phrase([g.know,g.what,...this.spell(a),g.is]),pro:0}],false,"Missing definition","unresolved",a,this.noun(a).words)
       return
     }
     this.add(n.what,rel.be,[n.speaker,n.what,n.listener].includes(a)?n.question:a,11,"missing link")
   }
 }
 private add(s:number,r:number,o:number,w:number,source:string){
   if(!s||!o||s===o||!this.m.rel[r]||this.noun(s).words.length>MAX||this.noun(o).words.length>MAX)return
   const prior=this.rows.find(x=>x.s===s&&x.r===r&&x.o===o)
   if(!prior)this.rows.push({s,r,o,w,source})
   else if(prior.w<w){prior.w=w;prior.source=source}
 }
 private nearby(s:number){
   const {m,idsIn}=this
   const ctx=new Set(m.cues.domain.filter(domain=>domain.some(t=>idsIn.includes(t)&&!this.noun(s).words.includes(t))).flat())
   const lists=(m.senses[s]??[]).map((i,j)=>{
     const row=m.concepts[i]
     const width=[...row.names,...row.parents.flatMap(p=>m.concepts[p].names)]
     const specific=(m.semantic.gloss[i]??[]).filter(w=>idsIn.includes(w)&&!m.semantic.ignore.includes(w)&&!this.noun(s).words.includes(w)).length
     const familiar=(m.semantic.gloss[i]??[]).some(w=>m.semantic.familiar.includes(w))
     const hit=width.flatMap(z=>m.nouns[z].words).filter(t=>ctx.has(t)&&!this.noun(s).words.includes(t)).length
     return {row,score:Math.min(hit+specific,3)*1.5-.11*j+.25*Number(familiar)}
   })
   return lists.sort((a,b)=>b.score-a.score)[0]?.row
 }
 private certify(a:number,r:number,b:number){
   const {rel,negate,classes}=this.m.cues
   const seen=new Set<number>(),queue=[a]
   for(let k=0;k<queue.length&&k<48;k++){
     const s=queue[k];if(seen.has(s))continue;seen.add(s)
     const personal=this.learned.filter(t=>t.s===s)
     if(personal.some(t=>t.r===negate[r]&&t.o===b))return -1
     const local=personal.map(x=>[x.r,x.o])
     const core=this.lex.facts.get(s)??[]
     const facts=core.filter(f=>this.visible(f)).map(x=>[x[1],x[2]])
     const parents=(core.some(x=>x[1]===rel.be)?[]:this.nearby(s)?.parents??[]).map((i):Fact=>[s,rel.be,this.m.concepts[i].names[0],1]).filter(f=>this.visible(f)).map(f=>[f[1],f[2]])
     for(const [v,o] of [...local,...facts,...parents]){
       if(v===r&&o===b)return 1
       if(r===rel.be&&v===rel.be&&!seen.has(o))queue.push(o)
     }
   }
   if(r===rel.be&&classes.some(group=>group.includes(b)&&group.some(id=>id!==b&&seen.has(id))))return -1
   return 0
 }
 private expand(a:number,requested:number|undefined,discount:number){
   const {m}=this,{rel}=m.cues
   const causes=this.heads[H.Cause],definition=this.heads[H.Define]
   const score=(r:number)=>{
     const t=+(r===rel.be),axes=[+(r===requested),t,+causes,t*(+definition),t*(+causes),t*+(!causes&&!definition),t*(+this.heads[H.Action]),0]
     return m.cues.scoring[0].reduce((sum,[i,w])=>sum+axes[i]*w,-discount)
   }
   const local=this.learned.filter(t=>t.s===a)
   for(const l of local)this.add(a,l.r,l.o,l.w+score(l.r),"lesson")
   const claims=(this.lex.facts.get(a)??[]).filter(f=>this.visible(f))
   for(const [,r,o,w] of claims){
     if(r===rel.resemble&&w<2||r===rel.be&&w===7.25&&claims.some(q=>q[1]===r&&q[3]>8))continue
     this.add(a,r,o,w+score(r),"core")
   }
   const sense=this.nearby(a)
   const strong=claims.some(x=>x[3]>=6)
   if(sense){
     if(!strong&&!local.length){
       for(const i of sense.parents)this.add(a,rel.be,m.concepts[i].names[0],8.8+score(rel.be),"WordNet")
       for(const i of sense.names)if(i!==a)this.add(a,rel.mean,i,(sense.parents.length?3.5:7.2)+6*Number(this.heads[H.Similar]),"WordNet")
       if(!sense.parents.length&&!sense.names.some(t=>t!==a)){
         const j=sense.near.findIndex((_,j)=>sense.sense[j]===2)
         if(j>=0)this.add(a,rel.resemble,m.concepts[sense.near[j]].names[0],7,"WordNet")
       }
     }
     for(const [j,to] of sense.near.entries()){
       const kind=sense.sense[j]
       if(kind===1&&!strong)this.add(a,rel.have,m.concepts[to].names[0],6.1-.05*j,"WordNet")
     }
   }
   for(const l of this.learned)if(l.r===rel.be&&claims.some(x=>x[2]===l.s&&x[3]>3)){
     this.add(l.s,l.r,l.o,9.15,"related lesson")
   }
   // One more projection through a personal classification transfers
   // non-taxonomic properties. Exclusions win over positive projections.
   for(const l of local)if(l.r===rel.be){
     for(const [,r,o,w] of (this.lex.facts.get(l.o)??[]).filter(f=>this.visible(f))){
       if(r===rel.be||r===rel.resemble||local.some(t=>t.o===o&&m.cues.negate[r]===t.r))continue
       this.add(a,r,o,w-1+score(r),"inherited")
     }
     for(const u of this.learned)if(u.s===l.o&&u.r!==rel.be&&u.r!==rel.beNot)this.add(a,u.r,u.o,8+score(u.r),"inherited")
   }
   if(!this.rows.some(x=>x.s===a&&x.w>=4)){
     for(const [s,r,o,w] of (this.lex.inverse.get(a)??[]).filter(f=>this.visible(f)).slice(0,6))if(w>3)this.add(s,r,o,w-.5,"incoming")
   }
 }
 private vector(l:Link,i:number){
   if(l.frame){
     const vector=bind(this.m,this.noun(l.s),this.noun(l.o),[l.s,l.r,l.o,l.w],[])
     return ordering(vector,l.frame,i,this.rows.length,this.includeReason)
   }
   return bind(this.m,this.noun(l.s),this.noun(l.o),[l.s,l.r,l.o,l.w],[+this.question,+this.salute,+(this.agree>0),+(this.agree<0)])
 }
 generate(input:string,prefix="",temp=0,rand=Math.random,limit=108,learned?:import("./exposure").LexicalReadout):Trace{
   if(learned)for(const word of learned.words)this.id(word)
   const start=performance.now()
   if(input){
     this.perceive(input)
     if(!this.serial)this.rows.sort((x,y)=>y.w-x.w);this.rows=this.rows.slice(0,this.m.cues.limit)
     if(!this.rows.length)throw Error("No usable words.")
   }
   const net=this.m.net,steps:Step[]=[],raw=tokens(prefix)
   // Complete text never interns a future token. Unseen spellings share
   // one unknown output id until a journal entry gives them a local id.
   const ids=raw.map(t=>this.ids.get(fold(t))??this.lex.ids.get(fold(t))??this.m.lm.unk)
   const personal:Path[]=[]
   if(!input)for(const lesson of this.memory.lessons){
     if(!lesson.spoken)continue
     const first=this.voice(lesson.spoken)
     const group=lesson.reason?[first,this.voice(lesson.reason)]:[first]
     const s=this.entity(lesson.a)
     for(const [sequence,f] of group.entries())personal.push({frame:f,key:this.noun(s).words,ref:[s,this.m.cues.rel.be,f.b,13],sequence,count:group.length,causal:!!lesson.reason})
   }
   const size=this.m.words.length+this.novel.length
   const stream=input?undefined:new Stream(this.m,i=>this.noun(i),size,this.learned.map(l=>[l.s,l.r,l.o,l.w]),personal)
   const initial=stream?.net??new Recurrent(net,this.rows.map((x,i)=>this.vector(x,i)),size)
   const candidate=(v:Choice):Candidate=>({word:this.word(v.id),logit:v.logit,p:v.p,link:v.link<0?-1:v.link+(stream?.offset??0),feature:v.tag===-1?"context and learned associations":net.ports[v.tag-1]??(stream?"lexical weights":"bias")})
   let reply="",cap=true,finished=false
   for(let i=0;i<limit;i++){
     const recurrent=stream?.net??initial
     const overlay=new Map<number,number>()
     if(learned)for(const [w,v] of learned.read(steps.map(s=>s.token))){
       const k=this.ids.get(w)??this.lex.ids.get(w)
       if(k!==undefined)overlay.set(k,v)
     }
     if(!input&&this.m.dialogue?.prefixAttention&&i>=4){
       for(const [w,v] of completion(this.lex,steps.map(s=>s.token))){
         const id=this.lex.ids.get(w)
         if(id!==undefined)overlay.set(id,(overlay.get(id)??0)+v*this.m.dialogue.prefixAttention)
       }
     }
     const entropy=recurrent.distribution(temp,overlay),forced=i<ids.length
     const id=forced?ids[i]:recurrent.choose(temp?rand():undefined)
     const chosen=candidate(recurrent.inspect(id))

     const alternatives=recurrent.top().map(candidate)
     const token=forced&&id===this.m.lm.unk?raw[i]:this.word(id)
     steps.push({id,token,forced,entropy,chosen,alternatives,rest:Math.max(0,1-alternatives.reduce((a,b)=>a+b.p,0)),signals:recurrent.snapshot(chosen.link-(stream?.offset??0))})
     if(net.end.includes(id)){finished=true;break}
     const join=net.punct.includes(id)
     reply+=(!reply||join?"":" ")+(cap?token[0].toUpperCase()+token.slice(1):token)
     cap=join
     if(stream)stream.feed(id);else recurrent.feed(id)
   }
   if(stream)this.rows=stream.active.map(({ref:[s,r,o,w],frame})=>({s:frame?.a??s,r,o,w,frame,source:frame||this.learned.some(t=>t.s===s&&t.o===o&&t.r===r)?"lesson":"lexical attention"}))
   const cues=this.signals.map((v,j):[string,number]=>[this.m.cues.labels[j],v]).filter(([,v])=>v)
   if(input){
     if(this.topic)cues.push(["focus → "+this.text(this.topic),1])
     if(this.other)cues.push(["second → "+this.text(this.other),1])
     if(this.heads[H.Relation])cues.push(["relation → "+this.m.rel[this.heads[H.Relation]-1].name,1])
     if(this.heads[H.WriteS])cues.push(["write → "+this.m.rel[this.heads[H.WriteR]].name,1])
   }
   const relations=this.rows.map(x=>({a:this.text(x.s),r:x.frame?this.word(x.frame.v):this.m.rel[x.r].name,b:this.text(x.o),strength:x.w,source:x.source}))
   if(input&&!this.target&&this.topic){
     const basic=this.rows[0]
     this.target={terms:[this.text(this.topic)],focus:this.save(this.topic),against:basic?.r===this.m.cues.rel.be&&basic.s===this.topic?this.save(basic.o):undefined}
   }
   return {reply,steps,target:this.target,analysis:this.analysis,topic:this.topic?this.save(this.topic):undefined,other:this.other?this.save(this.other):undefined,
     lesson:this.update,unknown:this.unknown?this.save(this.unknown):undefined,words:size-1,relations,finished,cues,ms:performance.now()-start}
 }
}
export function apply(m:Model,s:Memory,t:Trace):Memory{
 const l=t.lesson,c=m.cues
 const lessons=l?[...s.lessons.filter(x=>!(x.a===l.a&&(x.r===l.r&&(x.b===l.b||x.a.startsWith("#")||l.r===c.rel.be||l.r===c.rel.mean||l.spoken&&l.spoken.verb===x.spoken?.verb)||x.b===l.b&&(c.negate[x.r]===l.r||c.negate[l.r]===x.r)))),l].slice(-4096):s.lessons
 return {lessons,target:t.target,topic:t.topic,other:t.other,unknown:t.unknown}
}
