// Quillmoth. Infer a loop bound and a recurrence, then try to falsify them.
// Scalars are postfix programs. Slots alternate between bytes and decimal
// words for stdin, each argument after the command, and each named file.
type B = Vec<u8>;
type Code = Vec<u16>;
type View = Vec<Vec<i64>>;
type Row = (Input, Output);
const I: u16 = 256;
const PREV: u16 = 257;
const ADD: u16 = 258;
const SIZE: u16 = 270;
const GET: u16 = 400;
const OPS: [u16; 6] = [ADD, ADD + 1, ADD + 2, ADD + 3, ADD + 4, ADD + 5];

fn combine(op: u16, x: i64, y: i64) -> i64 {
    match op - ADD {
        0 => x.wrapping_add(y),
        1 => x.wrapping_sub(y),
        2 => x.wrapping_mul(y),
        3 => x ^ y,
        4 => x & y,
        _ => y.wrapping_sub(x),
    }
}
fn read(v: &[i64], j: i64) -> i64 {
    v.get(j as usize).copied().unwrap_or(0)
}
fn eval(e: &[u16], v: &View, i: i64, p: i64) -> i64 {
    let mut a = [0i64; 48];
    let mut k = 0;
    for &t in e {
        match t {
            0..=255 => a[k] = t as i64,
            I => a[k] = i,
            PREV => a[k] = p,
            _ if t >= GET => {
                k -= 1;
                a[k] = read(&v[(t - GET) as usize], a[k]);
            }
            _ if t >= SIZE => a[k] = v[(t - SIZE) as usize].len() as i64,
            _ => {
                k -= 2;
                a[k] = combine(t, a[k], a[k + 1]);
            }
        }
        k += 1;
    }
    a[0]
}
fn render(e: &[u16]) -> String {
    let mut a: Vec<String> = vec![];
    for &t in e {
        let s = match t {
            0..=255 => format!("{t}i64"),
            I => "j".into(),
            PREV => "p".into(),
            _ if t >= GET => format!("v[{}].get(({}) as usize).copied().unwrap_or(0)", t - GET, a.pop().unwrap()),
            _ if t >= SIZE => format!("(v[{}].len() as i64)", t - SIZE),
            _ => {
                let y = a.pop().unwrap();
                let x = a.pop().unwrap();
                match t - ADD {
                    0 => format!("{x}.wrapping_add({y})"),
                    1 => format!("{x}.wrapping_sub({y})"),
                    2 => format!("{x}.wrapping_mul({y})"),
                    3 => format!("({x}^{y})"),
                    4 => format!("({x}&{y})"),
                    _ => format!("{y}.wrapping_sub({x})"),
                }
            }
        };
        a.push(s);
    }
    a.pop().unwrap()
}

// A reusable fragment has at most one free stream. Rename it at the call site.
fn bind(e: &[u16], slot: u16) -> Code {
    e.iter()
        .map(|&t| {
            if t >= GET {
                GET + slot
            } else if t >= SIZE {
                SIZE + slot
            } else {
                t
            }
        })
        .collect()
}
fn remember(lib: &mut Vec<Code>, e: &[u16]) {
    if e.len() < 3 || e.len() > 16 {
        return;
    }
    let slot = |t: u16| if t >= GET { t - GET } else { t - SIZE };
    let mut refs = e.iter().filter(|&&t| t >= SIZE).map(|&t| slot(t));
    if let Some(k) = refs.next() {
        if refs.any(|j| j != k) {
            return;
        }
    }
    let f = bind(e, 0);
    lib.retain(|p| p != &f);
    lib.insert(0, f);
    lib.truncate(10);
}

