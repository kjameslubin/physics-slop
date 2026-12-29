import type {Lexicon} from "./encode"
import {Kind as K,hash,project,unpack,join,Meaning,Work,Sparse} from "./plastic"
import {Trace,fold,tokens} from "./types"
import {content,root,key} from "./syntax"
import {cap,clean} from "./realize"
import {lexicalBreadth} from "./grounding"

// Infer a readout from an answer supplied in conversation. Neurons select
// a question, a source phrase, two boundaries and a direction for copying.
// Store the variable, not the particular word that justified it.
const gate=0x7f000000
const question=gate+1,left=gate+2,right=gate+3,anchor=gate+4,answer=gate+5
const shape=/^(?:what|which|who|when|where|how|whose|why)\b/i
const uncertain=/not sure|don't know|what (?:would|do you)|can you|i don't|what is|could you|[?]$/i
const words=(s:string)=>tokens(s).filter(t=>/^[\p{L}\p{N}]/u.test(t))
const split=(s:string)=>s.split(/[.!?]\s+/).map(clean).filter(Boolean)
const relative=/^(?:he|she|it|them|this|that|they|you|the|a|an|me|my|your|some|we|i|us|our|his|her|what|yes|no|why|who|then|there|now)$/i
const strip=(s:string)=>clean(s).replace(/^(?:well|but|so|and|ok|then|again|now|actually|sorry|no|nope|yes|right|not quite|great|correct|exactly|please|that's right)[,!. ]+/i,"")
const sourceText=(s:string)=>strip(s).replace(/^(?:suppose|imagine|assume|consider|let's say|for example|in this case|if) (?:that )?/i,"")
const stem=(t:string)=>root(fold(t).replace(/'s$/,""))
const codes=(s:string)=>new Set(content(s.replace(/\b(what|who|where|when|how|which|why)'[sd]\b/gi,"$1 is ")).map(stem))
const projectTerm=(r:Sparse,slot:number,items:Set<string>)=>{
 for(const v of items)r.push(slot,hash(v),1/items.size)
}
const newWord=(s:string)=>s.replace(/\b(my|i|me|we|us|our|mine)\b/gi,w=>({my:"your",i:"you",me:"you",we:"you",us:"you",our:"your",mine:"yours"} as Record<string,string>)[fold(w)])
const pronoun=(s:string)=>/^(?:i|my|our|we|your|you|me|she|he|they|his|her|their|that|the|a|an|some|it|is|was|will|be|have|has|had|hasn't|isn't|are|were|and|but|there|as|wasn't|don't)$/i.test(s)
function inputs(previous:string[],current:string){
 const pieces=split(current),q=strip(pieces.pop()??"")
 const prior=previous.slice(-2).flatMap(split).filter(s=>!shape.test(s))
 return {q,context:[...prior,...pieces].map(sourceText).slice(-4).reverse()}
}
function infer(m:string,q:string,s:string){
 const x=words(s),y=words(m),c=codes(q)
 if(!c.size||x.length<3||y.length>20||!x.length||x.length>40||!y.length)return
 const candidates:{i:number,j:number,n:number}[]=[]
 for(let i=0;i<x.length;i++)for(let j=0;j<y.length;j++){
    if(relative.test(x[i])||c.has(stem(x[i]))||/^(?:is|was|told|said|were|are|have|had|has|can|can’t|not|never|to|from|in|with|on|at|and|by|as|do|did|yes|no)$/i.test(x[i]))continue
    let n=0
    while(n<5&&i+n<x.length&&j+n<y.length&&fold(x[i+n])===fold(y[j+n])&&!c.has(stem(y[j+n])))n++
    while(n&&pronoun(y[j+n-1]))n--
    if(n)candidates.push({i,j,n})
 }
 const candidate=candidates.sort((a,b)=>b.n-a.n)[0]
 if(!candidate)return
 const {i,j,n}=candidate
 if(candidates.some(p=>p.n===n&&p.i!==i))return
 const value=x.slice(i,i+n)
 if(value.some(w=>/^(not|don't|never|can't|didn't|instead)$/i.test(w)))return
 const src=x.slice(0,i).concat("α",x.slice(i+n))
 const conversion=y.slice(0,j).concat("α",y.slice(j+n))
 if(conversion.length>1&&!conversion.some(w=>c.has(stem(w))))return
 if(!conversion.some(w=>!pronoun(w)&&w!=="α")&&conversion.length>1)return
 if(conversion.some(t=>t!=="α"&&/^[A-Z][a-z]/.test(t)&&!c.has(stem(t))&&!pronoun(t)&&!/^It$/.test(t)))return
 const output=newWord(join(conversion)).replace(/^you am /i,"you are ")
 if(fold(output)===fold(join(src))||!content(join(src.filter(w=>w!=="α"))).length)return
 const edge=(pos:number,step:number)=>{
    const group:string[]=[]
    for(let k=pos;k>=0&&k<x.length&&group.length<3;k+=step){
       if(pronoun(x[k]))continue
       group.push(stem(x[k]))
    }
    return group
 }
 const l=edge(i-1,-1),r=edge(i+n,1)
 if(!(l.length||r.length))return
 const plan:Meaning={kind:K.Extraction,a:join(src),v:"answers",b:output,scope:q,extra:String(n),why:/^[A-Z]/.test(value[0])?"capital":/^\d/.test(value[0])?"number":"phrase"}
 return {plan,l,r,c,leftEdge:i===0,rightEdge:i+n===x.length}
}
export function teachAnswer(lex:Lexicon,state:Work,input:string,t:Trace){
 if(!lex.m.dialogue!.retrieval||input.includes("?")||input.length>250)return
 const past=state.focus.experience?.past??[],old=past.at(-1)
 if(!old||!old.user.includes("?")||(!uncertain.test(old.reply)&&!/[.!] +.+\?/.test(old.user)&&!/^(?:no|actually|wrong|that's|it was|the answer|not quite|i meant|correct)/i.test(input)))return
 const m=strip(input).replace(/^(?:the answer (?:is|was)|it's|it was|it is|you should (?:say|answer)|you could (?:say|answer))[:, ]+/i,"").split(/[.!?]\s+/)[0]
 if(!m||/^(?:could|please|can|i want|why|because|don't|if|what|which|who|let's|how|tell|try|do|where|when|sorry|you|give|a better)\b/i.test(m))return
 const {q,context}=inputs(past.slice(0,-1).map(e=>e.user),old.user)
 if(!shape.test(q))return
 for(const s of context){
    const item=infer(m,q,s)
    if(!item)continue
    const {plan,c,l,r}=item,row=project(lex,plan)
    projectTerm(row,question,c)
    for(const [at,bag,bound] of [[left,l,item.leftEdge],[right,r,item.rightEdge]] as const){
       if(bound)row.push(at,hash("∅"),1)
       for(const [k,w] of bag.entries())row.push(at,hash(w),[1,.36,.15][k])
    }
    projectTerm(row,anchor,codes(plan.a.replace("α","")))
    row.push(answer,0,1)
    // Mark an answer as belonging to the question it filled. The
    // underlying fact remains inspectable and available for explicit recall.
    for(const previous of t.updates??[])if([K.Category,K.Property,K.Action].includes(previous[1])){
       const p=unpack(lex,previous)
       if(content(p.a+" "+p.b).some(w=>c.has(stem(w))))previous.push(gate+6,hash(key(q)),1)
    }
    ;(t.updates??=[]).push(row)
    t.cues.push(["learned answer",1])
    t.analysis?.support.push("Induced · "+plan.a+" → "+plan.b)
    return
 }
}
const projectScore=(r:Sparse,axis:number,x:Set<number>)=>{
 let n=0
 for(let j=3;j<r.length;j+=3)if(r[j]===axis&&x.has(r[j+1]))n+=r[j+2]
 return n
}
const numbers=(c:Set<string>)=>new Set([...c].map(hash))
function edgeScore(r:Sparse,axis:number,x:string[],pos:number,step:number){
 if(pos<0||pos>=x.length)return projectScore(r,axis,new Set([hash("∅")]))
 let total=0,n=0
 for(let i=pos;i>=0&&i<x.length&&n<3;i+=step){
    if(pronoun(x[i]))continue
    total+=projectScore(r,axis,new Set([hash(stem(x[i]))]))*[1,.36,.15][n++]
 }
 return Math.min(1,total)
}
export function extractAnswer(lex:Lexicon,state:Work,input:string){
 const w=lex.m.dialogue!.retrieval
 if(!w||!input.includes("?"))return
 const {q,context}=inputs((state.focus.experience?.past??[]).map(t=>t.user),input)
 if(!shape.test(q)||!context.length||/\b(?:not|never|don't|wasn't|except|instead)\b/i.test(q))return
 const wordsNow=codes(q),questions=numbers(wordsNow)
 const candidates:{text:string,score:number,source:string,m:Meaning,row:number,value:string}[]=[]
 for(let i=state.blocks.length-1;i>=0;i--){
   const r=state.blocks[i]
   if(r[1]!==K.Extraction)continue
   const m=unpack(lex,r)
   const gain=projectScore(r,answer,new Set([0]))
   if(!gain)continue
   let query=projectScore(r,question,questions)
   if(query<.6){
     const types=codes(m.scope??"")
     const score=[...types].map(v=>Math.max(0,...[...wordsNow].map(t=>lexicalBreadth(lex,t,v))))
     query=Math.max(query,score.reduce((a,b)=>a+b,0)/(types.size||1))
   }
   if(query<.68)continue
   for(const [depth,source] of context.entries()){
     if(/\b(?:not|n't|never|no longer|unless|instead|only if)\b/i.test(source))continue
     const xs=words(source)
     if(xs.length<2||xs.length>45)continue
     const active=projectScore(r,anchor,numbers(codes(source)))
     const surface=m.why==="capital"&&xs.some((w,j)=>j>0&&/^[A-Z]/.test(w))
     if(active<.24&&!surface)continue
     for(let j=0;j<xs.length;j++)for(let n=1;n<=6&&j+n<=xs.length;n++){
       if(pronoun(xs[j])||pronoun(xs[j+n-1]))continue
       if(m.why==="number"&&!/^\d/.test(xs[j]))continue
       if(!active&&(!/^[A-Z]/.test(xs[j])||j===0))continue
       const a=edgeScore(r,left,xs,j-1,-1),b=edgeScore(r,right,xs,j+n,1)
       if(Math.max(a,b)<.92||a+b<1.02&&active<.47||active<.24&&a+b<1.95)continue
       const value=join(xs.slice(j,j+n))
       if(value.split(" ").some(v=>/^(not|never|but|instead|and|or|to|than|is|was|has|because|will|after|until|that|without)$/i.test(v)))continue
       const score=(query*2.4+active*.9+(a+b)*.9-Math.abs(n-Number(m.extra||1))*.2-.28*depth)*w*gain
       if(score<3.52)continue
       const text=cap(m.b.replace(/\bα\b|α/gu,()=>value))
       candidates.push({score,text,value,source,m,row:i})
     }
   }
 }
 candidates.sort((a,b)=>b.score-a.score)
 const best=candidates[0]
 if(!best||candidates.some(c=>c.score>=best.score-.09&&c.text!==best.text))return
 return best
}
