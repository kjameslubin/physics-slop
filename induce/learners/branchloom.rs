// Branchloom. Learn which intermediate values look one step from a goal.
// Save the paths, but rebind their source, delimiter and framing on each run.
// A search edge is a primitive or a previously discovered sequence. Keep the
// best ten prefixes at each depth. Fit literals, concatenations and guards
// separately so the cached sequences carry no stream names or literal bytes.
// Tree leaves can memorize individual results when no common rule fits.
type B = Vec<u8>;
type Rows = Vec<(Input, Output)>;
type Column = Vec<B>;
type Net = [[f32; 10]; 6];
const OPS: u8 = 18;
const SPLIT: u8 = 8;
const BEAM: usize = 10;

fn draw(seed: &mut u64, n: usize) -> usize {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*seed >> 32) as usize % n.max(1)
}

// Each primitive gives both its value and a Rust expression in x and d.
fn step(t: u8, d: u8, mut x: B) -> (B, &'static str) {
    match t {
        0 => (x.to_ascii_uppercase(), "x.to_ascii_uppercase()"),
        1 => (x.to_ascii_lowercase(), "x.to_ascii_lowercase()"),
        2 => (x.trim_ascii().to_vec(), "x.trim_ascii().to_vec()"),
        3 => {
            x.reverse();
            (x, "{x.reverse();x}")
        }
        4 => {
            x.sort();
            (x, "{x.sort();x}")
        }
        5 => {
            x.dedup();
            (x, "{x.dedup();x}")
        }
        6 => (x.len().to_string().into_bytes(), "x.len().to_string().into_bytes()"),
        7 => (
            x.split(u8::is_ascii_whitespace).filter(|v| !v.is_empty()).count().to_string().into_bytes(),
            "x.split(u8::is_ascii_whitespace).filter(|v|!v.is_empty()).count().to_string().into_bytes()",
        ),
        8 => (x.split(|c| *c == d).next().unwrap().to_vec(), "x.split(|c|*c==d).next().unwrap().to_vec()"),
        9 => (
            x.splitn(2, |c| *c == d).nth(1).unwrap_or_default().to_vec(),
            "x.splitn(2,|c|*c==d).nth(1).unwrap_or_default().to_vec()",
        ),
        10 => (x.rsplit(|c| *c == d).next().unwrap().to_vec(), "x.rsplit(|c|*c==d).next().unwrap().to_vec()"),
        11 => {
            x.retain(|c| *c != d);
            (x, "{x.retain(|c|*c!=d);x}")
        }
        12 => (
            x.iter().filter(|c| **c == d).count().to_string().into_bytes(),
            "x.iter().filter(|c|**c==d).count().to_string().into_bytes()",
        ),
        _ => {
            let end = x.ends_with(&[d]);
            let mut p: Vec<_> = x.split(|c| *c == d).collect();
            if end {
                p.pop();
            }
            let code = match t {
                13 => {
                    p.reverse();
                    "p.reverse();"
                }
                14 => {
                    p.sort();
                    "p.sort();"
                }
                15 => {
                    p.dedup();
                    "p.dedup();"
                }
                16 => {
                    p.truncate(1);
                    "p.truncate(1);"
                }
                _ => {
                    p.reverse();
                    p.truncate(1);
                    "p.reverse();p.truncate(1);"
                }
            };
            let mut z = p.join(&d);
            if end {
                z.push(d);
            }
            (z, code)
        }
    }
}

fn emit(mut e: String, path: &[u8], d: u8) -> String {
    for &t in path {
        let op = step(t, d, vec![]).1;
        let body = if t < 13 {
            op.into()
        } else {
            format!(
                "let end=x.ends_with(&[d]);let mut p:Vec<_>=x.split(|c|*c==d).collect();
                     if end{{p.pop();}}{op}let mut z=p.join(&d);if end{{z.push(d);}}z"
            )
        };
        e = format!("{{let mut x={e};let d={d}u8;{body}}}");
    }
    e
}

// A small 8-6-1 network ranks intermediate streams. Each row contains
// a bias, eight input weights and an output weight. Train on pairs made
// locally by a primitive. Exchange the input for a different row to make
// the negative example if that row would give a different answer.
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
        a.iter().zip(b).take(128).filter(|(x, y)| x.eq_ignore_ascii_case(y)).count() as f32 / scale.min(128.),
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

