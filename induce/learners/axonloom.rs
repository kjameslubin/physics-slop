// Axonloom
//
// First synthesize columns for status, streams and edits to the input map.
// Factor out known expressions. Align unexplained spans to candidate sources,
// grow small networks, then put their calls back into the expression search.
// Branch on support, compare rival predictions and ask where they disagree.
// Consolidate selected expressions and networks under fresh local indices.
//
// Instruction operands are signed words. Bytes live on a separate value stack.
// 0 literal, 1 argument, 2 input, 3 key, 4 and 5 cardinality, 6 read, 7 exists,
// 8 concatenate, 9 length, 10 reverse, 11 arithmetic, 12 field, 13 iterate,
// 14 bound value, 15 neural call, 16 compare, 17 branch, 18 slice, 19 count.
//
// A program is a byte expression in postfix order. Branches and iterations
// contain length-delimited subprograms. A neural call is just another word.
// Set this switch to false to keep the incoming neural vocabulary fixed.
const PLASTIC: bool = true;

type Library = Vec<P>;
type B = Vec<u8>;
type P = Vec<i32>;

// Keep small groups in key order so equal-cost rules retain their tie order.
// The harness exposes Files but need not expose its underlying collection.
fn group<K: Ord, V>(items: &mut Vec<(K, V)>, key: K, initial: V) -> &mut V {
    let i = match items.binary_search_by(|(k, _)| k.cmp(&key)) {
        Ok(i) => i,
        Err(i) => {
            items.insert(i, (key, initial));
            i
        }
    };
    &mut items[i].1
}

fn number(v: &[u8]) -> i64 {
    String::from_utf8_lossy(v).trim().parse().unwrap_or(0)
}
fn at(n: usize, j: i32) -> usize {
    if j < 0 {
        n.wrapping_sub((-j) as usize)
    } else {
        j as usize
    }
}
fn feature(v: &[u8], i: usize, a: i32) -> i32 {
    let b = v[i] as i32;
    match a {
        0 => b,
        1 => {
            if i == 0 {
                -1
            } else {
                v[i - 1] as i32
            }
        }
        2 => v.get(i + 1).map_or(-1, |z| *z as i32),
        3 => i as i32,
        4 => (v.len() - 1 - i) as i32,
        5 => v.len() as i32,
        6 => {
            if i > 0 && v[i - 1] == v[i] {
                1
            } else {
                0
            }
        }
        7..=14 => (b >> (a - 7)) & 1,
        _ => 1,
    }
}
// Network layout: width, start of weights, variable-length emissions,
// then threshold units with one signed weight per output logit.
fn fire(n: &[i32], v: &[u8], i: usize) -> (usize, i32) {
    let k = n[0] as usize;
    let mut z = [0i32; 12];
    for h in n[n[1] as usize..].chunks_exact(k + 2) {
        let f = if feature(v, i, h[0]) >= h[1] { 1 } else { -1 };
        for j in 0..k {
            z[j] += f * h[2 + j];
        }
    }
    let mut a = 0;
    for j in 1..k {
        if z[j] > z[a] {
            a = j;
        }
    }
    let mut gap = i32::MAX;
    for j in 0..k {
        if j != a {
            gap = gap.min(z[a] - z[j]);
        }
    }
    (a, gap)
}
fn transduce(n: &[i32], v: &[u8], fuel: &mut usize) -> B {
    let mut out = B::new();
    let mut starts = [0usize; 12];
    let mut t = 2;
    for p in &mut starts[..n[0] as usize] {
        *p = t;
        t += 1 + n[t] as usize;
    }
    for i in 0..v.len() {
        if *fuel < n.len() || out.len() >= 4194304 {
            break;
        }
        *fuel -= n.len();
        let t = starts[fire(n, v, i).0];
        for &e in &n[t + 1..t + 1 + n[t] as usize] {
            out.push(if e < 256 { e as u8 } else { v[i].wrapping_add(e as u8) });
        }
    }
    out
}
fn piece(p: &[i32], x: &Input, local: &[u8], nets: &[P], fuel: &mut usize) -> B {
    let mut stack = Vec::<B>::new();
    let mut i = 0;
    while i < p.len() && *fuel > 0 {
        *fuel -= 1;
        let op = p[i];
        i += 1;
        let mut pop = || stack.pop().unwrap_or_default();
        let b = match op {
            0 => {
                let l = p[i] as usize;
                i += 1 + l;
                p[i - l..i].iter().map(|&t| t as u8).collect()
            }
            1 => {
                let j = at(x.argv.len(), p[i]);
                i += 1;
                x.argv.get(j).filter(|_| j > 0).map_or_else(B::new, |a| a.as_bytes().to_vec())
            }
            2 => x.stdin.clone(),
            3 => {
                let j = at(x.files.len(), p[i]);
                i += 1;
                x.files.keys().nth(j).map_or_else(B::new, |a| a.as_bytes().to_vec())
            }
            4 => x.argv.len().saturating_sub(1).to_string().into_bytes(),
            5 => x.files.len().to_string().into_bytes(),
            6 | 7 => {
                let key = pop();
                let f = x.files.get(String::from_utf8_lossy(&key).as_ref());
                if op == 6 {
                    f.cloned().unwrap_or_default()
                } else {
                    vec![1; f.is_some() as usize]
                }
            }
            8 => {
                let r = pop();
                let mut l = pop();
                l.extend(r);
                l
            }
            9 => pop().len().to_string().into_bytes(),
            10 => {
                let mut a = pop();
                a.reverse();
                a
            }
            11 => {
                let r = number(&pop());
                let l = number(&pop());
                let d = match p[i] {
                    0 => l.saturating_add(r),
                    1 => l.saturating_sub(r),
                    2 => l.saturating_mul(r),
                    3 => l.checked_div(r).unwrap_or(0),
                    _ => l.checked_rem(r).unwrap_or(0),
                };
                i += 1;
                d.to_string().into_bytes()
            }
            12 => {
                let a = pop();
                let d = p[i] as u8;
                let j = p[i + 1];
                i += 2;
                let mut s = a.split(|b| *b == d);
                if j < 0 { s.nth_back((-1 - j) as usize) } else { s.nth(j as usize) }
                    .unwrap_or_default()
                    .to_vec()
            }
            13 => {
                let a = pop();
                let d = p[i];
                let s = p[i + 1];
                let l = p[i + 2] as usize;
                i += 3;
                let body = &p[i..i + l];
                i += l;
                let mut r = B::new();
                let mut first = true;
                let mut add = |w: &[u8]| {
                    if *fuel == 0 || r.len() >= 4194304 {
                        return false;
                    }
                    if !first && s >= 0 {
                        r.push(s as u8);
                    }
                    first = false;
                    let b = piece(body, x, w, nets, fuel);
                    r.extend(b);
                    true
                };
                match d {
                    -1 => {
                        for t in x.argv.iter().skip(1) {
                            if !add(t.as_bytes()) {
                                break;
                            }
                        }
                    }
                    -2 => {
                        for t in x.files.keys() {
                            if !add(t.as_bytes()) {
                                break;
                            }
                        }
                    }
                    _ => {
                        for t in a.split(|b| *b == d as u8) {
                            if !add(t) {
                                break;
                            }
                        }
                    }
                }
                r
            }
            14 => local.to_vec(),
            15 => {
                let j = p[i] as usize;
                i += 1;
                transduce(&nets[j], &pop(), fuel)
            }
            16 => {
                let r = pop();
                let l = pop();
                let t = match p[i] {
                    0 => l == r,
                    1 => number(&l) < number(&r),
                    _ => !r.is_empty() && l.windows(r.len()).any(|w| w == r),
                };
                i += 1;
                vec![1; t as usize]
            }
            17 => {
                let l = p[i] as usize;
                let r = p[i + 1] as usize;
                i += 2;
                let branch = if !pop().is_empty() { &p[i..i + l] } else { &p[i + l..i + l + r] };
                i += l + r;
                piece(branch, x, local, nets, fuel)
            }
            18 => {
                let a = pop();
                let t = pop();
                let j = number(&a).max(0) as usize;
                let v = match p[i] {
                    0 => &t[..j.min(t.len())],
                    1 => &t[j.min(t.len())..],
                    2 => &t[t.len().saturating_sub(j)..],
                    _ => &t[..t.len().saturating_sub(j)],
                };
                i += 1;
                v.to_vec()
            }
            19 => {
                let a = pop();
                let d = p[i] as u8;
                i += 1;
                a.iter().filter(|&&b| b == d).count().to_string().into_bytes()
            }
            _ => return B::new(),
        };
        if b.len() > 4194304 {
            return B::new();
        }
        *fuel = fuel.saturating_sub(b.len());
        stack.push(b);
    }
    stack.pop().unwrap_or_default()
}
fn infer(q: &[P], x: &Input, nets: &[P]) -> Output {
    let mut fuel = 64000000;
    let mut get = |p: &P| piece(p, x, &[], nets, &mut fuel);
    let mut y = Output {
        exit_code: number(&get(&q[0])) as i32,
        stdout: get(&q[1]),
        stderr: get(&q[2]),
        files: x.files.clone(),
    };
    for pair in q[3..].chunks_exact(2) {
        let k = get(&pair[0]);
        if k.is_empty() {
            continue;
        }
        if let Ok(key) = String::from_utf8(k) {
            if pair[1].is_empty() {
                y.files.remove(&key);
            } else {
                y.files.insert(key, get(&pair[1]));
            }
        }
    }
    y
}
// End of prediction kernel.

