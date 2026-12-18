"""Optional offline proposal from a local GGUF. Only synthetic data goes to the private child."""
import os, pathlib, json, subprocess, time, tempfile, socket, http.client
from pathlib import Path

PROMPT = """Propose ONE short input to distinguish competing line-counting programs. The literal search pattern is x. They all count lines that contain x except for these variations:
1. one per matching line
2. one if the line starts with x, otherwise count occurrences of x
3. one if the line ends with x, otherwise count occurrences of x
4. count occurrences of x on newline-terminated lines only
The file consists of one to three lines. The final line has no newline. Use only a, b and x inside lines. Maximize the number of distinct answers on this single file. Return only a JSON array of lines, no explanation."""
class Local(http.client.HTTPConnection):
    def __init__(self,path):
        super().__init__('localhost',timeout=60)
        self.path=path
    def connect(self):
        self.sock=socket.socket(socket.AF_UNIX,socket.SOCK_STREAM)
        self.sock.settimeout(self.timeout)
        self.sock.connect(self.path)

def query(binary,model):
    with tempfile.TemporaryDirectory() as d:
        sock=os.path.join(d,'model.sock')
        if len(sock.encode())>100:raise RuntimeError('socket path is too long')
        env={'HOME':d,'PATH':'/usr/bin:/bin','TMPDIR':d}
        argv=[str(binary),'--offline','--host',sock,'-m',str(model),'-c','2048','-ngl','0','-t','3',
              '-np','1','--no-webui','--no-warmup']
        with tempfile.TemporaryFile() as log:
            start=time.monotonic()
            proc=subprocess.Popen(argv,env=env,cwd=d,stdout=log,stderr=log)
            try:
                for _ in range(180):
                    if proc.poll() is not None:raise RuntimeError('model process unavailable')
                    try:
                        c=Local(sock)
                        c.request('GET','/health')
                        r=c.getresponse()
                        r.read()
                        c.close()
                        if r.status==200:break
                    except OSError:pass
                    time.sleep(.1)
                else:raise RuntimeError('model not ready')
                request={'messages':[{'role':'user','content':PROMPT+' /no_think'}],
                         'temperature':0,'seed':310,'max_tokens':128,'stream':False,
                         'chat_template_kwargs':{'enable_thinking':False}}
                c=Local(sock)
                t=time.monotonic()
                c.request('POST','/v1/chat/completions',json.dumps(request),{'Content-Type':'application/json'})
                r=c.getresponse()
                data=json.loads(r.read())
                c.close()
                answer=data['choices'][0]['message']['content']
                return dict(model='Qwen3-0.6B',prompt=PROMPT,answer=answer,usage=data.get('usage',{}),
                            query_ms=round(1000*(time.monotonic()-t),2),startup_ms=round(1000*(t-start),2))
            except Exception:
                log.seek(0)
                for line in log.read().decode(errors='ignore').splitlines():
                    if any(w in line.lower() for w in ['error','fail','denied','permitted','invalid']):
                        print(line.replace(str(model),'model').replace(d,'temp').replace(str(Path.home()),'~')[:150])
                raise
            finally:
                proc.terminate()
                try:proc.wait(5)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait()

if __name__=='__main__':
    home=Path.home()/'.ollama/models'
    manifest=json.loads((home/'manifests/registry.ollama.ai/library/qwen3/0.6b').read_text())
    model=home/'blobs'/next(v['digest'].replace(':','-') for v in manifest['layers'] if v['mediaType'].endswith('model'))
    reply=query(Path('/Applications/Ollama.app/Contents/Resources/llama-server'),model)
    print(reply['answer'][:200])
    Path('proposal.json').write_text(json.dumps(reply,indent=2)+'\n')
