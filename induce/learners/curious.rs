// A small baseline. Learn an aligned or reversed byte mapping when possible.
// Otherwise remember exact inputs and bounded edits. Missing cases exit with 3.
struct Policy {
    w: [f32; 36],
}
impl Policy {
    fn new(memory: Vec<u8>, seed: u64) -> Self {
        let mut w = [0.0; 36];
        for (n, a) in w.iter_mut().enumerate() {
            *a = if memory.len() == 144 {
                f32::from_le_bytes(memory[n * 4..n * 4 + 4].try_into().unwrap())
            } else {
                ((seed.wrapping_add(31 * n as u64) % 97) as f32 - 48.) / 160.
            };
        }
        Self { w }
    }
    // Predict whether an experiment yields another distinct successful effect.
    fn predict(&self, x: &[f32; 8]) -> (f32, [f32; 4]) {
        let mut h = [0.; 4];
        let mut logit = 0.;
        for j in 0..4 {
            let z: f32 = (0..8).map(|k| self.w[9 * j + 1 + k] * x[k]).sum();
            h[j] = z.tanh();
            logit += self.w[9 * j] * h[j];
        }
        (1. / (1. + (-logit).exp()), h)
    }
    fn train(&mut self, x: &[f32; 8], useful: bool) {
        let (p, h) = self.predict(x);
        let delta = 0.2 * ((useful as u8) as f32 - p);
        for j in 0..4 {
            let old = self.w[9 * j];
            self.w[9 * j] += delta * h[j];
            for k in 0..8 {
                self.w[9 * j + 1 + k] += delta * old * (1. - h[j] * h[j]) * x[k];
            }
        }
    }
}

fn learn(
    examples: Vec<Input>,
    ask: &mut dyn FnMut(Input) -> Output,
    memory: Vec<u8>,
    seed: u64,
) -> Submission {
    let mut net = Policy::new(memory, seed);
    let mut cases: Vec<(Input, Output)> = Vec::new();
    let mut pool = Vec::new();
    for example in &examples {
        let o = ask(example.clone());
        if o.files != example.files {
            for e in &examples {
                pool.push((
                    Input {
                        stdin: e.stdin.clone(),
                        files: o.files.clone(),
                    },
                    0,
                ));
            }
        }
        cases.push((example.clone(), o));
        for other in &examples {
            pool.push((
                Input {
                    stdin: example.stdin.clone(),
                    files: other.files.clone(),
                },
                1,
            ));
        }
        let mut reversed = example.clone();
        reversed.stdin.reverse();
        pool.push((reversed, 2));
        for (i, &byte) in example.stdin.iter().enumerate() {
            if byte.is_ascii_alphanumeric() {
                let mut edit = example.clone();
                edit.stdin[i] = if byte.is_ascii_digit() {
                    b'0' + (byte - b'0' + 1) % 10
                } else {
                    byte ^ 32
                };
                pool.push((edit, 3));
            }
        }
    }
    // Generate a sweep of possible byte values. No tokens from a target language.
    for block in 0..8 {
        let stdin = (0..32).map(|j| (block * 32 + j) as u8).collect();
        pool.push((
            Input {
                stdin,
                files: Files::new(),
            },
            4,
        ));
    }
    let mut rand = seed;
    let mut next = || {
        rand = rand.wrapping_mul(6364136223846793005).wrapping_add(1);
        (rand >> 40) as f32 / 16777216.
    };
    while cases.len() < 64 && !pool.is_empty() {
        let mut best = (0, -1.0, [0.; 8]);
        for (i, (q, action)) in pool.iter().enumerate() {
            let mut x = [0.; 8];
            x[0] = 1.;
            x[1 + action] = 1.;
            x[6] = (!q.files.is_empty()) as u8 as f32;
            x[7] = (q.stdin.len().min(80) as f32) / 80.;
            let score = net.predict(&x).0 + 0.25 * next();
            if score > best.1 {
                best = (i, score, x)
            }
        }
        let (q, _) = pool.swap_remove(best.0);
        if cases.iter().any(|(p, _)| p == &q) {
            continue;
        }
        let o = ask(q.clone());
        let useful = o.exit_code == 0
            && (o.files != q.files || !cases.iter().any(|(_, r)| r.stdout == o.stdout));
        net.train(&best.2, useful);
        cases.push((q, o));
    }
    let source = derive_map(&cases).unwrap_or_else(|| recall(&cases));
    Submission {
        source,
        memory: net.w.iter().flat_map(|f| f.to_le_bytes()).collect(),
    }
}

