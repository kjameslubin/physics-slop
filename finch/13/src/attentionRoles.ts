import type {Lexicon} from "./encode"
import {tokens,fold} from "./types"
import {clause,key,root,named,bare,content,perspective} from "./syntax"
import {join,hash,Kind as K,Meaning} from "./plastic"

// The same addresses are used for listening and generating. A vector is a
// set of candidate referents, not an instruction to copy the whole input.
export type Atoms=Map<number,{surface:string,weight:number}>
export type Scene={features:Map<number,number>,roles:Atoms,words:Set<string>,source:number,kind:string}
export const addr=(s:string)=>hash("referent "+s)
export const signal=(s:string)=>hash("situation "+s)
const omit=new Set("really actually always already well hey anyway OK okay also just here then earlier next first today yesterday now hi hello yes no one something someone maybe anything nothing much anyone please never some more so again still very another other really much might could should would decided thought idea answer question interesting thank thanks know do say tell said try suppose imagine like ask talk hear look see want make happen why because sure guess think".toLowerCase().split(" "))
const closed=/^(?:i|i'm|i've|i'd|i'll|you|you're|your|my|this|those|the|a|an|it|we|our|they|he|she|her|its|their|his|me|us|him|them|there|that's|let's|it's|and|but|now|if|with|at|for|or|to|in|of|from|on|as|that|then|about|without|inside|under|behind|after|before|beside|up|down|into|when|what|whose|where|how|which|why|while|is|are|were|will|was|has|have|had|did|don't|doesn't|can't|can|could|might|would|should|seems?|really|just|still|out|not|only|though|than|each|both|let|every|all|any|here|such|even|so|very|new)$/i
export const open=(s:string)=>/^\p{L}[\p{L}'-]*$/u.test(s)&&!closed.test(s)&&!omit.has(fold(s))&&!!content(s).length
export function concept(lex:Lexicon,word:string){
 const n=lex.m.aliases[fold(word)]??lex.m.aliases[root(word)]
 const id=lex.m.senses[n]?.[0]
 return id===undefined?undefined:lex.m.concepts[id]
}
function segments(s:string){
 return s.split(/\s*(?:[.?!;]+|,\s+(?=but |and |now |instead ))\s*/i).filter(Boolean)
}
export function scene(lex:Lexicon,text:string,facts:Meaning[]=[]):Scene{
 const roles:Atoms=new Map(),features=new Map<number,number>()
 const label=(k:string,v=1)=>features.set(signal(k),v)
 const put=(k:string,s:string|undefined,weight=1)=>{
   if(!s||s.length>104||/[?!;“”"]/.test(s)||tokens(s).length>11)return
   if(/^(?:who|what|did|is|where|why|there|remember|wonder|think|could|might|maybe|have|don't|was|do|does|that|somehow|like|know)\b/i.test(s))return
   const t=perspective(s).replace(/^(?:An? |The )/i,x=>x.toLowerCase())
   if(!t||/^(it|that|here|he|she|we|they|something|someone|now|who|what|there|this|nothing|yourself|i|its|other|his|her|each|something else|then|yes|no|okay)$/i.test(t))return
   roles.set(addr(k),{surface:t,weight})
 }
 const topics:string[]=[],names:string[]=[],objects:string[]=[],verbs:string[]=[]
 const words=new Set<string>()
 const xs=tokens(text).filter(open).slice(0,96)
 const seen=new Set<string>()
 let intent="remark"
 const source=hash(xs.map(root).join(" "))
 if(/\?/.test(text))intent="question"
 else if(/\b(?:i'm|i|we|my|our)\b/i.test(text))intent="personal"
 if(/\b(?:either|or|but|instead|although|though|whereas|yet|versus|rather|torn|between)\b/i.test(text))label("contrast",2.2)
 if(/\b(?:wish|miss|love|hope|feel|felt|glad|sad|happy|proud|hate|worried|afraid|excited|annoyed|scared|regret|upset)\b/i.test(text))label("personal feeling",2)
 if(/\b(?:could|might|possible|perhaps|think|believe|wonder|maybe|guess|suppose|seem)\b/i.test(text))label("uncertain",1.6)
 if(/\b(?:make|try|trying|plan|want|hope|need|help|goal|build|decision|choose|pick)\b/i.test(text))label("intention",1.6)
 if(/\b(?:story|once upon|tale|imagine|picture|pretend|mystery|character|plot|magic|your turn|ending|fiction)\b/i.test(text))label("fiction",2)
 if(/\b(?:usually|every|again|often|twice|always|each|whenever)\b/i.test(text))label("habit",1.5)
 if(/\b(?:can't|cannot|couldn't|won't|wouldn't|didn't|never|not|no longer|without)\b/i.test(text))label("negative",1.5)
 label(intent,1.4)
 for(const [i,x] of xs.entries()){
   const lemma=root(x)
   if(seen.has(lemma))continue
   words.add(lemma);seen.add(lemma)
   const sense=concept(lex,x)
   if(i>0&&named(x)&&!closed.test(x))names.push(x)
   if(sense?.domain!==undefined)label("domain "+sense.domain,.48)
   label("word "+lemma,1.15)
   if(sense?.pos===0||named(x)||!sense)topics.push(x)
 }
 const parts=segments(text)
 const event=parts.map(s=>clause(s.replace(/^(?:now |at first |today |yesterday |last week |once |in fact |meanwhile |then |actually |imagine |say |what if |perhaps |maybe |suppose |picture |here's (?:an? |the )?[^:]+: )+/i,""),{})).filter((p):p is Meaning=>!!p)
 const participants:string[]=[]
 for(const p of event){
    label("kind "+p.kind,1.3)
    if(p.a!=="you"&&open(bare(p.a).split(" ").at(-1)??"")){
       participants.push(p.a)
       if(named(p.a)&&!names.includes(p.a))names.unshift(p.a)
    }
    const stem=p.b.replace(/^(?:up|out|off|down|back) (?=the |an? |my |your |his |her |their |our )/i,"").split(/\b(?:to|at|from|on|in|for|near|because|until|during|so|and|but|through|behind|when|as|with|that|before|after|outside|inside|under)\b/i)[0].trim()
    if(stem&&content(stem).length)objects.push(stem)
    if(p.kind===K.Action&&p.v){
       verbs.push(p.v)
       label("action "+p.v,2)
       put("verb",p.v,1.25)
       put("tense",p.extra,1)
       put("predicate",[(p.extra||p.v),p.b].join(" "),1.3)
    }
    if(p.kind===K.Property||p.kind===K.Category)put("description",p.b,1.28)
    if(p.why)put("reason",p.why,1.4)
 }
 const putGroup=(k:string,vs:string[],gain:number)=>{
   const a=[...new Set(vs)].filter(x=>x&&tokens(x).length<=8)
   const word=(name:string,x:string,w:number)=>{
     if(!x)return
     put(name,x,w)
     put(name+" bare",bare(x),w-.05)
     put(name+" head",tokens(x).at(-1),w-.13)
     if(!named(x)&&!/^my |^your |^our |^the /i.test(x))put(name+" known","the "+bare(x),w-.03)
   }
   if(a.length)label("presence "+k,.52)
   for(const [i,x] of a.slice(0,5).entries())word(k+" "+i,x,gain)
   if(a.length)word(k+" last",a.at(-1)!,gain-.02)
   if(a.length>=2)label("several "+k,.68)
 }
 putGroup("actor",participants,1.34)
 putGroup("object",objects,1.37)
 putGroup("name",names,1.26)
 putGroup("noun",topics.filter(t=>!verbs.includes(root(t))&&!event.some(p=>p.extra&&fold(p.extra)===fold(t))),.9)
 const openWords=xs.filter(t=>!verbs.includes(root(t))&&!event.some(p=>p.extra&&fold(p.extra)===fold(t)))
 const nounPhrases:string[]=[]
 const t=tokens(text)
 for(let i=0;i<t.length;i++)if(/^(?:the|an?|our|my|your|one|some|another|their|its|his|her|this|these|those)$/i.test(t[i])){
    let j=i+1
    while(j<t.length&&j<=i+4&&open(t[j])&&(!verbs.includes(root(t[j]))||j===i+1)){
       j++
       if(concept(lex,t[j-1])?.pos===0&&!(j<t.length&&open(t[j])&&concept(lex,t[j])?.pos===0))break
    }
    if(j>i+1)nounPhrases.push(join(t.slice(i,j)))
 }
 putGroup("phrase",nounPhrases,1.19)
 putGroup("word",openWords,.93)
 const primary=nounPhrases.at(-1)??(verbs.length?objects.at(-1):undefined)??participants.at(-1)??topics.at(-1)??openWords.at(-1)
 if(primary)put("focus",bare(primary),1.35)
 // Role-specific categories. A shared argument class constrains transfer
 // more than a word that appeared in unrelated parts of the two scenes.
 for(const [k,v] of roles){
    const head=tokens(v.surface).at(-1)
    if(!head)continue
    const d=concept(lex,head)?.domain
    if(d!==undefined)label("class "+k+" "+d,1.65)
    if(named(head))label("proper "+k,1.35)
 }
 if(verbs.length)label("event",1.5)
 if(objects.length)label("object",1.6)
 if(parts.length>1)label("multiple",.8)
 // An argument can be the result of following an edge. The teacher
 // supplies the evidence for which projection to use, including direction.
 const contentHeads=["actor 0","object 0","noun 0","noun last","focus"]
 const lexical=(i:number)=>lex.m.nouns[i]?.words.map(w=>lex.m.words[w]).join(" ")
 for(const head of contentHeads){
   const ref=roles.get(addr(head))?.surface
   if(!ref)continue
   const name=tokens(ref).at(-1)!
   const entry=concept(lex,name)
   if(!entry)continue
   const project=(axis:string,ix:number)=>{
     const concept=lex.m.concepts[ix]
     if(!concept)return
     const s=lexical(concept.names[0])
     if(s&&s!==fold(name)&&tokens(s).length<=3)put("association "+axis+" "+head,s,1.12)
   }
   if(entry.parents.length)project("parent",entry.parents[0])
   const groups=new Set<number>()
   for(const [j,n] of entry.near.entries()){
      const kind=entry.sense[j]
      if(!groups.has(kind))project("sense "+kind,n)
      groups.add(kind)
   }
 }
 for(const p of facts){
   if(![K.Property,K.Category,K.Action,K.Location,K.Exclusion].includes(p.kind)||!p.a||!p.b||p.a==="you")continue
   const name=key(p.a)
   if(!words.has(name)&&!fold(text).includes(" "+fold(p.a)+" "))continue
   for(const r of contentHeads){
      const source=roles.get(addr(r))
      if(!source||key(source.surface)!==name)continue
      const direction=r+" "+p.kind+" "+p.v
      const prefix="fact "+direction
      if(!roles.has(addr(prefix))){
        put(prefix,bare(p.b),1.65)
        put(prefix+" complete",p.b,1.6)
        put(prefix+" relation",p.v,1.5)
      }
   }
   const channel="edge "+p.kind
   if(!roles.has(addr(channel))){
      put(channel,bare(p.b),1.52)
      put(channel+" full",p.b,1.48)
      put(channel+" last",tokens(p.b).at(-1),1.36)
      put(channel+" verb",p.v,1.24)
      label(channel,1.15)
   }
 }
 return {roles,features,source,words,kind:intent}
}
