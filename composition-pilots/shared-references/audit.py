"""Independent count from saved replies, direct class labels and regenerated photo features."""
from pictures import *
import csv
def check():
    bs=get('confirm-boards.json')
    tr=get('train.json')
    x,y=readvision()[0]
    used={k for b in tr for k in b['source']+b['gallery']}
    held=[k for b in bs for k in b['source']+b['gallery']]
    assert len(set(held))==len(held)==2048 and not used.intersection(held)
    data=np.load(ROOT/'confirm-outputs.npz')
    report=get('confirm-results.json')
    bank=[k for b in bs for k in b['source']]
    memory=[bank[i] for i in data['order']]
    assert len(set(memory))==1024
    checked={}
    with (ROOT/'confirmation.csv').open('w',newline='') as f:
        wr=csv.writer(f)
        wr.writerow(['board','token','statement_type','question_type','question','text_frame','expected_slots','retrieved_slots','correct_photo','predicted_photo','shifted_photo','copied_key_photo','matched_role'])
        for token in ('photo','random'):
            for fam in ('familiar','unseen'):
                tag=token+'_'+fam
                correctkeys=both=changed=0
                for i,b in enumerate(bs):
                    expected=[memory.index(b['source'][j]) for j in b['pair']]
                    selected=data[tag+'_sel'][i].tolist()
                    assert expected==data[tag+'_target'][i].tolist()
                    correctkeys+=int(selected==expected)
                    images=[y[j] for j in b['gallery']]
                    assert len(set(images))==4
                    roleterms=b['prompts'][0 if fam=='familiar' else 2]
                    template=roleterms['question'].split('. ')[0]+'.'
                    for j,idx in enumerate(b['pair']):
                        template=template.replace(' '+b['aliases'][idx]+' ',' ['+str(expected[j])+'] ')
                        template=template.replace(' '+b['aliases'][idx]+'.',' ['+str(expected[j])+'].')
                        template=template.replace(' '+b['aliases'][idx]+',',' ['+str(expected[j])+'],')
                    assert all('['+str(code)+']' in template for code in expected)
                    for qid,form in enumerate(('usual_question','new_question')):
                        ok=True
                        for j in range(2):
                            role=roleterms['mention']^j
                            gold=images.index(y[memory[expected[role]]])
                            pos=data[tag+'_role'][i,2*qid+j]
                            answer=data[tag+'_correct_order'][i,pos]
                            shifted=data[tag+'_broken'][i,pos]
                            copy=data[tag+'_correct_order'][i,pos] if selected[pos]==expected[pos] else ''
                            ok=ok and (gold==answer)
                            wr.writerow([i,token,fam,form,'sender' if j==0 else 'receiver',template,' '.join(map(str,expected)),
                                         ' '.join(map(str,selected)),gold+1,answer+1,shifted+1,copy+1 if copy!='' else '',int(pos==role)])
                        if qid==0:both+=int(ok)
                        else:changed+=int(ok)
                assert correctkeys==report[tag]['decode']['joint']
                assert both==report[tag]['usual_question']['end_to_end']['joint']
                assert changed==report[tag]['new_question']['end_to_end']['joint']
                checked[tag]=[correctkeys,both,changed]
    img=pictures('train')
    model=Vision()
    selected=set(range(0,5000,100))
    for i in (0,4,5,116):
        selected.update(bs[i]['source']+bs[i]['gallery'])
    indices=sorted(selected)
    features=np.concatenate([model.encode([picture(img[j]) for j in indices[a:a+8]]) for a in range(0,len(indices),8)])
    mu,_=cached()
    cos=(unit(features-mu)*x[indices]).sum(-1)
    assert np.min(cos)>.999
    checked['train_photo_check']={'n':len(indices),'min_cosine':float(cos.min())}
    save('audit.json',checked)
    print(checked)
if __name__=='__main__':check()
