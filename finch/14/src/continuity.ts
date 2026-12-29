import {Focus,Kind as K,Meaning,Binding} from "./plastic"
import {cap,clean,Plan} from "./realize"
import {content,key,explain,dot,render,perspective,resolve} from "./syntax"
import {fold} from "./types"

// A conversation boundary is a numerical offset. No transcript is needed
// to distinguish today's observations from earlier learned projections.
export function recall(q:string,links:Binding[],old:Focus,f:Focus,local:number){
 const s=fold(q),plans:Plan[]=[]
 const say=(text:string,score:number,fact?:Meaning)=>plans.push({text,score,move:"resume topic",fact})
 const about=/\b(?:about me|told you about myself|know me|my interests|do i like|about myself)\b/.test(s)
 const recap=/(?:^(?:what have i (?:said|told)|what did i tell)|have we met before)|\b(?:what (?:have we|did we|have i|did i|have you|do you) (?:just |already |ever |both |recently )?(?:learn|talk|discuss|teach|cover|tell|say|remember|know)|what (?:was|were) we (?:discussing|talking)|what .{1,20} about me|remind me what|sum(?:marize| up) (?:our|what|the)|recap|have we (?:ever |already )?(?:talked|discussed)|tell me (?:one |some)?thing (?:you remember )?about me)\b/.test(s)
 const discussed=q.match(/(?:talk(?:ed)? about|discuss(?:ed)?|told? you about|learned? about|remember about|know about) (.+?)(?: before| earlier| today| last time| already)?$/i)?.[1]
 if(/^(?:what did i just say|what did i just tell you|repeat what i just said)$/i.test(s))return plans
 if(recap||/^what (?:was|is) (?:our|my|that|the) story about/.test(s)||about&&/^what (?:is|are) /.test(s)){
    const seen=new Set<string>()
    const topic=discussed&&!about&&!/^(?:today|before|earlier|last time|already|in this chat)$/i.test(discussed)?discussed:""
    const list:Binding[]=[]
    for(const p of links){
       if(p.scope==="inferred"||![K.Preference,K.Name,K.Action,K.Property,K.Location,K.Category,K.Prevention].includes(p.kind))continue
       if(about&&p.a!=="you"&&!/^my /i.test(p.a))continue
       if(!topic&&!about&&/\b(?:today|in this chat|just now|this time)\b/.test(s)&&p.index<local)continue
       if(topic&&!content(topic).every(t=>content(render(p)).includes(t)))continue
       const field=key(p.a)+(p.a==="you"?"/"+p.v:"")
       if(seen.has(field)||/^you (?:are you|said|ask|think|tell)/i.test(render(p)))continue
       seen.add(field)
       list.push(p)
       if(list.length>=(/\bone\b/.test(s)?1:3))break
    }
    if(list.length){
       say((/^have we /.test(s)?"Yes. ":"")+list.reverse().map(p=>explain(p)).join(". "),16,list.at(-1))
    }else if(topic)say("I don't remember discussing "+perspective(topic)+". What would you like to know?",10)
 }
 if(/^(?:how (?:can|do|would) (?:I|we|you) (?:identify|recognize|spot|tell)|what (?:is|does|are|do) .+? (?:look like|like)|(?:describe|what is|tell me about|what are) )/i.test(q)){
    const noun=q.replace(/^(?:(?:how (?:can|do|would) (?:I|we|you) (?:identify|recognize|spot|tell)|what (?:is|does|are|do)|describe|tell me about) )/i,"").replace(/ (?:look like|like)$/i,"")
    const entity=resolve(noun,f),facts=links.filter(p=>key(p.a)===key(entity)&&p.kind!==K.Exclusion)
    const known=facts.find(p=>p.kind===K.Category)
    const functionOf=facts.find(p=>p.kind===K.Action&&p.b&&!/\b(?:not|never)\b|n't|ed$/.test(p.extra??"")&&(p.extra==="can"||p.extra?.endsWith("s")))
    if(known){
       const item=functionOf&&functionOf.b!==known.b?". "+cap(render(functionOf,"it")):""
       say(explain(known)+item,14,known)
    }else if(functionOf)say("I know that "+render(functionOf)+". I don't have a fuller description yet.",10,functionOf)
 }
 if(/^why (?:that|this|so|is that|would that be|do you (?:think|say) (?:so|that))/.test(s)&&old.claim?.why)say("Because "+perspective(old.claim.why),17,old.claim)
 return plans
}
function makeDraft(message:string,short=false){
 const core=message.replace(/^that /i,"").replace(/^i /,"I ")
 return short?cap(core)+".":"Hey, I wanted to let you know "+core+"."
}
export function wording(input:string,q:string,f:Focus,old:Focus){
 const s=clean(input.split(/(?<=[.?!”])\s+/).at(-1)??input),target=s.match(/\b(?:let (?:them|her|him|you|my [\w-]+|(?!me\b|us\b|if\b|whether\b|when\b|that\b|why\b|how\b|which\b|who\b|a\b|the\b|you\b)[A-Z][a-z]+) know|(?:tell|text|write to|email|message) (?:them|her|him|my [\w-]+|(?!me\b|us\b|if\b|whether\b|when\b|that\b|why\b|how\b|which\b|who\b|a\b|the\b|you\b)[A-Z][a-z]+) (?:that )?|(?:text|message|note|letter|email) (?:saying|explaining|to say|to explain) )\s*(.+?)(?:[?.!]|$)/i)
 const prior=old.draft
 const plans:Plan[]=[]
 const add=(text:string)=>plans.push({text,move:"draft message",score:17})
 if(target&&!/^(?:message|email|text) (?:from|to|in|about|with|for|of|on|near|by|at|under|inside)\b/i.test(target[0])&&target[1].length>3&&!/^(?:before|after|about|something|what|why|how|where|when|if|to|a )\b/i.test(target[1])&&/\b(?:how|write|help|want|need|trying|word|say|tell|can|could|would|idea|message|email|text)\b/i.test(s)){
    f.draft=clean(target[1]).replace(/\b(him|her|them)\b/gi,x=>/\b(?:tell|text|let|message|email) (?:him|her|them) /i.test(s)?"you":x);f.theme="message"
    const option=f.draft.match(/^(.+?) and (?:suggest|propose|offer) (.+?)(?: instead)?$/i)
    add("How about “"+(option?cap(option[1])+". How about "+option[2]+" instead?":makeDraft(f.draft))+"”")
 }else if(prior&&/\b(?:shorter|short|concise|brief|briefer|simpler|friendly|warmer|softer|nicer|formal|casual|polite)\b/i.test(q)){
    const short=/\b(?:shorter|short|concise|briefer|brief|simpler)\b/i.test(q)
    const formal=/formal|polite/i.test(q)
    add("“"+(formal?"Hello. I wanted to let you know "+prior+". Thank you for understanding.":short?makeDraft(prior,true):"Hey, I hope you're doing well. "+makeDraft(prior,true)+" Thanks for understanding.")+"”")
 }else if(prior&&!/\b(?:message|write|text|it|email|draft)\b/i.test(q))delete f.draft
 return plans
}
