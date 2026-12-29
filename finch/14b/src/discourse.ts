import {Lexicon} from "./encode"
import {Binding,Focus,Kind as K,Meaning} from "./plastic"
import {clean,cap,Plan} from "./realize"
import {article,clause,root,resolve,key,bare,content,dot,perspective,explain,render,named} from "./syntax"
import {fold} from "./types"

// Resolve the subject boundary by competition over the lexical classes,
// morphology and previously bound phrases. A determiner alone cannot be an
// actor, even if a following plural also happens to be an English verb.
const det=/^(?:the|a|an|my|our|her|his|their|all|every|one|two|three|four|five|six|seven|eight|nine|ten|both|some|many|several|this|that|these|those|your)$/i
const noRole=/^(?:and|or|but|it|he|she|them|him|am|is|are|has|have|if|something|anything|someone|whatever|who|this|then|they|we|that|those|the|there|an|a|as|I|my|his|in|from|now|after|before|please|some|these|for|on|until|with|at|more|why|what|inside the|here|yes|no)$/i
export function usable(p:Meaning){
 if([K.Expression,K.Practice,K.Implication,K.Story,K.Method,K.Form,K.Credit,K.Contrast,K.Query,K.Quantity,K.Change,K.View].includes(p.kind))return true
 if(p.a==="You"&&[K.Property,K.Category].includes(p.kind)||/^(right|wrong|correct|true|false|good|nice|interesting|the earlier|asking you)\b/i.test(p.b)&&[K.Property,K.Category].includes(p.kind))return false
 if(!p.a||p.a!=="you"&&noRole.test(p.a)||p.kind===K.Action&&/^(only|too|no|once|never|say|ask|just|actually|usually|often|always|would|think|maybe|probably|also|very|still|might|may|should|could)$/i.test(p.v))return false
 return true
}
function part(lex:Lexicon,w:string){
 const m=lex.m,k=fold(w),x=Object.hasOwn(m.aliases,k)?m.aliases[k]:undefined
 if(x==null)return 0
 return m.pos[x]??0
}
const auxiliaries=/^(?:can|will|do|does|did|don't|didn't|doesn't|has|have|had)$/i
export function parseEvent(lex:Lexicon,s:string,f:Focus,links:Binding[]):Meaning|undefined{
 const proposed=clause(s,f)
 if(proposed?.kind===K.Name||proposed?.kind===K.Action&&proposed.extra==="can")return proposed
 const t=clean(s).replace(/ (?:any ?more|any longer|instead|after all)$/i,"").replace(/^(?:in (?:my|this|our|the) (?:example|story|game|case|scenario|town|world)|in (?:this|that) situation),? /i,"").replace(/^I(?:'ll| will) /i,"I will ").replace(/^I (?:just|also) /i,"I ").replace(/ (?:another|one) kind of /i," a kind of ").replace(/^(?:at first|until now|previously|right now|now|these days|in fact|for example|usually|sometimes|yesterday|then|actually)[, ]+/i,"").replace(/^(?:I|we) (?:used to |now )/i,"I ")
 if(/^(?:(?:I|we)'(?:d|ve)|you(?:'re| were| did| said| should| got)|that's (?:all|right|it|correct|great|good)|let's|thanks|goodbye|yes|correct|right|aha|exactly|nice work)\b/i.test(t))return
 const reason=t.match(/^(.+?) (?:because|since) (.+)$/i)
 if(reason){
    const main=parseEvent(lex,reason[1],f,links)
    if(main)return {...main,why:reason[2]}
 }
 const transition=t.match(/^(.+?) (?:put|moved?|moves|left|hid|placed|set|kept|took|carried|brought) (.+) (?:near|to|on|under|in|at|into|onto|by|beside|behind|inside) (.+)$/i)
 const direct=clause(t.replace(/\b(is|are|was|were) (?:now|currently|still) (?=(?:in|on|at|inside|near|below|above|behind|under|outside|beside) )/i,"$1 "),f)
 if(direct&&direct.kind!==K.Action&&usable(direct))return direct
 if(direct?.kind===K.Action&&transition&&usable(direct)&&key(direct.a)===key(resolve(transition[1],f)))return baseVerb(lex,direct)
 const parts=t.split(/\s+/)
 const d=+det.test(parts[0])
 if(d&&parts.length<=2)return
 if(!d&&direct&&usable(direct))return baseVerb(lex,direct)
 if(/^(?:here|we|there\b|it|not|as|never|today|for|you|tell|they|once|please|in|on|let's|try|when|who|what|that's|that's|i'm|remember|i|first|at|ask|yes|no|explain|but|an?y|use|one|someone|anyone)\b/i.test(t))return
 let high=1.9,m:Meaning|undefined
 for(let i=d+1;i<Math.min(parts.length,d+5);i++){
   const actor=parts.slice(0,i).join(" ")
   const verb=fold(parts[i])
   if(!/^[a-z'-]+$/.test(verb)||/^(and|or|but|as|it|in|of|on|for|to|with|that|this|near|by|if|too|about|only|very|also|just|from|at|when|before|because|was|is|are|after|then|their|my|why|does|have|had)$/.test(verb)||det.test(verb))continue
   if(/[,.?!:;]|\b(and|or|for|but|on|with|from|of|as|at|so|is|in|was|has|to|it)\b/i.test(actor))continue
   const target=bare(actor)
   const v=root(verb),types=part(lex,v)|part(lex,verb)
   const known=links.some(p=>key(p.a)===key(target)&&p.kind!==K.Practice)
   const noun=part(lex,target)&1
   const marked=/[a-z](?:s|ed)$/.test(verb)||v!==verb||auxiliaries.test(verb)
   const agreement=/s$/.test(parts[i-1])||/^(?:people|mice|children|feet|women|men|geese|they)$/i.test(parts[i-1])
   const score=1.7*Number(!!(types&2))+1.45*Number(marked)+.55*noun+.75*Number(known)+.5*Number(d||named(target))+.7*Number(agreement&&!marked)-.53*(i-d-1)-Number(!marked&&!agreement&&!!(types&1))
   if(score<=high||!marked&&!(types&2))continue
   const frame=clause("Subject "+parts.slice(i).join(" "),{})
   if(!frame||frame.kind!==K.Action)continue
   m={...frame,a:resolve(actor,f)}
   if(usable(m))high=score
   else m=undefined
 }
 const picked=m??(direct&&usable(direct)?direct:undefined)
 return picked?baseVerb(lex,picked):undefined
}
function baseVerb(lex:Lexicon,p:Meaning){
 if(p.kind!==K.Action||!p.extra)return p
 const verb=fold(p.extra)
 const candidate=lex.m.exceptions[verb]
 if(typeof candidate==="string"&&part(lex,candidate)&2&&candidate!==verb)return {...p,v:candidate}
 if(/(?:ed|ing)$/.test(verb)&&!(part(lex,p.v)&2)&&(part(lex,p.v+"e")&2))return {...p,v:p.v+"e"}
 return p
}
export function agentIn(question:string,links:Binding[],f:Focus){
 const t=clean(question).replace(/^(?:(?:who|where|when|what(?: \w+)?|why|which|how) )?(?:do|does|can|will|would|did|is|are|was|were|has|have|had) /i,"")
 if(t===question)return
 const s=t.replace(/^(?:a|the|an) /i,"")
 const pronoun=s.match(/^(?:he|she|him|her|it|they|them|i|we|you)\b/i)?.[0]
 if(pronoun)return /^i|^we$/i.test(pronoun)?"you":resolve(pronoun,f)
 const tokens=s.split(" ")
 for(let i=Math.min(tokens.length,7);i>=1;i--){
   const left=tokens.slice(0,i).join(" ")
   const p=links.find(t=>key(t.a)===key(left)&&usable(t)&&t.kind!==K.Form)
   if(p)return p.kind===K.Name&&p.a!=="you"?p.b:p.a
 }
 if(named(tokens[0])||/^(?:why|does|did|can|will|who does|who did) /i.test(question))return tokens[0]
}
export function assignments(s:string):Meaning|undefined{
 const m=clean(s).replace(/^(?:i|we) also /i,"I ").match(/^(?:i|we) (?:really |now |still )?(want|need|prefer|would like)(?: to have)? (?:now |actually )?(.+)/i)
 if(!m||/^(?:to |you |help|advice|a friend|a story|something |someone |anything |a question)/i.test(m[2])||/\bor\b/.test(m[2]))return
 const v=fold(m[1])==="would like"?"want":fold(m[1])
 const target=m[2].match(/^(.*?) (?:for|to make|to build|to repair) (.+)$/i)
 return {kind:K.Action,a:"you",v,b:target?.[1]??m[2],scope:target?bare(target[2]):undefined,extra:v}
}
export function contextLabel(s:string){
 const m=clean(s).replace(/^(?:i|we) also /i,"I ").match(/(?:^|[,.] )(?:I'm |I am |we are |we're |I |we |let's )(?:going to |want to |need to |plan to )?(?:make|making|build|building|create|creating|work on|working on|design|designing|fix|fixing|repair|repairing|prepare|preparing|plan|planning) (.+?)(?:,|$)/i)
 return m?bare(m[1]):undefined
}
export function askingFor(q:string,links:Binding[],f:Focus){
 const s=fold(q),out:Plan[]=[]
 const request=s.match(/^(?:what|which)(?: (?:color|tools?|kind|type|one|things?|materials?|supplies|sort))? (?:do|did|would) (?:we|i) (want|need|prefer|like)(.*)$/)
 const add=(text:string,move:string,score:number,fact?:Binding)=>out.push({text,move,score,fact})
 if(request){
   const goal=bare(request[2].trim().replace(/^(?:(?:to|for) )?(?:(?:make|build|fix|create|knit|repair|assemble) )?/i,"").replace(/^(?:now|before|again|originally|still|earlier|first)$/i,""))
   const v=request[1],context=goal||content(request[2].replace(/\b(?:now|before|again|originally|still|earlier|first|to|make|build|do)\b/g,"")).join(" ")||f.activity
   const records=links.filter(p=>p.a==="you"&&p.kind===K.Action&&p.v===v)
   const previous=/\b(?:before|originally|earlier|first|used to)\b/i.test(q)
   const scoped=records.filter(p=>!context||!!p.scope&&dot(p.scope,context)>0||dot(p.b,context)>0)
   const hit=scoped[previous?1:0]
   if(hit)add(cap(render(hit))+(context&&hit.scope?" for "+article(hit.scope):""),"active intention",16,hit)
   else if(context&&records.length)add("I don't know what you "+v+" for "+article(context)+" yet.","missing context",15)
 }
 const inverse=q.match(/^(what|who|which (?:one|item|object|thing)) (?:is|was|are|were) (.+)$/i)
 if(inverse){
   const k=key(inverse[2])
   for(const p of links){
     const target=p.kind===K.Location?p.v+" "+p.b:p.kind===K.Property?p.b:""
     if(target&&key(target.replace(/\b(?:still|now|also|currently) /gi,"").replace(/ (?:now|too)$/i,""))===k)add(explain(p),"find by attribute",12,p)
   }
 }
 return out
}