fn literal(v: &[u8]) -> P {
    let mut p = vec![0, v.len() as i32];
    p.extend(v.iter().map(|&b| b as i32));
    p
}
fn chain(a: &[i32], b: &[i32]) -> P {
    let mut p = a.to_vec();
    p.extend_from_slice(b);
    p
}
fn join(a: &[i32], b: &[i32], op: &[i32]) -> P {
    chain(&chain(a, b), op)
}
fn cat(a: &[i32], b: &[i32]) -> P {
    if a == [0, 0] {
        return b.to_vec();
    }
    if b == [0, 0] {
        return a.to_vec();
    }
    join(a, b, &[8])
}
fn looped(a: &[i32], d: i32, s: i32, body: &[i32]) -> P {
    join(a, &[13, d, s, body.len() as i32], body)
}
fn call(p: &[i32], j: usize) -> P {
    chain(p, &[15, j as i32])
}

// Recover local teaching signals without having the oracle label a single step.
// Equal-length pairs have a cheap diagonal alignment. Otherwise allow gaps.
fn align(a: &[u8], b: &[u8]) -> Option<Vec<B>> {
    if a.is_empty() || a.len() > 512 || b.len() > 1024 {
        return None;
    }
    if a.len() == b.len() {
        return Some(b.iter().map(|&t| vec![t]).collect());
    }
    let w = b.len() + 1;
    if w * (a.len() + 1) > 70000 {
        return None;
    }
    let mut cost = vec![0usize; w * (a.len() + 1)];
    for j in 0..w {
        cost[j] = j;
    }
    for i in 1..=a.len() {
        cost[i * w] = i;
        for j in 1..w {
            let k = i * w + j;
            cost[k] =
                (cost[k - 1].min(cost[k - w]) + 1).min(cost[k - w - 1] + (a[i - 1] != b[j - 1]) as usize);
        }
    }
    let (mut i, mut j) = (a.len(), b.len());
    let mut r = vec![B::new(); i];
    while i + j > 0 {
        let k = i * w + j;
        if i > 0 && j > 0 && cost[k] == cost[k - w - 1] + (a[i - 1] != b[j - 1]) as usize {
            i -= 1;
            j -= 1;
            r[i].push(b[j]);
        } else if i > 0 && cost[k] == cost[k - w] + 1 {
            i -= 1;
        } else {
            j -= 1;
            r[i.saturating_sub(1)].push(b[j]);
        }
    }
    for z in &mut r {
        z.reverse();
        if z.len() > 5 {
            return None;
        }
    }
    Some(r)
}

// A label is a tiny emission program. For each emitted byte, compete a
// literal and a translation of the input byte on their observed reuse.
fn examples_for(pairs: &[(&[u8], &[u8])]) -> Option<(Vec<P>, Vec<([i32; 15], usize)>)> {
    let mut freq = [[0usize; 512]; 5];
    let mut data = Vec::new();
    for &(a, b) in pairs {
        if data.len() >= 512 {
            break;
        }
        if a.is_empty() || a.len() > 512 || b.len() > 1024 {
            continue;
        }
        let rows = align(a, b)?;
        for (i, r) in rows.into_iter().enumerate() {
            for (j, &u) in r.iter().enumerate() {
                freq[j][u as usize] += 1;
                freq[j][256 + u.wrapping_sub(a[i]) as usize] += 1;
            }
            data.push((a, i, r));
        }
    }
    if data.len() < 3 {
        return None;
    }
    let mut labels: Vec<P> = Vec::new();
    let mut obs = Vec::new();
    for (a, i, r) in data {
        let mut label = P::new();
        for (j, &u) in r.iter().enumerate() {
            let delta = 256 + u.wrapping_sub(a[i]) as usize;
            label.push(if delta == 256 || freq[j][delta] >= freq[j][u as usize] {
                delta as i32
            } else {
                u as i32
            });
        }
        let y = labels.iter().position(|v| *v == label).unwrap_or(labels.len());
        if y == labels.len() {
            labels.push(label);
        }
        if labels.len() > 12 {
            return None;
        }
        let mut v = [0; 15];
        for t in 0..15 {
            v[t] = feature(a, i, t as i32);
        }
        obs.push((v, y));
    }
    if labels.len() == 1 && (labels[0] == [256] || labels[0].is_empty()) {
        return None;
    }
    Some((labels, obs))
}

// Grow a one-hidden-layer threshold network by matching the residual
// classification errors. Each growth step fits a new input and bias,
// then trains all outgoing weights with the multiclass margin rule.
fn train(pairs: &[(&[u8], &[u8])]) -> Option<P> {
    let (labels, data) = examples_for(pairs)?;
    let k = labels.len();
    let mut n = vec![k as i32, 0];
    for a in labels {
        n.push(a.len() as i32);
        n.extend(a);
    }
    n[1] = n.len() as i32;
    if k == 1 {
        return Some(n);
    }
    let mut units = vec![(15usize, 0i32, [0i32; 12])];
    let mut best = P::new();
    let mut miss = data.len();
    let mut order = Vec::new();
    for a in 0..15 {
        let mut o: Vec<usize> = (0..data.len()).collect();
        o.sort_unstable_by_key(|&i| data[i].0[a]);
        order.push(o);
    }
    for _ in 0..13 {
        let act: Vec<[i32; 14]> = data
            .iter()
            .map(|(v, _)| {
                let mut h = [1; 14];
                for (j, &(a, t, _)) in units.iter().enumerate().skip(1) {
                    if v[a] < t {
                        h[j] = -1;
                    }
                }
                h
            })
            .collect();
        let scores = |i: usize, u: &[(usize, i32, [i32; 12])]| {
            let mut s = [0; 12];
            for (j, (_, _, w)) in u.iter().enumerate() {
                for c in 0..k {
                    s[c] += act[i][j] * w[c];
                }
            }
            s
        };
        let mut errors = Vec::new();
        for epoch in 0..8 {
            for step in 0..data.len() {
                let i = (step + epoch * 17) % data.len();
                let s = scores(i, &units);
                let y = data[i].1;
                let z = (0..k).filter(|&c| c != y).max_by_key(|&c| s[c]).unwrap();
                if s[y] <= s[z] {
                    for (j, (_, _, w)) in units.iter_mut().enumerate() {
                        w[y] += act[i][j];
                        w[z] -= act[i][j];
                    }
                }
            }
            errors.clear();
            let mut wrong = 0;
            for i in 0..data.len() {
                let s = scores(i, &units);
                let y = data[i].1;
                let mut z = 0;
                for c in 1..k {
                    if s[c] > s[z] {
                        z = c;
                    }
                }
                if z != y {
                    wrong += 1;
                }
                errors.push((y, z));
            }
            if wrong < miss {
                miss = wrong;
                best = n.clone();
                for &(a, t, w) in &units {
                    best.extend([a as i32, t]);
                    best.extend_from_slice(&w[..k]);
                }
                if miss == 0 {
                    return Some(best);
                }
            }
        }
        // Center the teaching signal within each current hidden code.
        // Correctly classified samples still mark the other side of a cut.
        let mut cells = Vec::new();
        for (i, &(y, z)) in errors.iter().enumerate() {
            let w = if y == z { 1.0 } else { 2.0 };
            let cell = group(&mut cells, act[i], [0.0; 13]);
            cell[y] += w;
            cell[12] += w;
        }
        let mut residual = vec![[0.0; 12]; data.len()];
        for (i, &(y, z)) in errors.iter().enumerate() {
            let cell = group(&mut cells, act[i], [0.0; 13]);
            for c in 0..k {
                residual[i][c] =
                    ((c == y) as i32 as f64 - cell[c] / cell[12]) * if y == z { 1.0 } else { 2.0 };
            }
        }
        let mut winner = (0.0, 0, 0);
        for a in 0..15 {
            let mut corr = [0.0; 12];
            let mut last = -2;
            for (j, &i) in order[a].iter().enumerate() {
                let v = data[i].0[a];
                if v != last && j > 0 {
                    let t = last + (v - last + 1) / 2;
                    let gain = corr[..k].iter().map(|w| w * w).sum::<f64>() / ((data.len() - j) * j) as f64;
                    // Keep the earlier, more local input on numerical ties.
                    if gain > winner.0 * (1.0 + 1e-9) && !units.iter().any(|u| u.0 == a && u.1 == t) {
                        winner = (gain, a, t);
                    }
                }
                for c in 0..k {
                    corr[c] += residual[i][c];
                }
                last = v;
            }
        }
        if winner.0 < 1e-12 {
            break;
        }
        units.push((winner.1, winner.2, [0; 12]));
    }
    if miss * 5 <= data.len() {
        Some(best)
    } else {
        None
    }
}