// One point identifies an example, position, previous emission and goal.
// Merge equivalent candidates on a sample. Verify solutions on all points.
type Point = (usize, i64, i64, i64);
type Term = (Code, Vec<i64>);
fn solve(rows: &[View], pts: &[Point], bytes: bool, lib: &[Code]) -> Option<Code> {
    let samples: Vec<_> = (0..pts.len().min(32)).map(|q| pts[q * pts.len() / pts.len().min(32)]).collect();
    let norm = |x: i64| if bytes { x as u8 as i64 } else { x };
    let exact = |e: &Code| pts.iter().all(|&(r, i, p, y)| norm(eval(e, &rows[r], i, p)) == y);
    let slots = rows[0].len() as u16;
    let mut atoms = vec![vec![0], vec![1], vec![2], vec![I], vec![PREV]];
    if (0..256).contains(&pts[0].3) {
        atoms.push(vec![pts[0].3 as u16]);
    }
    for s in 0..slots {
        atoms.push(vec![SIZE + s]);
        atoms.push(vec![SIZE + s, 1, ADD + 1]);
        for k in [I, 0, 1, 2] {
            atoms.push(vec![k, GET + s]);
        }
    }
    for f in lib {
        for s in 0..slots {
            atoms.push(bind(f, s));
        }
    }
    let mut base: Vec<Term> = vec![];
    for e in atoms {
        let ys: Vec<_> = samples.iter().map(|&(r, i, p, _)| eval(&e, &rows[r], i, p)).collect();
        if ys.iter().zip(&samples).all(|(&x, q)| norm(x) == q.3) && exact(&e) {
            return Some(e);
        }
        if base.len() < 32 && !base.iter().any(|t| t.1 == ys) {
            base.push((e, ys));
        }
    }
    // Infer literal offsets and XOR masks from one point, then verify them.
    for (a, x) in &base {
        let y = samples[0].3;
        for (op, c) in [(ADD, norm(y.wrapping_sub(x[0]))), (ADD + 3, norm(y ^ x[0]))] {
            if (0..=255).contains(&c) && samples.iter().zip(x).all(|(q, &v)| norm(combine(op, v, c)) == q.3) {
                let mut e = a.clone();
                e.extend([c as u16, op]);
                if exact(&e) {
                    return Some(e);
                }
            }
        }
    }
    // Two arithmetic steps, with an extra lookup for computed addresses.
    let mut bank = base.clone();
    for depth in 0..3 {
        let mut next = vec![];
        for (a, x) in &bank {
            for s in 0..slots {
                let at = |k: usize| read(&rows[samples[k].0][s as usize], x[k]);
                let expand = depth == 0 || (depth == 1 && a.len() <= 3);
                if expand || (0..samples.len()).all(|k| norm(at(k)) == samples[k].3) {
                    let mut e = a.clone();
                    e.push(GET + s);
                    if exact(&e) {
                        return Some(e);
                    }
                    if expand {
                        next.push((e, (0..samples.len()).map(at).collect::<Vec<_>>()));
                    }
                }
            }
            for (b, y) in &base {
                if a.len() + b.len() > 42 {
                    continue;
                }
                for op in OPS {
                    let at = |k: usize| combine(op, x[k], y[k]);
                    let ok = (0..samples.len()).all(|k| norm(at(k)) == samples[k].3);
                    if depth != 0 && !ok {
                        continue;
                    }
                    let mut e = a.clone();
                    e.extend(b);
                    e.push(op);
                    if ok && exact(&e) {
                        return Some(e);
                    }
                    if depth == 0 {
                        next.push((e, (0..samples.len()).map(at).collect()));
                    }
                }
            }
        }
        next.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.len().cmp(&b.0.len())));
        next.dedup_by(|a, b| a.1 == b.1);
        bank = next;
    }
    None
}

// A nonempty separator selects decimal emission. An empty body is a literal.
struct Law {
    n: Code,
    body: Code,
    sep: B,
    tail: B,
}
fn words(x: &[u8]) -> Vec<i64> {
    str::from_utf8(x).ok().and_then(|s| s.split_whitespace().map(|z| z.parse().ok()).collect()).unwrap_or_default()
}
impl Law {
    fn literal(b: B) -> Self {
        Self { n: vec![], body: vec![], sep: vec![], tail: b }
    }
    fn apply(&self, v: &View) -> B {
        if self.n.is_empty() {
            return self.tail.clone();
        }
        let mut out = vec![];
        let mut p = 0;
        for j in 0..eval(&self.n, v, 0, 0).clamp(0, 16384) {
            p = eval(&self.body, v, j, p);
            if self.sep.is_empty() {
                p = p as u8 as i64;
                out.push(p as u8);
            } else {
                if j > 0 {
                    out.extend(&self.sep);
                }
                out.extend(p.to_string().bytes());
            }
        }
        out.extend(&self.tail);
        out
    }
    fn emit(&self) -> String {
        if self.n.is_empty() {
            return format!("vec!{:?}", self.tail);
        }
        let push = if self.sep.is_empty() {
            "p=p as u8 as i64;b.push(p as u8);".into()
        } else {
            format!("if j>0{{b.extend_from_slice(&{:?});}} b.extend(p.to_string().bytes());", self.sep)
        };
        format!(
            "{{let mut b=vec![];let j=0i64;let mut p=0i64;
for j in 0..({}).clamp(0,16384){{p={};{push}}}
b.extend_from_slice(&{:?});b}}",
            render(&self.n),
            render(&self.body),
            self.tail
        )
    }
}

