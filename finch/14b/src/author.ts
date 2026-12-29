import * as fs from "node:fs"
import {gunzipSync} from "node:zlib"
import {initiativeWeights} from "./initiative"
import {associations} from "./association"
import {agenda} from "./agenda"
import {lenses} from "./effect"
import {conversationActs} from "./turn"
import {surfaceWeights} from "./surface"
import {speechWeights} from "./combine"
import {contextWeights} from "./context"
import {conversationWeights} from "./experience"
import {language} from "./language"
import {semantics,phrase} from "./concepts"
import {hearing} from "./hearing"
import {Attention,Language,Semantics,Model,Fact,Net,Noun,Cues,Pair,fold} from "./types"
import {facts,predicates,plural,proper,mass} from "./knowledge"
import {compileAbilities} from "./powers"
import {author} from "./circuit"
const resourceDir=fs.existsSync("resources/core.json")?"resources/":"../5.1/resources/"
const root=resourceDir+"wordnet/"
const lines=(path:string)=>(gunzipSync(fs.readFileSync(root+path+".gz")).toString("utf8").split("\n")).filter(s=>s&&!s.startsWith(" "))
const cues:Cues={social:[],scoring:[],plurals:{},tokens:{},grams:[],size:0,labels:[],attention:[],domain:[],fallback:0,stop:[],refs:[],neg:[],intro:[],personal:[],bind:{},rel:{},topic:[],special:{},closed:[],verbs:{},classes:[],negate:{},objects:[],qStart:[],limit:32,names:{},preferences:[],body:[],arts:[],modes:{}}
const gloss:Record<number,string[]>={}
const m:Model={semantic:{} as Semantics,attention:{} as Attention,lm:{} as Language,words:["","∎"],nouns:[{words:[],det:0,pro:0,agree:0}],rel:[],aliases:Object.create(null),lemmas:{},rows:[],concepts:[],senses:{},pos:[],cues,
  net:{} as Net,license:fs.readFileSync(root+"LICENSE","utf8"),exceptions:Object.create(null),version:"14.1",gains:[10,8,6.4,5.1,3.3,2.1,1.2]}
