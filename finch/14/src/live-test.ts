import {strict as assert} from "node:assert"
import * as fs from "node:fs"
import * as path from "node:path"
import * as os from "node:os"
import {LiveWeights} from "./live"
import {Context,apply} from "./encode"
import {Model,Memory} from "./types"

const dir=fs.mkdtempSync(path.join(os.tmpdir(),"finch-weight-test-"))
const weights=path.join(dir,"weights.json"),overrides=path.join(dir,"tuning.json")
function replace(file:string,data:string){
 fs.writeFileSync(file+".tmp",data)
 fs.renameSync(file+".tmp",file)
}
try{
 fs.copyFileSync("weights.json",weights)
 const live=new LiveWeights(weights,overrides)
 const initial=live.live
 const ask=(s:string,memory:Memory={lessons:[]})=>new Context(live.lex,memory).generate(s,"",0)
 assert.equal(initial.error,"")
 assert.equal(initial.base,initial.id)
 assert.equal(live.list().items.length,2031+Object.keys(live.lex.m.dialogue??{}).length)
 const lesson="A vadrin means a forest bird.",q="Is a vadrin an animal?"
 const a=ask(lesson),memory=apply(live.lex.m,{lessons:[]},a)
 assert.equal(a.lesson?.parent,"bird")
 assert.match(ask(q,memory).reply,/^Yes/)
 const edit=live.tune("category.position",-2.6,initial.id)
 assert.notEqual(edit.id,initial.id)
 assert.throws(()=>live.tune("judge.learned",8,initial.id),/changed/)
 assert.throws(()=>live.tune("category.position",NaN))
 assert.throws(()=>live.tune("category.position",1e9))
 assert.throws(()=>live.tune("words.2",7))
 const b=ask(lesson)
 assert.equal(b.reply,a.reply)
 assert.equal(b.lesson?.parent,"forest")
 assert.match(ask(q,apply(live.lex.m,{lessons:[]},b)).reply,/^No/)
 assert.match(ask(q,memory).reply,/^Yes/)
 assert.equal(new LiveWeights(weights,overrides).live.id,edit.id)
 for(const bad of ['{','[]','{"__proto__":1}','{"decay":2}','{"category.position":false}','{"judge.learned":7,"bad":1}']){
   replace(overrides,bad)
   const status=live.refresh()
   assert.ok(status.error)
   assert.equal(status.id,edit.id)
   assert.equal(live.lex.m.semantic.judge.layers[5][2][5][1],4.4)
   assert.equal(ask(lesson).lesson?.parent,"forest")
 }
 replace(overrides,'{"category.position":-2.6}')
 assert.deepEqual(live.refresh(),edit)
 assert.deepEqual(live.tune("category.position","reset"),initial)
 const original=fs.readFileSync(weights,"utf8")
 const base:Model=JSON.parse(original)
 base.semantic.category.layers[0][2][2][1]=-2.6
 replace(weights,JSON.stringify(base))
 const second=live.refresh()
 assert.equal(second.error,"")
 assert.notEqual(second.id,initial.id)
 assert.equal(ask(lesson).lesson?.parent,"forest")
 replace(weights,'{"net":')
 assert.ok(live.refresh().error)
 assert.equal(live.live.id,second.id)
 base.words[2]="changed"
 replace(weights,JSON.stringify(base))
 assert.match(live.refresh().error,/layout/)
 assert.equal(ask(lesson).lesson?.parent,"forest")
 replace(weights,original)
 assert.deepEqual(live.refresh(),initial)
 assert.deepEqual(ask(lesson).steps,a.steps)
 assert.equal(JSON.stringify(live.lex.m),original)
 console.log("Passed. Live edits, learning effects, persistence, stale writes, invalid files, atomic replacement, layout checks and rollback.")
}finally{fs.rmSync(dir,{recursive:true,force:true})}
