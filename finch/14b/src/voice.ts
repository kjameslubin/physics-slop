import type {Lexicon} from "./encode"
import {Kind as K,hash,join,encode,readSpelling,project,Sparse,Work,Binding,activate} from "./plastic"
import {tokens,fold,Trace} from "./types"
import {cap,clean,Plan} from "./realize"
import {valence} from "./effect"
import {content,dot,named} from "./syntax"
import {scene,Scene,open,concept,signal,addr} from "./attentionRoles"

// Each observed position projects to its possible emissions and to
// attention heads pointing back to a participant, object or known edge.
// Two different episodes can agree on a head without sharing any nouns.
export type Production={id:number,group:number,scores:number[],sources:string[],rows:number[],alternative?:string}
const lane=0x72100000
const meta=lane,emit=lane+0x1000,heads=lane+0x2000,signalIn=lane+0x3000,tag=lane+0x4000,emission=lane+0x5000,route=lane+0x6000,credit=lane+0x7000
const gap="◇"
type Vector=Map<number,number>
type Node={word:string,heads:Vector,transitions:Vector}
const transition=lane+0x8000
function contexts(words:string[]){
 const out:Vector=new Map()
 for(let d=1;d<=Math.min(4,words.length);d++)out.set(hash(words.slice(-d).join(" ")),[0,.25,.55,.8,1][d])
 return out
}
type Episode={nodes:Node[],features:Vector,source:number,id:number,group:number,weight:number}
type Read={ep:Episode,index:number}
function inner(a:Vector,b:Vector){
 let s=0
 for(const [k,v] of a)s+=v*(b.get(k)??0)
 return s
}
const sim=(a:Vector,b:Vector)=>inner(a,b)/Math.sqrt(Math.max(.01,inner(a,a)*inner(b,b)))
const bucket=new WeakMap<Sparse,Episode>()
function read(lex:Lexicon,row:Sparse){
 const cached=bucket.get(row);if(cached)return cached
 const features:Vector=new Map(),symbols=new Map<number,number>()
 const connections=new Map<number,number>(),links=new Map<number,number>()
 const ids:number[]=[]
 const nodes:Node[]=[],e:Episode={nodes,features,source:0,id:0,group:0,weight:0}
 for(let j=3;j<row.length;j+=3)if(row[j]>=0x80000000)symbols.set(row[j],row[j+1])
 for(let j=3;j<row.length;j+=3){
    const a=row[j],b=row[j+1],w=row[j+2]
    if(w<=0)continue
    if(a>=emission&&a<emission+128)connections.set(a-emission,b)
    if(a>=route&&a<route+128)links.set(a-route,b)
    if(a===meta){e.source=b;e.weight=w}
    if(a===tag)e.id=b
    if(a===tag+1)e.group=b
    if(a===signalIn)features.set(b,w)
    if(a>=emit&&a<emit+128){
       ids[a-emit]=b
       const word=b<0x40000000?lex.m.words[b]:readSpelling(b,x=>symbols.get(x),symbols.size)
       if(word)nodes[a-emit]={word,heads:new Map(),transitions:new Map()}
    }
 }
 // A weight editor may change the order of coordinates.
 for(let j=3;j<row.length;j+=3){
    const a=row[j],b=row[j+1],w=row[j+2]
    if(w<=0)continue
    if(a>=transition&&a<transition+128)nodes[a-transition]?.transitions.set(b,w)
    if(a>=heads&&a<heads+128)nodes[a-heads]?.heads.set(b,w)
 }
 if(row[1]===K.Sequence){
   if(!links.size||links.size!==nodes.length||connections.size!==nodes.length)e.weight=0
   for(let j=0;j<nodes.length;j++){
     const previous=nodes[j-1]?.word??"^"
     if(connections.get(j)!==ids[j]||links.get(j)!==hash(previous))e.weight=0
   }
 }
 bucket.set(row,e)
 return e
}
function store(lex:Lexicon,e:Episode,mode:K.Voice|K.Sequence){
 const r=project(lex,{kind:mode,a:"",v:"",b:e.nodes.length+" positions"})
 r.push(meta,e.source,e.weight,tag,e.id,1,tag+1,e.group,1)
 for(const [k,v] of e.features)r.push(signalIn,k,v)
 for(const [i,n] of e.nodes.entries()){
   const token=encode(lex,n.word,r)
   r.push(emit+i,token,1)
   for(const [a,v] of n.heads)r.push(heads+i,a,v)
   if(mode===K.Sequence){
      const prev=e.nodes[i-1]?.word??"^"
      r.push(emission+i,token,1,route+i,hash(prev),1)
      for(const [key,v] of contexts(e.nodes.slice(Math.max(0,i-4),i).map(n=>fold(n.word))))r.push(transition+i,key,v)
   }
 }
 return r
}
const ns=(word:string,heads:Vector=new Map()):Node=>({word,heads,transitions:new Map()})
const shape=(n:Node[])=>n.map(t=>t.heads.size?gap:fold(t.word)).join(" ")
const stable=(s:string)=>/^[\p{L}]/u.test(s)&&!/^(?:a|the|an|my|i|you|we|it|he|she|they|is|are|that|was|were|and|to|so|of|this|as|if|but|in|or|at|by|for|do|have|did|would|can|has|had)$/i.test(s)
function record(lex:Lexicon,line:string,ctx:Scene,weight:number):Episode{
 const words=tokens(line)
 const nodes:Node[]=[]
 const refs=[...ctx.roles].map(([a,b])=>({a,t:tokens(fold(b.surface)),w:b.weight}))
 for(let i=0;i<words.length;){
    const matches=refs.filter(({t})=>t.length&&t.every((x,j)=>words[i+j]&&fold(words[i+j])===x))
    const len=Math.max(1,...matches.map(m=>m.t.length))
    const word=join(words.slice(i,i+len))
    const v:Vector=new Map()
    if(tokens(word).some(open))for(const m of matches)if(m.t.length===len)v.set(m.a,m.w)
    nodes.push(ns(word,v))
    i+=len
 }
 return {nodes,features:ctx.features,source:ctx.source,id:hash(fold(line)),group:hash(shape(nodes)),weight}
}
type Alignment=[number,number][]
// Weighted common subsequence. A role match is distinct from a word
// match. Unaligned material is considered as a span on either side.
function align(x:Node[],y:Node[]){
 const m=x.length,n=y.length
 const d=Array.from({length:m+1},()=>new Float32Array(n+1))
 const match=(a:Node,b:Node)=>fold(a.word)===fold(b.word)?(stable(a.word)?2:1):inner(a.heads,b.heads)>0?1.55:0
 for(let i=1;i<=m;i++)for(let j=1;j<=n;j++)d[i][j]=Math.max(d[i-1][j],d[i][j-1],d[i-1][j-1]+match(x[i-1],y[j-1]))
 const pairs:Alignment=[]
 for(let i=m,j=n;i&&j;){
   const v=match(x[i-1],y[j-1])
   if(v&&Math.abs(d[i][j]-d[i-1][j-1]-v)<.001){pairs.push([--i,--j]);continue}
   if(d[i-1][j]>d[i][j-1])i--;else j--
 }
 return pairs.reverse()
}
function intersect(a:Vector,b:Vector){
 const v:Vector=new Map()
 for(const [k,x] of a)if(b.has(k))v.set(k,Math.sqrt(x*b.get(k)!))
 return v
}
function abstract(lex:Lexicon,x:Episode,y:Episode){
 if(x.source===y.source||x.id===y.id||x.nodes.length<4||y.nodes.length<4)return
 const a=x.nodes,b=y.nodes
 const pairs=align(a,b)
 const strength=pairs.length/Math.max(a.length,b.length)
 if(strength<.46)return
 const nodes:Node[]=[]
 let grounded=0,inferred=0,words=0,anchors=0
 let left=0,right=0
 const add=(p:Node,q:Node)=>{
    const common=intersect(p.heads,q.heads)
    if(common.size&&fold(p.word)!==fold(q.word)){nodes.push(ns(gap,common));grounded++}
    else {nodes.push(ns(p.word));if(/^\p{L}/u.test(p.word))words++;if(stable(p.word))anchors++}
 }
 for(const [i,j] of pairs.concat([[a.length,b.length]])){
    const ax=a.slice(left,i),by=b.slice(right,j)
    if(ax.length||by.length){
       const px=ax.filter(t=>open(t.word)),py=by.filter(t=>open(t.word))
       const opt=/^(?:well|oh|hey|maybe|and|so|actually|now|then|yes|nice|perhaps|or|instead|but|really|just|also|too|,|:|!|please|okay|here|try|that|one)$/i
       if(ax.concat(by).every(t=>opt.test(t.word))){
         for(const p of ax)nodes.push(ns(p.word))
       }else if(px.length&&py.length&&ax.length<=4&&by.length<=4){
         const v=intersect(px[0].heads,py[0].heads)
         if(v.size){nodes.push(ns(gap,v));grounded++}
         else{
           // Two different concepts occupy the same place. Give one new
           // variable a weak topic prior. More than one requires evidence.
           const one=px.at(-1)!.word,two=py.at(-1)!.word
           const p=concept(lex,one),q=concept(lex,two)
           if(++inferred>1||grounded||p&&p.pos===1||q&&q.pos===1||!open(one)||!open(two))return
           if(/^(?:a|an|the)$/i.test(ax[0].word)&&/^(?:a|an|the)$/i.test(by[0].word))nodes.push(ns("the"))
           const k=named(one)&&named(two)?"name 0":"focus"
           nodes.push(ns(gap,new Map([[addr(k),.62]])))
         }
       }else return
    }
    if(i<a.length&&j<b.length)add(a[i],b[j])
    left=i+1;right=j+1
 }
 if(!grounded&&!inferred||anchors<1||words<2||inferred&&grounded||inferred&&(anchors<2||words<4||strength<.6))return
 if(nodes.some((t,i)=>i>0&&named(t.word)&&!/^I$/.test(t.word))||nodes.length>50)return
 if(!nodes.some(t=>t.word===gap)||nodes.some((t,i)=>t.word===gap&&nodes[i-1]?.word===gap))return
 // Avoid teaching an asserted fact as a generic response.
 const sample=join(nodes.map(n=>n.word))
 const question=sample.endsWith("?")
 if(!question&&!/\b(?:imagine|think|maybe|if|wonder|could|would|might|like|perhaps|instead|try|remind|picture|suppose|wish|hope|bet|because|rather|yet|odd|funny|sounds|seems|another|suggest|guess|story|without|pretend|even|before|still|until|sometimes|seemed|must|let's|almost|both|what|how|compare|notice)\b/i.test(sample)&&words<7)return
 if(/^(?:no|right|yes|correct|that's|thanks|say|please|let's try|actually|good|i meant|what is|who is|what does|where is|is ◇|does ◇|did ◇|what's ◇|tell me about|remember|do you know|you said|you asked|why did you|can you|how about|could you|do you remember|now|what did|i said|which one|so who|i don't understand)\b/i.test(sample))return
 const features=intersect(x.features,y.features)
 const weight=1.5*strength+Math.min(2,anchors*.35)+(grounded?.7:0)+Math.min(x.weight,y.weight)*.4
 const group=hash(shape(nodes))
 const id=hash(group+"/"+nodes.map(n=>[...n.heads.keys()].sort().join(".")).join("/"))
 return {nodes,features,group,id,weight,source:hash([x.id,y.id].sort().join("+"))}
}

// One utterance can both supply evidence about our last move and provide
// a new way to respond. Praise without a target is deliberately weak.
// Two paraphrases need not share a sentence frame. Align independent
// participants in order. Save both realizations of the shared mapping.
// Unbound concrete names or nouns would leak one situation into another.
function paraphrase(lex:Lexicon,x:Episode,y:Episode){
 if(x.id===y.id||x.source===y.source)return
 const pointers=(z:Episode)=>z.nodes.filter(n=>n.heads.size)
 const a=pointers(x),b=pointers(y)
 if(a.length<2||a.length!==b.length||a.length>6)return
 const fields=a.map((n,i)=>intersect(n.heads,b[i].heads))
 if(fields.some(p=>!p.size)||new Set(fields.map(p=>[...p.keys()][0])).size<2)return
 if(a.some((n,i)=>fold(n.word)===fold(b[i].word)))return
 const q=(z:Episode)=>z.nodes.at(-1)?.word==="?"
 if(q(x)!==q(y)||!q(x)&&!x.nodes.some(n=>/^(?:wish|hope|imagine|perhaps|might|would|could|maybe|if|suppose|wonder|seems)$/i.test(n.word)))return
 const fragment=join(x.nodes.map(n=>n.word))
 if(/^(?:what is|what did|who |which |did |does |do you |is |are |where |tell |now |remember |say |please |try |thanks|why did|that |i said|you |no,? )/i.test(fragment))return
 if(x.nodes.some((n,i)=>!n.heads.size&&((i>0&&named(n.word)&&n.word!=="I")||
    open(n.word)&&concept(lex,n.word)?.pos===0&&!/^(?:had|have|has|to|can|could|would|might|should|will|did|does|do)$/i.test(x.nodes[i-1]?.word??"")&&
    !(/(?:ing|ed|en)$/.test(n.word)&&/^(?:be|was|were|been|is|are|am|being)$/i.test(x.nodes[i-1]?.word??""))&&
    !y.nodes.some(t=>fold(n.word)===fold(t.word)))))return
 let j=0
 const nodes=x.nodes.map(n=>n.heads.size?ns(gap,fields[j++]):ns(n.word))
 if(nodes.length<6||nodes.some((n,i)=>n.word===gap&&nodes[i-1]?.word===gap))return
 const group=hash(shape(nodes)),features=intersect(x.features,y.features)
 const id=hash(group+"/"+fields.map(p=>[...p.keys()].sort().join(".")).join("/"))
 return {nodes,features,group,id,weight:3.1+.3*fields.length,source:hash(x.id+">"+y.id)}
}
const reject=/\b(?:what do you mean|doesn't make sense|confused|confusing|puzzled|what are you talking|i don't understand|i don't follow|unhelpful|not what i|no,|lost me|misunderstood|that was wrong|didn't ask|poor fit|not relevant|off topic|already asked|please stop|change the subject|say that differently|drop it|unrelated|off track)\b/i
const like=/\b(?:love|great|good question|interesting|i like|wonderful|perfect|that's helpful|nice|glad you asked|curious|yes please|let's follow|go on|tell me more|what a|never thought|you've got it|brilliant|clever|beautiful|delightful|i want to know)\b/i
const soft=/^(?:hi|hey|hello|good morning|bye|thanks|thank you|yes|no|sure|ok|okay|right|exactly|goodbye|good night|nice|how are you)[,.! ?]*$/i
export function responseToMove(lex:Lexicon,state:Work,input:string):Plan|undefined{
 const last=state.focus.experience?.past.at(-1)
 if(!last||!state.focus.production)return
 const q=clean(fold(input)).replace(/’/g,"'")
 if(/^(?:that's |what a |that was |i (?:really )?(?:like|love) (?:it|that|this)|nice|lovely|interesting|great|brilliant|beautiful|wonderful|clever|good question|go on|tell me more)/.test(q)&&
    (like.test(q)||/\b(?:nice|lovely|interesting|great|clever)\b/.test(q))&&tokens(q).length<=9&&!input.includes("?")){
    const known=new Set(content(last.user))
    const newWords=tokens(last.reply).filter(x=>open(x)&&concept(lex,x)?.pos===0&&!(lex.m.pos[lex.m.aliases[fold(x)]]&2)&&!known.has(content(x)[0])&&!/ing$|ed$|en$|ly$/.test(x))
    const anchor=newWords.filter(w=>!/^could|would|what|might|should|perhaps|suppose|let|imagine|maybe|remember$/i.test(w)).at(-1)
    const fallback=last.reply.endsWith("?")?"What would your answer be?":"What would you add?"
    const text=anchor?"I'm curious about the "+fold(anchor)+". "+fallback:fallback
    return {text,move:"continue idea",score:9}
 }
 if(reject.test(q)&&tokens(q).length<14&&!/\b(?:i meant|i mean|instead say|the answer is|actually)\b/.test(q))return {text:"I may have taken that in the wrong direction. What should I reconsider?",move:"revise idea",score:9}
}
function comment(lex:Lexicon,state:Work,input:string,t:Trace){
 const f=state.focus.production
 if(!lex.m.dialogue!.consequences)return
 const last=state.focus.experience?.past.at(-1)
 if(!last)return
 const added=new Set(content(last.reply).filter(x=>!content(last.user).includes(x)))
 const returns=content(input).filter(x=>added.has(x)).length
 const impact=valence(lex,state,input)
 const negative=impact<0||reject.test(fold(input))
 const amount=negative?-12:impact>0?Math.min(3.2,impact*1.6):0
 if(!f)return amount
 if(!amount)return
 const r=project(lex,{kind:K.Outcome,a:"",v:amount>0?"favor":"avoid",b:negative?"requested repair":returns?"continued a thread":"encouragement"})
 r.push(credit,f.id,amount*.65,credit+1,f.group,amount*.35)
 for(const [k,n] of scene(lex,last.user).features)r.push(credit+2,k,n)
 ;(t.updates??=[]).push(r)
 t.cues.push(["credit for response",amount])
 return amount
}
function observeLines(input:string){
 // Also align a quoted utterance or a second thought within a line.
 const parts=input.split(/(?<=[.?!;…])(?:[”"])?\s+|\s+[—–]\s+|:\s+(?=[A-Z“"])|\n+/u).map(t=>t.trim()).filter(Boolean)
 const result:{s:string,local:string}[]=[]
 for(const [j,s] of parts.entries()){
    const local=parts.slice(Math.max(0,j-2),j).join(" ")
    const plain=s.replace(/^[“"‘']|[”"’']$/g,"").replace(/^(?:(?:hmm|oh|well|okay|ok|aha|yes|right|exactly|alternatively|nice|hey)[ ,!]+)+/i,"")
    result.push({s:plain,local})
    const q=s.match(/^(.{4,})?["“‘]([^"”’]{10,160})["”’]/)
    if(q)result.push({s:q[2],local:local+" "+(q[1]??"")})
    const half=s.match(/^(.{8,90}?)[,;]\s+((?:what|why|how|which|could|would|where|maybe|perhaps|imagine|instead|who|might|suppose|can|let's|i wonder)\b.{7,})/i)
    if(half)result.push({s:half[2],local:half[1]})
 }
 return result
}
const weight=(m:Episode)=>m.nodes.reduce((z,t)=>z+Number(t.heads.size>0),0)
const readRows=(lex:Lexicon,state:Work,kind:K)=>{
 const list:Read[]=[]
 for(let j=0;j<state.blocks.length;j++){
    const b=state.blocks[j]
    if(b[1]!==kind)continue
    const ep=read(lex,b)
    if(ep.weight>0&&ep.nodes.length&&Array.from(ep.nodes).every(Boolean))list.push({ep,index:j})
 }
 return list
}
export function observe(lex:Lexicon,state:Work,input:string,t:Trace){
 const w=lex.m.dialogue!
 const reaction=comment(lex,state,input,t)??0
 if(!w.imitate||soft.test(input)&&reaction<=0)return
 // A bare provenance challenge carries no new situation or response.
 if(/^(?:how do you know(?: that)?|where did you (?:hear|learn|get) that|why do you say that|what do you mean)[?.! ]*$/i.test(input.trim()))return
 const last=state.focus.experience?.past.at(-1)
 const earlier=last?[last.reply,last.user]:[]
 const newRows=t.updates??=[]
 // Exact declarations and program instructions already have a dedicated
 // projection. Their examples are also available as arguments below.
 const direct=newRows.some(r=>[K.Implication,K.Practice,K.Expression,K.Category,K.Condition,K.Reply,K.Edit,K.Query].includes(r[1]))
 if(direct&&(!input.includes("?")||/^(?:if|when|whenever|ask|try|say|please|you should)\b/i.test(input))&&input.split(/[.!?]\s+/).length===1)return
 const previous=readRows(lex,state,K.Voice)
 const known=new Set(readRows(lex,state,K.Sequence).map(v=>v.ep.source))
 const facts=activate(lex,state.blocks,input).reverse()
 const observed=new Set<number>()
 const rows:Sparse[]=[]
 // Finch's own utterances provide context and receive credit. They never
 // enter the demonstration bank as independent partner evidence.
 for(const {s,local} of observeLines(input)){
    if(!s||soft.test(s)||tokens(s).length<4||tokens(s).length>50)continue
    if(last&&fold(s)===fold(last.reply))continue
    const candidates=[local,...earlier].filter(Boolean)
    if(!candidates.length)candidates.push("")
    let selected:Episode|undefined,best=-1
    for(const c of candidates){
       const ctx=scene(lex,c,facts)
       const r=record(lex,s,ctx,c===local?1.12:c===last?.reply?1.05:1)
       if(r.nodes.length<3)continue
       // A lexical match in the preceding situation is stronger than a
       // match to a generic turn or punctuation.
       const overlap=dot(c,s)
       // Closely repeated questions share many words. Prefer a local
       // antecedent for the variable over the previous question itself.
       const score=Math.min(weight(r),2)+r.weight*.25+overlap*.3+
         (c===local&&weight(r)>0?3.1:0)-(overlap>.67?3:0)
       if(score>best){best=score;selected=r}
    }
    if(!selected||observed.has(selected.id))continue
    observed.add(selected.id)
    // A situation can be implicit in the utterance itself. Its identity
    // distinguishes examples, it never contributes an output word.
    if(!candidates[0])selected.source=selected.id
    if(previous.some(({ep})=>ep.source===selected!.source&&ep.id===selected!.id))continue
    rows.push(store(lex,selected,K.Voice))
    if(w.induce){
      const vocabulary=new Set(selected.nodes.map(n=>fold(n.word)).filter(stable))
      const hits:{pattern:Episode,score:number}[]=[]
      for(const {ep} of previous){
         if(ep.nodes.length>selected.nodes.length*2.25)continue
         const shared=ep.nodes.some(n=>vocabulary.has(fold(n.word)))
         const ordinary=shared?abstract(lex,selected,ep):undefined
         const patterns=ordinary?[ordinary]:[paraphrase(lex,selected,ep),paraphrase(lex,ep,selected)]
         for(const pattern of patterns)if(pattern&&!known.has(pattern.source))hits.push({pattern,score:pattern.weight})
      }
      const unique=new Set<number>()
      for(const {pattern} of hits.sort((a,b)=>b.score-a.score)){
         if(unique.has(pattern.id))continue
         unique.add(pattern.id)
         rows.push(store(lex,pattern,K.Sequence))
         known.add(pattern.source)
      }
    }
    previous.push({ep:selected,index:-1})
 }
 if(rows.length){
    newRows.push(...rows)
    t.cues.push(["heard constructions",observed.size],["comparisons",rows.filter(r=>r[1]===K.Sequence).length])
 }
}

// Each learned node has incoming synapses from its preceding one to
// four symbols. Pointers have their own latent symbol, so the surface
// length of a name does not change the transition. A beam retains the
// referents and a set of active trajectories, never a prefilled sentence.
type Stream=Read&{strength:number}
type Path={value:string[],sources:string[],scores:number[],strength:number,rows:number[],ep:Episode}
type Beam=Path&{at:Stream,i:number,context:string[],span:string[],used:Map<number,string>,evidence:number}
function paths(bank:Stream[],gain:number,ctx:Scene){
 if(!bank.length)return []
 type Jump={to:Stream,j:number,w:number}
 const jumps=new Map<number,Jump[]>()
 for(const to of bank)for(const [j,n] of to.ep.nodes.entries()){
    if(!j)continue
    for(const [k,w] of n.transitions){
       const a=jumps.get(k)??[]
       a.push({to,j,w})
       jumps.set(k,a)
    }
 }
 const out:Path[]=[]
 let beam:Beam[]=bank.map(at=>({at,i:0,ep:at.ep,rows:[at.index],context:[],span:[],value:[],scores:[],sources:[],strength:at.strength,used:new Map(),evidence:0}))
 for(let step=0;beam.length&&step<52;step++){
    const next:Beam[]=[]
    for(const s of beam){
       if(s.i>=s.at.ep.nodes.length){
          if(!s.used.size||s.value.length>58)continue
          const phrase=join(s.value)
          if(/[α-θ◇]|\\|(?:\b(?:the|are|is|an?|do|did|or|would|could|of|to)\s+){2}(?:\?|$)|\b(?:i am you|you is|you was|you has|did you did|a your|an your|the your)\b/i.test(phrase))continue
          if(s.value.slice(0,-1).some(x=>/[!?]/.test(x)))continue
          out.push({...s,strength:s.strength+s.evidence/Math.max(1,s.used.size)})
          continue
       }
       const options=new Map<string,Jump>()
       const horizons=contexts(s.context)
       for(const [k,factor] of horizons)for(const edge of jumps.get(k)??[]){
          const {to,j,w}=edge
          const same=to===s.at&&j===s.i
          if(!same){
             if(!gain||factor<.55||s.rows.includes(to.index)||s.rows.length>=3||!s.used.size||s.at.ep.group===to.ep.group)continue
             const length=factor===1?4:factor===.8?3:2
             const left=s.context.slice(-length)
             if(!left.some(stable)||left.length!==length||j<length)continue
             if(to.ep.nodes[j].word===s.at.ep.nodes[s.i].word||!to.ep.nodes.slice(j).some(n=>n.word===gap))continue
             if(!left.every((word,t)=>word!==gap||[...to.ep.nodes[j-length+t].heads.keys()].some(k=>fold(ctx.roles.get(k)?.surface??"")===fold(s.span[s.span.length-length+t]))))continue
             if(shape(to.ep.nodes.slice(0,j))===s.context.join(" "))continue
          }
          const key=to.index+"/"+j,old=options.get(key)
          options.set(key,{to,j,w:(old?.w??0)+factor*w})
       }
       if(!s.i)options.set("start",{to:s.at,j:0,w:1})
       const votes=new Map<string,number>()
       for(const {to,j,w} of options.values()){
          const word=to.ep.nodes[j].word
          votes.set(word,(votes.get(word)??0)+w*Math.exp(Math.min(0,to.strength-s.at.strength)))
       }
       for(const {to,j,w} of options.values()){
          const n=to.ep.nodes[j],jump=to!==s.at
          const bonus=Math.min(1,.36*Math.log1p(votes.get(n.word)??0))
          const strength=jump?.50*s.strength+.50*to.strength+gain*Math.min(.65,w*.4)-.16:s.strength
          const rows=jump?s.rows.concat(to.index):s.rows
          const context=s.context.concat(fold(n.word))
          const source=jump?"shared transition":"learned word"
          if(n.word!==gap){
             next.push({...s,at:to,i:j+1,strength,rows,context,span:s.span.concat(n.word),value:s.value.concat(n.word),
               scores:s.scores.concat(bonus),sources:s.sources.concat(source)})
             continue
          }
          const candidates=new Map<string,{k:number,w:number}>()
          for(const [k,v] of n.heads){
             const arg=ctx.roles.get(k)
             if(!arg||!arg.surface||arg.surface===gap)continue
             const old=candidates.get(arg.surface),score=v*arg.weight
             if(!old||score>old.w)candidates.set(arg.surface,{w:score,k})
          }
          for(const [label,{k,w:weight}] of candidates){
             const assigned=s.used.get(k)
             if(assigned&&assigned!==label)continue
             if(!assigned&&[...s.used.values()].some(x=>fold(x)===fold(label)))continue
             const pieces=tokens(label),value=s.value.slice(),prev=fold(value.at(-1)??"")
             if(/^(?:a|an|the|your|my)$/.test(prev)&&/^(?:an?|the|my|our|your|his|her|their)$/i.test(pieces[0]))pieces.shift()
             if(!pieces.length||/^(?:a|an|the)$/i.test(pieces.at(-1)!))continue
             if(/^(?:a|an)$/.test(prev))value[value.length-1]=/^[aeiou]/i.test(pieces[0])?"an":"a"
             if(prev===fold(pieces[0])||(/^(?:a|an|the)$/.test(prev)&&named(label)))continue
             next.push({...s,at:to,i:j+1,strength,rows,context,span:s.span.concat(label),used:new Map([...s.used,[k,label]]),
               evidence:s.evidence+Math.log(.15+weight),value:value.concat(pieces),scores:s.scores.concat(pieces.map(()=>bonus)),
               sources:s.sources.concat(pieces.map(()=>"attention to a role"))})
          }
       }
    }
    next.sort((a,b)=>b.strength+b.evidence-a.strength-a.evidence)
    beam=next.slice(0,64)
 }
 return out
}
function adjustment(rows:Sparse[],ep:Episode,ctx:Scene){
 let total=0
 for(const b of rows){
    const f:Vector=new Map()
    let z=0
    for(let j=3;j<b.length;j+=3){
       const k=b[j],v=b[j+1]
       if(k===credit&&v===ep.id||k===credit+1&&v===ep.group)z+=b[j+2]
       if(k===credit+2)f.set(v,b[j+2])
    }
    total+=z*(.45+.55*sim(f,ctx.features))
 }
 return Math.max(-14,Math.min(5,total))
}
export function generate(lex:Lexicon,state:Work,text:string,question:boolean,data:Binding[],plans:Plan[],cues:[string,number][]){
 const w=lex.m.dialogue!
 if(!w.generate||!w.induce||soft.test(text))return
 const history=state.focus.experience?.past??[]
 const past=history.at(-1)
 const repair=!!state.focus.production&&reject.test(text)
 if(!repair&&readRows(lex,state,K.Voice).some(p=>p.ep.id===hash(fold(text))))return
 const discretionary=/\b(?:what (?:do you think|strikes you|if|else|would you|could|about|should|might|happens|are you wondering)|how about|any (?:ideas|thoughts|guesses)|your turn|go on|tell me more|ask me|keep going|imagine|feel like|what's next|want to hear|let's|guess|wonder|surprise me)\b/i.test(text)
 if(!repair&&question&&!discretionary&&plans.some(p=>p.fact&&p.score>5||p.score>=14))return
 if(!repair&&/^(?:if |when |whenever |remember|no,|instead|actually|please |define |call me |my name|i meant|i mean|what is |what's (?:a |the |your )|who is |why did |does |is (?:the |a )|where |tell me about |you (?:said|called|told|asked)|i don't understand|try saying|try asking|say |thanks|thank |i have to go|stop)/i.test(text))return
 if(!repair&&plans.some(p=>/^(?:sit with|offer company|continue listening|learn|introduction|answer|revision|rehearse|correction|retrieve|feedback|follow instruction)/.test(p.move)&&p.score>=8))return
 const entries=readRows(lex,state,K.Sequence)
 if(!entries.length)return
 const usePrior=past&&(repair||discretionary&&content(text).length<=2&&!/\b(?:story|poem|tale|book|song|joke)\b/i.test(text))
 const ctx=scene(lex,usePrior?past!.user:text,data)
 if(!ctx.words.size)return
 // A partner who has already performed the learned move is not asking
 // to hear it again with one word changed.
 const clauses=observeLines(text).map(({s})=>fold(clean(s)))
 const feedback=state.blocks.filter(b=>b[1]===K.Outcome)
 const groups=new Map<number,Read[]>()
 for(const e of entries){
   const g=groups.get(e.ep.id)??[]
   g.push(e);groups.set(e.ep.id,g)
 }
 const bank:Stream[]=[]
 for(const g of groups.values()){
    const {ep}=g[0]
    if(repair&&ep.group===state.focus.production?.group)continue
    const anchors=ep.nodes.filter(n=>stable(n.word)).map(n=>fold(n.word))
    if(anchors.length&&clauses.some(c=>anchors.every(x=>tokens(c).includes(x))))continue
    if(!repair&&ep.features.has(signal("event"))&&!ctx.features.has(signal("event")))continue
    if(!repair&&ep.features.has(signal("object"))&&!ctx.features.has(signal("object")))continue
    if(!discretionary&&!repair&&ep.features.has(signal("contrast"))&&!ctx.features.has(signal("contrast")))continue
    const h=g.map(x=>({x,fit:sim(x.ep.features,ctx.features)})).sort((a,b)=>b.fit-a.fit)[0]
    const readout=h.x.ep
    const familiarity=Math.min(2,Math.log2(g.length)*.75)
    const strength=readout.nodes.filter(p=>p.word===gap).map(p=>{
       let expected=false,consistent=false
       for(const head of p.heads.keys()){
          const surface=ctx.roles.get(head)?.surface
          if(!surface)continue
          const domain=concept(lex,tokens(surface).at(-1)!)?.domain
          for(let i=0;i<29;i++)if(readout.features.has(signal("class "+head+" "+i))){
             expected=true
             if(domain===i)consistent=true
          }
       }
       return expected?consistent?1.8:-3.2:0
    })
    const typedFit=strength.reduce<number>((x,y)=>x+y,0)
    const roles=readout.nodes.filter(n=>n.word===gap).length
    // When only one span varies, accidental alignment is common. Demand a
    // similar trigger, a second argument or a known relation in the frame.
    const close=h.fit>.32||roles>=2&&h.fit>.10
    if(w.discrimination&&(!close||typedFit< -1.8&&roles===1)&&!repair)continue
    const prior=readout.nodes.filter(n=>n.word!==gap&&open(n.word)&&concept(lex,n.word)?.pos===0&&!/ing$|ed$/.test(n.word))
    const unbound=prior.filter(n=>!ctx.words.has(fold(n.word))).length
    const restriction=w.discrimination*(roles===1?4.1+unbound*1.25+4*Math.max(0,.6-h.fit):0)
    const outcome=adjustment(feedback,ep,ctx)*w.consequences
    if(outcome < -5)continue
    const value=readout.weight+familiarity+typedFit+h.fit*3.6+outcome
    const repeated=history.slice(-6).filter(t=>t.move==="learned continuation"&&dot(t.reply,join(ep.nodes.map(n=>n.word)))>.35).length
    if(repeated>0&&!repair)continue
    const ranking=value-restriction+(discretionary?2.5:0)+(repair?8:0)-(question&&!discretionary?3.5:0)
    bank.push({...h.x,strength:ranking})
 }
 const candidates=paths(bank.sort((a,b)=>b.strength-a.strength).slice(0,24),w.composition,ctx)
 const unique=new Set<string>()
 const seen=readRows(lex,state,K.Voice)
 const offered:Plan[]=[]
 for(const p of candidates.sort((a,b)=>b.strength-a.strength)){
    const sentence=cap(join(p.value))
    // A sequence cannot supply missing action arguments merely because
    // its referent positions match. Require support from a learned relation.
    if(w.bridge&&w.discrimination&&!repair){
      const predicates=[...sentence.matchAll(/\b(?:would|can|could|might|will|should) ([a-z'-]+)\b/gi)].filter(m=>!/^(?:be|have|it|you|we|she|he|the|this|that|they)$/i.test(m[1]))
      if(predicates.length>1&&predicates.some(m=>!ctx.words.has(fold(m[1]))))continue
      if(question&&/\b(?:which|who|where|when|what is|is it|how many|can a|can the)\b/i.test(text)&&sentence.endsWith("?")&&!discretionary)continue
    }
    if(!sentence||unique.has(sentence)||fold(text).includes(fold(clean(sentence)))||history.some(t=>fold(clean(t.reply))===fold(clean(sentence))))continue
    if(seen.some(({ep})=>ep.id===hash(fold(sentence))))continue
    if(!content(sentence).some(x=>ctx.words.has(x))&&!p.ep.nodes.some(n=>[...n.heads.keys()].some(k=>ctx.roles.has(k)&&ctx.roles.get(k)!.weight>1.45)))continue
    unique.add(sentence)
    const score=(4.2+p.strength)*w.generate
    if(score<4)continue
    const production:Production={id:p.ep.id,group:p.ep.group,rows:p.rows,sources:p.sources,scores:p.scores}
    offered.push({text:sentence,score,move:"learned continuation",production,basis:"I picked up a way of responding from examples in conversation. I applied it to what you just told me."})
    if(offered.length===12)break
 }
 if(offered.length){
    cues.push(["induced continuations",offered.length],["supporting block",offered[0].production!.rows[0]+1])
    plans.push(...offered)
 }
}