// Each term carries its whole column of observations. A bit of the
// support mask belongs to one call, including calls that returned errors.
struct Term {
    code: P,
    cost: i32,
    val: Vec<B>,
}
type Trace = (Input, Output);
type Guard = (u64, i32, P);
struct Shelf {
    nets: Library,
    live: Vec<usize>,
    parts: Library,
    incoming: usize,
}
fn mask(v: &[B], f: impl Fn(&[u8]) -> bool) -> u64 {
    v.iter().enumerate().fold(0, |m, (i, b)| m | (f(b) as u64) << i)
}
fn all(n: usize) -> u64 {
    u64::MAX >> (64 - n)
}
fn rows(m: u64) -> impl Iterator<Item = usize> {
    (0..64).filter(move |&i| m & (1u64 << i) != 0)
}
fn locate(a: &[u8], b: &[u8]) -> Option<usize> {
    if b.is_empty() {
        Some(0)
    } else {
        a.windows(b.len()).position(|w| w == b)
    }
}
fn measure(p: &[i32], data: &[Trace], nets: &[P]) -> Vec<B> {
    data.iter().map(|(x, _)| piece(p, x, &[], nets, &mut 180000)).collect()
}
fn add_term(bank: &mut Vec<Term>, data: &[Trace], s: &Shelf, cost: i32, code: P) {
    let val = measure(&code, data, &s.nets);
    if code.len() <= 3 || val.iter().map(B::len).sum::<usize>() <= 32768 {
        bank.push(Term { code, cost, val });
    }
}
fn signs<'a>(it: impl Iterator<Item = &'a B>) -> P {
    let mut tally = [0i32; 256];
    for b in it {
        for &c in b.iter().take(512) {
            if !c.is_ascii_alphanumeric() {
                tally[c as usize] += 1;
            }
        }
    }
    let mut ds: P = (0..256).filter(|&d| tally[d as usize] > 0).collect();
    ds.sort_by_key(|&d| -tally[d as usize]);
    ds.truncate(5);
    ds
}
fn predicates(bank: &[Term], n: usize, ds: &P) -> Vec<Guard> {
    let mut g = Vec::new();
    let mut put = |m: u64, c: i32, p: P| {
        if m == 0 || m == all(n) {
            return;
        }
        let best = group(&mut g, m, (i32::MAX, P::new()));
        if c < best.0 {
            *best = (c, p);
        }
    };
    for a in bank {
        put(mask(&a.val, |b| !b.is_empty()), a.cost, a.code.clone());
        if a.cost > 6 {
            continue;
        }
        let mut seen = Vec::new();
        for (i, v) in a.val.iter().enumerate() {
            if !v.is_empty() && v.len() <= 32 {
                *group(&mut seen, v.as_slice(), 0u64) |= 1 << i;
            }
        }
        for (v, m) in seen {
            if m.count_ones() < 2 && n > 6 && v.len() > 2 {
                continue;
            }
            put(m, a.cost + 2 + v.len() as i32, join(&a.code, &literal(v), &[16, 0]));
            if v.len() < 4 && v.iter().all(u8::is_ascii_digit) {
                let t = number(v);
                put(mask(&a.val, |b| number(b) < t), a.cost + 3, join(&a.code, &literal(v), &[16, 1]));
            }
        }
        for &d in ds {
            put(
                mask(&a.val, |b| b.contains(&(d as u8))),
                a.cost + 3,
                join(&a.code, &literal(&[d as u8]), &[16, 2]),
            );
        }
    }
    let mut result: Vec<_> = g.into_iter().map(|(m, (c, p))| (m, c, p)).collect();
    result.sort_by_key(|a| a.1);
    result.truncate(96);
    result
}
fn neuron_cost(n: &P) -> i32 {
    2 + (n.len() as i32 - n[1]) / (2 + n[0]) + (n[1] - 2) / 8
}
// Transferred functions already paid for their parameters. Charge their
// callers for a reference. New functions must also justify their size.
fn price(s: &Shelf, j: usize) -> i32 {
    if j < s.incoming {
        2
    } else {
        neuron_cost(&s.nets[j])
    }
}
// Enumerate shallow forms here. Longer expressions arise from factoring
// the targets and from reuse. Separators are drawn from observations.
fn basis(data: &[Trace], s: &Shelf, targets: &[Vec<B>]) -> (Vec<Term>, Vec<Guard>, usize) {
    let mut bank = Vec::new();
    let na = data.iter().map(|(x, _)| x.argv.len() - 1).max().unwrap_or(0).min(8) as i32;
    let nf = data.iter().map(|(x, _)| x.files.len()).max().unwrap_or(0).min(5) as i32;
    let mut roots = vec![(2, vec![2])];
    for i in (1..=na).chain([-1]) {
        roots.push((if i == 1 { 2 } else { 3 }, vec![1, i]));
        roots.push((4, vec![1, i, 6]));
    }
    for i in 0..nf {
        roots.push((4, vec![3, i]));
        roots.push((5, vec![3, i, 6]));
    }
    for (c, p) in &roots {
        add_term(&mut bank, data, s, *c, p.clone());
    }
    let raw = bank.len();
    let ds = signs(bank.iter().flat_map(|t| t.val.iter()));
    let os = signs(targets.iter().flat_map(|v| v.iter()));
    let mut nums = vec![vec![4], vec![5]];
    for (c, p) in &roots {
        if p[0] == 1 && p.len() == 2 {
            add_term(&mut bank, data, s, c + 1, chain(p, &[7]));
        }
    }
    for p in &nums {
        add_term(&mut bank, data, s, 4, p.clone());
    }
    for t in 0..raw {
        let (c, p) = &roots[t];
        if bank[t].val.iter().all(B::is_empty) {
            continue;
        }
        if bank[t].val.iter().any(|v| !v.is_empty() && v.len() < 17 && v.iter().all(u8::is_ascii_digit)) {
            nums.push(p.clone());
        }
        let l = chain(p, &[9]);
        add_term(&mut bank, data, s, c + 2, l.clone());
        if t == 0 || p[0] == 1 && p.len() == 2 {
            nums.push(l);
        }
        for &d in &ds {
            if !bank[t].val.iter().any(|v| v.contains(&(d as u8))) {
                continue;
            }
            add_term(&mut bank, data, s, c + 3, chain(p, &[19, d]));
            for j in [0, 1, -1] {
                add_term(&mut bank, data, s, c + 4, chain(p, &[12, d, j]));
            }
        }
    }
    let mut guards = predicates(&bank, data.len(), &ds);
    for p in s.parts.iter().take(32) {
        let c = links(p).into_iter().map(|i| price(s, p[i] as usize)).sum::<i32>();
        add_term(&mut bank, data, s, 2 + (p.len() as i32 / 5).min(7) + c, p.clone());
    }
    for (c, p) in &roots {
        add_term(&mut bank, data, s, c + 2, chain(p, &[10]));
    }
    let mut sources = Vec::<P>::new();
    for t in 0..raw {
        if bank[t].val.iter().all(B::is_empty) {
            continue;
        }
        if (0..t).any(|j| bank[j].val == bank[t].val) {
            continue;
        }
        sources.push(bank[t].code.clone());
    }
    let mut seps = vec![-1];
    seps.extend(os.iter().take(3));
    for &d in &[-1, -2] {
        for &sep in &seps {
            for b in [vec![14], vec![14, 6], vec![14, 9]] {
                add_term(&mut bank, data, s, 6 + b.len() as i32, looped(&[0, 0], d, sep, &b));
            }
        }
    }
    for p in sources.iter().take(6) {
        for &j in s.live.iter().take(10) {
            let q = call(p, j);
            let c = 2 + price(s, j);
            add_term(&mut bank, data, s, c, q.clone());
            add_term(&mut bank, data, s, c + 2, chain(&q, &[9]));
            add_term(&mut bank, data, s, c + 2, chain(&q, &[10]));
            add_term(&mut bank, data, s, c + 2, call(&chain(p, &[10]), j));
            for &k in s.live.iter().take(3) {
                add_term(&mut bank, data, s, c + price(s, k), call(&q, k));
            }
        }
    }
    let teach = bank.len();
    nums.truncate(9);
    nums.push(literal(b"1"));
    for (i, a) in nums.iter().enumerate() {
        for (j, b) in nums.iter().enumerate() {
            for op in 0..5 {
                if (op == 0 || op == 2) && i > j {
                    continue;
                }
                add_term(&mut bank, data, s, 8, join(a, b, &[11, op]));
            }
        }
    }
    for p in sources.iter().take(5) {
        for a in nums.iter().filter(|a| a[0] == 1 || a[0] == 0).take(5) {
            for i in 0..4 {
                add_term(&mut bank, data, s, 8, join(p, a, &[18, i]));
            }
        }
        for &d in ds.iter().take(3) {
            let mut bodies = vec![vec![14], vec![14, 9], vec![14, 10]];
            for &e in ds.iter().take(3) {
                if e != d {
                    for t in [0, 1, -1] {
                        bodies.push(vec![14, 12, e, t]);
                    }
                }
            }
            for &j in s.live.iter().take(3) {
                bodies.push(call(&[14], j));
            }
            for body in bodies {
                for &sep in &seps {
                    if sep != d && body.len() > 1 && sep != seps[0] && seps.get(1) != Some(&sep) {
                        continue;
                    }
                    add_term(&mut bank, data, s, 10, looped(p, d, sep, &body));
                }
            }
        }
    }
    for a in sources.iter().take(6) {
        for b in sources.iter().take(6) {
            for op in [0, 2] {
                let p = join(a, b, &[16, op]);
                let m = mask(&measure(&p, data, &s.nets), |b| !b.is_empty());
                if m != 0 && m != all(data.len()) {
                    guards.push((m, 7, p));
                }
            }
        }
    }
    (bank, guards, teach)
}

