"""Render a compact figure from the saved runs. Only matplotlib is required."""
from pathlib import Path
import json
import sys
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.lines import Line2D
from matplotlib.ticker import NullLocator

root=Path(sys.argv[1]) if len(sys.argv)>1 else Path("results")
def get(n):
    return json.loads((root/(n+".json")).read_text())

fig=plt.figure(figsize=(13.4,6.7),facecolor="#f8f9f7")
ink="#182b3e"
muted="#465b6b"
grid="#d7dfe1"
red,blue,teal,gray,purple="#bb472e","#3355a0","#007765","#7a8996","#8855a0"
def label(x,y,s,size,weight="regular",color=ink,**kwargs):
    return fig.text(x,y,s,fontsize=size,color=color,weight=weight,**kwargs)

label(.049,.922,"When does fine-tuning damage old predictions?",22,"bold")
label(.05,.862,"Qwen3-0.6B    /    Final transformer block    /    Eight short completions    /    60 full-batch Adam steps",11,color=muted)
label(.05,.768,"Learning the examples",15,"bold")
label(.05,.72,"Training loss per token, log scale. Lower is better.",10.5,color=muted)
label(.55,.768,"Change on unrelated text",15,"bold")
label(.55,.72,"KL divergence from the base model, in nats per token.",10.5,color=muted)

def style(ax):
    ax.set_facecolor("none")
    ax.spines[:].set_visible(False)
    ax.tick_params(axis="both",length=0,labelcolor=muted,labelsize=10,pad=6)
    ax.set_axisbelow(True)
ax=fig.add_axes([.098,.24,.372,.415])
style(ax)
ax.set_yscale("log")
ax.set_xlim(0,60)
ax.set_ylim(1.8e-6,2.3)
ax.set_yticks([1,.1,.01,.001,.0001,.00001],["1","0.1","0.01","0.001","0.0001","0.00001"])
ax.set_xticks(range(0,61,10))
ax.yaxis.set_minor_locator(NullLocator())
ax.grid(axis="y",color=grid,lw=.8)
ax.axhline(.05,color=muted,ls=(0,(3,4)),lw=1)
ax.set_xlabel("Training step",color=muted,fontsize=10,labelpad=7)
for seed in (11,22,33):
    ax.plot(get(f"random90_{seed}")["loss"],color=gray,ls="--",lw=1.25)
arms=[("adam","Adam",red),("sst90","SST 90%",teal),("followup/adam_1e-05","Adam, 10× lower rate",blue)]
for key,name,c in arms+[("sst99","SST 99%",purple)]:
    ax.plot(get(key)["loss"],color=c,lw=2.5)

bx=fig.add_axes([.631,.25,.307,.399])
style(bx)
bx.set_xscale("log")
bx.set_xlim(.08,8)
bx.set_xticks([.1,.2,.5,1,2,5],["0.1","0.2","0.5","1","2","5"])
bx.xaxis.set_minor_locator(NullLocator())
bx.grid(axis="x",color=grid,lw=.8)
bx.set_ylim(-.55,2.55)
bx.set_yticks([2,1,0],["Adam","SST 90%","Adam\n10× lower rate"])
for i,(key,name,c) in enumerate(arms):
    a=get(key)
    f=a["final"]["prose"]["kl"]
    m=a["matched"]["prose"]["kl"]
    y=2-i
    bx.plot([m,f],[y,y],color=c,lw=2)
    bx.scatter([f],[y],color=c,s=74,zorder=3)
    bx.scatter([m],[y],edgecolors=c,facecolors="#f8f9f7",s=74,lw=2,zorder=3)
    bx.annotate(f"{m:.3f}",(m,y),xytext=(0,11),textcoords="offset points",ha="center",color=c,weight="bold",fontsize=10)
    bx.annotate(f"{f:.3f}",(f,y),xytext=(0,-19),textcoords="offset points",ha="center",color=c,weight="bold",fontsize=10)
bx.set_xlabel("Less drift  ←    KL divergence, log scale",color=muted,fontsize=10,labelpad=9)
for x,y,name,c in [(.05,.103,"Adam",red),(.135,.103,"SST 90%",teal),(.235,.103,"Adam, 10× lower rate",blue),
                    (.05,.056,"SST 99%",purple),(.151,.056,"Random 90% (3 seeds)",gray)]:
    fig.add_artist(Line2D([x,x+.018],[y+.005]*2,transform=fig.transFigure,color=c,lw=2,ls="--" if c==gray else "-"))
    label(x+.022,y,name,9.4,color=muted)
for x,y,fill,name in [(.55,.103,"#f8f9f7","First step at training loss ≤ 0.05"),(.815,.103,ink,"Step 60")]:
    fig.add_artist(Line2D([x+.004],[y+.005],transform=fig.transFigure,marker="o",markersize=7,markerfacecolor=fill,markeredgecolor=ink,markeredgewidth=1.4))
    label(x+.015,y,name,9.5,color=muted)
label(.55,.056,"SST 99% and all three random controls missed the target at 60 steps.",9.0,color=muted)
fig.savefig(root/"comparison.png",dpi=160,facecolor=fig.get_facecolor())
