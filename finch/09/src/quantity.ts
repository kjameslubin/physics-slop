import type {Lexicon} from "./encode"
import {hash,Binding,Kind as K,Meaning,Focus,Sparse} from "./plastic"
import {clean,cap,Plan} from "./realize"
import {fold} from "./types"
import {bare,key,perspective,render,root} from "./syntax"

// The current count uses one activation per kind and place. A demonstrated
// change can associate an unfamiliar verb with an increase or a decrease.
// Only an explicit new measurement can supply a learning target.
const axis=0x77000000
export type CountState={a:string,scope:string,n:number,pending?:{v:string,previous:number,amount:number}}
const scalar=(p:Meaning)=>p.kind===K.Quantity||p.kind===K.Change
export function projectScalar(m:Meaning,r:Sparse){
 if(scalar(m))r.push(axis,hash(key(m.a)),Number(m.extra))
}
function value(p:Binding,rows:Sparse[]){
 const b=rows[p.index]
 if(b)for(let i=0;i<b.length;i+=3)if(b[i]===axis&&b[i+1]===hash(key(p.a)))return b[i+2]
 return Number(p.extra)
}
function read(lex:Lexicon,s:string){
 const units=lex.m.count!.units,k=fold(s)
 if(/^\d+$/.test(k))return +k
 if(["a","an","another"].includes(k))return 1
 return Object.hasOwn(units,k)?units[k]:undefined
}
const word=(lex:Lexicon,x:number)=>Object.keys(lex.m.count!.units).find(k=>lex.m.count!.units[k]===x)??String(x)
const site=(s:string)=>key(s.replace(/^(in|on|at|near|behind|beside|by|under) (the|a|an) /i,"$1 "))
const scoped=(a:string,s:string)=>key(a)+"|"+site(s)
const trim=(s:string)=>clean(s).replace(/^(?:(?:now|then|next|at first|at last|currently|only|initially|earlier|after that|finally|at the start|in the beginning|right now)[, ]+)+/i,"").replace(/ (?:now|left|remaining|altogether|in total|still|in all|today)$/i,"")
const plural=(s:string)=>s.replace(/[\w-]+$/,t=>/s$|^(?:mice|people|children|men|women|geese)$/i.test(t)?t:/[^aeiou]y$/i.test(t)?t.slice(0,-1)+"ies":/(?:sh|ch|z|x)$/i.test(t)?t+"es":t+"s")
function numberOf(lex:Lexicon,a:string,n:number,scope:string,why?:string):Meaning{
 return {kind:K.Quantity,a:plural(fold(a)),v:"count",b:word(lex,n),extra:String(n),scope:scope||undefined,why}
}
export function quantify(lex:Lexicon,text:string,f:Focus,links:Binding[],rows:Sparse[]){
 if(!lex.m.count||text.includes("?")||/^(?:how|what|where|which|who|when|why|if|do|did|does|is|are|should|can|no|would|please)\b/i.test(text))return
 const state=f.count,statement=trim(text)
 let s=fold(statement)
 const update:Meaning[]=[]
 const current=(noun:string,scope:string)=>{
    const label=scoped(noun,scope)
    if(state&&key(noun)===key(state.a)&&(!scope||scoped(state.a,state.scope)===label))return state
    const p=links.find(x=>x.kind===K.Quantity&&key(x.a)===key(noun)&&(!scope||scoped(x.a,x.scope||"")===label))
    if(p)return {a:p.a,n:value(p,rows),scope:p.scope||""} as CountState
 }
 const put=(noun:string,n:number,scope:string)=>{
    if(n<0||n>1024||!Number.isInteger(n)||!noun||noun.split(" ").length>4)return
    const x=current(noun,scope),e=x?.pending
    if(e&&Math.abs(n-e.previous)===e.amount&&e.amount>0){
       const sign=(n-e.previous)/e.amount
       const known=links.find(t=>t.kind===K.Change&&t.a===e.v)
       if(!known||value(known,rows)!==sign)update.push({kind:K.Change,a:e.v,v:"change",b:sign>0?"an increase":"a decrease",extra:String(sign)})
    }
    const a=plural(noun)
    f.count={a,scope,n}
    update.push(numberOf(lex,a,n,scope))
 }
 const explicit=s.match(/^(?:the )?(?:number|count) of (?:the )?(.+?) (?:is|was|equals) (?:now )?(\w+)$/)
 if(explicit){
    const n=read(lex,explicit[2])
    if(n!==undefined)put(explicit[1],n,state&&key(state.a)===key(explicit[1])?state.scope:"")
    return update
 }
 const transitive=s.match(/^(?:i|we|[\w'-]+) (add|put|remove|take|gain|lose|collect|drop|buy|sell|eat)(?:s|ed)? (\w+) (?:more )?(.+?)(?: (?:to|into|from|in|on) (.+))?$/)
 if(transitive&&state&&key(transitive[3])===key(state.a)&&(!transitive[4]||key(transitive[4])===key(state.scope.replace(/^\w+ /,"")))){
    const v=transitive[1]
    s=transitive[2]+" "+transitive[3]+" "+(v==="put"?"add":v==="take"?"remove":v)
 }
 if(state&&/\b(?:out of|off|from) (?:the |a |an )?/.test(s)){
    const off=s.match(/^(.+?) (?:out of|off|from) (.+)$/)
    if(off&&key(off[2])===key(state.scope.replace(/^\w+ /,"")))s=off[1]
 }
 const total=s.match(/^(?:there (?:is|are|was|were) (?:now |only )?)?(\w+) (.+?)(?: (?:are |is |was |were )?((?:on|in|at|under|behind|beside|near|by) .+))?$/)
 if(!total)return
 const n=read(lex,total[1])
 if(n===undefined||n>1024)return
 const body=total[2].replace(/^(?:more |other )/,"").replace(/ (?:are|were) (?=\w+ing$)/," "),scope=total[3]||""
 const measured=s.match(/^(\w+) ([\w-]+) (?:are|were|is|was) (\w+ing)$/)
 if(measured){
    put(measured[2],n,"");return update
 }
 if(s.startsWith("there ")||/\b(?:are|is|was|were) (?:in|at|on|behind|beside|under|near|by) /.test(s)){
    if(!s.startsWith("there ")&&(!scope||/^(?:a|an|another)$/.test(total[1])))return
    if(!/\b(?:is|are|that|and|with|if|or|when|have|has|had|can|will)\b/.test(body))put(body,n,scope)
    return update
 }
 const action=body.match(/^((?:[\w'-]+ ){0,3})([\w'-]+)(?: (?:away|out|off|in|back|it|them|out of|us|together|here|up|down))?$/)
 if(!action)return
 const items=body.split(" ")
 for(let i=0;i<items.length;i++){
    const noun=i?items.slice(0,i).join(" "):state?.a
    if(!noun||i===0&&!/^(?:another|one|two|three|four|five|six|seven|eight|nine|ten|\d+) (?:more |other )/.test(s))continue
    const x=current(noun,scope)
    const v=root(items[i])
    if(!x||/^(?:is|are|was|were|has|have|can|did|mean|will|not|do|does|and|or)$/.test(v))continue
    const last=items.slice(i+1).join(" ")
    if(last&&!/^(?:away|out|off|in|back|it|them|us|together|here|up|down)$/.test(last))continue
    const prior=links.find(p=>p.kind===K.Change&&p.a===v)
    const base=lex.m.count.change
    const effect=prior?value(prior,rows):Object.hasOwn(base,v)?base[v]:0
    const amount=lex.m.dialogue!.countEffect*effect*n
    if(!Number.isInteger(amount)||x.n+amount<0||x.n+amount>1024)return
    f.count={a:x.a,scope:x.scope,n:x.n+amount,pending:{v,previous:x.n,amount:n}}
    if(amount)update.push(numberOf(lex,x.a,x.n+amount,x.scope,"the count was "+word(lex,x.n)+" and "+perspective(s)))
    return update
 }
}
export function countAnswer(lex:Lexicon,q:string,links:Binding[],rows:Sparse[],f:Focus){
 const out:Plan[]=[]
 const term=fold(q).match(/^(?:what (?:does|is)|define|explain) (?:to )?([\w-]+)(?: mean)?$/)
 if(term){
    const p=links.find(t=>t.kind===K.Change&&t.a===root(term[1]))
    if(p)addEffect(p)
 }
 function addEffect(p:Binding){
    const direction=value(p,rows)
    if(!direction)return
    out.push({text:"In your examples, “"+p.a+"” "+(rowSign(direction))+" the count by the number involved. I don't know exactly what happens to them.",move:"effect of change",score:lex.m.dialogue!.answer,fact:p})
 }
 function rowSign(v:number){return v>0?"increases":"decreases"}
 const m=fold(q).match(/^(?:how many|what (?:is|was) (?:the )?(?:count|number) of) (.+)$/)
 if(!lex.m.count||!m)return out
 const ask=m[1].replace(/ (?:now|currently|in all|altogether|in total|left|remaining|still waiting|today|again)$/g,"").replace(/ (?:do|does|did) (.+?) have$/,"")
 const parts=ask.split(/ (?:are there|were there|are|were|is|was|in|by|on|under|near|beside|behind|at)\b/)
 const noun=key(parts[0]),loc=site(ask.slice(parts[0].length).replace(/^\s*(?:are there|were there|are|were|is|was)?\s*(?:still |left |remaining )?/,"").trim())
 const all=/in total|altogether|in all/.test(m[1]),seen=new Set<string>(),hits:Binding[]=[]
 for(const p of links){
    if(p.kind!==K.Quantity||key(p.a)!==noun)continue
    const scope=site(p.scope??"")
    if(seen.has(scope)||loc&&scope!==loc)continue
    seen.add(scope);hits.push(p)
    if(!all)break
 }
 if(hits.length){
    const n=hits.reduce((sum,p)=>sum+value(p,rows),0),p=hits[0]
    if(!Number.isFinite(n))return out
    const answer=cap(word(lex,n))+" "+(n===1?root(p.a):p.a)+(all?" in total":p.scope?" "+perspective(p.scope):"")
    out.push({text:answer,move:"quantity",score:lex.m.dialogue!.answer+8,fact:p})
 }
 return out
}