fn sample(starts: &[Input], rows: &Rows, seed: &mut u64) -> Input {
    let n = rows.len();
    let mut a = starts[draw(seed, starts.len())].clone();
    if n % 5 == 0 {
        let r = &rows[draw(seed, n)];
        if r.0.files != r.1.files {
            a.files = r.1.files.clone();
            return a;
        }
    }
    if n % 4 == 0 {
        a = rows[draw(seed, n)].0.clone();
    }
    let f = draw(seed, a.files.len() + 1);
    let x = if f == 0 {
        &mut a.stdin
    } else {
        let k = a.files.keys().nth(f - 1).unwrap().clone();
        if draw(seed, 6) == 0 {
            a.files.remove(&k);
            return a;
        }
        a.files.get_mut(&k).unwrap()
    };
    // Keep punctuation intact on most edits. Sometimes vary a complete stream.
    let class = |c: u8| {
        if c.is_ascii_digit() {
            1
        } else if c.is_ascii_alphabetic() {
            2
        } else {
            0
        }
    };
    let (mut l, mut r) = (0, x.len());
    if r > 0 && draw(seed, 3) != 0 {
        l = draw(seed, r);
        r = l + 1;
        let t = class(x[l]);
        if t != 0 {
            while l > 0 && class(x[l - 1]) == t {
                l -= 1;
            }
            while r < x.len() && class(x[r]) == t {
                r += 1;
            }
        }
    }
    let mut part = x[l..r].to_vec();
    match draw(seed, 8) {
        0 => part.clear(),
        1 if !part.iter().all(u8::is_ascii_digit) => part.extend_from_within(..),
        2 => part.reverse(),
        3 => part.make_ascii_uppercase(),
        4 => part.make_ascii_lowercase(),
        _ => {
            if part.is_empty() {
                part.resize(1 + draw(seed, 8), b'a');
            }
            for c in &mut part {
                *c = match class(*c) {
                    1 => b'0' + draw(seed, 10) as u8,
                    2 => (if c.is_ascii_uppercase() { b'A' } else { b'a' }) + draw(seed, 26) as u8,
                    _ => *c,
                };
            }
        }
    }
    x.splice(l..r, part);
    a
}

// A rule covers a subset of the 64 experiments. Keep a short witness per subset.
type Rules = Vec<(u64, String, B)>;
type Stream = (String, Column, B);
fn mask(n: usize, f: impl Fn(usize) -> bool) -> u64 {
    (0..n).fold(0, |m, i| m | ((f(i) as u64) << i))
}
fn save(rs: &mut Rules, m: u64, code: String, path: &[u8]) {
    if m == 0 {
        return;
    }
    if let Some(r) = rs.iter_mut().find(|r| r.0 == m) {
        if r.1.len() > code.len() {
            *r = (m, code, path.to_vec());
        }
    } else {
        rs.push((m, code, path.to_vec()));
    }
}

fn tree(set: u64, rs: &Rules, tests: &Rules, used: &mut Vec<B>, simple: &mut bool) -> String {
    let best = |s: u64| {
        rs.iter().max_by_key(|r| ((r.0 & s).count_ones(), r.0.count_ones(), -(r.1.len() as i32))).unwrap()
    };
    let r = best(set);
    if r.0 & set != set {
        *simple = false;
        let split = tests.iter().filter(|g| g.0 & set != 0 && g.0 & set != set).max_by_key(|g| {
            let (a, b) = (set & g.0, set & !g.0);
            let (p, q) = ((a & best(a).0).count_ones(), (b & best(b).0).count_ones());
            // Prefer a simple branch covering a whole family to fits on individual rows.
            let pure = (if a.count_ones() == p { p } else { 0 }).max(if b.count_ones() == q { q } else { 0 });
            (p + q == set.count_ones(), pure, p + q, p.min(q), -(g.1.len() as i32))
        });
        if let Some(g) = split {
            let a = tree(set & g.0, rs, tests, used, simple);
            let b = tree(set & !g.0, rs, tests, used, simple);
            return format!("if {}{{{a}}}else{{{b}}}", g.1);
        }
    }
    if set.count_ones() >= 3 && !r.2.is_empty() && !used.contains(&r.2) {
        used.push(r.2.clone());
    }
    r.1.clone()
}

