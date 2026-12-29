namespace App {
 type Guess={word:string,p:number,logit:number,link:number,feature:string}
 type Trace={updates?:number[][],weights?:string,analysis?:{task:string,from:string,support:string[],terms:string[]},target?:{pending?:unknown},reply:string,words:number,lesson?:{a:string,parent?:string},finished:boolean,steps:{id:number,token:string,alternatives:Guess[],chosen:Guess,rest:number,entropy:number,signals:[string,number][],forced:boolean}[],relations:{a:string,b:string,r:string,source:string,strength:number}[],cues:[string,number][]}
 type Live={id:string,base:string,edits:number,error:string}
 type Weight={name:string,label:string,base:number,value:number}
 type Turn={id:number,user:string,trace:Trace,temp:number}
 type View={version:number,chat:number,undo:boolean,redo:boolean,turns:Turn[],lessons:{a:string,r:string,b:string,reason?:string}[],live:Live}
 type Stats={words:number,nouns:number,senses:number,descriptions:number,associations:number,encoder:number,relations:number,features:number,memory:number,notice:string}
 const el=(id:string)=>document.getElementById(id)!
 const btn=(id:string)=>el(id) as HTMLButtonElement
 const dlg=(id:string)=>el(id) as HTMLDialogElement
 const make=<K extends keyof HTMLElementTagNameMap>(tag:K,text="",cls="")=>{
   const node=document.createElement(tag);node.textContent=text;node.className=cls;return node
 }
 const say=(id:string,s:string)=>el(id).textContent=s
 const fmt=(x:number)=>x.toLocaleString("en-US")
 const text=el("text") as HTMLTextAreaElement,lead=el("lead") as HTMLInputElement
 const mode=el("mode") as HTMLSelectElement,slider=el("step") as HTMLInputElement
 const mobile=()=>matchMedia("(max-width:800px)").matches
 const coeff=el("coeff") as HTMLSelectElement,amount=el("amount") as HTMLInputElement,filter=el("filter") as HTMLInputElement
 let catalog:Weight[]=[],editing="",lastName="",completionPrefix="",adjusting=false
 let state:View,trace:Trace,original:Trace,turn:Turn|undefined,position=0,timer=0,busy=false,revision=0
 const error=(e:unknown)=>{say("message",e instanceof Error?e.message:String(e))}
 async function rpc<T>(op:string,data:object={}):Promise<T>{
   const r=await fetch("/rpc",{method:"POST",headers:{"Content-Type":"application/json","x-finch14":"1"},body:JSON.stringify({op,...data}),redirect:"error",cache:"no-store",signal:AbortSignal.timeout(12000)})
   const obj=await r.json()
   if(!r.ok)throw Error(obj)
   return obj as T
 }
 function controls(){
   const n=(text.value.match(/\S+/g)??[]).length
   btn("send").disabled=busy||!state||!n||n>128
   btn("undo").disabled=busy||!state?.undo;btn("redo").disabled=busy||!state?.redo
   say("count",n?n+" words":"")
 }
 async function update(op:string,data:object={}){
   if(busy)return
   busy=true;controls();say("message","")
   try{
     const result=await rpc<View>(op,{...data,version:state.version})
     if(op==="say"){text.value="";text.focus()}
     show(result)
     if(dlg("learn").open)learning()
   }catch(e){error(e)}
   finally{busy=false;controls()}
 }
 function visible(on:boolean){
   document.body.classList.toggle("quiet",!on);btn("lab").setAttribute("aria-pressed",String(on))
   if(!on)stop()
 }
 function stop(){window.clearInterval(timer);timer=0;say("play","▶")}
 function join(words:string[]){return words.join(" ").replace(/ ([.,:;!?])/g,"$1").replace(/(^|[.!?] )\p{L}/gu,x=>x.toUpperCase())}
 const word=(w:string)=>w==="∎"?"End":w
 const frac=(p:number)=>p>0&&p<.0005?"<0.1%":(p*100).toFixed(1)+"%"
 function paint(n:number){
   position=n;slider.value=String(n)
   say("stepnum",(n+1)+" / "+trace.steps.length)
   const step=trace.steps[n],pick=step.chosen
   say("index",step.forced?"Supplied word":step.id===1?"End of reply":"Next word")
   say("size",fmt(trace.words)+" tokens")
   const surface=el("prefix"),before=join(trace.steps.slice(0,n).map(t=>t.token))
   surface.replaceChildren(document.createTextNode(before+(before&&!/^[.!?]$/.test(step.token)?" ":"")),make("b",word(step.token)))
   el("bars").replaceChildren()
   for(const g of step.alternatives.filter((a,i)=>i===0||a.p>.00005)){
     const bar=make("button","","bar"+(g.word===step.token?" active":""))
     const track=make("span"),fill=make("i");fill.style.width=(100*g.p)+"%";track.append(fill)
     bar.append(make("em",word(g.word)),track,make("code",frac(g.p)))
     bar.disabled=g.word===step.token||n>=47
     bar.title=word(g.word)+" · "+g.feature+" · logit "+g.logit.toFixed(2)
     bar.onclick=()=>trial(g.word);el("bars").append(bar)
   }
   el("caption").replaceChildren(make("span",pick.feature+" · "+frac(pick.p)),make("span",step.entropy.toFixed(2)+" bits · rest "+frac(step.rest)))
   el("chips").querySelectorAll("button").forEach((b,i)=>{b.className=i===n?"hot":i<n?"used":"";b.setAttribute("aria-pressed",String(n===i))})
   const rows=el("facts");rows.replaceChildren()
   for(const [i,r] of trace.relations.entries()){
     if(i>=8&&pick.link!==i)continue
     const row=make("div","","fact"+(pick.link===i?" selected":""))
     row.append(make("strong",r.a),make("b",r.r),make("strong",r.b),make("small",r.source+" · "+r.strength.toFixed(2)))
     rows.append(row)
   }
   say("latent","Input features · "+(trace.cues.map(x=>x[0]).join(", ")||"none")+"\nActive units · "+(step.signals.map(x=>x[0]).join(", ")||"initial")+"\nWord score · "+pick.logit.toFixed(2))
 }
 function showTrace(t:Trace,forced=false,replayed=false){
   trace=t;stop();el("chips").replaceChildren()
   liveInfo()
   const comparison=el("comparison")
   comparison.hidden=!replayed
   if(replayed){
     comparison.replaceChildren()
     const before=make("div"),after=make("div")
     const describe=(x:Trace)=>{
       const row=make("span",x.reply)
       if(original.lesson?.parent||t.lesson?.parent)row.append(make("small",x.lesson?.parent?"Category → "+x.lesson.parent:"No category selected"))
       return row
     }
     before.append(make("b",turn?.temp?"Saved sample":"Original"),describe(original))
     after.append(make("b","Replay"),describe(t))
     comparison.append(before,after)
   }
   slider.max=String(t.steps.length-1)
   t.steps.forEach((s,i)=>{
     const b=make("button",word(s.token));b.onclick=()=>{stop();paint(i)}
     el("chips").append(b)
   })
   const a=t.analysis
   el("basis").hidden=!a
   if(a){
     say("purpose",a.task);say("origin",a.from)
     const chain=el("evidence");chain.replaceChildren()
     for(const row of a.support)chain.append(make("div",row))
     const tip=t.target?.pending?"Teach me the missing reason by replying “Because …”":a.from==="inherited lesson"?"I applied your lesson to a member of the same category. Exceptions are possible.":a.from==="unresolved"?"I could not connect these ideas.":a.terms.length?"Words in focus · "+a.terms.join("  ·  "):""
     say("tip",tip)
   }
   const blocks=t.updates??[]
   el("plastic").hidden=!blocks.length
   const counts=el("learned");counts.replaceChildren()
   for(const block of blocks){
     const categories=["Type","Role","Content","Spelling","Next word","Context","Selection","Question","Outcome","Binding","Agreement","Quantity","Source","Feedback","Example","Rephrase","Evidence","Turn","Span","Role overlap","Contrast","Attribute","Inquiry","Edit","Demonstration","Register","Situation","Intention","Effect","Speech","Event path","Role transfer","Response forecast"],values=categories.map(()=>0)
     for(let i=0;i<block.length;i+=3){
       const axis=block[i]
       values[axis===0?0:axis>=2147483648?3:axis>=0x7f800000?20:axis>=0x7f400000?19:axis>=0x7f000000?18:axis>=0x7e000000?17:axis>=0x7d000000?16:axis>=0x7c000000?15:axis>=0x7b000000?14:axis>=0x79000000?13:axis>=0x78000000?12:axis>=0x77000000?11:axis>=0x76000000?10:axis>=0x75000000?9:axis>=0x74000000?8:axis>=0x73000000?7:axis>=0x72f00000?25:axis>=0x72e00000?24:axis>=0x72d00000?23:axis>=0x72c00000?22:axis>=0x72a00000?21:axis>=0x72600000?32:axis>=0x72500000?31:axis>=0x72400000?30:axis>=0x72300000&&axis<0x72300100?(axis===0x72300000?26:axis>=0x72300004?28:27):axis>=0x72100000&&axis<0x72200000?29:axis>=0x72000000?6:axis>=1895825408?5:axis>=268435456?4:axis<65536?2:1]++
     }
     const line=make("div","","projection")
     for(const [j,v] of values.entries()){
       if(!v)continue
       const cell=make("span",categories[j]+" · "+v)
       const bar=make("i")
       bar.style.width=(100*v/Math.max(...values))+"%";cell.append(bar);line.append(cell)
     }
     counts.append(line)
   }
   say("updateStatus",t===original?"Saved with turn":"Trial only")
   const preview=t!==original
   el("categoryRead").hidden=!t.lesson?.parent
   if(t.lesson?.parent)say("categoryRead",(preview?"Trial category":"Saved category")+" · "+t.lesson.a+" → "+t.lesson.parent)
   el("restore").hidden=!preview
   say("traceTitle",replayed?"Replay":preview?"Trial reply":turn?"Word by word":"Text completion")
   say("note",turn?"Choose a word below the chart to inspect it. Pick a different bar to continue from that word. Trials leave the original reply and memory unchanged.":"Text completion uses only the words to the left. Pick a different bar to continue from that word. This leaves the chat unchanged.")
   const first=t.steps.findIndex(s=>!s.forced&&(forced||s.entropy>.25))
   const difference=replayed?t.steps.findIndex((s,i)=>s.token!==original.steps[i]?.token):-1
   paint(difference>=0?difference:first<0?0:first)
 }
 function select(item:Turn,reveal=false){
   turn=item;original=item.trace;revision++;showTrace(original)
   el("turns").querySelectorAll(".inspect").forEach((b,i)=>b.setAttribute("aria-pressed",String(state.turns[i]===turn)))
   if(reveal){visible(true);el("inside").scrollTop=0}
 }
 async function trial(token:string){
   stop()
   const seq=trace.steps.slice(0,position).map(t=>t.token)
   const id=++revision
   try{
     const prefix=seq.concat(token).join(" ")
     const result=await rpc<Trace>(turn?"try":"complete",{id:turn?.id,prefix,text:prefix,version:state.version,temp:0})
     if(id===revision){showTrace(result,true);say("message","")}
   }catch(e){error(e)}
 }
 async function complete(value:string,reveal=true){
   const id=++revision
   try{
     const out=await rpc<Trace>("complete",{text:value,temp:reveal?Number(mode.value):0})
     if(id!==revision)return
     if(dlg("finish").open)dlg("finish").close()
     completionPrefix=value;turn=undefined;original=out;showTrace(out,true)
     if(reveal){visible(true);el("inside").scrollTop=0}
     el("turns").querySelectorAll(".inspect").forEach(b=>b.setAttribute("aria-pressed","false"))
   }catch(e){say("completionError",String(e))}
 }
 function show(view:View){
   state=view;controls()
   liveInfo()
   say("status","Saved locally");say("chatName","Chat "+view.chat)
   say("memoryLink",view.lessons.length+" lesson"+(view.lessons.length===1?"":"s"))
   el("intro").hidden=!!view.turns.length
   const log=el("turns");log.replaceChildren()
   for(const item of view.turns){
     const t=item.trace,part=make("article","","turn")
     const bird=make("div","Finch","speaker bot")
     bird.prepend(document.querySelector(".brand svg")!.cloneNode(true))
     part.append(make("div","You","speaker"),make("p",item.user),bird,make("p",t.reply))
     if(t.target?.pending)part.append(make("small","Reply with “Because …” to teach Finch why.","promptHint"))
     else if(t.analysis?.from==="inherited lesson")part.append(make("small","Inferred from your lesson · check for exceptions","promptHint"))
     const focus=make("button","Inspect "+(t.steps.length-Number(t.finished))+" tokens ↗"+(t.updates?.length?"  ·  learned":""),"inspect")
     focus.onclick=()=>select(item,true);part.append(focus);log.append(part)
   }
   el("scroll").scrollTop=el("scroll").scrollHeight
   if(state.turns.length)select(state.turns.at(-1)!)
   else complete("Sleep supports",false)
 }
 function liveInfo(){
   const {id,edits,error}=state.live
   say("weightStatus","Active "+id.slice(0,8)+" · "+(edits?edits+" edited":"base weights"))
   el("weightStatus").title=id
   const used=trace?.weights
   say("weightTrace",!trace||used===id?"":used?"Showing "+used.slice(0,8)+" · replay to compare":"Saved before weight tracking")
   say("warning",error);el("warning").hidden=!error
   btn("replay").hidden=!trace
 }
 async function replay(){
   if(!original)return
   const id=++revision
   stop();btn("replay").disabled=true
   try{
     const out=await rpc<Trace>(turn?"replay":"complete",{id:turn?.id,text:completionPrefix,version:state.version})
     if(id!==revision)return
     showTrace(out,false,true)
     el("inside").scrollTop=0;say("message","")
   }catch(e){error(e)}
   finally{btn("replay").disabled=false}
 }
 function selection(){
   const w=catalog.find(x=>x.name===coeff.value)
   if(w)lastName=w.name
   amount.value=w?String(w.value):""
   say("selectedWeight",w?w.label+" · base "+w.base+" · active "+w.value:"No matching weights")
   btn("resetWeight").disabled=adjusting||!w||w.value===w.base
   btn("apply").disabled=amount.disabled=adjusting||!w
 }
 function search(){
   const query=filter.value.trim().toLowerCase(),changes=btn("modified").getAttribute("aria-pressed")==="true"
   const rows=catalog.filter(w=>(!changes||w.value!==w.base)&&(w.name+" "+w.label).toLowerCase().includes(query))
   say("matches",fmt(rows.length)+" of "+fmt(catalog.length)+" weights")
   const options=document.createDocumentFragment()
   for(const w of rows){
     const option=make("option",(w.value!==w.base?"● ":"")+w.name+"   "+w.value+"   "+w.label)
     option.value=w.name;options.append(option)
   }
   coeff.replaceChildren(options)
   coeff.value=rows.find(w=>w.name===lastName)?.name??rows[0]?.name??""
   selection()
 }
 async function openWeights(reload=false){
   try{
     if(reload)await rpc("reload")
     const {items,live}=await rpc<{items:Weight[],live:Live}>("weights")
     state.live=live;liveInfo();catalog=items;editing=live.id
     say("tuneSummary","Active "+live.id.slice(0,10)+" · "+live.edits+" edited · base "+live.base.slice(0,10))
     say("tuneError",live.error)
     filter.value="";btn("modified").setAttribute("aria-pressed","false")
     if(!lastName&&live.edits)lastName=items.find(w=>w.base!==w.value)?.name??""
     search()
     if(!dlg("tuner").open)dlg("tuner").showModal()
     filter.focus()
   }catch(e){if(dlg("tuner").open)say("tuneError",(e as Error).message);else error(e)}
 }
 async function adjust(reset=false){
   if(adjusting||!coeff.value)return
   if(!reset&&!Number.isFinite(amount.valueAsNumber)){say("tuneError","Enter a number.");return}
   adjusting=true;btn("resetWeight").disabled=btn("apply").disabled=true
   try{
     const live=await rpc<Live>("tune",{model:editing,name:coeff.value,value:reset?"reset":amount.valueAsNumber})
     state.live=live;liveInfo();dlg("tuner").close()
     await replay()
   }catch(e){say("tuneError",(e as Error).message)}
   finally{adjusting=false;selection()}
 }
 function learning(){
   const saved=el("saved");saved.replaceChildren()
   if(!state.lessons.length)saved.append(make("p","No lessons yet. Try “A wispfin is a bird.”"))
   for(let i=state.lessons.length-1;i>=0;i--){
     const x=state.lessons[i],row=make("div","","fact")
     const remove=make("button","Forget");remove.onclick=()=>update("forget",{index:i})
     row.append(make("strong",x.a),make("b",x.r),make("strong",x.b),remove);if(x.reason)row.append(make("span","Because "+x.reason,"memoryReason"));saved.append(row)
   }
   if(!dlg("learn").open)dlg("learn").showModal()
 }
 async function start(){
   visible(!mobile())
   const [stats,v]=await Promise.all([rpc<Stats>("stats"),rpc<View>("view")])
   show(v);text.disabled=false;controls()
   say("stats",[fmt(stats.words)+" fixed output tokens",fmt(stats.senses)+" WordNet senses",fmt(stats.descriptions)+" short noun descriptions",stats.associations+" hand-authored associations",stats.encoder+" input projections",stats.features+" shared hidden units per connection",stats.memory+" recurrent values per connection"].join("\n"))
   say("license",stats.notice)
   text.oninput=controls
   btn("send").onclick=()=>update("say",{text:text.value.trim(),temp:Number(mode.value)})
   text.onkeydown=e=>{if(e.key==="Enter"&&!e.shiftKey&&!e.isComposing){e.preventDefault();btn("send").click()}}
   document.querySelectorAll<HTMLButtonElement>("#suggestions button").forEach(b=>b.onclick=()=>{text.value=b.innerText;controls();btn("send").click()})
   btn("play").onclick=()=>{
     if(timer){stop();return}
     if(position>=trace.steps.length-1)paint(0)
     say("play","Ⅱ")
     timer=window.setInterval(()=>{if(position>=trace.steps.length-1)stop();else paint(position+1)},660)
   }
   slider.oninput=()=>{stop();paint(Number(slider.value))}
   btn("restore").onclick=()=>{revision++;showTrace(original)}
   btn("weights").onclick=()=>openWeights()
   btn("replay").onclick=()=>replay()
   btn("reload").onclick=()=>openWeights(true)
   btn("apply").onclick=()=>adjust()
   btn("resetWeight").onclick=()=>adjust(true)
   filter.oninput=search;coeff.onchange=selection
   btn("modified").onclick=()=>{
     btn("modified").setAttribute("aria-pressed",String(btn("modified").getAttribute("aria-pressed")!=="true"))
     search()
   }
   btn("undo").onclick=()=>update("undo");btn("redo").onclick=()=>update("redo")
   btn("clear").onclick=()=>{visible(!mobile()&&!document.body.classList.contains("quiet"));update("new")}
   btn("memory").onclick=learning;btn("memoryLink").onclick=learning
   btn("about").onclick=()=>dlg("info").showModal()
   btn("completion").onclick=()=>{say("completionError","");dlg("finish").showModal();lead.select()}
   btn("continue").onclick=()=>complete(lead.value)
   lead.onkeydown=e=>{if(e.key==="Enter")btn("continue").click()}
   btn("dismiss").onclick=()=>visible(false)
   btn("lab").onclick=()=>visible(document.body.classList.contains("quiet"))
   document.querySelectorAll<HTMLButtonElement>(".close").forEach(b=>b.onclick=()=>b.closest("dialog")?.close())
   btn("copy").onclick=async()=>{
     try{await navigator.clipboard.writeText(state.turns.map(t=>"You\n"+t.user+"\nFinch 14b\n"+t.trace.reply).join("\n\n"));say("copy","Copied");setTimeout(()=>say("copy","Copy chat"),1800)}catch(e){error(e)}
   }
   setInterval(async()=>{
     if(busy||document.hidden)return
     const revision=state.version,old=state.live
     try{
       const v=await rpc<View|{live:Live}|null>("changes",{version:revision,model:old.id,warning:old.error})
       if(v&&state.version===revision&&state.live===old&&!busy){
         if("turns" in v){show(v);if(dlg("learn").open)learning()}
         else{state.live=v.live;liveInfo()}
         if(dlg("tuner").open&&editing!==v.live.id)say("tuneError","Weights changed. Reload files to see the new values.")
       }
       say("status","Saved locally")
     }catch{say("status","Reconnecting")}
   },1700)
 }
 start().catch(error)
}
