import {Lexicon} from "./encode"
import {Binding,Kind as K,Meaning,Focus} from "./plastic"
import {key,bare,resolve,render,content} from "./syntax"
import {fold} from "./types"
import {cap,Plan} from "./realize"

const places=/^(inside of|on top of|in|at|on|under|underneath|near|beside|inside|within|above|below|behind|outside|next to|close to|by|atop|between) (.+)$/i
export function relationOf(lex:Lexicon,v:string){
 const syn=lex.m.spatial?.substitutes
 return syn&&Object.hasOwn(syn,v)?syn[v]:v
}
export function denial(p:Meaning){
 if(p.kind!==K.Exclusion)return
 const m=p.b.match(places)
 if(m)return {...p,kind:K.Location,v:fold(m[1]),b:m[2]}
}
// Use the closest ancestor in the supplied noun graph for each sense.
// A high local score for a secondary sense can disambiguate an object.
export function physical(lex:Lexicon,x:string,links:Binding[]){
 const weights=new Map(lex.m.spatial?.senses)
 const senses=(s:string)=>{
   const k=key(s).split(" ").at(-1)!
   const id=Object.hasOwn(lex.m.aliases,k)?lex.m.aliases[k]:0
   return (lex.m.senses[id]??[]).filter(i=>!lex.m.concepts[i].pos).slice(0,8)
 }
 const typed=links.find(t=>t.kind===K.Category&&key(t.a)===key(x))
 const options=typed?senses(typed.b):[]
 const ids=options.length?options:senses(x)
 if(!ids.length)return .65
 let strength=0
 for(const [i,k] of ids.entries()){
    const queue=new Set([k])
    for(const n of queue){
       if(weights.has(n)){
          const v=weights.get(n)!
          strength=Math.max(strength,v/(1+i*(v>.72?.035:.22)))
          break
       }
       for(const t of lex.m.concepts[n].parents)queue.add(t)
    }
 }
 return strength*lex.m.dialogue!.geometry
}
export function placement(lex:Lexicon,m:Meaning,focus:Focus):Meaning|undefined{
 const w=lex.m.spatial?.movement
 if(!w||m.kind!==K.Action||!Object.hasOwn(w,m.v)||w[m.v]*lex.m.dialogue!.transport<.5||/never|not|n't|will|can/.test(m.extra??""))return
 const match=m.b.match(/^(.+?)(?: from .+?)? (on top of|inside of|inside|at|in|under|beneath|beside|into|onto|on|next to|behind|near|above|below|by|to|outside|within|over) (.+?)(?: again| instead| now)?$/i)
 if(!match||!match[1]||/\b(?:in order|not|that|if|might|how|than|and|or|because|out of)\b/i.test(match[1]))return
 const [object,v,b]=[resolve(match[1],focus),fold(match[2]),match[3]]
 if(!object||!content(object).length||key(object)===key(b)||key(object)===key(m.a))return
 if(v==="to"&&!/^(?:the |a |an |my |our |your |her |his |their |[A-Z])/.test(b))return
 return {kind:K.Location,a:object,v:v==="into"?"in":v==="onto"?"on":v==="to"?"at":v,b,scope:"result",why:render(m)}
}
function locate(lex:Lexicon,p:Meaning){
 const v=relationOf(lex,p.v)
 return [key(p.a),v,key(p.b)].join("/")
}
export function locationQuestion(lex:Lexicon,q:string,subject:string,f:Focus,links:Binding[]){
 const out:Plan[]=[]
 const add=(text:string,move:string,score:number,fact:Binding)=>out.push({text,move,score,fact})
 const polar=q.match(/^(?:is|was|are|were) (.+?) (?:still |now |currently )?((?:on top of|inside of|in|at|on|under|underneath|near|beside|inside|within|above|below|behind|outside|next to|close to|by|atop|between) .+)$/i)
 const query=polar?.[2].match(places)
 const ask=q.match(/^where (?:exactly )?(?:is|was|are|were) (.+?)(?: (?:before|first|earlier|at first|originally|previously|last|now|currently))?$/i)
 if(!ask&&!query)return out
 const who=resolve(bare(ask?.[1]??polar?.[1]??subject),f)
 const test=query?locate(lex,{a:who,v:fold(query[1]),b:query[2],kind:K.Location}):""
 const found=links.filter(p=>key(p.a)===key(who)&&(p.kind===K.Location||denial(p)))
 for(const p of found){
    const neg=denial(p)
    if(query&&locate(lex,neg??p)===test){
       add((neg?"No. ":"Yes. ")+cap(render(p))+(p.why&&p.scope!=="result"?" because "+p.why:""),neg?"denied location":"check position",20,p)
       break
    }
    if(ask&&!neg){
       const past=/^where (was|were)|\b(earlier|previously|before|first|originally)\b/i.test(q)
       const line=cap(render(p)).replace(/ (is|are) /,(_,cop)=>past?cop==="are"?" were ":" was ":" "+cop+" ")
       add(line,"position",p.scope==="inferred"?14:19,p)
       break
    }
 }
 return out
}
