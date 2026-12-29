import {physical,relationOf,denial} from "./space"
import type {Lexicon} from "./encode"
import {Meaning,Binding,Kind as K,Focus} from "./plastic"
import {fold} from "./types"
import {Plan,cap,clean} from "./realize"
import {clause,key,render,explain,resolve,root,dot,content} from "./syntax"

// A conditional connection joins one or two typed edges. Induce the binding
// indices by aligning the arguments in the teacher's explanation. Fixed
// labels are kept for things like "a musical instrument" and "blue".
const slots=["α","β","γ","δ"]
const object=(p:Meaning)=>p.kind===K.Action?p.b.replace(/^(?:to|for|from|with|about|at|on|after) /i,""):p.b
const fields=(p:Meaning)=>[p.a,object(p)]
const negative=(p:Meaning)=>/not|n't|never/.test(p.extra??"")||p.kind===K.Exclusion
function signature(p:Meaning){
 return p.kind===K.Location?p.v:p.kind===K.Action?(negative(p)?"!":"")+p.v+(object(p)!==p.b?" "+p.b.split(" ")[0]:""):p.kind===K.Exclusion?"!is":"is"
}
function projection(p:Meaning,arg:(x:string)=>string){
 return [arg(p.a),signature(p),arg(object(p))].join(" ∣ ")
}
function relation(s:string){
 const value=s.split(" ∣ ")
 if(value.length!==3||value.some(t=>!t))return
 return value
}
export function induction(text:string):Meaning|undefined{
 const m=clean(text).match(/^(?:if|when|whenever|suppose) (.+?)(?:, ?(?:then |that means |it follows that )?| then )(.+)$/i)
 if(!m)return
 const parse=(s:string)=>clause(s.replace(/^(?:someone|somebody|something|anyone|anybody|anything|it|they|that person) /i,"X "),{})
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
 if(!ids.size||!fields(last).some(x=>ids.has(key(x))))return
 const replace=(s:string)=>ids.get(key(s))??fold(s)
 const a=projection(first,replace),extra=second?projection(second,replace):undefined,b=projection(last,replace)
 if(a===b||extra===b||!slots.some(x=>a.includes(x)&&(!extra||extra.includes(x))))return
 return {kind:K.Implication,a,v:"implies",b,extra}
}
type Edge={p:Binding,path:Set<number>}
function align(p:Meaning,t:string[],prior:Map<string,string>){
 if(signature(p)!==t[1]||!p.b)return
 const map=new Map(prior)
 for(const [i,s] of fields(p).entries()){
    const x=t[2*i],v=map.get(x)
    if(!slots.includes(x)){if(key(x)!==key(s))return;continue}
    if(v&&key(v)!==key(s))return
    map.set(x,s)
 }
 return map
}
function read([l,v,r]:string[],vars:Map<string,string>){
 const a=vars.get(l)??l,b=vars.get(r)??r
 const kind=v==="!is"?K.Exclusion:v==="is"?/^(an?|the) /.test(b)?K.Category:K.Property:/^(in|at|on|under|near|beside|inside|above|below|behind|outside|by)$/.test(v)?K.Location:K.Action
 const [verb,prep]=v.replace(/^!/,"").split(" ")
 return {kind,a,v:verb,b:prep?prep+" "+b:b,extra:v.startsWith("!")&&kind===K.Action?"does not":undefined}
}
export function showRule(p:Meaning){
 const labels=new Map(slots.map((x,i)=>[x,["A","B","C","D"][i]]))
 const show=(s:string)=>{const r=relation(s);return r?render(read(r,labels)):s}
 return "If "+show(p.a)+(p.extra?" and "+show(p.extra):"")+", then "+show(p.b)
}
// Sparse joins propagate until support is stable. A derivation cannot
// pass through the same conditional twice or outweigh a direct observation.
export function infer(links:Binding[],lex:Lexicon,budget=4096){
 const rules=links.filter(p=>p.kind===K.Implication)
 if(!rules.length)return []
 const known=new Set<string>(),edges:Edge[]=[],out:Binding[]=[]
 const slot=(p:Meaning)=>p.kind===K.Location?relationOf(lex,p.v):signature(p)
 const id=(p:Meaning)=>[key(p.a),slot(p).replace(/^!/,""),key(p.b)].join("/")
 for(const p of links){const neg=denial(p);if(neg)known.add(id(neg))}
 const type=new Map<string,number>()
 const locality=(s:string)=>{
    if(!type.has(s))type.set(s,physical(lex,s,links))
    return type.get(s)!
 }
 for(const p of links)if([K.Action,K.Category,K.Property,K.Location,K.Exclusion].includes(p.kind)&&p.b&&!known.has(id(p))){
    edges.push({p,path:new Set()});known.add(id(p))
 }
 for(let i=0;i<rules.length;i++){
   const n=out.length
   const index=new Map<string,Edge[]>()
   for(const e of edges){
      const k=slot(e.p)
      if(!index.has(k))index.set(k,[])
      index.get(k)!.push(e)
   }
   for(const rule of rules){
     const a=relation(rule.a),b=relation(rule.b),c=rule.extra?relation(rule.extra):undefined
     if(!a||!b||rule.extra&&!c)continue
     a[1]=relationOf(lex,a[1])
     if(c)c[1]=relationOf(lex,c[1])
     for(const e of index.get(a[1])??[]){
       if(--budget<0)return out
       if(e.path.has(rule.index))continue
       const x=align(e.p.kind===K.Location?{...e.p,v:slot(e.p)}:e.p,a,new Map())
       if(!x)continue
       for(const f of c?index.get(c[1])??[]:[undefined]){
         if(--budget<0)return out
         if(f?.path.has(rule.index))continue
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
         if(known.has(id(m))||key(m.a)===key(m.b)||slots.includes(m.a)||slots.includes(m.b))continue
         const why=render(e.p)+(f?" and "+render(f.p):"")
         const p={...m,scope:"inferred",index:rule.index,confidence:.9*Math.min(1,e.p.confidence+.5,(f?.p.confidence??1)+.5),why}
         out.push(p);known.add(id(p))
         edges.push({p,path:new Set([...e.path,...(f?.path??[]),rule.index])})
       }
     }
   }
   if(out.length===n)break
 }
 return out
}
export function causeDetail(p:Binding,old:Focus){
 if(!p.why||p.scope==="result"||p.scope==="purpose")return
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
