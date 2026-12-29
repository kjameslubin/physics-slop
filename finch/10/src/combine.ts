import type {Lexicon} from "./encode"
import {Binding,Kind as K,hash,Work} from "./plastic"
import {fold} from "./types"
import {Plan,cap,clean} from "./realize"
import {content,key,render,perspective,bare,root} from "./syntax"

// Accumulate evidence for a short response that uses more than one
// proposition. The sentence planner and the answer selector share roles.
export function speechWeights(){
 const groups={
   join:"combine together both summarize recap summary list pair one_sentence one_line full_sentence say_both name_both one_short",
   credit:"acknowledge thank thanks grateful appreciate recognition credit acknowledge gratitude appreciation thanking",
   recipient:"him her them each both everyone team two",
   action:"write help compose send suggest say tell put give phrase mention draft make name explain describe",
   audience:"speech message note email card text letter program introduction announcement reply",
   ask:"what who which how can would could should",
   fact:"happen happened did does done doing each roles summary summarize work remember story",
   away:"instead mistake wrong different actually example change switch",
   choice:"choose rather options prefer better best",
 }
 const edges:number[][]=[]
 for(const [label,list] of Object.entries(groups))for(const w of new Set(list.split(" ")))edges.push([hash(w),hash(label),1])
 for(const [move,weights] of Object.entries({
    collect:{join:5,action:1,ask:.8,fact:1.7,choice:-4},
    gratitude:{credit:4,action:1.5,recipient:1.6,audience:1.3,ask:1,away:-1},
    draft:{audience:3.8,action:1.7,join:1,ask:1,fact:.5}
 }))for(const [feature,strength] of Object.entries(weights))edges.push([hash(feature),hash("act:"+move),strength])
 return edges
}
function activation(lex:Lexicon,q:string){
 const w=fold(q).replace(/[.,!?:]/g,"").split(/\s+/)
 const x=new Set([...w,...w.slice(1).map((t,i)=>w[i]+"_"+t)].map(hash))
 const h=new Map<number,number>()
 for(const [a,b,v] of lex.m.speech!)if(x.has(a))h.set(b,Math.max(h.get(b)??0,v))
 const result=new Map<number,number>()
 for(const [a,b,v] of lex.m.speech!)if(h.has(a))result.set(b,(result.get(b)??0)+h.get(a)!*v)
 return (m:string)=>(result.get(hash("act:"+m))??0)*lex.m.dialogue!.combine
}
function gerund(v:string){
 if(/ie$/.test(v))return v.slice(0,-2)+"ying"
 if(/[^e]e$/.test(v)&&!/^(see|be|dye)$/.test(v))return v.slice(0,-1)+"ing"
 if(/^(get|set|let|run|put|cut|begin|win|sit|plan|swim|stop|drop|shop|wrap|fit|dig|forget|admit|send off)$/.test(v))return v+v.at(-1)+"ing"
 return v+"ing"
}
const plain=(m:Binding)=>m.kind===K.Action&&m.b.length>0&&m.b.length<75&&
 /^[a-z'-]+$/i.test(m.v)&&!/^(?:ask|say|tell|think|want|see|feel|need|be|like|wish|seem|sound|wonder|have|mean|explain|know|believe|understand|guess|expect|hope|try|suppose|write_to|call|make_up|keep|go|is|am|were|look|leave|remember|suggest|love)$/.test(m.v)&&
 !/^(?:you|she|he|it|that|there|this|the answer|someone|them|they|one|what|we|us|things|everyone|i|me|my|a|an)$/i.test(m.a)&&
 !/not\b|n't|never|can|will/.test(m.extra??"")&&!/\b(?:she|he|because|unless|while|which|who|yet|and then|when|that)\b/i.test(m.b)
function actionLine(m:Binding){
 return gerund(m.v)+" "+perspective(m.b)
}
export function combine(lex:Lexicon,q:string,links:Binding[],state:Work):Plan[]{
 const past=state.focus.experience?.past??[]
 const acts=activation(lex,q),text=fold(q)
 const askBoth=acts("collect")>=5.6||/^(?:say|put|tell|list|combine|use) (?:them |it )?(?:both|those|these|the two|that in one|together)/i.test(text)
 const thank=acts("gratitude")>=5.4
 const drafting=acts("draft")>=5.45
 const two=/\b(?:who|what|which)\b.*\b(?:and|but) (?:who|which|what)\b/i.test(q)
 const first=state.focus.start??state.blocks.length
 const summary=/^(?:please )?(?:what (?:has )?happened|who did what|can you recap|what do we know|what do you remember)(?: here| in (?:this|the) story| so far)?$/i.test(q)
 const info=q.match(/^(?:what (?:can you (?:tell me|say)|do (?:you|we) (?:know|remember)) about|tell me about|what (?:happened|was|went on) with) (.+)$/i)
 if(!thank&&!drafting&&!two&&!summary&&!askBoth&&!info)return []
 if(/^(?:thank you|thanks|no|yes|hey|hello)\b/i.test(q)&&!/\?/.test(q))return []
 const recent=links.filter(p=>p.index>=first&&plain(p)&&p.scope!=="inferred").sort((a,b)=>b.index-a.index).slice(0,20)
 const mention=(p:Binding,s:string)=>key(p.a)===key(s)||key(p.b)===key(s)
 const evidence=info?recent.filter(p=>mention(p,info[1])):recent
 if(!evidence.length)return []
 const words=new Set(content(q))
 const hit=(s:string)=>content(s).some(t=>words.has(t))
 const previous=past.slice(-2).map(t=>t.reply).join(" ")
 const score=(p:Binding,i:number)=>5*Number(hit(p.a))+5*Number(hit(p.b))+3*Number(hit(p.v))+2*Number(previous.includes(render(p)))+1/(i+1)
 const ranked=evidence.map((p,i)=>({p,score:score(p,i)})).sort((a,b)=>b.score-a.score)
 const a=ranked[0].p
 let b=ranked.slice(1).find(({p})=>p.v!==a.v||!mention(p,a.a)||key(p.b)!==key(a.b))?.p
 if(!b&&!info&&!summary&&!thank)return []
 if((thank||drafting)&&!askBoth&&b&&!hit(a.a)&&!hit(a.b)&&!/\b(?:both|each|two|them|everyone|what they did|their|team)\b/i.test(q))return []
 if(info&&b&&!mention(b,info[1]))b=undefined
 const chosen=[a,...b?[b]:[]].sort((m,n)=>m.index-n.index)
 const lines=chosen.map(p=>render(p))
 const joined=lines.length===2?lines[0]+", and "+lines[1]:lines[0]
 let result=cap(joined)+".",move="combine answers"
 if(thank&&/\b(?:thank|thanks|grateful|appreciate|thanking)\b/i.test(text)){
   const message=chosen.map((p,i)=>perspective(p.a)+", "+(i?"thank you":"thanks")+" for "+actionLine(p)+".").join(" ")
   result="You could say “"+message+"”"
   move="compose thanks"
 }else if(drafting||thank){
   result="How about “"+cap(joined)+".”"
   move="compose a note"
 }
 return [{text:result,move,basis:"I put together what you told me. "+lines.map(s=>cap(s)+".").join(" "),score:info?13:summary?14:21}]
}