const ids=new Map<string,number>()
function word(t:string){
 const key=fold(t)
 if(!ids.has(key)){ids.set(key,m.words.length);m.words.push(t)}
 return ids.get(key)!
}
function list(text:string){return text.split(/\s+/u).filter(Boolean).map(word)}
const specials:Record<string,string>={a:"a",an:"an",the:"the",it:"it",they:"they",add:"and",dot:".",question:"?",hello:"hello",hi:"hi",exclaim:"!",yes:"yes",no:"no"}
for(const [key,t] of Object.entries(specials))cues.special[key]=word(t)
const N=(surface:string,kind="count"):Noun=>{
 const p=kind==="proper",pl=kind==="plural"
 if(p)for(const t of surface.split(" ")){const i=word(t);m.words[i]=t}
 const words=surface.split(/\s+/u).map(word)
 const det=kind==="count"?word(/^(?:[aeiou]|honest|hour)/i.test(surface)&&!/^uni(?:t|v|f)/i.test(surface)?"an":"a"):kind==="def"?word("the"):0
 return {words,det,pro:word(pl?"they":"it"),agree:+pl}
}
const kinds:Record<string,string>=Object.create(null)
for(const [k,s] of [["bare",mass],["plural",plural],["def","brain|heart|sun|moon|body|mind|ocean|sky|world|internet|weather forecast"],["proper",proper]])for(const t of s.split("|"))kinds[fold(t)]=k
const noun=(t:string,kind?:string)=>{
 const q=fold(t);let id=m.aliases[q]
 if(!id){
   id=m.nouns.length;m.aliases[q]=id
   const n=N(t,kind??kinds[q]??"count")
   m.nouns.push(n)
   if(n.words.length===1)m.lemmas[n.words[0]]=id
 }
 return id
}
for(const t of ["Earth's","South","America","Africa","Atlantic","Pangaea","Moon","Sun","Mexico","Pacific","Asia","Europe","Australia","Antarctica","Internet"])word(t)
for(const t of proper.split("|"))noun(t)
for(const k of Object.keys(kinds))noun(k)
const special=(key:string,surface:string,pl=0)=>{
 const id=m.nouns.push({...N(surface,"bare"),pro:0,agree:pl})-1
 cues.names[key]=id;return id
}
word("I")
special("speaker","I",1);special("listener","you",1);special("identity","Finch");ids.delete("finch");word("finch")
special("what","what");special("who","who");special("myName","my name");special("yourName","your name")
special("kind","language model");special("ready","ready");special("vocabulary","words");special("memory","facts");special("welcome","welcome");special("question","a question");special("unknown","unfamiliar");special("color","teal");special("empathy","sympathy");special("net","handcrafted weights");special("method","a recurrent model");special("context","context");special("words","words")
m.nouns[cues.names.kind].det=word("a")
for(const t of ["fruit","color","animal","song","book","food","sport","movie","place","word","bird","music","game","flower","topic","number"]){
 const id=noun(t);cues.preferences.push(id);special("pref"+id,"your favorite "+t)
}
const relations:Record<string,number>=Object.create(null)
const alternatives:Record<string,string>={
 support:"aids/aid",have:"possesses/possess",include:"contains/contain",contain:"includes/include",improve:"enhances/enhance",help:"aids/aid",need:"requires/require",
 require:"needs/need",connect:"links/link",study:"examines/examine",provide:"supplies/supply",strengthen:"reinforces/reinforce",
 involve:"includes/include",combine:"joins/join",store:"retains/retain",offer:"provides/provide",reduce:"lowers/lower",
 protect:"guards/guard",guide:"leads/lead",like:"enjoys/enjoy",produce:"generates/generate",use:"uses/use"
}
function rel(key:string,one?:string,base?:string){
 const prior=relations[key];if(prior!==undefined)return prior
 const inflect=one??key+(/(?:[sxz]|ch|sh)$/u.test(key)?"es":"s")
 const forms:[number[],number[]]=[[word(inflect)],[word(base??key)]]
 const alt=alternatives[key]
 if(alt)for(const [i,t] of alt.split("/").entries())if(word(t)!==forms[i][0])forms[i].push(word(t))
 const id=m.rel.push({name:key,forms,features:[]})-1
 relations[key]=id
 if(!["am","beNot"].includes(key))for(const i of forms.flat())cues.verbs[i]=id
 return id
}
for(const row of predicates.trim().split("\n")){const [key,one,more]=row.split(" ");rel(key,one,more)}
for(const row of facts.trim().split("\n")){
 const [a,groups]=row.split(" : ")
 groups.split(" ; ").forEach((s,i)=>{
   const [v,...rest]=s.split(" ")
   rest.join(" ").split(", ").forEach((b,j)=>m.rows.push([noun(a),rel(v),noun(b),9.6-i*1.05-j*.35]))
 })
}
rel("describe","describes","describe");rel("taught","taught","taught")
cues.rel=relations
cues.negate[rel("be")]=rel("beNot");cues.negate[rel("have")]=rel("lack")
cues.classes=["animal plant","mammal bird fish reptile insect amphibian"].map(row=>row.split(" ").map(t=>noun(t)))
const core=JSON.parse(fs.readFileSync(resourceDir+"core.json","utf8")) as {keys:string[],links:[number[],number[]][],alias:Record<string,number>}
const coreIds=core.keys.map(t=>noun(t))
for(const [j,[up,near]] of core.links.entries()){
 for(const i of up)m.rows.push([coreIds[j],rel("be"),coreIds[i],7.25])
 for(const i of near)m.rows.push([coreIds[j],rel("resemble"),coreIds[i],1.25])
}
const part=["noun","verb","adj","adv"],tags="nvar"
const entry=(str:string)=>str.replace(/_/g," ").replace(/\((?:ip|a|p)\)$/,"").replace(/\s+/g," ").trim()
const addr=new Map<string,number>()
for(const [i,tag] of part.entries())for(const row of lines("data."+tag))addr.set(tags[i]+row.slice(0,8),addr.size)
for(const [p,name] of part.entries()){
 for(const line of lines("data."+name)){
   const t=line.split("|",1)[0].trim().split(/\s+/),len=parseInt(t[3],16)
   const names:number[]=[],parents:number[]=[],near:number[]=[],sense:number[]=[]
   for(let j=0;j<len;j++){
     const title=entry(t[4+2*j]),key=fold(title),id=noun(key,p!==0?"bare":kinds[key]??(/^[A-Z]/.test(title)?"bare":[3,7,9,11,12,16,19,22,24,26,27,28].includes(+t[1])?"bare":"count"))
     names.push(id);m.pos[id]=(m.pos[id]??0)|(1<<p)
   }
   for(let k=5+2*len,n=+t[k-1];n--;k+=4){
     const to=addr.get(t[k+2]+t[k+1]);if(to===undefined)throw Error("Bad pointer")
     if(["@","@i"].includes(t[k]))parents.push(to)
     else if(["#p","%p","&","+","!"].includes(t[k])){near.push(to);sense.push(["#p","%p","&","+","!"].indexOf(t[k]))}
   }
   if(addr.get(tags[p]+t[0])!==m.concepts.length)throw Error("Sense order")
   if(!p){
     const terms=phrase(line.slice(line.indexOf("|")+1))
     if(terms.length)gloss[m.concepts.length]=terms
   }
   m.concepts.push({names,pos:p,parents,near,sense,...(p<=1?{domain:Number(t[1])}:{})})
 }
 for(const line of lines("index."+name)){
   const t=line.split(/\s+/),id=m.aliases[fold(entry(t[0]))]
   if(!id)throw Error("Unindexed "+t[0])
   const a=m.senses[id]??=[]
   for(const x of t.slice(6+Number(t[3]),6+Number(t[3])+Number(t[2]))){
     const i=addr.get(tags[p]+x)
     if(i===undefined||!m.concepts[i].names.includes(id))throw Error("Unbound sense")
     if(!a.includes(i))a.push(i)
   }
 }
 for(const l of lines(name+".exc")){const [a,b]=l.split(" ");if(a&&b)m.exceptions[entry(a)]=entry(b)}
}
for(const [t,j] of Object.entries(core.alias))m.aliases[t]=coreIds[j]
for(const [key,val] of Object.entries(m.aliases)){
 const id=m.nouns[val]
 if(!id.words.length)throw Error(key)
 if((m.pos[val]&1)&&/^[a-z]+$/.test(key)){
   const p=/[^aeiou]y$/.test(key)?key.slice(0,-1)+"ies":key+(/(?:s|x|z|ch|sh)$/.test(key)?"es":"s")
   if(!m.aliases[p]&&!m.exceptions[p])m.exceptions[p]=key
 }
}
const channel=(name:string,s:string)=>{
 const i=cues.labels.push(name)-1;cues.modes[name]=i
 for(const phrase of s.split("|")){
   const a=list(phrase)
   if(a.length===1)(cues.tokens[a[0]]??=[]).push([i,1])
   else cues.grams.push([a,[[i,1]]])
 }
 return i
}
channel("question","?|what|what's|whats|when|where|which|who|whose|why|how|explain|tell me|define|describe|name a")
channel("meaning","do you know what|what is|what's|whats|what are|what does|define|definition|mean|means|meaning|explain|who is|what exactly")
channel("cause","why|how come|because|purpose|benefit|benefits|good|useful|important|need|importance|what for")
channel("ability","what does|what do|do|does|can|how|uses|about|tell me|describe|what else")
channel("more","more|go on|what else|why|how so|continue")
channel("hello","hello|hey|hi|greetings|howdy|good morning|good evening")
channel("self","your name|who are you|what are you|what can you do|what do you do|what's your name|introduce yourself")
channel("name","your name|my name|call me|i'm|i am|who am i")
channel("condition","how are you|how are things|how's it going|how is your day|how's your day|how was your day")
channel("identity","who are you|what's your name|what is your name")
channel("construction","how do you work|how were you made|your weights|how do you talk|how do you think|how do you generate|where do your words come from")
channel("copula","is|are|am|was|were|be")
channel("person","i am|i'm|call me|my name|you can call me")
channel("reverse","who|which|what")
channel("plural","are|they|them|those")
channel("write","my name is|call me|my name's")
channel("function","what does|what do|what can|what can you do")
channel("mine","my|me|i|i'm")
channel("favorite","favorite|favourite")
channel("compare","compare|difference|different|differ|versus|vs|related|similar")
channel("truth","is|are|does|do|can|did|has|have")
channel("denial","not|isn't|aren't|isnt|never|don't|doesn't|cannot|can't|no")
channel("uncertain","maybe|probably|might|if|guess|possibly|believe|suppose|could be|i think")
channel("repair","excuse me|i mean|i meant|actually|rather")
channel("thanks","thanks|thank you|thank|thankful")
channel("opposite","opposite|antonym")
channel("similar","another word|synonym|similar")
channel("article","a|an|the")
channel("list","and|or|but")
channel("explain","how does|how do|how can|why|how come|reason|cause of|causes|what makes|explain why|what made")
channel("evidence","how do we know|what evidence|proof|evidence|how can we tell|how do you know")
channel("example","example|examples|for instance|show me one|give me one|such as")
channel("explicit","means|mean|refers to|stands for|is defined as|we call")
channel("connect","because|due to|because of")
channel("doubt","maybe|perhaps|whether|wonder|might|sometimes|if|probably|would|could|possibly|suppose|think")
channel("repairTerm","actually|correction|sorry|i meant|i mean|no")
channel("restatement","what does that mean|what do you mean|in other words|simpler|more simply")
channel("continued","why|how so|what about|what else|why is that|why is it|tell me more|again")
channel("reverseTerm","what word|which word|what term|which term|word for|name for")
channel("reverseDefinition","what do you call|what do we call|what is called")
channel("detail","tell me more|what else|go on|more detail|more about|tell me about|elaborate")
channel("exampleOnly","give me|give an|show me|tell me|can you|could you|name one")
channel("negQ","isn't|aren't|not|can't|don't|doesn't")
cues.size=cues.labels.length
// The same relation embedding is used for world facts and speaker facts.
// A sparse threshold unit selects relevant speaker memories.
const speaker=cues.names.speaker,n=cues.names
function attend(inputs:string,edges:Fact[]){
 const w=inputs.split(" ").map((key):Pair=>[cues.modes[key.replace(/^!/,"")],key.startsWith("!")?-1:1])
 cues.social.push([w,edges])
}
attend("hello",[[speaker,rel("am"),n.identity,10]])
attend("condition",[[speaker,rel("am"),n.ready,12]])
attend("construction",[[speaker,rel("use"),n.net,12],[speaker,rel("predict"),n.words,10],[speaker,rel("use"),n.context,7]])
attend("identity !name",[[speaker,rel("am"),n.identity,12]])
attend("self name !mine !favorite",[[n.myName,rel("be"),n.identity,12]])
attend("self !identity !name !favorite !ability",[[speaker,rel("am"),n.kind,11]])
attend("self ability !name !favorite",[[speaker,rel("learn"),n.vocabulary,11],[speaker,rel("remember"),n.memory,10]])
attend("thanks",[[n.listener,rel("be"),n.welcome,11]])
// Relations compete along these axes: request match, classification, why,
// definition, action and taxonomy x prompt interactions.
cues.scoring=[[[0,4],[2,1.3],[3,1.5],[4,-7.3],[5,-.8],[6,-2.3],[7,-2.3]]]
cues.stop=list("what what's whats why who who\'s which where when how whose can could would should do does did is isn't are aren't was were am be tell me about a an the i i'm you'd we you us my your our some more please so well now then kind type give say mean meaning explain define definition actually meant really just for something need important matter exactly describe example between difference compare of and or different from to know is it they that this them those he she its they're it's these enough especially there another word good benefits benefit useful every very favorite favourite much like too as such else in with by for thank thanks excuse name called call sorry no not never")
cues.topic=list("type kind sort")
cues.special.of=word("of")
cues.intro=list("hello hey hi greetings howdy")
cues.arts=list("a an the");cues.qStart=list("is are isn't aren't do does did can has have will may could should would")
cues.refs=list("it this that they those these she he them it's they're its")
cues.personal=list("my i i'm me");cues.objects=list("you your")
cues.neg=list("no not never isn't aren't don't doesn't maybe probably")
for(const s of ["is","are","be","'s","it's","that's","am","was","were","i'm","isn't","aren't"])cues.verbs[word(s)]=rel("be")
for(const [k,t] of Object.entries({first:"I",second:"you",poss:"my",key:"name",me:"me",short:"i'm",its:"it's",thisIs:"that's",need:"need",self:"your",yesCue:"yes"}))cues.special[k]=word(t)
cues.body=list("mean means did do does can will would may should")
cues.domain=["river stream water slope geography bank lake shore","money finance financial institution business credit loan deposit banking","building construction lifting equipment machine","nature birds animal wildlife bird insect plant fish","music song pitch voice instrument","computer programming computing device equipment","biology organism tissue cell","space star astronomy gas planet"].map(list)
cues.special.modal=word("can");cues.special.adverb=word("often")
cues.special.am=word("am")
cues.attention=Array.from("aeiou",s=>s.charCodeAt(0))
cues.closed=["s","es","ies"].map(word)
cues.bind={...Object.fromEntries(["support","help","improve","learn","protect","share","reduce","build","restore","produce","strengthen","increase","guide","remember","encourage"].map(k=>[rel(k),1]))}
for(const [key,id] of Object.entries(relations)){
 m.rel[id].features=[Number(!!cues.bind[id]),Number(["eat","support","help","build","share","offer","use","involve","contain"].includes(key)),Number(id===rel("be"))]
}
for(const k of ["jazz","rock music","classical music","hip hop","blues","politics","football","chess","poetry","literature","genetics","biology","philosophy","psychology","calculus","confusion"])if(m.aliases[k])m.nouns[m.aliases[k]].det=0
for(const name of ["absence of sound","sun","moon","sky","heart"])if(m.aliases[name])m.nouns[m.aliases[name]].det=word("the")
for(const name of ["assets","goods","means","funds","belongings","clothes","trousers","spectacles","scissors","resources"]){
 const n=m.nouns[m.aliases[name]];if(n){n.det=0;n.agree=1;n.pro=word("they")}
}
for(const key of ["protein","electricity","plasma","stuff","trust","gravity","air","language","life","chocolate","music","milk","rest","water","fruit juice","sugar","space","memory","earth"])if(m.aliases[key]&&!kinds[key])m.nouns[m.aliases[key]].det=0
m.nouns[m.aliases.fish].det=word("a")
for(const [a,b] of Object.entries({person:"people",child:"children",man:"men",woman:"women",goose:"geese",mouse:"mice",leaf:"leaves",tooth:"teeth",fish:"fish",species:"species",sheep:"sheep"}))cues.plurals[word(a)]=word(b)
for(const t of ["dog","mammal","animal","plant","organism","bird","tree","fruit","word","vector","answer","person","question","insect","fish","language","idea","star","planet","human","pet","flower","instrument","tool","reptile","creature","vehicle","object","model","machine","country","device","primate","songbird","robot","disease","shape","material","small","place","emergency"]){
 const id=word(t);if(!cues.plurals[id])cues.plurals[id]=word(t.replace(/y$/,"ie")+"s")
}
m.semantic=semantics(m,word,noun,gloss)
m.powers=compileAbilities(m,word,gloss)
m.agenda=agenda(word)
word("◊");m.lm=language(m,word)
const punc=list(". , ? ! ; :")
m.associations=associations(word)
const classes=m.words.map((t,i)=>{
 if(punc.includes(i)||i===1)return 1
 if(cues.arts.includes(i))return 2
 if(cues.verbs[i]!==undefined)return 4
 const pos=m.pos[m.lemmas[i]]??0
 return pos&1?3:pos&4?5:pos&2?4:pos&8?6:0
})
// Output class rows give a small, dense lexical prior to every next token.
// Rows and columns are residual, punctuation, article, noun, verb, adjective, adverb.
const trans=[
 [0,0,0,0,0,0,0],[.1,-.3,.28,.2,-.12,.04,0],[-.1,-.5,-1,.4,-.5,.3,0],
 [0,.1,-.1,-.1,.32,-.1,.1],[.12,-.2,.18,.26,-.38,.08,.1],[0,-.1,-.3,.35,-.2,.1,-.1],[0,-.2,0,.1,.2,.08,-.3]]