struct Term {
    e: String,
    v: Column,
    path: B,
    sep: Option<u8>,
    score: f32,
}

// Solve constant residuals on both sides of a term. Also test dynamic
// concatenation with the original streams, e.g. appending to a file.
fn cover(t: &Term, ys: &[Option<B>], inputs: &[Stream], rs: &mut Rules) {
    let n = ys.len();
    let xs = &t.v;
    let mut record = |m, code: String| save(rs, m, format!("Some({code})"), &t.path);
    let equal = mask(n, |i| ys[i].as_ref() == Some(&xs[i]));
    if equal != 0 {
        record(equal, t.e.clone());
    }
    let mut frames = vec![];
    for (x, y) in xs.iter().zip(ys) {
        let Some(y) = y else { continue };
        if x.is_empty() || y.len() <= x.len() || y.len() - x.len() > 128 {
            continue;
        }
        if let Some(j) = y.windows(x.len()).position(|s| s == x) {
            let frame = (&y[..j], &y[j + x.len()..]);
            if !frames.contains(&frame) {
                frames.push(frame);
            }
        }
    }
    for (l, r) in frames {
        let m = mask(n, |i| {
            ys[i].as_ref().is_some_and(|y| {
                y.len() == l.len() + xs[i].len() + r.len()
                    && y.starts_with(l)
                    && y.ends_with(r)
                    && y[l.len()..y.len() - r.len()] == xs[i]
            })
        });
        if m.count_ones() >= 2 {
            record(m, format!("[vec!{l:?},{},vec!{r:?}].concat()", t.e));
        }
    }
    for (name, col, _) in inputs {
        for rev in [false, true] {
            let m = mask(n, |i| {
                ys[i].as_ref().is_some_and(|y| {
                    let (a, b) = if rev { (&xs[i], &col[i]) } else { (&col[i], &xs[i]) };
                    a.len() + b.len() == y.len() && y.starts_with(a) && y.ends_with(b)
                })
            });
            if m.count_ones() >= 2 {
                let (a, b) = if rev { (&t.e, name) } else { (name, &t.e) };
                record(m, format!("[{a},{b}].concat()"));
            }
        }
    }
}

fn discover(w: &mut Net, inputs: &[Stream], ys: &[Option<B>], lib: &[B], rs: &mut Rules) {
    let n = ys.len();
    let full = u64::MAX >> (64 - n);
    let mut frontier = vec![];
    for (i, (e, v, _)) in inputs.iter().enumerate() {
        let root = Term { e: e.clone(), v: v.clone(), path: vec![], sep: None, score: 0. };
        cover(&root, ys, inputs, rs);
        frontier.push((i, root));
    }
    // Bound work on long streams while keeping the first layer available.
    let volume = inputs.iter().flat_map(|s| &s.1).map(Vec::len).sum::<usize>();
    let depth = if volume > 262144 {
        1
    } else if volume > 32768 {
        2
    } else {
        3
    };
    let mut steps = lib.to_vec();
    for k in 0..OPS {
        if !steps.contains(&vec![k]) {
            steps.push(vec![k]);
        }
    }
    for _ in 0..depth {
        if rs.iter().any(|r| r.0 == full) {
            return;
        }
        let mut next: Vec<(usize, Term)> = vec![];
        for (i, p) in frontier {
            for tail in &steps {
                if p.path.len() + tail.len() > 7 {
                    continue;
                }
                let ds: &[u8] = if p.sep.is_none() && tail.iter().any(|k| *k >= SPLIT) {
                    &inputs[i].2
                } else {
                    &[p.sep.unwrap_or(0)]
                };
                for &d in ds {
                    let v: Column =
                        p.v.iter().map(|x| tail.iter().fold(x.clone(), |a, &k| step(k, d, a).0)).collect();
                    if v == p.v || v.iter().all(|a| a == &v[0]) || next.iter().any(|(_, t)| t.v == v) {
                        continue;
                    }
                    let path = [p.path.as_slice(), tail].concat();
                    let sep = path.iter().any(|k| *k >= SPLIT).then_some(d);
                    let mut t = Term { e: emit(p.e.clone(), tail, d), v, path, sep, score: 0. };
                    cover(&t, ys, inputs, rs);
                    if rs.iter().any(|r| r.0 == full) {
                        return;
                    }
                    // The neural ranking only prunes future expansions. A claimed
                    // match must agree byte-for-byte independently of this score.
                    for j in (0..n).step_by((n / 10).max(1)) {
                        if let Some(y) = &ys[j] {
                            t.score += neuron(w, &t.v[j], y, None) + (t.v[j] == *y) as u8 as f32;
                        }
                    }
                    let at = next.partition_point(|(_, u)| u.score >= t.score);
                    if at < BEAM {
                        next.insert(at, (i, t));
                        next.truncate(BEAM);
                    }
                }
            }
        }
        frontier = next;
    }
}

