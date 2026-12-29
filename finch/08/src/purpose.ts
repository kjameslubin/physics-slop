import {Lexicon} from "./encode"
import {Binding,Focus,Kind as K,Meaning,hash,Sparse} from "./plastic"
import {article,bare,content,explain,key,root,render,perspective,namedSubject,resolve} from "./syntax"
import {clean,cap,Plan} from "./realize"
import {fold} from "./types"

// Learned links point from desired outcomes to the roles that produced them.
// Only the conditional verb and the object are cues. The output identifies
// the event. Spelling, actor and explanation share the event's block.
const outcome=0x74000000
type Effect={v:string,target:string,tool:string,explicit:boolean}
function result(p:Meaning):Effect|undefined{
 if(!p.b||!content(p.a).length||/^(?:you|they|he|she|it|that|the|this|we|to|what|why|how)\b/i.test(p.a)&&p.v!=="use")return
 if(p.kind===K.Property||p.kind===K.Category){
   const m=p.b.match(/^(?:.*? )?(?:(?:useful|good|used|handy|ideal|meant|designed|intended|suited) (?:for|to)|for) (\w+)(?: (.+))?$/i)
   if(m)return {tool:p.a,v:root(m[1]),target:m[2]||"",explicit:true}
 }
 if(p.kind!==K.Action||/\b(?:never|not)\b|n't/.test(p.extra??""))return
 if(p.v==="use"){
    const m=p.b.match(/^(.+?) (?:to|for) (\w+)(?: (.+))?$/i)
    if(m)return {tool:bare(m[1]),v:root(m[2]),target:m[3]||"",explicit:true}
 }
 if(/^(want|have|need|use|like|say|think|tell|prefer|seem|feel|try|wish|know|ask|mean|intend|hope|remember|be|do|choose|go|let|can)$/.test(p.v))return
 return {v:p.v,tool:p.a,target:p.b,explicit:p.extra==="can"}
}
function features(r:Effect){
 return [hash("predicate "+r.v),...new Set(content(r.target).map(x=>hash("patient "+x)))]
}
export function projectGoal(r:Sparse,p:Meaning){
 const effect=result(p)
 if(!effect)return
 const ids=features(effect)
 for(const [i,id] of ids.entries())r.push(outcome,id,i===0?1:1/(ids.length-1))
}
function strength(b:Sparse|undefined,r:Effect,v:string,target:string){
 const cues=features({tool:"",v,target,explicit:false})
 const active=new Set(cues)
 // Old snapshots contain only the position-specific weights. Reconstruct
 // their default projection without writing into a saved block.
 if(!b||!b.some((n,j)=>j%3===0&&n===outcome)){
    const ids=features(r)
    return ids.reduce((s,id,i)=>s+(active.has(id)?i?1/(ids.length-1):1:0),0)
 }
 let s=0
 for(let j=0;j<b.length;j+=3)if(b[j]===outcome&&active.has(b[j+1]))s+=b[j+2]
 return s
}
export function purpose(p:Meaning){
 if(p.kind!==K.Action||p.why||/not|never|n't/.test(p.extra??""))return p
 const match=p.b.match(/^(.+?) (?:in order )?to ([a-z'-]+)(?: (.+))?$/i)
 if(match&&!/^(the|a|an|my|her|his|me|him|us|it|you|our|their|them|this|that|[A-Z])/u.test(match[2])){
   return {...p,scope:"purpose",why:namedSubject(p.a)+" wanted to "+match[2]+(match[3]?" "+match[3]:"")}
 }
 return p
}
const intent=(s:string)=>clean(s).match(/^(?:I|we)(?:'m| am| are|'re| would|'d)? (?:really |also |now )?(?:want|need|like|hope|try|trying|plan|planning|going|looking for something|looking for a way) to (.+)$/i)?.[1]
function goal(q:string,input:string,old:Focus){
 const ask=q.match(/^(?:how (?:can|could|do|should|would) (?:I|we|you|someone)|what(?: \w+)? (?:can|could|should|would|do) (?:I|we|you) (?:use|choose|try|need|take|pick) (?:to|for)|(?:which|what) (?:\w+ )?(?:can |will |could )?(?:help(?:s)? (?:me |us )?(?:to )?))(.+)$/i)
 if(ask)return clean(ask[1])
 const mod=input.match(/\b(?:need|want|like|looking for) (?:an? )?(?:[\w-]+ ){1,5}(?:that|which) (?:can |will )?([\w-]+ [^.!?,]+)/i)
 if(mod&&/\b(?:one|suggest|recommend|which|what)\b/i.test(q))return clean(mod[1])
 if(/^(?:(?:what|which|how|any|can|could|do|should|would|is) .*(?:use|choose|pick|one|suggest|recommend|idea|best|work|help|do|advice|better|right|tool)|how)\b/i.test(q)){
    const context=input.split(/(?<=[.!?])\s+/).slice(0,-1).reverse().map(intent).find(Boolean)
    return context||intent(old.previous??"")||(old.thread?.mode==="plan"?old.thread.focus:undefined)
 }
 return intent(q)
}
export function outcomes(lex:Lexicon,input:string,q:string,old:Focus,f:Focus,links:Binding[],blocks:Sparse[]){
 const weights=lex.m.dialogue!,plans:Plan[]=[]
 const s=goal(q,input,old)
 const inverse=q.match(/^(?:who|what|which(?: \w+)?) (?:can |could |will )?([\w'-]+) (.+)$/i)
 const tool=q.match(/^(?:what (?:do|can|could|would) (?:I|we|you) use (.+?) for|what (?:is|are) (.+?) (?:good |useful |used |meant |designed )?for|what (?:can|does|do) (.+?) do)$/i)
 if(/^(?:why|why so|how come|why (?:that|this|that one|this one|do you think so|would you (?:choose|use|recommend) .+|did you (?:choose|suggest|recommend) .+))$/i.test(q)&&old.justified){
    const p=old.justified
    plans.push({text:"Because "+render(p),score:19,move:"explain choice",fact:p})
 }
 const selected=tool&&resolve(tool[1]??tool[2]??tool[3],f)
 const rev=!s&&inverse&&!/^(?:did|does|do|is|was|were|are|to|should|has|would|will|can|could)$/i.test(inverse[1])
 if(!s&&!rev&&!selected)return plans
 const [head,...tail]=(s?.trim()||inverse?.slice(1).join(" ")||"").split(" ")
 const v=root(head),target=tail.join(" ")
 const options=q.match(/(?:, |between |use |choose |pick )([^,.?]+?) (?:or|and) (.+)$/i)
 const ranked:{p:Binding,r:Effect,score:number}[]=[]
 const seen=new Set<string>()
 for(const p of links){
    const r=result(p)
    if(!r)continue
    if(selected){
       if(key(r.tool)===key(selected)){
          const text=r.explicit?"You can use "+article(r.tool)+" to "+r.v+(r.target?" "+r.target:""):explain(p)
          plans.push({text,move:"known use",score:weights.capability,fact:p})
          return plans
       }
       continue
    }
    if(r.v!==v||seen.has(key(r.tool)))continue
    if(options&&![options[1],options[2]].some(t=>key(t)===key(r.tool)))continue
    const y=content(target),x=content(r.target)
    if(y.length&&(!x.length||!y.every(t=>x.includes(t))))continue
    const evidence=strength(blocks[p.index],r,v,target)
    if(evidence<1)continue
    const score=evidence*weights.objective+Number(key(target)===key(r.target))+(r.explicit?.25:0)
    seen.add(key(r.tool));ranked.push({p,r,score})
 }
 ranked.sort((a,b)=>b.score-a.score||b.p.index-a.p.index)
 if(!ranked.length)return plans
 const {p,r,score}=ranked[0]
 if(s&&/^[A-Z][a-z]+$/.test(r.tool)&&!r.explicit)return plans
 const second=ranked[1]
 const alternatives=second&&Math.abs(second.score-score)<.05
 const text=s?(alternatives?"You could try "+article(r.tool)+" or "+article(second.r.tool)+". "+cap(render(p)):
    "I'd use "+article(r.tool)+". "+cap(render(p))):explain(p)
 plans.push({text,move:s?"select by outcome":"identify actor",score:weights.capability+.12*score,fact:p})
 if(s){f.goal=perspective(s);f.justified=p}
 return plans
}