// Pull an expression through a vector of outputs, leaving two smaller
// synthesis problems. The left and right cuts may differ on every row.
fn weave(v: &[B], m: u64, bank: &[Term], depth: i32) -> Option<(i32, P)> {
    let first = m.trailing_zeros() as usize;
    let same = rows(m).all(|i| v[i] == v[first]);
    if same && v[first].is_empty() {
        return Some((0, literal(&[])));
    }
    let mut exact = if same { Some((lit_cost(&v[first]), literal(&v[first]))) } else { None };
    let mut best = (0, 0, false);
    for (t, a) in bank.iter().enumerate() {
        if rows(m).all(|i| a.val[i] == v[i]) {
            if exact.as_ref().map_or(true, |z| a.cost < z.0) {
                exact = Some((a.cost, a.code.clone()));
            }
            continue;
        }
        if same || depth == 0 || exact.is_some() || a.cost > 12 {
            continue;
        }
        let mut weight = 0;
        let mut varied = false;
        for i in rows(m) {
            if locate(&v[i], &a.val[i]).is_none() {
                weight = 0;
                break;
            }
            weight += a.val[i].len().min(40) as i32;
            varied |= a.val[i] != a.val[first];
        }
        if !varied || weight == 0 {
            continue;
        }
        let start = rows(m).all(|i| v[i].starts_with(&a.val[i]));
        let end = rows(m).all(|i| v[i].ends_with(&a.val[i]));
        let score = weight * (if start || end { 18 } else { 10 }) / (1 + a.cost);
        if score > best.0 {
            best = (score, t, end && !start);
        }
    }
    if exact.is_some() {
        return exact;
    }
    if best.0 == 0 {
        return None;
    }
    let a = &bank[best.1];
    let mut left = vec![B::new(); v.len()];
    let mut right = left.clone();
    for i in rows(m) {
        let j = if best.2 { v[i].len() - a.val[i].len() } else { locate(&v[i], &a.val[i])? };
        left[i] = v[i][..j].to_vec();
        right[i] = v[i][j + a.val[i].len()..].to_vec();
    }
    let (cl, l) = weave(&left, m, bank, depth - 1)?;
    let (cr, r) = weave(&right, m, bank, depth - 1)?;
    Some((cl + cr + a.cost + 2, cat(&cat(&l, &a.code), &r)))
}
fn lit_cost(v: &[u8]) -> i32 {
    if v.is_empty() {
        1
    } else {
        4 + (v.len() as i32).min(27)
    }
}
fn support(a: &[B], v: &[B]) -> u64 {
    (0..v.len()).fold(0, |m, i| m | (((a[i] == v[i]) as u64) << i))
}
fn common(v: &[B], m: u64) -> (B, B) {
    let a = &v[m.trailing_zeros() as usize];
    let mut l = a.len();
    let mut r = l;
    for i in rows(m) {
        l = a.iter().zip(&v[i]).take(l).take_while(|(x, y)| x == y).count();
        r = a.iter().rev().zip(v[i].iter().rev()).take(r).take_while(|(x, y)| x == y).count();
    }
    if l + r > rows(m).map(|i| v[i].len()).min().unwrap() {
        return (B::new(), B::new());
    }
    (a[..l].to_vec(), a[a.len() - r..].to_vec())
}

// Decide which holes merit training. Rank sources by edit evidence,
// before paying for alignment or growing any neurons.
fn invent(bank: &mut Vec<Term>, teach: usize, data: &[Trace], y: &[B], m: u64, s: &mut Shelf) {
    if !PLASTIC || m == 0 || s.nets.len() >= 384 {
        return;
    }
    let first = m.trailing_zeros() as usize;
    if rows(m).all(|i| y[i] == y[first]) && m.count_ones() > 1 {
        return;
    }
    if rows(m).map(|i| y[i].len()).sum::<usize>() < 3 {
        return;
    }
    let (l, r) = common(y, m);
    let mut queue = Vec::new();
    for (t, a) in bank[..teach].iter().enumerate() {
        if a.cost > 9 || a.code.len() > 24 {
            continue;
        }
        for trim in [false, true] {
            let off = if trim { l.len() + r.len() } else { 0 };
            if trim && off == 0 {
                continue;
            }
            let mut score = 0i32;
            let mut evidence = 0;
            for i in rows(m).take(12) {
                let x = &a.val[i];
                let v = &y[i];
                let b = if trim { &v[l.len()..v.len() - r.len()] } else { v.as_slice() };
                if x.is_empty() || x.len() > 512 {
                    continue;
                }
                let n = x.len().max(b.len()).max(1);
                let agree = x.iter().zip(b).filter(|(u, v)| u == v).count();
                score += ((12 * x.len().min(b.len()) + 6 * agree) / n) as i32;
                if x.len() == b.len() {
                    score += 8;
                    let mut offsets = [0u16; 256];
                    for (&from, &to) in x.iter().zip(b) {
                        offsets[to.wrapping_sub(from) as usize] += 1;
                    }
                    score += 12 * (*offsets.iter().max().unwrap() as i32) / n as i32;
                }
                evidence += x.len();
            }
            if evidence >= 3 {
                queue.push((a.cost - score, t, trim));
            }
        }
    }
    queue.sort_unstable();
    let mut tried: Vec<(usize, bool)> = Vec::new();
    for (_, t, trim) in queue {
        if tried.len() >= 4 {
            break;
        }
        if tried.iter().any(|&(u, b)| b == trim && bank[u].val == bank[t].val) {
            continue;
        }
        tried.push((t, trim));
        let pairs: Vec<_> = rows(m)
            .map(|i| {
                let b = if trim { &y[i][l.len()..y[i].len() - r.len()] } else { y[i].as_slice() };
                (bank[t].val[i].as_slice(), b)
            })
            .collect();
        let Some(n) = train(&pairs) else {
            continue;
        };
        let c = bank[t].cost + 1 + neuron_cost(&n);
        let j = s.nets.iter().position(|z| *z == n).unwrap_or(s.nets.len());
        let fresh = j == s.nets.len();
        if fresh {
            s.nets.push(n);
        }
        let p = call(&bank[t].code, j);
        let q = if trim { cat(&cat(&literal(&l), &p), &literal(&r)) } else { p.clone() };
        let v = measure(&q, data, &s.nets);
        let hit = support(&v, y) & m;
        if hit == 0 {
            if fresh {
                s.nets.pop();
            }
            continue;
        }
        let cost = c + if trim { 2 + lit_cost(&l) + lit_cost(&r) } else { 0 };
        bank.push(Term { code: q, cost, val: v });
        if trim {
            add_term(bank, data, s, c, p);
        }
        if hit == m && c <= 9 {
            break;
        }
    }
}

