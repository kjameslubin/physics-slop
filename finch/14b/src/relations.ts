import {physical,relationOf,denial} from "./space"
import type {Lexicon} from "./encode"
import {Meaning,Binding,Kind as K,Focus,Sparse} from "./plastic"
import {fold} from "./types"
import {Plan,cap,clean} from "./realize"
import {clause,key,render,explain,resolve,root,dot,content} from "./syntax"

// A conditional connection joins one or two typed edges. Induce the binding
// indices by aligning the arguments in the teacher's explanation. Fixed
// labels are kept for things like "a musical instrument" and "blue".
const slots=["α","β","γ","δ"]
const object=(p:Meaning)=>p.kind===K.Action?p.b.replace(/^(?:to|for|from|with|about|at|on|after) /i,""):p.b
// Keep a participant separate from an item. The direction of a learned
// consequence comes solely from the speaker's example.
export function participants(p:Meaning){
 if(p.kind!==K.Action||!/^(?:give|send|show|tell|offer|sell|lend|read|hand|award|teach|bring|deliver|pass|promise|pay|mail|throw|write|grant|return|leave|buy|assign|post|take|owe)$/.test(p.v))return
 const to=p.b.match(/^(.+?) (?:to|for) (.+)$/i)
 if(to&&!/^(?:to |from )/i.test(to[1]))return {person:to[2],item:to[1]}
 const who=p.b.match(/^([A-Z][a-z'-]*|me|us|them|him|her|you|my \w+|the \w+) ((?:my |her |his |our |your |their |an? |the |some |that |this |it$|these |those ).*)$/)
 if(who&&!/^(?:to|for) /i.test(who[2]))return {person:who[1],item:who[2]}
}
const fields=(p:Meaning)=>{
 const roles=participants(p)
 return roles?[p.a,roles.item,roles.person]:[p.a,object(p)]
}
const negative=(p:Meaning)=>/not|n't|never/.test(p.extra??"")||p.kind===K.Exclusion
function signature(p:Meaning){
 return p.kind===K.Location?p.v:p.kind===K.Action?(negative(p)?"!":"")+p.v+(object(p)!==p.b?" "+p.b.split(" ")[0]:""):p.kind===K.Exclusion?"!is":p.kind===K.Category?"member":"is"
}
function projection(p:Meaning,arg:(x:string)=>string){
 const [actor,...objects]=fields(p)
 return [arg(actor),signature(p),...objects.map(arg)].join(" ∣ ")
}
function relation(s:string){
 const value=s.replace(/ ∣\s*!\s*/g," ∣ !").split(" ∣ ")
 if(value.length<3||value.length>4||value.some(t=>!t))return
 return value
}
export function induction(text:string):Meaning|undefined{
 const m=clean(text).match(/^(?:if|when|whenever|suppose) (.+?)(?:, ?(?:then |that means |it follows that )?| then )(.+)$/i)
 if(!m)return
 const actor=m[1].match(/^([A-Z][a-z'-]+)\b/)?.[1]||"X"
 const parse=(s:string)=>{
    const normalized=s.replace(/^(?:someone|somebody|something|anyone|anybody|anything|a person|one person|a visitor|an individual) /i,"X ").replace(/^(?:it|they|he|she|that person|this person|the person) /i,()=>actor+" ")
    return clause(normalized.replace(/^A (?=[a-z'-]+(?:s|ed) [A-Z])/, "Variable "),{})
 }
 const premises=m[1].split(/ and /i).map(parse),last=parse(m[2])
 return joinPremises(premises,last)
}
export function joinPremises(premises:(Meaning|undefined)[],last:Meaning|undefined,example=false){
 if(!last||!last.b||premises.length>2||!premises[0]||premises.some(p=>!p?.b))return
 const first=premises[0],second=premises[1]
 const things=[...premises.flatMap(p=>fields(p!)),...fields(last)]
 const ids=new Map<string,string>()
 for(const x of things){
   const k=key(x)
   if((example||/^(?:[A-Z][\p{L}'-]*|someone|somebody|something|anyone|anybody|anything|it|they)$/u.test(x))&&!ids.has(k)&&things.filter(t=>key(t)===k).length>1&&ids.size<slots.length)ids.set(k,slots[ids.size])
 }
 if(example&&ids.size!==3)return
 if(!example&&ids.size)for(const s of premises.flatMap(t=>fields(t!))){
   if(/^[A-Z][a-z]*$/.test(s)&&!ids.has(key(s))&&ids.size<slots.length)ids.set(key(s),slots[ids.size])
 }
 if(!ids.size||!fields(last).some(x=>ids.has(key(x))))return
 const replace=(s:string)=>ids.get(key(s))??(/^[A-Z][a-z]+$/.test(s)?s:fold(s))
 const a=projection(first,replace),extra=second?projection(second,replace):undefined,b=projection(last,replace)
 if(a===b||extra===b||!slots.some(x=>a.includes(x)&&(!extra||extra.includes(x))))return
 return {kind:K.Implication,a,v:"implies",b,extra}
}
// Each occurrence of a variable has one row. Each column identifies a
// shared channel. A new lesson can route arguments to either output slot.
// A missing route on an edited block suppresses this derivation.
const route=0x75000000
const axis=(n:number,j:number)=>route+(j===2?6+n:n*2+j)
const address=[0,2,3]
export function writeRoutes(p:Meaning,r:Sparse){
 for(const [n,t] of [p.a,p.extra,p.b].entries()){
   const sides=t?relation(t):undefined
   if(!sides)continue
   for(const j of [0,1,2]){
      const i=slots.indexOf(sides[address[j]])
      if(i>=0)r.push(axis(n,j),i,1)
   }
 }
}
function connected(p:Binding,blocks:Sparse[]){
 const r=blocks[p.index]
 if(!r||!r.some((n,j)=>j%3===0&&n>=route&&n<route+9))return p
 const a=relation(p.a),c=p.extra?relation(p.extra):undefined,b=relation(p.b)
 if(!a||!b)return
 for(const [n,t] of [a,c,b].entries()){
   if(!t)continue
   for(const j of [0,1,2]){
      if(!slots.includes(t[address[j]]))continue
      let best=0,index=-1
      for(let k=0;k<r.length;k+=3)if(r[k]===axis(n,j)&&r[k+2]>best){
         best=r[k+2];index=r[k+1]
      }
      if(!slots[index])return
      t[address[j]]=slots[index]
   }
 }
 return {...p,a:a.join(" ∣ "),extra:c?.join(" ∣ "),b:b.join(" ∣ ")}
}
export function explained(s:string):Meaning|undefined{
 const m=clean(s).replace(/^(?:yes|right|exactly|good|no|actually|correct)[, ]+/i,"").match(/^(.+?) (?:because|since) (.+?) (?:and|as well as) (.+)$/i)
 if(!m)return
 const [c,a,b]=m.slice(1).map(x=>clause(x,{}))
 if(!c||!a||!b||[a,b,c].some(x=>!x.b||/\b(?:he|she|they|it|them|we|you|i|me|her|him)\b/i.test(x.a+" "+x.b)))return
 if(![a,b].every(x=>fields(x).some(v=>fields(c).some(y=>key(y)===key(v)))))return
 return joinPremises([a,b],c,true)
}
// A repeated argument may have been a constant in each of two separate
// lessons. Lift only the shared position that varies in lockstep. Rebuild
// this transient map on each read so deletion removes its support.
function generalize(rules:Binding[],minimum:number){
 const evidence=new Map<string,{items:Set<string>,p:Binding}>()
 for(const p of rules){
    if(p.extra)continue
    const a=relation(p.a),b=relation(p.b)
    if(!a||!b||a.length!==3||b.length!==3||a[1]===b[1]||a[1].startsWith("!")||b[1].startsWith("!"))continue
    if(!slots.includes(a[0])||a[0]!==b[0]||slots.includes(a[2])||key(a[2])!==key(b[2]))continue
    const id=a[1]+"/"+b[1]
    const support=evidence.get(id)??{items:new Set<string>(),p}
    support.items.add(key(a[2]));evidence.set(id,support)
 }
 const out:Binding[]=[]
 for(const [id,{items,p}] of evidence){
    if(items.size<Math.max(2,minimum))continue
    const [v,w]=id.split("/")
    out.push({...p,a:"α ∣ "+v+" ∣ β",b:"α ∣ "+w+" ∣ β",scope:"analogy",confidence:items.size})
 }
 return out
}
type Edge={p:Binding,path:Set<number>,latest:number,parents:Edge[]}
function align(p:Meaning,t:string[],prior:Map<string,string>){
 if(signature(p)!==t[1]||!p.b)return
 const map=new Map(prior)
 const values=fields(p)
 if(values.length!==t.length-1)return
 for(const [i,s] of values.entries()){
    const x=t[address[i]],v=map.get(x)
    if(!slots.includes(x)){if(key(x)!==key(s))return;continue}
    if(v&&key(v)!==key(s))return
    map.set(x,s)
 }
 return map
}
function read([l,v,r,recipient]:string[],vars:Map<string,string>){
 const a=vars.get(l)??l,b=vars.get(r)??r
 const kind=v==="member"?K.Category:v==="!is"?K.Exclusion:v==="is"?/^(an?|the) /.test(b)?K.Category:K.Property:/^(in|at|on|under|near|beside|inside|above|below|behind|outside|by)$/.test(v)?K.Location:K.Action
 const [verb,prep]=v.replace(/^!/,"").split(" ")
 return {kind,a,v:verb==="member"?"is":verb,b:recipient?(vars.get(recipient)??recipient)+" "+b:prep?prep+" "+b:b,extra:v.startsWith("!")&&kind===K.Action?"does not":undefined}
}
export function showRule(p:Meaning){
 const labels=new Map(slots.map((x,i)=>[x,["A","B","C","D"][i]]))
 const show=(s:string)=>{const r=relation(s);return r?render(read(r,labels)):s}
 return "If "+show(p.a)+(p.extra?" and "+show(p.extra):"")+", then "+show(p.b)
}
// Sparse joins propagate until support is stable. A derivation cannot
// pass through the same conditional twice or outweigh a direct observation.
export function infer(links:Binding[],lex:Lexicon,blocks:Sparse[],start:number,input:string,budget=32768){
 const rules=links.filter(p=>p.kind===K.Implication).map(t=>connected(t,blocks)).filter((x):x is Binding=>!!x)
 if(!rules.length)return []
 rules.push(...generalize(rules,lex.m.dialogue!.examples))
 const context=links.filter(p=>p.index>=start&&p.kind!==K.Implication).map(p=>p.a+" "+p.b).concat(input).map(key).join(" ")
 const anchored=(s:string)=>(" "+context+" ").includes(" "+key(s)+" ")
 const known=new Set<string>(),edges:Edge[]=[]
 const slot=(p:Meaning)=>p.kind===K.Location?relationOf(lex,p.v):signature(p)
 const id=(p:Meaning)=>[slot(p).replace(/^!/,"").replace(/^member$/,"is"),...fields(p).map(key)].join("/")
 for(const p of links){const neg=denial(p);if(neg)known.add(id(neg))}
 const type=new Map<string,number>()
 const locality=(s:string)=>{
    if(!type.has(s))type.set(s,physical(lex,s,links))
    return type.get(s)!
 }
 for(const p of links)if([K.Action,K.Category,K.Property,K.Location,K.Exclusion].includes(p.kind)&&p.b&&!known.has(id(p))){
    edges.push({p,path:new Set(),latest:p.index,parents:[]});known.add(id(p))
 }
 const direct=new Set(known),best=new Map<string,Edge>(),rejected=new Set<Edge>()
 const finish=()=>{
    const valid=new Map<Edge,boolean>()
    const accepted=(e:Edge):boolean=>{
       if(!valid.has(e))valid.set(e,!rejected.has(e)&&e.parents.every(accepted))
       return valid.get(e)!
    }
    return edges.filter(e=>e.parents.length&&accepted(e)).map(e=>e.p)
 }
 for(let i=0;i<rules.length;i++){
   const n=edges.length
   const index=new Map<string,Edge[]>()
   for(const e of edges){
      const k=slot(e.p)
      if(!index.has(k))index.set(k,[])
      index.get(k)!.push(e)
   }
   for(const rule of rules){
     const a=relation(rule.a),b=relation(rule.b),c=rule.extra?relation(rule.extra):undefined
     if(!a||!b||rule.extra&&!c)continue
     // A definite reference from a past conversation can be reactivated by
     // naming the referent. A generic learned mapping has no such constant.
     const requiresContext=rule.index<start&&/^the /i.test(b[2])&&/^the /i.test(a[2])&&key(b[2])!==key(a[2])&&!anchored(b[2])&&!c
     a[1]=relationOf(lex,a[1])
     if(c)c[1]=relationOf(lex,c[1])
     for(const e of index.get(a[1])??[]){
       if(--budget<0)return finish()
       if(e.path.has(rule.index)||rejected.has(e)||requiresContext&&e.latest>=start)continue
       const x=align(e.p.kind===K.Location?{...e.p,v:slot(e.p)}:e.p,a,new Map())
       if(!x)continue
       for(const f of c?index.get(c[1])??[]:[undefined]){
         if(--budget<0)return finish()
         if(f&&(f.path.has(rule.index)||rejected.has(f)))continue
         const map=f&&c?align(f.p.kind===K.Location?{...f.p,v:slot(f.p)}:f.p,c,x):x
         if(!map)continue
         const m=read(b,map)
         if(m.kind===K.Location&&f){
           const middle=[e.p.a,e.p.b].find(t=>[f.p.a,f.p.b].some(x=>key(x)===key(t)))
           if(!middle||locality(middle)<=0||locality(m.b)<=0)continue
           if(relationOf(lex,m.v)==="by"&&locality(middle)<lex.m.dialogue!.adjacency)continue
           const surface=[e.p,f.p].find(x=>key(x.b)===key(m.b)&&slot(x)===relationOf(lex,m.v))
           if(surface)m.v=surface.v
         }
         if(direct.has(id(m))||key(m.a)===key(m.b)||slots.includes(m.a)||slots.includes(m.b))continue
         const previous=best.get(id(m))
         const latest=Math.max(e.latest,f?.latest??-1)
         if(previous){
            if(previous.latest>latest||previous.latest===latest&&previous.p.index>=rule.index)continue
            rejected.add(previous)
         }
         const why=render(e.p)+(f?" and "+render(f.p):"")
         const p={...m,scope:"inferred",index:rule.index,confidence:.9*Math.min(1,e.p.confidence+.5,(f?.p.confidence??1)+.5),why}
         const edge={p,latest,parents:f?[e,f]:[e],path:new Set([...e.path,...(f?.path??[]),rule.index])}
         edges.push(edge);best.set(id(p),edge)
       }
     }
   }
   if(edges.length===n)break
 }
 return finish()
}
export function causeDetail(p:Binding,old:Focus){
 if(p.kind===K.View||!p.why||/ and /i.test(p.why)||p.scope==="result"||p.scope==="purpose")return
 // Plural stimuli and singular participants compete for the reference.
 const obj=p.b.replace(/^(?:very |really )?(?:afraid of |scared of |worried about |interested in |keen on |crazy about )/i,"")
 const plural=/[^s]s$/i.test(obj)&&!(/[^s]s$/i.test(p.a))
 const subject=/^they /i.test(p.why)&&plural||/^it /i.test(p.why)&&/\b(him|her|them|me|us)\b/i.test(p.why)?obj:p.a
 const text=p.why.replace(/\b(?:him|her|them)$/i,x=>subject!==p.a?p.a:x)
 const m=clause(text,{...old,topic:subject,who:p.a})
 if(!m||key(m.a)===key(m.b))return
 return {...m,index:p.index,confidence:p.confidence}
}
export function related(q:string,focus:Focus,links:Binding[],subject:string){
 const candidates:Plan[]= []
 const s=fold(q),known=key(subject)
 const inverse=q.match(/^(?:who|what|which \w+) (\w+) (.+)$/i)
 for(const p of links){
   const same=key(p.a)===known,agent=resolve(p.a,focus)
   const add=(text:string,score:number)=>candidates.push({text,move:"argument match",score,fact:p})
   if(same&&[K.Category,K.Exclusion,K.Property].includes(p.kind)){
      const relevant=dot(q,p.b)
      if(relevant>0&&/^(?:what|who|how|which)\b/.test(s))add(explain(p),10+relevant)
      if(/^(?:what|who) (?:does|do|did).*(?:enjoy|like|love)/i.test(q)&&/^(?:interested in|crazy about|keen on|fond of)/i.test(p.b))add(explain(p),11)
   }
   if(p.kind!==K.Action)continue
   if(inverse&&root(inverse[1])===p.v&&key(resolve(inverse[2],focus))===key(p.b))add(explain(p),12)
   if(!same)continue
   const v=content(q),obj=content(p.b)
   const verbal=v.includes(p.v)
   if(/^(who|what|which|where|how|when)\b/.test(s)&&verbal)add(explain(p,agent),10+dot(q,p.b))
   if(/^(?:does|did|do|can|will)\b/.test(s)&&fold(q).split(" ").slice(1).join(" ").startsWith(fold(agent)+" ")&&verbal&&obj.length){
      const surplus=v.filter(x=>x!==p.v&&!content(agent).includes(x))
      if(surplus.length&&surplus.every(x=>obj.includes(x)))add((negative(p)?"No. ":"Yes. ") +explain(p),12)
   }
 }
 return candidates
}
