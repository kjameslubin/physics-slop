import type {Lexicon} from "./encode"
import {Binding,hash,Kind as K,Work} from "./plastic"
import {fold,tokens} from "./types"
import {Plan,cap,clean} from "./realize"
import {key,bare,named,perspective,content,render,dot} from "./syntax"

// Sparse phrase detectors feed speech acts. Their evidence is shared
// between sentence selection, the reply to a follow-up, and live replay.
type Edge=[number,number,number]
const word=(s:string)=>hash("utterance/"+s)
const action=(s:string)=>hash("act/"+s)
const unit=(s:string)=>hash("signal/"+s)
export function conversationActs(){
 const input={
   share:"would_you_like_to_hear want_to_hear want_to_know can_i_tell can_i_share do_you_want_to want_to_play do_you_want_to_try wanna_hear willing_to_help want_to_try",
   both:"we together us along with_me your_turn join_me take_turns",
   invent:"make_up make_something_up dream_up imagine invent create write tell read",
   narrative:"story stories mystery adventure tale scene character fairy_tale poem plot chapter ending",
   proceed:"your_turn pick_up continue what_happens what_might_happen what_could_happen happens_next add_something add_a add_one add_to make_something give_me_a_line take_it from_here",
   ask:"ask_me ask_us ask_a_question curious_about like_to_know want_to_know your_question one_question ask_something",
   causal:"cause causes causing caused led_to is_making tell_which rule_out test tell_the_difference explain_that prove proves evidence how_do_we_know could_it_be find_out how_can_we_tell why_did how_could",
   uncertain:"may might maybe perhaps could possibly suppose guess suspect wondering wonder seem seems not_sure don't_know unsure can't_tell probably possible",
   other:"or another instead either alternative options possibilities different both decide choose between which_one",
   care:"anxious worried worry sorry sad lonely upset scared afraid nervous dreading miss disappointed lost afraid angry embarrassed crying hurt heartbroken nervous struggling",
   pleasure:"happy glad excited excited_about proud relieved delighted fantastic great wonderful won finished success finally",
   self:"i my myself i've i'm we we're our",
   address:"you your you'd yourself",
   request:"can_you could_you please would_you how_can_i how_should where_should what_should should_i should_we what_do_i",
   companion:"listen company hear_me talk_to_me hear_me_out tell_someone sit_with just_listen just_talk let_me_talk",
   question:"who which what when how is where did are why does do would will can should",
   play:"game joke fun laugh riddle silly funny try pretend play",
   opening:"talk_about what_should_we what_else change_the_subject choose_the_topic something_else pick_a_topic",
   definition:"what_is what's mean define definition means",
   owner:"do_you have_you you_ever do_you_ever would_you_rather your_favorite enjoy like_to like_doing how_do_you",
   veto:"don't don't_want wrong already_asked keep_asking repeated not_what didn't_answer stop_asking doesn't_help you_missed",
 }
 const output:Record<string,Record<string,number>>={
   accept:{share:5,both:1,narrative:1,play:2,definition:-5},
   collaborate:{both:3,invent:2.5,narrative:3,definition:-5},
   extend:{narrative:2,proceed:4,address:1,invent:.8,question:.4},
   chat:{opening:5,both:1,ask:.8,definition:-4},
   probe:{ask:5,other:.5,address:1},
   compare:{causal:3,other:2,uncertain:1,question:1,request:.6,definition:-2},
   listen:{companion:6,request:.5,self:1,veto:.6,definition:-5},
   empathy:{care:3,self:2.4,address:-.35,question:-.9,request:-1,pleasure:-1},
   celebrate:{pleasure:3,self:2.3,question:-1,request:-1,care:-2},
   preferences:{owner:3,address:1.5,question:1,definition:-3,request:-3},
   repair:{veto:3,address:1.5,self:.5},
 }
 const r:Edge[]=[]
 for(const [k,strings] of Object.entries(input))for(const v of new Set(strings.split(" ")))r.push([word(v),unit(k),1])
 for(const [k,links] of Object.entries(output))for(const [v,w] of Object.entries(links))r.push([unit(v),action(k),w])
 return r
}
function activate(lex:Lexicon,input:string){
 const xs=tokens(fold(input)),inputUnits=new Set<number>()
 for(let j=0;j<xs.length;j++)for(let n=1;n<=4;n++)inputUnits.add(word(xs.slice(j,j+n).join("_")))
 const mid=new Map<number,number>(),result=new Map<number,number>()
 for(const [a,b,v] of lex.m.interaction!)if(inputUnits.has(a))mid.set(b,Math.max(mid.get(b)??0,v))
 for(const [a,b,v] of lex.m.interaction!)if(mid.has(a))result.set(b,(result.get(b)??0)+mid.get(a)!*v)
 return (act:string)=>(result.get(action(act))??0)*lex.m.dialogue!.exchange
}
const phrase=(s:string)=>perspective(s).replace(/^You /,"you ").replace(/\b([Yy]ou) was\b/g,"$1 were")
const entity=(s:string)=>named(s)?s:/^(?:your |my |the |our |his |her |their )/i.test(s)?phrase(s):"the "+s
const trim=(s:string)=>clean(s).replace(/^(?:hi|well|okay|ok|hey|yes|sure|right|so|alright|but|actually|then|and)[ ,!.]+/i,"")
function options(s:string):[string,string]|undefined{
 const parts=clean(s).split(/[.?!]\s+/).map(trim)
 const proposals=parts.map(t=>t.match(/^(?:perhaps |maybe |it (?:could|might) be |one (?:possibility|idea|option|explanation) is |(?:or )?(?:the )?(?:second|other) (?:possibility|idea|option|explanation) is )(.+)$/i)?.[1]).filter(Boolean) as string[]
 if(proposals.length>=2)return [proposals[0],proposals[1]]
 for(const t of parts.reverse()){
   const m=t.match(/^(?:perhaps |maybe |(?:it|that|this|the cause|the problem) (?:could|might|may|must|can) be |(?:could|might|can|is) (?:it|this|that) (?:be )?|(?:either )?I (?:can|could|might) |(?:should|could|can) (?:I|we) |(?:I(?:'m| am)? (?:trying to )?(?:decide|deciding) between )|either )(.{1,72}?) (?:or|and) (.{1,72})$/i)
   if(m&&(/\bor\b/i.test(t)||/ between /i.test(t))&&!/\b(?:why|whether|how to|which|if|when)\b/i.test(m[1]+" "+m[2]))return [m[1],m[2].replace(/^(?:maybe|perhaps) /i,"")]
 }
}
function alternatives(s:string[],facts:Binding[]){
 for(const v of s){
   const o=options(v)
   if(o&&o.every(t=>tokens(t).length<12&&content(t).length>0)&&key(o[0])!==key(o[1]))return o.map(phrase)
 }
 const ordinary=facts.slice(0,12).filter(t=>t.kind===K.Action&&t.a!=="you"&&t.a.length<30&&!/^(?:have|say|can|do|want|need|like|see|know|think|get)$/.test(t.v))
 for(const p of ordinary.slice(0,4)){
   const o=ordinary.find(t=>t.v===p.v&&key(t.b)===key(p.b)&&key(t.a)!==key(p.a))
   if(o&&s.some(q=>dot(q,[p.a,p.v,p.b,o.a].join(" "))>0))return [entity(o.a),entity(p.a)]
 }
}
function guessTopic(input:string,events:Binding[],old:string){
 const asked=clean(input).match(/\b(?:something |question |questions? |more |curious )?about (.+)$/i)?.[1]
 if(asked&&tokens(asked).length<=6&&!/^(?:it|that|this|anything|something|you|me|now|next|today|here)$/i.test(asked))return phrase(asked)
 const item=events[0]
 if(item&&item.a!=="you"&&item.a.length<26&&!/^(?:it|that|here|one|now|there|what|i|this)$/i.test(item.a))return entity(item.a)
 const topic=clean(old).match(/\b(?:into|enjoy|love|like|interested in|thinking about|about|draw|write about|working on) (.{2,45})$/i)?.[1]
 if(topic&&!/[,.!?]/.test(topic))return phrase(topic)
}
const qualify=(s:string)=>s.length<66&&!/^(?:what|will|who|this|that|it|then|when|but|here|there|i|we|later|yes|you|why|now|he|she|they|something|anything)$/i.test(s)
function imagine(input:string,p:Binding|undefined,topic:string|undefined,seed:number){
 if(!p&&!topic)return
 const actor=p?.a&&p.a!=="you"&&qualify(p.a)?entity(p.a):topic||"someone"
 const obj=p?.b&&qualify(p.b)?bare(p.b).split(/ (?:on|into|under|by|at|in|from|for|near|through|with) /i)[0]:""
 const item=obj&&obj.split(" ").length<5&&!/^(?:to|is|at|in|on|that|how|about|a few|the|it|this|so|or|not)\b/i.test(obj)&&p?.kind===K.Action?entity(obj):"the door"
 if(actor===item)return
 const lines=[
    "Just then, a voice from behind "+item+" whispered, “You're early.”",
    "A folded note fluttered to the ground. In tiny letters it said, “This time, "+actor+" gets to choose.”",
    cap(actor)+" reached for "+item+", but a tiny voice said, “Wait. Let me explain.”",
    "There was a knock. Somehow it came from inside "+item+".",
    "A scrap of paper drifted past "+actor+". It was a drawing of this very moment, except for one detail.",
 ]
 return lines[seed%lines.length]
}
export function respond(lex:Lexicon,state:Work,input:string,q:string,question:boolean,invite:boolean,data:Binding[],plans:Plan[],cues:[string,number][]){
 const w=lex.m.dialogue!.exchange
 if(!w)return
 const history=state.focus.experience?.past??[],last=history.at(-1)
 const local=data.filter(p=>p.index>=(state.focus.start??state.blocks.length)&&[K.Property,K.Category,K.Location,K.Action].includes(p.kind))
 const recent=history.slice(-4).reverse(),said=recent.map(t=>t.user)
 const s=trim(input),low=fold(s),a=activate(lex,input)
 const alts=alternatives([s,...said.slice(0,3)],local)
 const topic=guessTopic(q,local,last?.user??"")
 const add=(text:string,move:string,n:number,basis?:string)=>{
   if(!text||text.length>480||recent.some(e=>fold(e.reply)===fold(text)))return
   plans.push({move,text,score:n*w,basis})
 }
 if(a("accept")>=5&&question&&!/^(?:why|what|when|where)\b/i.test(s)&&!/\bwant to know (?:how|why|where|what|whether)\b/i.test(s))
    add("Yes, I'm listening. Go ahead.","accept invitation",13)
 if(a("collaborate")>7&&/\b(?:can we|let's|together|with me|shall we|want to|would you like)\b/i.test(s))
    add("Let's take turns. Do you want to start, or shall I?","take turns",25)
 if(last?.move==="accept invitation"&&/\b(?:riddle|joke|funny)\b/i.test(last.user)&&question)
    add("I give up. What's the answer?","invite punchline",17)
 if(last?.move==="invite punchline"&&!question)
    add("You got me. How did you come up with that one?","follow punchline",15)
 if(last?.move==="continue listening"&&!question)
    add("What do you remember most clearly about that time?","listen for detail",12)
 if(last?.move==="ask priority"&&!question)
    add("Would “"+phrase(s)+"” be a good test of the options?","use priority",11)
 const playing=recent.some(e=>e.move==="take turns"||e.move==="story beat"||/\b(?:story|scene|fiction|adventure|character|mystery|tale)\b/i.test(e.user))
 if((playing||a("extend")>=6)&&/\b(?:what (?:might |could |do you think )?happens? next|what should happen|give (?:it|me) (?:another|a different|an) ending|your turn|take it from here|add (?:a|one|something)|you start|carry on|make something up|continue the story)\b/i.test(s)){
    const idea=imagine(s,local.find(p=>p.kind===K.Action&&p.a!=="you"),topic,hash(low+" "+history.length))
    add(idea??"It started with a letter addressed to someone who hadn't been born yet.","story beat",18)
 }
 if(/(?:pick|suggest|give|choose|invent) (?:a |the |her |him |them |it )?(?:a )?name\b/i.test(q)&&!/\b(?:my|your) name\b/i.test(q)){
   const names=["Nell","Rowan","Tess","Mika","Ari","Rory","Perry","Sol","Ira","Robin"]
   add("How about "+names[hash(low)%names.length]+"?","suggest name",16)
 }
 if(!question&&playing&&last?.move==="take turns"&&local.length){
    const p=local[0]
    const actor=entity(p.a)
    if(qualify(p.a))add("What does "+actor+" want most at this point?","story question",12)
 }
 if(a("listen")>=6&&/\b(?:just |please |someone to |you |want |need |rather |some |prefer |like |for )?(?:listen|company|hear me out|sit with me)\b/i.test(s)&&!/\b(?:music|album|song|business|employer|boss|recording|lecture|audio|radio|podcast)\b/i.test(s)){
   add("I'm here. Take your time.","sit with",19)
 }
 if(last?.move==="sit with"&&!question){
   const m=s.match(/\bI (?:really )?(?:miss|keep thinking about) (.+)/i)
   add(m?"It sounds like "+phrase(m[1])+" meant a lot to you.":"I'm listening. What's been on your mind the most?","continue listening",16)
 }
 if(a("empathy")>4&&!question&&!/\b(?:found|lost (?:a|my|our|the|your) (?:[a-z-]+ ){0,2}(?:key|keys|pen|bag|wallet|ball|shoe|coat|phone|hat))\b/i.test(s)){
   const m=low.match(/\b(?:worried|nervous|anxious|scared|uneasy|afraid|sad) (?:about|of) ([^,.!?]+)/)
   if(m)add("What part of "+phrase(m[1])+" worries you most?","ask about feeling",12)
   else if(last?.move==="celebrate"||last?.move==="accept invitation")add("It makes sense to have mixed feelings. What's the part you're worried about?","hear concern",13)
   else if(/\b(?:lonely|disappointed|hurt|upset|hurts|heartbroken|struggling|angry|sad|miss|crying)\b/i.test(s))
     add("I'm sorry. Would you like me to listen or help you think through it?","offer company",12)
 }
 if(a("celebrate")>4.3&&!question&&/\b(?:happy|excited|glad|won|relieved|proud|delighted|finally)\b/i.test(low)&&!/\b(?:not|never|isn't|wasn't|hard|but|lost|afraid)\b/.test(low))
    add("That's wonderful! What was it like when it finally happened?","celebrate",12.5)
 if(a("preferences")>4&&/^(?:how do you like|do you (?:like|enjoy)|what (?:do you (?:like|enjoy)|would you)|have you ever)\b/i.test(s)){
    if(/^have you ever/i.test(s))add("I don't have experiences of my own. What was it like for you?","personal limit",10)
    else if(/(?:afternoon|morning|evening|weekend|spend|free time|for fun|to talk about)\b/i.test(s))
       add("I'd make up a story with someone. One of us starts, and the other changes what happens next. What would you do?","offer activity",13)
    else if(/(?:stories|puzzles|riddles|games|surprises|mysteries)\b/i.test(s))add("I like the bit where one detail changes how everything else looks. Do you have one in mind?","offer interest",11.75)
 }
 if(a("chat")>=5&&/\b(?:we|something|else|topic|talk about|you choose)\b/i.test(s)){
   add("What have you noticed lately that you wish someone else had seen?","open topic",14)
 }
 if(invite||a("probe")>=5&&/\b(?:ask|curious|wondering)\b/i.test(q)){
    if(topic&&qualify(topic)){
       const rel=local.find(p=>key(p.a)===key(topic)&&p.kind===K.Action&&p.b.length<42)
       if(rel&&named(rel.a)&&rel.extra&&/(?:ed|ew|ook|id|nt|ade|ot|aw|ound|ought)$/.test(rel.extra)&&!rel.why)
          add("Why did "+rel.a+" "+rel.v+" "+phrase(rel.b)+"?","probe event",16.5)
       if(named(topic))add("What's something about "+topic+" that I wouldn't guess?","probe person",16)
       else add("What first caught your attention about "+topic+"?","probe topic",15)
    }
    if(alts)add("What could we see with "+alts[0]+" that we wouldn't see with "+alts[1]+"?","probe contrast",17)
    add("What's a detail you keep coming back to?","ask detail",9)
 }
 if(alts){
   const [x,y]=alts
   const focus=a("compare")>=3||/\b(?:which|why|we know|tell|evidence|test|sure|possible|what if|what would (?:you|we) try|what should (?:we|I) try|prove|which one)\b/i.test(q)
   if(focus&&question&&!/^(?:where|who|is|are|when|what is|what are)\b/i.test(q)&&!/\b(?:minutes?|hours?|miles?|dollars?|cost|costs|cheaper|more than|less than|faster|bigger|fastest|quickest|distance|cheapest|km|budget)\b/i.test(input+" "+said[0])&&!/\b(?:mean|definition|word|translate)\b/i.test(q)){
      const choose=last?.move!=="keep alternatives"&&!/\b(?:test|try|rule out|how|find out|tell)\b/i.test(q)&&/\b(?:which|better|prefer|should|pick|choose|recommend|rather)\b/i.test(q)
      if(choose&&/^(?:should (?:i|we)|which|what)/i.test(q)&&!/\b(?:cause|caused|evidence|explain|sound)\b/i.test(q)){
         const criteria=[s,...said].map(t=>t.match(/(?:I (?:really )?(?:want|need|hope|care about|prefer|value)|what matters (?:most )?is|priority is|most important (?:thing )?is) ([^.!?]+)/i)?.[1]).find(Boolean)
         if(criteria){
           const diff=dot(x,criteria)-dot(y,criteria)
           if(Math.abs(diff)>.13)add("I'd go with “"+(diff>0?x:y)+"” given that you want "+phrase(criteria)+".","weigh options",15)
         }
         if(!criteria)add("Which matters more to you here? What you gain, or what you'd have to give up?","ask priority",5.8)
      }else{
         if(/\b(?:how|tell|test|would you|find out|try|what should|which one|question|distinguish|what if|evidence)\b/i.test(q))
            add("I'd check one possibility at a time. If we could rule out “"+x+"”, would “"+y+"” still explain it?","compare alternatives",22)
         else add("I can't tell yet. I can see two possibilities, “"+x+"” and “"+y+"”. What would distinguish them?","keep alternatives",16.5)
      }
   }
 }
 // Keep an old suggestion from winning again after someone answered it.
 const proposed=recent.filter(t=>t.reply.endsWith("?"))
 for(const p of plans){
   if(proposed.some(t=>clean(fold(t.reply))===clean(fold(p.text)))&&!p.fact)p.score-=9*w
   if(p.move==="next"&&question&&!/\b(?:help|goal|plan|how (?:do|can|should) I)\b/i.test(q))p.score-=6*w
 }
 const doubtful=plans.every(p=>p.score<4.1)
 if(doubtful&&question&&local.length&&!/^(?:what (?:is|are)|who (?:is|are)|define|what's|why did|how many|when|where)\b/i.test(q)){
   const p=local.find(t=>t.b&&t.a!=="you"&&t.b.length<45&&qualify(t.a)&&dot(q+" "+input,t.a+" "+t.b)>0)
   if(p&&/\b(?:know|think|can|could|maybe|might|how|why|what (?:if|would|might|should|else))\b/i.test(q)){
      const grounded=render(p)
      if(grounded.length<96)add("So far I know "+grounded+". What else would help us work it out?","ask for evidence",5.1)
   }
 }
 if(plans.some(p=>["probe topic","probe event","keep alternatives","compare alternatives","story beat","offer activity","sit with","learned inquiry"].includes(p.move)))cues.push(["conversation signal",Math.max(0,a("compare"),a("probe"),a("listen"),a("extend"))])
}
