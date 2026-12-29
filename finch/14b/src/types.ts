export type Pair=[number,number]
// Words are atomic vocabulary ids. A compound is a lexical entry, never a reply.
export type Noun={words:number[],det:number,pro:number,agree:number}
export type Rel={name:string,forms:[number[],number[]],features:number[],inverse?:number}
export type Fact=[number,number,number,number] // two entities, relation and strength in (s,r,o,w) order
export type Entry={names:number[],domain?:number,pos:number,parents:number[],near:number[],sense:number[]}
export type Net={
 width:number,labels:string[],ports:string[],calc:[number,number,number,Pair[]][],
 outputs:[number,number,number][],reads:[number,number,number][],carry:[number,number][],
 bias:number[],start:number[],end:number[],punct:number[],capitalize:number[],tokenBias:number[],classes:number[],transition:number[][],decay:number
}
export type Cues={
 tokens:Record<number,Pair[]>,grams:[number[],Pair[]][],size:number,labels:string[],
 attention:number[],social:[Pair[],Fact[]][],scoring:Pair[][],plurals:Record<number,number>,domain:number[][],fallback:number,stop:number[],refs:number[],neg:number[],intro:number[],personal:number[],
 bind:Record<number,number>,rel:Record<string,number>,topic:number[],special:Record<string,number>,closed:number[],
 verbs:Record<number,number>,classes:number[][],negate:Record<number,number>,objects:number[],qStart:number[],limit:number,
 names:Record<string,number>,preferences:number[],body:number[],arts:number[],modes:Record<string,number>
}
export type Path={key:number[],ref:Fact,shape?:Noun,frame?:Frame,sequence?:number,count?:number,causal?:boolean}
export type Language={
 channels:Path[],first:Record<number,number[]>,back:Record<number,Fact>,next:Record<number,Pair[]>,
 prior:number[],floor:number,unk:number,capacity:number,inflect:Record<number,number>,
 constants:Pair[],reset:number[]
}
export const enum Op {Linear,Clip,Product,Dot,Embedding,Attend,Shift,Mass}
export type Layer=[number,number,Pair[]]
export type Attention={layers:Layer[],index:Record<number,number>[],out:number[],width:number}
export const enum Input {Token,Concept,Name,Upper,Pos,Known,Size,Index,Previous,Other,Missing,Total,End}
export const enum Head {Topic,Other,Relation,Invert,Test,WriteS,WriteR,WriteO,Greet,Compare,Cause,Define,Action,Similar,Explain,Classify,Example,More,Ask,Join,Term,Start,At,RightAt,Subject,Target,Span,Reject,Aux,AskStart,AskAt,Answer,Reverse,End}
export type Frame={a:number,v:number,b:number,pro:number}
export const enum Score {Id,Head,Topic,Match,Duplicates,Detail,IsWhy,IsDef,IsExample,IsProof,ExpectWhy,ExpectDef,ExpectExample,ExpectProof,Continue,Learned,Wrong,End}
export type EntryPoint={keys:number[],focus:number[],fact:Frame,reason?:Frame,extra?:Frame,kind:number}
export const enum Kind {Definition,Observation,Example,Evidence}
export type Semantics={category:Attention,stopHead:number[],bank:EntryPoint[],judge:Attention,gloss:Record<number,number[]>,common:number[],ignore:number[],markers:number[],lead:number[],ground:number[],familiar:number[],inflect:Record<number,number>,base:Record<number,number>,suffix:number[]}
export type Model={
 initiative?:[number,number,number][],
 interaction?:[number,number,number][],
 surface?:import("./surface").Surface,
 speech?:number[][],
 context?:Record<number,number>,
 conversation?:import("./experience").Weights,
agenda?:import("./agenda").Agenda,
powers?:Record<number,number[][]>,
associations?:import("./association").MemoryIndex,
lens?:import("./effect").Lens,
dialogue?:Record<string,number>,
 count?:{units:Record<string,number>,change:Record<string,number>},
 spatial?:{substitutes:Record<string,string>,senses:Pair[],movement:Record<string,number>},
 semantic:Semantics,
 attention:Attention,
 lm:Language,
 words:string[],nouns:Noun[],aliases:Record<string,number>,lemmas:Record<number,number>,rel:Rel[],rows:Fact[],
 net:Net,cues:Cues,concepts:Entry[],senses:Record<number,number[]>,pos:number[],license:string,version:string,
 exceptions:Record<string,string>,gains:number[]
}
export type Speech={left:string,verb:string,right:string}
export type FactText={a:string,r:number,b:string,spoken?:Speech,reason?:Speech,parent?:string}
export type Target={terms:string[],focus:string,against?:string,relation?:number,seen?:string[],next?:string[],pending?:Speech}
export type Memory={target?:Target,topic?:string,other?:string,lessons:FactText[],unknown?:string}
export type RecordRow={a:string,b:string,r:number,strength:number,source:string,features:number[],spelling:Noun[],surfaces:number[],ask:boolean,focus:number}
export type Candidate={word:string,logit:number,p:number,feature:string,link:number}
export type Step={token:string,id:number,alternatives:Candidate[],chosen:Candidate,forced:boolean,entropy:number,rest:number,signals:[string,number][]}
export type Trace={basis?:string,alignment?:import("./relevance").Evidence,selection?:number,updates?:import("./plastic").Sparse[],focus?:import("./plastic").Focus,target?:Target,analysis?:{task:string,terms:string[],support:string[],from:string},reply:string,steps:Step[],lesson?:FactText,topic?:string,other?:string,unknown?:string,words:number,relations:{a:string,b:string,r:string,strength:number,source:string}[],cues:[string,number][],finished:boolean,ms:number}
export const fold=(s:string)=>s.toLowerCase().normalize("NFC").replace(/’/g,"'").trim().replace(/\s+/g," ")
export const tokens=(s:string):string[]=>s.normalize("NFC").replace(/’/g,"'").match(/[\p{L}\p{M}\p{N}]+(?:['-][\p{L}\p{M}\p{N}]+)*|[^\s]/gu)??[]
export const MAX=24
export const enum Slot { S=0,O=24,SDet=48,ODet,Pronoun,V,V2,V3,Add,Dot,Question,Stop,Hello,Hi,Exclaim,Yes,No,Modal,Stem,Adverb,Because,Since }
export const enum Feature { Strength=0,SDet,ODet,Question,Greet,Yes,No,Alone,Modal,Adverb,SP,OP,SLast=12,OLast=36,Chain=60,Next,Last,Reason,HasReason,Empty,LinkPronoun,Final,N }
