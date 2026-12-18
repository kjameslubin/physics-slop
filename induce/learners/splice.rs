// Splice. Inherit one register program, then test single insertions before
// searching from scratch. Only the most recent solution travels between runs.
type B = Vec<u8>;
type Registers = [u8; 3];
type Example<'a> = (Registers, &'a [u8]);
type Net = [[f32; 10]; 6];

fn draw(seed: &mut u64, n: usize) -> usize {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*seed >> 32) as usize % n.max(1)
}

// The lab initializes its scorer by fitting the original single stdin
// column. Keep the 18 training transformations separate from the VM.
fn transform(t: u8, d: u8, mut x: B) -> B {
    match t {
        0 => return x.to_ascii_uppercase(),
        1 => return x.to_ascii_lowercase(),
        2 => return x.trim_ascii().to_vec(),
        3 => x.reverse(),
        4 => x.sort(),
        5 => x.dedup(),
        6 => return x.len().to_string().into_bytes(),
        7 => {
            return x
                .split(u8::is_ascii_whitespace)
                .filter(|v| !v.is_empty())
                .count()
                .to_string()
                .into_bytes()
        }
        8 => return x.split(|c| *c == d).next().unwrap().to_vec(),
        9 => return x.splitn(2, |c| *c == d).nth(1).unwrap_or_default().to_vec(),
        10 => return x.rsplit(|c| *c == d).next().unwrap().to_vec(),
        11 => x.retain(|c| *c != d),
        12 => return x.iter().filter(|c| **c == d).count().to_string().into_bytes(),
        _ => {
            let end = x.ends_with(&[d]);
            let mut p: Vec<_> = x.split(|c| *c == d).collect();
            if end {
                p.pop();
            }
            match t {
                13 => p.reverse(),
                14 => p.sort(),
                15 => p.dedup(),
                16 => p.truncate(1),
                _ => {
                    p.reverse();
                    p.truncate(1);
                }
            }
            let mut z = p.join(&d);
            if end {
                z.push(d);
            }
            return z;
        }
    }
    x
}

// Six tanh units. Each row holds a bias, eight input weights and an output weight.
fn neuron(w: &mut Net, a: &[u8], b: &[u8], label: Option<f32>) -> f32 {
    let (n, m) = (a.len(), b.len());
    let scale = n.max(m).max(1) as f32;
    let mut bag = [0i16; 256];
    for &c in a.iter().take(128) {
        bag[c as usize] += 1;
    }
    let mut common = 0;
    for &c in b.iter().take(128) {
        let v = &mut bag[c as usize];
        if *v > 0 {
            common += 1;
            *v -= 1;
        }
    }
    let f = [
        1.,
        n.min(m) as f32 / scale,
        (n == m) as u8 as f32,
        (a.first() == b.first()) as u8 as f32,
        (a.last() == b.last()) as u8 as f32,
        common as f32 / scale.min(128.),
        (b.iter().take(64).all(u8::is_ascii_digit)) as u8 as f32,
        a.iter().zip(b).take(128).filter(|(x, y)| x.eq_ignore_ascii_case(y)).count() as f32
            / scale.min(128.),
        (n.to_string().as_bytes() == b) as u8 as f32,
    ];
    let hidden = w.map(|r| r.iter().zip(f).map(|(u, v)| u * v).sum::<f32>().tanh());
    let y = w.iter().zip(hidden).map(|(r, h)| r[9] * h).sum::<f32>();
    if let Some(t) = label {
        let g = 0.04 * (t - y);
        for (r, h) in w.iter_mut().zip(hidden) {
            let delta = g * r[9] * (1. - h * h);
            for i in 0..9 {
                r[i] += delta * f[i];
            }
            r[9] += g * h;
        }
    }
    y
}

