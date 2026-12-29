// Relational edges, not output strings. Independent strengths within a line
// distinguish the typical members of a class from weaker associations.
export const facts=`
sleep : be rest ; support learning, memory, immune function ; restore energy ; help recovery
rest : reduce fatigue ; support recovery
exercise : strengthen muscles ; support health ; improve sleep
brain : store memories ; process information ; coordinate movement ; need oxygen
heart : pump blood ; be organ
blood : carry oxygen, nutrients
lung : be organ ; absorb oxygen
memory : support learning ; preserve experience
learning : change behavior ; require practice ; build knowledge
practice : improve skill ; build confidence
attention : select information ; support learning
knowledge : guide action ; support understanding
understanding : require context ; connect ideas
curiosity : encourage exploration, learning
question : seek information ; guide attention
answer : provide information
idea : connect concepts
concept : organize knowledge ; connect examples
thought : connect ideas
meaning : need context
example : illustrate idea
definition : explain meaning
dictionary : contain definitions ; connect words
language : express ideas ; use words ; support communication
english : be language ; use words
word : express meaning ; have spelling
sentence : contain words ; express idea
story : contain events, characters ; use language
conversation : involve people ; use language ; build trust
grammar : organize words
neural network : be model ; combine signals ; use weights
language model : predict words ; use context
model : represent system ; support prediction
algorithm : be procedure ; solve problem
prediction : use evidence
computer : process information ; use electricity
program : contain instructions ; control computer
data : contain information
information : reduce uncertainty
gradient : be vector ; indicate direction
gradient descent : be algorithm ; use gradient ; reduce error
number : express quantity
mathematics : study patterns
science : use evidence ; test ideas
experiment : test prediction ; produce evidence
evidence : support claim ; reduce uncertainty
proof : establish conclusion
logic : connect assumptions, conclusions
cause : produce effect
friend : be person ; offer support ; share experiences ; build trust
friendship : be relationship ; involve trust, care ; reduce loneliness
trust : support cooperation ; involve risk
honesty : build trust ; require courage
care : involve attention ; support friendship
love : involve care, affection
kindness : encourage trust ; involve care
empathy : support understanding ; involve emotion
person : be human ; need food, water, sleep
human : be mammal ; need sleep, food ; use language
family : include relatives ; offer support
joy : be emotion ; involve pleasure
happiness : involve joy, satisfaction
sadness : be emotion ; involve loss
fear : be emotion ; signal danger
anger : be emotion
emotion : influence behavior
stress : disrupt sleep ; affect attention
health : involve body, mind
laughter : express joy
pain : signal injury
dream : involve images ; accompany sleep
day : contain hours ; include daylight
night : follow day ; bring darkness
week : contain days
year : contain months
clock : measure time
time : order events
season : change weather
weather : include rain, wind
rain : be precipitation ; supply water ; help plants
snow : contain ice crystals
cloud : contain water droplets ; produce rain
wind : move clouds, air
ice : be frozen water ; contain water
steam : be water vapor
water : contain hydrogen, oxygen ; support life ; absorb heat
oxygen : be gas ; support respiration
air : contain nitrogen, oxygen ; carry sound
fire : produce heat, light ; consume oxygen
heat : transfer energy ; melt ice
energy : support movement
gravity : attract matter ; shape orbits
earth : be planet ; orbit sun ; support life
sun : be star ; produce light, heat
moon : orbit earth ; reflect sunlight
planet : orbit star
star : produce light ; contain plasma
galaxy : contain stars
light : carry energy ; enable vision
color : involve light, vision
eye : detect light ; support vision
ear : detect sound ; support balance
sound : involve vibration ; carry information
silence : be absence of sound ; create contrast
music : combine sound, silence ; involve rhythm, melody ; express emotion
rhythm : organize time ; involve repetition
melody : contain notes ; involve pitch
song : be music ; combine words, melody
piano : be instrument ; have strings, keys
guitar : be instrument ; have strings
drum : be instrument ; produce sound
instrument : produce sound
art : express ideas, emotion
book : contain pages ; share ideas
writing : use symbols ; preserve ideas
reading : build vocabulary ; improve understanding
painting : use color ; express ideas
poem : use language, rhythm
animal : be organism ; need food ; consume organic matter
plant : be organism ; use sunlight ; produce sugars ; need water
organism : need energy ; contain cells
life : require energy
cell : contain molecules
tree : be plant ; have roots, leaves ; provide shade
leaf : absorb sunlight ; use carbon dioxide
flower : produce seeds ; attract insects
grass : be plant
photosynthesis : use sunlight, carbon dioxide, water ; produce sugars, oxygen
mammal : be animal ; produce milk ; have hair
bird : be animal ; have feathers, wings ; lay eggs ; eat seeds, insects
fish : be animal ; have gills
insect : be animal ; have six legs
bee : be insect ; pollinate flowers
butterfly : be insect ; have wings
finch : be bird ; eat seeds
sparrow : be bird ; eat seeds
owl : be bird ; hunt mice
penguin : be bird ; eat fish ; have feathers
parrot : be bird ; imitate sounds
crow : be bird ; use tools
duck : be bird ; lay eggs
cat : be mammal ; have whiskers ; hunt mice
dog : be mammal ; have fur ; need exercise
mouse : be mammal ; eat seeds
whale : be mammal ; breathe air
dolphin : be mammal ; use sound
bat : be mammal ; have wings
elephant : be mammal ; have trunk
rabbit : be mammal ; eat plants
snake : be reptile ; have scales
reptile : be animal
fruit : contain seeds
apple : be fruit ; contain seeds
orange : be fruit ; contain juice
banana : be fruit ; have peel
watermelon : be fruit ; contain water, seeds
pineapple : be fruit ; contain juice
fruit fly : be insect ; eat fruit
food : provide energy, nutrients
bread : contain flour
milk : contain protein
sugar : provide energy
taste : involve taste buds
flavor : combine taste, smell
quality : be property
bicycle : have wheels ; enable travel
car : be vehicle ; have wheels
boat : carry people
airplane : have wings ; carry passengers
road : connect places
city : contain buildings
house : have rooms ; provide shelter
school : support learning
teacher : help students ; share knowledge
student : study subjects ; ask questions
cuba : be island ; have music, beaches ; include havana
havana : be city
france : include paris
japan : include tokyo
italy : include rome
canada : include ottawa
spain : include madrid
egypt : include cairo
`
export const predicates=`
be is are
have has have
support supports support
include includes include
contain contains contain
restore restores restore
improve improves improve
help helps help
strengthen strengthens strengthen
reduce reduces reduce
share shares share
build builds build
encourage encourages encourage
use uses use
require requires require
need needs need
offer offers offer
involve involves involve
produce produces produce
combine combines combine
provide provides provide
consume consumes consume
connect connects connect
explain explains explain
express expresses express
study studies study
mean means mean
like likes like
love loves love
prefer prefers prefer
know knows know
remember remembers remember
teach teaches teach
learn learns learn
play plays play
eat eats eat
trust trusts trust
protect protects protect
guide guides guide
mentor mentors mentor
admire admires admire
own owns own
make makes make
carry carries carry
apply applies apply
fly flies fly
beNot isn't aren't
lack lacks lack
resemble resembles resemble
follow follows follow
am am am
call calls call
`
export const mass=`sleep|rest|learning|memory|immune function|energy|recovery|fatigue|exercise|health|information|movement|oxygen|blood|experience|attention|behavior|practice|knowledge|skill|confidence|action|understanding|context|curiosity|exploration|meaning|spelling|language|communication|grammar|data|evidence|electricity|uncertainty|gradient descent|error|direction|quantity|mathematics|science|logic|support|friendship|trust|care|loneliness|cooperation|risk|honesty|courage|love|affection|kindness|empathy|joy|happiness|sadness|fear|anger|stress|laughter|pain|pleasure|satisfaction|loss|danger|injury|daylight|darkness|time|weather|rain|precipitation|water|wind|snow|ice|steam|frozen water|water vapor|hydrogen|air|fire|light|heat|gravity|matter|life|sunlight|plasma|color|vision|balance|sound|silence|contrast|music|rhythm|melody|pitch|art|writing|reading|vocabulary|painting|repetition|food|organic matter|shade|carbon dioxide|photosynthesis|milk|hair|fur|juice|bread|flour|protein|sugar|taste|smell|flavor|travel|shelter|history|coffee|tea|chocolate|cheese|honey|butter|pizza|baseball|soccer|basketball|football|truth|gold|silver|green|red|blue|black|white|yellow|purple|pink|orange juice|happy|sad|cold|hot|wet|dry|fast|slow|small|big|beautiful|good|bad|true|false`
export const proper=`Earth|English|Cuba|Havana|France|Paris|Japan|Tokyo|Italy|Rome|Canada|Ottawa|Spain|Madrid|Egypt|Cairo`
export const plural=`taste buds|muscles|memories|nutrients|signals|questions|ideas|concepts|examples|definitions|words|events|characters|people|weights|patterns|assumptions|conclusions|experiences|relatives|hours|days|months|ice crystals|water droplets|clouds|orbits|stars|notes|strings|keys|pages|symbols|plants|cells|sugars|molecules|roots|leaves|seeds|insects|feathers|wings|eggs|gills|six legs|flowers|mice|sounds|tools|whiskers|scales|wheels|passengers|places|buildings|rooms|students|subjects|beaches|books|cats|dogs|birds|apples|berries|trees|animals|languages|cars|children|friends|mammals|shoes|mountains`
