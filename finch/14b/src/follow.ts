import {Kind as K,hash,Work,unpack,project,Meaning} from "./plastic"
import {content,dot,perspective} from "./syntax"
import type {Lexicon} from "./encode"
import {Plan,clean,cap} from "./realize"
import {align,instantiate} from "./construction"

// A response can teach a continuation that requires the previous
// conversational act. The projection keeps it local to that act even
// when the next answer contains the same words in another setting.
const axis=0x7e000000
const questions:Record<string,string>={
 "communicative intent":"apply","hold alternatives":"constraint",
 "explore aim":"next",reflect:"hear","invite detail":"detail",
 "invite reflection":"detail",celebrate:"detail","learned move":"learned"
}
export function request(move:string){
 return Object.hasOwn(questions,move)?questions[move]:undefined
}
export function demonstrate(lex:Lexicon,context:string,input:string,output:string,ask:boolean){
 const pair=align(clean(input).replace(/\b(?:him|her|them)\b/gi,"them"),output,true)
 if(!pair||!/[α-θ]/.test(pair.a))return
 const m:Meaning={...pair,scope:"continuation",v:ask?"ask":"offer"}
 const r=project(lex,m)
 r.push(axis,hash(context),1)
 return r
}
function message(input:string){
 const pieces=clean(input).split(/[.!?]\s+/)
 for(const sentence of pieces){
   const text=sentence.replace(/^(?:to )?(?:my [\w-]+|[A-Z][a-z]+)[,.] +/,"")
     .replace(/^(?:i(?:'d like| want| need| hope) to )?(?:let (?:him|her|them|[A-Z][a-z]+) know|tell (?:him|her|them|[A-Z][a-z]+)|say|explain)(?: that)? /i,"")
     .replace(/^i want (?:him|her|them|[A-Z][a-z]+) to (?:know|understand)(?: that)? /i,"")
     .replace(/^that /i,"").trim()
   if(!text||/^(?:i(?:'m| am) writing|to |my (?:friend|neighbor|colleague|sister|brother)$|please |can you|how |what |would |why |could |yes|no[ ,]|you |let's|help me|write )/i.test(text))continue
   const request=text.match(/^(?:I (?:want|need|hope) to |I'd like to )?(?:ask (?:him|her|them|[A-Z][a-z]+) to|ask to) (.+)$/i)
   if(request)return "Could you "+request[1]+"?"
   const intention=text.match(/^(?:I (?:want|need|hope) to |I'd like to )?(apologi[sz]e|thank (?:him|her|them|you)) (?:for|about) (.+)$/i)
   if(intention)return (/^thank/i.test(intention[1])?"Thank you for ":"I'm sorry for ")+intention[2].replace(/\b(?:his|her|their)\b/gi,"your")+"."
   if(/^(?:I |I'm |I'll |I've |we |we're |my |our |the |there )/i.test(text)&&content(text).length&&text.split(" ").length>=3)return cap(text)+"."
 }
}
export function continueTurn(lex:Lexicon,state:Work,input:string,plans:Plan[]){
 const past=state.focus.experience?.past??[],last=past.at(-1)
 const prior=state.focus.experience?.question
 if(!prior||!last||!input.trim()||/^(?:let's|please|sorry[,.]|no[,.]|thanks|hi\b|hello\b|actually|new topic|forget|never mind|i meant|stop|i don't know|you )/i.test(input))return
 const normalized=clean(input)
 const active=hash(prior)
 for(const r of [...state.blocks].reverse()){
    if(r[1]!==K.Expression)continue
    let projection=0
    for(let i=3;i<r.length;i+=3)if(r[i]===axis&&r[i+1]===active)projection+=r[i+2]
    if(projection*lex.m.dialogue!.transfer<.5)continue
    const m=unpack(lex,r)
    if(m.scope!=="continuation")continue
    const variant=instantiate(m,normalized.replace(/\b(?:him|her|them)\b/gi,"them"))
    if(!variant)continue
    plans.push({text:cap(variant)+(m.v==="ask"?"?":"."),move:"learned continuation",score:18,fact:m})
    break
 }
 if(prior==="apply"){
    const proposal=message(input)
    if(proposal)plans.push({text:"You could say “"+proposal+"”",move:"use intent",score:14})
    return
 }
 if(input.includes("?")||/^(?:what|how|why|when|where|who|yes|because of that)\b/i.test(input)||normalized.split(" ").length<2||normalized.split(" ").length>24)return
 const detail=perspective(normalized.replace(/^(?:(?:mostly|mainly|especially|really)[, ]+)?(?:it's |it is |because |that )?/i,""))
 const constraint=last.user.match(/\b(?:want|need|hope|like|plan) to (.+?)(?:,? (?:but|except|although|though|yet|however) |[.!?]|$)/i)
 if(prior==="constraint"&&constraint){
    plans.push({move:"use constraint",score:12,text:"You'd like to "+perspective(constraint[1])+". Is there a way to do that without the problem of "+detail+"?"})
 }
 if((prior==="hear"||prior==="detail"||prior==="next")&&content(detail).length&&dot(input,last.user)<.9&&!/^(?:I |I'm |I was |you |we |my |it |there )/i.test(normalized)){
    const question=prior==="next"?"What could you try with that?":"How has that affected you?"
    plans.push({move:"use detail",text:"You mentioned “"+normalized+"”. "+question,score:8.8})
 }
}