fn infer(v: &[View], ys: &[B], lib: &[Code]) -> Option<Law> {
    if ys.iter().all(|y| y == &ys[0]) {
        return Some(Law::literal(ys[0].clone()));
    }
    // Learn a common numeric separator and suffix, or work on raw bytes.
    for decimal in [true, false] {
        let (mut sep, mut tail) = (vec![], vec![]);
        if decimal {
            if ys.iter().any(|y| !y.is_empty() && words(y).is_empty() && !y.iter().all(u8::is_ascii_whitespace)) {
                continue;
            }
            let Some(y) = ys.iter().max_by_key(|y| words(y).len()) else { continue };
            let Ok(s) = str::from_utf8(y) else { continue };
            let Some(a) = s.split_whitespace().next() else { continue };
            tail = s[s.trim_end().len()..].as_bytes().to_vec();
            let end = &s.trim()[a.len()..];
            sep = end.as_bytes()[..end.len() - end.trim_start().len()].to_vec();
            if sep.is_empty() {
                sep.push(b' ');
            }
            if sep.len() > 32 {
                continue;
            }
        }
        let mut counts = vec![];
        let mut pts = vec![];
        for (r, y) in ys.iter().enumerate() {
            let nums = if decimal { words(y) } else { y.iter().map(|&b| b as i64).collect() };
            counts.push((r, 0, 0, nums.len() as i64));
            let mut p = 0;
            for (j, x) in nums.into_iter().enumerate() {
                pts.push((r, j as i64, p, x));
                p = x;
            }
        }
        if pts.is_empty() {
            continue;
        }
        let Some(n) = solve(v, &counts, false, lib) else { continue };
        let Some(body) = solve(v, &pts, !decimal, lib) else { continue };
        let law = Law { n, body, sep, tail };
        if v.iter().zip(ys).all(|(x, y)| law.apply(x) == *y) {
            return Some(law);
        }
    }
    None
}

