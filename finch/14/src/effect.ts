import type {Lexicon} from "./encode"
import {fold,tokens,Trace} from "./types"
import {Kind as K,hash,project,Sparse,Work} from "./plastic"
import {clause,content,dot,root} from "./syntax"
import type {Plan} from "./realize"

// The sensory channels and available primitives are supplied. Their
// associations with situations, speakers and subsequent reactions are plastic.
export type Vector=Map<number,number>
type Weights=[number,number,number][]
export type Lens={dictionary:Weights,prior:Weights,consequence:Weights}
export type Thread={operation:string,topic:string,detail:string,next:string,step:number}
export type Decision={key:number,context:[number,number][],family:string}
const cue=(k:string)=>hash("frame/"+k)
const gram=(k:string)=>hash("read/"+k)
export const op=(k:string)=>hash("perform/"+k)
const sentiment=(k:string)=>hash("impact/"+k)
export const channels=["clarify","compare","imagine","omit","reverse","extend","cause","personal","detail","change","choice","connect","sequence","reflect","hypothesis","play","show","question"]
const consequence=["confusion","approval","delight","uptake","resolution","correction","disinterest"]
const base=0x72300000
const situation=base,action=base+1,instance=base+2,partner=base+3,axis=base+4,utility=base+5
export function lenses():Lens{
 const vocabulary:Record<string,string>={
   self:"i my me we i'm myself us i've our i'd",
   shared:"we together our let's both join turn together us",
   wish:"hoping wish want dream would_like would_love aim goal hope intend planning plan try trying",
   past:"used_to remember recall when_i once years_ago yesterday last first_time childhood old days",
   social:"friend mother father brother sister dad mom colleague family someone people person neighbor stranger everyone",
   location:"near beside behind underneath under along street in_the outside between corner across beyond inside above",
   unusual:"weird strange oddly odd mysterious mystery secret unusual peculiar surprise curious wonder wondering happened interesting",
   dilemma:"or either choosing between decide rather choice choose option instead alternative torn prefer",
   friction:"but except only yet however despite while trouble hard problem stuck unfortunately though although",
   feeling:"felt feel nervous worried upset afraid angry lonely sad miss stressed anxious regret scared disappointed scared embarrassed lost",
   joy:"happy excited proud glad delighted great love lovely beautiful favourite favorite enjoy amazing",
   story:"story tale plot character ending next invented imagine pretend make_up dream adventure suppose fictional scene chapter",
   playful:"fun funny joke laugh hilarious silly absurd ridiculous game play playful pretending laugh",
   habit:"every each weekly always never sometimes often routine usually again keeps twice",
   advise:"should could_i can_i help advice ideas suggest suggestion advice what_can what_should how_can how_do",
   invite:"think what_if imagine what_would what_about do_you tell_me say guess thoughts turn would_you any_ideas",
   uncertain:"might perhaps may maybe probably possibly must could suppose seems wonder guessing guess can't_tell not_sure",
   describe:"saw has have had found saw looks look heard hear sounds sound smells saw saw",
   question:"? who what how why where when which whose",
   negative:"not don't can't never cannot won't didn't without nothing nobody isn't wasn't",
   clarify:"mean means clarify define understand sense explain example specific exactly",
   compare:"different differently compare unlike contrast whereas both same common differ difference alike more less",
   imagine:"imagine picture suppose pretend dream invent what_if as_if picture_this",
   omit:"missing remove without lose lost take_away disappear vanished absent leave_out gone remove",
   reverse:"swapped switch trade change_places swap exchanged backwards reverse opposite other_way_around instead exchange turn_around",
   extend:"after then later tomorrow next future someday eventually ending finally afterwards",
   cause:"why because caused cause reason due_to explain explains so_that makes made led_to since",
   personal:"felt feel favorite enjoy about_you important matters remember meaning reminds relate memory",
   detail:"notice detail color colour taste touch smell look listen sound hear see seem visible tiny hidden",
   change:"change turn become transform different instead replace new alter add make if",
   choice:"rather pick prefer choose decide which or either option",
   connect:"like similar remind reminds connection connects match link relates between metaphor same resemble",
   sequence:"first before start begin last order earlier beginning steps step",
   reflect:"feels sounds hard difficult sorry hear matters meant important miss understand",
   hypothesis:"maybe perhaps might could suppose possibly wonder suspect guess likely I_bet",
   play:"joke laugh funny silly ridiculous play game pretend secret magic fun",
   show:"show example try try_it see test check notice find_out watch happens evidence expect",
   confusion:"confusing lost_me i_don't_follow i_don't_understand doesn't_make_sense not_sure_what puzzled confused what_do_you_mean why_did_you",
   approval:"great_idea good_question i_like_that i_like_your i_love_that that's_right helpful that's_it nice_point fair_point interesting_question that's_a_good",
   delight:"haha ha beautiful hilarious clever wonderful delightful brilliant amazing love_that made_me_laugh that's_funny lovely_idea that_made_me",
   uptake:"tell_me_more what_happened_next keep_going go_on go_with let's_follow curious_about say_more sounds_fun follow_that",
   resolution:"that_helps helped makes_sense i'll_try got_it i_see i_get_it that_works good_point i'll_use solved",
   correction:"no_actually actually_i i_meant not_what not_quite didn't_answer misunderstood incorrect wrong missed_the i_said i_asked meant_to better_answer instead_of",
   disinterest:"change_the_subject let's_move_on don't_want stop_asking boring again_and_again enough_of repeating off_topic already_asked forget_that",
 }
 const dictionary:Weights[]=[],prior:Weights=[],outcome:Weights=[]
 for(const [label,lines] of Object.entries(vocabulary)){
   dictionary.push([...new Set(fold(lines).split(" "))].map(x=>[gram(x),cue(label),x.includes("_")?1.5:1]))
 }
 const links:Record<string,Record<string,number>>={
   past:{personal:2,detail:1.6,reflect:1},story:{imagine:1.7,extend:2,play:1.25},
   playful:{play:2,reverse:1.2,imagine:1.35},unusual:{hypothesis:2,imagine:1.1,detail:1},
   friction:{compare:1.1,cause:1,show:1.1},dilemma:{choice:2.1,compare:1.4},
   feeling:{reflect:3,personal:1,play:-2},habit:{change:1,omit:1.2,detail:1},
   describe:{detail:1,hypothesis:.7},advise:{show:1.65,sequence:.9},
   wish:{sequence:.8,change:1.4},shared:{extend:.9,imagine:.75},invite:{question:-1,imagine:.6},
   uncertain:{cause:.8,hypothesis:1},joy:{personal:1,detail:.8}
 }
 for(const [f,v] of Object.entries(links))for(const [a,n] of Object.entries(v))prior.push([cue(f),op(a),n])
 for(const [k,v] of Object.entries({confusion:-2.8,approval:1.15,delight:2.1,uptake:1.6,resolution:2,correction:-3.2,disinterest:-3.6}))outcome.push([cue(k),sentiment(k),v])
 return {dictionary:dictionary.flat(),prior,consequence:outcome}
}
const featureCache=new WeakMap<Lexicon,Map<number,number[][]>>()
export function sense(lex:Lexicon,s:string){
 let index=featureCache.get(lex)
 if(!index){
   index=new Map()
   for(const [k,v,w] of lex.m.lens!.dictionary){
      const a=index.get(k)??[]
      a.push([v,w]);index.set(k,a)
   }
   featureCache.set(lex,index)
 }
 const words=tokens(fold(s)).slice(0,180),x:Vector=new Map()
 for(let i=0;i<words.length;i++)for(let n=1;n<=Math.min(5,i+1);n++){
    const key=gram(words.slice(i-n+1,i+1).join("_"))
    for(const [k,w] of index.get(key)??[])x.set(k,Math.max(w,x.get(k)??0))
 }
 return x
}
export const has=(x:Vector,k:string)=>x.has(cue(k))
const important=new Set("feeling dilemma unusual story playful habit advise past wish friction".split(" ").map(cue))
export function context(lex:Lexicon,s:string):Vector{
 const f=sense(lex,s)
 const predicate=clause(s,{})
 const keep="self shared wish past social location unusual dilemma friction feeling joy story playful habit advise invite uncertain describe question negative".split(" ")
 const x:Vector=new Map()
 if(predicate?.kind===K.Action)x.set(cue("predicate "+predicate.v),1.3)
 for(const k of keep)if(has(f,k))x.set(cue(k),important.has(cue(k))?1.5:k==="self"?.45:1)
 for(const w of content(s)){
   const n=lex.m.aliases[w]??lex.m.aliases[root(w)]
   const cl=lex.m.concepts[lex.m.senses[n]?.[0]]
   if(cl?.domain!==undefined)x.set(cue("domain "+cl.domain),.5)
   if(cl?.parents[0]!==undefined)x.set(cue("relation "+cl.parents[0]),.35)
 }
 return x
}
function sim(a:Vector,b:Vector){
 let x=0,y=0,z=0
 for(const [k,v] of a){x+=v*v;z+=v*(b.get(k)??0)}
 for(const v of b.values())y+=v*v
 return z/Math.sqrt(Math.max(.001,x*y))
}
const overlaps=(a:Vector,b:Vector)=>[...a.keys()].some(k=>important.has(k)&&b.has(k))
export function reaction(lex:Lexicon,state:Work,input:string){
 const previous=state.focus.experience?.past.at(-1)
 const x=sense(lex,input),result:Vector=new Map()
 if(!previous)return result
 const newTerms=content(previous.reply).filter(k=>!content(previous.user).includes(k)&&k.length>3)
 const uptake=content(input).some(k=>newTerms.includes(k))
 const negative=has(x,"confusion")||has(x,"correction")||has(x,"disinterest")||/^(?:no[, .]|you didn't|why are you|i asked|that was just)/i.test(input)
 if(negative&&!has(x,"confusion")&&!has(x,"disinterest"))x.set(cue("correction"),1)
 if(uptake&&!negative&&content(input).length>=3&&(/\?/.test(input)||has(x,"imagine")||has(x,"extend")||has(x,"shared")))x.set(cue("uptake"),1)
 if(/(?:i don't|i didn't|not|wasn't|isn't|never|hardly)\s+(?:really )?(?:love|like|helpful|clever|good|beautiful|funny|help|enjoy)/i.test(input))x.set(cue("disinterest"),1)
 if(!uptake&&content(input).length>7&&!/^(?:ha|oh|i love|that|how|wow|great|brilliant|nice)/i.test(input))x.delete(cue("delight"))
 for(const [k,y,w] of lex.m.lens!.consequence)if(x.has(k)&&!(w>0&&(negative||has(x,"disinterest"))))result.set(y,w)
 return result
}
const net=(x:Vector)=>Math.max(-4,Math.min(3,[...x.values()].reduce((n,v)=>n+v,0)))
export const valence=(lex:Lexicon,state:Work,input:string)=>net(reaction(lex,state,input))
function inferred(lex:Lexicon,t:string){
 const v=sense(lex,t),result:Vector=new Map()
 for(const k of channels)if(has(v,k))result.set(op(k),k==="question"?.45:1)
 return result
}
function edges(b:Sparse,key:number){
 const x:Vector=new Map()
 for(let i=3;i<b.length;i+=3)if(b[i]===key&&b[i+2])x.set(b[i+1],b[i+2])
 return x
}
export function recordEffects(lex:Lexicon,state:Work,input:string,t:Trace){
 const w=lex.m.dialogue!
 if(!w.education||!t.focus)return
 const past=state.focus.experience?.past.at(-1),events=t.updates??=[]
 const production=state.focus.behavior
 const impact=reaction(lex,state,input)
 if(production&&impact.size&&w.consequences){
    const label=consequence.filter(k=>impact.has(sentiment(k))).join(" ")
    const row=project(lex,{kind:K.Effect,a:production.family,v:net(impact)>0?"encouraged":"discouraged",b:label})
    row.push(instance,production.key,1)
    for(const [k,v] of production.context)row.push(situation,k,v)
    for(const [k,v] of impact)row.push(axis,k,v)
    row.push(utility,production.key,net(impact))
    events.push(row)
    t.cues.push(["consequence "+label,net(impact)])
 }
 if(events.some(r=>[K.Expression,K.Practice,K.Category,K.Implication,K.Condition].includes(r[1]))&&!/[.!?]\s+\w/.test(input))return
 const userOnly=fold(input).replace(/["“”]/g,"")
 const parts=input.split(/(?<=[.!?])\s+|:\s+| — /).map(s=>s.trim()).filter(Boolean)
 const candidates:{before:string,after:string,strength:number}[]=[]
 for(let j=1;j<parts.length;j++)candidates.push({before:parts.slice(Math.max(0,j-2),j).join(" "),after:parts[j],strength:1})
 if(past&&parts.length&&(!impact.size||net(impact)>0))candidates.push({before:past.user+" "+past.reply,after:parts[0],strength:.68})
 if(past&&/better (?:reply|way|answer)|(?:you (?:could|can|might|should)|try to) (?:say|ask)|instead (?:ask|say)/.test(userOnly))candidates.push({before:past.user,after:parts.at(-1)!,strength:1.45})
 const seen=new Set<number>()
 for(const event of candidates){
   if(event.before.length<9||event.after.length<13||past&&dot(event.after,past.reply)>.75)continue
   const x=context(lex,event.before),y=inferred(lex,event.after)
   if(![...x.keys()].some(k=>important.has(k))||y.size===0||y.size===1&&y.has(op("question")))continue
   const id=hash(content(event.before).sort().join(" "))
   if(seen.has(id))continue
   seen.add(id)
   const row=project(lex,{kind:K.Demonstration,a:"partner",v:"models",b:channels.filter(k=>y.has(op(k))).join(" ")})
   row.push(partner,id,event.strength)
   for(const [k,v] of x)row.push(situation,k,v)
   for(const [k,v] of y)row.push(action,k,v)
   events.push(row)
 }
 const winner=t.analysis?.task??""
 if(!t.focus.behavior||state.focus.behavior===t.focus.behavior){
   const family=winner==="learned continuation"?"voice":winner
   t.focus.behavior=family&&t.reply.length>5?{key:op(family),family,context:[...context(lex,input)]}:undefined
 }
}
export function policy(lex:Lexicon,state:Work,s:string){
 const w=lex.m.dialogue!,x=context(lex,s)
 const prior:Vector=new Map(),examples:{a:Vector,f:number,id:number}[]=[],credit:Vector=new Map()
 for(const [k,y,g] of lex.m.lens!.prior)prior.set(y,(prior.get(y)??0)+g*(x.get(k)??0))
 for(const b of state.blocks){
   if(b[1]!==K.Demonstration&&b[1]!==K.Effect)continue
   const y=edges(b,situation),fit=sim(x,y)
   if(fit<.21)continue
   if(b[1]===K.Effect){
      for(const [k,v] of edges(b,utility))credit.set(k,(credit.get(k)??0)+v*fit*fit)
   }else if(overlaps(x,y)){
      for(const [id,gain] of edges(b,partner))examples.push({a:edges(b,action),id,f:fit*fit*gain})
   }
 }
 const unique=new Set<number>(),learn:Vector=new Map(),support:Vector=new Map()
 for(const e of examples.sort((a,b)=>b.f-a.f)){
   if(unique.has(e.id)||e.f<.10)continue
   unique.add(e.id)
   for(const [k,v] of e.a){learn.set(k,(learn.get(k)??0)+e.f*v);support.set(k,(support.get(k)??0)+1)}
   if(unique.size===12)break
 }
 const score=(k:string)=>{
   const id=op(k),count=support.get(id)??0
   const prediction=Math.tanh((credit.get(id)??0)*.6)*3.4
   return (prior.get(id)??0)*.6+w.education*(count>1?Math.min(4.8,(learn.get(id)??0)*1.65):0)+prediction*w.consequences
 }
 return {x,score,support:(k:string)=>support.get(op(k))??0,credit:(k:string)=>credit.get(op(k))??0}
}
