import {Binding,Focus,Kind as K,Meaning,hash,join,Sparse} from "./plastic"
import {clean,cap,Plan} from "./realize"
import {tokens,fold} from "./types"
import {bare,content,key,explain,perspective,root} from "./syntax"

const axis=0x73000000
const fields=["actor","object"]
const interrogative=/^(?:who|what|where|which|when|how)\b/i
const units=(s:string)=>tokens(s).filter(t=>/^\p{L}/u.test(t))
const slots=(t:string[])=>t.map(x=>fold(x).replace(/'s$/,""))
const path=(p:Meaning)=>p.kind===K.Action?p.v:p.kind===K.Location?"at":p.kind===K.Property?"quality":""
const argument=(p:Meaning,i:number)=>i===0?p.a:p.b.replace(/^(to|with|by|from|for|at) /i,"")
function findSpan(text:string,anchor:string){
 const words=units(text),needle=slots(units(bare(anchor)))
 if(!needle.length||!content(anchor).length||/^(he|she|you|I|it|we|they|me|him|her|them)$/i.test(anchor))return
 const start=slots(words).findIndex((_,j,x)=>needle.every((v,k)=>x[j+k]===v))
 if(start<0)return
 const end=start+needle.length
 const possessive=/'s$/i.test(words[end-1])
 const pattern=words.map(fold)
 pattern.splice(start,needle.length,possessive?"α's":"α")
 return pattern.join(" ")
}
// Generalize a teacher's answer by aligning the question with one known
// argument. Store the retrieval direction and predicate, never the value.
export function modelQuestion(old:Focus,answer:Meaning,text:string):Meaning|undefined{
 const q=old.previous?.replace(/^(?:and|but|so|also|then|ok)[, ]+/i,"")
 if(!q||!interrogative.test(q)||text.includes("?")||/^(?:yes|right|indeed|that's right|correct|exactly|thanks|great|good|but)\b/i.test(text))return
 const v=path(answer)
 if(!v||!answer.b||answer.why||answer.kind===K.Action&&/n't|never|not/.test(answer.extra??""))return
 if(!/^(?:no|actually|sorry|instead|I meant|it was|the answer|you should|the correct)/i.test(text)&&old.reply&&!/don't|not sure|do you mean|could you|describe|explain|know yet|can you|what is|\?/i.test(old.reply))return
 const spans=fields.map((_,i)=>findSpan(q,argument(answer,i)))
 if(!!spans[0]===!!spans[1])return
 const i=spans[0]?0:1,a=spans[i]!
 if(!content(a.replace(/α('s)?/g,"")).length||!content(argument(answer,1-i)).length)return
 if(/^(?:why|what is (?:a |an |the )?α$)/i.test(a))return
 return {a,kind:K.Query,v:fields[i],b:v}
}
export function questionWeights(r:Sparse,t:Meaning){
 const f=fields.indexOf(t.v)
 const cues=units(t.a).filter(x=>!x.includes("α"))
 if(f<0||!cues.length)return
 for(const word of cues)r.push(axis+f,hash(root(word)),Math.fround(1/cues.length))
}
function apply(p:Binding,q:string,r:Sparse){
 const x=units(q),pattern=units(p.a)
 const pos=pattern.findIndex(x=>x.includes("α"))
 const end=x.length-pattern.length+pos+1
 if(pos<0||end<=pos||end-pos>7)return
 const filled=x.slice(pos,end),input=new Set(x.map(t=>hash(root(t))))
 const scores=[0,0]
 for(let i=0;i<r.length;i+=3)if(r[i]>=axis&&r[i]<axis+2&&input.has(r[i+1]))scores[r[i]-axis]+=r[i+2]
 if(Math.max(...scores)<.99)return
 if(/'s$/i.test(pattern[pos])!==/'s$/i.test(filled.at(-1)!))return
 if(pattern.some((w,i)=>i!==pos&&root(w)!==root(x[i<pos?i:i+end-pos-1])))return
 return {anchor:bare(join(filled).replace(/'s$/i,"")),arg:scores[0]>scores[1]?0:1}
}
export function answerByExample(q:string,links:Binding[],blocks:Sparse[]){
 const out:Plan[]=[]
 if(!interrogative.test(q))return out
 for(const p of links)if(p.kind===K.Query&&blocks[p.index]){
   const route=apply(p,q,blocks[p.index])
   if(!route)continue
   const match=links.find(t=>path(t)===p.b&&!/not|n't|never/.test(t.extra??"")&&key(argument(t,route.arg))===key(route.anchor))
   if(match)out.push({text:explain(match),score:21,move:"learned question",fact:match})
   else out.push({text:"I don't know the answer for "+perspective(route.anchor)+" yet.",score:5,move:"missing argument",fact:p})
   break
 }
 return out
}
