import {see,weave} from "./weave"
import {assess,consequence} from "./audience"
import {demonstrate,transpose} from "./analogyPath"
import {recordEffects} from "./effect"
import {develop} from "./develop"
import {observe,generate,responseToMove} from "./voice"
import {respond} from "./turn"
import {propose,listen,closing} from "./initiative"
import {fill,inquiries} from "./curiosity"
import {pool,association,predicateRule,route} from "./pool"
import {byDemonstration,responseDemo} from "./apprentice"
import {correction,acquireStyle} from "./surface"
import {combine} from "./combine"
import {comparative} from "./compare"
import {extractAnswer,teachAnswer} from "./extract"
import {afterReply,alternative,restatement} from "./reword"
import {instance,adapt,decide,remember,visible} from "./experience"
import {attribute,observation,viewpoints} from "./viewpoint"
import {quantify,projectScalar,countAnswer} from "./quantity"
import {supported} from "./answers"
import {recall,wording} from "./continuity"
import {outcomes,projectGoal,purpose as purposeOf} from "./purpose"
import {placement,locationQuestion} from "./space"
import {modelQuestion,questionWeights,answerByExample} from "./question"
import {credit,teachChoice,attend,mirror} from "./evidence"
import {usable,parseEvent,agentIn,assignments,contextLabel,askingFor} from "./discourse"
import {styleLesson,style,showForm,inductionFromDiscussion} from "./lessons"
import {current,converseAbout} from "./situation"
import {narrate} from "./story"
import {explained,writeRoutes,induction,infer,related,showRule,causeDetail} from "./relations"
import {deliberate,method} from "./deliberation"
import {exposure,readout} from "./exposure"
import {instruction,moves,recordMove} from "./policy"
import {teachingPair,derive,relationQuestion,showConstruction,instantiate} from "./construction"
import {Lexicon,Context} from "./encode"
import {Trace,fold,tokens} from "./types"
import {Sparse,Focus,Kind as K,Work,activate,Meaning,project,Binding} from "./plastic"
import {clean,cap,Plan,realize} from "./realize"
import {namedModal,clause,root,key,perspective,render,article,resolve,bare,dot,content,namedSubject,explain,named,third} from "./syntax"