// Remove a variable symbolic frame before asking for local edit labels.
// This also lets a previously learned function supply the frame itself.
fn interior(bank: &[Term], y: &[B], m: u64) -> Option<(Vec<B>, P, P, i32)> {
    let mut v = y.to_vec();
    let mut l = literal(&[]);
    let mut r = l.clone();
    let mut cost = 0;
    let first = m.trailing_zeros() as usize;
    for end in [false, true] {
        let mut choice = None;
        let mut best = 0;
        for a in bank {
            if a.cost > 10 || rows(m).all(|i| a.val[i] == a.val[first]) {
                continue;
            }
            let mut size = 0;
            let mut left = 0;
            for i in rows(m) {
                let b = &a.val[i];
                if !(if end { v[i].ends_with(b) } else { v[i].starts_with(b) }) {
                    size = 0;
                    break;
                }
                size += b.len().min(64);
                left += v[i].len() - b.len();
            }
            let gain = 16 * size / (1 + a.cost as usize);
            if left > 2 && gain > best {
                choice = Some(a);
                best = gain;
            }
        }
        if let Some(a) = choice {
            for i in rows(m) {
                let n = a.val[i].len();
                if end {
                    let k = v[i].len() - n;
                    v[i].truncate(k);
                } else {
                    v[i].drain(..n);
                }
            }
            if end {
                r = a.code.clone();
            } else {
                l = a.code.clone();
            }
            cost += a.cost + 1;
        }
    }
    (cost > 0).then_some((v, l, r, cost))
}

fn leaf(m: u64, pool: &[Guard]) -> (i32, usize) {
    pool.iter()
        .enumerate()
        .map(|(i, (hit, c, _))| (c + 36 * (m & !hit).count_ones() as i32, i))
        .min()
        .unwrap()
}
// A branch must pay for its predicate and for both bodies. Unexplained
// rows still have a finite price. A short partial rule can survive.
fn divide(m: u64, pool: &[Guard], guards: &[Guard], depth: usize) -> (i32, P) {
    let (base, b) = leaf(m, pool);
    let mut split = None;
    let mut best = base;
    if depth > 0 && base > 10 {
        for (g, c, p) in guards {
            let u = m & g;
            let v = m & !g;
            if u == 0 || v == 0 {
                continue;
            }
            let cost = c + 3 + leaf(u, pool).0 + leaf(v, pool).0;
            if cost < best {
                best = cost;
                split = Some((u, v, p, c));
            }
        }
    }
    if let Some((u, v, p, c)) = split {
        let (cl, l) = divide(u, pool, guards, depth - 1);
        let (cr, r) = divide(v, pool, guards, depth - 1);
        return (cl + cr + c + 3, join(p, &[17, l.len() as i32, r.len() as i32], &chain(&l, &r)));
    }
    (base, pool[b].2.clone())
}

fn solve(
    data: &[Trace],
    y: &[B],
    m: u64,
    bank: &mut Vec<Term>,
    guards: &[Guard],
    teach: usize,
    s: &mut Shelf,
    neural: bool,
) -> (P, Library) {
    let mut groups = vec![m];
    let non = mask(y, |a| !a.is_empty()) & m;
    if non != 0 && non != m {
        groups.push(non);
    }
    let ok = data.iter().enumerate().fold(0, |u, (i, (_, z))| u | (((z.exit_code == 0) as u64) << i)) & m;
    if ok != 0 && ok != m && ok != non {
        groups.push(ok);
    }
    for g in groups {
        if g == 0 || rows(g).all(|i| y[i].is_empty()) || rows(g).any(|i| y[i].len() > 8192) {
            continue;
        }
        let found = weave(y, g, bank, 4);
        let simple = found
            .as_ref()
            .is_some_and(|z| z.0 <= 6 || g.count_ones() > 1 && (links(&z.1).is_empty() || z.0 <= 9));
        if let Some((c, p)) = found {
            if !bank.iter().any(|a| a.code == p) {
                add_term(bank, data, s, c.max(1), p);
            }
        }
        if neural && !simple && PLASTIC {
            if g.count_ones() > 1 {
                if let Some((v, l, r, frame)) = interior(bank, y, g) {
                    invent(bank, teach, data, &v, g, s);
                    if let Some((c, p)) = weave(&v, g, bank, 3) {
                        add_term(bank, data, s, c + frame, cat(&cat(&l, &p), &r));
                        if c + frame <= 11 {
                            continue;
                        }
                    }
                }
            }
            invent(bank, teach, data, y, g, s);
            if let Some((c, p)) = weave(y, g, bank, 4) {
                add_term(bank, data, s, c, p);
            }
        }
    }
    let mut choices = Vec::<Guard>::new();
    for a in bank.iter() {
        let h = support(&a.val, y) & m;
        if h != 0 {
            choices.push((h, a.cost, a.code.clone()));
        }
    }
    for i in rows(m) {
        if y[i].len() <= 8192 {
            choices.push((mask(y, |v| v == y[i]) & m, lit_cost(&y[i]), literal(&y[i])));
        }
    }
    choices.push((mask(y, |b| b.is_empty()) & m, 1, literal(&[])));
    choices.sort_by_key(|(h, c, p)| (*c + 36 * (m & !h).count_ones() as i32, p.len()));
    let mut pool = Vec::new();
    let mut alts = Vec::new();
    for (h, c, p) in choices {
        if alts.len() < 5 && !alts.contains(&p) {
            alts.push(p.clone());
        }
        if pool.len() < 128 && !pool.iter().any(|(b, _, _)| *b == h) {
            pool.push((h, c, p));
        }
    }
    let (_, q) = divide(m, &pool, guards, 5);
    alts.retain(|p| p != &q);
    if alts.is_empty() {
        alts.push(vec![2]);
    }
    (q, alts)
}

// Convert the file result to a sequence of deletes and writes. Keys and
// values remain separate expressions over the same pre-call snapshot.
fn columns(data: &[Trace]) -> (Vec<Vec<B>>, Vec<u64>) {
    let mut ys = vec![Vec::new(); 3];
    let mut valid = vec![all(data.len()); 3];
    let mut edits = Vec::new();
    for (x, y) in data {
        ys[0].push(y.exit_code.to_string().into_bytes());
        ys[1].push(y.stdout.clone());
        ys[2].push(y.stderr.clone());
        let mut d = vec![Vec::new(), Vec::new()];
        for k in x.files.keys() {
            if !y.files.contains_key(k) {
                d[0].push((k.as_bytes().to_vec(), B::new()));
            }
        }
        for (k, v) in &y.files {
            if x.files.get(k) != Some(v) {
                d[1].push((k.as_bytes().to_vec(), v.clone()));
            }
        }
        edits.push(d);
    }
    for op in 0..2 {
        let n = edits.iter().map(|d| d[op].len()).max().unwrap_or(0).min(12);
        for j in 0..n {
            let mut keys = Vec::new();
            let mut contents = Vec::new();
            let mut g = 0;
            for (i, d) in edits.iter().enumerate() {
                if let Some((k, v)) = d[op].get(j) {
                    keys.push(k.clone());
                    contents.push(v.clone());
                    g |= 1 << i;
                } else {
                    keys.push(B::new());
                    contents.push(B::new());
                }
            }
            ys.push(keys);
            ys.push(contents);
            valid.push(all(data.len()));
            valid.push(if op == 0 { 0 } else { g });
        }
    }
    (ys, valid)
}

