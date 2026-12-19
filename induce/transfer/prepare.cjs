// Adapt only the request envelope. Never print inputs, run targets or change the originals.
const fs = require('node:fs');
const {createHash} = require('node:crypto');
process.chdir(__dirname);
process.umask(0o077);
function check(ok, msg) { if (!ok) throw Error(msg); }
const sha = data => createHash('sha256').update(data).digest('hex');
const manifest = fs.readFileSync('ORIGINAL.sha256','utf8');
check(sha(manifest)==='eb73e8959f90403cd761f0f3e88793b5d6131974dd773adb3de659ea3077dacb','Wrong freeze manifest');
const hashes = Object.fromEntries(manifest.trim().split('\n').map(line=>line.split('  ').reverse()));
function original(key) {
    const bytes = fs.readFileSync('../induce/worlds/'+key);
    check(sha(bytes)===hashes[key], 'Frozen file changed at '+key);
    return bytes;
}
function save(path, bytes, mode) {
    if (!fs.existsSync(path)) fs.writeFileSync(path,bytes,{flag:'wx',mode});
    check(fs.readFileSync(path).equals(bytes),'Copy differs at '+path);
}
for (const name of ['kivro','sulne','zepra']) {
    const dir='worlds/'+name;
    fs.mkdirSync(dir+'/bin',{recursive:true});
    save(dir+'/bin/'+name,original(name+'/bin/'+name),0o500);
    for (const [file,count] of [['starters.json',12],['exam.json',32]]) {
        const input=JSON.parse(original(name+'/'+file));
        check(input.length===count, 'Unexpected number of cases');
        function command(stdin) {
            check(typeof stdin==='string', 'Expected one stdin per case');
            return {argv:[name],stdin};
        }
        const rows=input.map(row=>{
            check(!('argv' in row), 'Already has a command');
            if ('stdin' in row) return {...row,...command(row.stdin)};
            check(row.steps?.length===1,'Unexpected step count');
            return {...row,steps:row.steps.map(command)};
        });
        save(dir+'/'+file,Buffer.from(JSON.stringify(rows,null,2)+'\n'),0o400);
        const restored=JSON.parse(fs.readFileSync(dir+'/'+file));
        for (const row of restored) {
            if ('stdin' in row) delete row.argv;
            else row.steps=row.steps.map(step=>step.stdin);
        }
        check(JSON.stringify(restored)===JSON.stringify(input),'Round trip failed at '+name+'/'+file);
    }
    console.log(name+'  ·  binary matched  ·  12 starters and 32 exam cases round-tripped');
}
