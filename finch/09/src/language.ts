// Compile sparse lexical projections. The next-token matrix is a residual,
// with lower gain than the grounded recurrent features. No fitted counts.
import {Model,Language,Slot as P,Fact,Noun,MAX} from "./types"
export function language(m:Model,id:(name:string)=>number):Language{
 const {special:h,names:n,rel:r}=m.cues
 const lm:Language={channels:[],first:{},back:{},next:{},prior:m.words.map((_,i)=>i===1?-4:-15),
   floor:-17,unk:id("◊"),capacity:48,inflect:m.cues.plurals,reset:[h.dot,h.question,h.exclaim],
   constants:[[P.Since,h.since],[P.Because,h.because],[P.Add,h.add],[P.Dot,h.dot],[P.Question,h.question],[P.Stop,1],
    [P.Hello,h.hello],[P.Hi,h.hi],[P.Exclaim,h.exclaim],[P.Yes,h.yes],[P.No,h.no],[P.Modal,h.modal],[P.Adverb,h.adverb]]}
 const next=new Map<number,Map<number,number>>()
 function w(a:number,b:number,g:number){
   if(!a||!b)return
   if(!next.has(a))next.set(a,new Map())
   const x=next.get(a)!
   x.set(b,Math.max(g,x.get(b)??-Infinity))
 }
 const channel=(ref:Fact,shape?:Noun)=>{
   const key=(shape??m.nouns[ref[0]]).words
   const i=lm.channels.push({key,ref,shape})-1
   ;(lm.first[key[0]]??=[]).push(i)
 }
 const primed=new Set<number>()
 const first:Fact[]=[[n.speaker,r.am,n.identity,10],[n.speaker,r.learn,n.vocabulary,9.2],[n.speaker,r.remember,n.memory,9.1]]
 for(const ref of m.rows.concat(first)){
   const [s,v,o,gain]=ref
   if(gain<3||s===o)continue
   const a=m.nouns[s],b=m.nouns[o],verb=m.rel[v].forms[a.agree][0]
   const q=a.words[0],last=a.words.at(-1)!
   primed.add(s);channel(ref)
   if(a.det)w(a.det,q,gain-7.8)
   lm.prior[a.det||q]=Math.max(lm.prior[a.det||q],gain-8)
   w(last,verb,gain-6);w(verb,b.det||b.words[0],gain-7.5)
   if(b.det)w(b.det,b.words[0],gain-8.3)
   for(const x of [a,b])for(let i=1;i<x.words.length;i++)w(x.words[i-1],x.words[i],3.6)
   w(b.words.at(-1)!,h.dot,.8)
   const plural=lm.inflect[last]
   if(a.words.length===1&&plural&&plural!==last)channel(ref,{words:[plural],det:0,agree:1,pro:h.they})
 }
 for(const [key,val] of Object.entries(m.lemmas)){
   if(primed.has(val)||m.cues.arts.includes(+key)||m.cues.stop.includes(+key)||m.cues.verbs[+key]!==undefined&&!(m.pos[val]&1))continue
   const z=m.concepts[m.senses[val]?.[0]]
   if(!z)continue
   const parent=m.concepts[z.parents[0]]?.names[0],other=z.names.find(x=>x!==val),to=parent??other
   if(to&&to!==val&&m.nouns[to].words.length<=MAX)lm.back[+key]=[val,parent?r.be:r.mean,to,7.6]
 }
 // Learned vocabulary, start-of-text, lexical backoff and punctuation all
 // use the same next-token scoring operation.
 for(const s of ["a","an","the","I","sleep","music","language","a","we","people","water","learning","life"]){
   const t=id(s);lm.prior[t]=Math.max(lm.prior[t],s==="a"?4.2:3)
 }
 for(const [a,b,g] of [["the","world",3],["a","bird",3],["an","animal",3],["I","am",4],["we","learn",4],["people","need",3],["learn","language",3],["is","a",2.6],["are","the",1.9],["can","help",3],["and","the",1.9],["to","the",2.4],["of","the",2.7],["in","the",2.3],["on","the",1.9]] as const)w(id(a),id(b),g)
 for(const a of lm.reset)w(a,1,3)
 while(lm.prior.length<m.words.length)lm.prior.push(-15)
 for(const [i,matrix] of next)lm.next[i]=Array.from(matrix)
 return lm
}
