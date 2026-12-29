import {Focus,Binding,Kind as K,Meaning} from "./plastic"
import {fold} from "./types"
import {clean,cap,Plan} from "./realize"
import {key,content,dot,perspective} from "./syntax"

type Dimension="time"|"cost"|"distance"|"rating"|"weight"
type Value={n:number,raw:string}
type Attribute={limit?:Value,values:(Value|undefined)[],direction?:number}
export type Decision={options:string[],evidence:Partial<Record<Dimension,Attribute>>,criterion?:Dimension,answer?:string}
const channels:Record<Dimension,RegExp>={
 time:/\b(?:time|minutes?|mins?|hours?|hrs?|seconds?|days?|long|fastest|quicker|quickest|shortest|longest|slowest|duration|deadline|faster|sooner)\b/i,
 cost:/\$|\b(?:costs?|prices?|budget|dollars?|bucks?|euros?|cheap\w*|afford\w*|expensive|spend|money|pay|priciest)\b/i,
 distance:/\b(?:distance|miles?|kilometers?|km|closer|closest|further|farthest|nearest|furthest|far)\b/i,
 rating:/\b(?:rating|stars?|points?|scores?|rated|rates)\b/i,
 weight:/\b(?:weight|weighs?|pounds?|grams?|kg|heavier|lighter|lightest|heaviest)\b/i
}
const units:Record<string,[Dimension,number]>={
 second:["time",1/60],min:["time",1],minute:["time",1],hour:["time",60],hr:["time",60],day:["time",1440],
 dollar:["cost",1],buck:["cost",1],star:["rating",1],point:["rating",1],mile:["distance",1.609344],
 kilometer:["distance",1],km:["distance",1],pound:["weight",453.59237],gram:["weight",1],kg:["weight",1000]}
