"""Build an offline HTML edition from this paper's LaTeX and the resolved .aux.
Run in the source directory with Python 3.10+, Node and a local KaTeX 0.16.22.
Usage: python3 reading.py build/main.aux build/katex.min.js
"""
import html, json, re, sys, subprocess, pathlib, hashlib, base64
P=pathlib.Path
source=P('main.tex').read_text()
aux=P(sys.argv[1]).read_text()
js=P(sys.argv[2]).resolve()
assert base64.b64encode(hashlib.sha384(js.read_bytes()).digest()).decode()=='cMkvdD8LoxVzGF/RPUKAcvmm49FQ0oxwDF3BGKtDXcEc+T1b2N+teh/OJfpU0jr6'
labels=dict(re.findall(r'\\newlabel\{([^}]+)\}\{\{([^}]+)\}',aux))
refs=dict(re.findall(r'\\bibcite\{([^}]+)\}\{([^}]+)\}',aux))
assert len(refs)==18
math=[]
def formula(x,display):
    math.append([x,display])
    return f'@@M{len(math)-1}@@'
def ref(m):
    k=m[2]; v=labels[k]
    if m[1]=='eqref': v='('+v+')'
    return f'<a href="#{k}">{v}</a>'
def cite(m):
    return '['+', '.join(f'<a href="#b-{k}">{refs[k]}</a>' for k in m[1].split(','))+']'
def inline(x):
    x=re.sub(r'\$([^$]+)\$',lambda m:formula(m[1],False),x)
    x=html.escape(x,quote=False).replace(r'\ ',' ').replace('~','&nbsp;').replace('--','–')
    x=re.sub(r'\\emph\{([^}]+)\}',r'<em>\1</em>',x)
    x=re.sub(r'\\(eqref|ref)\{([^}]+)\}',ref,x)
    x=re.sub(r'\\cite\{([^}]+)\}',cite,x)
    x=re.sub(r'\\arxiv\{([^}]+)\}',r'<a href="https://arxiv.org/abs/\1">arXiv:\1</a>',x)
    x=re.sub(r'\\href\{([^}]+)\}\{([^}]+)\}',r'<a href="\1">\2</a>',x)
    assert '\\' not in x, x
    return x
title=re.search(r'\\title\{\\color\{ink\}\\bfseries (.*?)\}',source)[1]
body=[]; nav=[]; lines=iter(source.split(r'\maketitle')[1].strip().splitlines())
def until(end):
    items=[]
    for l in lines:
        if l.strip()==end:return '\n'.join(items)
        items.append(l)
    raise Exception(end)
