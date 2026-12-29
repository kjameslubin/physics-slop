// Only the service owns these slots. Inference and publication both run
// synchronously on the same event loop, so a turn always sees one revision.
import * as fs from "node:fs"
import {createHash,randomUUID} from "node:crypto"
import {Lexicon} from "./encode"
import {Model,Pair,Op} from "./types"

type Slot={name:string,label:string,base:number,write:(v:number)=>void}
type Base={lex:Lexicon,hash:string,layout:string,slots:Map<string,Slot>}
type Patch=Record<string,number>
export type LiveStatus={id:string,base:string,edits:number,error:string}
const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex")
const stamp=(file:string)=>{
 const s=fs.statSync(file,{throwIfNoEntry:false,bigint:true})
 return s?[s.ino,s.size,s.mtimeNs,s.ctimeNs].join("-"):"missing"
}
function check(v:unknown,key:string):asserts v is number{
 if(typeof v!=="number"||!Number.isFinite(v)||Math.abs(v)>1024||key==="decay"&&Math.abs(v)>1)
   throw Error("Use a finite weight from −1024 to 1024, or −1 to 1 for decay.")
}

// Only gains, thresholds and biases are writable. No IDs, words, facts,
// instructions, connectivity or the address arithmetic in the encoder.
function catalog(m:Model){
 const slots=new Map<string,Slot>()
 function add(name:string,label:string,base:number,write:(v:number)=>void){
   check(base,name)
   if(slots.has(name))throw Error("Duplicate coefficient.")
   slots.set(name,{name,label,base,write})
 }
 function terms(name:string,weights:Pair[],labels:string[]){
   if(labels.length!==weights.length)throw Error("Incompatible projection.")
   weights.forEach((t,i)=>add(name+"."+labels[i],name+" · "+labels[i],t[1],v=>t[1]=v))
 }
 for(const [k,v] of Object.entries(m.dialogue??{}))add("dialogue."+k,"Conversation · "+k,v,x=>m.dialogue![k]=x)
 const {category,judge}=m.semantic
 terms("category",category.layers[0][2],["noun","adjective","position","width","boundary","known","learned"])
 terms("judge",judge.layers[5][2],["head","topic","match","duplicates","detail","learned","wrong","why","definition","example","evidence","continue"])
 for(const [name,a] of [["category",category],["judge",judge]] as const){
   const last=a.layers.at(-1)!
   if(last[0]!==Op.Attend)throw Error("Incompatible attention.")
   add(name+".threshold",name+" · selection threshold",last[1],v=>last[1]=v)
 }
 // These are the score projections in hearing.ts. Other linear units
 // also carry discrete addresses, which must stay integral.
 const score=(i:number,key:string,labels:string[])=>{
   const layer=m.attention.layers[i]
   if(layer[0]!==Op.Linear)throw Error("Incompatible attention scores.")
   terms(key,layer[2],labels)
   add(key+".bias",key+" · bias",layer[1],v=>layer[1]=v)
 }
 score(76,"topic",["noun","article","width","known","position","reference"])
 score(18,"verb",["copula","first","position"])
 score(40,"question",["position"])
 score(79,"order",["position"])
 score(193,"name",["afterVerb","last"])
 terms("relation",m.cues.scoring[0],["requested","cause","definition","classCause","plain","action","other"])
 const net=m.net,outputs=new Map(net.outputs.map(([p,id,tag])=>[id,{p,label:net.ports[tag-1]}]))
 const fixed=new Map(m.lm.constants.map(([p,t])=>[p,m.words[t]]))
 net.calc.forEach((row,i)=>{
   const output=outputs.get(row[0]),key="decoder."+i
   const label=output?output.label+" · "+(fixed.get(output.p)??"port "+output.p):"unit "+row[0]
   add(key+".bias",label+" · bias",row[2],v=>row[2]=v)
   row[3].forEach((t,j)=>add(key+"."+j,label+" ← unit "+t[0],t[1],v=>t[1]=v))
 })
 const classes=["other","punctuation","article","noun","verb","adjective","adverb"]
 net.transition.forEach((row,i)=>row.forEach((v,j)=>add("transition."+i+"."+j,classes[i]+" → "+classes[j],v,x=>row[j]=x)))
 add("decay","Lexical decay",net.decay,v=>net.decay=v)
 return slots
}