struct Theory {
    argc: usize,
    keys: Vec<String>,
    // Fields 0..2 are status, stdout and stderr. Later fields edit the file map.
    fields: Vec<(usize, Option<Law>)>,
    exact: bool,
}
impl Theory {
    fn teach(&self, lib: &mut Vec<Code>) {
        if !self.exact {
            return;
        }
        for (_, law) in &self.fields {
            if let Some(l) = law {
                remember(lib, &l.n);
                remember(lib, &l.body);
            }
        }
    }
    fn view(&self, x: &Input) -> View {
        let mut v = vec![];
        let mut add = |b: &[u8]| {
            v.push(b.iter().map(|&c| c as i64).collect());
            v.push(words(b));
        };
        add(&x.stdin);
        for k in 1..=self.argc {
            add(x.argv.get(k).map_or(&[], |s| s.as_bytes()));
        }
        for k in &self.keys {
            add(x.files.get(k).map_or(&[], |b| b.as_slice()));
        }
        v
    }
    fn predict(&self, x: &Input) -> Output {
        let v = self.view(x);
        let mut o = Output { files: x.files.clone(), ..Output::default() };
        for (k, law) in &self.fields {
            let Some(law) = law else {
                o.files.remove(&self.keys[k - 3]);
                continue;
            };
            let b = law.apply(&v);
            match *k {
                0 => o.exit_code = str::from_utf8(&b).unwrap_or("").parse().unwrap_or(0),
                1 => o.stdout = b,
                2 => o.stderr = b,
                _ => {
                    o.files.insert(self.keys[k - 3].clone(), b);
                }
            }
        }
        o
    }
    fn emit(&self) -> String {
        let mut s = String::from("let mut v:Vec<Vec<i64>>=vec![];
let mut add=|b:&[u8]|{v.push(b.iter().map(|&c|c as i64).collect());
v.push(str::from_utf8(b).ok().and_then(|s|s.split_whitespace().map(|z|z.parse().ok()).collect()).unwrap_or_default());};
add(&x.stdin);\n");
        for k in 1..=self.argc {
            s += &format!("add(x.argv.get({k}).map_or(&[],|a|a.as_bytes()));\n");
        }
        for k in &self.keys {
            s += &format!("add(x.files.get({k:?}).map_or(&[],|b|b.as_slice()));\n");
        }
        for (k, law) in &self.fields {
            let Some(law) = law else {
                s += &format!("o.files.remove({:?});\n", self.keys[k - 3]);
                continue;
            };
            let code = law.emit();
            match *k {
                0 => s += &format!("o.exit_code=str::from_utf8(&{code}).unwrap_or(\"\").parse().unwrap_or(0);\n"),
                1 => s += &format!("o.stdout={code};\n"),
                2 => s += &format!("o.stderr={code};\n"),
                _ => s += &format!("o.files.insert({:?}.into(),{code});\n", self.keys[k - 3]),
            }
        }
        s
    }
}

fn fit(rows: &[Row], lib: &[Code]) -> Theory {
    let mut keys = vec![];
    for (x, y) in rows {
        for k in x.files.keys().chain(y.files.keys()) {
            if !keys.contains(k) && keys.len() < 8 {
                keys.push(k.clone());
            }
        }
    }
    let argc = rows.iter().map(|r| r.0.argv.len()).max().unwrap_or(0).saturating_sub(1).min(8);
    let mut m = Theory { argc, keys, fields: vec![], exact: true };
    let vs: Vec<_> = rows.iter().map(|r| m.view(&r.0)).collect();
    for k in 0..m.keys.len() + 3 {
        if k >= 3 {
            let name = &m.keys[k - 3];
            if rows.iter().all(|(x, y)| x.files.get(name) == y.files.get(name)) {
                continue;
            }
            if rows.iter().all(|(_, y)| !y.files.contains_key(name)) {
                m.fields.push((k, None));
                continue;
            }
        }
        let ys: Vec<B> = rows
            .iter()
            .map(|(_, y)| match k {
                0 => y.exit_code.to_string().into_bytes(),
                1 => y.stdout.clone(),
                2 => y.stderr.clone(),
                _ => y.files.get(&m.keys[k - 3]).cloned().unwrap_or_default(),
            })
            .collect();
        if ys.iter().all(|y| y.len() <= 16384) {
            if let Some(law) = infer(&vs, &ys, lib) {
                m.fields.push((k, Some(law)));
                continue;
            }
        }
        m.exact = false;
        let common = ys.iter().max_by_key(|b| ys.iter().filter(|c| c == b).count()).unwrap();
        if common.len() < 2048 {
            m.fields.push((k, Some(Law::literal(common.clone()))));
        }
    }
    m.exact &= rows.iter().all(|r| m.predict(&r.0) == r.1);
    m
}

type Net = [[f32; 13]; 6];
type Features = [f32; 12];
// Predict a wrong answer using the edit type, channel and location.
// Six tanh units with a linear output. Train only after making the prediction.
fn surprise(w: &mut Net, f: Features, label: Option<bool>) -> f32 {
    let h = w.map(|r| r.iter().zip(f).map(|(x, y)| x * y).sum::<f32>().tanh());
    let y = 0.5 + w.iter().zip(h).map(|(r, a)| r[12] * a).sum::<f32>();
    if let Some(miss) = label {
        let g = 0.045 * (miss as u8 as f32 - y);
        for (r, a) in w.iter_mut().zip(h) {
            let d = g * r[12] * (1. - a * a);
            for j in 0..12 {
                r[j] += d * f[j];
            }
            r[12] += g * a;
        }
    }
    y
}
fn pick(seed: &mut u64, n: usize) -> usize {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed >> 32) as usize % n.max(1)
}
fn change(b: &mut B, f: &mut Features, s: &mut u64) {
    if b.len() > 16384 {
        return;
    }
    let mut l = 0;
    let mut r = b.len();
    if r > 0 && pick(s, 4) != 0 {
        l = pick(s, r);
        r = l + 1;
        let kind = |c: u8| (c.is_ascii_digit(), c.is_ascii_alphabetic());
        let k = kind(b[l]);
        if k.0 || k.1 {
            while l > 0 && kind(b[l - 1]) == k {
                l -= 1;
            }
            while r < b.len() && kind(b[r]) == k {
                r += 1;
            }
        }
    }
    let mut v = b[l..r].to_vec();
    f[11] = v.iter().all(u8::is_ascii_digit) as u8 as f32;
    let op = pick(s, 5);
    if op == 0 && v.len() > 1 && pick(s, 3) != 0 {
        v.truncate(1 + pick(s, v.len() - 1));
    } else if op == 0 {
        v.clear();
    }
    f[4 + op] = 1.;
    f[9] = (l == 0) as u8 as f32;
    f[10] = (r == b.len()) as u8 as f32;
    match op {
        0 => (),
        1 => v.reverse(),
        2 if !v.iter().all(u8::is_ascii_digit) => v.extend_from_within(..),
        3 => {
            if let Some(c) = v.first_mut() {
                *c = if *c == b'9' { b'0' } else { c.wrapping_add(1) };
            }
        }
        _ => {
            if v.is_empty() {
                v.resize(1 + pick(s, 6), b'a');
            }
            for c in &mut v {
                if c.is_ascii_digit() {
                    *c = b'0' + pick(s, 10) as u8;
                } else if c.is_ascii_alphabetic() {
                    *c = b'a' + pick(s, 26) as u8;
                }
            }
        }
    }
    b.splice(l..r, v);
}
struct Study {
    name: Option<String>,
    rows: Vec<Row>,
    model: Option<Theory>,
    fitted: usize,
    verified: usize,
    done: bool,
}
fn propose(g: &Study, groups: &[Study], w: &mut Net, s: &mut u64) -> Option<(Input, Features)> {
    let mut best = None;
    let mut high = f32::NEG_INFINITY;
    for _ in 0..28 {
        let mut x = g.rows[pick(s, g.rows.len())].0.clone();
        let mut f = [0.; 12];
        f[0] = 1.;
        let n = x.argv.len().saturating_sub(1);
        let k = pick(s, 1 + n + x.files.len());
        if pick(s, 6) == 0 {
            let other = &groups[pick(s, groups.len())].rows;
            x.files = other[pick(s, other.len())].1.files.clone();
            f[3] = 1.;
        } else if k == 0 {
            change(&mut x.stdin, &mut f, s);
        } else if k <= n {
            let a = &mut x.argv[k];
            if x.files.contains_key(a) {
                continue;
            }
            f[1] = 1.;
            let mut b = a.as_bytes().to_vec();
            change(&mut b, &mut f, s);
            if b.contains(&0) {
                continue;
            }
            let Ok(v) = String::from_utf8(b) else { continue };
            *a = v;
        } else {
            f[2] = 1.;
            let b = x.files.values_mut().nth(k - n - 1).unwrap();
            change(b, &mut f, s);
        }
        if g.rows.iter().any(|r| r.0 == x) {
            continue;
        }
        // Disambiguate fixed-size and input-sized programs before stopping.
        let size = |z: &Input| {
            if k == 0 {
                z.stdin.len()
            } else if k <= n {
                z.argv.get(k).map_or(0, String::len)
            } else {
                z.files.values().nth(k - n - 1).map_or(0, Vec::len)
            }
        };
        let length_trial = g.rows.len() < 10 && !g.rows.iter().any(|r| size(&r.0) == size(&x));
        let score = surprise(w, f, None) + pick(s, 500) as f32 / 1000. + length_trial as u8 as f32;
        if score > high {
            best = Some((x, f));
            high = score;
        }
    }
    best
}

