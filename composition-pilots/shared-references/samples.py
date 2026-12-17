"""Write an offline record of four selected test cases. Photos are original dataset PNGs."""
from pictures import *
import csv,base64,html
def build():
    pics=pictures('train')
    chosen=[0,4,5,116]
    boards=get('confirm-boards.json')
    _,labels=readvision()[0]
    entries=list(csv.DictReader((ROOT/'confirmation.csv').open()))
    def photo(j,label):
        img=base64.b64encode(pics[j]).decode()
        return f'<figure><img width="96" height="96" alt="{LABELS[labels[j]]}" src="data:image/png;base64,{img}"><figcaption>{label}</figcaption></figure>'
    commentary=[
        'Both roles and both image matches were correct. With the shorter questions, the reader chose the truck for both.',
        'The decoder recovered both keys. The reader reversed the sender and receiver.',
        'The reader chose the correct roles. The image comparison returned the same candidate for both questions.',
        'The decoder returned key 412 instead of 372 for the first mention. The final answers were both correct despite the error.']
    page=['''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Temporary visual tokens | Four examples</title>
<style>
body{font:16px/1.5 system-ui,sans-serif;background:#f8f7f2;color:#183039;max-width:760px;margin:2em auto;padding:0 16px 30px}h1{font-size:1.8em;line-height:1.2}h2{font-size:1.24em;margin:.4em 0}section{border-top:1px solid #9bafaf;margin-top:28px;padding-top:16px}figure{margin:0;text-align:center}img{display:block;max-width:100%;height:auto;border-radius:6px}.row{display:flex;gap:12px;flex-wrap:wrap;align-items:center;margin:14px 0}.label,figcaption{font-size:.85em;color:#38565b}table{border-collapse:collapse;width:100%;font-size:.93em;text-align:left}td,th{padding:6px 4px;border-bottom:1px solid #c3d1d1}.fail{color:#9f3320}.pass{color:#066243}strong{font-weight:650}
</style><h1>Can a new image act as a temporary token?</h1>
<p>Four selected examples from 256 test boards. Brackets show the memory index for the reader of this report. SmolLM2 received a projected photo vector at each bracket. It never received the index or a class name.</p>
<p>The two photo tokens stand for the people in a transfer. The system must select a different photograph of the same category for each person. It must get both questions right to pass.</p>''']
    for i,note in zip(chosen,commentary):
        b=boards[i]
        rows=[r for r in entries if int(r['board'])==i and r['token']=='photo' and r['statement_type']=='familiar']
        assert len(rows)==4
        r=rows[0]
        page.append(f'<section><div class="label">Board {i}</div><h2>{html.escape(r["text_frame"])}</h2><div class="row">')
        for j,code in zip(b['pair'],r['expected_slots'].split()):
            page.append(photo(b['source'][j],'Key '+code))
        page.append('<span>Recovered keys<br><strong>'+r['retrieved_slots'].replace(' ',' and ')+'</strong></span></div><div class="label">Four answer choices</div><div class="row">')
        for j,k in enumerate(b['gallery'],1):page.append(photo(k,'Photo '+str(j)))
        page.append('</div><table><tr><th>Question</th><th>Expected</th><th>Returned</th></tr>')
        for q,entry in zip(['Who was the sender?','Who was the receiver?','Who sent it?','Who received it?'],rows):
            left=entry['correct_photo'];right=entry['predicted_photo']
            css='pass' if left==right else 'fail'
            page.append(f'<tr><td>{q}</td><td>{left}</td><td class="{css}">{right} · {"correct" if left==right else "wrong"}</td></tr>')
        page.append('<p>'+note+'</p></section>')
    page.append('<p class="label">STL-10 photographs from the local tanganke/stl10 dataset. Selection illustrates mechanisms, not their frequency.</p></html>')
    (ROOT/'samples.html').write_text(''.join(page))
if __name__=='__main__':build()
