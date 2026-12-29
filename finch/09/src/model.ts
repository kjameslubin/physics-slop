// Numerical inference engine. No access to raw messages, lexicon strings,
// relation types, English word identities, prompt recognizers or the filesystem.
import {Net,Language} from "./types"
export type Vector={inputs:number[],destinations:number[]}
export type Choice={id:number,logit:number,p:number,link:number,tag:number}
export class Recurrent {
 private states:Float64Array[]
 private tmp:Float64Array[]
 private logits:Float64Array
 private row:Int32Array
 private tags:Int32Array
 private mass:Float64Array
 private lexical:Float64Array
 private previous=0
 private max=0
 private z=1
 constructor(private net:Net,private data:Vector[],private size:number,private lm?:Language){
   this.lexical=new Float64Array(net.transition.length)
   this.states=data.map(r=>{
     const x=new Float64Array(net.width)
     net.start.forEach((value,i)=>x[i]=value)
     x.set(r.inputs);return x
   })
   this.tmp=this.states.map(()=>new Float64Array(net.carry.length))
   this.logits=new Float64Array(size)
   this.mass=new Float64Array(size)
   this.row=new Int32Array(size)
   this.tags=new Int32Array(size)
 }
 private activate(x:Float64Array){
   for(const [id,clip,b,k] of this.net.calc){
     let y=b
     for(const [j,gain] of k)y+=x[j]*gain
     x[id]=clip?Math.min(1,Math.max(0,y)):y
   }
 }
 distribution(temp:number,context?:Map<number,number>){
   const {net,data,states,logits,mass}=this
   logits.fill(this.lm?.floor??-17);logits.set(net.tokenBias)
   if(this.lm){
     if(!this.previous)logits.set(this.lm.prior)
     else{
       const local=this.lm.next[this.previous]??[]
       for(const [id,w] of local)logits[id]=w
     }
   }
   this.row.fill(-1);this.tags.fill(0)
   for(let j=0;j<data.length;j++){
     const x=states[j],ports=data[j].destinations
     this.activate(x)
     for(const [p,i,tag] of net.outputs){
       const w=ports[p]
       if(w>0&&x[i]>logits[w]){logits[w]=x[i];this.row[w]=j;this.tags[w]=tag}
     }
   }
   for(let i=1;i<this.size;i++)logits[i]+=this.lexical[net.classes[i]??0]-(i===this.previous?1.4:0)
   if(context)for(const [i,g] of context){
     if(i<1||i>=this.size)continue
     const proposed=-7+g
     if(proposed>logits[i]){logits[i]=proposed;this.row[i]=-1;this.tags[i]=-1}
     else logits[i]+=g*.2
   }
   // Every token has finite support, including the untouched bias terms.
   let best=1
   for(let j=2;j<this.size;j++)if(logits[j]>logits[best])best=j
   this.max=best;this.z=0
   let avg=0
   for(let j=1;j<this.size;j++){
     const s=(logits[j]-logits[best])/(temp||1)
     const v=mass[j]=Math.exp(s);this.z+=v;avg+=s*v
   }
   return (Math.log(this.z)-avg/this.z)/Math.LN2
 }
 choose(draw?:number){
   if(draw===undefined)return this.max
   let s=draw*this.z
   for(let i=1;i<this.size;i++){s-=this.mass[i];if(s<=0)return i}
   return this.max
 }
 inspect(i:number):Choice{
   return {id:i,p:this.mass[i]/this.z,logit:this.logits[i],link:this.row[i],tag:this.tags[i]}
 }
 top(n=6){
   const ids:number[]=[]
   for(let i=1;i<this.size;i++){
     if(ids.length===n&&this.logits[i]<=this.logits[ids[n-1]])continue
     let j=ids.length
     while(j&&this.logits[i]>this.logits[ids[j-1]])j--
     ids.splice(j,0,i);if(ids.length>n)ids.pop()
   }
   return ids.map(i=>this.inspect(i))
 }
 snapshot(index:number){
   const x=this.states[Math.max(0,index)],out:[string,number][]=[]
   if(!x)return out
   this.net.labels.forEach((label,i)=>{if(label&&x[i])out.push([label,x[i]])})
   return out
 }
 feed(id:number){
   const {net,states}=this,tag=this.tags[id]
   const embedding=net.transition[net.classes[id]??0]
   for(let i=0;i<embedding.length;i++)this.lexical[i]=net.decay*this.lexical[i]+embedding[i]
   this.previous=id
   if(!tag)return
   for(let j=0;j<states.length;j++){
     const x=states[j],t=this.tmp[j],ports=this.data[j].destinations
     for(const [i,r,p] of net.reads)x[i]=+(r===tag&&(p<0||ports[p]===id))
     this.activate(x)
     for(let k=0;k<t.length;k++)t[k]=x[net.carry[k][1]]
     for(let k=0;k<t.length;k++)x[net.carry[k][0]]=t[k]
   }
 }
}
