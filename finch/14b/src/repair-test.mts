// Synthetic fixtures for local CLI learning and causal intervention.
import {execFileSync} from "node:child_process"
import {createRequire} from "node:module"
import {strict as assert} from "node:assert"
import * as fs from "node:fs"
import * as path from "node:path"
import * as os from "node:os"
const {Kind,readBlocks,exportBlocks}=createRequire(import.meta.url)(path.resolve("build/plastic.js")) as {
  Kind:Record<string,number>,readBlocks:(b:Buffer)=>number[][],exportBlocks:(r:number[][])=>Buffer}
const folder=fs.mkdtempSync(path.join(os.tmpdir(),"dialogue-"))
let count=0
function chat(blocks:number[][],lines:string[]){
 const home=fs.mkdtempSync(path.join(folder,"trial-"))
 fs.writeFileSync(path.join(home,"initial"),exportBlocks(blocks))
 const input=["/import initial",...lines,"/export result","/quit"].join("\n")+"\n"
 const [header,...replies]=execFileSync(process.execPath,["--disable-warning=ExperimentalWarning",path.resolve("build/server.cjs"),"solo"],{cwd:home,input,encoding:"utf8",env:{FINCH14B_HOME:home},timeout:30000}).trimEnd().split("\n")
 assert.match(header,/^Snapshot loaded/)
 assert.equal(replies.pop(),"Snapshot saved")
 assert.equal(replies.length,lines.length)
 count++
 return {replies,updated:readBlocks(fs.readFileSync(path.join(home,"result")))}
}
const remove=(a:number[][],k:number)=>a.filter(r=>r[1]!==k)
const select=(a:number[][],k:number)=>a.filter(r=>r[1]===k)
const mute=(a:number[][],axis:number,cap:number)=>a.map(r=>r.map((w,i)=>i%3===2&&r[i-2]>=axis&&r[i-2]<cap?0:w))
try{
 const probe=["I don't understand symmetry."]
 const before=chat([],probe)
 const lesson=chat([],["I don't understand speed.","Please ask for an example."])
 const skill=select(lesson.updated,Kind.Feedback)
 assert.equal(skill.length,1)
 const after=chat(skill,probe)
 assert.match(after.replies[0],/example of .symmetry/i)
 assert.notDeepEqual(before.replies,after.replies)
 assert.deepEqual(chat(remove(lesson.updated,Kind.Feedback),probe).replies,before.replies)
 assert.deepEqual(chat(mute(skill,0x79000000,0x7b000000),probe).replies,before.replies)
 const contrast=chat([],["I don't understand weight.","Try comparing two cases."])
 assert.match(chat(select(contrast.updated,Kind.Feedback),probe).replies[0],/compare two cases/)
 const unrelated=["Where is the park?"]
 assert.deepEqual(chat([],unrelated).replies,chat(skill,unrelated).replies)
 const ground=chat(skill,[...probe,"A fern has matching leaves on both sides."])
 assert.match(chat(ground.updated,["Give me an example of symmetry."]).replies[0],/matching leaves/)
 const cues=["An example of blixen is Nora moves a lamp.","Another example of blixen is Cal moves a desk."]
 const c=select(chat([],cues).updated,Kind.Example)
 const q=["Don moves a vase. Does that count as blixen?"]
 const full=chat(c,q)
 assert.match(full.replies[0],/tentatively call that blixen/)
 for(const b of c)assert.doesNotMatch(chat([b],q).replies[0],/tentatively/)
 assert.doesNotMatch(chat(mute(c,0x7b000000,0x7c000000),q).replies[0],/tentatively/)
 const counter=chat(c,["A counterexample of blixen is Ruth moves a sled.",...q])
 assert.doesNotMatch(counter.replies[1],/tentatively/)
 const source=chat([],["Suppose this is a story. My name is Hal."])
 const bare=chat(source.updated,["Hello."])
 const challenge=chat(source.updated,["Hello.","How do you know that?"])
 assert.deepEqual(challenge.updated,bare.updated)
 const repaired=chat(source.updated,["Hello.","How do you know that?","That was just an example."])
 assert.equal(select(repaired.updated,Kind.Feedback).length,1)
 assert.doesNotMatch(chat(repaired.updated,["Hello."]).replies[0],/\bHal\b/)
 assert.match(chat(remove(repaired.updated,Kind.Feedback),["Hello."]).replies[0],/\bHal\b/)
 const scope=select(repaired.updated,Kind.Feedback)
 const fictional=["Imagine a house. The vase is in the hall.","/new","Where is the vase?"]
 const direct=["The vase is in the hall.","/new","Where is the vase?"]
 assert.match(chat([],fictional).replies[2],/hall/)
 assert.doesNotMatch(chat(scope,fictional).replies[2],/hall/)
 assert.match(chat(scope,direct).replies[2],/hall/)
 const language=chat([],["Rosa halps Duane.","No, I meant Duane protects Rosa."])
 assert.match(chat(select(language.updated,Kind.Expression),["Jane halps Omar."]).replies[0],/Omar protects Jane/)
 const visit=select(chat([],["Lola guards Otto.","Who keeps watch over Otto?","In other words, who guards Otto?"]).updated,Kind.Expression)
 const novel=["Faye guards Gil.","Who keeps watch over Gil?","Who keeps watch over Ann?"]
 const alt=chat(visit,novel)
 assert.match(alt.replies[1],/Faye guards Gil/)
 assert.doesNotMatch(alt.replies[2],/Faye/)
 const directReply=chat([],novel)
 assert.notEqual(alt.replies[1],directReply.replies[1])
 assert.deepEqual(chat(mute(visit,0x7c000000,0x7d000000),novel).replies,directReply.replies)
 const note="Help me write a note to my dad."
 const guidance=select(chat([],[note,"I want to thank him for the books.","You could say: I loved the books. Thanks for thinking of me!"]).updated,Kind.Expression)
 const situation=["Help me write a note to my sister.","I want to thank her for the flowers."]
 assert.match(chat(guidance,situation).replies[1],/I loved the flowers\. Thanks for thinking/)
 assert.doesNotMatch(chat(guidance,situation.slice(1)).replies[0],/I loved/)
 assert.doesNotMatch(chat(mute(guidance,0x7e000000,0x7f000000),situation).replies[1],/I loved/)
 const reset=chat([],["The car is in the lot.","/new","Where is the car?","I was asking about another car.","Where is the car?","/new","Where is the car?"])
 assert.match(reset.replies[2],/lot/)
 assert.doesNotMatch(reset.replies[4],/lot/)
 assert.match(reset.replies[6],/lot/)
 const lessonRole=select(chat([],["A shuttle runs from Reno to Gallup. Where does the shuttle start?","Reno is the start."]).updated,Kind.Extraction)
 const different=["A shuttle runs from Lima to Cusco. Where does the shuttle start?"]
 assert.equal(lessonRole.length,1)
 assert.match(chat(lessonRole,different).replies[0],/Lima is the start/)
 assert.doesNotMatch(chat(mute(lessonRole,0x7f000000,0x7f400000),different).replies[0],/Lima is the start/)
 const firstCase="Jade helps Ro. Ro helps Jade. We call this a yint."
 const otherCase="Avi helps Cy. Cy helps Ned. That's a jol."
 const labels=select(chat([],[firstCase,otherCase]).updated,Kind.Comparison)
 assert.equal(labels.length,2)
 const testPair=["Gus helps Mei. Mei helps Gus. What do we call this?"]
 const thirdParty=["Gus helps Mei. Mei helps Eva. What do we call this?"]
 assert.match(chat(labels,testPair).replies[0],/yint/)
 assert.match(chat(labels,thirdParty).replies[0],/jol/)
 assert.doesNotMatch(chat(mute(labels,0x7f400000,0x7f800000),testPair).replies[0],/yint/)
 assert.doesNotMatch(chat(mute(labels,0x7f800000,0x80000000),thirdParty).replies[0],/jol/)
 const two=chat([],["Miles arranged the music. Cat sang the chorus.","Can you thank them both?"])
 assert.match(two.replies[1],/Miles.*arranging the music.*Cat.*singing the chorus/i)
 const names=chat([],["Sid expects the green carpet.","/new","Sid washed a rug.","What did Sid do?"])
 assert.match(names.replies[3],/washed a rug/)
 assert.doesNotMatch(names.replies[3],/carpet/)
 const activeRule=chat([],["If Dana trains Luis, Luis consults Dana.","Inez trains Kara.","/new","Who consults Inez?"])
 assert.match(activeRule.replies[3],/Kara consults Inez/)
 console.log("Verified",count,"independent CLI runs for conversational repair, control questions, feature muting, restoration and cross-topic transfer.")
}finally{fs.rmSync(folder,{recursive:true,force:true})}
