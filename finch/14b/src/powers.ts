import type {Lexicon} from "./encode"
import {Model,fold,tokens} from "./types"
import {Kind as K,Work,unpack,hash,join} from "./plastic"
import {content,root,article,dot,perspective} from "./syntax"
import {details,ref,roleId} from "./frame"
import {cap,Plan} from "./realize"

// Partial predicate lexicon. Prefer a recent claim by the speaker to a
// generic function, and a generic function to a guess by association.
const habits=[
"airplane jet helicopter kite bird butterfly bee owl insect|fly",
"frog rabbit kangaroo|jump","bee wasp|sting","eagle falcon hawk|soar","lion tiger|roar","cat kitten|purr","dog puppy|bark",
"fish whale shark dolphin swimmer|swim","turtle snail|hide in its shell","tree flower plant|grow","fruit apple peach|ripen","seed|sprout","spider|spin a web","crow|call","snake|hiss",
"piano guitar violin cello drum flute trumpet organ|make music","singer choir|sing","painter artist|paint","dancer|dance","author poet writer|write","audience|listen",
"waterfall river stream water|flow","boat ship ferry yacht|sail","car truck bus taxi|drive","ocean sea|make waves","oar|move a boat","train|run on rails",
"clock watch|tick","compass|point north","bell phone|ring","candle lamp sun star moon|shine","cloud|rain","wind|blow","rain snow leaf|fall","lightning|flash","thunder|rumble",
"mirror|reflect light","book|tell a story","camera|take pictures","pen pencil|write","eraser|erase","wheel|turn","envelope|carry a message","key|open a lock","door|open","bridge|connect two places","map|show the way",
"fire|burn","ice|melt","stone rock|sink","ball|bounce","wheel bicycle marble|roll","balloon|float","radio|play music","cup bowl bottle|hold water",
"magnet|attract iron","scissors knife|cut","hammer|drive a nail","rope|hold things together","sail|catch the wind","blanket|keep someone warm","radio|pick up a signal"
]
export function compileAbilities(m:Model,id:(w:string)=>number,gloss:Record<number,string[]>){
 const table:Record<number,number[][]>={}
 const put=(k:string,s:string)=>{
    const v=table[hash(k)]??=[]
    if(v.length<3)v.push(tokens(s).map(id))
 }
 for(const item of habits){
   const [terms,act]=item.split("|")
   for(const term of terms.split(" "))put(term,act)
 }
 for(const [key,words] of Object.entries(gloss)){
   const c=m.concepts[Number(key)]
   const text=words.join(" ")
   const verb=text.match(/\b(?:used|designed|intended|made|able) to ([a-z-]+(?: [a-z-]+){0,6})$/i)
   if(!verb||/\b(?:which|that|with|because|your|who|to|in order)\b|(?: by| in| on| for| an?| the| or| of| as| at| and)$/i.test(verb[1]))continue
   for(const n of c.names)if(m.senses[n]?.[0]===Number(key)&&m.nouns[n].words.length===1)put(fold(m.words[m.nouns[n].words[0]]),fold(verb[1]))
 }
 return table
}
export function ability(lex:Lexicon,state:Work,key:string){
 let name=key
 const seen=new Set<string>()
 for(let depth=0;depth<4&&!seen.has(name);depth++){
   seen.add(name)
   let parent=""
   for(let j=state.blocks.length-1;j>=0;j--){
      const b=state.blocks[j]
      if(b[1]!==K.Action&&b[1]!==K.Category&&b[1]!==K.Property)continue
      const f=unpack(lex,b)
      if(roleId(f.a)!==name)continue
      if(f.kind===K.Action&&f.extra==="can"&&f.v&&!/^(?:be|do|have)$/.test(f.v)&&tokens(f.b).length<=6)return (f.v+" "+f.b).trim()
      if(f.kind===K.Category){
         const m=f.b.match(/\b(?:that|which|who) can ([a-z -]+)$/i)
         if(m)return m[1]
         if(!parent)parent=roleId(f.b.split(/\s+(?:that|which|who) /i)[0])
      }
   }
   const ids=lex.m.powers?.[hash(name)]?.[0]
   if(ids)return join(ids.map(k=>lex.m.words[k]))
   if(!parent)break
   name=parent
 }
 return ""
}
export function powers(lex:Lexicon,state:Work,s:string,plans:Plan[]){
 const simple=s.trim().replace(/[.!?]+$/,"")
 const request=simple.match(/^(?:what (?:can|could) (?:an? |the |my )?([a-z-]+)(?: do)?|what (?:is|are) (?:an? |the )?([a-z-]+) (?:good|used) for)$/i)
 const test=simple.match(/^(?:can|could) (?:an? |the )?([a-z-]+) ([a-z '-]+)$/i)
 const key=request?.[1]??request?.[2]??test?.[1]
 if(key&&!/^(?:i|we|he|she|it|you|they|someone|anyone|people|one)$/i.test(key)){
    const skill=ability(lex,state,root(key))
    if(skill){
       const known=article(root(key))+" can "+skill+"."
       const fits=test&&root(test[2].split(" ")[0])===root(skill.split(" ")[0])
       if(request||fits)plans.push({move:"answer capability",score:17,text:(fits?"Yes. ":"")+cap(known)})
       else if(test&&test[2].split(" ").length<3)plans.push({move:"unknown capability",score:8.4,text:"I know "+known+" I'm not sure about that."})
    }
 }
 const choice=s.match(/\b(?:which|who)(?: (?:of (?:those|them)|one|of the two))? (?:could|can) ([\w'-]+)/i)
 const pair=details(lex,s)
 if(choice){
    const options=pair.length>=2?pair:details(lex,state.focus.experience?.past.at(-1)?.user??"")
    const matches=options.filter(t=>root(ability(lex,state,t.head).split(" ")[0])===root(choice[1]))
    if(matches.length>0){
       const reply=matches.map(t=>ref(t.entity)).join(" and ")+" can "+choice[1]+"."
       plans.push({move:"answer ability",score:21,text:reply})
    }
 }
 if(/\b(?:in common|alike|how are|connection|what do|what links|relate|similar|could .* together|combine)\b/i.test(s)&&pair.length>=2){
    const a=pair[0],b=pair.at(-1)!
    const x=ability(lex,state,a.head),y=ability(lex,state,b.head)
    if(x&&y&&a.head!==b.head){
        const surface=x===y?"Both can "+x+".":cap(article(a.surface))+" can "+x+", while "+article(b.surface)+" can "+y+"."
        plans.push({move:"compare abilities",score:x===y?15:8.8,text:surface})
    }
 }
}