// Visit the operands of calls, including those inside iterators and branches.
fn links(p: &P) -> Vec<usize> {
    let mut r = Vec::new();
    let mut i = 0;
    while i < p.len() {
        let op = p[i];
        i += 1;
        if op == 15 {
            r.push(i);
        }
        i += match op {
            0 => p[i] as usize + 1,
            1 | 3 | 11 | 15 | 16 | 18 | 19 => 1,
            12 => 2,
            13 => 3,
            17 => 2,
            _ => 0,
        };
    }
    r
}
struct Model {
    code: Library,
    rivals: Vec<(usize, P)>,
    mistakes: usize,
}
fn fit(data: &[Trace], s: &mut Shelf) -> Model {
    let (ys, valid) = columns(data);
    let mut code = Vec::new();
    let mut rivals = Vec::new();
    let (mut bank, guards, teach) = basis(data, s, &ys);
    add_term(&mut bank, data, s, 2, literal(b"0"));
    for (i, y) in ys.iter().enumerate() {
        let (q, alts) = if valid[i] == 0 {
            (P::new(), Vec::new())
        } else {
            solve(data, y, valid[i], &mut bank, &guards, teach, s, i == 1 || i == 2 || i >= 4 && i % 2 == 0)
        };
        if y.iter().any(|v| !v.is_empty()) || i == 1 {
            for a in alts.into_iter().take(3) {
                rivals.push((i, a));
            }
        }
        code.push(q);
    }
    for p in &code {
        for t in links(p) {
            let j = p[t] as usize;
            s.live.retain(|&z| z != j);
            s.live.insert(0, j);
        }
    }
    let mistakes = data.iter().filter(|(x, y)| infer(&code, x, &s.nets) != *y).count();
    Model { code, rivals, mistakes }
}

fn step(seed: &mut u64, n: usize) -> usize {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    ((*seed >> 24) as usize) % n.max(1)
}
fn legal(x: &Input) -> bool {
    if x.argv.is_empty()
        || x.argv.len() > 256
        || x.argv.iter().any(|a| a.as_bytes().contains(&0))
        || x.argv.iter().map(String::len).sum::<usize>() > 65536
        || x.stdin.len() > 65536
        || x.files.len() > 512
        || x.files.values().map(B::len).sum::<usize>() > 4194304
    {
        return false;
    }
    for k in x.files.keys() {
        if k.len() > 1024
            || k.starts_with('/')
            || k.chars().any(char::is_control)
            || k.split('/').count() > 32
        {
            return false;
        }
        for a in k.split('/') {
            if a.is_empty() || a == "." || a == ".." {
                return false;
            }
        }
        for (i, _) in k.match_indices('/') {
            if x.files.contains_key(&k[..i]) {
                return false;
            }
        }
    }
    true
}
struct Task {
    name: String,
    seeds: Vec<Input>,
    data: Vec<Trace>,
    model: Model,
    age: usize,
}

// Probe both sides of learned boundaries, including low-margin points.
// A second round can change the cut positions and even the action alphabet.
fn frontier(t: &Task, s: &Shelf, seed: &mut u64) -> B {
    let mut seen = [false; 256];
    for (x, _) in &t.data {
        for &b in x
            .stdin
            .iter()
            .chain(x.argv.iter().skip(1).flat_map(|a| a.as_bytes()))
            .chain(x.files.values().flatten())
        {
            seen[b as usize] = true;
        }
    }
    let mut ranks = Vec::new();
    for p in &t.model.code {
        for i in links(p).into_iter().take(3) {
            let n = &s.nets[p[i] as usize];
            let mut a = [0u8; 3];
            let mut prev = 0;
            for b in 1..=255 {
                a[1] = b;
                let (label, gap) = fire(n, &a, 1);
                if b > 1 && label != prev {
                    for c in b.saturating_sub(2)..=b.saturating_add(1) {
                        if !seen[c as usize] {
                            ranks.push((-1, c));
                        }
                    }
                }
                if !seen[b as usize] {
                    ranks.push((gap.min(100) * 8 + step(seed, 8) as i32, b));
                }
                prev = label;
            }
        }
    }
    ranks.sort_unstable();
    let mut result = B::new();
    for (_, b) in ranks {
        if !result.contains(&b) {
            result.push(b);
        }
        if result.len() == 28 {
            break;
        }
    }
    result
}
fn shape(x: &Input) -> (usize, bool, usize, Vec<bool>) {
    (
        x.argv.len(),
        x.stdin.is_empty(),
        x.files.len(),
        x.argv.iter().skip(1).map(|a| x.files.contains_key(a)).collect(),
    )
}
// Propose interventions, then run the surviving alternative programs
// on each proposal. Only the winner consumes an oracle call.
fn challenge(t: &Task, s: &Shelf, carry: &Files, seed: &mut u64) -> Input {
    if t.data.is_empty() {
        return t.seeds[0].clone();
    }
    let round = t.data.len();
    let f = frontier(t, s, seed);
    let mut candidates = Vec::new();
    for x in t.seeds.iter().filter(|x| !t.data.iter().any(|(v, _)| v == *x)).take(4) {
        candidates.push((x.clone(), if round < 3 { 26 } else { 9 }));
    }
    let base = &t.seeds[step(seed, t.seeds.len())];
    let mut alphabet = B::new();
    for j in 0..40 {
        alphabet.push(32 + ((j * 37 + round * 13) % 95) as u8);
    }
    let text =
        vec![97 + step(seed, 25) as u8, 32, 65 + step(seed, 25) as u8, 10, 48 + step(seed, 10) as u8, 10];
    let mut interesting = if f.is_empty() { alphabet } else { f.clone() };
    if round % 3 == 1 {
        interesting.extend_from_slice(&text);
    }
    let small = (1 + step(seed, 9)).to_string();
    let key = String::from_utf8(vec![97 + step(seed, 26) as u8, 97 + step(seed, 26) as u8]).unwrap();
    let mut altered = base.clone();
    for a in altered.argv.iter_mut().skip(1) {
        let mut v = a.as_bytes().to_vec();
        for b in &mut v {
            let n = if b.is_ascii_digit() { 10 } else { 26 };
            let start = if b.is_ascii_digit() {
                48
            } else if b.is_ascii_lowercase() {
                97
            } else if b.is_ascii_uppercase() {
                65
            } else {
                continue;
            };
            *b = start + (*b - start + 1 + step(seed, n - 1) as u8) % n as u8;
        }
        let u = String::from_utf8(v).unwrap();
        if let Some(z) = altered.files.remove(a) {
            altered.files.insert(u.clone(), z);
        }
        *a = u;
    }
    candidates.push((altered.clone(), 12));
    for j in 0..18 {
        let mut x = if j % 4 == 2 { altered.clone() } else { base.clone() };
        let a = 1 + step(seed, x.argv.len() - 1);
        let path = x.argv.get(a).cloned().unwrap_or_else(|| key.clone());
        let mut bias = 0;
        match j {
            0 => {
                x.stdin = interesting.clone();
                bias = if !f.is_empty() { 19 } else { 7 };
            }
            1 => x.stdin.clear(),
            2 => {
                x.stdin = text.clone();
                for v in x.files.values_mut().take(3) {
                    *v = interesting.clone();
                }
                bias = 8;
            }
            3 => {
                x.argv.truncate(1);
                x.files.clear();
                x.stdin.clear();
            }
            4 => {
                x.argv.pop();
            }
            5 => x.argv.push(key.clone()),
            6 => {
                x.argv.truncate(1);
                x.argv.push(small.clone());
                x.stdin = text.clone();
            }
            7 => {
                x.files.clear();
            }
            8 => {
                x.files.insert(path.clone(), interesting.clone());
                if x.argv.len() == 1 {
                    x.argv.push(path);
                }
                bias = 6;
            }
            // Break correlations between positions, neighbors and byte values.
            9 => {
                x.stdin.reverse();
                for v in x.files.values_mut() {
                    v.reverse();
                }
                if !f.is_empty() {
                    bias = 20;
                }
            }
            10 => {
                x.files = carry.clone();
                if let Some(k) = carry.keys().next() {
                    if a < x.argv.len() {
                        x.argv[a] = k.clone();
                    } else {
                        x.argv.push(k.clone());
                    }
                    bias = 8;
                }
            }
            11 => {
                x.files.insert(key.clone(), text.clone());
            }
            12 => {
                x.stdin = base.stdin.repeat(2);
            }
            13 => {
                x.stdin = vec![step(seed, 256) as u8];
            }
            14 => {
                x.argv.extend([small.clone(), (10 + step(seed, 20)).to_string()]);
            }
            _ => {
                let value = if j == 15 {
                    small.clone()
                } else if j == 16 {
                    String::from_utf8(interesting.iter().copied().filter(|b| (32..127).contains(b)).collect())
                        .unwrap()
                } else {
                    key.clone()
                };
                if a < x.argv.len() {
                    x.argv[a] = value;
                } else {
                    x.argv.push(value);
                }
            }
        }
        candidates.push((x, bias));
    }
    let mut best = None;
    for (x, prior) in candidates {
        if !legal(&x) || t.data.iter().any(|(v, _)| v == &x) {
            continue;
        }
        let kind = shape(&x);
        let visits = t.data.iter().filter(|(v, _)| shape(v) == kind).count();
        let mut value = prior + 12 / (1 + visits as i32) + step(seed, 7) as i32;
        if x.argv.len() == 1 && t.data.iter().all(|(v, _)| v.argv.len() > 1) {
            value += 28;
        }
        if t.data.iter().all(|(v, _)| v.stdin != x.stdin) {
            value += 9;
        }
        if t.data.iter().all(|(v, _)| v.argv != x.argv) {
            value += 4;
        }
        if t.data.iter().all(|(v, _)| v.files != x.files) {
            value += 4;
        }
        if t.data.iter().all(|(v, _)| v.stdin == x.stdin) {
            value -= 14;
        }
        if visits > 3 {
            value -= ((visits - 3) * 2).min(24) as i32;
        }
        let mut fuel = 350000;
        let predictions: Vec<_> =
            t.model.code.iter().map(|p| piece(p, &x, &[], &s.nets, &mut fuel)).collect();
        let mut votes = vec![0; predictions.len()];
        for (i, p) in &t.model.rivals {
            if fuel > 0 && piece(p, &x, &[], &s.nets, &mut fuel) != predictions[*i] {
                votes[*i] += 1;
            }
        }
        for v in votes {
            value += match v {
                0 => 0,
                1 => 6,
                2 => 9,
                _ => 10,
            };
        }
        if best.as_ref().map_or(true, |(b, _)| value > *b) {
            best = Some((value, x));
        }
    }
    best.map_or_else(|| base.clone(), |z| z.1)
}

