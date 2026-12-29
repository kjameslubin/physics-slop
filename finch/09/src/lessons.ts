import {Binding,Kind as K,Meaning} from "./plastic"
import {cap,clean,Plan} from "./realize"
import {clause,content,root,perspective} from "./syntax"
import {fold} from "./types"
import {joinPremises} from "./relations"

// An explicit explanation can mark which of several observed statements is a
// consequence. The rule uses the repeated arguments, not the example names.
export function inductionFromDiscussion(s:string,past:Binding[]){
 const m=clean(s).match(/^(?:(?:and |but )?(?:so|therefore|hence|thus|as a result|this means|that means|which means|it follows that|we can conclude|that implies|that puts|this puts)[,: ]+)(?:that )?(.+?)(?: too| as well| also)?$/i)
 if(!m)return
 const goal=clause(/puts /i.test(s)?m[1].replace(/ (in|on|under|inside|at|near|behind|above|beside) /i," is $1 "):m[1],{})
 if(!goal?.b)return
 const candidates=past.filter(t=>[K.Location,K.Action,K.Category,K.Property].includes(t.kind)&&!!t.b).slice(0,8)
 for(const [i,a] of candidates.entries())for(const b of candidates.slice(i+1)){
   const r=joinPremises([b,a],goal,true)
   if(r)return r
 }
}
const quote=(s:string)=>clean(s.trim().replace(/^['"“‘]|['"”’]$/g,""))
export function styleLesson(input:string,prior?:string):Meaning|undefined{
 const s=clean(input)
 let m=s.match(/^(?:in english,? )?(?:the )?(plural|past tense|singular|present tense) (?:form )?of (.+?) is (.+)$/i)
 if(m&&m[2].split(" ").length<4&&m[3].split(" ").length<4)return {kind:K.Form,a:quote(m[2]),v:fold(m[1]),b:quote(m[3])}
 m=s.match(/(?:^| )(?:(?:an? |the )?(?:(?:short|good|polite|better|best|simple) )?(?:(?:short|good|polite|better|best|simple) )?(?:answer|reply|response)(?: to)? (?:an? )?['"]?(why|when|what|how|where|who)['"]?(?: question)? (?:should )?(?:starts?|begins?) with|(?:for|when answering) (?:an? )?(why|when|what|how|where|who)(?: question)?,? (?:please )?(?:start|begin)(?: your answer)? with) (.+)$/i)
 if(m&&m[3].split(" ").length<=5)return {kind:K.Form,a:fold(m[1]??m[2]),v:"start",b:quote(m[3])}
 m=s.match(/(?:we (?:usually |normally )?say|you (?:can|should) say|say) ["'“‘](.+?)["'”’] (?:without|instead of using) (?:the (?:word|article) )?["'“‘]?(\w+)["'”’]?$/i)
 if(m){
    const head=content(m[1])[0]
    if(head)return {kind:K.Form,a:head,v:"omit",b:m[2]}
 }
 m=s.match(/^(?:please )?(?:say|use|try|write) ["'“‘](.+?)["'”’] (?:instead of|rather than|not) ["'“‘](.+?)["'”’]$/i)
 if(m&&m[2].split(" ").length<6)return {kind:K.Form,a:quote(m[2]),v:"replace",b:quote(m[1])}
 if(prior){
   const correction=s.match(/^(?:in english[, ]+)?(?:it's|it is|we say|we use) ['"“‘](.+?)['"”’],? (?:not|instead of) ['"“‘](.+?)['"”’]$/i)
   if(correction&&fold(prior).includes(fold(correction[2])))return {kind:K.Form,a:correction[2],v:"replace",b:correction[1]}
   const x=s.match(/^(?:please )?(?:don'?t|do not|stop) (?:say|saying|use|using|write|writing) ["'“‘](.*?)["'”’][,;.]? (?:use|write|say|try) ["'“‘](.*?)["'”’]/i)
   if(x&&fold(prior).includes(fold(x[1])))return {kind:K.Form,a:x[1],v:"replace",b:x[2]}
 }
}
export function showForm(p:Meaning){
 if(p.v==="omit")return "I'll leave out “"+p.b+"” before “"+p.a+"”"
 if(p.v==="start")return "I'll try starting my answers to “"+p.a+"” questions with “"+p.b+"”"
 if(p.v==="replace")return "I'll say “"+p.b+"” in place of “"+p.a+"”"
 return "The "+p.v+" of "+p.a+" is "+p.b
}
function escape(s:string){return s.replace(/[.*+?^$()|[\]\\]/g,"\\$&")}
export function style(q:string,plans:Plan[],rows:Binding[]){
 const forms=rows.filter(p=>p.kind===K.Form)
 for(const p of forms)if(fold(q).includes(p.v)&&fold(q).includes(fold(p.a))&&/^(?:what|which|how)/i.test(q))plans.push({text:showForm(p),score:15,move:"inflection",fact:p})
 for(const item of plans){
   if(item.move.startsWith("learn")||item.move==="inflection")continue
   let used=false
   for(const p of forms){
     if(p.v==="start"&&!used&&fold(q).startsWith(fold(p.a)+" ")&&item.fact?.why&&item.text.includes(" because ")){
       item.text=cap(p.b)+" "+perspective(item.fact.why)
       used=true
     }else if(p.v==="omit"){
       item.text=item.text.replace(new RegExp("\\b"+escape(p.b)+" (?="+escape(p.a)+"\\b)","gi"),"")
     }else if(p.v==="replace"){
       item.text=item.text.replace(new RegExp("\\b"+escape(p.a)+"\\b","gi"),()=>p.b)
     }else if(p.v==="plural"&&fold(q).split(" ").includes(fold(p.b))){
       item.text=item.text.replace(new RegExp("^(?:an? |the )?(?:"+escape(p.a)+"|"+escape(p.b)+") (is|was|has|does|[a-z]+)\\b","i"),(_,w:string)=>{
          const v=fold(w),verb=v==="is"?"are":v==="was"?"were":v==="has"?"have":v.endsWith("s")?root(v):v
          return cap(p.b)+" "+verb
       })
     }
   }
 }
}