fn fit(rows: &Rows, w: &mut Net, lib: &[B], mut seed: u64) -> (String, Vec<B>, bool) {
    let n = rows.len();
    let full = u64::MAX >> (64 - n);
    let mut tests = vec![];
    let mut keys = vec![];
    for (a, b) in rows {
        for k in a.files.keys().chain(b.files.keys()) {
            if !keys.contains(k) {
                keys.push(k.clone());
            }
        }
    }
    let mut inputs = vec![];
    for i in 0..=keys.len() {
        let (e, v): (String, Column) = if i == 0 {
            ("i.stdin.clone()".into(), rows.iter().map(|r| r.0.stdin.clone()).collect())
        } else {
            let k = &keys[i - 1];
            let m = mask(n, |j| rows[j].0.files.contains_key(k));
            if m == 0 {
                continue;
            }
            save(&mut tests, m, format!("i.files.contains_key({k:?})"), &[]);
            (
                format!("i.files.get({k:?}).cloned().unwrap_or_default()"),
                rows.iter().map(|r| r.0.files.get(k).cloned().unwrap_or_default()).collect(),
            )
        };
        let mut freq = [0usize; 256];
        for x in &v {
            let mut seen = [false; 256];
            for &c in x {
                if !c.is_ascii_alphanumeric() && !seen[c as usize] {
                    freq[c as usize] += 1;
                    seen[c as usize] = true;
                }
            }
        }
        let mut ds: B = (0..=255u8).filter(|&c| freq[c as usize] > 0).collect();
        ds.sort_by_key(|&d| n - freq[d as usize]);
        ds.truncate(4);
        for &d in &ds {
            save(&mut tests, mask(n, |j| v[j].contains(&d)), format!("{e}.contains(&{d})"), &[]);
        }
        for x in &v {
            if x.len() <= 256 {
                save(&mut tests, mask(n, |j| v[j] == *x), format!("{e}==vec!{x:?}"), &[]);
            }
            for &d in &ds {
                if let Some(z) = x.iter().position(|c| *c == d).filter(|z| *z < 64) {
                    let head = &x[..=z];
                    save(
                        &mut tests,
                        mask(n, |j| v[j].starts_with(head)),
                        format!("{e}.starts_with(&{head:?})"),
                        &[],
                    );
                }
            }
        }
        inputs.push((e, v, ds));
    }
    for _ in 0..192 {
        let (_, v, ds) = &inputs[draw(&mut seed, inputs.len())];
        let a = &v[draw(&mut seed, n)];
        let b = &v[draw(&mut seed, n)];
        if a == b || a.is_empty() {
            continue;
        }
        let d = ds.get(draw(&mut seed, ds.len())).copied().unwrap_or(0);
        let op = draw(&mut seed, if ds.is_empty() { SPLIT } else { OPS } as usize) as u8;
        let y = step(op, d, a.clone()).0;
        if y != step(op, d, b.clone()).0 {
            neuron(w, a, &y, Some(1.));
            neuron(w, b, &y, Some(-1.));
        }
    }
    let mut used = vec![];
    let mut simple = true;
    let mut status = vec![];
    for (_, b) in rows {
        save(&mut status, mask(n, |j| rows[j].1.exit_code == b.exit_code), b.exit_code.to_string(), &[]);
    }
    let code = tree(full, &status, &tests, &mut used, &mut simple);
    let mut src = format!("fn run(i:Input)->Output{{let mut o=Output{{exit_code:{code},files:i.files.clone(),..Output::default()}};\n");
    for k in 0..keys.len() + 2 {
        let mut rs = vec![];
        let ys: Vec<_> = rows
            .iter()
            .map(|(_, b)| match k {
                0 => Some(b.stdout.clone()),
                1 => Some(b.stderr.clone()),
                _ => b.files.get(&keys[k - 2]).cloned(),
            })
            .collect();
        if k >= 2 {
            let name = &keys[k - 2];
            let same = mask(n, |j| rows[j].0.files.get(name) == ys[j].as_ref());
            if same == full {
                continue;
            }
            save(&mut rs, same, format!("i.files.get({name:?}).cloned()"), &[]);
        }
        for y in &ys {
            if y.as_ref().is_some_and(|v| v.len() > 8192) {
                continue;
            }
            let lit = match y {
                Some(v) => format!("Some(vec!{v:?})"),
                None => "None".into(),
            };
            save(&mut rs, mask(n, |j| &ys[j] == y), lit, &[]);
        }
        if !rs.iter().any(|r| r.0 == full) {
            discover(w, &inputs, &ys, lib, &mut rs);
        }
        if rs.is_empty() {
            simple = false;
            continue;
        }
        let e = tree(full, &rs, &tests, &mut used, &mut simple);
        if src.len() + e.len() > 1_900_000 {
            simple = false;
            continue;
        }
        if k < 2 {
            let field = if k == 0 { "stdout" } else { "stderr" };
            src += &format!("o.{field}=({e}).unwrap_or_default();\n");
        } else {
            let name = &keys[k - 2];
            src += &format!("if let Some(v)=({e}){{o.files.insert({name:?}.into(),v);}}else{{o.files.remove({name:?});}}\n");
        }
    }
    src += "o}";
    (src, used, simple)
}