fn train(data: &[Example], mut seed: u64) -> (Net, u64) {
    let mut w = [[0.; 10]; 6];
    for v in w.iter_mut().flatten() {
        *v = (draw(&mut seed, 401) as f32 - 200.) / 1000.;
    }
    let search_seed = seed;
    let n = data.len();
    let mut freq = [0usize; 256];
    for (x, _) in data {
        for (i, &c) in x.iter().enumerate() {
            if !c.is_ascii_alphanumeric() && !x[..i].contains(&c) {
                freq[c as usize] += 1;
            }
        }
    }
    let mut ds: B = (0..=255u8).filter(|&c| freq[c as usize] > 0).collect();
    ds.sort_by_key(|&c| n - freq[c as usize]);
    ds.truncate(4);
    for _ in 0..192 {
        draw(&mut seed, 1); // The original fit samples a column before sampling two rows.
        let a = &data[draw(&mut seed, n)].0;
        let b = &data[draw(&mut seed, n)].0;
        if a == b {
            continue;
        }
        let d = ds.get(draw(&mut seed, ds.len())).copied().unwrap_or(0);
        let op = draw(&mut seed, if ds.is_empty() { 8 } else { 18 }) as u8;
        let y = transform(op, d, a.to_vec());
        if y != transform(op, d, b.to_vec()) {
            neuron(&mut w, a, &y, Some(1.));
            neuron(&mut w, b, &y, Some(-1.));
        }
    }
    (w, search_seed)
}

enum Op {
    Emit(usize),
    StopZero(usize),
    Inc(usize),
    Dec(usize),
    Add(usize, usize),
    Jump(usize),
}
impl Copy for Op {}
impl Clone for Op {
    fn clone(&self) -> Self {
        *self
    }
}
use Op::*;
type Program = Vec<Op>;
const LIMIT: usize = 1000;

fn choices(len: usize) -> Program {
    let mut ops = vec![];
    for r in 0..3 {
        ops.extend([Emit(r), StopZero(r), Inc(r), Dec(r)]);
        for s in 0..3 {
            ops.push(Add(r, s));
        }
    }
    for address in 0..len {
        ops.push(Jump(address));
    }
    ops
}

// Reject a prefix only if an emitted byte is already wrong, it has
// permanently halted too early, or it exceeds the instruction bound.
fn simulate(p: &[Op], (mut r, goal): Example) -> Option<(Registers, usize, bool)> {
    let (mut pc, mut written) = (0, 0);
    for _ in 0..LIMIT {
        let Some(&op) = p.get(pc) else { return Some((r, written, false)) };
        pc += 1;
        match op {
            Emit(i) => {
                if goal.get(written) != Some(&r[i]) {
                    return None;
                }
                written += 1;
            }
            StopZero(i) => {
                if r[i] == 0 {
                    return (written == goal.len()).then_some((r, written, true));
                }
            }
            Inc(i) => r[i] = r[i].wrapping_add(1),
            Dec(i) => r[i] = r[i].wrapping_sub(1),
            Add(i, j) => r[i] = r[i].wrapping_add(r[j]),
            Jump(a) => pc = a,
        }
    }
    None
}

// Project the live registers across cases. A promising prefix leaves
// values related to the next bytes or the number of bytes still needed.
fn evaluate(p: &[Op], data: &[Example], net: &mut Net) -> Option<(bool, f32, B)> {
    let mut state = vec![];
    let mut cols: [B; 3] = Default::default();
    let (mut next, mut left) = (vec![], vec![]);
    let mut complete = true;
    let mut score = 0.;
    for &row in data {
        let (r, k, stopped) = simulate(p, row)?;
        complete &= k == row.1.len();
        score += 4. * k as f32 + 2. * stopped as u8 as f32;
        state.extend([k as u8, stopped as u8]);
        if !stopped {
            state.extend(r);
            for j in 0..3 {
                cols[j].push(r[j]);
            }
            left.push((row.1.len() - k) as u8);
            next.push(row.1.get(k).copied().unwrap_or(0));
        }
    }
    for y in [&next, &left] {
        let s = cols.iter().map(|x| neuron(net, x, y, None)).fold(f32::NEG_INFINITY, f32::max);
        score += s;
    }
    Some((complete, score, state))
}