// Relocate compact neural subroutines. Store no observation log.
fn relocate(p: &P, old: &[P], packed: &mut Library) -> P {
    let mut q = p.clone();
    for t in links(p) {
        let n = &old[p[t] as usize];
        let j = packed.iter().position(|z| z == n).unwrap_or(packed.len());
        if j == packed.len() {
            packed.push(n.clone());
        }
        q[t] = j as i32;
    }
    q
}
fn remember(s: &Shelf, tasks: &[Task]) -> B {
    let mut nets = Library::new();
    let mut parts = Library::new();
    // Only retained explanations and previously consolidated functions cross runs.
    for p in tasks.iter().flat_map(|t| t.model.code.iter()) {
        if nets.len() < 32 {
            relocate(p, &s.nets, &mut nets);
        }
    }
    for n in s.nets.iter().take(s.incoming) {
        if nets.len() < 32 && !nets.contains(n) {
            nets.push(n.clone());
        }
    }
    for p in tasks.iter().flat_map(|t| t.model.code.iter()).chain(s.parts.iter()) {
        if p.len() < 2 || p.len() > 64 || p[0] == 0 && p.len() == 2 + p[1] as usize {
            continue;
        }
        let q = relocate(p, &s.nets, &mut nets);
        if !parts.contains(&q) {
            parts.push(q);
        }
        if parts.len() >= 48 {
            break;
        }
    }
    let mut words = vec![418239, nets.len() as i32, parts.len() as i32];
    for v in nets.iter().chain(&parts) {
        words.push(v.len() as i32);
        words.extend(v);
    }
    let sum = words.iter().fold(7i32, |z, &i| z.wrapping_mul(257) ^ i);
    words.push(sum);
    let bytes: B = words.into_iter().flat_map(i32::to_le_bytes).collect();
    if bytes.len() > 1048576 {
        B::new()
    } else {
        bytes
    }
}
fn recall(b: &[u8]) -> Option<Shelf> {
    if b.len() < 16 || b.len() % 4 != 0 || b.len() > 1048576 {
        return None;
    }
    let mut a: P = b.chunks_exact(4).map(|v| i32::from_le_bytes(v.try_into().unwrap())).collect();
    let sum = a.pop()?;
    if a[0] != 418239 || a.iter().fold(7i32, |z, &i| z.wrapping_mul(257) ^ i) != sum {
        return None;
    }
    let mut s = Shelf { nets: Vec::new(), parts: Vec::new(), live: Vec::new(), incoming: a[1] as usize };
    let mut i = 3;
    for j in 0..a[1] + a[2] {
        let n = *a.get(i)? as usize;
        i += 1;
        let p = a.get(i..i + n)?.to_vec();
        i += n;
        if j < a[1] {
            s.live.push(j as usize);
            s.nets.push(p);
        } else {
            s.parts.push(p);
        }
    }
    Some(s)
}
fn list(p: &P) -> String {
    format!("vec!{:?}", p)
}
fn block(v: &[P]) -> String {
    format!("vec![{}]", v.iter().map(list).collect::<Vec<_>>().join(","))
}
fn emit(s: &Shelf, tasks: &[Task]) -> String {
    let mut src = String::from(KERNEL);
    src.push_str(
        "fn run(x:Input)->Output{let q:Vec<P>=match x.argv.first().map(|a|a.as_bytes()).unwrap_or_default(){",
    );
    let mut nets = Library::new();
    for t in tasks {
        if t.model.code.is_empty() {
            continue;
        }
        let old = nets.len();
        let q: Library = t.model.code.iter().map(|p| relocate(p, &s.nets, &mut nets)).collect();
        let arm = format!("{:?}=>{},", t.name.as_bytes(), block(&q));
        if src.len() + arm.len() + nets.iter().map(|n| n.len() * 14 + 8).sum::<usize>() < 2050000 {
            src.push_str(&arm);
        } else {
            nets.truncate(old);
        }
    }
    src.push_str("_=>return Output{files:x.files,..Output::default()}};let nets:Vec<P>=");
    src.push_str(&block(&nets));
    src.push_str(";infer(&q,&x,&nets)}");
    src
}

// Keep experiments short even if the seed is near the transport limits.
// The final predictor still operates on the request it is actually given.
fn small_seed(mut x: Input) -> Input {
    x.stdin.truncate(512);
    x.argv.truncate(17);
    for a in x.argv.iter_mut().skip(1) {
        if a.len() > 256 {
            *a = a.chars().take(64).collect();
        }
    }
    let mut count = 0;
    x.files.retain(|_, v| {
        count += 1;
        v.truncate(512);
        count <= 12
    });
    x
}

