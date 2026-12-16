"""Show all test endpoints, separate from the validation-selected checkpoints."""
import csv
from pathlib import Path
import sys
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.ticker import FixedLocator, NullLocator

root=Path(sys.argv[1] if len(sys.argv)>1 else "results")
palette=[("sft","SFT","#a44221","o","-"),("sst90","SST 90%","#007566","s","-"),
         ("sst99","SST 99%","#48419b","^","-"),("r10","SST 99% refreshed","#9162a0","D","--")]
ink="#192c42"
plt.rcParams.update({"font.size":11,"font.family":"DejaVu Sans","text.color":ink,
                     "axes.labelcolor":ink,"xtick.color":ink,"ytick.color":ink})
fig,axes=plt.subplots(2,2,figsize=(11,7.1),sharex="col",sharey="row")
fig.subplots_adjust(left=.10,right=.97,top=.765,bottom=.145,hspace=.18,wspace=.125)
fig.text(.05,.94,"What can Qwen add in 36 updates?",fontsize=21,weight="bold")
fig.text(.05,.892,"Each point is a separate training run. Higher is better in both rows.",fontsize=12)
for col,files in enumerate(((root,root/"r10"),(root/"repeat",))):
    rows=[]
    for folder in files:
        with (folder/"qwen.csv").open() as f:
            rows.extend(csv.DictReader(f))
    rates=sorted(set(float(r["lr"]) for r in rows if r["lr"]))
    axes[0,col].set_title(["Original mapping","New mapping and more learning rates"][col],loc="left",
                         weight="bold",pad=12,fontsize=12,color=ink)
    for row,(field,label,marks) in enumerate([("hits","New orders correct",[0,32,64,96,128]),
                                           ("retained","Old facts retained",[0,5,10,15,19])]):
        ax=axes[row,col]
        ax.set_xscale("log")
        ax.set_axisbelow(True)
        ax.spines[:].set_visible(False)
        ax.grid(axis="y",color="#dce3eb")
        ax.tick_params(length=0,pad=7)
        ax.set_yticks(marks)
        ax.set_ylim(-.045*marks[-1],1.06*marks[-1])
        ax.xaxis.set_major_locator(FixedLocator(rates))
        ax.xaxis.set_minor_locator(NullLocator())
        ax.set_xticklabels([str(round(x*1e6)) for x in rates])
        if col==0:
            ax.set_ylabel(label,labelpad=10)
        for code,title,color,mark,style in palette:
            runs=[r for r in rows if r["name"].startswith(code+"-") and not r["name"].endswith("-strict")]
            if not runs:
                continue
            assert [float(r["lr"]) for r in runs]==rates
            ax.plot(rates,[int(r[field]) for r in runs],ls=style,color=color,lw=3.4 if code=="sft" else 2,
                    label=title,marker=mark,ms={"sft":9,"sst90":6,"sst99":5,"r10":4}[code],
                    mec=color,mfc="white" if code in ("sft","r10") else color)
fig.legend(*axes[0,0].get_legend_handles_labels(),loc="upper left",bbox_to_anchor=(.04,.872),
           frameon=False,ncols=4,handlelength=2)
fig.text(.53,.063,"Learning rate  (× 10⁻⁶, log scale)",ha="center",fontsize=11)
fig.text(.05,.015,"Held-out orders use new items and IDs. Old facts count only the 19 original first-token hits.",fontsize=10,color="#4f6276")
fig.savefig(root/"comparison.png",dpi=170,facecolor="white")
