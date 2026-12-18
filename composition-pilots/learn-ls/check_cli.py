"""Exercise the executable from a temporary copy containing no teacher or solver."""
from pathlib import Path
from tempfile import TemporaryDirectory
from worlds import generated,make,opts,observe,variants
from train import ROOT,save
import shutil,subprocess,sys

def verify():
    with TemporaryDirectory() as td:
        install=Path(td)
        files=['reader.c','stream.py','language.py','model.json','learned_ls.py']
        for f in files:shutil.copy2(ROOT/f,install/f)
        runs=0
        for group,entries in generated():
            if group not in ('example','strange'):continue
            with make(entries) as folder:
                for choice in variants():
                    flags=opts(choice)[::-1]
                    args=[sys.executable,'-B',str(install/'learned_ls.py')]
                    if flags:args.append('-'+flags)
                    got=subprocess.run(args,cwd=folder,capture_output=True,check=True)
                    assert got.stdout==observe(folder,choice) and not got.stderr
                    runs+=1
        note=dict(runtime=files,matched=runs,flag_order='reversed')
        print(note)
        save('cli-check.json',note)

if __name__=='__main__':verify()