fn derive_map(cases: &[(Input, Output)]) -> Option<String> {
    if cases.iter().any(|(q, o)| {
        o.exit_code != 0
            || q.files != o.files
            || !o.stderr.is_empty()
            || o.stdout.len() != q.stdin.len()
    }) {
        return None;
    }
    for reverse in [false, true] {
        let mut map = [None; 256];
        let mut valid = true;
        for (q, o) in cases {
            let mut input = q.stdin.clone();
            if reverse {
                input.reverse()
            }
            for (&a, &b) in input.iter().zip(&o.stdout) {
                if map[a as usize].replace(b).is_some_and(|old| old != b) {
                    valid = false;
                    break;
                }
            }
        }
        if valid {
            let table: Vec<u8> = map
                .iter()
                .enumerate()
                .map(|(i, v)| v.unwrap_or(i as u8))
                .collect();
            return Some(format!("// learned byte mapping\nfn run(mut i: Input) -> Output {{\n    let table: [u8; 256] = {table:?};\n    if {reverse} {{ i.stdin.reverse(); }}\n    for b in &mut i.stdin {{ *b = table[*b as usize]; }}\n    Output {{ stdout:i.stdin, files:i.files, ..Output::default() }}\n}}\n"));
        }
    }
    None
}

// A fingerprint is a compact lookup key. A collision can produce a wrong answer.
fn recall(cases: &[(Input, Output)]) -> String {
    let mut s=String::from("// observed-input lookup, no general rule found\nfn run(i:Input)->Output {\n let key=fingerprint(&i);\n let mut files=i.files;\n match key {\n");
    for (i, o) in cases {
        if i.files.keys().ne(o.files.keys()) || o.stdout.len() + o.stderr.len() > 1024 {
            continue;
        }
        let mut patches = String::new();
        for (k, v) in &o.files {
            let old = &i.files[k];
            if old.len() != v.len() {
                patches = " ".repeat(4097);
                break;
            }
            for (pos, (a, b)) in old.iter().zip(v).enumerate() {
                if a != b {
                    patches.push_str(&format!("files.get_mut({k:?}).unwrap()[{pos}]={b};"))
                }
                if patches.len() > 4096 {
                    break;
                }
            }
        }
        if patches.len() <= 4096 {
            s.push_str(&format!(
                " {} => {{ {} Output {{exit_code:{},stdout:vec!{:?},stderr:vec!{:?},files}} }},\n",
                fingerprint(i),
                patches,
                o.exit_code,
                o.stdout,
                o.stderr
            ));
        }
    }
    s.push_str(" _ => Output {exit_code:3,files,..Output::default()}\n }\n}\n");
    s.push_str(KEY);
    s
}
fn fingerprint(i: &Input) -> u64 {
    let mut h = 0u64;
    for x in [&i.stdin[..]].into_iter().chain(
        i.files
            .iter()
            .flat_map(|(k, v)| [k.as_bytes(), v.as_slice()]),
    ) {
        h = h.wrapping_mul(65537).wrapping_add(x.len() as u64);
        for &b in x {
            h = h.wrapping_mul(1099511628211).wrapping_add(b as u64)
        }
    }
    h
}
const KEY: &str = r#"fn fingerprint(i:&Input)->u64{
    let mut h=0u64;
    for x in [&i.stdin[..]].into_iter().chain(i.files.iter().flat_map(|(k,v)|[k.as_bytes(),v.as_slice()])) {
        h=h.wrapping_mul(65537).wrapping_add(x.len() as u64);
        for &b in x{h=h.wrapping_mul(1099511628211).wrapping_add(b as u64)}
    }
    h
}
"#;
