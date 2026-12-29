import type {Lexicon} from "./encode"
import {hash,Kind as K,Work,Binding,project,Meaning} from "./plastic"
import {fold,Trace} from "./types"
import {clean,cap,Plan} from "./realize"
import {key,content,perspective,named,bare,render,dot,root} from "./syntax"

// A proposal is private working memory. The projected preference contains
// the move and context, never the proposed claim or a transcript.
export type Idea={mode:string,features:number[],anchors:string[],roles:string[],detail:string,reason:string,step:number}
type Edge=[number,number,number]
const input=(s:string)=>hash("topic:"+s)
const unit=(s:string)=>hash("proposal:"+s)
const lane=0x72b00000
const address=(x:number)=>lane+(x&0xfffff)
export function initiativeWeights(){
 const map:Record<string,Record<string,number>>={
   mechanism:{available:7.2,instrument:3,repeat:1.8,play:.3,personal:.4},
   discovery:{available:7.8,instrument:3,repeat:.5,personal:-3},
   inversion:{available:6,play:10,fiction:1.1,personal:-1},
   sight:{available:7,observed:4,play:1},
   position:{available:7.5,observed:3,play:4},
   exchange:{available:8,parallel:4,play:1},
   memento:{available:8,personal:6},
   compare:{available:7.6,parallel:4,repeat:1.1,play:.6},
   consequence:{available:7.8,previous:3.3,repeat:1},
   pattern:{available:6.2,repeat:4.8},
   old:{available:5.4,parallel:3.2,fiction:2},
   fiction:{available:9,fiction:2,continue:11},
   fulfil:{available:5,goal:5,direct:12},
   match:{available:8,goal:6,direct:8},
   difference:{available:9,conflict:3.2},
   test:{available:7.6,conflict:3.8,previous:1},
 }
 const r:Edge[]=[]
 for(const [k,w] of Object.entries(map))for(const [f,v] of Object.entries(w))r.push([input(f),unit(k),v])
 return r
}

