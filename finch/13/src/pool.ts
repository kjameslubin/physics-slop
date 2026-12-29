import type {Lexicon} from "./encode"
import {Binding,Kind as K,hash,Work,Sparse,Meaning,project} from "./plastic"
import {fold} from "./types"
import {Plan,cap,clean} from "./realize"
import {root,key,bare,perspective,named} from "./syntax"

// Every entity broadcasts to property units. Querying in reverse
// accumulates a score per entity, independent of clause boundaries.
const lane=0x72a00000
const id=(s:string)=>hash("attribute "+key(s))
const label=(s:string)=>clean(s).replace(/^(?:also|too|both|still|now|very|quite|really|equally|just|usually) /i,"").replace(/ (?:now|too|also|again|as well|instead|this time)$/i,"")
const split=(s:string)=>label(s).split(/\s*(?:,?(?:\s+and\s+|,\s+)|,\s*)/i).map(label).filter(Boolean)
const classOf=(m:Meaning)=>m.kind===K.Category||m.kind===K.Property||m.kind===K.Exclusion
function features(p:Meaning){
 if(classOf(p)){
   const xs=split(p.b)
   return [...xs,...(p.extra?split(p.extra):[])]
 }
 if(p.kind===K.Action&&p.v==="have"&&p.b)return split(p.b)
 return []
}
export function association(m:Meaning,r:Sparse){
 if(!m.a)return
 for(const x of features(m)){
   if(x.length>75)continue
   const neg=m.kind===K.Exclusion||/^not /i.test(x)
   const w=id(x.replace(/^not /i,""))
   r.push(lane,w,neg?-1:1)
   if(m.kind===K.Category&&!neg)r.push(lane+1,w,1)
 }
 if(m.kind===K.Action&&m.v)r.push(lane+2,hash(m.v),/n't|not|never/i.test(m.extra??"")?-1:1)
}
type Edge={word:string,v:number,when:number,from:Binding,basis?:string}
type Item={a:string,loc:number,props:Map<number,Edge>,types:Set<number>,actions:Map<number,Edge>}
const text=(s:string)=>/^(?:you|i|we|my |our |the |his |her |their |your )/i.test(s)?s==="you"?s:perspective(s):named(s)?s:/s$/i.test(s)?s:"the "+s
const list=(a:string[],v="and")=>a.length<3?a.join(" "+v+" "):a.slice(0,-1).join(", ")+", "+v+" "+a.at(-1)
export function predicateRule(input:string){
 const s=clean(input)
 const pattern=s.match(/^(?:if|when|whenever) (?:something|someone|a thing|anyone|a person) (?:is|has) (.+?), (?:then )?(?:it|they|that person|that thing) (isn't|is not|is|are|are not|aren't|cannot be|can't be|must be|must have|has|have) (.+)$/i)
 if(!pattern||pattern[3].length>48||pattern[1].length>55||/[.!?]/.test(pattern[1]+pattern[3]))return
 // The two instructions share a single hidden unit. The sign on
 // its output is learned from the consequent's polarity.
 const sign=/not|n't/i.test(pattern[2])?-1:1
 const parts=split(pattern[1])
 const m:Meaning={kind:K.Condition,a:pattern[1],v:sign<0?"excludes":"supports",b:pattern[3]}
 return {m,parts,sign}
}
export function route(lex:Lexicon,rule:NonNullable<ReturnType<typeof predicateRule>>){
 const {m,parts,sign}=rule,r=project(lex,m)
 for(const s of parts)r.push(lane+3,id(s),1)
 r.push(lane+4,id(m.b),sign)
 return r
}
function collect(state:Work,data:Binding[]){
 const rows=new Map<string,Item>()
 const start=state.focus.start??state.blocks.length
 const sorted=data.slice().sort((a,b)=>b.index-a.index)
 for(const p of sorted){
   if(!p.a||!p.b&&p.kind!==K.Action||!classOf(p)&&p.kind!==K.Action)continue
   const code=key(p.a)
   if(!code||/^(?:that|it|this|anything|they|here|there|something|we|I|the answer|one|you|he|she|both|now|yes|no)$/i.test(code)||code.length>40)continue
   const item=rows.get(code)??{a:p.a,loc:p.index,props:new Map<number,Edge>(),types:new Set<number>(),actions:new Map<number,Edge>()}
   const stored=state.blocks[p.index]
   const v=stored?.[1]===p.kind&&(stored.includes(lane)||stored.includes(lane+2))?stored:[]
   if(!v.length)association(p,v)
   const words=features(p)
   for(let i=0;i<v.length;i+=3){
     const [x,k,w]=[v[i],v[i+1],v[i+2]]
     if(!w)continue
     if(x===lane+1)item.types.add(k)
     if(x===lane&&!item.props.has(k))item.props.set(k,{word:words.find(t=>id(t)===k)??p.b,v:w,when:p.index,from:p})
     if(x===lane+2&&!item.actions.has(k))item.actions.set(k,{word:p.v,v:w,when:p.index,from:p})
   }
   rows.set(code,item)
 }
 // Apply implications to each bound entity, including new entities.
 // More recent independent testimony can displace an old conclusion.
 return {rows,start}
}
function spread(blocks:Sparse[],items:Item[]){
 for(let depth=0;depth<4;depth++){
  let changed=false
  for(const row of blocks){
    if(row[1]!==K.Condition)continue
    const inlets:number[]=[]
    let outlet=0,sign=0
    for(let k=3;k<row.length;k+=3){
      if(row[k]===lane+3&&row[k+2]>0)inlets.push(row[k+1])
      if(row[k]===lane+4){outlet=row[k+1];sign=row[k+2]}
    }
    if(!inlets.length||!outlet||!sign)continue
    for(const item of items){
      const eg=inlets.map(d=>item.props.get(d))
      if(!eg.every(x=>x&&x.v>0))continue
      const proof=eg as Edge[],first=proof.slice().sort((a,b)=>b.when-a.when)[0]
      const prev=item.props.get(outlet)
      if(prev&&prev.when>=first.when)continue
      item.props.set(outlet,{word:"",v:sign,when:first.when,from:first.from,basis:list(proof.map(x=>x.word))})
      changed=true
    }
  }
  if(!changed)break
 }
}
export function pool(lex:Lexicon,state:Work,data:Binding[],q:string,updates:Sparse[],cues:[string,number][]):Plan[]{
 const gain=lex.m.dialogue!.pool
 if(gain<=0)return []
 const question=clean(q).replace(/^(?:so |now |then |and |please tell me )/i,"")
 if(!/^(?:who|what|which|is|was|are|were|how|does|do|did)\b/i.test(question))return []
 const {rows,start}=collect(state,data)
 const items=[...rows.values()]
 spread([...state.blocks,...updates],items)
 const local=items.filter(t=>t.loc>=start)
 const simple=(answer:string,e:Edge,score=22):Plan[]=>[{text:cap(answer),move:"combined evidence",score:score*gain,basis:e.basis?"I applied the condition you gave me to "+e.basis+".":undefined}]
 const common=question.match(/^(?:what do|how are) (.+?) and (.+?) (?:have in common|alike|similar|different)$/i)
 if(common){
   const [a,b]=common.slice(1).map(x=>rows.get(key(x)))
   if(a&&b){
     const shared=[...a.props].filter(([k,e])=>e.v>0&&(b.props.get(k)?.v??0)>0&&e.word)
     const aOnly=[...a.props].filter(([k,e])=>e.v>0&&!b.props.has(k)&&e.word)
     const bOnly=[...b.props].filter(([k,e])=>e.v>0&&!a.props.has(k)&&e.word)
     if(/different$/i.test(question)&&aOnly.length&&bOnly.length)
       return simple(text(a.a)+" is "+aOnly[0][1].word+", while "+text(b.a)+" is "+bOnly[0][1].word+".",aOnly[0][1])
     if(shared.length&&!/different$/i.test(question)){
       const words=shared.map(([,e])=>e.word).filter(w=>!/^(a|an|the) /i.test(w))
       if(words.length)return simple(text(a.a)+" and "+text(b.a)+" are both "+list(words)+".",shared[0][1])
     }
   }
 }
 const polar=question.match(/^(?:is|are|was|were) (.+)$/i)
 if(polar){
   for(const item of items){
     const source=bare(polar[1])
     const prefix=bare(item.a)
     if(!fold(source).startsWith(fold(prefix)+" "))continue
     const target=label(source.slice(prefix.length).trim())
     if(/^not /i.test(target))continue
     const evidence=item.props.get(id(target))
     if(!evidence&&item.loc>=start){
       for(const r of [...state.blocks,...updates]){
          if(r[1]!==K.Condition)continue
          const deps:number[]=[]
          let relevant=false
          for(let i=3;i<r.length;i+=3){
             if(r[i]===lane+3&&r[i+2]>0)deps.push(r[i+1])
             if(r[i]===lane+4&&r[i+1]===id(target)&&r[i+2]!==0)relevant=true
          }
          if(!relevant||!deps.length)continue
          const failed=deps.map(d=>item.props.get(d)).find(e=>e&&e.v<0)
          if(failed)return simple("I can't tell. You said "+text(item.a)+" is not "+failed.word+", so the rule doesn't settle whether "+text(item.a)+" is "+target+".",failed,24)
       }
     }
     if(evidence?.basis)return simple((evidence.v<0?"No. ":"Yes. ")+cap(text(item.a))+" is "+(evidence.v<0?"not ":"")+target+" because "+(named(item.a)?item.a:"it")+" is "+evidence.basis+".",evidence,26)
     if(evidence&&item.loc>=start&&item.props.size>1&&target&&evidence.word){
       if(evidence.from.kind===K.Action)continue
       const cop=/^(are|were) /i.test(question)?"are":"is"
       return simple((evidence.v<0?"No. ":"Yes. ")+cap(text(item.a))+" "+cop+(evidence.v<0?" not ":" ")+target+".",evidence,18)
     }
   }
   return []
 }
 const who=question.match(/^(who|what|which)(?: (?:of the |of these |of those )?([a-z'-]+))? (is|are|was|were|has|have) (.+)$/i)
 if(who){
   const desired=split(who[4])
   if(desired.some(x=>/^(?:not|how|which|that|my|your|the meaning of)\b/i.test(x)))return []
   const domain=who[2]&&!/^(one|ones|person|people|things?|them|both)$/i.test(who[2])?id(who[2]):0
   const typed=domain&&local.some(x=>x.types.has(domain))
   const scored=local.map(item=>{
     const evidence=desired.map(x=>item.props.get(id(x)))
     const score=evidence.reduce((s,e)=>s+(e?.v??0),0)-Number(typed&&!item.types.has(domain))
     return {item,evidence,score}
   })
   let hit=scored.filter(a=>a.score>=desired.length)
   if(/^who$/i.test(who[1])&&hit.some(t=>named(t.item.a)))hit=hit.filter(t=>named(t.item.a))
   if(hit.length===0||hit.length>5)return []
   const joint=hit.length>1
   const sample=hit[0].evidence[0]!
   if(!joint&&!who[2]&&!sample.basis&&hit[0].evidence.every(e=>e?.from===sample.from)&&!local.some(t=>t.props.get(id(desired[0]))?.v===-1))return []
   if(domain&&!typed&&hit.length===1&&local.some(t=>t.types.size&&!t.types.has(domain))&&!named(hit[0].item.a))return []
   const people=hit.map(t=>text(t.item.a)).reverse()
   const plural=joint||/^(are|were)$/i.test(sample.from.form??"")
   const cop=/^ha(ve|s)$/i.test(who[3])?(plural?"have":"has"):/^w/i.test(who[3])?(plural?"were":"was"):(plural?"are":"is")
   const answer=cap(list(people))+" "+cop+(hit.length===2?" both ":" ")+list(desired)+"."
   cues.push(["matched entities",hit.length],["required properties",desired.length])
   return [{text:answer,move:"pool features",score:23*gain,basis:"I found "+list(desired)+" for "+list(people)+"."}]
 }
 const verb=question.match(/^(?:who|what) ([a-z'-]+)(?: (.+))?$/i)
 if(verb&&!/^(?:was|is|are|did|do|does|has|have|were|would|might|can|will|should)$/i.test(verb[1])){
   const v=root(verb[1]),arg=verb[2]??""
   const matching=local.filter(t=>{
     const x=t.actions.get(hash(v))
     return x&&x.v>0&&key(x.from.b)===key(arg)
   })
   if(matching.length>=2&&matching.length<=5){
     const people=matching.map(t=>text(t.a)).reverse()
     const past=matching[0].actions.get(hash(v))!.from.extra
     const word=past&&/ed$/.test(past)?past:v
     return [{text:cap(list(people))+" "+(people.length===2?"both ":"")+word+(arg?" "+arg:"")+".",move:"common event",score:22*gain}]
   }
 }
 return []
}