const wh=/^(?:what|how|which|who|where|when|why|did|do|does|is|are|was|were|should|will|would|could|can|have|has|tell me|explain|describe|give me|ask me|remind me|say|show|list|name|give|summarize|suggest|write)\b/i
const simplify=(s:string)=>clean(s).replace(/[“”"]/g,"").replace(/^(?:(?:and|ok(?:ay)?|well|actually|so|then|hey|also|but|wait|no|please|finch|right)[, ]+)+/i,"")
  .replace(/^(?:while|after|before) .+?, /i,"")
  .replace(/^(?:the fact is that|in fact|in reality|actually)[, ]+/i,"")
  .replace(/ (?:actually|really|still) (?=(?:in|at|under|inside|on|by|near|[a-z]+ )\b)/i," ")
  .replace(/^(?:hi|hello|hey)[, ]+(?=I\b|my name is)/i,"")
  .replace(/^(?:can|could|would|will) you (?:please )?(?:tell me |explain |remind me )?/i,"")
  .replace(/^(?:tell me|explain|remind me) (?=why|what|where|how|when|which|if|who)/i,"")
  .replace(/^(?:does|would|did) (?:that|this|it) (?:also )?mean (?:that )?(.+?) (is|was|are|were) (.+)$/i,"$2 $1 $3")
  .replace(/^(?:how|why) do you (?:know|think) (?:that )?(.+?) (?:is|was) (an? .+)$/i,"why is $1 $2")
  .replace(/^why (?!is |are |was |were |did |does |do |can |should |would )(.+?) (is|are|was|were) (.+)$/i,"why $2 $1 $3")
  .replace(/^(who|what|when|where) (?:did I (?:say|tell you)|do you think) /i,"$1 ")
  .replace(/^(?:in your own words|one more time|(?:and )?by the way),? /i,"")
  .replace(/^(what|who|where|how|why)'s /i,"$1 is ")
  .replace(/^(did|does|do) you (?:know|remember) (?:whether |if )?/i,"")
  .replace(/^(what|who|where) (?!do |does |did |would |will |might |can )(.+) (is|are)$/i,"$1 $3 $2")
const withReason=(s:string,why?:string)=>s+(why?" because "+perspective(why):"")
const subjectTag=(v:string)=>/^(i|me|mine|us|we|myself)$/i.test(v)?"you":v
const equivalent=(a:string,b:string)=>key(a)===key(b)||key(a)===key(subjectTag(b))
const contains=(sentence:string,phrase:string)=>(" "+fold(sentence)+" ").includes(" "+fold(phrase)+" ")
function family(subject:string,links:Binding[]){
 const open=[subject],proof=new Map<string,number>([[key(subject),0]])
 for(let i=0;i<open.length;i++){
   const current=key(open[i]),seen=new Set<string>()
   for(const p of links){
     if(key(p.a)!==current||p.kind!==K.Category)continue
     const category=bare(p.b).split(/\s+/).at(-1)!,k=key(category)
     if(!proof.has(k)&&!seen.has(k)){proof.set(k,proof.get(current)!+1);open.push(category);seen.add(k)}
   }
 }
 return proof
}
const tense=(a:string,v:string)=>a==="you"?v:third(v)
const phrases=(s:string)=>s.replace(/^(I meant|I mean|sorry,? I meant) (?:that )?/gi,"").replace(/’/g,"'").replace(/\s+/g," ").trim().split(/(?<=[?!.])\s+(?=[\p{Lu}\p{Ll}])/u)
function waiting(why:string){
 const m=why.match(/(?:wait(?:s|ing|ed)?|look(?:s|ing|ed)?|search(?:es|ing|ed)?) for (.+?)(?= to | so |$)/i)
 return m?.[1]
}
function conceptFrom(s:string){
 const m=s.match(/^(?:what (?:is|are|does|do you mean by)|who (?:is|are)|describe|define|tell me about|explain|what about) (.+?)(?: mean| stand for| again)?$/i)
 return m?.[1]
}
function surfaces(links:Binding[],s:string){
 const parts=fold(s).replace(/[^a-z0-9 ']/g," ").split(/\s+/).map(root)
 return links.filter(t=>contains(parts.join(" "),key(t.a))).sort((a,b)=>b.a.length-a.a.length)
}
export function converse(lex:Lexicon,state:Work,input:string,prefix="",temp=0):Trace{
 const t=respondTo(lex,state,input,prefix,temp)
 if(!prefix){observe(lex,state,input,t);recordEffects(lex,state,input,t);demonstrate(lex,state,input,t);see(lex,state,input,t);consequence(lex,state,input,t)}
 return t
}
function respondTo(lex:Lexicon,state:Work,input:string,prefix="",temp=0):Trace{
 const reaction=lex.m.dialogue!.consequences&&responseToMove(lex,state,input)
 if(reaction){
   const candidates=[reaction],cues:[string,number][]=[]
   generate(lex,state,input,input.includes("?"),activate(lex,state.blocks,input),candidates,cues)
   const result=realize(lex,candidates,{...state.focus},[],state.focus,performance.now(),prefix,temp,cues)
   return remember(lex,state,input,result)
 }
 if(lex.m.dialogue!.initiative&&closing(input)){
   const t=realize(lex,[{text:/\b(?:night|sleep|bed)\b/i.test(input)?"Good night!":"See you next time.",move:"leave",score:20}],{...state.focus},[],state.focus,performance.now(),prefix,temp,[])
   return remember(lex,state,input,t)
 }
 // A stated hypothetical and a question can share an inference pass without
 // permanently asserting the premise. All affected blocks are temporary.
 const scenario=input.match(/^(?:suppose|imagine|assume|what if|if) (?:that )?(.+?)[.,?] (?:then )?((?:what|which|where|who|why|how|can|does|is|are|did|would|will|do|could) .+\?)$/i)
 if(scenario&&!/^(?:i|you|we) (?:say|ask|tell)/i.test(scenario[1])){
    const ask=scenario[2].replace(/^would (.+?) be /i,"is $1 ").replace(/^would /i,"does ")
    const turn=exchange(lex,state,scenario[1]+". "+ask,prefix,temp)
    return {...turn,updates:[],lesson:undefined,focus:{...state.focus,reply:turn.reply,previous:clean(input)},cues:[...turn.cues,["temporary premise",1]]}
 }
 const edit=responseDemo(lex,state,input)??correction(lex,state,input)
 if(edit){
    const before=state.focus
    const text="Let me try that. "+edit.model
    const t=realize(lex,[{text,move:"rehearse edit",score:20}],{...before},[edit.record],before,performance.now(),prefix,temp,[["new edit",1]])
    return remember(lex,state,input,t)
 }
 const first=exchange(lex,state,restatement(input),prefix,temp)
 const turn=alternative(lex,state,input,first,s=>exchange(lex,state,s,prefix,temp))
 listen(lex,state,input,turn)
 afterReply(lex,state,input,turn)
 teachAnswer(lex,state,input,turn)
 const register=acquireStyle(lex,input)
 if(register){
   turn.updates??=[]
   turn.updates.push(register)
   turn.cues.push(["learned register uses",(register.length-3)/6])
 }
 return remember(lex,state,input,turn)
}
function exchange(lex:Lexicon,state:Work,input:string,prefix="",temp=0):Trace{
 const start=performance.now(),old=state.focus,f:Focus={...old},w=lex.m.dialogue!
 f.start??=state.blocks.length
 delete f.justified
 const existing=visible(lex,state,input,activate(lex,state.blocks,input).reverse().filter(usable))
 const matched=comparative(lex,state,input)
 const repair=matched?undefined:instance(lex,state,input,prefix,temp,start)??adapt(lex,state,input,prefix,temp,start)
 if(repair)return repair
 const links=current(existing,""),plans:Plan[]=[],writes:Meaning[]=[]
 const clauses=/^(?:when|if|whenever) .+?, (?:please |always )?(?:say|ask|tell|respond|reply)/i.test(input)?[input]:phrases(input).flatMap(s=>/^(?:if|when|whenever|suppose)\b/i.test(s)||s.includes("?")||/\b(?:because|since)\b/i.test(s)&&!!explained(s)||/\b(?:between|either)\b/i.test(s)?[s]:s.split(/,?\s+(?:and|but)\s+(?=(?:now |then )?(?:he|she|it|they|I|we|my|our|(?:the|a|an) [a-z-]+ (?:is|are|was|were|[a-z]+(?:s|ed))|[A-Z][a-z]+)\b)/))

 for(let j=0;j<clauses.length;j++){
   const shared=clauses[j].match(/^((?:The |An? |My )?\w+) (.+?) (?:and|and then|then) ((?:put|left|moved|hid|placed|set|took|brought|carried|tucked|dropped) (?:it|them) .+)$/i)
   if(!shared||clauses[j].includes("?"))continue
   const target=shared[2].match(/^(?:picked up|found|bought|took|grabbed|saw|collected|retrieved|held) ((?:a |an |the |my )?[\w-]+(?: [\w-]+)?)$/i)
   if(target)clauses.splice(j,1,shared[1]+" "+shared[2],shared[1]+" "+shared[3].replace(/ (?:it|them) /i,()=>" "+target[1]+" "))
 }
 const raw=clauses.at(-1)!,qAsked=simplify(raw),q=qAsked.replace(/^(?:remember|recall) (?:what )?my name(?: is)?$/i,"what is my name").replace(/^(?:(?:what did I (?:say|tell you) my name was)|(?:what is my name again))$/i,"what is my name").replace(/^(is|are|where|does|can|what) (.+) (?:now|currently|again)$/i,"$1 $2"),low=fold(q)
 const question=(!namedModal(q)&&wh.test(q)||raw.includes("?"))&&!/^when (?:i|we|you) say\b/i.test(q)
 f.previous=clean(raw)
 delete f.trial
 const cues:[string,number][]=[]
 const add=(text:string,move:string,score:number,fact?:Meaning)=>{
    if(!text.trim()||!Number.isFinite(score))return
    if(!plans.some(p=>p.text===text&&p.score>=score))plans.push({text,move,score,fact})
 }
 const learn=(m:Meaning)=>{
    writes.push(m)
    links.unshift({...m,index:state.blocks.length+writes.length-1,confidence:1})
    f.claim=m
    if(m.kind===K.Action&&m.b&&/^(pick|take|hold|carry|find|buy|give|fetch|get|bring|grab|keep|put)$/.test(m.v))f.patient=bare(m.b.replace(/^up /i,"").split(/ (?:into|onto|in|near|at|to|under|on|by) /i)[0])
    if(m.kind===K.Name&&m.a!=="you"){f.topic=m.b;f.who=m.b}
    else if(m.a!=="you"){f.topic=m.a;if(named(m.a)||/^my /i.test(m.a))f.who=m.a}
    const person=m.b.match(/\b(?:my|our) (?:[a-z-]+ )?(?:mother|father|mom|dad|wife|husband|partner|friend|daughter|son|aunt|uncle|sister|brother|niece|nephew|cousin|colleague|neighbor|grandmother|grandfather|grandchild|grandson|granddaughter)\b/i)
    if(person)f.who=person[0]
    if(m.kind===K.Location)f.place=m.b
    if(m.kind===K.Action)f.action=m.v
 }
 const teach=(m:Meaning)=>{
   if(m.kind===K.Expression){
      writes.push(m)
      links.unshift({...m,index:state.blocks.length+writes.length-1,confidence:1})
      add("I'll use that pattern. "+showConstruction(m),"learned construction",w.learning+4,m);return
   }
   const watch=modelQuestion(old,m,input)
   if(watch&&!links.some(t=>t.kind===K.Query&&t.a===watch.a&&t.b===watch.b&&t.v===watch.v))writes.push(watch)
   const reverse=mirror(m,links)
   if(reverse&&!links.some(p=>p.kind===K.Contrast&&(p.a===reverse.a||p.a===reverse.b))){
      writes.push(reverse)
      links.unshift({...reverse,index:state.blocks.length+writes.length-1,confidence:1})
   }
   const prior=links.find(t=>equivalent(t.a,m.a)&&m.v===t.v&&t.kind===m.kind)
   learn(m)
   const say=explain(m)
   if(m.kind===K.Preference&&prior&&prior.b!==m.b)add("You used to prefer "+prior.b+". I'll remember that your favorite "+m.v+" is now "+m.b,"revision",w.learning+3,m)
   else if(m.kind===K.Name&&m.a==="you")add("Nice to meet you, "+m.b+". How's your day going?","introduction",w.learning+1,m)
   else if(m.kind===K.Prevention)add("So "+perspective(m.b)+" couldn't "+[root(m.extra!.split(" ")[0]),...m.extra!.split(" ").slice(1)].join(" ")+" because of "+perspective(m.a)+". Did I get that right?","consequence",w.learning+2,m)
   else if(m.why&&m.scope!=="purpose")add("That explains it. "+say,"reason",w.learning+1,m)
   else if(m.kind===K.Action&&m.a==="you")add("You "+render(m).slice(4)+". "+(/^(like|love|enjoy|prefer)$/.test(m.v)?"What do you like most about it?":"What happened next?"),"follow-up",w.learning+.55,m)
   else if(prior&&prior.b===m.b&&!/not|n.t|never/.test(m.extra??""))add("Yes, I remember. "+say,"recall",w.learning+1,m)
   else if(prior&&prior.b!==m.b&&[K.Category,K.Location].includes(m.kind))add("I had "+prior.b+" in mind. I'll use "+m.b+" here.","revision",w.learning+.5,m)
   add(say,"paraphrase",w.learning,m)
   add("I'll remember that "+render(m),"acknowledge",w.learning-1,m)
 }
 const rules:Sparse[]=[]
 const adjustment=teachChoice(input,old.trial)
 if(adjustment){
   writes.push(adjustment)
   add("I'll use the "+adjustment.b+" matching example when you say “"+adjustment.a+"”.","learn selection",18,adjustment)
 }
 const stories=narrate(lex,input,old,f,links,writes)
 for(const p of stories)add(p.text,p.move,p.score,p.fact)
 // Parse every clause before answering a question later in the turn.
 for(const [i,x] of clauses.entries()){
   if(stories.length)break
   const s=simplify(x)
   if(!s)continue
   if(!x.includes("?")&&/^(?:let's|we could|let us|i(?:'ll| will)) (?:call|name) /i.test(s)){
      const proposal=clause(s,f)
      if(proposal?.kind===K.Name){learn(proposal);add("Let's call "+proposal.a+" "+proposal.b+".","name binding",17,proposal);continue}
   }
   const completion=i===0&&fill(state,x)
   if(completion){
     learn(completion)
     add(explain(completion),"fill requested role",21,completion)
     f.topic=bare(old.request!.b)
     delete f.request
     continue
   }
   const label=contextLabel(s)
   if(label)f.activity=label
   if(/^(?:i(?:'d| would) like to teach|let me teach|can i teach|i want to teach|i have something to teach)\b/i.test(s)){
      add("Go ahead. What would you like me to learn?","invite lesson",13)
      continue
   }
   if(/^(?:that's all|that is all|all done|enough for today|we're done|that's it for today)\b/i.test(s)){
      add("Thanks for the conversation. See you next time.","leave",13)
      continue
   }
   const form=styleLesson(x,old.reply)
   if(form){
     writes.push(form)
     links.unshift({...form,index:state.blocks.length+writes.length-1,confidence:1})
     add(showForm(form),"learn form",14,form);continue
   }
   const reasoning=explained(x)
   if(reasoning&&!wh.test(s)&&!x.includes("?")){
      const fact=clause(s,f)
      if(fact){
         if(!links.some(p=>p.kind===reasoning.kind&&p.a===reasoning.a&&p.b===reasoning.b&&p.extra===reasoning.extra)){
            learn(reasoning)
            add("I think I see the connection. "+showRule(reasoning),"explanation pattern",w.learning+3,reasoning)
         }
         teach(fact);continue
      }
   }
   const implicit=inductionFromDiscussion(x,links)
   if(implicit){learn(implicit);add("I think I see the pattern. "+showRule(implicit),"learn composition",14,implicit);continue}
   const attributed=attribute(s,f,links)
   if(attributed&&!x.includes("?")){
      learn(attributed)
      add(cap(render(attributed)),"attribute a statement",w.learning+1,attributed)
      continue
   }
   const counts=quantify(lex,s,f,links,state.blocks)
   if(counts?.length){
      for(const k of counts)learn(k)
      const info=counts.at(-1)!
      add(explain(info),"update count",w.learning+2,info)
      if(counts[0].kind===K.Change)add("I see. "+cap(render(counts[0]))+". "+explain(info),"learn change",w.learning+3,info)
      if(!/ (?:are|is) (?:in|at|on|behind|beside|near|under|by) /i.test(s))continue
   }
   const purpose=assignments(s)
   if(purpose&&!wh.test(x)&&!x.includes("?")){
      if(purpose.scope)f.activity=purpose.scope
      else if(f.activity)purpose.scope=f.activity
      teach(purpose);continue
   }
   const gate=predicateRule(x)
   if(gate){
     rules.push(route(lex,gate))
     add("I'll use that. "+cap(clean(x))+".","linked attributes",13,gate.m)
     continue
   }
   const relation=/^(?:if|when) (?:i|we|you) say\b/i.test(x)?undefined:induction(x)
   if(relation){learn(relation);add(showRule(relation),"learn inference",16,relation);continue}
   const rule=method(x)
   if(rule){writes.push(rule);add("When "+perspective(rule.a)+", I'll look for "+rule.b,"learn criterion",15,rule);continue}
   const advice=instruction(x,old)
   if(advice){
      writes.push(advice)
      add("I'll try "+(advice.v==="ask"?"asking":"saying")+" “"+cap(advice.b)+(advice.v==="ask"?"?":"")+"” in that situation.","learn move",13,advice)
      continue
   }
   const pair=teachingPair(x,old)
   if(pair){teach(pair);continue}
   if(wh.test(s)&&!namedModal(s)||x.includes("?")||!s||/^(?:i (?:said|mean|meant|asked|think|guess|hope|wish|want|need|feel)|we don\x27t know|you should|you can|you said|when|what i meant|people say|in english|the correct)/i.test(s))continue
   const inferred=derive(links,s,f)
   if(inferred.length){
     for(const prop of inferred)learn(prop)
     add(inferred.map(p=>explain(p)).join(". "),"apply construction",w.learning+3,inferred[0]);continue
   }
   if(/^because /i.test(s)&&old.awaiting){
      teach({...old.awaiting,why:clean(s.slice(8))})
      delete f.awaiting;continue
   }
   if(old.scene&&/^(?:it|she|he|they|that|the (?:story|character))\b/i.test(s))continue
   const beforeEvent={...f,topic:f.patient||f.topic}
   const event=parseEvent(lex,s.replace(/ and (?:then )?(?:leaves|left|goes|went|walks|walked|runs|ran)\b.*/i,"").replace(/^I'm /,"I am "),f,links)
   const m=event&&purposeOf(event)
   if(m?.kind===K.Action&&/^it /i.test(m.b)&&beforeEvent.patient)m.b=m.b.replace(/^it /i,()=>"the "+beforeEvent.patient+" ")
   if(m&&m.kind!==K.Name){
      const alias=links.find(l=>l.kind===K.Name&&l.a!=="you"&&key(l.a)===key(m.a))
      if(alias)m.a=alias.b
   }
   if(m&&(!/^(?:do|did|does|can|could|would|will|what|why|where|who|how|is|are)\b/i.test(x)||namedModal(s))&&!(i===clauses.length-1&&question)&&!/\b(?:or|between|(?:\d+|one|two|three|four|five|six|seven|eight|nine|ten|several|few|many|hundred|thousand)\s+(?:minutes?|hours?|dollars?|miles?))\b/i.test(s)&&!(f.decision&&/\$|\d|^the (?:first|other|second)/i.test(s))&&!/^(?:I (?:need|want|could|would|was wondering)|let's|help|thanks|good|when |if |suppose )/i.test(s)){
     teach(m)
     const effect=placement(lex,m,beforeEvent)
     if(effect){
        learn(effect)
        const observed=observation(m,effect)
        if(observed)writes.push(observed)
        if(!question&&i===clauses.length-1)add("So "+render(effect),"result of action",w.learning+2,effect)
     }
   }
 }
 {
   const activeLinks=current([...links.filter(t=>t.index>=state.blocks.length),...existing],q)
   links.splice(0,links.length,...activeLinks)
 }
 for(const p of [...links]){
    if(p.kind===K.View||p.kind===K.Story||p.kind===K.Practice||p.kind===K.Form)continue
    const detail=causeDetail(p,old)
    if(detail&&!links.some(t=>t.kind===detail.kind&&key(t.a)===key(detail.a)&&(t.kind===K.Location||t.v===detail.v&&key(t.b)===key(detail.b))))links.push(detail)
 }
 const conclusions=infer(links,lex,state.blocks,f.start,input)
 links.push(...conclusions)
 if(conclusions.length&&!question&&writes.length){
   const last=conclusions.find(c=>writes.some(m=>c.why?.includes(render(m))))
   if(last)add("So "+render(last)+", because "+last.why,"apply inference",13,last)
 }
 if(question&&writes.length&&!stories.length)plans.length=0
 if(old.asked?.startsWith("favorite:"))delete f.asked
 if(old.asked&&!question&&!writes.length&&old.asked.startsWith("favorite:")){
   const b=q.replace(/^(?:mine is|I like|I love|probably|maybe|it's|it is) /i,"").replace(/,? (I think|I'd say|for sure)$/i,"")
   if(b&&b.split(" ").length<7&&!/^(?:no|yes|thank|goodbye|bye|never mind|let's|ok|wrong|actually|ask|change|please|hi|hello|i don't|i can|it was|i didn't)\b/i.test(b))teach({kind:K.Preference,a:"you",v:old.asked.slice(9),b})
   delete f.asked
 }
 const pref=q.replace(/^what (?:kind of )?(.+) is my favou?rite$/i,"what is my favorite $1").match(/\b(my|your|our) favou?rite ([a-z '-]+?)(?: (?:used to be|now|before .+|again))?$/i)
 if(question&&pref){
    const field=key(pref[2]),list=links.filter(r=>r.kind===K.Preference&&r.v===field)
    const v=list[/\b(before|previous|used to|original|earlier)\b/.test(low)?1:0]
    if(fold(pref[1])==="your"){
      add("I don't have a favorite "+field+" of my own. "+(list[0]?"You like "+list[0].b+", right?":"What's yours?"),"preference",11)
      if(!list[0])f.asked="favorite:"+field
    }else if(v)add((v!==list[0]?"Your previous favorite "+field+" was ":"Your favorite "+field+" is ")+v.b,"recall",11,v)
    else {add("You haven't told me yet. What's your favorite "+field+"?","ask",9);f.asked="favorite:"+field}
 }
 const data=links.filter(p=>![K.Practice,K.Implication,K.Method,K.Expression,K.Story,K.Form,K.Credit,K.Contrast,K.Query,K.Quantity,K.Change,K.View].includes(p.kind))
 const direct=conceptFrom(q)?.trim(),hits=surfaces(data,q)
 const owner=/\b(i|my|mine|me|we|us|our)\b/i.test(q)&&!/^(?:tell|give|show|help|remind) me/i.test(q)
 const recognized=hits.find(t=>t.a!=="you"&&t.kind!==K.Expression&&t.kind!==K.Practice&&t.kind!==K.Implication&&t.kind!==K.Method)
 const alias=links.find(l=>l.kind===K.Name&&l.a!=="you"&&(contains(q,l.a)||contains(q,l.b)))
 const pronoun=q.match(/\b(he|she|him|her|they|it|them)\b/i)?.[1]
 const agent=agentIn(q,data,f)
 const subject=subjectTag(resolve(agent||alias?.b||recognized?.a||pronoun||direct||(owner?"you":"")||f.topic||"",f))
 if(subject&&subject!=="you"&&question)f.topic=subject
 const parents=family(subject,links)
 const facts=data.filter(h=>parents.has(key(h.a)))
 const weight=(r:Binding)=>w.fact+(parents.get(key(r.a))? -w.inheritance:0)+w.recency/(1+links.indexOf(r))
 if(question&&!/^(?:what|why|when|where|who|which) (?:do|did|would|can|will) you (?:like|enjoy|want|think|prefer|love|do|eat|remember|play|feel|hate|know|miss)\b/i.test(low)){
    for(const p of viewpoints(q,f,old,links))add(p.text,p.move,p.score,p.fact)
    for(const p of countAnswer(lex,q,links,state.blocks,f))add(p.text,p.move,p.score,p.fact)
    for(const p of supported(lex,q,f,old,data))add(p.text,p.move,p.score,p.fact)
    for(const p of locationQuestion(lex,q,subject,f,data))add(p.text,p.move,p.score,p.fact)
    for(const p of answerByExample(q,links,state.blocks))add(p.text,p.move,p.score,p.fact)
    for(const p of attend(qAsked,f,data,links,state.blocks,w))add(p.text,p.move,p.score,p.fact)
    for(const p of askingFor(q,data,f))add(p.text,p.move,p.score,p.fact)
    for(const p of related(q,f,links,subject))add(p.text,p.move,p.score,p.fact)
    for(const r of relationQuestion(q,links))add(r.text,"bound roles",w.fact+6,r.src)
    for(const t of links.filter(p=>p.kind===K.Expression)){
       if(direct&&content(t.a).some(s=>content(q).includes(s))&&(!w.grounding||dot(t.a,direct)>.49))add(showConstruction(t),"learned expression",11,t)
       const request=q.match(/^(?:rephrase|say|express|put) (.+?)(?: (?:another way|differently|in other words))?$/i)
       if(request){
          const phrase=instantiate(t,request[1],true)||instantiate(t,request[1])
          if(phrase)add(cap(phrase),"reuse construction",11,t)
       }
    }
    const askRoles=/^(?:who|what|which) (?:did|does|do|can)\b/.test(low)
    const actionSubject=subject
    const prevention=links.find(t=>t.kind===K.Prevention&&(contains(low,t.b)||contains(low,t.a)||dot(q,t.extra!)>0||old.claim?.kind===K.Prevention))
    if(prevention&&/^(what|did|could|why|who|was) /.test(low)){
       const p=prevention,activity=p.extra!.split(" "),v=[root(activity[0]),...activity.slice(1)].join(" ")
       const reason=bare(p.a)
       if(/^did /.test(low)&&dot(q,v)>0)add("No. "+p.b+" couldn't "+v+" because of "+p.a,"negated event",11,p)
       else if(/^what (?:kept|prevented|stopped)/.test(low))add(cap(p.a)+" did. "+explain(p),"cause",11,p)
       else if(/^why /.test(low))add("Because of "+reason+". "+explain(p),"cause",10,p)
       else if(/^what did /.test(low))add(cap(p.extra!),"activity",10,p)
    }
    const why=q.match(/^why (?:did|do|does|is|are|can|will|would) (.+)$/i)
    const polar=q.match(/^(is|are|was|were|can|did|does|do|has|have) (.+)$/i)
    const refer=/\b(it|that|they|he|she|its|there|him|her|them)\b/i.test(q)
    const defs=facts.filter(p=>p.kind===K.Category||p.kind===K.Property)
    if(direct&&!/does (?!.* mean)/i.test(q))for(const p of defs){
        if(key(p.a)===key(subject))add(explain(p,subject),"meaning",weight(p)+2,p)
    }
    if(why){
       const pieces=bare(why[1]).split(" ")
       const a=subjectTag(resolve(agent??alias?.b??recognized?.a??pieces[0],f))
       const rest=pieces.slice((alias&&contains(q,alias.a)?alias.a:a).split(" ").length)
       const v=root(rest[0]||"be"),b=rest.slice(1).join(" ")
       f.topic=a
       const graph=family(a,links)
       const candidates=links.filter(t=>t.why&&graph.has(key(t.a)))
       const inherit=links.find(t=>t.kind===K.Action&&t.v===v&&!!graph.get(key(t.a))&&(!b||dot(t.b,b)>.35))
       if(inherit){
          const via=links.find(t=>key(t.a)===key(a)&&t.kind===K.Category)
          if(via)add("Because "+render(via)+" and "+render(inherit),"explain inheritance",12,inherit)
       }
       for(const p of candidates){
         const sim=dot(rest.join(" "),p.v+" "+p.b)
         if(p.scope==="purpose"&&p.v===v)add("Because "+p.why,"purpose",16,p)
         else if(p.v===v||sim>.25||candidates.length===1&&/^(stay|remain)$/.test(v)){
            add(explain(p,a),"causal inference",w.fact+3+sim-(graph.get(key(p.a))||0)*w.inheritance,p)
            f.claim={...p,a}
         }
       }
       if(rest.length&&!/^(a|an|the|at|in|are|is|on|that|by|of|to|my|your|their|more|not|a\b)/i.test(v)){
         f.awaiting={kind:K.Action,a,v,b}
         const prompt=/^why did (?:i|we) /i.test(q)?"What led you to "+perspective(q.replace(/^why did (?:i|we) /i,""))+"?":"I don't know why "+namedSubject(a)+" "+tense(a,v)+(b?" "+perspective(b):"")+". Can you explain it?"
         add(prompt,"missing reason",w.clarify)
       }
    }
    if(/^(why|how come|why is that|can you tell me why)$/.test(low)&&old.claim){
       if(old.claim.why)add("Because "+perspective(old.claim.why),"reason",10,old.claim)
       else{f.awaiting=old.claim;add("I don't know the reason for that yet. What do you think?","missing reason",6)}
    }
    for(const p of facts){
       const score=weight(p)
       const a=subject||p.a
       const obj=p.kind===K.Category?p.extra:p.kind===K.Action&&p.v==="have"?p.b:undefined
       if(obj&&polar&&/\bhave\b/.test(low)){
          const test=content(low.slice(low.lastIndexOf("have ")+5)),available=content(obj)
          if(test.some(x=>available.includes(x))&&test.some(x=>!available.includes(x))){
             add("I know "+render(p,a)+". I don't know about "+perspective(low.slice(low.lastIndexOf("have ")+5))+".","partial attribute",14,p)
             continue
          }
       }
       if(obj&&(/what .*have|what (?:color|kind|sort|type)|how many/.test(low)||polar&&/\bhave\b/.test(low)&&dot(q,obj)>0)){
          add((polar?"Yes. ":"")+cap(namedSubject(a))+" "+(a==="you"?"have ":"has ")+obj,"attribute",score+4,p)
       }
       if(p.why&&/\b(what|who)\b/.test(low)){
         const item=waiting(p.why)
         if(item&&/wait|look|search/.test(low))add(cap(item),"reason argument",score+5,p)
         else if(dot(q,p.why)>0&&dot(q,p.b+" "+p.v)===0)add(cap(p.why.replace(/^it\b/i,namedSubject(a))),"reason detail",score+2,p)
       }
       if(polar){
         const match=dot(q,p.b+" "+p.v)
         const neg=p.kind===K.Exclusion
         if(p.kind!==K.Name&&p.kind!==K.Preference&&(

          ([K.Property,K.Category,K.Exclusion].includes(p.kind)&&match>0&&!(p.kind===K.Property&&/ than /i.test(p.b))&&content(q).filter(x=>!content(p.a).includes(x)).every(x=>content(p.b).includes(x)||x==="still")&&/^(?:is|are|was|were)$/.test(fold(polar[1]))))){
            add((neg?"No. ":"Yes. ")+explain(p,a),"verify",score+match+1,p)
         }
       }
       if(p.kind===K.Location){
          if(/^where\b/.test(low))add(cap(render(p,a)),"location",score+3,p)
          if(polar&&low.includes(" "+p.v+" ")&&key(low.split(" "+p.v+" ").at(-1)!)===key(p.b))add("Yes. "+explain(p,a),"verify place",13,p)
       }
       if(!askRoles&&/^who\b/.test(low)&&content(q).includes(p.v)&&dot(p.v+" "+p.b,q)>0)add(explain(p),"reverse lookup",score+1,p)
       if(p.kind===K.Action&&!(p.a==="you"&&/^(?:want|need|prefer)$/.test(p.v))&&!why&&/^(what|which|how|where|when|tell me)\b/.test(low)){
          const sim=dot(p.v+" "+p.b,q)
          const generic=/^what (?:did|does|do) (?:i|she|he|it|they|\w+) do\b|what happened/.test(low)
          if((sim||generic)&&(!askRoles||!/^who /.test(low)))add(explain(p,a),"event",score+2*sim+(content(q).includes(p.v)?3:0),p)
       }
    }
    if(!askRoles&&/^who\b/.test(low))for(const p of data)if(content(q).includes(p.v)&&dot(q,p.v+" "+p.b)>.32)add(explain(p),"by relation",w.fact+dot(q,p.v+" "+p.b)*2,p)
    if(refer&&old.claim&&/^what (?:was|is|were|are) .*(?:wait|look|search)/.test(low)&&waiting(old.claim.why??""))add(cap(waiting(old.claim.why!)!),"reference",10,old.claim)
    if(polar&&parents.size>1){
       const k=key(polar[2].split(" ").at(-1)!)
       if(parents.has(k)&&parents.get(k))add("Yes. "+cap(namedSubject(actionSubject))+" is "+article(k),"category",8.5)
    }
 }
 for(const p of recall(q,data,old,f,f.start))add(p.text,p.move,p.score,p.fact)
 for(const p of wording(input,q,f,old))add(p.text,p.move,p.score,p.fact)
 for(const p of outcomes(lex,input,q,old,f,data,state.blocks))add(p.text,p.move,p.score,p.fact)
 for(const p of converseAbout(input,q,f,old,links,writes))add(p.text,p.move,p.score,p.fact)
 for(const p of moves(lex,state.blocks,q,f,old,links,w))add(p.text,p.move,p.score,p.fact)
 if(/^(?:how (?:do you know|can you tell)|how did you (?:figure that out|know)|why is that true|what makes you think that)$/.test(low)&&old.claim?.why)add("Because "+perspective(old.claim.why),"evidence",14,old.claim)
 const name=links.find(p=>p.kind===K.Name&&p.a==="you")
 if(question)for(const p of data)if(p.kind===K.Name&&p.a!=="you"&&(low.includes(fold(p.a))||low.includes(fold(p.b))||/name|called/.test(low)&&low.includes(bare(fold(p.a)))))add(cap(render(p)),"name binding",/name|called|^who (?:is|was) my/.test(low)?12:4,p)
 if(question&&/talked about|remember|know about|tell me about|recall/.test(low)&&facts.length){
    const subset=facts.filter(t=>t.a!=="you"&&!parents.get(key(t.a))).slice(0,3)
    if(subset.length)add(subset.map(t=>explain(t)).join(". "),"recall details",8,subset[0])
 }
 if(/^(?:hello|hi|hey|good (?:morning|evening|afternoon))\b/.test(low)){
    add(name?"Hi, "+name.b+"! How are things?":"Hi! What's on your mind?","greeting",w.social,name)
    add("Hello! How's your day going?","greeting",w.social-.3)
 }
 if(/\bhow (are you|have you been|is your day|was your day|are things)|^(and )?yours$/.test(low))add("I'm doing well, thanks. How about you?","reciprocate",6.5)
 if(/^(?:what is your name|who are you|what are you)$/.test(low))add("I'm Finch. I learn from talking with you. What would you like to talk about?","identity",9)
 if(/^(?:what is yours|yours)$/.test(low)&&writes.some(m=>m.kind===K.Name))add("I'm Finch. Nice to meet you, "+writes.find(m=>m.kind===K.Name)!.b+"!","meet",12)
 if(/^(?:what is my name|who am i|my name|me)$/.test(low))add(name?"Your name is "+name.b:"I don't know your name yet. What should I call you?","name",10,name)
 if(/^(thank|thanks|cheers)\b/.test(low))add("You're welcome!","thanks",9)
 if(/^bye|^goodbye|^good ?night|^see you/.test(low))add("See you next time.","leave",8)
 if(/^(yes|exactly|indeed|correct|right|that'?s right)\b/.test(low))add("Good, I think I've got it. What else should I know?","affirm",w.social)
 if(/^(wrong|no|you misunderstood|not really|that'?s wrong)\b/.test(fold(raw))&&!writes.length)add("I misunderstood. Which part should I change?","repair",w.social+2)
 if(/what can you do|what can i teach you|how do i teach/.test(low))add("You can teach me a new word or explain why something happens. Then try asking me about it in a different way. I can also help you think through a choice.","capabilities",9)
 // Deliberation uses an unresolved goal and matches new evidence to the
 // alternatives. The goal persists only in the active conversation.
 const choices=deliberate(input,q,f,old,links,w.clarify)
 for(const p of choices)add(p.text,p.move,p.score,p.fact)
 if(f.decision&&old.decision&&!choices.length&&f.goal===old.goal&&!question&&!writes.length){
   const [a,b]=f.decision.options
   const group=["art sketchbook paint draw pencil paper sketch","games puzzle board chess think solve","sports football ball tennis soccer play kick","coat hat scarf warm winter cold wear","train bus bicycle bike transport travel","hike walking outside woods park outdoors trail","book novel reading read library","coffee tea water drink","music piano guitar sing concert listen","cook kitchen recipe food bake","rain wet umbrella jacket dry","social party friends people meet dance movement active energetic gym dancing team exercise swimming sports","creative pottery craft make paint quiet art reading alone relax calm hands tactile","cheap budget inexpensive cost affordable money"]
   const context=clauses.filter(t=>!wh.test(t)&&!t.includes("?")).join(" ");const score=(option:string)=>group.reduce((sum,g)=>sum+Math.sign(dot(g,option))*dot(g,context),dot(option,context)*.5)
   const pick=score(a)-score(b)
   if(Math.abs(pick)>.02&&context){
      const winner=pick>0?a:b
      const m={kind:K.Selection,a:"I",v:"choose",b:winner,why:perspective(clean(context).replace(/^I /,"I "))}
      f.claim=m
      add("I'd go with "+article(winner)+". "+cap(m.why!)+", and that seems like a good fit.","consider evidence",10,m)
   }else if(old.claim?.kind===K.Selection&&/^(why|which|please|so)/i.test(q)){
     add("I'd choose "+article(old.claim.b)+". You said "+old.claim.why+".","recommend",8,old.claim)
   }
 }
 if(/^and |^what about |^how about /i.test(raw)&&old.previous&&/^why /i.test(old.previous)&&recognized&&!plans.some(p=>p.score>6)){
   const next=old.previous.replace(/^(why (?:do|does|did) (?:a |the |an )?)(\w+)/i,(_,lead)=>lead+recognized.a)
   if(next!==old.previous)return respondTo(lex,{...state,focus:{...old,previous:undefined}},next,prefix,temp)
 }
 if(question&&/^(?:does|did|do|who does|who did|who do) /.test(low)){
    for(const p of data)if(p.kind===K.Action&&content(q).includes(p.v)&&contains(q,p.a)&&p.b){
       const reverse=contains(q,p.b)&&fold(q).indexOf(fold(p.b))<fold(q).indexOf(fold(p.a))
       if(reverse||/^who (does|did|do)/.test(low)&&!low.includes(fold(p.a)))add("I only know that "+render(p)+". I don't know about the reverse.","role uncertainty",12.3,p)
    }
 }
 const extracted=extractAnswer(lex,state,input)
 if(extracted){
    plans.push({text:extracted.text,move:"learned extraction",score:24+extracted.score,fact:extracted.m,basis:"You said “"+extracted.source+"”. Using your earlier example, I took “"+extracted.value+"” as the answer."})
    cues.push(["extraction strength",extracted.score],["extraction row",extracted.row+1])
 }
 plans.push(...combine(lex,q,data,state),...byDemonstration(lex,state,input,cues))
 if(matched)plans.push(matched.plan)
 if(question)plans.push(...pool(lex,state,data,q,rules,cues))
 const invite=/\b(?:ask (?:me|us|a question|something|one question)|what (?:would you (?:like to know|ask)|are you (?:wondering|curious)|do you want to know)|your (?:next )?question)\b/i.test(q)
 plans.push(...inquiries(lex,state,q,data,invite,rules,cues))
 const learned=readout(lex,state.blocks)
 decide(lex,state,input,plans,cues)
 respond(lex,state,input,q,question,invite,data,plans,cues)
 propose(lex,state,input,question,data,plans,cues)
 generate(lex,state,input,question,data,plans,cues)
 develop(lex,state,input,question,data,plans,cues)
 transpose(lex,state,input,plans,cues)
 weave(lex,state,input,plans,cues)
 assess(lex,state,input,question,plans,cues,data)
 const updates=writes.map(t=>{
   const r=project(lex,t)
   projectScalar(t,r)
   association(t,r)
   if(t.kind===K.Change||t.kind===K.View||t.kind===K.Quantity)return r
   projectGoal(r,t)
   if(t.kind===K.Implication)writeRoutes(t,r)
   if(t.kind===K.Query){questionWeights(r,t);return r}
   if(t.kind===K.Credit){credit(r,t);return r}
   if(t.kind===K.Form||t.kind===K.Contrast||t.kind===K.Implication)return r
   if(t.kind===K.Practice)recordMove(lex,r,t,links)
   if(t.kind===K.Story)return exposure(lex,[t.a+" wanted to "+t.b+".",t.extra,t.why].filter(Boolean).join(" "),r)
   if(t.kind===K.Method)return exposure(lex,t.b+".",r)
   if(t.kind===K.Expression)return r
   return exposure(lex,t.kind===K.Practice?t.b+(t.v==="ask"?"?":"."):explain(t)+".",r)
 })
 updates.push(...rules)
 if(matched?.update)updates.push(matched.update)
 if(!plans.length||Math.max(...plans.map(p=>p.score))<4){
    if(question&&!owner&&!recognized&&!/^(?:did|does|do|what did|what do|does that|can someone|who|would you|how do you know|what if)\b/i.test(q)&&!/^(?:how many|which|who|why (?:is|are)|what if|would|could|what did|what will)\b/i.test(q)&&!/^(?:did|does|do|can|will) [A-Z]/.test(q)&&!/\b(your|you|its|it|her|him|they)\b/i.test(q)&&(direct||/^(why|how|what|does|is|tell me)/i.test(q))){
       try{
        const t=new Context(lex,{lessons:[]}).generate(input,prefix,temp,Math.random,108,learned)
        if(t.reply&&!/^(i don't know|what is a|i have no)/i.test(t.reply)&&(!plans.length||!whyMissing(t.reply))){
           const anchor=direct?bare(direct):f.topic
           return {...t,lesson:undefined,focus:{...f,topic:anchor,reply:t.reply},updates}
        }
       }catch(e){if((e as Error).message!=="No usable words.")throw e}
    }
 }
 const topic=direct?bare(direct):content(q).slice(-1)[0]
 if(direct&&topic&&!plans.length){
    f.topic=topic
    add("I don't know what "+topic+" means yet. How would you describe it?","unknown term",4)
 }
 if(!plans.length&&old.asked==="repair")add("Could you give an example of what you mean?","example",2)
 if(!question&&topic&&!plans.length){
   f.topic=topic
   add("What made you think of "+topic+"?","explore",w.uncertainty)
 }
 add(question?"I don't know how to answer that yet. What would be a good starting point?":"I'm not sure I followed. Could you give me an example?","uncertainty",w.uncertainty-.1)
 cues.push(["links",links.length],["question",+question],["new projections",updates.length])
 style(q,plans,links)
 return realize(lex,plans,f,updates,old,start,prefix,temp,cues,learned)
}
function whyMissing(s:string){return /\b(?:why|because)\b/i.test(s)===false}
