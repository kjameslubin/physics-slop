import {Binding,Kind as K,Work,Meaning,hash,project,unpack,Sparse} from "./plastic"
import type {Lexicon} from "./encode"
import {cap,clean,Plan} from "./realize"
import {bare,clause,content,key,root,render,perspective} from "./syntax"
import {fold} from "./types"
import {lexicalBreadth} from "./grounding"

// A demonstration couples a pair of events to an outcome. Six potential
// equalities define how the four argument slots are related. No particular
// outcome, pair of verbs or argument identity is supplied here.
const schema=0x7f400000
const relation=0x7f410000
const select=0x7f800000
const positions=[[0,1],[2,3],[0,2],[1,3],[0,3],[1,2]]
const pairs=["α","β","γ","δ"]
type Situation={actors:string[],verbs:string[],tie:boolean[],facts:Meaning[],surface:string}
type Example={s:Situation,label:string,negative:boolean,actor?:number}
type Choice={row:Sparse,demo:Meaning,fit:number,negative:boolean}
const normalize=(s:string)=>clean(s).replace(/^(?:(?:no|yes|right|wrong|actually|so|instead|correct|sorry|well|for example|imagine|suppose|in this case|then|now)[,!.: ]+)+/i,"")
const modal=/^(?:what|who|why|when|which|how|where|will|could|would|can|do|does|is|are|was|did|if|give|please|try|ask|tell|explain|write|remember)\b/i
const split=(s:string)=>s.split(/(?:[.!?;]\s+|,\s+(?:but|and|so|then)\s+|\s+(?:but|and then|and)\s+(?=[A-Z][a-z]+ |she |he |they |it ))/).map(normalize).filter(Boolean)
const valid=(s:string)=>s.length>0&&s.split(" ").length<9&&!/\b(?:who|or|how|so|not|might|never|maybe|wish|could|like|don't|to do)\b/i.test(s)
const negative=(m:Meaning)=>/never|not|n't/i.test(m.extra??"")||m.kind===K.Exclusion
const rel=(m:Meaning)=>m.kind===K.Action?(negative(m)?"!":"")+m.v:m.kind===K.Location?m.v:"="
function scene(a:Meaning,b:Meaning):Situation|undefined{
 if(![K.Action,K.Location].includes(a.kind)||![K.Action,K.Location].includes(b.kind))return
 const actors=[a.a,bare(a.b),b.a,bare(b.b)]
 if(!actors.every(valid))return
 const identity=actors.map(key)
 const tie=positions.map(([i,j])=>identity[i]===identity[j])
 const verbs=[rel(a),rel(b)]
 if(verbs.some(t=>/^(?:say|want to|think|mean|ask|know|do|wonder|call|would|should|could|seem|tell|learn|guess that|be)$/.test(t)))return
 if(tie[2]&&tie[3]&&verbs[0]===verbs[1])return
 const distinct=[...new Set(identity)]
 const roles=identity.map(x=>pairs[distinct.indexOf(x)])
 const surface=roles[0]+" "+verbs[0]+" "+roles[1]+" · "+roles[2]+" "+verbs[1]+" "+roles[3]
 return {actors,tie,verbs,facts:[a,b],surface}
}
function events(ss:string[]){
 const out:Meaning[]=[]
 for(const s of ss){
   if(modal.test(s))continue
   const first=out.at(-1)
   const x=clause(s,{who:first?.a,topic:first?.b})
   if(x&&(x.kind===K.Action||x.kind===K.Location)&&x.b)out.push(x)
 }
 return out
}
function makeScene(state:Work,parts:string[]){
 const prev=state.focus.experience?.past??[]
 const nearby=prev.slice(-2).flatMap(e=>split(e.user)).slice(-5)
 const local=events(parts)
 const supplied=local.length>=2?local:events(nearby.concat(parts))
 if(supplied.length<2)return
 return scene(supplied.at(-2)!,supplied.at(-1)!)
}
function example(input:string,state:Work):Example|undefined{
 const parts=split(input)
 let end=parts.pop()
 if(!end||modal.test(end)||input.endsWith("?"))return
 end=end.replace(/^(?:which |this |and )?(?:is )?(?:why |means )(?:that )?/i,"").replace(/ (?:because|since) .+$/i,"")
 const y=end.match(/^(?:we (?:call|say)|i (?:call|say)|let's call|you can call|people call|i'd call|they call) (?:this|it|that|the result|this situation|that situation|this pattern) (?:an? |the )?(.+)$/i)||
   end.match(/^(?:(?:this|that|it)(?:'s| is| was| would be| means| shows| counts as| makes it| is called)|the (?:answer|result|outcome|name|word|label) is|this is called|that's called) (.+)$/i)
 const prev=state.focus.experience?.past.at(-1)
 const priorQuestion=prev&&/\?/.test(prev.user)
 const prop=end.match(/^([A-Za-z'-]+) (?:is|was|feels?|felt|seems?|becomes?|became) (.+)$/i)
 if(!y&&(!prop||!priorQuestion&&!/\bbecause\b/i.test(input)))return
 const label=(y?y[1]:prop![2]).replace(/^(?:called|an? (?:case|example) of) /i,"").replace(/["“”]/g,"")
 if(/^(?:right|wrong|correct|good|yes|okay|exactly|true|false|very|what|it|our|your|my|why|something|time|that|just|how|me|there|in|on|at|about|because|sorry|only|just|also|when|more|better|going|under|over|with|so|what's|i)\b/i.test(label)||!label||label.split(" ").length>4)return
 const s=makeScene(state,parts)
 if(!s||(!parts.length&&!priorQuestion))return
 const actor=!y&&prop?s.actors.findIndex(x=>key(x)===key(prop[1])):-1
 if(!y&&actor<0)return
 const neg=/^(?:no|not|never) /i.test(label)
 const name=bare(label.replace(/^(?:no|not|never) /i,""))
 if(!content(name).length||s.actors.some(x=>key(x)===key(name)))return
 return {s,label:name,negative:neg,actor:actor<0?undefined:actor}
}
function encode(lex:Lexicon,p:Example){
 const m:Meaning={kind:K.Comparison,a:p.s.surface,v:p.negative?"excludes":"suggests",b:p.label,extra:p.s.verbs.join(" ∣ "),scope:p.actor===undefined?"case":String(p.actor)}
 const row=project(lex,m)
 for(const [i,v] of p.s.verbs.entries())row.push(relation+i,hash(v),1)
 for(const [i,tie] of p.s.tie.entries())row.push(schema+i,hash(key(p.label)),tie?1:-1)
 row.push(select,hash(key(p.label)),p.negative?-1:1)
 return {m,row}
}
function match(lex:Lexicon,m:Meaning,r:Sparse,x:Situation):Choice|undefined{
 const verbs=m.extra?.split(" ∣ ")
 if(!verbs||verbs.length!==2)return
 let strength=0,shape=0,direction=0
 for(let i=3;i<r.length;i+=3){
   const index=r[i],col=r[i+1],v=r[i+2]
   if(index===select&&col===hash(key(m.b)))direction=v
   const slot=index-relation
   if(slot===0||slot===1){
      const prob=col===hash(x.verbs[slot])?1:!x.verbs[slot].includes("!")&&!verbs[slot].includes("!")?lexicalBreadth(lex,x.verbs[slot],verbs[slot]):0
      strength+=v*prob
   }
   if(index>=schema&&index<schema+positions.length&&col===hash(key(m.b)))shape+=v*(x.tie[index-schema]?1:-1)
 }
 if(!direction||strength<1.72)return
 const fit=lex.m.dialogue!.structure*(strength+.2*shape)
 return {row:r,demo:m,fit,negative:direction<0}
}
function contrast(x:Situation){
 const [a,b,c,d]=x.actors
 if(x.tie[2]){
   if(x.tie[3])return "The same item, "+b+", appears in both actions by "+a+"."
   return "The first action involves "+b+", but the second involves "+d+"."
 }
 if(x.tie[4]&&x.tie[5])return "They switch roles. "+cap(render(x.facts[0]))+", then "+render(x.facts[1])+"."
 if(x.tie[5])return "The second action starts with "+c+" and leads to "+d+" instead of back to "+a+"."
 if(x.tie[3])return a+" and "+c+" act on the same thing, "+b+"."
 return "The two actions have different participants."
}
function description(x:Situation){
 const [a,b]=x.facts
 return render(a)+" and "+render(b)
}
const quoted=(s:string)=>"“"+s+"”"
function nameOf(q:string){
 const tag=q.match(/^(?:(?:does|would|do|could) (?:it|that|this) (?:count as|make|show|qualify as|mean|give us)|(?:is|was|would|could|does|will|do|did) (?:it|that|this|the result|\w+) (?:be |feel |count as |an? (?:example|instance|case) of )?)(.+)$/i)
 return tag?bare(tag[1].trim()):undefined
}
export function comparative(lex:Lexicon,state:Work,input:string):{plan:Plan,update?:Sparse}|undefined{
 if(!lex.m.dialogue!.structure)return
 const teach=example(input,state)
 if(teach){
   const {m,row}=encode(lex,teach)
   const context=teach.actor===undefined?quoted(teach.label):perspective(teach.s.actors[teach.actor])+" feeling "+teach.label
   const text="I'll take that as "+(teach.negative?"a counterexample to ":"an example of ")+context+". "+cap(description(teach.s))+"."
   return {plan:{text,move:"compare situations",score:22,fact:m},update:row}
 }
 if(!input.includes("?"))return
 const parts=split(input),q=parts.pop()??""
 const request=nameOf(q)
 const open=/^(?:how (?:would|does|did|will|might|is) \w+ (?:feel|feeling)|what (?:would (?:we|you) call|do (?:we|you) call|is (?:this|that|the result)|happens?|does (?:this|that) mean)|which (?:case|one|label|word)|what's (?:the|this|that))\b/i.test(q)
 if(!request&&!open)return
 const s=makeScene(state,parts)
 if(!s)return
 const choices:Choice[]=[]
 for(let i=state.blocks.length-1;i>=0;i--){
   const row=state.blocks[i]
   if(row[1]!==K.Comparison)continue
   const m=unpack(lex,row)
   if(m.scope!=="case"&&!content(q).includes(root(s.actors[Number(m.scope)]??""))&&!/\b(?:she|he|they)\b/i.test(q))continue
   const result=match(lex,m,row,s)
   if(result)choices.push(result)
 }
 const fit=choices.filter(c=>c.fit>=2.9)
 const requested=request&&choices.find(c=>key(c.demo.b)===key(request))
 if(request&&!requested)return
 const main=fit.find(c=>request?key(c.demo.b)===key(request):!c.negative)
 const counter=fit.find(c=>!c.negative&&key(c.demo.b)!==key(main?.demo.b??request??""))
 if(!main&&(!requested||!counter)){
    if(requested&&requested.fit>=2.05&&requested.fit<2.9)return {plan:{text:"I'm not sure that fits "+quoted(requested.demo.b)+". "+contrast(s)+" Does that difference matter?",move:"near match",score:20}}
    return
 }
 const fix=main??counter!
 const why=description(s)
 const label=fix.demo.b
 const proposed=fix.demo.scope==="case"?quoted(label):perspective(s.actors[Number(fix.demo.scope)])+" would feel "+label
 const conflicting=fit.some(c=>key(c.demo.b)===key(label)&&c.negative!==fix.negative)
 if(conflicting||!request&&counter)return {plan:{move:"question a contrast",score:22,text:"I have conflicting examples for "+quoted(label)+". What detail distinguishes them?"}}
 const message=!main?"That looks closer to "+quoted(label)+" than "+quoted(request!)+".":fix.negative?"I'd rule out "+quoted(label)+".":fix.demo.scope==="case"?"I'd call that "+proposed+".":"I think "+proposed+"."
 return {plan:{text:message+" "+cap(why)+".",score:24,move:"learned comparison",basis:contrast(s),fact:{...fix.demo,why}}}
}
