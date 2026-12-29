// Development checks. No model is fitted to these examples.
import {strict as assert} from "node:assert"
import {readFileSync} from "node:fs"
import {Context,Lexicon,apply} from "./encode"
import {Model,Memory,Trace} from "./types"
const file=readFileSync("weights.json","utf8")
const m:Model=JSON.parse(file)
const lex=new Lexicon(m)
let state:Memory={lessons:[]}
function chat(s:string,p=""){return new Context(lex,state).generate(s,p)}
function say(q:string){const t=chat(q);state=apply(m,state,t);return t}
function raw(p:string,limit=56){return new Context(lex,state).generate("",p,0,Math.random,limit)}
function first(t:Trace){const k=t.steps.find(s=>!s.forced);assert(k);return k}
function mass(t:Trace){
 assert(t.steps.length>0)
 for(const s of t.steps){
   const sum=s.alternatives.reduce((n,t)=>n+t.p,s.rest)
   assert(Math.abs(sum-1)<1e-8)
   assert(s.chosen.p>0&&s.chosen.p<=1.00000001)
   assert(s.entropy>=-1e-8)
   if(!s.forced)assert.equal(s.chosen.word,s.alternatives[0].word)
 }
}
assert(m.words.length>90000&&m.words.every(w=>!/\s/.test(w)))
assert.equal(m.net.tokenBias.length,m.words.length)
assert.equal(m.lm.prior.length,m.words.length)
assert(m.lm.constants.every(([i,k])=>i>0&&k>0&&k<m.words.length))
assert(m.attention.layers.every(([op,b,terms],i)=>Number.isFinite(b)&&terms.every(([j,v])=>j>=0&&j<m.attention.width+i&&Number.isFinite(v))))
assert.equal(m.concepts.length,117659)
assert(m.attention.layers.length>200)
const why="Why do we need sleep?"
const a=chat(why,"Sleep supports"),b=chat(why,"Sleep restores")
assert.deepEqual(a.relations,b.relations)
assert.equal(first(a).token,"learning")
assert(first(a).chosen.p>.3&&first(a).chosen.p<.6)
assert.equal(first(b).token,"energy");assert(first(b).chosen.p>.99)
assert.equal(first(chat(why,"Sleep can")).token,"support")
assert(!file.includes(a.reply));assert(!file.includes(b.reply))
assert.deepEqual(chat(why).steps,chat(why).steps)
for(const t of [a,b,chat(why),raw(""),raw("A bird has"),raw("An axolotl")]){
 mass(t);assert(t.finished)
}
// A different future, including unknown spellings, cannot affect a score.
for(const [p,u,v] of [["Sleep","supports learning","restores energy"],["The quick","brown fox","flying zyvex"],["A bird has","wings","newunknown12 toes"],["Music combines","silence","sound"]]){
 const x=raw(p+" "+u),y=raw(p+" "+v),n=p.split(" ").length
 assert.deepEqual(x.steps.slice(0,n),y.steps.slice(0,n))
 assert.deepEqual(x.steps[n].alternatives,y.steps[n].alternatives)
 assert.deepEqual(first(raw(p)).alternatives,x.steps[n].alternatives)
}
assert.match(raw("The quick brown fox").reply,/canine/)
assert.match(raw("Plants").reply,/Plants are organisms/)
assert.equal(first(raw("A bird has")).token,"feathers")
assert.equal(first(raw("Sleep restores")).token,"energy")
assert.equal(first(raw("Sleep supports")).token,"learning")
const bits=(s:string)=>-Math.log2(raw(s).steps[2].chosen.p)
assert(bits("Sleep restores energy")<bits("Sleep restores learning"))
assert(bits("Sleep supports learning")<bits("Sleep supports energy"))
assert.equal(chat("What is a gradient?").topic,"gradient")
assert.equal(chat("What's gradient descent?").topic,"gradient descent")
assert.match(chat("What is a friend?").reply,/person/)
assert.match(chat("What's good about Cuba?").reply,/beaches/)
assert(!say("I'm confused.").lesson)
assert(!say("Maybe a zivin is a dog.").lesson)
assert(!say("Is a zivin a bird?").lesson)
assert.equal(state.lessons.length,0)
assert(say("Rosa protects Ivo.").lesson)
assert.equal(say("Who protects Ivo?").reply,"Rosa protects Ivo.")
assert.match(say("Does Rosa protect Ivo?").reply,/^Yes/)
assert(!/^Yes/.test(say("Does Ivo protect Rosa?").reply))
assert.equal(state.lessons.length,1)
assert.match(raw("Rosa").reply,/protects Ivo/)
assert(say("My name is Anya").lesson)
assert.match(say("What's my name?").reply,/Anya/)
say("What's your favorite color?");assert(say("green I think").lesson)
assert.match(say("What's my favorite color?").reply,/green/)
say("What's silence?");assert(say("It's the absence of sound.").lesson)
assert.match(say("So what's music?").reply,/Silence is the absence of sound/)
const traits=["bird feathers","cat whiskers","dog fur","plant sunlight","mammal milk","tree roots","insect legs","fish gills"]
for(let i=0;i<24;i++){
 state={lessons:[]}
 const id="zorvix"+i+"q",q="What is a "+id+"?"
 const [category,trait]=traits[(i*5)%traits.length].split(" ")
 const obj=(category==="insect"?"an ":"a ")+category
 assert(!lex.ids.has(id));assert(!chat(q).reply.includes(category))
 const lesson=say("A "+id+" is "+obj+".")
 assert.equal(lesson.lesson?.a,id)
 state={lessons:state.lessons}
 const res=chat(q)
 assert(!res.lesson)
 assert(res.reply.includes(category)&&res.reply.includes(trait),res.reply)
 assert.match(res.reply,new RegExp("A "+id+" is "+obj))
 assert(raw("A "+id+" is").reply.includes(category))
 assert(say("A "+id+" likes music.").lesson)
 assert.match(chat("Who likes music?").reply,new RegExp(id))
 assert.match(raw("A "+id+" likes").reply,/likes music/)
 assert.equal(state.lessons.length,2)
 const replacement=category==="bird"?"fish":"bird"
 assert(say("A "+id+" is a "+replacement+".").lesson)
 assert.equal(state.lessons.length,2)
 assert(chat(q).reply.includes(replacement))
 assert(!chat(q).reply.includes(trait))
 assert.match(chat("Is a "+id+" an animal?").reply,/^Yes/)
}
state={lessons:[]}
say("A ternlet is a bird.");say("A bird is not a mammal.")
assert.match(chat("Is a ternlet a mammal?").reply,/^No/)
state={lessons:[]}
say("A sparrow is a plant.")
assert(!/^Yes/.test(chat("Is a sparrow an animal?").reply))
assert(!raw("A sparrow").reply.includes("bird"))
say("A sparrow is not a bird.")
assert.match(chat("Is a sparrow a bird?").reply,/^No/)
assert(!raw("A sparrow").reply.includes(" is a bird"))
say("A sparrow is a bird.")
assert.match(chat("Is a sparrow an animal?").reply,/^Yes/)
assert(!raw("A sparrow").reply.includes("plant"))
// Fresh strings and changes in the premises distinguish copying from
// projecting a property. These are local regression tests, not a holdout.
state={lessons:[]}
const margins=say("Why do continents look like they fit together?")
assert.match(margins.reply,/Africa.*landmass.*plates/)
assert(!margins.lesson)
assert.match(say("How do we know?").reply,/fossil/)
const fit=say("A fit means the right size or shape.")
assert.equal(fit.lesson?.b,"the right size or shape")
assert.match(say("What's an abstraction?").reply,/examples/)
const concept=say("What's a concept?")
const link=say("Why is abstraction a concept?")
assert.notEqual(link.reply,concept.reply)
assert.match(link.reply,/abstraction is a concept because it/)
assert.match(say("Can you give me an example?").reply,/triangle/)
assert.match(say("What does fit mean?").reply,/right size or shape/)
assert.match(say("What word means the right size or shape?").reply,/^A fit means/)
assert.match(raw("A fit means").reply,/right size or shape/)
say("A fit means a sudden burst of energy.")
assert(!raw("A fit means").reply.includes("size"))
assert(!say("What does fit mean?").lesson)
assert.equal(state.lessons.length,1)
assert(!say("I mean the river.").lesson)
assert(!say("Could a tivex mean a short burst of sound?").lesson)
assert(!say("I think a zimble means a large tree.").lesson)
assert.equal(state.lessons.length,1)
state={lessons:[]}
assert.match(say("What's a frabin?").reply,/don't know/)
assert(say("It's a small bird with silver feathers.").lesson)
assert.match(say("Is a frabin a bird?").reply,/^Yes/)
assert.match(say("What does a frabin have?").reply,/has silver feathers/)
assert.match(say("Why is a frabin an animal?").reply,/because it is a bird/)
assert(say("A fessel means a small bird with silver feathers.").lesson)
assert.equal(say("What does a fessel have?").reply,"A fessel has silver feathers.")
assert.match(say("What word means a small bird with silver feathers?").reply,/^A fessel means/)
assert.match(say("Why is a dog a reptile?").reply,/isn't a reptile/)
assert.match(say("Is a frazbar a reptile?").reply,/don't know whether/)
assert.match(say("Why does ice float on water?").reply,/less dense/)
assert.match(say("Why?").reply,/crystal/)
assert(!say("Why is the sky green?").reply.includes("blue"))
assert(!say("A river means a very long stretch of water or a flow of molten rock that runs all the way around the whole mountain and down into the ocean.").lesson)
const variants=[["hum","hums","music"],["glow","glows","sunlight"],["sing","sings","sound"],["whirl","whirls","energy"]]
for(let i=0;i<12;i++){
 const [verb,finite,thing]=variants[i%variants.length]
 const base="pav"+i+"ix",sub="dur"+i+"ix"
 state={lessons:[]}
 const unknown=say("Why does a "+base+" "+verb+"?")
 assert(unknown.target?.pending)
 assert.match(unknown.reply,/don't know/)
 assert(say("Because it stores "+thing+".").lesson)
 assert(say("A "+sub+" is a "+base+".").lesson)
 state={lessons:state.lessons}
 const q="Why does a "+sub+" "+verb+"?"
 const t=say(q)
 assert.equal(t.reply,"A "+sub+" "+finite+" because it stores "+thing+".")
 assert.equal(t.analysis?.from,"inherited lesson")
 mass(t)
 const connective=t.steps.find(s=>s.token==="because")
 assert(connective?.alternatives.some(x=>x.word==="since"&&x.p>.1))
 assert.equal(chat(q,"A "+sub+" "+finite+" since").reply,"A "+sub+" "+finite+" since it stores "+thing+".")
 assert.match(say("What does a "+sub+" store?").reply,new RegExp(sub+" stores "+thing))
 assert.match(raw("A "+base+" "+finite).reply,new RegExp("stores "+thing))
 assert(!chat("Why does a "+sub+" melt?").reply.includes(thing))
 state={lessons:state.lessons.filter(l=>!l.reason)}
 assert(!chat(q).reply.includes(thing))
}
state={lessons:[]}
say("A dorven glows because it stores light.")
say("A dorven stores light because it has a crystal core.")
say("A sirkle is a dorven.")
assert.match(say("Why does a sirkle glow?").reply,/stores light/)
assert.match(say("Why?").reply,/crystal core/)
say("A dorven glows because it produces heat.")
assert.match(chat("Why does a sirkle glow?").reply,/produces heat/)
console.log("Passed. Multiword definitions, inverse lookup, conflicting premises, follow-ups, 12 causal transfer and removal checks.")
let seed=17
const rnd=()=>((seed=Math.imul(seed,1664525)+1013904223)>>>0)/2**32
const samples=new Set<string>()
for(let j=0;j<24;j++)samples.add(new Context(lex,{lessons:[]}).generate(why,"",.75,rnd).reply)
assert(samples.size>=4)
assert.equal(JSON.stringify(m)===file,true,"The fixed weights changed")
console.log("Passed. Causality, probability mass, word interventions, attention, recall, correction, 24 invented nouns and unchanged base weights.")
console.log(samples.size+" unique completions in 24 seeded samples of one question.")
