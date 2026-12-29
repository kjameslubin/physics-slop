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
 const a="A pilot helps a sailor. What if the sailor helped the pilot?"
 const b="An author visits a farmer. Could the farmer visit the author instead?"
 const query="A doctor follows a teacher."
 const expected="Could the teacher follow the doctor instead?"
 const trained=chat([],a,b).after
 const paths=keep(trained,K.Path)
 assert.equal(paths.length,2)
 const test=(w:Matrix)=>chat(w,query).out[0]
 const observed=test(trained)
 assert.equal(observed,expected)
 assert.equal(test(paths),observed)
 assert.notEqual(test(paths.slice(1)),observed)
 assert.notEqual(test([paths[0],paths[0]]),observed)
 assert.notEqual(test(drop(trained,K.Path)),observed)
 assert.notEqual(test(mute(paths,0x72400100,0x72400140)),observed)
 assert.equal(test([...drop(trained,K.Path),...paths]),observed)
 const continued=chat(paths,query,"That's it! What would happen next?")
 assert.match(continued.out[1],/doctor/i)
 assert.equal(keep(continued.after,K.Path).length,2)
 assert(keep(continued.after,K.Effect).length>0)
 assert.doesNotMatch(chat(paths,"A girl finds a cookie.").out[0],/cookie find/i)
 assert.doesNotMatch(chat(paths,"A child needs a nurse.").out[0],/nurse need/i)
 const dissuade=chat(paths,"A dog chases a rabbit.","That doesn't make sense. A rabbit is afraid of a dog.")
 assert.match(dissuade.out[0],/rabbit chase/i)
 const fresh="A tiger chases a deer."
 assert.doesNotMatch(chat(dissuade.after,fresh).out[0],/deer chase/i)
 assert.match(chat(drop(dissuade.after,K.Effect),fresh).out[0],/deer chase/i)
 const name=chat([],"Let's call the dog Barney.").after
 assert.match(chat(name,"What's the dog's name?").out[0],/Barney/i)
 console.log("Verified",launches,"CLI tests for analogical paths, source isolation, discrimination, effects, ablation and restoration.")
}finally{
 fs.rmSync(dir,{force:true,recursive:true})
}
