import {join,Binding,Focus,Kind as K,Meaning} from "./plastic"
import {tokens,fold} from "./types"
import {clause,root,key,explain} from "./syntax"
import {clean} from "./realize"
const variables=["α","β","γ","δ","ε","ζ","η","θ"]
const ignore=new Set(("i we it you they he she me my us him her your their his our the a this that an of and with or if is was are by be to in at on from for will can has had would do have did were somebody someone no not does it because as very also just").split(" "))
const words=(s:string)=>tokens(s.replace(/[“”"]/g,"").replace(/\bI'm\b/gi,"I am").replace(/\b(he|she|it)'s\b/gi,"$1 is").replace(/\bwe're\b/gi,"we are")).filter(t=>/^[\p{N}\p{L}]/u.test(t))
const cleanQuote=(s:string)=>clean(s.replace(/[“”"]/g,"").replace(/^'|'$/g,"").trim())
// Align recurrent spans shared between two clauses and replace matching
// arguments by channels. A bare glossary entry has no alignable arguments.
export function align(before:string,after:string,surface=false):Meaning|undefined{
 const x=words(before),y=words(after)
 const questions=/^(what|who|how|why|where|which|when|did|does|do|can|is)\b/i.test(before)&&/^(what|who|how|why|where|which|when|did|does|do|can|is)\b/i.test(after)
 if(x.length<2||y.length<2||key(before)===key(after))return
 const slots=new Map<string,string>()
 const all=new Set(y.map(fold))
 for(const t of x){
    const id=fold(t)
    if(questions&&/^(?:who|how|what|where|when|which|why|did|does|do|is|can|would|could)$/.test(id))continue
    if((!ignore.has(id)||/^[A-Z]/.test(t)&&/^(?:will|may|can|do)$/.test(id)&&y.includes(t))&&all.has(id)&&!slots.has(id)&&slots.size<variables.length)slots.set(id,variables[slots.size])
 }
 if(!slots.size||slots.size>=x.length||slots.size>=y.length)return
 const project=(a:string[])=>a.map(t=>slots.get(fold(t))??fold(t)).join(" ")
 const a=project(x),b=surface?join(tokens(after).map(t=>slots.get(fold(t))??t)):project(y)
 if(a===b||!a.split(" ").some(t=>!variables.includes(t)&&!ignore.has(t)))return
 return {kind:K.Expression,a,v:"expresses",b}
}
export function teachingPair(s:string,old:Focus){
 let m=clean(s).match(/^(?:when (?:i|we|you) say |if (?:i|we|you) say |suppose (?:i|we) say )(.+?)[,;:]? (?:i mean|we mean|it means|that means|it means that|understand that|then) (.+)$/i)
 if(!m)m=clean(s).match(/^(.+?) (?:means the same (?:thing )?as|is equivalent to|is another way of asking|means that|means|is another way (?:of saying|to say)|is the same as saying|can be rephrased as|in other words) (.+)$/i)
 if(m)return align(cleanQuote(m[1]).replace(/^that /i,""),cleanQuote(m[2]).replace(/^that /i,""))
 const other=s.match(/^(?:in other words|what i meant was|another way (?:of saying|to say) (?:it|that) is|that means|that is to say)[,: ]+(.+)/i)
 if(other&&old.previous)return align(cleanQuote(old.previous),cleanQuote(other[1]))
}
// Match an unfamiliar event against a learned construction, retaining
// variable order through passives and inverse relations.
export function instantiate(rule:Meaning,text:string,reverse=false){
 const left=words(reverse?rule.b:rule.a),right=words(reverse?rule.a:rule.b)
 const x=words(text)
 if(x.length<left.length||!left.length||x.length>left.length+24)return
 const marks=new Map<string,string>()
 let pos=0
 for(const [i,v] of left.entries()){
   if(!variables.includes(v)){
     if(pos>=x.length||root(x[pos])!==root(v))return
     pos++;continue
   }
   let end=pos+1
   if(i===left.length-1)end=x.length
   else if(!variables.includes(left[i+1]))while(end<x.length&&root(x[end])!==root(left[i+1]))end++
   if(end>x.length)return
   const val=x.slice(pos,end).join(" ")
   if(!val||/\b(not|never|didn't|won't|unless|if|doesn't)\b/i.test(val))return
   if(marks.has(v)&&fold(marks.get(v)!)!==fold(val))return
   marks.set(v,val);pos=end
 }
 if(pos!==x.length)return
 if(rule.scope==="continuation")return join(tokens(rule.b).map(t=>marks.get(t)??t))
 return right.map(t=>marks.get(t)??t).join(" ")
}
export function derive(rules:Binding[],source:string,f:Focus){
 const seen=new Set<string>([fold(source)])
 const queue=[source],inferred:Meaning[]=[]
 for(let i=0;i<queue.length;i++)for(const rule of rules){
    if(rule.kind!==K.Expression||rule.scope==="question"||rule.scope==="continuation")continue
    const converted=instantiate(rule,queue[i])
    if(!converted||seen.has(fold(converted)))continue
    seen.add(fold(converted));queue.push(converted)
    for(const piece of converted.split(/\s+and\s+/)){
       const m=clause(piece,f)
       if(m)inferred.push(m)
    }
    if(queue.length>rules.length+1)return inferred
 }
 return inferred
}
export function relationQuestion(q:string,facts:Binding[]){
 const who=q.match(/^(?:who|what|which person) (?:did|does|do|will|can) (.+?) ([a-z'-]+)(?: (?:to|from|with|for|about))?$/i)
 const inverse=q.match(/^(?:who|which person) ([a-z'-]+) (.+)$/i)
 const yes=q.match(/^(?:did|do|does|can) (.+?) ([a-z'-]+) (.+)$/i)
 const out:{text:string,src:Binding}[]=[]
 for(const fact of facts){
    if(fact.kind!==K.Action)continue
    const target=fact.b.replace(/^(to|from|for|with) /,"")
    if(who&&key(who[1])===key(fact.a)&&root(who[2])===fact.v)out.push({src:fact,text:explain(fact)})
    if(inverse&&key(inverse[2])===key(target)&&root(inverse[1])===fact.v)out.push({src:fact,text:explain(fact)})
    if(yes&&key(yes[1])===key(fact.a)&&root(yes[2])===fact.v&&key(yes[3])===key(target)){
      out.push({src:fact,text:(/not|n't|never/.test(fact.extra??"")?"No. ":"Yes. ")+explain(fact)})
    }
 }
 return out
}
export function showConstruction(m:Meaning){
 const format=(s:string)=>s.split(" ").map(t=>variables.includes(t)?["A","B","C","D","E","F","G","H"][variables.indexOf(t)]:t).join(" ")
 return "“"+format(m.a)+"” means “"+format(m.b)+"”"
}
