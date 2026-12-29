import type {Lexicon} from "./encode"
import {fold,tokens} from "./types"
import {hash,Binding,Kind as K,join} from "./plastic"
import {bare,key,root,article} from "./syntax"

// Each row links a family of topics to a participant, detail, action and place.
const relations=`
book novel fiction chapter author page story library|reader|a folded corner|find a passage worth saving|between two pages
book letter notebook diary writing write postcard message paper|writer|a smudge of ink|leave a clue|in the margin
library shelf books reading|librarian|an old borrowing slip|trace a book's travels|inside the cover
station subway platform train rail journey commute|traveler|a crumpled ticket|change direction|at the next stop
bus commute street stop trip|driver|an empty seat|meet a stranger|by the window
map lost street walk city town neighborhood road corner wander|visitor|a handwritten sign|find another route|around the corner
car ride drive road traffic|passenger|a song on the radio|remember a trip|on the way home
mountain hike hill trail path climb walking woods|hiker|a fresh footprint|find the trail|near the summit
tree leaf forest woods branch park bench|bird|a broken twig|build a nest|overhead
animal cat kitten dog pet puppy rabbit|neighbor|a trail of paw prints|follow the trail|outside the door
ocean water sea shore beach wave tide sand|child|a smooth shell|hear the waves|at the water's edge
lake river boat bridge pond water|fisherman|a moving reflection|spot a ripple|under the bridge
rain storm umbrella weather cloud wind wet|walker|a reflection in a puddle|watch the sky|under an awning
winter snow ice cold|child|a mitten|find a lost friend|by the front steps
garden plant flower seed vegetable grow|bee|a patch of color|find the first blossom|behind the fence
house kitchen home door room family move apartment|guest|a familiar smell|feel at home|in the doorway
childhood parent grandma mother father dad mom brother sister family memory memories remember|child|a favorite saying|recognize a voice|around the table
lunch breakfast food meal recipe kitchen cook cake bread baking dinner rice soup bake restaurant|cook|a familiar scent|bring back a memory|at the table
coffee tea cafe drink cup|regular|a chipped cup|start a conversation|at the counter
market shop store sell buy money price|customer|a faded receipt|retrace a purchase|by the register
art draw artist painting paint gallery museum sketch portrait look color|artist|a patch of light|change the mood|in the background
photo camera photograph picture film|photographer|a reflection|see a different story|at the edge of the frame
concert music tune sound song band piano sing guitar cello violin musician hum dance rhythm|musician|a pause|change the rhythm|between two notes
music recording record noise sound listen voice|listener|an echo|recognize a place|in the background
poem poetry song word language rhyme|poet|an unexpected rhyme|change the meaning|in the last line
movie stage audience theater theatre performance act|actor|a missed cue|improvise an ending|behind the curtain
movie film television episode|director|a silent scene|build suspense|before the credits
party wedding birthday festival celebrate holiday|guest|an old photograph|bring two people together|by the door
friend neighbor neighbour friendship letter alone lonely|friend|a small kindness|break the silence|on the walk home
school teacher class student learn lesson math|student|a half-finished drawing|explain an idea|on the board
job office desk work meeting project colleague team|colleague|a note in pencil|save someone time|beside the keyboard
game sport play score ball match chess baseball football win|player|a sudden change of pace|surprise an opponent|in the last minute
bicycle bike cycling race run exercise|rider|a streak of mud|guess the route|on the path
plane airport fly flight sky|pilot|a line of lights|find the way home|in the distance
star planet moon space night telescope sky|astronomer|a point of light|spot a pattern|near the horizon
bird crow owl nest sparrow feather|bird|a shiny thread|build a nest|in the branches
clock watch minute alarm|visitor|a faint ticking|keep time|in the next room
dream sleep bed nightmare|dreamer|a familiar face|remember a place|just before waking
mystery clue missing strange weird puzzle secret|detective|a second set of footprints|find another witness|just outside
garden yard grass lawn|neighbor|a path through the grass|find a shortcut|beside the gate
building architecture design build tower wall castle|architect|a narrow window|let in the morning light|above the stairs
computer program code software bug machine robot|programmer|a strange error|find a hidden assumption|in the first line
phone call radio conversation talk chat|listener|a sudden silence|notice a change of mood|between sentences
train travel vacation trip weekend adventure journey|traveler|a torn map|discover a new place|just beyond the last stop
sea ship island sail sailing|sailor|a light on shore|find a safe harbor|beyond the rocks
dream dragon magic monster ghost wizard creature|child|a tiny key|open a hidden door|under the bed
science test experiment question problem discover idea|inventor|a failed attempt|notice a pattern|in a notebook
market business company plan change project|customer|an unexpected delay|find a simpler solution|on the first day
clock fix repair tool broken|mechanic|a missing screw|solve a mystery|under the workbench
fish ocean pool swim swimming|swimmer|a flash of silver|spot the first fish|below the surface
letter envelope post mail|neighbor|a faded stamp|discover a secret|inside an envelope
`
export type MemoryIndex=Record<number,[number,number[],number[],number[],number[]][]>
export function associations(encode:(s:string)=>number):MemoryIndex{
 const index:MemoryIndex={}
 for(const line of relations.trim().split("\n")){
  const [words,a,b,c,d]=line.split("|")
  const ids=(s:string)=>tokens(s).map(encode)
  for(const k of words.split(" "))(index[hash(k)]??=[]).push([1,ids(a),ids(b),ids(c),ids(d)])
 }
 return index
}
export type Idea={topic:string,actor:string,detail:string,action:string,place:string,score:number,learned:boolean}
export function associative(lex:Lexicon,s:string,links:Binding[]){
 const words=tokens(fold(s).replace(/^(?:hi|hello|good morning|morning|hey)(?:,? finch)?[!. ,]+/,"").replace(/\b(?:play along|play with me|time to|what do you think|what would you do|look like|i remember|i have an idea|what's next)\b/g,"")),ix=lex.m.associations!,items=new Map<string,Idea>()
 const decode=(a:number[])=>fold(join(a.map(k=>lex.m.words[k])))
 for(const [i,w] of words.entries())for(const k of new Set([w,root(w)])){
    for(const [v,a,b,c,d] of ix[hash(k)]??[]){
       const label=b.join(" ")
       const old=items.get(label)
       const score=(old?.score??0)+v+Math.min(i,25)*.008
       items.set(label,{topic:w,actor:decode(a),detail:decode(b),action:decode(c),place:decode(d),score,learned:false})
    }
 }
 const list=[...items.values()]
 for(const item of list){
    if(/^(?:idea|question|problem|change|hear|listen|sound|look|voice)$/.test(item.topic)&&/\b(?:idea of|question about|what do you|sound like|how do i|how should|to sound|help me|could you)\b/i.test(s))item.score*=.1
    const k=words.findIndex(t=>root(t)===item.topic)
    if(/^(?:watch|play|call|like|light|work|make|walk|train|read|name|book|park|face|turn|trip|note|break|sail|change|show|wear|drive)$/.test(item.topic)&&k>0&&/^(?:i|you|he|she|they|we|to|would|should|could|can|did|just|that|was|is)$/.test(words[k-1]))item.score*=.15
 }
 for(let i=list.length-1;i>=0;i--)if(list[i].score<.35)list.splice(i,1)
 for(const p of links)if(words.includes(key(p.a))&&p.a&&p.b&&tokens(p.b).length<7&&/^[a-zA-Z '-]+$/.test(p.b)){
    const target=bare(p.b),related=list[0]
    if(p.kind===K.Category){
       for(const w of target.split(" "))for(const [,a,b,c,d] of ix[hash(root(w))]??[]){
          list.push({topic:key(p.a),actor:decode(a),detail:decode(b),action:decode(c),place:decode(d),score:2.4,learned:true})
       }
    }
    if(related&&p.kind===K.Action&&!/\b(?:the|a|an|my|her|our|to|and|with|you|it)\b|ing\b/i.test(target)&&tokens(target).length<=3&&/^(?:keep|paint|collect|carry|hide|make|bring|save|build|leave|find|draw)$/.test(p.v)){
       list.push({...related,detail:article(target),score:2.2,learned:true})
    }
 }
 return list.sort((a,b)=>b.score-a.score)
}
