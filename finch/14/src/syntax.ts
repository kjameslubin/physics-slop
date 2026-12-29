import {tokens,fold} from "./types"
import {Meaning,Kind as K,Focus} from "./plastic"
import {clean,cap} from "./realize"

const irregular:Record<string,string>={lent:"lend",shown:"show",sought:"seek",dug:"dig",laid:"lay",hung:"hang",slid:"slide",tied:"tie",set:"set",fed:"feed",drawn:"draw",built:"build",wound:"wind",taught:"teach",won:"win",sat:"sit",stood:"stand",fell:"fall",heard:"hear",knew:"know",sold:"sell",drew:"draw",drove:"drive",broke:"break",spoke:"speak",became:"become",held:"hold",bent:"bend",threw:"throw",hid:"hide",paid:"pay",readied:"ready",sentenced:"sentence",cut:"cut",shook:"shake",carried:"carry",led:"lead",put:"put",went:"go",did:"do",made:"make",had:"have",has:"have",gave:"give",given:"give",took:"take",saw:"see",seen:"see",wore:"wear",got:"get",left:"leave",sent:"send",bought:"buy",read:"read",ate:"eat",felt:"feel",said:"say",kept:"keep",met:"meet",wrote:"write",told:"tell",came:"come",slept:"sleep",ran:"run",flew:"fly",sang:"sing",found:"find",thought:"think",brought:"bring",caught:"catch",chose:"choose",drank:"drink",lost:"lose",grew:"grow",children:"child",men:"man",women:"woman",mice:"mouse",geese:"goose",feet:"foot",leaves:"leaf",people:"person"}
const restore=new Set("place relocate smooth weigh decide require prepare stage scare cause solve arrive dissolve confuse surprise encourage invite hope receive inspire hike make take give leave love like lose use change move live arrive choose close save write ride come have bake drive name create care share dance taste receive chase invite store wave hide smile hope growl shine".split(" "))
export function root(v:string){
 const s=fold(v)
 if(Object.hasOwn(irregular,s))return irregular[s]
 if(s.length<4||/^(this|does|his|hers|ours|was|has|news|because|yes|always|nervous|anxious|serious|curious|dangerous|morning|thing|evening|spring|during|nothing|bring|swing|string|king|ring|sting|ceiling|wing|wedding|darling|offspring|meaning|something|glass|class|grass|miss|across|species|means|boss|status|series|lens|plus|us|is|as|its|dress|bus|less)$/.test(s))return s==="does"?"do":s
 if(/(ies|ied)$/.test(s))return s.slice(0,-3)+"y"
 if(/(sh|ch|ss|x|z|o)es$/.test(s))return s.slice(0,-2)
 if(/(ing|ed)$/.test(s)&&s.length>4){
   const r=s.replace(/(ing|ed)$/,"").replace(/([b-dgmnprt])\1$/,"$1")
   return restore.has(r+"e")?r+"e":r
 }
 return /[^s]s$/.test(s)?s.slice(0,-1):s
}
export const third=(s:string)=>s==="have"?"has":s==="be"?"is":/[^aeiou]y$/.test(s)?s.slice(0,-1)+"ies":/(sh|ch|s|x|z|o)$/.test(s)?s+"es":s+"s"
export const bare=(s:string)=>clean(s).replace(/^(?:(?:this|that|an?|the|some|any|these|those|ordinary|another|every|all|each)\s+)+/i,"")
export const key=(s:string)=>fold(bare(s)).split(" ").map(root).join(" ")
export const article=(s:string)=>/^(a |an |the |mice$|children$|people$|men$|women$|feet$|geese$|my |your |their |his |her |our |some |two |three |four |five |both |several |i |you |[A-Z])/.test(s)||/[^s]s$/i.test(s)&&!/^(lens|bus|gas|[^ ]+us)$/i.test(s)?s:(/^(?:honest|hour|honor)|^[aeiou]/i.test(s)&&!/^u(?:se|ni|su|til|ser)/i.test(s)?"an ":"a ")+s
export const named=(s:string)=>/^[A-Z][a-z]*$/.test(s)&&!/^I$/.test(s)
export const perspective=(s:string)=>s.replace(/\b(I am|I'm|I was|we were|I'll|I've|I'd|we're|we'd|we'll|we've|myself|I|me|my|mine|we are|we|us|our)\b/gi,x=>({"i am":"you are","i'm":"you're","i was":"you were","we were":"you were","i'll":"you'll","i've":"you've","i'd":"you'd","we're":"you're","we'd":"you'd","we'll":"you'll","we've":"you've",myself:"yourself",i:"you",me:"you",my:"your",mine:"yours",we:"you","we are":"you are",us:"you",our:"your"} as Record<string,string>)[fold(x)])
export const namedSubject=(s:string)=>/^my /i.test(s)?perspective(s):named(s)||/^(I|you|they|we|he|she|it|the |a |an |our |her |his |your )/i.test(s)?perspective(s):article(s)
const common=new Set("be a an the that these those this by my me your your we you our myself him her she he i it its them his they of on in at to for because but as so and or with from how where why who what which can could would should shall has had have is was were am are do did does tell about please just know named then now actually someone something also there here yes no really one kind thing".split(" ").map(root))
export const content=(s:string)=>tokens(fold(s)).filter(x=>/^\p{L}/u.test(x)).map(root).filter(s=>!common.has(s))
export function dot(a:string,b:string){
 const x=new Set(content(a)),y=new Set(content(b))
 return [...x].filter(k=>y.has(k)).length/Math.sqrt(Math.max(1,x.size*y.size))
}
export function resolve(t:string,f:Focus){
 const x=bare(t)
 return /^(it|they|that|this|one|those|these|them|its|that one)$/i.test(x)?f.topic||x:/^(he|she|her|him)$/i.test(x)?f.who||f.topic||x:x
}
// A capitalized modal may instead name the subject of a finite clause.
export const namedModal=(text:string)=>/^(?:Will|May|Can) [a-z'-]+(?:s|ed) (?:[A-Z]|an? |the )/.test(text)
export function clause(text:string,f:Focus):Meaning|undefined{
 if(namedModal(clean(text))){
   const event=clause(clean(text).replace(/^\w+ /,"Actor "),f)
   if(event)return {...event,a:clean(text).split(" ")[0]}
 }
 const s=clean(text).replace(/ (?:usually|often|sometimes|always|generally|really|also|normally) (?=[a-z]+s?\b)/i," ").replace(/\b(is|are|was|were) no longer /i,"$1 not ").replace(/\bno longer (?=[a-z])/i,"does not ").replace(/^([Ss]he|[Hh]e|[Ii]t|[Tt]hat|[Tt]here)'s /,"$1 is ").replace(/^(?:I'm|i'm) /,"I am ").replace(/^(?:well|so|actually|of course|no|yes|remember(?: that)?|in fact|also|for example|in other words|I mean|I meant|by the way|please remember(?: that)?)[, ]+/i,"").trim()
 const designate=s.match(/^(?:[Ll]et's|[Ww]e could|[Ll]et us|[Ii](?:'ll| will)) (?:call|name) ((?:the|our|my|this) [\w'-]+) ([A-Z][\w'-]+)$/)
 if(designate)return {kind:K.Name,a:designate[1].replace(/^(?:our|this) /,"the "),v:"is",b:designate[2]}
 if(!s||/^(?:that(?:\x27s| is) (?:all|it|right|correct|great|enough|nice|interesting|good)|I\x27d |we\x27d |I\x27ve |we\x27ve |you\x27re |[Gg]ot it|exactly|no problem|let(?:\x27s| us)|the answer|yes,? that|good (?:morning|night)|you (?:could|can|were|did|said|should|got)|I(?: want| would like) to teach)\b/i.test(s)||/^(in |as |here|from |on |during |even |with |once |after |before |today|yesterday|sorry|later|back |how about|anyway|my question|that was|here\'s|look |try |instead |so )/i.test(s)||/^(what|where|why|when|how|who|which|please|are|do|did|does|is|was|were|have|can|could|would|will|tell|give|explain|if|try|show|let|thank|imagine|name|write)\b/i.test(s))return
 const introduction=s.match(/^(?:I am) ([A-Z][a-z'-]+)$/)
 if(introduction)return {kind:K.Name,a:"you",v:"are",b:introduction[1]}
 const possession=s.match(/^my ([a-z -]+?)(?:'s name is| is (?:named|called)| goes by) ([a-z'-]+)$/i)??s.match(/^I (?:own|have|adopted|got|met) (?:a|an|the) (.+?) (?:named|called) ([a-z'-]+)$/i)
 if(possession)return {kind:K.Name,a:"my "+possession[1],v:"is",b:possession[2]}
 const reason=s.match(/^(.+?)\s+(?:because|since)\s+(.+)$/i)
 if(reason){
   const event=clause(reason[1],f)
   if(event)return {...event,why:clean(reason[2])}
 }
 let m=s.match(/^(?:I(?:'m| am) called|my name is|call me)\s+([\p{L} '-]+)$/iu)
 if(m)return {kind:K.Name,a:"you",v:"are",b:m[1]}
 const inverted=s.match(/^(.+?) (?:is|was) my favou?rite (.+)$/i)
 if(inverted&&inverted[1].split(" ").length<6)return {kind:K.Preference,a:"you",v:key(inverted[2].replace(/^kind of /i,"")),b:inverted[1]}
 m=s.match(/^(?:my|our|my new) favou?rite (.+?) (?:is|was|would be|has changed to) (?:now )?(.+)$/i)
 if(m)return {kind:K.Preference,a:"you",v:key(m[1].replace(/^kind of /i,"")),b:m[2]}
 m=s.match(/^(.+?) (?:kept|keeps?|prevented|prevents?|stopped|stops?) (.+?) from ([\w'-]+ing\b.*)$/i)
 if(m)return {kind:K.Prevention,a:m[1],v:"prevent",b:m[2],extra:m[3]}
 m=s.replace(/\b(is|are|was|were) (?:now |currently |still )?/i,"$1 ").match(/^(.+?) (?:is|are|was|were|lives?|stays?|lived|stayed|sits?|sat) (inside of|on top of|in|at|on|under|underneath|near|beside|inside|within|above|below|behind|outside|next to|close to|by|atop|between) (.+)$/i)
 if(m)return {kind:K.Location,a:/^(I|we)$/i.test(m[1])?"you":resolve(m[1],f),form:fold(s.match(/\b(?:is|are|am|was|were)\b/i)?.[0]??"")||undefined,v:fold(m[2]),b:m[3].replace(/ (?:now|today|instead|currently)$/i,"")}
 m=s.replace(/\b(is|are|was|were)n\x27t /i,"$1 not ").match(/^(.+?)(?:'s| (?:means?|refers? to|is|are|am|was|were|can be|is called|sounds? like)) (.+)$/i)
 if(m){
   let a=resolve(m[1],f),b=m[2]
   if(/^(hi|hey|hello|there|my name|how|what|it seems|let's)$/i.test(a))return
   if(/^I$/i.test(a))a="you"
   const form=fold(s.match(/\b(?:is|are|am|was|were)\b/i)?.[0]??"")||undefined
   const negative=/^(?:not|never|no) /i.test(b)
   b=b.replace(/^(not|never|no|also|really|actually|now) /i,"")
   const pluralClass=/^(?:all |every |each |any )/i.test(m[1])||/s$/i.test(m[1])&&/^[a-z'-]+s$/i.test(b)&&!/(?:ous|less|ss)$/i.test(b)
   const isClass=pluralClass||/^(an?|the|a kind of|one of) /i.test(b)||/\b(means?|refers? to)\b/i.test(s)
   const parts=b.split(/\s+(?:with|that has|which has)\s+/i)
   return {kind:negative?K.Exclusion:isClass?K.Category:K.Property,a,v:negative?"is not":"is",b:parts[0],extra:parts[1],form}
 }
 m=s.match(/^((?:(?:the|an?|my|our|his|her|their|this|that|all|every) )?(?:[A-Za-z'-]+ ))(can |will |didn't |doesn't |don't |did not |does not |do not |never )?([a-z'-]+)(?: (.+))?$/i)
 if(!m)return
 let v=fold(m[3]),a=resolve(m[1].trim(),f)
 if(m[2]&&/no longer/i.test(text))v=root(v)
 if(!a||/^(it|they|he|she|him|her|when|well|yes|no|there|could|either|someone|somebody|some|another|yesterday|never|hey|now|why|because|other|instead|here|into|myself|you know|hello|hey|hi|no|yes|and|or|but|ok|okay|thank|thanks|please|by|try|now|anyway|let's|sure|good|well)$/i.test(a))return
 if(!/^(i|we|you|it|they|he|she)$/i.test(a)&&!named(a)&&!Object.hasOwn(irregular,v)&&!m[2]&&!/^(has|have|had|ate|saw|ran|is|made|took|got|chose|met|told|gave|sat|wrote|walk|go|eat|fly|like|love|need|went|live|grow|work|sleep|use|play)$|(?:s|ed)$/i.test(v))return
 if(/^(it|the|and|or|but|too|you|a|my|very|really|am|to|an|of|in|if|me|that|this|what|so|for|more|than|with|how|here|on|at|just|also|some|from|not|there|about|your|out|would|could|should|do|did|does|can|may|will|much|as|by)$/i.test(v))return
 return {kind:K.Action,a:/^(i|we)$/i.test(a)?"you":a,v:root(v),b:m[4]??"",extra:m[2]?.trim()||v}
}
export function render(f:Meaning,subject=f.a):string{
 const a=namedSubject(subject),many=/^(?:mice|teeth|feet|women|men|people|children|geese)\b/i.test(a)||/^(you|they|we)$/i.test(a)||/[^s]s$/.test(a)&&!/\b(lens|bus|gas|[^ ]+us)$/i.test(a)&&(!named(a)||f.kind===K.Action&&f.v===f.extra&&third(f.v)!==f.extra)
 const cop=many?"are":"is",obj=perspective(f.b)
 if(f.kind===K.View&&Number(f.extra)!==K.View)return a+(many?" think ":" thinks ")+render({kind:Number(f.extra),a:f.scope||"it",v:f.v,b:f.b})
 if(f.kind===K.Quantity)return "the number of "+f.a+(f.scope?" "+perspective(f.scope):"")+" is "+f.b
 if(f.kind===K.Change)return "the effect of “"+f.a+"” on the count is "+f.b
 if(f.kind===K.Name)return f.a==="you"?"your name is "+f.b:perspective(f.a)+" is called "+f.b
 if(f.kind===K.Preference)return "your favorite "+f.v+" is "+f.b
 if(f.kind===K.Category&&/^[a-z-]+s$/i.test(obj)&&!many&&root(obj)!==obj)return a+" is "+article(root(obj))
 if(f.kind===K.Location)return a+" "+cop+" "+f.v+" "+obj
 if(f.kind===K.Prevention)return a+" prevented "+obj+" from "+f.extra
 if(f.kind===K.Action){
   const tense=f.extra??""
   const special=/^(can|will|never|did not|does not|do not|didn't|doesn't|don't)$/.test(tense)
   const past=/ed$/.test(tense)||Object.hasOwn(irregular,tense)&&!["has","does"].includes(tense)
   return clean(a+" "+(special?tense+" "+f.v:past?tense:many?f.v:third(f.v))+" "+obj)
 }
 return a+" "+cop+(f.kind===K.Exclusion?" not ":" ")+obj+(f.extra?" with "+f.extra:"")
}
export function explain(f:Meaning,subject=f.a){
 return cap(render(f,subject))+(f.why&&f.kind!==K.View&&f.scope!=="purpose"?" because "+perspective(f.why):"")
}
