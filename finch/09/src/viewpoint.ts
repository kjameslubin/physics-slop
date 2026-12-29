import {Focus,Meaning,Kind as K,Binding} from "./plastic"
import {cap,clean,Plan} from "./realize"
import {key,clause,perspective,bare,render,resolve,namedSubject,root,content} from "./syntax"
import {fold} from "./types"

// Embed a claim under a source. Observations and third-party reports
// remain distinct from propositions in the shared scene.
const person=(s:string,f:Focus)=>/^(?:i|we|me|us)$/i.test(s)?"you":resolve(s,f)
const asView=(speaker:string,m:Meaning,source:string):Meaning=>({
 kind:K.View,a:speaker,v:m.v,b:m.b,scope:m.a,extra:String(m.kind),why:source
})
function inside(x:Meaning):Meaning{
 return {kind:Number(x.extra),a:x.scope!,v:x.v,b:x.b}
}
const eligible=(p:Meaning)=>[K.Location,K.Property,K.Category,K.Exclusion,K.Action].includes(p.kind)
export function attribute(text:string,f:Focus,links:Binding[]):Meaning|undefined{
 if(text.includes("?"))return
 const s=clean(text).replace(/^(?:now|but|then|later|actually|instead|in fact)[, ]+/i,"")
 const m=s.match(/^(.+?) (?:still |now |mistakenly |incorrectly |really )?(believes?|thinks?|thought|believed|said|says?|assumes?|assumed|expects?|expected|knows?|knew|hears?|heard|learned|learns?|noticed|notices?|saw|sees?|realizes?|realized|remembers?|was told) (?:that )?(.+)$/i)
 const report=s.match(/^(.+?) (?:tells?|told|informs?|informed|reminds?|reminded) (.+?) that (.+)$/i)
 const label=s.match(/^(.+?)'s (?:belief|idea|impression|claim) (?:is|was) (?:that )?(.+)$/i)
 const viewer=report?.[2]??m?.[1]??label?.[1]
 if(!viewer||viewer.split(" ").length>4||/\b(?:if|what|why|will|how|would|can|when|who|does|should|do|has|is|and)\b/i.test(viewer))return
 const speaker=person(viewer,f)
 const target=report?.[3]??m?.[3]??label?.[2]??""
 const mode=report?"heard from "+person(report[1],f):m?root(m[2]):"think"
 if(/^(?:see|notice)$/.test(mode)&&/^(?:it|that|the (?:move|change|update|news|result))$/i.test(target)){
    const last=links.find(t=>t.kind===K.Location&&t.index>=(f.start??0))
    if(last)return asView(speaker,last,"see")
 }
 const p=clause(target.replace(/ (?:really|actually|still|now) /i," "),f)
 if(!p||!eligible(p)||!p.b||/^(?:that|it|there)$/i.test(p.a))return
 return asView(speaker,p,mode)
}
export function observation(action:Meaning,effect:Meaning){
 if(!action.a||/^(?:it|they|he|she)$/i.test(action.a))return
 return asView(action.a,effect,"act")
}
export function viewpoints(q:string,f:Focus,old:Focus,links:Binding[]){
 const out:Plan[]=[]
 const views=links.filter(t=>t.kind===K.View&&t.scope)
 const add=(text:string,move:string,p?:Meaning)=>out.push({text,move,score:25,fact:p})
 const where=q.match(/^where (?:does|did|do|would|will|might|should|could) (.+?) (?:think|believe|assume|expect|say|remember|know|imagine) (?:that )?(.+?)(?: is| was| to be| will be| would be)?$/i)
 const search=q.match(/^where (?:does|did|do|would|will|might|should|could) (.+?) (?:probably |likely |first )?(?:look|search|check|try)(?: for (.+?))?(?: first| initially| next| to start)?$/i)
 const what=q.match(/^what (?:does|did|do|would|will|might) (.+?) (?:think|believe|assume|expect|remember|say|know)(?: about (.+))?$/i)
 const comparison=q.match(/^(?:why (?:do|did) (?:they|.+? and .+?) disagree|who (?:is|was) (?:right|wrong|correct|mistaken)|what (?:is|was) (?:wrong|different) (?:with|about) (.+?)(?:'s belief| idea)?)$/i)
 const ask=where??search??what
 const who=ask?person(ask[1],f):undefined
 const topic=ask?.[2]?key(resolve(ask[2],f)):""
 const p=views.find(x=>(!who||key(x.a)===key(who))&&(!topic||key(x.scope!)===topic)&&(!(where||search)||Number(x.extra)===K.Location))
 if(!p&&ask&&who&&who!=="you"){
    const relevant=links.find(l=>l.index>=(f.start??0)&&l.kind===K.Action&&key(l.a)===key(who)&&!/(?:never|n't|not)/.test(l.extra??""))
    const reason=relevant?"I know "+render(relevant)+". ":""
    const verb=search?"where "+namedSubject(who)+" will look":where?"where "+namedSubject(who)+" thinks "+perspective(where[2])+" is":"what "+namedSubject(who)+" "+(q.match(/\b(expect|think|believe|know|remember|assume|say)\b/i)?.[1]??"think")+"s"
    if(!what||!links.some(x=>x.kind===K.Action&&key(x.a)===key(who)&&content(q).includes(x.v)))add(reason+"I don't know "+verb+". What information does "+namedSubject(who)+" have?","missing perspective")
    return out
 }
 if(!p||!ask&&!comparison)return out
 const state=inside(p),speaker=namedSubject(p.a)
 const real=links.find(z=>z.kind===state.kind&&key(z.a)===key(state.a)&&z.scope!=="inferred")
 const same=(peer:Meaning)=>peer.v===state.v&&key(peer.b)===key(state.b)
 const differs=real&&!same(real)
 if(ask){
    const evidence=p.why==="act"?"that's where "+speaker+" put "+perspective(namedSubject(state.a)):p.why==="see"?speaker+" saw "+render(state):render(p)
    const line=search?cap(speaker)+" might look "+p.v+" "+perspective(p.b)+" first":cap(render(p))
    add(line+(differs?". "+cap(render(real!))+".":"."),"perspective",{...state,why:evidence})
    f.who=p.a
 }else if(comparison){
    const other=views.find(x=>key(x.a)!==key(p.a)&&key(x.scope!)===key(p.scope!)&&x.extra===p.extra&&!same(inside(x)))
    if(other&&/^why/i.test(q))add(cap(render(p))+", but "+render(other),"compare sources",p)
    else if(real&&differs)add(cap(render(p))+", but "+render(real),"check statement",p)
 }
 return out
}