const numbers:Record<string,number>={a:1,an:1,one:1,two:2,three:3,four:4,five:5,six:6,seven:7,eight:8,nine:9,ten:10,fifteen:15,twenty:20,thirty:30,forty:40,fifty:50,sixty:60,ninety:90}
const dimension=(s:string)=>(Object.keys(channels) as Dimension[]).find(d=>channels[d].test(s))
function measurements(s:string,hint?:Dimension){
 const pattern=/(\$\s*)?\b(\d+(?:\.\d+)?|an?|one|two|three|four|five|six|seven|eight|nine|ten|fifteen|twenty|thirty|forty|fifty|sixty|ninety)(?:[ -]?(minutes?|mins?|hours?|hrs?|seconds?|days?|dollars?|bucks?|miles?|kilometers?|km|pounds?|grams?|kg|stars?|points?))?\b/gi
 const values:{index:number,dimension:Dimension,value:Value}[]=[]
 for(const m of s.matchAll(pattern)){
   const n=Number(m[2])||numbers[fold(m[2])]||0
   const unit=m[3]?units[fold(m[3]).replace(/s$/,"")]:undefined
   const d=m[1]?"cost":unit?.[0]??dimension(s)??hint
   if(!d||!unit&&!m[1]&&(!/^\d/.test(m[2])||/^\s*(?:or|of)\b/i.test(s.slice(m.index!+m[0].length))))continue
   if(/^(?:a|an)$/i.test(m[2])&&/^\s+[a-z]+/i.test(s.slice(m.index!+m[0].length))&&!/^\s+(?:to|left|remaining|free|available|for|at|on|in|or|and)\b/i.test(s.slice(m.index!+m[0].length)))continue
   values.push({index:m.index!,dimension:d,value:{raw:m[0],n:n*(unit?.[1]??1)}})
 }
 return values
}
export function method(s:string):Meaning|undefined{
 const p=clean(s).match(/^(?:if|when|whenever) (.+?)[,;] (?:you (?:can|should) |please |always )?(?:pick|prefer|choose|recommend|go with|suggest) (.+)$/i)
 if(!p)return
 const target=fold(p[2]),d=dimension(target)
 if(!d)return
 const more=/\b(?:more|most|higher|highest|longest|slowest|heaviest|furthest|farthest|priciest|max\w*)\b/.test(target)
 const less=/\b(?:less|least|lower|lowest|quickest|fastest|shortest|lightest|closest|nearest|cheapest|min\w*)\b/.test(target)
 if(more===less)return
 return {a:p[1],kind:K.Method,b:p[2],v:more?"maximize":"minimize",extra:d}
}
function which(s:string,items:string[]){
 const v=fold(s)
 if(/\b(?:first one|former|the first)\b/.test(v))return 0
 if(/\b(?:second one|latter|the second|the other)\b/.test(v))return 1
 const bag=new Set(content(s))
 const matches=items.map(o=>content(o).reduce((r,k)=>r+(bag.has(k)?1:0),0))
 return matches[0]===matches[1]?-1:matches[0]>matches[1]?0:1
}
function pairs(q:string){
 const s=q.replace(/ for (?:a|the|our|my) \w+$/i,"").replace(/\s+(?:if|when|given|provided|for (?:a |my |the )?)(?:I |we |you |my |our ).*$/i,"").replace(/^[^,]*,\s*(?=[^,]+ (?:or|versus) )/,"")
 const m=s.match(/\bbetween (.+?) and (.+)$/i)??s.match(/(?:^|\b(?:either|choose|pick|decide on|take|get|buy|try|use|go with|have|do|recommend|suggest|prefer|considering) )([^,;:.?]{1,55}) (?:or|versus|vs\.?) ([^,;:.?]{1,55})$/i)
 if(!m)return
 const items=m.slice(1).map(item=>clean(item.split(/\b(?:between|choose|either|pick|buy|get him|get her|have|take|want|use|should I|could|considering|trying to decide|what about|go with|choose from|recommend)\s+/i).at(-1)!).replace(/^(?:get|take|choose|pick|go with|go to) /i,"").replace(/(?: for | that (?:takes?|costs?) | at | in | takes? | costs? )(?=\$?\d+).*$/i,"").trim())
 if(items.some(x=>!x||x.split(" ").length>7)||key(items[0])===key(items[1]))return
 return items
}
const describe=(d:Dimension,s:string)=>({time:"takes ",cost:"costs ",distance:"is ",weight:"weighs ",rating:"has "}[d])+s
const ask=(d:Dimension,o:string)=>({time:"How long does "+o+" take?",cost:"How much does "+o+" cost?",distance:"How far away is "+o+"?",weight:"How much does "+o+" weigh?",rating:"How is "+o+" rated?"}[d])
export const supplied=(s:string,text:string)=>{const d=dimension(text);return !!d&&measurements(s).some(e=>e.dimension===d)}
export function deliberate(input:string,q:string,f:Focus,old:Focus,links:Binding[],clarify:number){
 const plans:Plan[]=[],add=(text:string,move:string,score:number,fact?:Meaning)=>plans.push({text,move,score,fact})
 const s=fold(q)
 if(/^(?:i'll |let's (?!move on|change|talk about something)|i decided|i've decided|thanks|thank you|i am making|i'm making|help me write|write |tell me|who |where |talk about|new subject|can you write|what is (?:a |an |the meaning))/.test(s)){
   delete f.decision;delete f.goal;return plans
 }
 if(/\b(?:change (?:the )?(?:topic|subject)|talk about something else|forget (?:that|it)|never mind|move on|different question)\b/.test(s)){
    delete f.decision;delete f.goal;delete f.asked
    add("Sure. What else is on your mind?","change focus",10);return plans
 }
 if(/^(when|whenever|if) /.test(s)&&/\b(ask|say|suggest|choose|recommend|prefer|pick)\b/.test(s))return plans
 if(/\b(?:difference|differ|connection|relationship|distinguish|distinction|link|similarity)\b/i.test(s)&&/\bbetween\b/.test(s))return plans
 const options=pairs(q)??input.split(/(?<=[.!?])\s+/).map(x=>pairs(clean(x))).find(Boolean)
 const change=options&&!/^(?:are |is |was |does |can |which (?:is|was|were|are|came|one|person) |who |what (?:was|is|came) )/.test(s)
 if(change){
    f.decision={options,evidence:{}};f.goal=input
    add("What matters most to you in choosing between "+options.join(" and ")+"?","clarify choice",clarify+6)
 }
 if(/\b(?:choose|pick|decide|decision|gift|present|recommend|advice)\b/.test(s)&&!f.decision){
   f.goal=q;add("What options are you considering?","clarify options",clarify+4)
 }
 if(!f.decision)return plans
 const task=f.decision=structuredClone(f.decision),items=task.options
 const hint=dimension(old.reply??"")
 let relevant=!!change||/^(why|which|so|what (?:do you (?:think|suggest)|if|about|would)|how about|yes|no|can you decide|your (?:pick|choice))\b/i.test(q)||which(q,items)>=0
 const evidence=task.evidence
 for(const part of input.split(/[,;!?]|\.\s+|\s+(?:but|and|while|whereas|or|versus|vs\.?)\s+/i)){
   const data=measurements(part,hint)
   for(const {index,dimension:d,value} of data){
      if(/^\d+$/.test(value.raw)){
         const unit=evidence[d]?.values.find(x=>x)?.raw.match(/\b([a-z]+)\s*$/i)?.[1]
         if(unit){value.raw+=" "+unit;value.n*=units[fold(unit).replace(/s$/,"")]?.[1]??1}
      }
      const opt=which(part,items)
      const asLimit=/\b(?:budget|limit|only have|no more than|can spend|i have|i've got|i can|under|within|at most|available|to spare)\b/i.test(part.slice(0,index))
      const row=evidence[d]??={values:[]}
      if(asLimit||opt<0){row.limit=value;task.criterion=d}
      else row.values[opt]=value
      relevant=true
   }
 }
 if(!relevant&&(!dimension(q)||!/\b(prefer|care|matter|want|best|cheap|important)\w*/i.test(q))){
   if(/^(?:what is|who|where|tell me|how do|explain|a |an |my |i am |hi|hello|thanks)/i.test(q)){delete f.decision;delete f.goal}
   return plans
 }
 const priority=q.split(/ more than | over | rather than /i)[0].split(/\b(?:but|instead|rather|care about|focus on|more about)\s+/i).at(-1)??q
 const cue=dimension(priority)
 if(cue&&/\b(?:matter\w*|priority|important|care|focus|want|prefer|choose|cheapest|shortest|nearest|quickest|cheaper|faster|lighter|highest|lowest|best|longest)\b/i.test(q)){
    task.criterion=cue
    const row=evidence[cue]??={values:[]}
    row.direction=/\b(?:higher|highest|longest|farthest|heavier)\b/i.test(priority)?1:-1
 }
 const methods=links.filter(t=>t.kind===K.Method&&t.extra)
 const applied=methods.map(t=>({t,sim:dot(t.a,f.goal+" "+q)})).sort((a,b)=>b.sim-a.sim).find(m=>m.sim>.3)?.t
 if(applied){
    const d=applied.extra as Dimension
    if(Object.hasOwn(channels,d)){
       task.criterion=d
       const row=evidence[d]??={values:[]}
       row.direction=applied.v==="maximize"?1:-1
    }
 }
 const dims=Object.keys(evidence) as Dimension[]
 const veto=items.map((_,i)=>dims.find(d=>{
   const row=evidence[d]!,v=row.values[i]
   return row.limit&&v&&(d==="rating"?v.n<row.limit.n:v.n>row.limit.n)
 }))
 if(veto.every(Boolean)){
    add("Neither option fits all your limits. Which limit could change?","infeasible",15);return plans
 }
 const target=task.criterion??dims[0]
 if(target){
   const d=veto.find(Boolean)??target ,row=evidence[d]!,v=row.values
   const missing=[0,1].filter(i=>!v[i])
   const prefix=row.limit?"With "+row.limit.raw+(d==="rating"?" as a minimum":" as your limit")+", ":""
   if(v[0]&&v[1]){
     const better=veto[0]?1:veto[1]?0:(v[0].n-v[1].n)*(row.direction??(d==="rating"?1:-1))>0?0:1
     const other=1-better
     if(v[0].n===v[1].n)add("Both come to "+v[0].raw+". What else matters to you?","tie",14)
     else{
       const reason=items[better]+" "+describe(d,v[better]!.raw)+" and "+items[other]+" "+describe(d,v[other]!.raw)
       const recommendation=prefix+"I'd choose "+items[better]+". "+cap(reason)+"."
       task.answer=recommendation
       add(/^why\b/i.test(q)?"Because "+reason+(row.limit?". Your limit is "+row.limit.raw:""):recommendation,applied?"apply learned criterion":"compare quantities",15,applied)
     }
   }else if(missing.length===1){
      const i=missing[0],j=1-i
      const lead=veto[j]?cap(items[j])+" exceeds your limit. ":""
      add(lead+ask(d,items[i]),"missing quantity",14)
   }else add( prefix+ask(d,"each option").replace(/^H/,prefix?"h":"H"),"ask for values",13)
 }else if(!change&&task.answer)add(task.answer,"explain decision",10)
 return plans
}
