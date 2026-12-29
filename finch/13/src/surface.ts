import type {Lexicon} from "./encode"
import type {Plan} from "./realize"
import {tokens,fold} from "./types"
import {hash,project,unpack,join,Kind as K,Meaning,Sparse,Work} from "./plastic"

// Shared sparse inputs. Static form weights and online edits are read
// inside the token loop, conditional on the chosen prefix and current draft.
type Edge=[number,number,number]
type Path={from:string[],to:string[],bank:number,direction:number}
export type Surface={forms:string[],edges:Edge[],closed:string[],paths:Path[]}
const unit=(s:string)=>hash("surface/"+s)
const editAxis=0x72d00000
const field=(key:string)=>editAxis+(hash(key)&0xfffff)
const bare=(s:string)=>tokens(s).filter(t=>!/[.?!“”"]/u.test(t))
export function surfaceWeights():Surface{
 const forms=["is","are","was","were","am"]
 const edges:Edge[]=[]
 for(const t of forms){
   const plural=t==="are"||t==="were",past=t==="was"||t==="were"
   const add=(k:string,v:number)=>edges.push([unit(k),unit(t),v])
   add("bias",-2)
   add("draft:"+t,1.65)
   add("heard:"+t,4.8)
   add("past",past?3:-3)
   add("present",past?-3:3)
   add("group",plural?2.7:-2.7)
   add("single",plural?-2.7:2.7)
   add("self",t==="am"||t==="was"?9:-8)
   if(t==="am")add("bias",-9)
 }
 const paths:Path[]=[]
 const groups=[
    ["I am","I'm"],["I have","I've"],["I will","I'll"],["I would","I'd"],
    ["you are","you're"],["they are","they're"],["we are","we're"],["we will","we'll"],["you will","you'll"],
    ["it is","it's"],["that is","that's"],["there is","there's"],["what is","what's"],["where is","where's"],["who is","who's"],
    ["do not","don't"],["does not","doesn't"],["did not","didn't"],["cannot","can't"],["will not","won't"],["should not","shouldn't"],
    ["is not","isn't"],["was not","wasn't"],["were not","weren't"],["are not","aren't"],
    ["have not","haven't"],["has not","hasn't"]
 ]
 for(const [i,[a,b]] of groups.entries())for(const direction of [1,-1]){
    const [from,to]=(direction===1?[a,b]:[b,a]).map(tokens)
    paths.push({from,to,bank:i,direction})
 }
 return {forms,edges,paths,closed:"a an the some any my your her his their our this these those that such so very quite really rather tend tends seem seems appear appears might appear always never sometimes often normally usually also still now and as well or but because since if when although who what where why which how much many to of at in on with by from for about can could should would shall will be being been do did does have had has may might tell say know guess think understand mean see suggest prefer like want need please just want ask is are was were am".split(" ")}
}
const plural=(s:string)=>/^(?:geese|children|women|men|people|teeth|feet|mice|we|they|you|those|these)$/i.test(s)||/[^s]s$/i.test(s)&&!/(?:us|ss|is|ous|news|gas|lens|bus|this|his|has|was|does|its)$/i.test(s)
function tag(w:string){
 const x=fold(w)
 if(!x)return "boundary"
 if(!/[\p{L}\p{N}]/u.test(x))return "mark"
 if(/^(?:is|are|were|was|am)$/.test(x))return "copula"
 if(/^(?:it|he|she|me|we|you|they|i|us|them)$/.test(x))return "pronoun"
 if(/^(?:the|an?|my|our|your|this|that|some|his|her|their|each|those|these)$/.test(x))return "det"
 if(plural(x))return "plural"
 if(x.endsWith("ing"))return "ing"
 if(x.endsWith("ed"))return "ed"
 return "stem"
}
function context(x:string[],i:number,j:number,move:string){
 const l=x[i-1]??"",r=x[j]??""
 return {left:fold(l),right:fold(r),leftType:tag(l),rightType:tag(r),move,
    position:i===0?"first":tag(r)==="mark"||!r?"end":"inside",
    clause:x.includes("?")?"question":"remark",
    onset:/^[aeiou]/i.test(r)?"vowel":"other"}
}
type Feature=keyof ReturnType<typeof context>
const general:Record<Feature,number>={left:2,right:1.5,leftType:2.4,rightType:1.6,move:.8,position:.9,clause:.55,onset:.08}
export function examples(input:string){
 const lines:string[]=[]
 for(const m of input.matchAll(/(?:^|[\s,:])["“'‘]([^\n"“”]{3,200}?)["”'’](?=[,.;!? ]|$)/gu))lines.push(m[1])
 const x=input.match(/(?:^|[.!?,]\s*)(?:no[, ]+|please |you (?:could|should) |i would |i'd |try |instead[, ]+)*(?:say|ask|write|use|make it|try|it should (?:be|read)|i meant|a better (?:way|answer|question) is|more naturally)[,: ]+([^.!?]{3,160}[.!?]?)/i)
 if(x)lines.push(x[1].replace(/^["'“]|["'”]$/g,""))
 if(!lines.length&&/^(?:no|actually|rather|i mean|correction|almost|more precisely|not quite)\b/i.test(input))
    lines.push(input.replace(/^[^,.:!]+[,.:!]\s*/,"").split(/(?<=[.!?])\s/)[0])
 return lines.map(s=>s.trim()).filter(Boolean)
}
export type Revision={record:Sparse,model:string,before:string,after:string}
function change(lex:Lexicon,original:string,model:string,move:string):Revision|undefined{
 const x=tokens(original),y=tokens(model)
 const a=bare(original),b=bare(model)
 if(Math.min(a.length,b.length)<2||Math.max(a.length,b.length)>42)return
 let i=0,z=0
 while(i<a.length&&i<b.length&&fold(a[i])===fold(b[i]))i++
 while(z+i<a.length&&z+i<b.length&&fold(a.at(-z-1)!)===fold(b.at(-z-1)!))z++
 if(i+z<2||i+z<Math.min(a.length,b.length)*.55)return
 const src=a.slice(i,a.length-z),dst=b.slice(i,b.length-z)
 if(!src.length&&i>0&&i===a.length)return
 if((!src.length&&!dst.length)||src.length>5||dst.length>8)return
 if([...src,...dst].some(t=>/[“”,:]/u.test(t)||/^(?:not|never|n't|no|yes|neither|nor|nobody|nothing|don't|isn't|wasn't|can't)$/i.test(t)))return
 const f=context(x,i,i+src.length,move)
 const closed=new Set(lex.m.surface!.closed)
 const structural=[...src,...dst].every(t=>closed.has(fold(t)))
 const sameHead=src.length===1&&dst.length===1&&fold(src[0]).slice(0,3)===fold(dst[0]).slice(0,3)
 // Open content needs exact lexical neighbors. A transferable structural
 // edit can bind the same grammatical position with a new topic.
 if(!structural&&!sameHead&&(!i||!z))return
 const before=join(src),after=join(dst)
 const record=project(lex,{kind:K.Edit,a:before,b:after,v:structural?"syntax":"word",scope:move})
 const ref=hash(fold(before))
 for(const [k,v] of Object.entries(f))record.push(field(k+"/"+v),ref,general[k as Feature])
 record.push(field("prior"),ref,structural?-5.4:sameHead?-6.1:-9.2)
 if(!src.length)record.push(field("left/"+f.left),ref,1.3)
 if(/^(?:a|an)$/i.test(after))record.push(field("onset/"+f.onset),ref,1.3)
 return {record,model:join(y),before,after}
}
export function correction(lex:Lexicon,state:Work,input:string){
 const last=state.focus.experience?.past.at(-1)
 if(!last||!lex.m.dialogue!.edits)return
 for(const example of examples(input)){
   for(const s of new Set([last.reply,...last.reply.split(/(?<=[.?!]) +/)])){
       const edit=change(lex,s,example,last.move)
     if(edit)return edit
   }
 }
}
export type Arc={word:string,delta:number,span:number,emit:string[],feature:string,block?:number}
type Learned={m:Meaning,r:Sparse,index:number,match:string[],emit:string[]}
const arc=(words:string[],i:number,span:number,emit:string[],delta:number,feature:string,block?:number):Arc=>
 ({word:emit[0]??words[i+span],span,emit,delta,feature,block})
function editArc(e:Learned,words:string[],i:number,move:string,gain:number){
 const {match,r,m,index}=e
 const j=i+match.length
 if(j>=words.length||!match.every((w,k)=>w===fold(words[i+k])))return
 const f=context(words,i,j,move)
 const active=new Set([field("prior"),...Object.entries(f).map(([a,b])=>field(a+"/"+b))])
 const ref=hash(fold(m.a))
 let v=0,base=false,support=0
 for(let k=3;k<r.length;k+=3){
   if(r[k+1]!==ref||!active.has(r[k]))continue
   if(r[k]===field("prior"))base=r[k+2]<0
   else if(r[k+2]>0)support++
   v+=r[k+2]
 }
 if(!base||support<3||v<.36)return
 const anchored=(key:Feature)=>r.some((w,k)=>k%3===0&&w===field(key+"/"+f[key])&&r[k+2]>0)
 if(!match.length&&(!anchored("left")||!anchored("rightType")))return
 if(/^(?:a|an)$/i.test(m.b)&&!anchored("onset"))return
 if(m.v==="word"&&(!anchored("left")||!anchored("right")))return
 if(!match.length&&(!e.emit.length||tag(words[i])==="mark"||fold(e.emit[0])===fold(words[i])))return
 if(m.v==="syntax"&&match.length===1&&tag(match[0])==="copula"&&
    !r.some((w,k)=>k%3===0&&w===field("leftType/"+f.leftType)&&r[k+2]>0))return
 const target=e.emit.slice()
 if(target.length&&!i)target[0]=target[0].replace(/^\p{Ll}/u,c=>c.toUpperCase())
 if(target[0]===words[i])return
 return arc(words,i,match.length,target,gain*(2.7+Math.min(2,v)),"learned "+m.v+" edit",index)
}
const accent=0x72f00000
const matches=(sentence:string[],index:number,phrase:string[])=>phrase.every((v,i)=>index+i<sentence.length&&fold(sentence[i+index])===fold(v))
function styleRows(blocks:Sparse[]){
 const a=new Map<number,number>()
 for(const r of blocks)if(r[1]===K.Link)for(let j=3;j<r.length;j+=3)if(r[j]===accent)a.set(r[j+1],(a.get(r[j+1])??0)+r[j+2])
 return a
}
// Only signed counts of construction use, in shared and construction-specific
// channels, survive. Both sides can prevail after contrary demonstrations.
export function acquireStyle(lex:Lexicon,input:string){
 const m=lex.m.surface
 if(!m||!lex.m.dialogue!.links||/["“”]|\b(?:tell|ask|write|reply|respond|say)(?: me)?[: ]|(?:^|[ ,])'|(?:^|[ ,])(?:say|write|repeat|spell|instead) /i.test(input))return
 const s=tokens(input),r=[0,K.Link,1]
 for(let i=0;i<s.length;i++)for(const p of m.paths){
   if(!matches(s,i,p.from))continue
   if(p.direction<0&&/^I'd$/i.test(s[i])&&/ed$|^(?:seen|been|had|made|read|done|gone)$/i.test(s[i+1]??""))continue
   r.push(accent,1+p.bank,-p.direction,accent,0,-p.direction)
   i+=p.from.length-1
   break
 }
 return r.length>3?r:undefined
}
export function surface(lex:Lexicon,blocks:Sparse[]){
 const w=lex.m.dialogue!,m=lex.m.surface!
 const style=styleRows(blocks)
 const edits:Learned[]=[]
 if(w.edits)for(let i=blocks.length-1;i>=0;i--){
    const r=blocks[i]
    if(r[1]!==K.Edit)continue
    const t=unpack(lex,r)
    if(tokens(t.a).length>5||tokens(t.b).length>8||!t.a&&!t.b)continue
    edits.push({m:t,r,index:i,match:tokens(fold(t.a)),emit:tokens(t.b)})
 }
 return (p:Plan,words:string[],i:number)=>{
   const result:Arc[]=[]
   if(!m||words[i]==="∎"||p.move==="rehearse edit")return result
   const src=fold(words[i]),subject=words[i-1]??""
   if(w.morphology&&p.fact?.form&&i>0&&m.forms.includes(src)&&
     !/^(?:what|who|where|why|how|when|that|which|there|here|it|this)$/i.test(subject)&&
     i<8&&(!words.slice(0,i).some(t=>m.forms.includes(fold(t))))){
     const learned=fold(p.fact.form)
     const past=learned==="was"||learned==="were"
     const many=/^(?:you|they|we)$/i.test(subject)||learned==="were"||learned==="are"||
       (plural(subject)&&!/^[A-Z]/.test(subject)&&learned!=="was")
     const input=new Set(["bias","draft:"+src,"heard:"+learned,past?"past":"present",many?"group":"single",fold(subject)==="i"?"self":"other"].map(unit))
     const v=new Map<number,number>()
     for(const [a,b,c] of m.edges)if(input.has(a))v.set(b,(v.get(b)??0)+c)
     for(const word of m.forms)if(src!==word){
       const delta=((v.get(unit(word))??0)-(v.get(unit(src))??0))*w.morphology
       result.push(arc(words,i,1,[word],delta,"inflection"))
     }
   }
   // A shared register can carry over to pairs which have never
   // occurred in an exchange. The local count can override it.
   if(w.links&&/^[A-Za-z]/.test(words[i])&&!/[“”]/.test(p.text)&&!p.move.includes("edit")){
     for(const path of m.paths){
       if(!matches(words,i,path.from))continue
       const prev=words[i-1]??"",next=words[i+path.from.length]??""
       if(/^(?:been|done|happened|gone|made|got|changed|caused|left)$/i.test(next))continue
       if(!/^[a-z]/i.test(next)||/^(?:not|never|rather|better)$/i.test(next))continue
       if(path.direction<0&&/^I'd$/i.test(words[i])&&/ed$|^(?:seen|been|had|made|read|done|gone)$/i.test(next))continue
       if(path.from.length>1&&/^(?:have|would)$/i.test(path.from[1])&&/^(?:a|the|no|some|an|to|your|my|our|any)$/i.test(next))continue
       if(path.from.length>1&&/not/i.test(path.from[1])&&(!prev||/^(?:there|that|it|who)$/i.test(prev)))continue
       const shared=Math.tanh((style.get(0)??0)/9),local=Math.tanh((style.get(1+path.bank)??0)/2)
       const strength=path.direction*(1.1*shared+1.25*local)
       const target=path.to.slice()
       if(/^[A-Z]/.test(words[i]))target[0]=target[0][0].toUpperCase()+target[0].slice(1)
       result.push(arc(words,i,path.from.length,target,w.links*strength-.83,"learned register"))
     }
   }
   const best=result.filter(a=>a.feature==="inflection").reduce<Arc|undefined>((x,y)=>y.delta>(x?.delta??0)?y:x,undefined)
   const candidates=best&&edits.length?[...words.slice(0,i),best.word,...words.slice(i+1)]:words
   for(const e of edits){
     const a=editArc(e,candidates,i,p.move,w.edits)
     if(a){a.delta+=best?.delta??0;result.push(a);break}
   }
   return result
 }
}
