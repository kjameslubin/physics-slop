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
 const subject="Orchids are delicate and colorful."
 const lesson=chat([],subject,"What is delicate and colorful?","Say 'Orchids tend to be delicate and colorful.'")
 assert.equal(lesson.out[1],subject)
 const script=["Lanterns are bright and fragile. What is bright and fragile?"]
 const plain=chat([],...script).out[0]
 const trained=chat(lesson.after,...script).out[0]
 assert.equal(plain,"Lanterns are bright and fragile.")
 assert.equal(trained,"Lanterns tend to be bright and fragile.")
 const edits=keep(lesson.after,K.Edit),others=drop(lesson.after,K.Edit)
 assert.equal(edits.length,1)
 assert.equal(chat(edits,...script).out[0],trained)
 assert.equal(chat(others,...script).out[0],plain)
 assert.equal(chat([...others,...edits],...script).out[0],trained)
 assert.equal(chat(mute(edits,0x72d00000,0x72e00000),...script).out[0],plain)
 const past=chat(edits,"Gables were high and steep. What was high and steep?","An engine is heavy. What is heavy?")
 assert.equal(past.out[0],"Gables were high and steep.")
 assert(!past.out[1].includes("tend to"))
 const facts=chat([],"Jun is calm. Pia is calm. Who is calm?","Jun is ready.","Who is calm and ready?","What do Pia and Jun have in common?")
 assert.match(facts.out[0],/Jun and Pia are both calm/)
 assert.equal(facts.out[2],"Jun is calm and ready.")
 assert.equal(facts.out[3],"Pia and Jun are both calm.")
 const gate=keep(chat([],"If something is bright and narrow, it is a zinn.").after,K.Condition)
 assert.equal(gate.length,1)
 const scene=["The ribbon is bright. The ribbon is narrow. Is the ribbon a zinn?","The ribbon is no longer narrow. Is the ribbon a zinn?"]
 const valid=chat(gate,...scene)
 assert.match(valid.out[0],/^Yes.*because.*bright and narrow/)
 assert(!/^Yes/.test(valid.out[1]))
 assert(!/^Yes/.test(chat(mute(gate,0x72a00004),...scene).out[0]))
 const speech=chat([],"I am looking forward to this. I am glad. I am ready.")
 const style=keep(speech.after,K.Link)
 const greeting="Who are you?"
 assert.match(chat([],greeting).out[0],/^I'm Finch/)
 assert.match(chat(style,greeting).out[0],/^I am Finch/)
 assert.match(chat(mute(style,0x72f00000),greeting).out[0],/^I'm Finch/)
 const example=chat([],"Sara found a red scarf pin. Where did Sara find the red scarf pin?")
 const prompts=keep(example.after,K.Inquiry)
 assert.equal(prompts.length,1)
 const newScene=["I found a notebook.","Below the bench.","Where did I find the notebook?"]
 const questions=chat(prompts,...newScene)
 assert.equal(questions.out[0],"Where did you find the notebook?")
 assert.match(questions.out[1],/below the bench/i)
 assert.match(questions.out[2],/below the bench/i)
 for(const control of [[],drop(example.after,K.Inquiry),mute(prompts,0x72c00000)]){
    assert.notEqual(chat(control,newScene[0]).out[0],questions.out[0])
 }
 const ask=chat(prompts,"Remy lost a pencil. Ask me a question about Remy.")
 assert.equal(ask.out[0],"Where did Remy lose the pencil?")
 const two=chat([],"I made a belt.","Try asking 'How long did it take to make a belt?'","I built a cabinet.","Ask 'How long did it take to build a cabinet?'")
 const forms=keep(two.after,K.Reply)
 assert.equal(forms.length,2)
 const paint="I painted a bridge."
 const moved=chat(forms,paint,"I lost a postcard.")
 assert.equal(moved.out[0],"How long did it take to paint a bridge?")
 assert(!moved.out[1].includes("How long"))
 assert.notEqual(chat(forms.slice(0,1),paint).out[0],moved.out[0])
 assert.notEqual(chat(mute(forms,0x72e00004),paint).out[0],moved.out[0])
 const exchange=chat([],"Let's tell a story together.","A traveler opens a parcel.","Your turn. What happens next?")
 assert.match(exchange.out[0],/take turns/)
 assert(!exchange.out[2].includes("starting point"))
 console.log("Verified",launches,"independent CLI runs for argument binding, combined evidence, conditioned edits, register, question induction and numerical controls.")
}finally{
 fs.rmSync(dir,{force:true,recursive:true})
}