// QM1 holds 78 quantized weights followed by up to ten single-input
// formulas, each padded to sixteen 16-bit instructions.
fn restore(m: &[u8], w: &mut Net) -> Vec<Code> {
    let mut lib = vec![];
    if m.starts_with(b"QM1") && m.len() >= 81 {
        for (v, b) in w.iter_mut().flatten().zip(&m[3..]) {
            *v = (*b as f32 - 128.) / 48.;
        }
        for p in m[81..].chunks_exact(32).take(10) {
            let mut e = vec![];
            let mut k = 0;
            for bytes in p.chunks_exact(2) {
                let t = u16::from_le_bytes([bytes[0], bytes[1]]);
                match t {
                    0..=PREV | SIZE => k += 1,
                    GET if k > 0 => (),
                    _ if OPS.contains(&t) && k >= 2 => k -= 1,
                    _ => break,
                }
                e.push(t);
            }
            if k == 1 && e.len() >= 3 {
                lib.push(e);
            }
        }
    }
    lib
}

fn learn(starts: Vec<Input>, ask: &mut dyn FnMut(Input) -> Output, memory: B, mut seed: u64) -> Submission {
    let mut w = [[0.; 13]; 6];
    for v in w.iter_mut().flatten() {
        *v = (pick(&mut seed, 401) as f32 - 200.) / 1000.;
    }
    let mut lib = restore(&memory, &mut w);
    let mut groups: Vec<Study> = vec![];
    let mut calls = 0;
    let mut initial = starts;
    if initial.is_empty() {
        initial.push(Input::default());
    }
    // Reserve probes for active tests, even when many starters repeat a command.
    for x in initial {
        if calls == 32 {
            break;
        }
        let name = x.argv.first().cloned();
        if !groups.iter().any(|g| g.name == name) {
            groups.push(Study {
                name: name.clone(),
                rows: vec![],
                model: None,
                fitted: 0,
                verified: 0,
                done: false,
            });
        }
        let g = groups.iter_mut().find(|g| g.name == name).unwrap();
        if g.rows.len() < 3 && !g.rows.iter().any(|r| r.0 == x) {
            g.rows.push((x.clone(), ask(x)));
            calls += 1;
        }
    }
    while calls < 64 {
        let Some(k) = (0..groups.len()).filter(|&k| !groups[k].done).min_by_key(|&k| groups[k].rows.len()) else {
            break;
        };
        let Some((x, f)) = propose(&groups[k], &groups, &mut w, &mut seed) else {
            groups[k].done = true;
            continue;
        };
        let g = &mut groups[k];
        if g.model.is_none() || (g.rows.len() >= g.fitted + 4 && g.verified == 0) {
            g.model = Some(fit(&g.rows, &lib));
            g.fitted = g.rows.len();
        }
        let m = g.model.as_mut().unwrap();
        let guess = m.predict(&x);
        let y = ask(x.clone());
        calls += 1;
        let miss = guess != y;
        surprise(&mut w, f, Some(miss));
        g.rows.push((x, y));
        m.exact &= !miss;
        g.verified = if m.exact { g.verified + 1 } else { 0 };
        if g.verified >= 6 && g.rows.len() >= 10 {
            m.teach(&mut lib);
            g.done = true;
        }
    }
    let mut source =
        String::from("fn run(x:Input)->Output{let mut o=Output{files:x.files.clone(),..Output::default()};\n");
    for g in groups {
        let model = if g.verified >= 6 { g.model.unwrap() } else { fit(&g.rows, &lib) };
        if g.rows.len() >= 4 {
            model.teach(&mut lib);
        }
        let guard = match g.name {
            Some(k) => format!("x.argv.first().is_some_and(|a|a=={k:?})"),
            None => "x.argv.is_empty()".into(),
        };
        let body = model.emit();
        if source.len() + body.len() + guard.len() < 1_990_000 {
            source += &format!("if {guard}{{\n{body}return o;}}\n");
        }
    }
    source += "o}";
    let mut memory = b"QM1".to_vec();
    memory.extend(w.iter().flatten().map(|x| (128. + 48. * x).round() as u8));
    for mut f in lib {
        f.resize(16, u16::MAX);
        for t in f {
            memory.extend(t.to_le_bytes());
        }
    }
    Submission { source, memory }
}
