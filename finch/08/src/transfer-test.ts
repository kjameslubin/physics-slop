// Local, invented development examples. No evaluation data required.
import * as fs from "node:fs"
import * as path from "node:path"
import * as os from "node:os"
import {execFileSync} from "node:child_process"
import * as assert from "node:assert/strict"
import {Kind as K,readBlocks,exportBlocks} from "./plastic"
const root=fs.mkdtempSync(path.join(os.tmpdir(),"finch-development-"))
const file=(s:string)=>path.join(root,s)
let calls=0
function call(home:string,cmd:string,args:string[]=[],input=""){
  calls++
  return execFileSync(process.execPath,["--disable-warning=ExperimentalWarning",path.resolve("build/server.cjs"),cmd,...args,"--direct"],{
   env:{FINCH8_HOME:file(home)},cwd:root,input,encoding:"utf8",timeout:30000}).trim()
}
const discuss=(home:string,...m:string[])=>call(home,"solo",[],m.join("\n")+"\n/quit\n").split("\n")
try{
 const donor="Ivy",other="Lina"
 const example=(who:string)=>"When I say Ivy veks Lina, I mean "+(who===donor?"Ivy helps Lina.":"Lina helps Ivy.")
 const learn="When I need to decide between options, ask me: What is the deadline?"
 const neutral="A zulbit is a fox with a silver tail."
 const choice="I'm trying to decide between a train and a bus."
 const prompt=["/new",choice,"/new","Kai veks Mel.","/new","What does a zulbit have?"]
 const probe=(name:string)=>discuss(name,...prompt).filter(x=>!x.startsWith("Chat "))
 const teach=(who:string)=>{
    discuss(who,example(who),learn,neutral)
    call(who,"export",[file(who+".bin")])
    const raw=fs.readFileSync(file(who+".bin")),blocks=readBlocks(raw)
    assert.deepEqual(blocks.map(r=>r[1]),[K.Expression,K.Practice,K.Category])
    for(const t of ["veks","Ivy","zulbit","deadline"])assert(!raw.includes(Buffer.from(t)))
    const output=probe(who)
    assert.deepEqual(output,["What is the deadline?",who===donor?"Kai helps Mel.":"Mel helps Kai.","A zulbit has a silver tail."])
    return {output,blocks}
 }
 const first=teach(donor),second=teach(other)
 for(const i of [1,2])assert.deepEqual(first.blocks[i],second.blocks[i])
 assert.notDeepEqual(first.blocks[0],second.blocks[0])
 const fresh=(name:string,blocks:number[][])=>{
    fs.writeFileSync(file(name+".bin"),exportBlocks(blocks))
    call(name,"import",[file(name+".bin")])
    return probe(name)
 }
 assert.deepEqual(fresh("replay",first.blocks),first.output)
 assert.deepEqual(fresh("reverse",[second.blocks[0],...first.blocks.slice(1)]),second.output)
 assert.deepEqual(fresh("forward",[first.blocks[0],...second.blocks.slice(1)]),first.output)
 const removed=fresh("removed",[first.blocks[0],first.blocks[2]])
 assert.notEqual(removed[0],first.output[0]);assert.deepEqual(removed.slice(1),first.output.slice(1))
 assert.equal(fresh("only",[first.blocks[1]])[0],first.output[0])
 assert.throws(()=>readBlocks(exportBlocks(first.blocks).subarray(0,48)))
 console.log("Verified",calls,"fresh processes. Snapshot replay, selective deletion, two directions of transfer and a learned question in isolation.")
}finally{fs.rmSync(root,{recursive:true,force:true})}