export function closing(s:string){
 if(!s.includes("?")&&/\b(?:thanks|thank you) (?:again|for (?:that|this|the help|the chat|helping|your help|taking|everything|talking|listening|being here))\b/i.test(s))return true
 const last=clean(s).replace(/[’]/g,"'").split(/[.!?]\s+/).at(-1)!
 return /^(?:(?:thanks|thank you|ok(?:ay)?|well|alright|finch|anyway|and|so|for now|that's it|right)[,! ]+)*(?:i'm heading (?:out|home)(?: now)?|time to (?:go|head home)|bye(?: bye)?|goodbye|good night|goodnight|see you(?: later| tomorrow| next time| soon)?|talk (?:soon|later|to you later)|(?:i |we )(?:have|need|ought|must|gotta) (?:to )?(?:go|leave|run|head out|get going|stop)|let's (?:leave it there|stop here|call it a day)|that's all for (?:today|tonight|now))(?:[, ]+(?:now|then|finch|for now|thanks|thank you|everyone|bye|goodbye|see you))*$/i.test(last)
}

const refusal=/\b(?:stop asking|don't ask|skip that|let's move on|drop it|not interested|change the subject|irrelevant|off topic|wrong subject|that makes no sense|don't like that|that's boring|not what i meant|stick to (?:the subject|the point|the question|my question|the topic)|please stop)\b/i
export function listen(lex:Lexicon,state:Work,text:string,turn:Trace){
 const f=state.focus.idea
 if(!f||f.step>1||!lex.m.dialogue!.uptake||!lex.m.dialogue!.initiative)return
 const s=fold(text).replace(/’/g,"'")
 const rejection=refusal.test(s)
 const signal=content(s).filter(t=>f.anchors.includes(t))
 const explicit=/\b(?:love|like|follow|pursue|explore|enjoy) (?:that|this|your) (?:thought|question|idea|direction|point|suggestion)|great question|tell me more about that|interesting (?:idea|thought|question)|let's follow that/.test(s)
 if(!rejection&&!explicit&&(!!f.step||!signal.length||content(s).length<3||/^(?:why did you|you said|what do you mean|are you saying|no,|that isn't)/.test(s)))return
 const amount=rejection?-3.3:explicit?2.5:.95
 const r=project(lex,{kind:K.Interest,a:f.mode,v:amount>0?"favor":"avoid",b:rejection?"redirection":explicit?"encouragement":"continued idea"})
 for(const x of f.features)r.push(address(x),unit(f.mode),amount/f.features.length)
 ;(turn.updates??=[]).push(r)
 turn.cues.push(["partner response",amount])
}

const role=(s:string)=>named(s)||/^(?:the |my |your |our |its |his |her |their |you$|they$)/i.test(s)?perspective(s):"the "+bare(s)
const adequate=(s:string)=>s.length<52&&/^[A-Za-z][a-zA-Z '-]*$/.test(s)&&!!content(s).length&&!/^(?:a |the )?(?:there|this|that|these|those|what|anyway|then|just|you|us|all|well|again|he|she|it|they|her|him|them|how|yes|no|now|here|why|maybe|probably|perhaps|we|me|one|another|i|if|some|something|someone|nothing|anything|your turn|please|next|today|yesterday|later|earlier|pick|choose|help|instead|sure|give|try|let|make|imagine|tell|first|finally|but|so|please|thanks|think|add|ask|keep|for|only|let's|nope|did|could|when|don't)\b/i.test(s)
const goal=/^(?:want|wish|hope|need|aim|plan|intend)$/
const provider=/^(?:give|supply|bring|make|provide|offer|deliver|create|produce|lend|send|return)$/
const scene=(p:Meaning)=>[K.Action,K.Location,K.Property].includes(p.kind)&&(adequate(p.a)||p.a==="you")&&p.a.length<35&&p.b.length<90&&!/[.!?,“”"]/.test(p.b)
const reference=(s:string)=>s.replace(/^the /i,"").replace(/^(my|our) /i,"your ")
const shortThing=(s:string)=>s.split(/\s+(?:to|with|at|near|until|and|behind|from|under|into|for|in|on|by|as|through|because|while|before|but)\s+/i)[0]
const target=(s:string)=>key(s.replace(/^to /i,"").replace(/^(?:some |more |enough )/,""))
const term=(s:string)=>perspective(s).replace(/^(a|an) /i,"the ").replace(/^The /,"the ")
const norm=(s:string)=>clean(fold(s)).replace(/’/g,"'")
const evidence=(p:Meaning)=>render(p,role(p.a))
const direct=/^(?:what|how|why|do|does|did|have|can|will|are|is|was|would|doesn't|could|tell|explain|who|where|when|if|suppose|give|please)\b/i

export function propose(lex:Lexicon,state:Work,text:string,question:boolean,data:Binding[],plans:Plan[],cues:[string,number][]){
 const w=lex.m.dialogue!
 if(!w.initiative)return
 const s=norm(text),focus=state.focus,prior=focus.idea
 const past=focus.experience?.past.slice(-5)??[]
 const recent=past.map(p=>p.user).join(" ")
 const fresh=data.filter(p=>p.index>=state.blocks.length&&scene(p))
 const here=data.filter(p=>p.index>=(focus.start??state.blocks.length)&&scene(p))
 const earlier=here.filter(t=>t.index<state.blocks.length)
 const last=past.at(-1)
 if(refusal.test(s)){
   if(prior&&!question)plans.push({text:"Understood. I'll leave that thread there.",score:27,move:"yield"})
   return
 }
 if(/\b(?:just listen|don't want advice|don't want to talk|let me finish|hold on|just wanted to tell|hear me out|stop here|thanks for listening)\b/.test(s)||last?.move==="sit with")return
 const story=/\b(?:our story|tell a story|make up a story|telling a story|the story|a tale|new story|bedtime story|story together|let's imagine|in this scene|character|fiction|fairy tale|next chapter|a story)\b/i.test(text+" "+recent)||past.some(e=>/^(take turns|story beat|idea fiction)$/.test(e.move))
 const extend=/\b(?:your turn|add a line|you go next|what (?:might |could |should )?happens? next|go on with|continue|take it from here|give me an ending|end our story|what should happen next)\b/i.test(s)
 const follow=/\b(?:what\x27s (?:different|the difference|the detail|the choice|the reason|the clue|next)|what (?:is |was |would be |might be |do you think is )?(?:the |that )?(?:detail|different|difference|change|clue|test|reason|surprise|choice)|what changed|which (?:one|detail)|why|how (?:so|come|would|could|do|can)|explain|what do you mean|tell me more|what next|what about|what do you think|what makes you|what would you|what are you|go on|say more|what if|then what|keep going|your turn|what happens next)\b/i
 if(prior&&prior.step<2&&!["match","fulfil"].includes(prior.mode)&&!(/^(?:who|where|when|what (?:is|was|did|does)|did|does|is|was|can you tell me)\b/.test(s)&&!/\b(?:you|that|difference|detail|choice|clue|mean|different|question|think)\b/.test(s))){
   const use=prior.anchors.some(x=>content(s).includes(x))
   const related=prior.roles.some(x=>x.length>2&&content(s).includes(x))||/\b(?:them|those|each other|their|together|the two|that idea|your suggestion|a comparison|comparison group)\b/.test(s)
   const anaphora=/\b(?:you|them|their|us|they|it|your|that|there|those|this|we|the two|each other)\b/.test(s)
   const prompted=(follow.test(s)||related&&(/\?/.test(text)||/\b(?:introduce|agree|see|meet|maybe|perhaps|I'd|could|watch|imagine|reminds)\b/i.test(text)))&&s.length<140&&(!fresh.length||use||related)&&(use||anaphora||related||s.split(" ").length<4||/\b(?:detail|difference|different|choice|clue|surprise|change)\b/.test(s))
   const respond=prompted||/^(?:that|this)\x27s (?:a )?(?:great|interesting)|^(?:i |we )(?:love|like) (?:that|this|your) (?:question|idea|suggestion)/.test(s)||use&&(!question||/what|how|why/.test(s))
   const request=/\b(?:which|what|who|where|when)\b/.test(s)&&!/\b(?:detail|idea|suggest|different|choice|clue|would you|that|difference|happens next|you mean|your|what if|do you think)\b/.test(s)
   if(respond&&!request&&!/^(?:no|actually|instead|you said|i mean|different subject|let's change|new topic)\b/.test(s)){
     const reason=prior.step===1||/^(?:why|what makes you|how come)/.test(s)
     const line=reason?prior.reason:prior.detail
     if(!past.some(t=>norm(t.reply)===norm(line))&&line)plans.push({move:"pursue idea",text:line,score:(prompted?28:13)*w.initiative,idea:reason?undefined:{...prior,step:1},basis:prior.reason})
   }
 }
 const q=question||direct.test(s)||text.includes("?")
 const eligible=!q&&!/^(?:do not|correct|right|say|when|thanks|remember|so |no|actually|let's|try |ask |i meant|nope|good |yes|for example|imagine|that|you|you'd|your |instead|not quite|start |teach|if |whenever|new |tell |i'm sorry)/i.test(s)&&!/\b(?:sad|died|dead|upset|depressed|scared|worried|sorry|afraid|hurt|nervous|anxious|help me|meant|mistake|lonely|terrible|devastated|death|sick|miss|disappointed)\b/.test(s)
 const general=extend||/\b(?:anything (?:you|else)|what (?:do you think|strikes you|do you notice|are you curious about)|any (?:thoughts|ideas)|what stands out|your thoughts|what would you ask|can you think of|how about you)\b/.test(s)
 const feats=new Set<string>(["available"])
 if(story)feats.add("fiction")
 if(extend)feats.add("continue")
 if(q)feats.add("direct")
 if(/\b(?:always|usually|never|every|keeps?|kept|often|again|regularly|each|sometimes|twice|whenever)\b/.test(s))feats.add("repeat")
 if(/\b(?:weird|ridiculous|hilarious|funny|haha|silly|joke|amusing|laugh|playful|lol|absurd)\b/.test(s))feats.add("play")
 if(/\b(?:i|my|we|our)\b/.test(s))feats.add("personal")
 const strength=new Map<number,number>()
 for(const row of state.blocks){
   if(row[1]!==K.Interest)continue
   for(let j=3;j<row.length;j+=3)if(row[j]>=lane&&row[j]<lane+0x100000){
      const k=hash(row[j]+"/"+row[j+1])
      strength.set(k,(strength.get(k)??0)+row[j+2])
   }
 }
 const offer=(mode:string,line:string,detail:string,reason:string,tags:string[],allow=false)=>{
   if(!allow&&!eligible&&!general||line.length>230||past.some(p=>norm(p.reply)===norm(line)))return
   const features=[...new Set([...feats,...tags])].map(input)
   const output=unit(mode)
   let z=0,learned=0
   for(const [a,b,c] of lex.m.initiative!)if(b===output&&features.includes(a))z+=c
   for(const v of features)learned+=strength.get(hash(address(v)+"/"+output))??0
   learned=Math.min(4,Math.max(-7,learned))*w.uptake
   const repeated=past.filter(e=>e.move==="idea "+mode).length
   z+=learned-5*repeated+(general&&!extend?3:0)
   if(!extend&&prior&&!prior.step)z-=4
   const anchors=[...new Set(content(line))].filter(k=>k.length>2&&!content(text+" "+recent).includes(k)&&!["would","idea","maybe","think","might","there","want","come","could","look","seem","wonder","sure"].includes(k))
   if(z<4)return
   if(learned)cues.push(["preference for "+mode,learned])
   plans.push({text:line,idea:{mode,detail,features,anchors,reason,roles:content(text+" "+line+" "+detail),step:0},move:"idea "+mode,score:z*w.initiative,basis:reason})
 }
 // Compare the actor, predicate and object of an intention with later
 // evidence. Unknown modifiers or a different actor leave a gap.
 if(q&&/\b(?:plan|promise|intend|agree|goal|manage|did .* do|follow through|kept|keep|what .* wanted)\w*\b/.test(s)){
   const agent=(x:string)=>/^(?:i|we|you)$/i.test(x)?"you":key(x)
   for(const p of here.filter(p=>p.kind===K.Action&&/^(?:plan|plann|promise|promis|agree|agre|want|hope|intend|aim|pledge|pledg|need|decide|decid)$/.test(p.v))){
      const m=p.b.match(/^(?:(?:[A-Z][a-z'-]+|me|you|us|them|him|her) )?to ([a-z'-]+)(?: (.*))?$/)
      if(!m||!p.extra||/n't|not|never/.test(p.extra)||!m[2]||/\b(?:it|him|her|them|you|me|us)\b/.test(m[2]))continue
      const act=here.find(x=>x.index>p.index&&x.kind===K.Action&&root(x.extra??x.v)===root(m[1])&&target(x.b)===target(m[2]!)&&!/\b(?:may|can|will|would|should|could|might)\b/i.test(x.extra??""))
      if(!act)continue
      const actor=role(p.a),different=agent(p.a)!==agent(act.a)
      const mentioned=/\b(?:i|we|my|our)\b/.test(s)?p.a==="you":dot(s,p.a+" "+m[2])>0||/^(?:did (?:he|she|they)|was (?:that|it))\b/.test(s)
      if(!mentioned)continue
      const description=actor+" "+p.extra+" "+perspective(p.b)
      const reason=cap(description)+". "+cap(evidence(act))+"."
      const ans=different?"The action matches, but the person is different. ":/not|n't|never/.test(act.extra??"")?"No. ":"It looks that way. "
      offer("fulfil",ans+reason,"Was it important who did it, or only that it got done?",reason,["goal"],true)
      break
   }
 }
 // A goal and an outcome may be asserted in different utterances.
 for(const a of here.filter(t=>goal.test(t.v)&&t.b&&t.kind===K.Action).slice(0,4)){
   const b=here.find(p=>p.kind===K.Action&&provider.test(p.v)&&p.b&&!/not|never|will|may|can|n\x27t/.test(p.extra??"")&&p.a!==a.a&&target(p.b)===target(a.b))
   if(!b||/not|never|will|may|can|n\x27t/.test(a.extra??"")||(!fresh.includes(a)&&!fresh.includes(b)&&!q))continue
   const asks=q&&/\b(?:want|need|enough|meet|satisfy|provide|solve|succeed|goal|work)\w*\b/.test(s)&&dot(text,a.a+" "+b.a+" "+a.b)>0
   if(q&&!asks)continue
   const why=cap(evidence(a))+", and "+evidence(b)+"."
   const yes=asks&&/^(?:do|did|does|can|would|could|was|is|are)\b/.test(s)
   offer("match",(yes?"It looks that way. ":"")+why,"Would "+term(b.b)+" be enough on its own, or is there another condition?","The thing requested and the thing supplied are the same here.",["goal"],!!asks)
   break
 }
 // A turn can offer a contrast even if the statements are about
 // different things. Carry both sides of a stated tension.
 const parts=clean(text).split(/,?\s+(?:but|yet|even though|although|whereas)\s+/i)
 if(parts.length===2&&eligible&&parts.every(p=>content(p).length>1&&p.length<84&&!/[?!."]/.test(p))){
   const left=perspective(parts[0]).replace(/^You/,"you"),right=perspective(parts[1]).replace(/^You/,"you")
   if(/^(?:I |I'm |We |My )/i.test(parts[0])&&/^(?:I |I'm |we |my |it |she |he |the |they )/i.test(parts[1])){
      const goal=/\b(?:want|hope|like|wish|love|plan|trying|prefer|need|excited)\b/i.test(left)
      if(goal)offer("difference","Could you get the part you want without the part that puts you off? You said "+left+", but "+right+".","I'd try a small version first. Is there a setting where the second part would matter less?","I took the word “but” as a sign the two considerations pull in different directions.",["conflict"])
      else offer("test","I wonder if the two things can both be true. What would you expect to see if "+right+"?","I'd look for an example where both happen at once.",cap(left)+". I'm trying to reconcile that with the second part.",["conflict"])
   }
 }
 const next=extend&&(story||here.length>0)
 if(next){
   const twist=plans.find(p=>p.move==="story beat")
   const person=here.find(p=>p.a!=="you"&&adequate(p.a))?.a
   if(twist&&person){
     const actor=role(person)
     const detail=/drawing/.test(twist.text)?"In the picture, "+actor+" was looking straight at us.":/voice/.test(twist.text)?"The voice sounded just like "+actor+", only much older.":/choose/.test(twist.text)?"On the other side were two words, “Stay” and “Go”." : ""
     if(detail)twist.idea={mode:"fiction",step:0,detail,features:[input("fiction")],reason:"I wondered whether "+actor+" could be getting a message from the future.",roles:content(twist.text),anchors:content(twist.text).filter(t=>!content(text+" "+recent).includes(t))}
   }
 }
 if(!eligible&&!general&&!next)return
 // A reported sight contains a second, embedded scene. Keep the
 // speaker as observer. Never project our imagined cause as a fact.
 const sight=clean(text).match(/\b(?:i|we) (?:just |once |recently |actually )?(?:saw|noticed|found|watched|spotted) ((?:a |the |an |my |our )[a-z'-]+(?: [a-z'-]+)?) (?:sitting |lying |standing |waiting |hiding |sleeping |growing )?(inside|under|in|on|behind|beside|outside|beneath|near|above|at|on top of) ((?:a |an |the |my |our )[a-z'-]+(?: [a-z'-]+){0,2})$/i)
 if(sight){
    const visitor=term(sight[1].replace(/ (?:standing|sitting|waiting|growing|sleeping|hiding|lying)$/i,""))
    const place=term(sight[3]),where=sight[2]+" "+place
    if(!/\b(?:near|beside|at|outside)\b/.test(sight[2])){
      offer("sight","I keep picturing "+visitor+" "+where+". Do you think you'd find it there again tomorrow?","I'd check at the same time. It might be part of a routine that usually goes unnoticed.","A second sighting could help distinguish a habit from a chance encounter.",["observed"])
      if(feats.has("play"))offer("position","I think "+visitor+" has just claimed "+place+". Has anyone told the previous owner?","I'd start by asking for a week's rent.","I was imagining a dispute over who gets to live there.",["observed"])
    }
 }
 const memory=clean(text).match(/\b(my [a-z'-]+) (?:always |really )?(?:loved|liked|used to love|enjoyed) ([^.!?]{2,54})[.!].*?\b(?:wish|miss|remind|remember|think of)\b/i)
 if(memory){
   const person=perspective(memory[1]).replace(/^Your /,"your ")
   offer("memento","When you think of "+person+" and "+perspective(memory[2])+", is there one moment that comes back especially clearly?","It could be something small, even a sound or a phrase.","You connected a memory with something you wish you could share now.",["personal"])
 }
 const candidate=([...fresh,...(general?earlier:[])]).find(p=>p.kind===K.Action&&p.b&&!/^(?:say|ask|mean|think|have|tell|want|need|know|like|call|remember|seem|feel|imagine|teach|notice|learn|be|try|hope|give|wish|share|write)$/.test(p.v)&&!/\b(?:not|never|don't|doesn't|didn't|will|can)\b/.test(p.extra??""))
 if(!candidate)return
 const a=candidate,actor=role(a.a)
 const obj=shortThing(a.v==="keep"?a.b.replace(/^[a-z]+ing /i,""):a.b)
 if(!adequate(obj)||obj.split(" ").length>5)return
 const thing=term(obj)
 const other=earlier.find(p=>p.kind===K.Action&&p.v===a.v&&p.a!==a.a&&adequate(p.b)&&p.b!==a.b&&!fresh.includes(p))
 if(other&&/^(collect|make|paint|build|draw|find|save|grow|sell|cook|buy|wear|read|bring|bake)$/.test(a.v)&&!other.b.includes(" ")&&!obj.includes(" ")){
   const duo=role(other.a)+" and "+actor
   offer("exchange","I'd introduce "+role(other.a)+" to "+actor+". Imagine a trade between "+other.b+" and "+obj+".","I'd ask each of them which one they'd never give away. That might tell us what they value.","I noticed that "+duo+" do the same thing with different objects.",["parallel"])
 }
 if(other)offer("compare",cap(actor)+" and "+role(other.a)+" have something in common. "+cap(evidence(other))+", while "+evidence(a)+".","Could they have learned it from each other?","The action is the same. The objects are different.",["parallel"])
 const parallel=earlier.find(p=>p.kind===K.Action&&p.a!==a.a&&key(p.b)===key(a.b)&&p.v!==a.v&&adequate(p.a))
 if(parallel)offer("consequence",cap(thing)+" connects "+role(parallel.a)+" and "+actor+". Did they plan that?","I'd look at who had access to "+thing+" first.",cap(evidence(parallel))+". Then you mentioned that "+evidence(a)+".",["previous"])
 const tool=a.b.match(/^(.+?) (?:to|in order to) ([a-z]+ .+)$/i)
 if(tool&&/^(?:use|used|us|take|bring|get|find|pick|borrow|turn|push|drop|put|carry|hold|leave|throw|pull|roll|place|move|send|set|build)$/.test(a.v)){
   const goalText=perspective(tool[2]),device=term(tool[1])
   offer("mechanism","If "+device+" disappeared, could "+actor+" still "+goalText+"?","I'd look for a substitute. That could separate knowing the goal from repeating a routine.","A different tool for the same job would be evidence of flexibility.",["instrument"])
   if(a.a!=="you")offer("discovery","I wonder how "+actor+" learned to "+goalText+". Did someone show them, or did they figure it out alone?","I'd look for a newcomer who gets to watch "+actor+". What happens on the newcomer's first try?","I\x27d compare that first try with one by a newcomer who never saw the demonstration. A head start would be evidence for copying.",["instrument"])
   if(feats.has("play"))offer("inversion","At this rate "+device+" will want a job title. I'd put “assistant to "+actor+"” on the badge.","Imagine the interview. “Can you "+goalText+"?”","I was imagining the tool as an employee.",["instrument"])
 }
 if(feats.has("repeat")&&!tool)offer("pattern","I wonder what would happen if "+thing+" were missing just once.","I'd watch what "+actor+" does first. Searching for it would tell us something different from carrying on as usual.","A break in a routine can reveal which parts matter.",[])
 // Mention an older episode only as an association. A second actor
 // needs the same action and a distinct object. Fiction stays provisional.
 if(!other&&a.a!=="you"&&/^(?:build|open|paint|find|collect|plant|draw|carry|hide|make|eat|discover|catch|wear|lose|break|dig|read|climb|bake|invent|use|repair|buy|fix)$/.test(a.v)){
   const old=data.find(p=>p.index<(focus.start??state.blocks.length)&&p.a!=="you"&&p.kind===K.Action&&p.v===a.v&&key(p.a)!==key(a.a)&&scene(p)&&adequate(p.b)&&content(p.b).length<=3&&!/\b(you|me|i|my|your|his|her|us|they|she|he|who|their|our|him)\b/i.test(p.b)&&key(p.b)!==key(a.b)&&!named(p.a)&&!/[A-Z]/.test(p.b))
   if(old)offer("old","That reminds me of something from an earlier chat. "+cap(evidence(old))+". Could those two be connected?","I was thinking of "+role(old.a)+" and "+actor+". What if they swapped places?","I noticed the same action in both accounts. They could be unrelated.",["parallel"])
 }
 if(next){
   const item=role(bare(obj))
   if(item!==actor&&a.a!=="you"&&!/s$/i.test(item)&&!/^(?:her|his|my|their|your|its|some|more|any) /i.test(reference(item))&&!/^(?:the )?(?:to |in |for |with |of |at |from )/.test(item)){
     offer("fiction","A second "+reference(item)+" appeared beside "+actor+". There was just one way to tell them apart.","One cast its own shadow. The other cast the shadow of "+actor+".","I'd make the second one a clue that someone has been following "+actor+".",[])
   }
 }
}
