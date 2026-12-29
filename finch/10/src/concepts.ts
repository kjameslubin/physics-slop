import {Model,Semantics,Attention,Op,Pair,Score as S,Frame,Kind,MAX,fold,tokens} from "./types"
import {associations,Claim} from "./propositions"
// Keep short nominal descriptions. Discard examples, citations, extra clauses
// separated by semicolons and fragments that cannot serve as noun phrases.
export function phrase(line:string){
 const text=line.split(";")[0].replace(/\([^()]*\)/g," ").trim().replace(/\s+/g," ")
 if(!/^(?:an?|the|one of|any of|something|someone|either of|each of|any one of|any|one who|one that) [a-z]/.test(text)||/[^a-zA-Z0-9' -]/.test(text))return []
 const v=tokens(text)
 return v.length>=4&&v.length<=MAX&&!v.some(x=>x.length>30)?v:[]
}
function judge(){
 const w:Attention={layers:[],index:[],out:[],width:S.End}
 const op=(o:Op,b:number,...t:Pair[])=>w.width+w.layers.push([o,b,t])-1
 const mul=(a:number,b:number)=>op(Op.Product,0,[a,1],[b,1])
 const pair=(a:number,b:number):Pair=>[a,b]
 const why=mul(S.ExpectWhy,S.IsWhy),def=mul(S.ExpectDef,S.IsDef)
 const sample=mul(S.ExpectExample,S.IsExample),proof=mul(S.ExpectProof,S.IsProof)
 const evidence=op(Op.Clip,0,[S.Head,1],[S.Topic,1])
 const quality=op(Op.Linear,-4,[S.Head,3.2],[S.Topic,1.8],[S.Match,2.4],[S.Duplicates,-24],
    [S.Detail,.1],[S.Learned,4.4],[S.Wrong,-32],[why,3.8],[def,3.8],[sample,8.2],[proof,8.4],[S.Continue,3.6])
 const z=mul(quality,evidence)
 w.out=[op(Op.Attend,.15,pair(S.Id,1),pair(z,1))]
 return w
}
export function semantics(m:Model,id:(t:string)=>number,noun:(t:string)=>number,gloss:Record<number,string[]>){
 const list=(s:string)=>s.split(/\s+/).filter(Boolean).map(id)
 // The complement head competes on part of speech, position, width and
 // boundary evidence. Values are sparse addresses into the concept table.
 const category:Attention={width:8,index:[],out:[9],layers:[
   [Op.Linear,0,[[1,3],[2,-3.1],[3,-.35],[4,1.9],[5,2.1],[6,1.5],[7,4]]],
   [Op.Attend,1,[[0,1],[8,1]]]
 ]}
 const sem:Semantics={category,stopHead:list("with of by from near to at in on into through for under over along without after before beside and or but that which where who whose when used made designed called containing having using as"),bank:[],gloss:{},judge:judge(),base:{},common:[],ignore:[],lead:[],markers:[],ground:[],familiar:list("tool vehicle device machine instrument animal fruit food plant energy material object language person people family measure substance insect mammal idea process light concept natural"),suffix:[],inflect:{}}
 const c=m.cues,h=c.special
 for(const t of ["with","details","since","because","means","mean","refers","stands","to","for","as","defined","look","looks","like","why","is","are","was","were","does","do","make","makes","actually","or","and","but","called","if","which","that","who","whose","can","would","could","here"])h[t]=id(t)
 sem.common=list("a the an of on it those to at their who do with is are that for any into in or and was were has have be means need this its can your")
 sem.ignore=[...new Set([...c.stop,...c.refs,...c.arts,...c.intro,...list("why how make makes made look looks happen happens could please seems seem apparent example examples reason evidence proof details such exactly explain under because than way come go instance more again really now thing called cause causes caused give detail something from tell say show me")])]
 sem.markers=list("because since")
 sem.lead=list("actually well so sorry correction no yes okay ok")
 sem.ground=list("means mean stands refers")
 sem.suffix=list("s es ed ing ies")
 const frame=([a,v,b]:Claim):Frame=>{
   const store=(p:string)=>{
     if(!p)return 0
     const words=tokens(p).map(id)
     if(words.length>MAX)throw Error("Oversized phrase")
     return m.nouns.push({words,det:0,agree:0,pro:0})-1
   }
   return {a:store(a),v:id(v),b:store(b),pro:0}
 }
 const kinds={fact:Kind.Definition,observation:Kind.Observation,example:Kind.Example,evidence:Kind.Evidence}
 associations((topic,aliases)=>(key,f,reason,kind="observation")=>{
    const names=(s:string)=>s.split(" ").filter(Boolean).map(t=>noun(fold(t)))
    const focus=[noun(topic),...names(aliases)]
    sem.bank.push({keys:list(key).filter(k=>!sem.common.includes(k)),focus,fact:frame(f),reason:reason&&frame(reason),kind:kinds[kind]})
 })
 for(const [k,v] of Object.entries(gloss)){
   const sense=m.concepts[+k]
   const text=fold(v.join(" "))
   if(sense.names.some(i=>text.includes(" "+m.nouns[i].words.map(x=>m.words[x]).join(" ")+" ")))continue
   sem.gloss[+k]=v.map(id)
 }
 for(const [key,i] of Object.entries(m.exceptions)){
   const j=m.aliases[i]
   if(j&&m.nouns[j].words.length===1&&!key.includes(" ")){
     const base=m.nouns[j].words[0],inflected=id(key)
     sem.base[inflected]=base
     if(key.endsWith("s")&&!sem.inflect[base])sem.inflect[base]=inflected
   }
 }
 // Labeled embeddings for graph queries and uncertain responses.
 for(const [lemma,finite] of Object.entries({go:"goes",do:"does",have:"has",be:"is"}))sem.inflect[id(lemma)]=id(finite)
 for(const [k,t] of Object.entries({what:"what",whether:"whether",word:"word",further:"further",another:"another",no:"no",taught:"taught",that:"that",did:"did",again:"again",need:"need",because:"because",unable:"can't",explanation:"explain",reason:"reason",yet:"yet",dont:"don't",know:"know",more:"more",information:"information",about:"about",link:"connection",between:"between",example:"example",of:"of",evidence:"evidence",understand:"understand",gives:"gives",contains:"contains",includes:"includes",such:"such",as:"as",find:"find"}))h[k]=id(t)
 return sem
}