fn search(data: &[Example], net: &mut Net, prior: &[Op], mut seed: u64) -> (Program, usize) {
    let mut tried = 0;
    // Reuse the last exact program, then try inserting one instruction at
    // every position. Fall back to a fresh search if these changes fail.
    if !prior.is_empty() {
        tried += 1;
        if matches!(evaluate(prior, data, net), Some((true, _, _))) {
            return (prior.to_vec(), tried);
        }
        for i in 0..=prior.len() {
            for op in choices(i) {
                if tried >= LIMIT {
                    return (vec![], tried);
                }
                let mut p = prior.to_vec();
                for t in &mut p {
                    if let Jump(j) = t {
                        if *j > i {
                            *j += 1;
                        }
                    }
                }
                p.insert(i, op);
                tried += 1;
                if matches!(evaluate(&p, data, net), Some((true, _, _))) {
                    return (p, tried);
                }
            }
        }
    }
    let mut beam = vec![vec![]];
    while tried < LIMIT && !beam.is_empty() {
        let mut pool: Vec<(Program, f32, B)> = vec![];
        for prefix in beam {
            let mut ops = choices(prefix.len());
            while !ops.is_empty() {
                if tried >= LIMIT {
                    return (vec![], tried);
                }
                let j = draw(&mut seed, ops.len());
                let mut p = prefix.clone();
                p.push(ops.swap_remove(j));
                tried += 1;
                let Some((ok, score, state)) = evaluate(&p, data, net) else { continue };
                if ok {
                    return (p, tried);
                }
                if !pool.iter().any(|c| c.2 == state) {
                    pool.push((p, score, state));
                }
            }
        }
        pool.sort_by(|a, b| b.1.total_cmp(&a.1));
        beam = pool.into_iter().take(7).map(|v| v.0).collect();
    }
    (vec![], tried)
}

// Encode each instruction by its position in choices(pc). Memory contains
// no queries, formatting, generated source or fitted weights.
fn pack(p: &[Op]) -> B {
    if p.is_empty() {
        return vec![];
    }
    let mut buf = b"SP1".to_vec();
    for &op in p {
        let k = match op {
            Emit(r) => 7 * r,
            StopZero(r) => 7 * r + 1,
            Inc(r) => 7 * r + 2,
            Dec(r) => 7 * r + 3,
            Add(r, s) => 7 * r + 4 + s,
            Jump(a) => 21 + a,
        };
        buf.extend((k as u16).to_le_bytes());
    }
    buf
}

fn unpack(memory: &[u8]) -> Option<Program> {
    let body = memory.strip_prefix(b"SP1")?;
    if body.len() % 2 != 0 || body.len() > 2 * LIMIT {
        return None;
    }
    body.chunks_exact(2)
        .enumerate()
        .map(|(pc, b)| {
            let index = u16::from_le_bytes([b[0], b[1]]) as usize;
            choices(pc).get(index).copied()
        })
        .collect()
}

// Compile the selected sequence, with the same instruction limit as simulate.
fn compile(p: &[Op]) -> String {
    let mut s = String::from("fn execute(mut r:[u8;3])->Option<Vec<u8>>{");
    if p.is_empty() {
        s.push_str("None}\n");
        return s;
    }
    s += &format!("let mut out=vec![];let mut pc=0usize;for _ in 0..{LIMIT}{{match pc{{\n");
    for (j, &op) in p.iter().enumerate() {
        let code = match op {
            Emit(i) => format!("out.push(r[{i}]);"),
            StopZero(i) => format!("if r[{i}]==0 {{return Some(out);}}"),
            Inc(i) => format!("r[{i}]=r[{i}].wrapping_add(1);"),
            Dec(i) => format!("r[{i}]=r[{i}].wrapping_sub(1);"),
            Add(i, k) => format!("r[{i}]=r[{i}].wrapping_add(r[{k}]);"),
            Jump(a) => format!("pc={a};continue;"),
        };
        s += &format!("{j}=>{{{code}}},\n");
    }
    s.push_str("_=>return Some(out)} pc+=1;}None}\n");
    s
}