fn learn(
    examples: Vec<Input>,
    ask: &mut dyn FnMut(Input) -> Output,
    memory: Vec<u8>,
    mut seed: u64,
) -> Submission {
    let mut shelf = recall(&memory).unwrap_or(Shelf {
        nets: Vec::new(),
        live: Vec::new(),
        parts: Vec::new(),
        incoming: 0,
    });
    let mut tasks = Vec::<Task>::new();
    for x in examples {
        if !legal(&x) {
            continue;
        }
        let name = x.argv[0].clone();
        let j = tasks.iter().position(|t| t.name == name).unwrap_or(tasks.len());
        if j == tasks.len() {
            tasks.push(Task {
                name,
                seeds: Vec::new(),
                data: Vec::new(),
                age: 0,
                model: Model { code: Vec::new(), rivals: Vec::new(), mistakes: 0 },
            });
        }
        tasks[j].seeds.push(small_seed(x));
    }
    let mut carry = Files::new();
    // Spend across names. Misses lower a task's effective visit count.
    // Refit less frequently as evidence accumulates.
    for round in 0..64 {
        let Some(j) = tasks
            .iter()
            .enumerate()
            .min_by_key(|(i, t)| {
                let n = t.data.len();
                (100 * n * (n + 1) / (n + 1 + t.model.mistakes.min(n)), (*i + round) % tasks.len())
            })
            .map(|(i, _)| i)
        else {
            break;
        };
        let t = &mut tasks[j];
        let x = challenge(t, &shelf, &carry, &mut seed);
        let y = ask(x.clone());
        if !y.files.is_empty() && y.files.len() <= 16 && y.files.values().map(B::len).sum::<usize>() <= 4096 {
            carry = y.files.clone();
        }
        t.data.push((x, y));
        let n = t.data.len();
        if n <= 3 || n - t.age >= 1 + n / 4 {
            t.model = fit(&t.data, &mut shelf);
            t.age = n;
        }
    }
    let many = tasks.len() > 1;
    for t in &mut tasks {
        if !t.data.is_empty() && (t.age != t.data.len() || many) {
            t.model = fit(&t.data, &mut shelf);
        }
    }
    Submission { source: emit(&shelf, &tasks), memory: remember(&shelf, &tasks) }
}

// Standalone kernel image. Identical instructions, no learning state.
const KERNEL: &str = r"type B = Vec<u8>; type P = Vec<i32>; fn number(v: &[u8]) -> i64 { String::from_utf8_lossy(v).trim().parse().unwrap_or(0) } fn at(n: usize, j: i32) -> usize { if j < 0 { n.wrapping_sub((-j) as usize) } else { j as usize } } fn feature(v: &[u8], i: usize, a: i32) -> i32 { let b = v[i] as i32; match a { 0 => b, 1 => { if i == 0 { -1 } else { v[i - 1] as i32 } } 2 => v.get(i + 1).map_or(-1, |z| *z as i32), 3 => i as i32, 4 => (v.len() - 1 - i) as i32, 5 => v.len() as i32, 6 => { if i > 0 && v[i - 1] == v[i] { 1 } else { 0 } } 7..=14 => (b >> (a - 7)) & 1, _ => 1, } } fn fire(n: &[i32], v: &[u8], i: usize) -> (usize, i32) { let k = n[0] as usize; let mut z = [0i32; 12]; for h in n[n[1] as usize..].chunks_exact(k + 2) { let f = if feature(v, i, h[0]) >= h[1] { 1 } else { -1 }; for j in 0..k { z[j] += f * h[2 + j]; } } let mut a = 0; for j in 1..k { if z[j] > z[a] { a = j; } } let mut gap = i32::MAX; for j in 0..k { if j != a { gap = gap.min(z[a] - z[j]); } } (a, gap) } fn transduce(n: &[i32], v: &[u8], fuel: &mut usize) -> B { let mut out = B::new(); let mut starts = [0usize; 12]; let mut t = 2; for p in &mut starts[..n[0] as usize] { *p = t; t += 1 + n[t] as usize; } for i in 0..v.len() { if *fuel < n.len() || out.len() >= 4194304 { break; } *fuel -= n.len(); let t = starts[fire(n, v, i).0]; for &e in &n[t + 1..t + 1 + n[t] as usize] { out.push(if e < 256 { e as u8 } else { v[i].wrapping_add(e as u8) }); } } out } fn piece(p: &[i32], x: &Input, local: &[u8], nets: &[P], fuel: &mut usize) -> B { let mut stack = Vec::<B>::new(); let mut i = 0; while i < p.len() && *fuel > 0 { *fuel -= 1; let op = p[i]; i += 1; let mut pop = || stack.pop().unwrap_or_default(); let b = match op { 0 => { let l = p[i] as usize; i += 1 + l; p[i - l..i].iter().map(|&t| t as u8).collect() } 1 => { let j = at(x.argv.len(), p[i]); i += 1; x.argv.get(j).filter(|_| j > 0).map_or_else(B::new, |a| a.as_bytes().to_vec()) } 2 => x.stdin.clone(), 3 => { let j = at(x.files.len(), p[i]); i += 1; x.files.keys().nth(j).map_or_else(B::new, |a| a.as_bytes().to_vec()) } 4 => x.argv.len().saturating_sub(1).to_string().into_bytes(), 5 => x.files.len().to_string().into_bytes(), 6 | 7 => { let key = pop(); let f = x.files.get(String::from_utf8_lossy(&key).as_ref()); if op == 6 { f.cloned().unwrap_or_default() } else { vec![1; f.is_some() as usize] } } 8 => { let r = pop(); let mut l = pop(); l.extend(r); l } 9 => pop().len().to_string().into_bytes(), 10 => { let mut a = pop(); a.reverse(); a } 11 => { let r = number(&pop()); let l = number(&pop()); let d = match p[i] { 0 => l.saturating_add(r), 1 => l.saturating_sub(r), 2 => l.saturating_mul(r), 3 => l.checked_div(r).unwrap_or(0), _ => l.checked_rem(r).unwrap_or(0), }; i += 1; d.to_string().into_bytes() } 12 => { let a = pop(); let d = p[i] as u8; let j = p[i + 1]; i += 2; let mut s = a.split(|b| *b == d); if j < 0 { s.nth_back((-1 - j) as usize) } else { s.nth(j as usize) } .unwrap_or_default() .to_vec() } 13 => { let a = pop(); let d = p[i]; let s = p[i + 1]; let l = p[i + 2] as usize; i += 3; let body = &p[i..i + l]; i += l; let mut r = B::new(); let mut first = true; let mut add = |w: &[u8]| { if *fuel == 0 || r.len() >= 4194304 { return false; } if !first && s >= 0 { r.push(s as u8); } first = false; let b = piece(body, x, w, nets, fuel); r.extend(b); true }; match d { -1 => { for t in x.argv.iter().skip(1) { if !add(t.as_bytes()) { break; } } } -2 => { for t in x.files.keys() { if !add(t.as_bytes()) { break; } } } _ => { for t in a.split(|b| *b == d as u8) { if !add(t) { break; } } } } r } 14 => local.to_vec(), 15 => { let j = p[i] as usize; i += 1; transduce(&nets[j], &pop(), fuel) } 16 => { let r = pop(); let l = pop(); let t = match p[i] { 0 => l == r, 1 => number(&l) < number(&r), _ => !r.is_empty() && l.windows(r.len()).any(|w| w == r), }; i += 1; vec![1; t as usize] } 17 => { let l = p[i] as usize; let r = p[i + 1] as usize; i += 2; let branch = if !pop().is_empty() { &p[i..i + l] } else { &p[i + l..i + l + r] }; i += l + r; piece(branch, x, local, nets, fuel) } 18 => { let a = pop(); let t = pop(); let j = number(&a).max(0) as usize; let v = match p[i] { 0 => &t[..j.min(t.len())], 1 => &t[j.min(t.len())..], 2 => &t[t.len().saturating_sub(j)..], _ => &t[..t.len().saturating_sub(j)], }; i += 1; v.to_vec() } 19 => { let a = pop(); let d = p[i] as u8; i += 1; a.iter().filter(|&&b| b == d).count().to_string().into_bytes() } _ => return B::new(), }; if b.len() > 4194304 { return B::new(); } *fuel = fuel.saturating_sub(b.len()); stack.push(b); } stack.pop().unwrap_or_default() } fn infer(q: &[P], x: &Input, nets: &[P]) -> Output { let mut fuel = 64000000; let mut get = |p: &P| piece(p, x, &[], nets, &mut fuel); let mut y = Output { exit_code: number(&get(&q[0])) as i32, stdout: get(&q[1]), stderr: get(&q[2]), files: x.files.clone(), }; for pair in q[3..].chunks_exact(2) { let k = get(&pair[0]); if k.is_empty() { continue; } if let Ok(key) = String::from_utf8(k) { if pair[1].is_empty() { y.files.remove(&key); } else { y.files.insert(key, get(&pair[1])); } } } y }";