fn learn(
    mut starts: Vec<Input>,
    ask: &mut dyn FnMut(Input) -> Output,
    memory: B,
    mut seed: u64,
) -> Submission {
    if starts.is_empty() {
        starts.push(Input::default());
    }
    let mut w = [[0.; 10]; 6];
    let mut lib = vec![];
    for r in w.iter_mut().flatten() {
        *r = (draw(&mut seed, 401) as f32 - 200.) / 1000.;
    }
    // BL1, 60 quantized weights, then up to twelve paths of seven bytes each.
    if memory.starts_with(b"BL1") && memory.len() >= 63 {
        for (v, b) in w.iter_mut().flatten().zip(&memory[3..]) {
            *v = (*b as f32 - 128.) / 48.;
        }
        for p in memory[63..].chunks_exact(7).take(12) {
            let path: B = p.iter().copied().take_while(|&k| k < OPS).collect();
            if !path.is_empty() {
                lib.push(path);
            }
        }
    }
    let mut rows = vec![];
    let mut stop = starts.len().clamp(12, 64);
    let mut prior = None;
    let mut attempts = 0;
    let (source, used, _) = loop {
        while rows.len() < stop && attempts < 1024 {
            let a = if attempts < starts.len() {
                starts[attempts].clone()
            } else {
                sample(&starts, &rows, &mut seed)
            };
            attempts += 1;
            if rows.iter().any(|r| r.0 == a) {
                continue;
            }
            let b = ask(a.clone());
            rows.push((a, b));
        }
        let model = fit(&rows, &mut w, &lib, seed);
        if rows.len() == 64 || attempts >= 1024 || prior.as_ref() == Some(&model.0) {
            break model;
        }
        // Require the same executable after new observations. Previously learned
        // straight-line solutions get a smaller confirmation batch.
        if prior.is_none() && model.2 && !model.1.is_empty() {
            let known = model.1.iter().all(|p| lib.contains(p));
            prior = Some(model.0);
            stop = (stop + if known { 6 } else { 16 }).min(64);
        } else {
            stop = 64;
        }
    };
    let mut memory = b"BL1".to_vec();
    memory.extend(w.iter().flatten().map(|v| (128. + v * 48.).round() as u8));
    for path in used.into_iter().rev() {
        lib.retain(|p| p != &path);
        lib.insert(0, path);
    }
    for mut path in lib.into_iter().take(12) {
        path.resize(7, 255);
        memory.extend(path);
    }
    Submission { source, memory }
}
