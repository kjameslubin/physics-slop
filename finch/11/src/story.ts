import {Binding,Focus,Kind as K,Meaning,hash} from "./plastic"
import {Lexicon} from "./encode"
import {fold} from "./types"
import {article,bare,content,key,dot,named} from "./syntax"
import {Plan,cap,clean,punctuation} from "./realize"
import {lexicalBreadth} from "./grounding"

// Narrative events occupy a separate context. Teacher demonstrations can
// provide a reusable event sequence, including a problem and a resolution.
// Invented claims about a character never become beliefs about an owner.
export type Scene={actor:string,name:string,place:string,goal:string,conflict:string,ending:string,lines:string[],source?:number}
type Thread={aim:string,difficulty:string,solution:string,consequence:string,theme:string}
const motifs:Thread[]=[
 {theme:"leave home adventure lost return direction",aim:"find a way home before dark",difficulty:"the path ended at a stream",solution:"tiny footprints ran along the bank to a fallen tree",consequence:"On the other side was the familiar light of home."},
 {theme:"music lonely listen song friends noise",aim:"hear a song nobody had heard before",difficulty:"even the birds had gone quiet",solution:"a drop of water hit a hollow log, and another answered",consequence:"By the time the rain stopped, everyone was singing along."},
 {theme:"secret mystery small animal tree garden",aim:"find out who was stealing the seeds",difficulty:"all the tracks led straight into a wall",solution:"a sneeze gave away a family of mice in a crack at the bottom",consequence:"The next morning there were two bowls of seeds."},
 {theme:"fly high dream stars moon night sky",aim:"take the moon home",difficulty:"every time a ripple crossed the water, the moon broke into little pieces",solution:"the water went still again and the pieces fitted back together",consequence:"A jar of water on the windowsill turned out to be all it took."},
 {theme:"sea water river ocean fish shore shark whale seal dolphin sailor boat ship crab beach turtle mermaid octopus",aim:"send a message across the sea",difficulty:"the tide kept bringing the bottle back",solution:"one morning a second bottle washed up beside it",consequence:"Inside was a note that read, “I live upstream. Try the river.”"},
 {theme:"fear scary brave dark light shadow",aim:"meet the monster that came out at night",difficulty:"it grew bigger with every step toward the lantern",solution:"a gust of wind blew out the flame and the monster vanished",consequence:"That was the night the two of them learned to make shadow puppets."},
 {theme:"cold winter weather share warm kindness",aim:"save the last bit of summer",difficulty:"the flowers were gone and the first snow was falling",solution:"a dry seed rattled in an empty pod",consequence:"All winter, a little pot of soil sat in the warmest corner of the kitchen."},
 {theme:"time morning late clock surprise",aim:"wake up before sunrise",difficulty:"the old clock had lost both hands",solution:"a rooster offered to help in exchange for breakfast",consequence:"At dawn the rooster woke the entire village. Breakfast took all day."}
]
const places=["at the edge of a wood","behind the last house in town","near an abandoned mill","by a narrow creek","beside an old stone bridge","on a hill above the village"]
const replace=(s:string,what:string,withWhat:string)=>{
 if(!what)return s
 const name=what.replace(/[.*+?^$()|[\]\\]/g,"\\$&")
 return s.replace(new RegExp("\\b"+name+"\\b","gi"),withWhat)
}
export function example(input:string){
 const t=input.replace(/^(?:here(?:'s| is) (?:an example|(?:a|my) (?:short )?story)|(?:a|my) story|(?:for example|try this|a better story))(?:[. :,]+|$)/i,"")
 const s=t.split(/(?<=[.!?])\s+/)
 if(s.length<2||s.length>7||t===input&&!/^once (?:upon|there)/i.test(input))return
 const m=s[0].match(/^(?:once (?:upon a time|there was) [, ]*)?(?:(?:a|an|the) )?(.+?) (?:wanted|hoped|wished|needed|tried|decided) to (.+)$/i)
 if(!m||m[1].split(" ").length>6)return
 const lines=s.slice(1)
 return {kind:K.Story,a:bare(m[1]),v:"wanted",b:clean(m[2]),extra:lines.slice(0,-1).join(" ")||undefined,why:lines.at(-1)} as Meaning
}
function request(q:string){
 return !/^(?:would you like to hear|can I tell|do you (?:know|remember|want)|I (?:want|am going) to tell)\b/i.test(q)&&/\b(story|tale|fable|bedtime story)\b/i.test(q)&&/\b(tell|make|write|give|another|invent|like|short|share|hear|want|create|imagine|could|read|about)\b/i.test(q)&&!/^(?:what|why|who|when|where|how)\b/i.test(q)
}
function invent(lex:Lexicon,q:string,links:Binding[],old:Focus,story?:Binding){
 const match=q.match(/(?:about|featuring|called|with|starring) (.+?)(?:,? please)?$/i)
 const cast=(match?.[1]??(old.scene&&/another|different/i.test(q)?old.scene.actor:"a fox")).split(/ (?:in|on|at|near|by|beside|under) (?:a |an |the )?/i)
 const where=match?.[1].slice(cast[0].length).trim()||""
 const role=cast[0].split(/ (?:who|that|and) /i)
 const actor=bare(role[0]),proper=named(actor),name=proper?actor:"the "+actor
 const seed=hash(q+" "+(old.step??0))
 let place=where||places[seed%places.length]
 const related=links.filter(p=>p.kind===K.Category&&key(p.a)===key(actor))
 const goal=links.find(p=>p.kind===K.Action&&p.v==="want"&&key(p.a)===key(actor))
 const bag=[q,...related.map(p=>p.b),goal?.b||""].join(" ")
 if(story){
   const fill=(s:string)=>replace(s,story.a,actor)
   const aim=fill(story.b),conflict=fill(story.extra??""),ending=fill(story.why??"")
   const lines=[punctuation(cap(article(actor))+" wanted to "+aim),conflict,ending].filter(Boolean)
   return {actor,name,place:"",goal:aim,conflict,ending,lines,source:story.index}
 }
 const basis=content(bag)
 const fits=motifs.map((thread,i)=>{
   let evidence=dot(bag,thread.theme)*4
   for(const feat of content(thread.theme))for(const t of basis)evidence=Math.max(evidence,.5*lexicalBreadth(lex,t,feat))
   if(old.scene?.goal===thread.aim)evidence-=2
   return {thread,score:evidence+((seed+Math.imul(i,2654435761))>>>0)*2e-11}
 }).sort((a,b)=>b.score-a.score)
 const t=fits[0].thread
 if(!where){
   if(/\bsea\b/.test(t.theme))place="just beyond the reef"
   else if(/\bmoon\b/.test(t.theme))place="on the shore of a still lake"
 }
 const aim=role[1]?.match(/^(?:wants?|wanted|hopes?|hoped) to (.+)$/)?.[1]??goal?.b.replace(/^to /,"")??t.aim
 const conflict=t.difficulty
 let ending=t.consequence
 if(aim!==t.aim)ending="After that, "+name+" decided to try again in the morning, this time with a friend."
 const lines=[
   cap(place)+", "+article(actor)+" wanted to "+aim+".",
   "But "+conflict+".",
   (seed%2?"Then ":"Just then, ")+t.solution+".",
   ending
 ]
 return {actor,name,place,goal:aim,conflict,ending,lines} as Scene
}
export function narrate(lex:Lexicon,input:string,old:Focus,f:Focus,links:Binding[],writes:Meaning[]){
 const p:Plan[]=[]
 const q=clean(input),s=fold(q)
 const add=(text:string,move:string,fact?:Meaning)=>p.push({text,move,score:19,fact})
 const prev=old.scene
 const learned=links.filter(t=>t.kind===K.Story)
 if(/[.!?]\s+/.test(q)&&/\?$/.test(input))return p
 const draft=example(input)
 if(draft){
    writes.push(draft)
    const scene=f.scene=invent(lex,"A story about "+draft.a,links,old,{...draft,index:links.length,confidence:1})
    add("I can use that as a pattern. "+cap(scene.name)+" wanted to "+scene.goal+". "+scene.ending,"story example",draft)
 }else if(prev&&/(?:change|replace|instead|make it about|same .* (?:with|about)|rewrite|retell|end it with)/i.test(q)&&/(?:with|about|instead|replace|change|ending)/i.test(q)){
    const m=q.match(/(?:with|about|to) (?:a |an |the )?([\w'-]+)(?: instead.*)?$/i)
    const end=q.match(/(?:end(?:ing)? (?:it |should )?(?:with|be)|instead,|how about this[:.])\s*(.+)/i)
    if(end){
       const ending=punctuation(cap(clean(end[1])))
       f.scene={...prev,ending,lines:[...prev.lines.slice(0,-1),ending]}
       add(f.scene.lines.join(" "),"revise ending")
    }else if(/change the ending|another ending|different ending/i.test(q)){
       add("What would you like to happen instead?","consult writer")
    }else if(m){
       const actor=m[1],revise=(x:string)=>replace(x,prev.actor,actor).replace(/\b(a|an) ([a-z]+)/gi,(pair,a,w)=>fold(w)!==fold(actor)?pair:a[0]==="A"?cap(article(w)):article(w))
       f.scene={...prev,actor,name:revise(prev.name),lines:prev.lines.map(revise),ending:revise(prev.ending),conflict:revise(prev.conflict)}
       add(f.scene.lines.join(" "),"recast story")
    }
 }else if(request(q)&&!/\b(?:together|take turns|with me|with you)\b/i.test(q)&&!/[.!?]\s+/.test(q)){
   const use=learned.find(l=>content(q).includes(key(l.a)))??(/pattern|same|like (?:mine|that|the|my)|taught|similar|another|retell|example/i.test(q)?learned[0]:undefined)
   const scene=f.scene=invent(lex,q,links,old,use)
   f.step=(old.step??0)+1
   add(scene.lines.join(" "),use?"adapt story":"compose story",use)
 }else if(prev){
    if(/^(?:please )?(?:continue|go on|what (?:happens|happened) next|and then|keep going)/.test(s)){
       const line=prev.lines.length%2?"This time "+prev.name+" had company. The two of them set out together.":"A week later, "+prev.name+" found a tiny envelope. Inside was a map with one corner missing."
       f.scene={...prev,ending:line,lines:prev.lines.concat(line)}
       add(line,"continue story")
    }else if(/^(?:can you |could you )?(?:repeat|retell|tell it again|read it back|say it again)/.test(s))add(prev.lines.join(" "),"recount")
    else if(/(?:what problem|what did|what does|what was|who was|where did|why did|how did|what kept|what went)/.test(s)&&(/story|the character|main character|\b(it|they|she|he|him|her)\b/.test(s)||s.includes(fold(prev.actor)))){
       if(/want|hope|try|goal/.test(s))add(cap(prev.name)+" wanted to "+prev.goal,"story goal")
       else if(/end|finally|last/.test(s))add(prev.ending,"story outcome")
       else if(/problem|wrong|trouble|stop|hard|kept/.test(s)&&prev.conflict)add(cap(prev.conflict),"story obstacle")
       else if(/where/.test(s)&&prev.place)add(cap(prev.place),"story setting")
       else if(/who was/.test(s))add(cap(article(prev.actor)),"story character")
    }else if(/^(?:change the subject|move on|never mind|thanks|let's talk)/.test(s))delete f.scene
 }
 return p
}
