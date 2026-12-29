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
 const first="A baker found a wallet. Could the wallet have chosen the baker?"
 const other="A gardener discovered a bottle. Might the bottle be looking for the gardener?"
 const topic="A detective finds a map."
 const baseline=chat([],topic).out[0]
 const one=chat([],first)
 assert.equal(keep(one.after,K.Sequence).length,0)
 const learned=chat(one.after,other)
 const unit=keep(learned.after,K.Sequence)
 assert.equal(unit.length,2)
 const probe=(r:Matrix)=>chat(r,topic).out[0]
 const answer=probe(learned.after)
 assert.notEqual(answer,baseline)
 assert.equal(probe(unit),answer)
 assert.match(answer,/the map .*the detective\?/)
 assert.doesNotMatch(answer,/baker|gardener|wallet|bottle/)
 for(const lane of [0x72102000,0x72105000,0x72106000,0x72108000])assert.equal(probe(mute(unit,lane,lane+128)),baseline)
 assert.equal(probe(drop(learned.after,K.Sequence)),baseline)
 const failure=chat(unit,topic,"That doesn't make sense.")
 const penalty=keep(failure.after,K.Outcome)
 assert.equal(penalty.length,1)
 assert.notEqual(failure.out[1],answer)
 assert.match(failure.out[1],/the map .*the detective\?/)
 const combined=unit.concat(penalty)
 assert.equal(probe(combined),failure.out[1])
 assert.equal(probe(mute(combined,0x72107000,0x72107002)),answer)
 const praise=chat(unit,topic,"I love that idea!")
 assert.equal(keep(praise.after,K.Outcome).length,1)
 const positive=keep(praise.after,K.Outcome)[0]
 const amount=(b:number[])=>b[b.indexOf(0x72107000)+2]
 assert(amount(positive)>0&&amount(penalty[0])<0)
 assert.equal(probe(unit),answer)
 const firstPair=chat([],"A nun finds a letter. Could the letter be a secret message for the nun?",
    "A judge finds a cup. Could the cup be a secret message for the judge?")
 const secondPair=chat([],"A nurse finds a book. What if the book was a secret message from the nurse?",
    "A plumber finds a tile. What if the tile was a secret message from the plumber?")
 const partA=keep(firstPair.after,K.Sequence),partB=keep(secondPair.after,K.Sequence)
 const test="A farmer finds a hat."
 const a=chat(partA,test).out[0],b=chat(partB,test).out[0]
 const mixed=chat(partA.concat(partB),test).out[0]
 assert.match(a,/^Could .* for the farmer\?/)
 assert.match(b,/^What if .* from the farmer\?/)
 assert(![a,b].includes(mixed))
 assert.match(mixed,/^(?:Could the hat be a secret message from|What if the hat was a secret message for) the farmer\?$/)
 const unchanged=["How do I teach you a new word?","What is a bird?","Thanks, bye."]
 assert.deepEqual(chat(unit,...unchanged).out,chat([], ...unchanged).out)
 console.log("Verified",launches,"history-free imports for comparison, suppression, recombination, transplantation, deletion and restoration.")
}finally{
 fs.rmSync(dir,{force:true,recursive:true})
}
