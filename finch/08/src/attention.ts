// Sparse attention over token positions. Discrete addresses represent one-hot
// vectors. Dot is their inner product, and Attend is hardmax(QK^T) V.
// No message text, concept type or language-specific branch enters this file.
import {Attention,Op} from "./types"
export function project(w:Attention,rows:number[][]){
 const n=rows.length
 const a:Float64Array[]=Array.from({length:w.width},(_,j)=>Float64Array.from(rows,x=>x[j]||0))
 for(const [op,b,terms] of w.layers){
   const out=new Float64Array(n)
   const v=a[terms[0]?.[0]],k=a[terms[1]?.[0]]
   if(op===Op.Attend){
     let best=-1,score=b
     for(let j=0;j<n;j++)if(k[j]>score){score=k[j];best=j}
     if(best>=0)out.fill(v[best])
   }else if(op===Op.Mass)out.fill(v.reduce((sum,x)=>sum+x,0))
   else if(op===Op.Embedding){
     const table=w.index[b]
     for(let j=0;j<n;j++)out[j]=table[v[j]]??0
   }else if(op===Op.Shift){
     for(let j=0;j<n;j++)out[j]=v[j+b]??0
   }else if(op===Op.Dot){
     for(let j=0;j<n;j++)out[j]=+(v[j]===k[j])
   }else if(op===Op.Product){
     for(let j=0;j<n;j++)out[j]=v[j]*k[j]
   }else{
     out.fill(b)
     for(const [i,g] of terms)for(let j=0;j<n;j++)out[j]+=g*a[i][j]
     if(op===Op.Clip)for(let j=0;j<n;j++)out[j]=Math.max(0,Math.min(1,out[j]))
   }
   a.push(out)
 }
 return w.out.map(i=>a[i][0]||0)
}