const bias=classes.map((k,i)=>i===1?-4:k===3?-14.6:-15)
m.net=author(bias,punc,list("I"),classes,trans)
m.attention=hearing(m)
m.speech=speechWeights()
m.surface=surfaceWeights()
m.initiative=initiativeWeights()
m.interaction=conversationActs()
m.context=contextWeights()
m.lens=lenses()
m.dialogue={agenda:1,bridge:1,consequenceRead:1,ground:1,collect:1,prefixAttention:1,mapping:1,education:1,discrimination:1,continuity:1,imagination:1,imitate:1,induce:1,generate:1,consequences:1,composition:1,initiative:1,uptake:1,grounding:1,pool:1,morphology:1,edits:1,links:1,exchange:1,modeling:1,analogy:1,structure:1,retrieval:1,combine:1,admission:1,rephrase:1,alignment:1,revision:1,similarity:.56,transfer:1,relevance:1,conversation:1,fact:6.6,question:4.3,reference:2.8,association:.85,inheritance:1.5,
 examples:2,countEffect:1,condition:7,answer:15,reason:17,agreement:2.25,capability:18,objective:4,adjacency:.58,transport:1,geometry:1,evidence:16,explicit:15,ordinal:5,feedback:6,scope:.46,coverage:7,recency:.22,uncertainty:1.3,repeat:4.1,expression:5.3,lexical:.10,clarify:3.1,learning:7.4,syntax:1.2,social:4.5}
