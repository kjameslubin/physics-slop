"""Export a standalone chart. The slider uses only recorded refresh costs."""
from native import ROOT,read
from itertools import accumulate
import json

def main():
    r=read(ROOT/'refresh.json')
    records=r['batches']
    rows=[[0,0,r['prior_cold_ms']['static'],r['prior_cold_ms']['tuned']]]
    for v,n in zip(records,accumulate(q['files'] for q in records)):
        rows.append([v['pass_id'],n,v['cumulative_ms']['static'],v['cumulative_ms']['tuned']])
    crossover=r['cumulative_ms']['sustained']
    assert rows[crossover-1][2]<rows[crossover-1][3] and all(row[2]>row[3] for row in rows[crossover:])
    assert len(rows)==65
    curves=[]
    for j in (2,3):
        path=' '.join(f'{56+9*i},{286-v[j]/17.5:.2f}' for i,v in enumerate(rows))
        curves.append(f'<polyline class="m{j}" points="{path}" />')
    template='''<!doctype html><html lang="en">
<meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'">
<title>When does compiler search pay off?</title>
<style>
*{box-sizing:border-box} body{margin:0;background:#f5f5ef;color:#132e30;font:16px/1.5 system-ui,sans-serif}
main{margin:32px auto;width:min(92vw,800px)} h1{font:500 clamp(32px,5vw,47px)/1.05 Georgia,serif;letter-spacing:-.03em;margin:14px 0}
p{margin:10px 0;color:#465d5c}small{font-size:12px;font-weight:700;color:#10604d;letter-spacing:.12em;text-transform:uppercase}
section{background:white;border:1px solid #d6e2dc;border-radius:16px;padding:clamp(12px,3vw,24px);margin-top:18px}
.flex{display:flex;gap:12px;flex-wrap:wrap;align-items:center;justify-content:space-between}
.price{font-size:clamp(17px,3vw,23px);font-weight:650;font-variant-numeric:tabular-nums}.price span{font-size:14px;display:block}
.amber{color:#a14518}.green{color:#076454} .m2{stroke:#b95421}.m3{stroke:#087363}
svg{display:block;width:100%;margin:10px 0}polyline{fill:none;stroke-width:3.5;stroke-linejoin:round}svg text{font:14px system-ui,sans-serif;fill:#455b5c}
line{stroke:#d9e0df}input{width:100%;accent-color:#136857;margin:14px 0}button{padding:7px 12px;color:inherit;background:#f5f9f6;border:1px solid #c7d6d1;font:inherit;font-size:14px;border-radius:7px;cursor:pointer}
button:hover{background:#d4ebe4}#answer{font-weight:650;font-size:18px;margin-top:12px}footer{font-size:14px;color:#506564;margin:16px 0}
</style>
<main><small>Computation lab &nbsp; / &nbsp; 02 &nbsp; · &nbsp; measured replay</small>
<h1>When does compiler search pay off?</h1>
<p>Two compilers run the same file query. Both use a fast way to select five results. One also searches for a faster way to count them. Each refresh adds 32 commits and runs the query for every file in the current history.</p>
<section>
<div class="flex"><div class="price amber"><span>Simple compiler</span><output id="base"></output></div>
<div class="price green"><span>Compiler with search</span><output id="tuned"></output></div></div>
<svg viewBox="0 0 664 326" role="img" aria-label="Cumulative cost in seconds for two compilers across 64 updates">
<g stroke-width="1"><line x1="56" x2="632" y1="286" y2="286"/><line x1="56" x2="632" y1="229" y2="229"/>
<line x1="56" x2="632" y1="172" y2="172"/><line x1="56" x2="632" y1="115" y2="115"/><line x1="56" x2="632" y1="57" y2="57"/></g>
<g text-anchor="end"><text x="45" y="291">0 s</text><text x="45" y="234">1 s</text><text x="45" y="177">2 s</text><text x="45" y="120">3 s</text><text x="45" y="62">4 s</text></g>
<g text-anchor="middle"><text x="56" y="309">0</text><text x="200" y="309">16</text><text x="344" y="309">32</text><text x="488" y="309">48</text><text x="632" y="309">64</text></g>
<line id="threshold" y1="34" y2="286" style="stroke:#659890;stroke-dasharray:5 5"/>
<text id="cross" y="22" text-anchor="middle"></text>
_CURVES_
<line id="pointer" y1="35" y2="286" style="stroke:#142f33;stroke-dasharray:2 3"/>
<circle id="dot2" class="m2" r="5" stroke-width="3" fill="white"/><circle id="dot3" class="m3" r="5" stroke-width="3" fill="white"/>
</svg>
<div class="flex"><label for="at"><b id="tick"></b></label><span id="queries"></span></div>
<input type="range" value="64" min="0" max="64" id="at" aria-label="Number of completed refreshes">
<div class="flex"><button id="start">Before any queries</button><button id="before">Just before payback</button><button id="after">First gain</button><button id="end">Full run</button></div>
<div id="answer" aria-live="polite"></div>
</section>
<footer>Times include compilation, verification, any optimization search, index construction and queries. Both start with the same previously learned program. Each version rebuilds the indexes. No answers are cached. The two methods agreed on every result. This is one local run on overlapping versions of STRATO history.</footer>
</main>
<script>
const rows=_ROWS_,cut=_CUT_,g=id=>document.getElementById(id);
function place(id,i){const x=56+9*i;for(const a of ['x1','x2'])g(id).setAttribute(a,x)}
function update(n){
 const [i,q,a,b]=rows[n];g('at').value=n;
 g('base').textContent=a.toFixed(1)+' ms';g('tuned').textContent=b.toFixed(1)+' ms';
 g('queries').textContent=q.toLocaleString('en-US')+' queries so far';
 g('tick').textContent=i+' of 64 refreshes';
 g('answer').textContent=(b>a?'Simple compilation leads by ':'Search has saved ')+Math.abs(a-b).toFixed(1)+' ms.';
 place('pointer',i);
 for(let j=2;j<=3;j++){g('dot'+j).setAttribute('cx',56+9*i);g('dot'+j).setAttribute('cy',286-rows[n][j]/17.5)}
}
place('threshold',cut);g('cross').setAttribute('x',56+9*cut);g('cross').textContent='Payback at '+cut;
g('at').oninput=e=>update(Number(e.target.value));
for(const [id,n] of [['start',0],['before',cut-1],['after',cut],['end',64]])g(id).onclick=()=>update(n);
update(64);
</script></html>'''
    (ROOT/'payback.html').write_text(template.replace('_CURVES_','\n'.join(curves)).replace('_ROWS_',json.dumps(rows)).replace('_CUT_',str(crossover)))
if __name__=='__main__':main()
