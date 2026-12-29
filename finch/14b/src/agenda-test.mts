// Cross-chat learning in real terminal sessions. Each launch gets only
// a numerical import. Data generated in a previous process is never read
// from a journal, a prompt history or the network.
import {strict as assert} from "node:assert"
import * as fs from "node:fs"
import * as os from "node:os"
import * as path from "node:path"
import {execFileSync} from "node:child_process"
import {createRequire} from "node:module"
type Matrix=number[][]
const {Kind:K,readBlocks,exportBlocks}=createRequire(import.meta.url)(path.resolve("build/plastic.js")) as {
 Kind:Record<string,number>,readBlocks:(b:Buffer)=>Matrix,exportBlocks:(b:Matrix)=>Buffer}
const dir=fs.mkdtempSync(path.join(os.tmpdir(),"learn-speech-"))
let launches=0
function chat(rows:Matrix,...lines:string[]){
 const cwd=fs.mkdtempSync(path.join(dir,"chat-"))
 fs.writeFileSync(path.join(cwd,"state"),exportBlocks(rows))
 const input=["/import state",...lines,"/export learned","/quit"].join("\n")+"\n"
 const [header,...out]=execFileSync(process.execPath,["--disable-warning=ExperimentalWarning",path.resolve("build/server.cjs"),"solo"],{
    cwd,input,encoding:"utf8",env:{FINCH14B_HOME:cwd},timeout:60000}).trim().split("\n")
 assert.match(header,/^Snapshot loaded/)
 assert.equal(out.pop(),"Snapshot saved")
 assert.equal(out.length,lines.length)
 const bytes=fs.readFileSync(path.join(cwd,"learned"))
 const after=readBlocks(bytes)
 assert(bytes.equals(exportBlocks(after)))
 launches++
 return {out,after}
}
const keep=(r:Matrix,id:number)=>r.filter(b=>b[1]===id)
const drop=(r:Matrix,id:number)=>r.filter(b=>b[1]!==id)
const mute=(r:Matrix,axis:number,end=axis+1)=>r.map(b=>b.map((v,i)=>i%3===2&&b[i-2]>=axis&&b[i-2]<end?0:v))
try{
 const noun="A zib can hum. A fep can float."
 const facts=chat([],noun).after
 const act=keep(facts,K.Action)
 assert.equal(act.length,2)
 const lesson1="A frog and a bell. What if the frog could ring and the bell could jump?"
 const lesson2="A drum and a dog. Imagine the drum could bark and the dog could make music."
 const teacher=chat([],lesson1,lesson2)
 const shared=keep(teacher.after,K.Schema)
 assert.equal(shared.length,2)
 const probe="A fep and a zib."
 const learned=act.concat(shared)
 const a=chat(learned,probe,"Which one could really hum?")
 assert.match(a.out[0],/fep could hum and the zib could float/)
 assert.match(a.out[1],/fep can float.*zib can hum/i)
 assert.equal(keep(a.after,K.Schema).length,2)
 const test=(w:Matrix)=>chat(w,probe).out[0]
 for(const weights of [shared,act,act.concat(shared.slice(1)),[...act,shared[0],shared[0]],mute(learned,0x72500100,0x72500148),mute(learned,0x72500080,0x725000c8)])assert.notEqual(test(weights),a.out[0])
 assert.equal(test(learned),a.out[0])
 const gain=chat(learned,"A mirror and a bird.","That is wonderful. Tell me more about the mirror!")
 assert.match(gain.out[0],/mirror could fly and the bird could reflect light/i)
 assert.match(gain.out[1],/mirror/i)
 assert(keep(gain.after,K.Reward).length)
 const cost=chat(learned,"A fish and a spider.","No, that doesn't make sense. I'd like to know their differences.")
 assert(keep(cost.after,K.Reward).length)
 const mass=(r:Matrix)=>keep(r,K.Reward).reduce((a,b)=>b.reduce((n,v,i)=>n+(i%3===2&&b[i-2]===0x72600001?v:0),a),0)
 assert(mass(gain.after)>0&&mass(cost.after)<0)
 const family=chat(learned,"A bird and a dog. Which one can fly?")
 assert.match(family.out[0],/bird can fly/i)
 assert.doesNotMatch(chat(learned,"I'm worried about the wind. A cloud and a tree.").out[0],/cloud could grow/i)
 assert.doesNotMatch(chat(learned,"A box and a giraffe.").out[0],/bark|jump|ring/i)
 const notes=chat([],"I want to send a message to my dad. I'm not sure what to say.","I'm worried he'll want me to explain why it's been so long.","How would you start?","Maybe I'll say \"I found your old boots under the stairs and it made me smile.\"")
 assert.match(notes.out[2],/“/)
 assert.match(notes.out[3],/old boots/)
 const secondSense=chat([],"A cat and a bird. Imagine the cat could fly and the bird could purr.","A pen and a wheel. What if the pen could roll and the wheel could write?")
 assert.match(test(act.concat(keep(secondSense.after,K.Schema))),/fep could hum and the zib could float/)
 console.log("Verified",launches,"independent imports for novel abilities, learned role order, discourse goals and reaction channels.")
}finally{
 fs.rmSync(dir,{force:true,recursive:true})
}
