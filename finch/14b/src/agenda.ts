import type {Lexicon} from "./encode"
import {fold,tokens} from "./types"
import {Binding,Kind as K,Work,hash,join} from "./plastic"
import {perspective,content,dot,root,bare} from "./syntax"
import {clean,Plan,cap} from "./realize"
import {frame,ref,details,clauses} from "./frame"
import {associative} from "./association"

type Edge=[number,number,number]
type Branch=[number,number,number[]]
export type Agenda={read:Record<number,[number,number][]>,retain:Edge[],links:Edge[],paths:Branch[]}
const key=(k:string)=>hash("agenda/"+k)
const roles="subject detail thing person place glimpse act trace other anchor actor verb scene motif type".split(" ")
const slot=(i:number)=>-i-1
export function agenda(id:(s:string)=>number){
 const m:Agenda={read:{},retain:[],links:[],paths:[]}
 const sense=(signal:string,decay:number,...examples:string[])=>{
    for(const words of examples)for(const w of words.split(" ")){
      const token=hash(w.replaceAll("_"," "))
      ;(m.read[token]??=[]).push([key(signal),w.includes("_")?1.35:1])
    }
    if(decay)m.retain.push([key(signal),key(signal),decay])
 }
 sense("recipient",.83,"friend partner someone letter message text email sister brother mom mum grandmother father her him them coworker colleague neighbor dad cousin parents boss")
 sense("draft",.88,"writing write tell_her tell_him say_to say_it email them_a_letter note message texting reach_out get_in_touch respond_to reply_to")
 sense("phrase",.79,"wording sound_like read_this opening_line sentence paragraph start_with how_do_i_start first_line draft words say put_it write_it")
 sense("strain",.88,"want_to afraid nervous nervous_about been_years long_time awkward worried deleting deleting_it unsure embarrassed uncomfortable apologize haven't_spoken keep_trying anxious afraid_of stuck")
 sense("habit",.76,"keep every always still often regularly used_to days years")
 sense("alone",.79,"on_my_own alone lonely feel empty quiet miss isolated lonely feel_like homesick safe")
 sense("past",.70,"missed remember memory reminded reminds memories years childhood when_i_was used_to long_ago")
 sense("joint",.62,"with_you with_me together both we us our let's")
 sense("self",.6,"my i'm i i'd i've")
 sense("request",0,"can_you could_you do_you_think should_i what_if what_should would_you what_do_you what_would how_might how_can any_thoughts any_ideas what_about how_about help_me")
 sense("reciprocal",0,"what_about_you and_you how_about_you do_you_ever if_you_could would_you what's_your what_is_your what_would_you do_you_like do_you_enjoy do_you_have")
 sense("address",0,"you your would_you if_you")
 sense("explore",0,"imagine pretend could_you would_you if_you if_we suppose your_idea how_do_you_picture")
 sense("continuing",0,"next then if_so go_on how_so what_else more_about more_of keep_going then_what after_that tell_me_more think_of_that")
 sense("sensory",.7,"listening can_hear can_smell scent noise smell taste sounds sound light color looks warm soft music hear saw felt touch taste")
 sense("tension",.8,"even_though although but yet despite instead_of at_the_same_time both")
 sense("fiction",.83,"story scene tale imagine let's_say mystery storybook character hero narrator invent fable ending fiction plot chapter make_up pretend fairy_tale")
 sense("ask",0,"what why how who's what's when would could where")
 sense("reason",0,"why why_do_you what_makes how_come how_can what_is_it why_is_it")
 sense("solution",0,"try_this what_can_i what_should_i how_should what_would_you_say what_do_i how_would_you should_i what_can_we suggest")
 sense("pause",0,"thanks bye goodbye enough good_night stop forget_it leave_it never_mind change_the_subject let's_move_on")
 sense("negate",0,"don't never wasn't didn't can't not")
 sense("want",.68,"hope want need prefer expect trying wish like plan")
 sense("opinion",0,"think_of think_about your_take feelings_about favorite ideal prefer opinion idea_of your_idea favorite_way like_best enjoys enjoy_about")
 sense("unusual",.65,"odd unusual strange unexpectedly unexpected different curious stood_out weird first_time unlike")
 sense("wonder",0,"i_wonder why_is how_come i_caught_myself funny_how what_is_it_about what's_the_story why_would why_was do_you_think")
 sense("repair",0,"meant instead wrong misunderstood didn't_ask not_what different_question stop wrong_question")
 const form=(output:string,weights:Record<string,number>,lead:string[],follow:string[])=>{
   const n=key(output)
   for(const [k,g] of Object.entries(weights))m.links.push([key(k),n,g])
   for(const [i,choices] of [lead,follow].entries())for(const s of choices){
      const values=s.split(/(\$[a-z]+)/).flatMap(t=>t.startsWith("$")?[slot(roles.indexOf(t.slice(1)))]:tokens(t).map(id))
      if(values.some(k=>!k))throw Error("Invalid response path")
      m.paths.push([n,i,values])
   }
 }
 form("opening",{draft:4,phrase:4,recipient:3,strain:3.5,solution:5,request:2,fiction:-8},
  ["Maybe start with a moment you both remember.","I'd start with something small and true.","I'd let $person know why you're writing today."],
  ["“I was thinking about you today and wanted to say hello.”","“I miss talking to you. How have you been?”","Is there a detail that would make $person smile?"])
 form("reassure",{draft:3,recipient:3,strain:5,negate:1,phrase:2,fiction:-8},
  ["You can leave room for $person to answer in their own time.","That first line has a lot of work to do."],
  ["What would you say if you knew they'd be glad to hear from you?","Would you like to try a version with no pressure to reply?"])
 form("evoke",{alone:4,sensory:4,past:2,tension:3,reason:5,wonder:3,fiction:-3},
  ["Maybe $thing makes the world feel a little less empty.","I wonder if $thing brings back a place as much as a feeling."],
  ["Do you picture someone else there too?","When you think of $thing, where are you?"])
 form("remember",{past:5,sensory:3,self:1.4,habit:1.2,fiction:-9,wonder:2},
  ["The detail I'd want to keep is $thing.","I'd want to remember $thing."],
  ["Was there a particular moment when it all came back?","It reminds me of $glimpse $place. Is that close?"])
 form("participate",{reciprocal:5,opinion:3,explore:3,address:1,request:2,fiction:-1.5},
  ["I'd choose $glimpse $place.","I'd make time for $thing.","I like the idea of $thing."],
  ["I wonder what it would be like to $act.","I could spend a while imagining what came before it.","It sounds like a good excuse to $act."])
 form("invent",{fiction:4,explore:2,continuing:3,ask:1.6,joint:1.6,unusual:2.5},
  ["I'd let $actor notice $thing first.","I wonder who last saw $thing with $other.","What if $thing used to belong to $actor?"],
  ["That could explain $other.","Maybe that's why someone left $glimpse $place.","I'd give $actor a reason to $act."])
 form("relate",{unusual:4,sensory:3,habit:3,tension:2,self:1,past:1,fiction:-2,wonder:2},
  ["I keep coming back to $thing.","There's something about $thing that makes me curious."],
  ["Do you think you'd notice if it were missing?","What else was happening around you?"])
 form("follow",{continuing:5,fiction:3,ask:1,wonder:2,unusual:1},
  ["What if $thing is the reason $other is there?","I'd bring back $other."],
  ["Only this time $actor knows how to $act.","That's the connection I'd follow."])
 const dims=Object.keys(m.read)
 if(!dims.length)throw Error("Empty agenda")
 return m
}
const project=(m:Agenda,lines:string[])=>{
 let x=new Map<number,number>()
 for(const line of lines){
    const prev=x
    x=new Map()
    for(const [k,v,n] of m.retain)if(prev.has(k))x.set(v,prev.get(k)!*n)
    const ids=tokens(fold(line))
    for(let i=0;i<ids.length;i++)for(let n=1;n<5&&n<=i+1;n++){
       for(const [k,w] of m.read[hash(ids.slice(i+1-n,i+1).join(" "))]??[])x.set(k,Math.max(x.get(k)??0,w))
    }
 }
 return (k:string|number)=>x.get(typeof k==="number"?k:key(k))??0
}
export function continueAgenda(lex:Lexicon,state:Work,input:string,data:Binding[],plans:Plan[],cues:[string,number][]){
 const m=lex.m.agenda,w=lex.m.dialogue!
 if(!m||!w.agenda)return
 const history=state.focus.experience?.past.slice(-6)??[],last=history.at(-1)
 const lines=[...history.map(t=>t.user),input],all=lines.join(" ")
 const signal=project(m,lines)
 if(signal("pause")||signal("repair"))return
 const current=signal("fiction"),text=fold(input),low=clean(fold(clauses(input).at(-1)??""))
 const ideas=lines.slice().reverse().flatMap((line,i)=>associative(lex,line,data).map(p=>({...p,score:p.score/(1+i*.4)}))).sort((a,b)=>b.score-a.score)
 const terms=lines.slice().reverse().flatMap(s=>details(lex,s)).filter(k=>!/^i$|^you$|^letter$|^reply$|^thing$|^words$|^question$|^whole$|^little$|^day$|^someone$|^help$/.test(k.head))
 const nearest=ideas[0]
 const topic=terms.find(t=>!/^(?:price|buy|sale|store|shop|cost|pay|currency)$/.test(t.head)&&t.tag!==18&&t.surface.length>2&&t.tag!==4)
 const other=terms.find(t=>topic&&t.head!==topic.head&&t.tag!==18)
 const kin=all.match(/\b(?:my|your) (?:best |older |younger |little )?(?:sister|brother|friend|neighbor|father|mother|mom|dad|boss|aunt|partner|uncle|wife|husband|daughter|son|cousin|colleague|grandmother|grandfather)\b/i)?.[0]
 const person=kin?perspective(kin):undefined
 const actor=nearest?( /^[aeiou]/.test(nearest.actor)?"an ":"a ")+nearest.actor:undefined
 const fill:Record<string,string|undefined>={glimpse:nearest?.detail,act:nearest?.action,place:nearest?.place,thing:topic&&ref(topic.entity),other:other&&ref(other.entity),actor,person}
 const fillPath=(a:number[])=>{
   const out:string[]=[]
   for(const k of a){
      const value=k>0?lex.m.words[k]:fill[roles[-k-1]]
      if(!value)return
      out.push(value)
   }
   return join(out).replace(/([.!?] |[“])([a-z])/g,(_,a,b)=>a+b.toUpperCase())
 }
 const entries=new Map<number,number>()
 for(const [i,k,g] of m.links){
   // Effects of earlier mentions decay unless renewed by another turn.
   entries.set(k,(entries.get(k)??0)+g*signal(i))
 }
 const previous=history.map(h=>h.reply).join(" ")
 const address=signal("address")&&signal("reciprocal")
 const writing=signal("draft")>.4&&signal("recipient")>.3&&(signal("phrase")||signal("strain")||signal("solution"))
 if(writing||signal("alone")&&signal("sensory")){
    for(const p of plans)if(/^explore |^engage (?!close)|^pursue |^invent |^story /.test(p.move))p.score-=8
 }
 if(writing&&/["“]/.test(input)&&/\b(?:start|say|maybe|like|write|something|how about)\b/i.test(input)){
    const quote=input.match(/["“]([^"”]+)["”]/)?.[1]??""
    const detail=details(lex,quote).find(d=>d.tag!==18)
    if(detail&&quote.length>=12)plans.push({move:"offer reflect",text:"I'd keep "+ref(detail.entity)+". That gives "+(person??"them")+" something real to answer. You could stop there.",score:17})
 }
 const personal=low.match(/^(?:what (?:would|do|could) you |do you (?:ever )?)([a-z]+)(?: if you could| anything| too| for fun| yourself)?$/)
 if(personal&&/^(?:collect|save|keep|make|write|paint|draw|read|eat|see|pick|choose|take|photograph|remember|notice|hear|listen|watch|bring)$/.test(personal[1])){
    const predicate=personal[1]
    const v=ideas.find(t=>!history.slice(-3).some(r=>r.reply.includes(t.detail)))
    const thing=v?.detail??"an unfinished story"
    const example="I'd want to know what happened next."
    plans.push({move:"offer reciprocity",text:"If I could "+predicate+" something, I'd choose "+thing+". "+(v?"It might help me "+v.action+".":example),score:21})
 }
 if(!writing&&input.includes("?")&&!/["“]/.test(input)&&(address||/\byour\b/.test(text))&&signal("opinion")&&/\b(?:day|afternoon|night|weekend|morning|evening|sunday)\b/i.test(all)&&!current){
   const v=nearest
   plans.push({move:"offer personal",text:v?"I'd take a little time to "+v.action+ ". Is there anything you'd like to leave out of the day?":"I'd want a long conversation with someone who's in no hurry. I'd be curious where we'd end up.",score:19})
 }
 if(current&&/\b(?:cost|price|pay|charge|worth)\b/.test(low)&&topic&&other&&input.includes("?")){
    const currency=ideas.find(i=>!/\b(?:price|cost|market|money|shop|sell|buy)\b/.test(i.topic)&&!/receipt/.test(i.detail))??{detail:other?"a memory of "+ref(other.entity):"a secret"}
    if(currency)plans.push({move:"offer trade",text:"I'd make the price "+currency.detail+". That would tell us who really wants "+ref(topic.entity)+".",score:15})
 }
 if(/^(?:you (?:said|asked|could)|no|if i|whenever|when i|try|thanks|thank you|i meant|instead|that's|please|let's stop|sorry|i'm sorry)\b/i.test(text))return
 const strong=plans.some(p=>p.fact&&p.score>12||p.score>14&&/^(?:learn|discover|engage |apply|condition|correct|rule|offer |story beat|answer)/.test(p.move))
 if(strong&&!writing)return
 if(writing&&signal("strain")&&!signal("solution")&&!signal("request")&&!signal("joint")&&history.some(t=>t.move==="offer reassure")){
   plans.push({move:"offer support",text:"You can show someone that you miss them without asking for an answer right away. Want to try a line together?",score:15})
 }
 const active:string[]=[]
 for(const title of ["opening","reassure","participate","evoke","remember","invent","relate","follow"]){
    const n=key(title),strength=entries.get(n)??0
    if(strength<7.9)continue
    if((title==="opening"||title==="reassure")&&(!writing||current))continue
    if(title==="opening"&&!signal("request")&&!signal("solution")&&!signal("joint"))continue
    if(title==="reassure"&&!signal("strain"))continue
    if(title==="evoke"&&!(signal("alone")&&signal("sensory")))continue
    if(title==="participate"&&!(address&&signal("opinion")||signal("reciprocal")&&signal("explore")))continue
    if((title==="invent"||title==="follow")&&(!current||!last||!input.includes("?")))continue
    if(title==="remember"&&!signal("past"))continue
    if(title==="relate"&&(!signal("unusual")||!signal("self")))continue
    const parts=[0,1].map(j=>m.paths.filter(([i,k])=>i===n&&k===j).map(([,k,t])=>fillPath(t)).filter((s):s is string=>!!s&&!previous.includes(s)))
    if(!parts[0].length||!parts[1].length)continue
    active.push(title)
    const trace="offer "+title
    let count=0
    for(const a of parts[0])for(const b of parts[1]){
       if(dot(a,b)>.62||/(\b(?:the|a|an)) (?:the|a|an) /i.test(a+" "+b))continue
       const offset=(hash(a+b+all)%43)*.01-.3*count++
       const priority=title==="opening"&&signal("solution")?4:0
       const score=(Math.min(15.8,4+strength*.79)+offset+priority)*w.agenda
       plans.push({move:trace,score,text:cap(a)+" "+cap(b),basis:"I was following the aim of our conversation and combining it with a detail you offered."})
    }
 }
 if(active.length)cues.push(["active intentions",active.length])
}