def label(s):return re.search(r'\\label\{(.*?)\}',s)[1]
add=body.append
appendix=False
for line in lines:
    line=line.strip()
    if not line or line==r'\raggedright':continue
    if line==r'\appendix':appendix=True;continue
    if line==r'\end{document}':break
    if line==r'\begin{abstract}':
        add('<div id="abstract" class="abstract"><b>Abstract</b><p>'+inline(until(r'\end{abstract}'))+'</p></div>')
    elif line.startswith(r'\section'):
        k=label(line);name=re.search(r'\\section\{(.*?)\}',line)[1]
        number=labels[k]
        nav.append((number,k,name))
        add(f'<h2 id="{k}"><small>{"Appendix " if appendix else ""}{number}</small> {name}</h2>')
    elif line.startswith(r'\subsection'):
        add(f'<h3>{inline(line[12:-1])}</h3>')
    elif line.startswith((r'\begin{theorem}',r'\begin{lemma}')):
        typ,name=re.match(r'\\begin\{(.*?)\}\[(.*?)\]',line).groups()
        k=label(line)
        add(f'<section id="{k}" class="{typ}"><h4>{typ.title()} {labels[k]} &nbsp;·&nbsp; {name}</h4>')
    elif line in (r'\end{theorem}',r'\end{lemma}'):
        add('</section>')
    elif line==r'\begin{proof}':
        add('<div class="proof"><b>Proof</b>')
    elif line==r'\end{proof}':
        add('<div class="qed" aria-label="End of proof">□</div></div>')
    elif line in (r'\begin{equation}',r'\['):
        data=until(r'\end{equation}' if 'equation' in line else r'\]')
        index='';attrs=''
        if r'\label' in data:
            k=label(data)
            attrs=f' id="{k}"'
            index=f'<span class="number">({labels[k]})</span>'
            data=re.sub(r'\\label\{.*?\}','',data)
        add(f'<div class="equation"{attrs}><div class="scroll">{formula(data.strip(),True)}</div>{index}</div>')
    elif line.startswith((r'\begin{table}',r'\begin{figure}')):
        tab='table' in line
        src=until(r'\end{table}' if tab else r'\end{figure}')
        k=label(src)
        caption=inline(re.search(r'\\caption\{(.+)\}',src)[1])
        add(f'<figure id="{k}">')
        if tab:
            raw=src.split(r'\toprule')[1].split(r'\bottomrule')[0].replace(r'\midrule','')
            add('<div class="scroll"><table>')
            for j,row in enumerate(raw.strip().split(r'\\')):
                if not row.strip():continue
                cell='td' if j else 'th'
                add('<tr>'+''.join(f'<{cell}>{inline(x.strip())}</{cell}>' for x in row.split('&'))+'</tr>')
            add('</table></div>')
        else:add(P('tree.svg').read_text())
        add(f'<figcaption><b>{"Table" if tab else "Figure"} {labels[k]}.</b> {caption}</figcaption></figure>')
    elif line.startswith(r'\begin{thebibliography}'):
        nav.append(('','sources','References'))
        add('<h2 id="sources">References</h2><ol class="sources">')
    elif line.startswith(r'\bibitem'):
        k,l=re.match(r'\\bibitem\{(.*?)\} (.*)',line).groups()
        add(f'<li id="b-{k}" value="{refs[k]}">{inline(l)}</li>')
    elif line==r'\end{thebibliography}':add('</ol>')
    else:add('<p>'+inline(line)+'</p>')
render=r"""
const katex=require(process.argv[1]), fs=require('fs');
const data=JSON.parse(fs.readFileSync(0,'utf8'));
const macros={'\\E':'\\mathbb{E}','\\F':'\\mathbb{F}_2','\\ind':'\\mathbf{1}',
'\\Var':'\\operatorname{Var}','\\Cov':'\\operatorname{Cov}','\\phibar':'\\overline{\\Phi}',
'\\norm':'\\lVert #1\\rVert'};
const out=data.map(([s,d])=>{
try {return katex.renderToString(s,{macros,throwOnError:true,strict:'error',trust:false,output:'mathml',displayMode:d});}
catch(e){console.error(s);throw e}});
process.stdout.write(JSON.stringify(out));
"""
result=subprocess.run(['node','-e',render,str(js)],input=json.dumps(math),capture_output=True,text=True)
if result.returncode:raise RuntimeError(result.stderr[:1800])
forms=json.loads(result.stdout)
text=re.sub(r'@@M(\d+)@@',lambda m:forms[int(m[1])],'\n'.join(body))
links=''.join(f'<a href="#{k}"><span>{num}</span><div>{t}</div></a>' for num,k,t in nav)
css=P('paper.css').read_text()
out=f"""<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'">
<title>{title}</title><style>{css}</style></head>
<body id="top"><div class="layout">
<nav><a class="brand" href="#top">Surface-code memory</a><div class="outline">{links}</div></nav>
<main><header><div class="kicker">Working draft &nbsp; / &nbsp; December 2026</div><h1>{title}</h1></header>
<details><summary>Contents</summary><div class="outline">{links}</div></details>
{text}<footer><a href="#top">Return to the title ↑</a></footer></main></div></body></html>"""
ids=re.findall(r' id="([^"]+)"',out)
assert len(ids)==len(set(ids))
assert set(re.findall(r'href="#([^"]+)"',out))<=set(ids)
assert set(labels)<=set(ids) and len(forms)==out.count('<math ')
assert '<h3>' in out and '<h3>{' not in out and '@@M' not in out
P('paper.html').write_text(out)
print('Offline HTML:',len(forms),'math expressions,',len(labels),'labels,',len(refs),'references.')