fn numbers(bytes: &[u8]) -> Option<B> {
    let text = str::from_utf8(bytes).ok()?;
    text.split_whitespace().map(|s| s.parse::<u8>().ok()).collect()
}

// The VM operates on byte values. At its boundary distinguish raw stdout
// from lists of decimal bytes and infer the observed whitespace.
fn outputs(replies: &[Output]) -> (Vec<B>, String) {
    let parsed: Option<Vec<B>> = replies.iter().map(|r| numbers(&r.stdout)).collect();
    if let Some(rows) = parsed {
        let mut leading = "";
        let mut separator = " ";
        let mut trailing = "";
        let mut empty = "";
        for r in replies {
            let text = str::from_utf8(&r.stdout).unwrap();
            if text.trim().is_empty() {
                empty = text;
            } else {
                leading = &text[..text.len() - text.trim_start().len()];
                trailing = &text[text.trim_end().len()..];
                let rest = text.trim().trim_start_matches(|c: char| c.is_ascii_digit());
                if !rest.is_empty() {
                    separator = &rest[..rest.len() - rest.trim_start().len()];
                }
            }
        }
        let render = format!(
            "if out.is_empty(){{{empty:?}.as_bytes().to_vec()}}else{{
            let middle=out.iter().map(|x|x.to_string()).collect::<Vec<_>>().join({separator:?});
            ({leading:?}.to_owned()+&middle+{trailing:?}).into_bytes()
        }}"
        );
        return (rows, render);
    }
    (replies.iter().map(|r| r.stdout.clone()).collect(), "out".into())
}

fn learn(starters: Vec<Input>, ask: &mut dyn FnMut(Input) -> Output, memory: B, seed: u64) -> Submission {
    // Use the lab's six-example budget. Replay valid starters in order, then
    // fill any vacancies with small unrepresented counts and independent bytes.
    let mut probes: Vec<(Registers, Input)> = vec![];
    for input in starters {
        let Some(r) = numbers(&input.stdin).and_then(|v| Registers::try_from(v).ok()) else { continue };
        if !probes.iter().any(|p| p.0 == r) {
            probes.push((r, input));
        }
        if probes.len() == 6 {
            break;
        }
    }
    let mut rng = seed;
    for n in 0..6u8 {
        if probes.len() == 6 {
            break;
        }
        if probes.iter().any(|p| p.0[0] == n) {
            continue;
        }
        let x = draw(&mut rng, 16) as u8;
        let d = draw(&mut rng, 16) as u8;
        let stdin = format!("{n} {x} {d}\n").into_bytes();
        probes.push(([n, x, d], Input { stdin, ..Input::default() }));
    }
    let (inputs, replies): (Vec<_>, Vec<_>) = probes.into_iter().map(|(r, i)| (r, ask(i))).unzip();
    let (ys, render) = outputs(&replies);
    let data: Vec<Example> = inputs.into_iter().zip(ys.iter().map(Vec::as_slice)).collect();
    let (mut w, search_seed) = train(&data, seed);
    let prior = unpack(&memory).unwrap_or_default();
    let (program, _) = search(&data, &mut w, &prior, search_seed);
    let mut source = compile(&program);
    source += &format!(
        "fn run(i:Input)->Output{{
        let mut o=Output{{files:i.files,..Output::default()}};
        let Ok(s)=String::from_utf8(i.stdin) else {{return o}};
        let Some(r)=s.split_whitespace().map(|v|v.parse::<u8>().ok())
            .collect::<Option<Vec<_>>>().and_then(|v|<[u8;3]>::try_from(v).ok()) else {{return o}};
        if let Some(out)=execute(r){{o.stdout={render};}}
        o
    }}"
    );
    Submission { source, memory: pack(&program) }
}
