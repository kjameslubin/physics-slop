import {Binding,Focus,hash,Kind as K,Meaning,Sparse} from "./plastic"
import {clean,cap,Plan} from "./realize"
import {fold,tokens} from "./types"
import {bare,content,key,root,explain,resolve,namedSubject,dot} from "./syntax"

// Numerical read head. The outcome of a previous selection is the sole
// teaching target. Only the cue and its preferred ordinal features enter
// the update. Event names, participants and answers are not copied.
const axis=0x72000000
const remove=(t:string)=>clean(t.replace(/ (?:at first|earlier|first|second|last|next|later|now|already|currently|too|as well|instead|today|yesterday|most recently)$/i,""))
const answerKey=(p:Meaning)=>key(remove(p.b))
const agent=(x:string,f:Focus)=>/^(?:I|we|you|me)$/i.test(x)?"you":resolve(x,f)
const names=["first","last","previous","second"]
const positions=(i:number,n:number)=>[+(i===0),+(i===n-1),+(i===n-2),+(i===1)]
type Candidate={x:number[],surface:string}
export type Trial={keys:string[],choices:Candidate[],picked:number}
const unique=(a:string[])=>[...new Set(a)]
const reserved=new Set("did do does a an the at to my his her about by for of thing us it I he who that have has object time now earlier later before previously last latest recent most first original initially beginning end start second yesterday today final finally initially originally before previous earliest next ever then one next currently again recently".toLowerCase().split(" ").map(root))
function order(s:string){
 return [/\b(?:first|earliest|initially|originally|original|beginning|start)\b/i,/\b(?:last|latest|recent|most recently|now|currently|final|finally|end)\b/i,/\b(?:previous|previously|earlier|before|prior|used to)\b/i,/\bsecond\b/i].map((re,i)=>+re.test(s)*(i===2&&/^(first|original)/i.test(s)?0:1))
}
function competed(list:Binding[],q:string,residue:string,f:Focus,blocks:Sparse[],w:Record<string,number>){
 const keys=unique(content(residue).filter(k=>!reserved.has(k)))
 const gain=order(q).map(x=>x*w.ordinal)
 const candidates:Binding[]=[]
 const seen=new Set<string>()
 for(const p of [...list].sort((a,b)=>a.index-b.index)){
    const k=answerKey(p)
    if(!k||seen.has(k))continue
    seen.add(k);candidates.push(p)
 }
 const overrides=new Map<number,number[]>()
 for(const b of blocks)if(b[1]===K.Credit){
   const activity=new Map<number,number[]>()
   for(let i=0;i<b.length;i+=3){
      const j=b[i]-axis
      if(j<0||j>=gain.length)continue
      const id=b[i+1]
      if(!activity.has(id))activity.set(id,[0,0,0,0])
      activity.get(id)![j]=b[i+2]
   }
   for(const [k,v] of activity)overrides.set(k,v)
 }
 for(const cue of keys){
    const layer=overrides.get(hash(cue))
    if(layer)for(let i=0;i<gain.length;i++)gain[i]+=layer[i]*w.feedback
 }
 const choices=candidates.map((p,i)=>({surface:remove(p.b),x:positions(i,candidates.length)}))
 const scores=choices.map(({x},i)=>{
   let evidence=0
   const label=order(candidates[i].b)
   for(let j=0;j<gain.length;j++)evidence+=gain[j]*(x[j]+1.4*label[j])
   const exact=keys.filter(k=>content(candidates[i].b).includes(k)).length
   return evidence+exact*w.explicit+i*w.recency/choices.length+dot(residue,candidates[i].b)*w.reference
 })
 const picked=scores.indexOf(Math.max(...scores))
 if(choices.length>1&&keys.length&&!choices.some(x=>keys.some(k=>content(x.surface).includes(k))))f.trial={keys,choices,picked}
 return {best:candidates[picked],scores,picked,candidates,keys}
}
export function teachChoice(s:string,prior:Trial|undefined):Meaning|undefined{
 if(!prior||s.includes("?")||/^(?:yes|right|exactly|good|correct|thanks|maybe|suppose|imagine|what|which|how|who)\b/i.test(s))return
 if(!/^(?:not |no\b|actually|sorry|wrong|that|it's|it is|you should|I meant|I mean|I was asking|the answer|you (?:could|should)|try again|I said|when I ask|the correct|I wanted)/i.test(s))return
 const matches=prior.choices.map((p,i)=>({p,i,match:dot(s,p.surface)})).filter(a=>a.match>0).sort((a,b)=>b.match-a.match)
 if(!matches.length||matches[0].match===matches[1]?.match)return
 const hit=matches[0]
 const i=hit.i
 const d=hit.p.x.map((v,j)=>v-prior.choices[prior.picked].x[j])
 const chosen=i===0?0:i===prior.choices.length-1?1:i===1?3:i===prior.choices.length-2?2:-1
 if(chosen<0||!d.some(Boolean))return
 return {kind:K.Credit,a:prior.keys.join(" "),v:"favors",b:names[chosen]}
}
export function credit(r:Sparse,m:Meaning){
 for(const k of m.a.split(" "))for(const [j,name] of names.entries())r.push(axis+j,hash(k),name===m.b?1:0)
}
const palette=new Set(("blue orange purple yellow black white green gray grey red brown gold silver scarlet violet pink teal magenta turquoise beige cream maroon indigo navy crimson cyan tan amber lilac dark light pale bright").split(" "))
const colored=(s:string)=>s.split(" ").some(k=>palette.has(fold(k)))
const inverse=(s:string)=>s.match(/^(.+?) than (.+)$/i)
const comparison=(p:Binding)=>p.kind===K.Property&&inverse(p.b)
export function mirror(p:Meaning,prior:Binding[]):Meaning|undefined{
 const m=p.kind===K.Property&&inverse(p.b)
 if(!m)return
 for(const r of prior){
   const other=comparison(r)
   if(!other||key(r.a)!==key(m[2])||key(other[2])!==key(p.a)||fold(m[1])===fold(other[1]))continue
   return {kind:K.Contrast,a:fold(other[1]),v:"reverses",b:fold(m[1])}
 }
}
function opposite(links:Binding[],s:string){
 for(const t of links)if(t.kind===K.Contrast){
    if(key(t.a)===key(s))return t.b
    if(key(t.b)===key(s))return t.a
 }
}
function person(links:Binding[],value:string){
 const link=links.find(t=>t.kind===K.Name&&t.a!=="you"&&key(t.a)===key(value))
 return link?.b??value
}
export function attend(q:string,f:Focus,links:Binding[],all:Binding[],blocks:Sparse[],w:Record<string,number>){
 const plans:Plan[]=[]
 const add=(text:string,move:string,score:number,fact?:Binding)=>plans.push({text,move,score,fact})
 const question=clean(q)
 const role=question.match(/^(?:who|what(?: \w+)?|which(?: \w+)?|where) (?:did|do|does|can|will|would) (.+)$/i)
 if(role&&!/^(?:what|which)(?: \w+)? (?:can|could|should|would) (?:I|we|you) use (?:to|for) /i.test(question)){
    const tail=role[1].split(" ")
    for(let i=1;i<Math.min(tail.length,6);i++){
       const subject=person(links,agent(tail.slice(0,i).join(" "),f))
       const v=root(tail[i]),rest=tail.slice(i+1).join(" ")
       if(!content(subject).length&&subject!=="you")continue
       const applicable=links.filter(p=>p.kind===K.Action&&p.v===v&&key(p.a)===key(subject)&&!!p.b)
       if(!applicable.length||/^(need|want|prefer)$/.test(v)&&subject==="you")continue
       const {best,scores,picked,candidates}=competed(applicable,q,rest,f,blocks,w)
       if(!best)continue
       for(const [j,p] of candidates.entries())add(explain(p),"event attention",w.evidence+(j===picked?2:Math.min(-1,scores[j]-scores[picked]-w.ordinal)),p)
       if(candidates.length>1&&/\b(?:all|both|list|everything)\b/i.test(q))add(candidates.map(p=>explain(p)).join(". "),"enumerate",w.evidence+4,best)
       break
    }
 }
 const props=links.filter(t=>t.kind===K.Property||t.kind===K.Exclusion)
 const attr=question.match(/^(?:which|what) (colou?r|shape|size|material|flavor|texture|age|height|weight) (?:is|was|are|were) (.+)$/i)
 const inverseAttr=question.match(/^(?:which(?: \w+)?|what|who) (?:is|was|are|were) (.+?)(?:, .+)?$/i)
 const polar=question.match(/^(?:is|was|are|were) (.+)$/i)
 if(attr){
    const a=person(links,agent(remove(attr[2]),f))
    const xs=props.filter(p=>key(p.a)===key(a)&&p.kind!==K.Exclusion&&!comparison(p))
    const type=fold(attr[1])
    const relevant=/colou?r/.test(type)?xs.filter(p=>colored(p.b)||links.some(t=>key(t.a)===key(p.b)&&key(t.b)==="color")):xs
    const match=relevant.length?relevant:xs.filter(p=>p.b.split(" ").length<=2)
    const result=competed(match,q,"",f,blocks,w)
    if(result.best)add(explain(result.best),"attribute attention",w.evidence+3,result.best)
 }
 const focus=content(inverseAttr?.[0].split(/ (?:is|was|are|were) /i)[0]??"")
 const comparisons=props.filter(p=>comparison(p))
 const restricted=comparisons.filter(p=>focus.some(k=>content(p.a+" "+p.b).includes(k)))
 const active=restricted.length?restricted:comparisons
 let compared=false
 for(const p of props){
    const comp=comparison(p)
    if(comp){
       const flip=opposite(all,comp[1]),a=key(p.a),b=key(comp[2])
       if(inverseAttr&&active.includes(p)&&!compared){
          const seek=fold(inverseAttr[1]).split(" than ")[0]
          const peer=inverseAttr[1].match(/ than (.+)/i)?.[1]
          if(seek===fold(comp[1])&&(!peer||key(peer)===b)){
             add(explain(p),"ordered comparison",w.evidence+3,p)
             compared=true
          }
          if(flip&&seek===fold(flip)&&(!peer||key(peer)===a)){
             add(cap(namedSubject(bare(comp[2])))+" is "+flip+" than "+namedSubject(p.a),"reverse comparison",w.evidence+2.5,p)
             compared=true
          }
       }
       if(polar){
          const m=polar[1].match(/^(.+?) ([\w-]+) than (.+)$/i)
          if(!m)continue
          const forward=a===key(m[1])&&b===key(m[3]),back=b===key(m[1])&&a===key(m[3])
          const ask=fold(m[2])===fold(comp[1]),opposite=flip&&fold(m[2])===flip
          if((forward||back)&&(ask||opposite))add((forward===ask?"Yes. ":"No. ")+explain(p),"comparison check",w.evidence+4,p)
       }
    }else if(inverseAttr&&key(inverseAttr[1])===key(remove(p.b))&&p.kind===K.Property){
       const newer=props.some(t=>t.index>p.index&&key(t.a)===key(p.a)&&colored(p.b)&&colored(t.b))
       if(!newer&&!plans.some(t=>t.move==="match attribute"))add(explain(p),"match attribute",w.evidence+1,p)
    }
 }
 if(polar){
    for(const p of props){
      if(comparison(p)||p.kind===K.Exclusion||!colored(p.b))continue
      const term=polar[1].split(" ").at(-1)!
      if(!colored(term)||key(polar[1].slice(0,-term.length).trim())!==key(p.a))continue
      const yes=key(remove(p.b))===key(term)
      add((yes?"Yes. ":"I have a different color. ")+explain(p),"test attribute",w.evidence+1,p)
      break
    }
 }
 return plans
}