function load(file:string,previous?:Base):Base{
 const info=fs.statSync(file)
 if(!info.isFile()||info.size>80*1024*1024)throw Error("Invalid model file.")
 const bytes=fs.readFileSync(file),hash=digest(bytes)
 if(previous?.hash===hash)return previous
 const m:Model=JSON.parse(bytes.toString("utf8"))
 if(m.version!=="13.0"||m.words.length!==m.net.tokenBias.length||m.words.length!==m.lm.prior.length||
    !m.net.tokenBias.every((v)=>Number.isFinite(v)&&Math.abs(v)<=1024)||
    !m.lm.prior.every((v)=>Number.isFinite(v)&&Math.abs(v)<=1024))throw Error("Incompatible vocabulary.")
 const slots=catalog(m)
 // Hash everything except the allowed numeric changes. This uses a private
 // candidate, never the network currently serving queries.
 for(const s of slots.values())s.write(0)
 const layout=digest(JSON.stringify({...m,net:{...m.net,tokenBias:[]},lm:{...m.lm,prior:[]}}))
 if(previous&&previous.layout!==layout)throw Error("Model layout changed. Restore compatible weights or restart with a compatible profile.")
 for(const s of slots.values())s.write(s.base)
 return {lex:new Lexicon(m),hash,layout,slots}
}
function parse(raw:unknown,base:Base){
 if(!raw||typeof raw!=="object"||Array.isArray(raw))throw Error("Expected a map of numerical weights.")
 const patch:Patch=Object.create(null)
 for(const [name,v] of Object.entries(raw).sort(([a],[b])=>a<b?-1:a>b?1:0)){
   const slot=base.slots.get(name)
   if(!slot)throw Error("Unknown coefficient. See ./finch weights.")
   check(v,name)
   if(v!==slot.base)patch[name]=v
 }
 return patch
}
function save(file:string,patch:Patch){
 const tmp=file+"."+randomUUID()+".tmp"
 try{
   fs.writeFileSync(tmp,JSON.stringify(patch,null,2)+"\n",{mode:0o600,flag:"wx"})
   fs.renameSync(tmp,file)
 }finally{fs.rmSync(tmp,{force:true}) /* temporary file if the rename failed */}
}

export class LiveWeights{
 private base:Base
 private patch:Patch={}
 private seen=""
 private accepted=""
 private status:LiveStatus
 constructor(private file:string,private tuning:string){
   this.accepted=stamp(file)
   this.base=load(file)
   this.status={base:this.base.hash,id:this.base.hash,edits:0,error:""}
   this.refresh()
 }
 get lex(){return this.base.lex}
 get live(){return this.status}
 private stamps(){return stamp(this.file)+"|"+stamp(this.tuning)}
 private publish(base:Base,patch:Patch,stamps:string){
   const edits=Object.keys(patch).length,id=edits?digest(base.hash+"\n"+JSON.stringify(patch)):base.hash
   for(const name of Object.keys(this.patch)){
     const s=base.slots.get(name)!
     s.write(s.base)
   }
   for(const [name,value] of Object.entries(patch))base.slots.get(name)!.write(value)
   this.base=base;this.patch=patch;this.seen=stamps;this.accepted=stamps.split("|")[0]
   this.status={base:base.hash,id,edits,error:""}
 }
 refresh(force=false){
   let stamps="",stage="weights.json"
   try{
     stamps=this.stamps()
     if(!force&&stamps===this.seen)return this.live
     const [model,tuning]=stamps.split("|")
     const base=force||model!==this.accepted?load(this.file,this.base):this.base
     stage="tuning.json"
     let raw:unknown={}
     if(tuning!=="missing"){
       const s=fs.statSync(this.tuning)
       if(!s.isFile()||s.size>1024*1024)throw Error("Invalid tuning file.")
       raw=JSON.parse(fs.readFileSync(this.tuning,"utf8"))
     }
     const patch=parse(raw,base)
     if(this.stamps()!==stamps)throw Error("Save in progress.")
     this.publish(base,patch,stamps)
   }catch(e){
     this.seen=stamps
     const why=e instanceof SyntaxError?"Invalid JSON.":e instanceof Error&&!('code' in e)&&!(e instanceof TypeError)?e.message:"Cannot read compatible weights."
     this.status={...this.live,error:stage+" · "+why+" Last good weights still active."}
   }
   return this.live
 }
 list(){
   return {live:this.live,items:Array.from(this.base.slots.values(),({name,label,base})=>({name,label,base,value:this.patch[name]??base}))}
 }
 tune(name:string,value:unknown,expected?:string){
   this.refresh()
   if(this.live.error)throw Error(this.live.error)
   if(expected!==undefined&&expected!==this.live.id)throw Error("Weights changed. Reopen Live weights.")
   if(!this.base.slots.has(name))throw Error("Unknown coefficient. See ./finch weights.")
   const patch={...this.patch}
   if(value==="reset")delete patch[name]
   else{check(value,name);patch[name]=value}
   const clean=parse(patch,this.base)
   if(this.stamps()!==this.seen)throw Error("Files changed. Try again.")
   save(this.tuning,clean)
   this.refresh()
   if(this.live.error)throw Error(this.live.error)
   return this.live
 }
}