// Projection from general noun senses to local containment. Resolve ambiguous
// nouns in the context of a proposed physical relation at inference time.
const locality:[string,number][]=[["container",1],["compartment",.92],["enclosure",.88],["vehicle",.76],["device",.76],["furniture",.84],["structure",.34],["building",.21],["region",.1],["geographical area",.12],["landmass",.1],["administrative district",.1],["land",.15],["body of water",.12],["physical entity",.64],["abstraction",0],["abstract entity",0]]
m.conversation=conversationWeights()
m.count={
 units:Object.fromEntries("zero one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty".split(" ").map((s,i)=>[s,i])),
 change:Object.fromEntries(["arrive come join land enter appear return add gain receive buy collect get grow hatch win", "depart leave exit go fly disappear remove lose give spend die jump escape run sell eat drop"].flatMap((row,i)=>row.split(" ").map(t=>[t,1-2*i])))}
m.spatial={substitutes:{inside:"in",within:"in","inside of":"in",beside:"by",near:"by","next to":"by","close to":"by",underneath:"under",atop:"on","on top of":"on"},
  senses:locality.flatMap(([label,weight])=>{
    const id=m.senses[m.aliases[label]]?.find(i=>!m.concepts[i].pos)
    return id===undefined?[]:[[id,weight] as [number,number]]
  }),
  movement:Object.fromEntries(["put","place","move","bring","carry","take","transport","hide","set","drop","leave","store","lay","hang","pack","park","slide","push","roll","throw","transfer","drag","pull","return","shift","tuck","stick","position","send","deliver","drive","load","lock","relocate"].map(t=>[t,1]))}
while(m.lm.prior.length<m.words.length)m.lm.prior.push(-15)
// A running service can pick up the finished model between turns.
const next="weights.json."+process.pid+".tmp"
fs.writeFileSync(next,JSON.stringify(m),{flag:"wx",mode:0o600})
fs.renameSync(next,"weights.json")
console.log(m.words.length-1,"output ids",m.nouns.length-1,"lexical entries",m.concepts.length,"senses",m.rows.length,"edges",m.net.calc.length,"shared units per link")
