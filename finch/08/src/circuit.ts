// Weight authoring. There are no transitions indexed by answer, sentence or topic.
// Every neuron acts on each memory independently. The readouts share a vocabulary.
import {Net,Slot as P,Feature as X,Pair,MAX} from "./types"
export function author(tokenBias:number[],punct:number[],capitalize:number[],classes:number[],transition:number[][]):Net{
 const m:Net={width:X.N,labels:[],ports:[],calc:[],outputs:[],reads:[],carry:[],bias:[],start:[],end:[],tokenBias,punct,capitalize,classes,transition,decay:.23}
 const tags=new Map<string,number>()
 function tag(name:string){if(!tags.has(name)){m.ports.push(name);tags.set(name,m.ports.length)}return tags.get(name)!}
 function cell(name=""){const i=m.width++;m.labels[i]=name;return i}
 const recurrent=(name:string,initial=0)=>{const i=cell(name);m.start[i]=initial;return i}
 const read=(name:string,p=-1)=>{const i=cell();m.reads.push([i,tag(name),p]);return i}
 function unit(limit:number,b:number,weights:Pair[]){const i=cell();m.calc.push([i,limit,b,weights]);return i}
 const linear=(b:number,...w:Pair[])=>unit(0,b,w)
 const gate=(b:number,...w:Pair[])=>unit(1,b,w)
 const both=(...ids:number[])=>gate(1-ids.length,...ids.map((i):Pair=>[i,1]))
 const any=(...ids:number[])=>gate(0,...ids.map((i):Pair=>[i,1]))
 const inv=(id:number)=>gate(1,[id,-1])
 const copy=(i:number,j:number)=>{m.carry.push([i,j])}
 const project=(port:number,id:number,label:string)=>m.outputs.push([port,id,tag(label)])
 const started=recurrent("speech")
 const closed=recurrent("terminal")
 const spent=recurrent("expressed")
 const first=recurrent("one assertion"),second=recurrent("two assertions"),third=recurrent("three assertions")
 const ended=recurrent("noun complete"),linked=recurrent("joined")
 const subj=recurrent("subject"),predicate=recurrent("predicate"),disagree=recurrent("incompatible")
 const badS=recurrent("subject mismatch"),badV=recurrent("predicate mismatch")
 const detS=recurrent("subject article"),detO=recurrent("object article")
 const repeat=recurrent("recent subject"),sameVerb=recurrent("recent predicate")
 const recentObject=recurrent("topic carried forward")
 const modal=recurrent("modal"),adverb=recurrent("adverb")
 const inS=Array.from({length:MAX-1},()=>recurrent(""))
 const inO=Array.from({length:MAX-1},()=>recurrent(""))
 const stopped=recurrent("question answered"),greeted=recurrent("greeted"),opening=recurrent("interjection")
 const prefix=any(...inS,...inO)
 const bare=inv(any(subj,predicate,ended,detS,detO,prefix,opening,stopped))
 const active=inv(any(disagree,spent,ended,opening,stopped))
 const phase=any(both(inv(X.Next),inv(X.Last),inv(first)),both(X.Next,first,inv(second)),both(X.Last,second))
 const sleeping=both(X.Chain,inv(phase))
 const prior=linear(0,[X.Strength,1],[sleeping,-88],[recentObject,1.65],[spent,-52],[disagree,-55],[opening,-48],[stopped,-45])
 // Subtracting the same constant from all potentials leaves softmax invariant.
 const score=(drive:number,b:number,...w:Pair[])=>linear(b-55,[drive,55],[prior,1],...w)
 const tone=(drive:number,b:number,...w:Pair[])=>linear(b-55,[drive,55],...w)
 const ready=both(bare,active)
 const reusable=any(both(repeat,closed,inv(X.Question),inv(X.Chain)),both(X.LinkPronoun,phase,closed))
 const beginning=both(active,inv(subj),inv(predicate),inv(prefix))
 const wantVerb=both(active,subj,inv(predicate),inv(prefix))
 const wantObject=both(active,predicate,inv(prefix))
 const hasA=both(X.SDet,inv(detS)),hasB=both(X.ODet,inv(detO))
 project(P.SDet,score(both(ready,hasA),3.8,[reusable,-14]),"article")
 project(P.ODet,score(both(wantObject,hasB),3.9),"determiner")
 project(P.Pronoun,score(both(reusable,ready),4.55,[X.LinkPronoun,7]),"reference")
 const sStart=both(beginning,inv(hasA)),oStart=both(wantObject,inv(hasB))
 for(let j=0;j<MAX;j++){
   const left=j?both(active,inS[j-1]):sStart
   const right=j?both(active,inO[j-1]):oStart
   for(const [p,condition,last,label] of [[P.S+j,left,X.SLast+j,"subject"],[P.O+j,right,X.OLast+j,"complement"]] as const){
     const a=score(condition,3.8,...(j===0&&p===P.S?[[reusable,-14] as Pair]:[]))
     project(p,linear(-55,[a,1],[last,55]),label)
     project(p,linear(0,[a,1],[last,-55]),label+" component "+j)
   }
 }
 const finite=both(wantVerb,inv(modal),inv(X.Empty))
 project(P.V,score(both(wantVerb,X.Empty),4.5),"intransitive")
 project(P.Modal,score(both(finite,X.Modal,inv(adverb)),2.1),"modal")
 project(P.Adverb,score(both(finite,X.Adverb,inv(adverb)),1.7),"adverb")
 project(P.Stem,score(both(wantVerb,modal),4.5),"infinitive")
 for(const [p,b] of [[P.V,4.5],[P.V2,3.05],[P.V3,2.1]])project(p,score(finite,b,[sameVerb,-1.1],[linked,1.1]),"predicate")
 // A shared subject or predicate encourages coordination. An unrelated idea
 // competes with punctuation and the end token, using the same output layer.
 const next=both(inv(X.Chain),ended,repeat,inv(spent),inv(linked),inv(second),inv(stopped),inv(modal))
 project(P.Add,tone(both(next,sameVerb),3.3,[X.Strength,1]),"coordinate nouns")
 project(P.Add,tone(both(next,inv(sameVerb)),2.65,[X.Strength,1]),"coordinate predicates")
 const motive=both(X.HasReason,ended,first,inv(second))
 project(P.Because,tone(motive,25),"cause")
 project(P.Since,tone(motive,23.65),"cause")
 project(P.Dot,tone(both(ended,inv(stopped)),10.6),"period")
 project(P.Question,tone(both(ended,stopped),15),"question mark")
 project(P.Stop,tone(closed,9.7,[second,3.7],[third,35],[stopped,40],[X.Chain,-50]),"end")
 const done=any(both(X.Next,second),both(X.Last,third),both(inv(X.Last),inv(X.Next),first))
 project(P.Stop,tone(both(X.Chain,X.Final,closed,done),30),"end")
 const open=both(inv(started),inv(greeted))
 project(P.Hello,tone(both(open,X.Greet),21),"greeting")
 project(P.Hi,tone(both(open,X.Greet),20.6),"greeting")
 project(P.Exclaim,tone(opening,21),"exclamation")
 project(P.Yes,tone(both(open,X.Yes),21),"affirmative")
 project(P.No,tone(both(open,X.No),21),"negative")
 // Feedback connections. A shared token can keep many interpretations active.
 const art=read("article"),objArt=read("determiner"),pron=read("reference")
 const terminal=read("intransitive")
 const s=read("subject"),normal=read("complement"),o=any(normal,terminal),v=any(read("predicate"),read("infinitive"),terminal)
 const cn=read("coordinate nouns"),cv=read("coordinate predicates"),con=any(cn,cv)
 const dot=any(read("cause"),read("period"),read("question mark"),read("exclamation"))
 const restart=any(dot,con),go=inv(restart),spoken=any(art,objArt,pron,s,o,v,con)
 const hello=any(read("greeting"),read("affirmative"),read("negative"))
 copy(modal,both(go,any(modal,read("modal"))))
 copy(adverb,both(go,any(adverb,read("adverb"))))
 copy(opening,hello);copy(greeted,any(greeted,hello))
 copy(recentObject,any(both(o,read("complement",P.S),X.SLast),both(inv(o),recentObject)))
 copy(started,any(started,spoken,hello))
 copy(closed,dot);copy(ended,o);copy(stopped,any(stopped,both(o,X.Question)))
 copy(linked,both(inv(dot),any(con,linked)))
 copy(first,any(first,o));copy(second,any(second,both(first,o)));copy(third,any(third,both(second,o)))
 copy(subj,any(con,both(go,any(subj,s,pron))))
 copy(predicate,any(cn,both(go,any(predicate,v))))
 copy(detS,both(go,any(art,detS)));copy(detO,both(go,any(objArt,detO)))
 const miss=(ev:number,align:number)=>both(ev,inv(align))
 const leftMiss=[miss(art,read("article",P.SDet)),miss(pron,any(repeat,X.LinkPronoun))]
 const rightMiss=[miss(objArt,read("determiner",P.ODet))]
 const left:number[]=[],right:number[]=[]
 for(let j=0;j<MAX;j++){
   const sa=read("subject",P.S+j),oa=read("complement",P.O+j)
   const prevS=j?inS[j-1]:inv(prefix),prevO=j?inO[j-1]:inv(prefix)
   left.push(both(sa,prevS,X.SLast+j));right.push(both(oa,prevO,X.OLast+j))
   if(j===MAX-1)break
   const l="subject component "+j,r="complement component "+j
   const e=read(l),f=read(r)
   copy(inS[j],e);copy(inO[j],f)
   leftMiss.push(miss(e,both(read(l,P.S+j),inv(X.SLast+j))))
   rightMiss.push(miss(f,both(read(r,P.O+j),inv(X.OLast+j))))
 }
 leftMiss.push(miss(s,any(...left)));rightMiss.push(miss(normal,any(...right)))
 const mismatchS=any(badS,...leftMiss)
 const mismatchV=any(badV,miss(read("modal"),X.Modal),miss(read("adverb"),X.Adverb),miss(v,any(read("intransitive",P.V),read("predicate",P.V),read("predicate",P.V2),read("predicate",P.V3),read("infinitive",P.Stem))))
 const mismatch=any(disagree,mismatchS,mismatchV,...rightMiss)
 const carryS=both(con,inv(repeat)),carryV=both(cn,inv(sameVerb))
 copy(badS,any(carryS,both(go,mismatchS)));copy(badV,any(carryV,both(go,mismatchV)))
 copy(disagree,any(carryS,carryV,both(go,mismatch)))
 copy(repeat,any(both(inv(o),repeat),both(o,inv(mismatchS))))
 copy(sameVerb,any(both(inv(o),sameVerb),both(o,inv(mismatchV))))
 copy(spent,any(spent,both(o,inv(mismatch),inv(sleeping))))
 m.end.push(1)
 return m
}
