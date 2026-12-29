import * as fs from "node:fs"
import * as path from "node:path"
import * as os from "node:os"
import * as http from "node:http"
import {spawn,spawnSync} from "node:child_process"
import {createHash} from "node:crypto"
import {DatabaseSync} from "node:sqlite"
import {createInterface} from "node:readline/promises"
import type {Trace} from "./types"
import {tokens} from "./types"
import {Context} from "./encode"
import {exposure,readout} from "./exposure"
import {Kind} from "./plastic"
import {converse} from "./dialogue"
import {Work,empty,unpack,exportBlocks,readBlocks,Sparse} from "./plastic"
import {LiveWeights,LiveStatus} from "./live"

const home=path.resolve(process.env.FINCH14B_HOME||path.join(os.homedir(),".finch-14b"))
const port=Number(process.env.FINCH14B_PORT||49345)
const host=Object.values(os.networkInterfaces()).flat().find(x=>x?.internal&&x.family==="IPv4"&&x.address.startsWith("127."))?.address
if(!host||port<1024||port>65535||!Number.isInteger(port))throw Error("Local IPv4 and a valid port are required.")
const origin="http://"+host+":"+port,profile=createHash("sha256").update(home).digest("hex")
type Turn={id:number,user:string,trace:Trace&{weights?:string},temp:number}
type Event={kind:"study",block:Sparse}|{kind:"import",blocks:Sparse[]}|{kind:"say",turn:Turn}|{kind:"new"}|{kind:"forget",index:number}
type Msg={payload?:string,op:string,text?:string,prefix?:string,id?:number,version?:number,temp?:number,index?:number,model?:string,warning?:string,name?:string,value?:number|"reset"}
type Snapshot={version:number,undo:boolean,redo:boolean,chat:number,turns:Turn[],lessons:{a:string,r:string,b:string}[],live:LiveStatus}
class Journal {
 private db:DatabaseSync
 private store:Work=empty()
 private turns:Turn[]=[]
 private chat=1
 private head=0
 private version=0
 private end=0
 private get lex(){return this.weights.lex}
 constructor(private weights:LiveWeights){
   fs.mkdirSync(home,{mode:0o700,recursive:true})
   this.db=new DatabaseSync(path.join(home,"memory.sqlite"))
   this.db.exec("PRAGMA journal_mode=WAL;PRAGMA synchronous=FULL;PRAGMA busy_timeout=3000;CREATE TABLE IF NOT EXISTS log(id INTEGER PRIMARY KEY,item TEXT);CREATE TABLE IF NOT EXISTS cursor(id INTEGER PRIMARY KEY,head INTEGER,revision INTEGER);INSERT OR IGNORE INTO cursor VALUES(1,0,0);")
   this.restore()
 }
 close(){this.db.close()}
 private reset(){this.chat=1;this.turns=[];this.store=empty()}
 private restore(){
   const p=this.db.prepare("SELECT head,revision FROM cursor WHERE id=1").get()!
   this.head=Number(p.head);this.version=Number(p.revision)
   this.end=Number(this.db.prepare("SELECT IFNULL(MAX(id),0) AS n FROM log").get()!.n)
   this.reset()
   for(const row of this.db.prepare("SELECT item FROM log WHERE id<=? ORDER BY id").iterate(this.head))this.ingest(JSON.parse(String(row.item)))
 }
 private ingest(event:Event){
   if(event.kind==="study"){this.store={...this.store,blocks:this.store.blocks.concat([event.block])};return}
   if(event.kind==="new"){this.chat++;this.turns=[];this.store={blocks:this.store.blocks,focus:{}};return}
   if(event.kind==="import"){this.chat++;this.turns=[];this.store={blocks:event.blocks,focus:{}};return}
   if(event.kind==="forget"){this.store={blocks:this.store.blocks.filter((_,i)=>i!==event.index),focus:{}};return}
   this.store={blocks:this.store.blocks.concat(event.turn.trace.updates??[]),focus:event.turn.trace.focus??{}}
   this.turns.push(event.turn);if(this.turns.length>52)this.turns.shift()
 }
 private before(id:number){
   if(!this.turns.some(t=>t.id===id))throw Error("That turn is no longer available.")
   const s=this.store,chat=this.chat,turns=this.turns
   this.reset()
   try{
     for(const row of this.db.prepare("SELECT item FROM log WHERE id<? ORDER BY id").iterate(id))this.ingest(JSON.parse(String(row.item)))
     return this.store
   }finally{this.store=s;this.chat=chat;this.turns=turns}
 }
 private status(){return {version:this.version,undo:this.head>0,redo:this.head<this.end,chat:this.chat,turns:this.turns.length,lessons:this.store.blocks.length,live:this.weights.live}}
 private lessons(){
   return this.store.blocks.map(b=>{
     if(b[1]===Kind.Feedback){
       const signed=b.filter((_,i)=>i>2&&i%3===2)
       return {a:"Feedback",r:"reweighted",b:signed.filter(n=>n>0).length+" positive and "+signed.filter(n=>n<0).length+" negative connections"}
     }
     if(b[1]===Kind.Reading)return {a:"Reading",r:"adjusted",b:String(b.length/3-1)+" lexical connections"}
     const f=unpack(this.lex,b)
     if(b[1]===Kind.Edit)return {a:f.a||"Insert",r:"→",b:f.b||"delete",reason:"Change in context"}
     if(b[1]===Kind.Link)return {a:"Register",r:"heard",b:String((b.length-3)/6)+" choices of wording"}
     if(b[1]===Kind.Demonstration)return {a:"Partner",r:"demonstrated",b:f.b,reason:"Associates the earlier situation with the partner’s response."}
     if(b[1]===Kind.Schema)return {a:f.a,r:f.v,b:f.b,reason:"A partner contribution with pointers into the current or previous situation."}
     if(b[1]===Kind.Path)return {a:f.a,r:f.v,b:f.b,reason:"An ordered relation between event roles."}
     if(b[1]===Kind.Reward)return {a:f.a,r:f.v,b:f.b,reason:"Context and predicted changes in the next turn, including pursuit and repair."}
     if(b[1]===Kind.Effect)return {a:f.a,r:f.v,b:f.b,reason:"Reaction to a previous Finch contribution, with context."}
     if(b[1]===Kind.Voice)return {a:"Observation",r:"aligned",b:f.b,reason:"A partner utterance associated with roles from the preceding context."}
     if(b[1]===Kind.Sequence)return {a:"Continuation",r:"synthesized",b:f.b,reason:"Learned word transitions and attention to new arguments."}
     if(b[1]===Kind.Outcome)return {a:"Reaction",r:f.v,b:f.b,reason:"Signed credit for a chosen continuation."}
     if(b[1]===Kind.Interest)return {a:f.a,r:f.v,b:f.b,reason:"This preference changes the score of a conversational move in a similar setting."}
     if(b[1]===Kind.Reply||b[1]===Kind.Inquiry)return {a:b[1]===Kind.Reply?"Demonstration":"Inquiry",r:f.v,b:f.b,reason:"Greek letters mark words supplied by the next situation."}
     return {a:f.a,r:f.v,b:[f.b,f.extra].filter(Boolean).join(" "),reason:f.why}
   })
 }
 private view():Snapshot{return {...this.status(),turns:this.turns,lessons:this.lessons()}}
 request(d:Msg){
   const {op}=d
   const live=this.weights.refresh(op==="reload")
   if(op==="reload"){
     if(live.error)throw Error(live.error)
     return live
   }
   if(op==="weights")return this.weights.list()
   if(op==="tune")return this.weights.tune(d.name??"",d.value,d.model)
   if(op==="view")return this.view()
   if(op==="changes"){
     if(this.version!==d.version)return this.view()
     if(d.model!==undefined&&(d.model!==live.id||d.warning!==live.error))return {live}
     return null
   }
   if(op==="status")return this.status()
   if(op==="stats")return this.lex.stats()
   if(op==="memory")return this.lessons()
   if(op==="export")return {payload:exportBlocks(this.store.blocks).toString("base64")}
   if(d.version!==undefined&&d.version!==this.version)throw Error("The shared chat changed. Refresh and try again.")
   let next=this.head+1,event:Event|undefined
   if(["say","read","try","replay","complete","score"].includes(op)){
     const turn=d.id===undefined?op==="replay"?this.turns.at(-1):undefined:this.turns.find(t=>t.id===d.id)
     if(!turn&&(op==="replay"||d.id!==undefined))throw Error("That turn is no longer available.")
     const text=turn?.user??String(d.text??"").trim()
     const raw=op==="complete"||op==="score"
     const prefix=raw?text:op==="try"?String(d.prefix??""):""
     if((!text&&op!=="complete")||text.length>4096||tokens(text).length>128||prefix.length>1500||tokens(prefix).length>48)throw Error("Use 1 to 128 input tokens and up to 48 prefix tokens.")
     const temp=op!=="replay"&&d.temp===.75?.75:0
     const state=op==="read"||raw?{blocks:this.store.blocks,focus:{}}:turn?this.before(turn.id):this.store
     const trace={...(raw?new Context(this.lex,{lessons:[]}).generate("",prefix,op==="score"?0:temp,Math.random,op==="score"?tokens(prefix).length:108,readout(this.lex,state.blocks)):converse(this.lex,state,text,prefix,temp)),weights:live.id}
     if(op==="score"){
       const items=trace.steps.map(s=>({token:s.token,probability:s.chosen.p,bits:-Math.log2(s.chosen.p),unknown:s.id===this.lex.m.lm.unk}))
       const bits=items.reduce((a,t)=>a+t.bits,0)
       return {items,bits,bitsPerToken:bits/items.length}
     }
     if(op!=="say")return trace
     event={kind:"say",turn:{user:text,trace,temp,id:next}}
   }else if(op==="study"&&typeof d.text==="string"&&d.text.trim()){
     const block=exposure(this.lex,d.text)
     event={kind:"study",block}
   }else if(op==="import")event={kind:"import",blocks:readBlocks(Buffer.from(d.payload??"","base64"))}
   else if(op==="new")event={kind:"new"}
   else if(op==="forget"&&Number.isInteger(d.index)&&this.store.blocks[d.index!])event={kind:"forget",index:d.index!}
   else if(op==="undo"&&this.head)next=this.head-1
   else if(op==="redo"&&this.end>this.head)next=this.head+1
   else throw Error("Action unavailable.")
   const db=this.db
   db.exec("BEGIN IMMEDIATE")
   try{
     if(event){
       db.prepare("DELETE FROM log WHERE id>?").run(this.head)
       db.prepare("INSERT INTO log(id,item) VALUES(?,?)").run(next,JSON.stringify(event))
     }
     if(db.prepare("UPDATE cursor SET head=?,revision=revision+1 WHERE id=1 AND revision=?").run(next,this.version).changes!==1)throw Error("The journal is open elsewhere. Restart this service.")
     db.exec("COMMIT")
   }catch(e){db.exec("ROLLBACK");this.restore();throw e}
   if(event){this.head=this.end=next;this.version++;this.ingest(event)}else this.restore()
   return this.view()
 }
}
function serve(){
 process.umask(0o077)
 let journal:Journal|undefined
 const resources:Record<string,[string,string]>={"/":["index.html","text/html"],"/browser.js":["browser.js","text/javascript"],"/style.css":["style.css","text/css"]}
 const server=http.createServer(async(req,res)=>{
   function send(status:number,body:unknown){res.writeHead(status,{"Content-Type":"application/json"});res.end(JSON.stringify(body))}
   res.setHeader("Cache-Control","no-store");res.setHeader("X-Content-Type-Options","nosniff")
   res.setHeader("Referrer-Policy","no-referrer");res.setHeader("Content-Security-Policy","default-src 'none'; connect-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; frame-ancestors 'none'; form-action 'none'; base-uri 'none'")
   const u=req.url??""
   if(req.headers.host!==host+":"+port||req.headers.origin&&req.headers.origin!==origin||u!=="/"&&["same-site","cross-site"].includes(req.headers["sec-fetch-site"]??""))return send(403,"Local clients only")
   if(req.method==="GET"&&u==="/health")return send(200,{profile,app:"finch-14b",live:true})
   if(req.method==="GET"&&Object.hasOwn(resources,u)){
     const [file,mime]=resources[u]
     res.writeHead(200,{"Content-Type":mime+";charset=utf-8"})
     fs.createReadStream(path.join(__dirname,file)).on("error",()=>res.destroy()).pipe(res);return
   }
   if(req.method!=="POST"||u!=="/rpc"||req.headers["x-finch14"]!=="1"||req.headers["content-type"]!=="application/json")return send(404,"Unavailable")
   try{
     const data:Buffer[]=[];let n=0
     for await(const raw of req){n+=raw.length;if(n>(!req.headers.origin&&req.headers["x-cli"]==="1"?256*1024*1024:65536))throw Error("Message too long.");data.push(raw)}
     const d=JSON.parse(Buffer.concat(data).toString("utf8")) as Msg
     if(d.op==="stop"&&!req.headers.origin&&req.headers["x-cli"]==="1"){send(200,"Stopped");return stop()}
     if(d.op==="tune"&&req.headers["x-cli"]!=="1"&&(!d.model||req.headers.origin!==origin))return send(403,"Select a weight in this profile.")
     send(200,journal!.request(d))
   }catch(e){send(400,e instanceof Error&&e.message.length<200&&!("code" in e)?e.message:"Message rejected.")}
 })
 let closing=false
 function stop(){if(closing)return;closing=true;server.close(()=>{journal?.close();process.exit(0)});server.closeIdleConnections()}
 process.on("SIGTERM",stop);process.on("SIGINT",stop)
 server.on("error",()=>{console.error("Could not start the local Finch 14b service.");process.exitCode=1})
 server.listen(port,host,()=>{
   journal=new Journal(new LiveWeights(path.join(__dirname,"../weights.json"),path.join(home,"tuning.json")))
   console.log("Finch 14b · "+origin)
 })
}
async function ready(){
 try{
   const h=await fetch(origin+"/health",{redirect:"error",signal:AbortSignal.timeout(1500)})
   const t=await h.json() as {profile:string,app:string}
   if(t.app!=="finch-14b"||t.profile!==profile)throw Error("This port serves another profile.")
   return true
 }catch(e){
   if((e as {cause?:{code?:string}}).cause?.code==="ECONNREFUSED")return false
   throw e
 }
}
async function rpc<T>(d:Msg){
 const res=await fetch(origin+"/rpc",{method:"POST",body:JSON.stringify(d),headers:{"content-type":"application/json","x-finch14":"1","x-cli":"1"},redirect:"error",signal:AbortSignal.timeout(15000)})
 const obj=await res.json()
 if(!res.ok)throw Error(String(obj))
 return obj as T
}
async function main(){
 const args=process.argv.slice(2),json=args.includes("--json"),temp=args.includes("--sample")?.75:0
 const [op="chat",...a]=args.filter(t=>t!=="--json"&&t!=="--sample")
 if(op==="help"||op==="--help")return console.log('Finch 14b · chat, solo, web, study FILE, export FILE, import FILE, say "…", read "…", complete "…", score "…", try "question" "prefix", memory, forget N, new, undo, redo, stats, status, serve, stop.\nLive weights · weights [filter], tune NAME VALUE|reset, replay [turn ID], reload. Options --sample and --json.')
 if(op==="serve")return serve()
 const direct=op==="solo"||args.includes("--direct")
 const journal=direct?new Journal(new LiveWeights(path.join(__dirname,"../weights.json"),path.join(home,"tuning.json"))):undefined
 async function request<T>(msg:Msg):Promise<T>{return journal?journal.request(msg) as T:rpc<T>(msg)}
 if(!direct){
 if(!await ready()){
   if(op==="stop")return
   spawn(process.execPath,["--disable-warning=ExperimentalWarning",__filename,"serve"],{detached:true,stdio:"ignore"}).unref()
   for(let j=0;j<60;j++){await new Promise(r=>setTimeout(r,100));if(await ready())break}
   if(!await ready())throw Error("Run ./finch serve to see the startup error.")
 }
 if(op==="start")return console.log(origin)
 if(op==="web"){spawnSync(process.platform==="darwin"?"open":"xdg-open",[origin]);return console.log(origin)}
 }
 async function run(op:string,a:string[]){
   a=a.filter(t=>t!=="--direct")
   if(op==="study"){
     if(!a[0])throw Error("Supply a text file to study.")
     const data=fs.readFileSync(a[0],"utf8")
     if(!data.trim())throw Error("Empty text.")
     let chunk="",chunks=0
     async function commit(){
       if(!chunk)return
       await request({op,text:chunk});chunks++;chunk=""
     }
     for(const line of data.split(/(?<=[.!?])\s+|\n+/)){
       if(!line.trim())continue
       if(line.length>7500)throw Error("Divide long paragraphs at sentence boundaries.")
       if(chunk.length+line.length>7500)await commit()
       chunk+=line+"\n"
     }
     await commit()
     console.log("Learned lexical associations from",chunks,"reading blocks.")
     return
   }
   if(op==="export"||op==="import"){
     if(!a[0])throw Error("Supply a snapshot filename.")
     if(op==="export"){
       const b=await request<{payload:string}>({op})
       fs.writeFileSync(a[0],Buffer.from(b.payload,"base64"),{flag:"wx",mode:0o600})
     }else await request({op,payload:fs.readFileSync(a[0]).toString("base64")})
     return console.log("Snapshot "+(op==="export"?"saved":"loaded into a new chat"))
   }
   const d:Msg={op,text:op==="try"?a[0]:a.join(" "),temp,prefix:op==="try"?a[1]:undefined,index:op==="forget"?Number(a[0])-1:undefined}
   if(op==="tune"){
     if(a.length!==2||!a[1].trim()||a[1]!=="reset"&&!Number.isFinite(Number(a[1])))throw Error("Use tune NAME VALUE or tune NAME reset.")
     d.name=a[0];d.value=a[1]==="reset"?"reset":Number(a[1])
   }
   if(op==="replay"&&a.length)d.id=Number(a[0])
   if(op==="weights"){
     const {items,live}=await request<ReturnType<LiveWeights["list"]>>(d)
     const q=a.join(" ").toLowerCase()
     const matches=items.filter(s=>(s.name+" "+s.label).toLowerCase().includes(q))
     if(json)return console.log(JSON.stringify({live,items:matches}))
     if(live.error)console.error(live.error)
     for(const s of matches)console.log(s.name.padEnd(23),String(s.value).padStart(8),s.value!==s.base?"*":" ",s.label)
     return
   }
   const obj=await request<any>(d)
   const t:Trace|undefined=op==="say"?obj.turns.at(-1).trace:obj.steps?obj:undefined
   if(json)return console.log(JSON.stringify(op==="say"?t:obj))
   if(op==="tune"||op==="reload")console.log("Active "+obj.id.slice(0,12)+" · "+obj.edits+" adjusted · chat unchanged")
   else if(op==="score"){
     for(const item of obj.items)console.log(item.token+(item.unknown?" (unknown)":"")+"    "+item.bits.toFixed(2)+" bits")
     console.log(obj.bitsPerToken.toFixed(2)+" bits per token")
   }else if(t){
     console.log(t.reply)
     if(op==="try"||op==="complete"){
       const step=t.steps.find(x=>!x.forced)
       if(step)console.log(step.alternatives.filter(x=>x.p>.0005).map(x=>x.word+" "+(x.p*100).toFixed(1)+"%").join("    "))
     }
   }else if(op==="memory")console.log(obj.map((x:{a:string,r:string,b:string,reason?:string},i:number)=>(i+1)+". "+x.a+" · "+x.r+" · "+x.b+(x.reason?" ← "+x.reason:"")).join("\n")||"No lessons yet.")
   else if(obj.turns instanceof Array)console.log("Chat "+obj.chat+" · "+obj.turns.length+" turns · "+obj.lessons.length+" lessons")
   else console.log(obj)
 }
 if(op!=="chat"&&op!=="solo")return run(op,a)
 const rl=createInterface({input:process.stdin,output:process.stdout,terminal:!!process.stdin.isTTY})
 if(process.stdin.isTTY)console.log("Finch 14b   "+(direct?"local":origin)+"    /new   /memory   /undo   /weights   /tune   /replay   /quit")
 for await(const line of rl){
   if(line==="/quit")break
   if(!line.trim())continue
   try{if(line.startsWith("/")){const [f,...p]=line.slice(1).split(" ");await run(f,p)}else await run("say",[line])}catch(e){console.error((e as Error).message)}
 }
 rl.close();journal?.close()
}
main().catch(e=>{console.error(e.message);process.exitCode=1})
