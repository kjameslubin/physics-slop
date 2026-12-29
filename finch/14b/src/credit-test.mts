// Uses only the CLI for behavior. Numerical intervention uses the public
// snapshot codec. Run from the project directory on a fresh build.
import {createRequire} from "node:module"
import {execFileSync} from "node:child_process"
import * as assert from "node:assert/strict"
import * as fs from "node:fs"
import * as os from "node:os"
import * as path from "node:path"
const require=createRequire(import.meta.url)
const {Kind,readBlocks,exportBlocks}=require(path.resolve("build/plastic.js")) as {
 Kind:Record<string,number>,readBlocks:(data:Buffer)=>number[][],exportBlocks:(rows:number[][])=>Buffer}
const home=fs.mkdtempSync(path.join(os.tmpdir(),"finch-roles-"))
let calls=0
const blank=path.join(home,"blank")
const data=path.join(home,"data")
function run(...lines:string[]){
  calls++
  return execFileSync(process.execPath,["--disable-warning=ExperimentalWarning",path.resolve("build/server.cjs"),"solo"],
    {cwd:home,env:{FINCH14B_HOME:home},timeout:30000,input:lines.concat("/quit").join("\n")+"\n",encoding:"utf8"}).trim().split("\n")
}
function probe(r:number[][],questions:string[][]){
 fs.writeFileSync(data,exportBlocks(r))
 const answers=run(...questions.flatMap(group=>["/import data",...group]))
 const lines:string[]=[]
 let n=0
 for(const group of questions){
   assert.match(answers[n],/^Snapshot loaded/)
   n+=group.length+1;lines.push(answers[n-1])
 }
 assert.equal(n,answers.length)
 return lines
}
try{
 fs.writeFileSync(blank,exportBlocks([]))
 const log=run("Faye called Fred.","Faye called Gill.","Who did Faye call for the dry run?",
   "No, it was Fred.","Who did Faye call for the dry run?","/export credit")
 assert.match(log[2],/Gill/);assert.match(log[4],/Fred/)
 const skill=readBlocks(fs.readFileSync(path.join(home,"credit"))).filter(b=>b[1]===Kind.Credit)
 assert.equal(skill.length,1)
 const fresh=[
    ["Maya drew a fern.","Maya drew a horse.","What did Maya draw for the dry run?"],
    ["Lee baked a roll.","Lee baked a pie.","What did Lee bake for the dry run?"],
    ["Lee baked a roll.","Lee baked a pie.","Lee baked a cake for the dry run.","What did Lee bake for the dry run?"],
    ["I dug a hole.","I dug a trench.","What did I dig last?"]
 ]
 const before=probe([],fresh),after=probe(skill,fresh)
 assert.match(before[0],/horse/);assert.match(after[0],/fern/)
 assert.match(before[1],/pie/);assert.match(after[1],/roll/)
 assert.match(after[2],/cake/);assert.deepEqual(after.slice(2),before.slice(2))
 const silent=skill.map(r=>r.map((v,j)=>j%3===2&&r[j-2]===0x72000000?0:v))
 assert.deepEqual(probe(silent,fresh),before)
 run("/import blank","Ned guides Lori.","Who is Lori's navigator?","No, Ned guides Lori.","/export role")
 const role=readBlocks(fs.readFileSync(path.join(home,"role"))).filter(b=>b[1]===Kind.Query)
 assert.equal(role.length,1)
 const tests=[["Ash guides Rita.","Rita guides Lou.","Who is Rita's navigator?"],
              ["Lou guides Rita.","Rita guides Ash.","Who is Rita's navigator?"]]
 const selected=probe(role,tests)
 assert.match(selected[0],/^Ash guides Rita/);assert.match(selected[1],/^Lou guides Rita/)
 assert.notDeepEqual(probe([],tests),selected)
 const reversed=role.map(r=>r.map((x,j)=>j%3===0&&x===0x73000001?0x73000000:x))
 assert.match(probe(reversed,tests)[0],/^Rita guides Lou/)
 run("/import blank","The lantern is inside a tent. The tent is on the hill. So the lantern is on the hill.","/export relation")
 const law=readBlocks(fs.readFileSync(path.join(home,"relation"))).filter(b=>b[1]===Kind.Implication)
 assert.equal(law.length,1)
 const cases=[["A doll is inside a case. The case is on a boat.","Is the doll on the boat?"]]
 assert.doesNotMatch(probe([],cases)[0],/^Yes\./)
 assert.match(probe(law,cases)[0],/^Yes\./)
 const use=run("/import blank","A somper stretches fabric.","A javel cuts fabric.","I want to stretch fabric. Which tool should I use?","Why that one?","/export tools")
 assert.match(use[3],/somper/);assert.match(use[4],/^Because a somper stretches fabric/)
 const tools=readBlocks(fs.readFileSync(path.join(home,"tools")))
 const muted=tools.map(b=>b.map((v,j)=>j%3===2&&b[j-2]===0x74000000?0:v))
 const req=[["What can I use to cut fabric?"]]
 assert.match(probe(tools,req)[0],/javel/)
 assert.doesNotMatch(probe(muted,req)[0],/I'd use/)
 const motion=run("/import blank","The scarf is on the hook.","I picked up the scarf and put it in a suitcase.","Where is the scarf now?","Where was the scarf before?")
 assert.match(motion[3],/in a suitcase/);assert.match(motion[4],/on the hook/)
 const dialogue=run("/import blank","I need to tell my aunt that my flight is delayed.","Shorter?","A roofer built the cabin. Three children found the cabin.","Who found the cabin?")
 assert.match(dialogue[2],/My flight is delayed/);assert.match(dialogue[4],/children found/)
 const compareRows=(name:string)=>readBlocks(fs.readFileSync(path.join(home,name)))
 const learned=run("/import blank","There are eight lanterns. Three lanterns smirkle.","The number of lanterns is five.","/export effects")
 const shift=compareRows("effects").filter(b=>b[1]===Kind.Change)
 assert.equal(shift.length,1,learned.join("\n"))
 const counts=[["There are seven apples.","Two apples smirkle.","How many apples are left?"]]
 assert.match(probe(shift,counts)[0],/Five apples/i)
 assert.match(probe([],counts)[0],/Seven apples/i)
 const sign=shift.map(b=>b.map((v,j)=>j%3===2&&b[j-2]===0x77000000?-v:v))
 assert.match(probe(sign,counts)[0],/Nine apples/i)
 run("/import blank","Mei greets Jin because Mei consults Dev and Dev invites Jin.","/export evidence")
 const join=compareRows("evidence").filter(b=>b[1]===Kind.Implication)
 assert.equal(join.length,1)
 const facts=["Don consults Amy. Amy invites Leo."]
 const probes=[[...facts,"Who greets Leo?"],[...facts,"Who greets Don?"],[...facts,"Amy doesn't invite Leo anymore.","Who greets Leo?"]]
 const direct=probe(join,probes)
 assert.match(direct[0],/^Don greets Leo because/)
 assert.doesNotMatch(direct[1],/^Leo greets Don/)
 assert.doesNotMatch(direct[2],/^Don greets Leo/)
 const swap=join.map(r=>r.map((x,j)=>j%3===0&&x===0x75000004?x+1:j%3===0&&x===0x75000005?x-1:x))
 const back=probe(swap,probes)
 assert.match(back[1],/^Leo greets Don because/)
 assert.doesNotMatch(back[0],/^Don greets Leo/)
 const local=run("/import blank","The crab is on the shore.","If the crab is in the bucket, where is the crab?","Where is the crab?")
 assert.match(local[2],/bucket/);assert.match(local[3],/shore/)
 const grammar=run("/import blank","When I search for the engine, ask me where is the engine.","When I search for the hammers, ask me where are the hammers.","/new","I search for the rockets.","/new","I search for the spoon.")
 assert.match(grammar[4],/^Where are the rockets/)
 assert.match(grammar[6],/^Where is the spoon/)
 const terms=run("/import blank","If Hana shows Miran the picture, Miran sees the picture.","Drew shows the picture to Layla.","Does Layla see the picture?","Does Drew see the picture?")
 assert.match(terms[3],/^Yes\. Layla sees the picture/)
 assert.doesNotMatch(terms[4],/^Yes\./)
 const gifts=run("/import blank","Joe sends Tim a parcel. Joe sends Bella a book.","What did Joe send Tim?","Who did Joe send the book to?")
 assert.match(gifts[2],/parcel/);assert.match(gifts[3],/Bella/)
 const general=run("/import blank","If Dana audits a ledger, Dana signs a ledger.","If Maya audits a letter, Maya signs a letter.","/export paired")
 const pair=compareRows("paired").filter(r=>r[1]===Kind.Implication)
 assert.equal(pair.length,2,general.join("\n"))
 const trial=[["Oli audits a register.","Does Oli sign the register?"]]
 assert.match(probe(pair,trial)[0],/^Yes\./)
 for(const single of pair)assert.doesNotMatch(probe([single],trial)[0],/^Yes\./)
 const view=run("/import blank","Alva puts the book inside the bag.","Reed moves the book onto the desk.","Where is the book?","Where will Alva look for the book first?","Alva sees the move.","Where does Alva think the book is?")
 assert.match(view[3],/desk/);assert.match(view[4],/bag/);assert.match(view[6],/desk/)
 const conflict=run("/import blank","If Amy sees a signal, Amy greets Liu.","If Amy hears a whistle, Amy does not greet Liu.","Sue sees a signal.","Sue hears a whistle.","Does Sue greet Liu?")
 assert.doesNotMatch(conflict[5],/^Yes\./)
 console.log("Verified",calls,"fresh CLI processes for cue selection, suppression, label priority, question direction and conditional transfer.")
}finally{fs.rmSync(home,{recursive:true,force:true})}
