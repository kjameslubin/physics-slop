// Weftfinch. A small induction engine for byte strings.
// Each term is a postfix program. Its column is the vector of values on the
// calls for one executable. Branches and concatenations use the same language.
// Set to false to hold the supplied (or seeded) network fixed throughout a run.
const ADAPT: bool = true;

type V = Vec<u8>;
fn num(a: &[u8]) -> i64 {
    String::from_utf8_lossy(a).trim().parse().unwrap_or(0)
}
fn dec(n: i64) -> V {
    n.to_string().into_bytes()
}
fn truth(t: bool) -> V {
    if t {
        vec![1]
    } else {
        vec![]
    }
}
fn edge(a: &[u8], left: bool, right: bool) -> &[u8] {
    let mut t = a;
    if left {
        while t.first().map_or(false, u8::is_ascii_whitespace) {
            t = &t[1..];
        }
    }
    if right {
        while t.last().map_or(false, u8::is_ascii_whitespace) {
            t = &t[..t.len() - 1];
        }
    }
    t
}
fn has(a: &[u8], b: &[u8]) -> bool {
    b.is_empty() || a.windows(b.len()).any(|w| w == b)
}
fn path(a: &[u8]) -> String {
    String::from_utf8_lossy(a).into_owned()
}
fn parts(a: &[u8], d: u16) -> (Vec<&[u8]>, V, bool) {
    if d == 8 {
        return (a.chunks(1).collect(), V::new(), false);
    }
    let sep = [10, 32, 9, 44, 58, 47, 61, 32, 0, 124][d as usize];
    if d == 7 {
        return (a.split(u8::is_ascii_whitespace).filter(|s| !s.is_empty()).collect(), vec![sep], false);
    }
    let trail = d == 0 && a.last() == Some(&sep);
    let mut v: Vec<_> = a.split(|&t| t == sep).collect();
    if trail || a.is_empty() {
        v.pop();
    }
    (v, vec![sep], trail)
}
// Opcode ranges also encode arity. Below 100 select input channels,
// 100..1000 transform one value, 1000..2000 combine two, the rest three.
// Record operations factor into a separator and a local operation. Adding
// 400 to a local operation lifts it over newline-delimited records.
fn calc(x: &Input, k: u16, a: &[u8], b: &[u8], c: &[u8]) -> V {
    let arg = |i: usize| x.argv.get(i).map_or_else(V::new, |v| v.as_bytes().to_vec());
    let args = || x.argv.iter().skip(1);
    let names = || x.files.keys().map(|p| p.as_bytes());
    match k {
        1 => x.stdin.clone(),
        2 => arg(0),
        3 => arg(x.argv.len().saturating_sub(1).max(1)),
        4 | 5 => args().map(|p| p.as_bytes()).collect::<Vec<_>>().join(&[if k == 4 { 32 } else { 10 }][..]),
        6 => names().collect::<Vec<_>>().join(&[10][..]),
        7 => dec(args().count() as i64),
        8 => dec(x.files.len() as i64),
        9 => x.files.values().flat_map(|v| v.iter().copied()).collect(),
        10..=41 => arg((k - 9) as usize),
        42..=49 => names().nth((k - 42) as usize).unwrap_or_default().to_vec(),
        50 => args().filter(|v| !v.starts_with('-')).map(|v| v.as_bytes()).collect::<Vec<_>>().join(&[10][..]),
        51..=58 => args()
            .filter(|v| !v.starts_with('-'))
            .nth((k - 51) as usize)
            .map_or_else(V::new, |v| v.as_bytes().to_vec()),
        59 => args().rev().nth(1).map_or_else(V::new, |v| v.as_bytes().to_vec()),
        100 => x.files.get(&path(a)).cloned().unwrap_or_default(),
        101 => truth(x.files.contains_key(&path(a))),
        102 => a.to_ascii_lowercase(),
        103 => a.to_ascii_uppercase(),
        104 => a.iter().rev().copied().collect(),
        105..=107 => edge(a, k != 107, k != 106).to_vec(),
        108 => a.strip_suffix(&[10]).unwrap_or(a).to_vec(),
        109 => dec(a.len() as i64),
        110 => dec(a.iter().filter(|&&q| q == 10).count() as i64),
        111 => dec(num(a)),
        112 => dec(num(a).saturating_add(1)),
        113 => dec(num(a).saturating_sub(1)),
        114 => truth(!a.is_empty()),
        115 => truth(num(a) > 0),
        116 => dec(a.iter().map(|&t| t as i64).sum()),
        117 => a.iter().filter(|t| !t.is_ascii_whitespace()).copied().collect(),
        118 => dec(String::from_utf8_lossy(a).chars().count() as i64),
        120..=319 | 1020..=1219 => {
            let (d, j) = if k < 1000 { ((k - 120) / 20, k % 20) } else { ((k - 1020) / 20, 20 + k % 20) };
            let (mut t, s, end) = parts(a, d);
            let n = t.len();
            let m = if j >= 28 { num(b).max(0) as usize } else { 0 };
            match j {
                0 => return dec(n as i64),
                1 | 2 | 13..=15 | 32 => {
                    return t
                        .get(match j {
                            1 => 0,
                            2 => n.saturating_sub(1),
                            32 => m.wrapping_sub(1),
                            _ => j as usize - 12,
                        })
                        .copied()
                        .unwrap_or_default()
                        .to_vec()
                }
                3 => {
                    if n > 0 {
                        t.remove(0);
                    }
                }
                4 => {
                    t.pop();
                }
                5 => t.sort(),
                6 => t.reverse(),
                7 => t.dedup(),
                8 => {
                    // Keep the first position of each distinct byte string.
                    let mut ids: Vec<_> = (0..n).collect();
                    ids.sort_by_key(|&i| t[i]);
                    ids.dedup_by_key(|i| t[*i]);
                    ids.sort_unstable();
                    t = ids.into_iter().map(|i| t[i]).collect();
                }
                9 => return dec(t.iter().fold(0i64, |u, v| u.saturating_add(num(v)))),
                10 => return t.into_iter().min().unwrap_or_default().to_vec(),
                11 => return t.into_iter().max().unwrap_or_default().to_vec(),
                12 => t.retain(|r| !r.is_empty()),
                16 => t.sort_by_cached_key(|r| num(r)),
                17 => t.sort_by_key(|r| r.len()),
                18 => t.sort_by(|p, q| q.cmp(p)),
                19 => t = t.into_iter().map(|r| edge(r, true, true)).collect(),
                20..=27 => t.retain(|r| {
                    (match (j - 20) / 2 {
                        0 => has(r, b),
                        1 => r.starts_with(b),
                        2 => r.ends_with(b),
                        _ => *r == b,
                    }) == (j % 2 == 0)
                }),
                28 => t.truncate(m),
                29 => t = t.into_iter().skip(m).collect(),
                30 => t = t.into_iter().skip(n.saturating_sub(m)).collect(),
                31 => t.truncate(n.saturating_sub(m)),
                33 => {
                    if n.saturating_mul(b.len()) > 4194304 {
                        return V::new();
                    }
                    return t.join(b);
                }
                34 => return dec(t.iter().filter(|r| has(r, b)).count() as i64),
                35 => return dec(t.iter().position(|&r| r == b).map_or(-1, |i| i as i64)),
                _ => return V::new(),
            }
            let mut r = t.join(s.as_slice());
            if end && !t.is_empty() {
                r.extend(s)
            }
            r
        }
        400..=719 | 1400..=1619 => {
            let (t, _, end) = parts(a, 0);
            let mut r = V::new();
            for (i, v) in t.iter().enumerate() {
                if i > 0 {
                    r.push(10);
                }
                r.extend(calc(x, k - 400, v, b, c));
                if r.len() > 4194304 {
                    return V::new();
                }
            }
            if end {
                r.push(10)
            }
            r
        }
        1000 => [a, b].concat(),
        1001 => truth(has(a, b)),
        1002 => truth(a == b),
        1003 => truth(a.starts_with(b)),
        1004 => truth(a.ends_with(b)),
        1005 => dec(num(a).saturating_add(num(b))),
        1006 => dec(num(a).saturating_sub(num(b))),
        1007 => dec(num(a).saturating_mul(num(b))),
        1008 => dec(num(a).checked_div(num(b)).unwrap_or(0)),
        1009 => dec(num(a).checked_rem(num(b)).unwrap_or(0)),
        1010 => truth(num(a) < num(b)),
        1011 => a.strip_prefix(b).unwrap_or(a).to_vec(),
        1012 => a.strip_suffix(b).unwrap_or(a).to_vec(),
        1013 => [b, a].concat(),
        2000 => {
            if a.is_empty() {
                c.to_vec()
            } else {
                b.to_vec()
            }
        }
        2001 => {
            if b.is_empty() {
                return a.to_vec();
            }
            let mut r = V::new();
            let mut p = a;
            while !p.is_empty() {
                if p.starts_with(b) {
                    r.extend(c);
                    p = &p[b.len()..]
                } else {
                    r.push(p[0]);
                    p = &p[1..]
                }
                if r.len() > 4194304 {
                    return V::new();
                }
            }
            r
        }
        _ => V::new(),
    }
}
fn value(x: &Input, p: &[u16]) -> V {
    let mut s: Vec<V> = Vec::new();
    let mut i = 0;
    while i < p.len() {
        let k = p[i];
        i += 1;
        if k == 0 {
            let n = p[i] as usize;
            i += 1;
            s.push(p[i..i + n].iter().map(|&v| v as u8).collect());
            i += n;
        } else {
            let mut pop = |t| if k >= t { s.pop().unwrap_or_default() } else { V::new() };
            let c = pop(2000);
            let b = pop(1000);
            let a = pop(100);
            let y = calc(x, k, &a, &b, &c);
            if y.len() > 8388608 {
                return V::new();
            }
            s.push(y);
        }
    }
    s.pop().unwrap_or_default()
}

type Code = Vec<u16>;
type Rows = Vec<(Input, Output)>;
type Col = Vec<V>;

fn literal(a: &[u8]) -> Code {
    let mut p = vec![0, a.len() as u16];
    p.extend(a.iter().map(|&t| t as u16));
    p
}
fn combine(q: &[u16], r: &[u16], op: u16) -> Code {
    let mut p = q.to_vec();
    p.extend(r);
    p.push(op);
    p
}
fn toss(s: &mut u64) -> u64 {
    *s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *s >> 16
}

// Pairwise preference learning. No name, literal content or raw observation
// crosses the boundary between runs. Compare only forecasts made before a call.
const F: usize = 28;
const H: usize = 12;
type Features = [f32; F];
struct Net {
    w: [[f32; F]; H],
    v: [f32; H],
}
impl Net {
    fn load(mem: &[u8], mut seed: u64) -> Net {
        let mut m = Net { w: [[0.; F]; H], v: [0.; H] };
        let mut src = mem.chunks_exact(4);
        for z in m.w.iter_mut().flatten().chain(&mut m.v) {
            *z = src
                .next()
                .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
                .filter(|t| t.is_finite() && t.abs() <= 4.)
                .unwrap_or_else(|| (toss(&mut seed) % 2001) as f32 * 0.0004 - 0.4);
        }
        m
    }
    fn save(&self) -> V {
        self.w.iter().flatten().chain(&self.v).flat_map(|z| z.to_le_bytes()).collect()
    }
    fn forward(&self, x: &Features) -> ([f32; H], f32) {
        let mut h = [0.; H];
        let mut score = 0.;
        for j in 0..H {
            h[j] = self.w[j].iter().zip(x).map(|(w, a)| w * a).sum::<f32>().tanh();
            score += self.v[j] * h[j];
        }
        (h, score)
    }
    fn prefer(&mut self, x: &Features, y: &Features) {
        if !ADAPT {
            return;
        }
        let (a, u) = self.forward(x);
        let (b, v) = self.forward(y);
        let rate = 0.075 / (1. + (u - v).exp());
        for j in 0..H {
            for i in 0..F {
                let g = (1. - a[j] * a[j]) * x[i] - (1. - b[j] * b[j]) * y[i];
                self.w[j][i] = (self.w[j][i] + rate * self.v[j] * g).clamp(-4., 4.);
            }
            self.v[j] = (self.v[j] + rate * (a[j] - b[j])).clamp(-4., 4.);
        }
    }
}
fn describe(p: &[u16], field: usize, t: &Col, hits: u32) -> Features {
    let mut f = [0.; F];
    f[0] = 1.;
    let mut i = 0;
    while i < p.len() {
        let k = p[i];
        i += 1;
        let j = match k {
            0 => {
                let n = p[i] as usize;
                i += n + 1;
                f[2] += (n as f32 + 1.).ln() / 3.;
                1
            }
            1 => 3,
            2 | 4 | 5 | 50 => 4,
            3 | 59 => 5,
            6 | 9 | 42..=49 => 6,
            7 | 8 => 7,
            10..=41 => 8,
            51..=58 => 9,
            100 | 101 => 10,
            102..=108 => 11,
            109..=118 => 12,
            120..=319 => {
                if k % 20 == 0 {
                    12
                } else if matches!(k % 20, 1 | 2 | 13..=15) {
                    13
                } else {
                    14
                }
            }
            400..=719 | 1400..=1619 => 15,
            1000 => 16,
            2000 => 17,
            _ => 18,
        };
        f[j] += 1.;
        f[19] += 0.2;
    }
    f[20 + field.min(3)] = 1.;
    f[24] = (hits as f32 + 1.).ln() / 3.;
    f[25] = t.iter().filter(|v| v.is_empty()).count() as f32 / t.len() as f32;
    f[26] = t.iter().filter(|v| *v != &t[0]).count() as f32 / t.len() as f32;
    f[27] = t.iter().map(|v| (v.len() as f32 + 1.).ln()).sum::<f32>() / (4. * t.len() as f32);
    f.map(|v| v.min(2.))
}

struct Rival {
    p: Code,
    cost: i32,
    f: Features,
}
type Model = Vec<Vec<Rival>>;
fn ranked<'a>(net: &Net, set: &'a [Rival]) -> Vec<(f32, &'a Rival)> {
    let mut r: Vec<_> = set
        .iter()
        .map(|h| {
            let adjustment = 9. * (net.forward(&h.f).1 / 2.).tanh();
            (h.cost as f32 - adjustment, h)
        })
        .collect();
    r.sort_by(|a, b| a.0.total_cmp(&b.0));
    r
}

// A sparse output tuple. Paths are paired with writes, then deletions.
// The empty path means no effect. All reads see the original snapshot.
fn fields(x: &Input, y: &Output) -> Col {
    let mut v = vec![y.stdout.clone(), y.stderr.clone(), dec(y.exit_code as i64)];
    let mut puts = y.files.iter().filter(|(p, z)| x.files.get(*p) != Some(*z));
    let mut dels = x.files.keys().filter(|p| !y.files.contains_key(*p));
    for _ in 0..16 {
        let w = puts.next();
        let d = dels.next();
        if w.is_none() && d.is_none() {
            break;
        }
        if let Some((p, z)) = w {
            v.push(p.as_bytes().to_vec());
            v.push(z.clone())
        } else {
            v.push(V::new());
            v.push(V::new())
        }
        v.push(d.map_or_else(V::new, |p| p.as_bytes().to_vec()));
    }
    v
}
// Small sorted tables preserve deterministic key order using only the prelude.
fn slot<K: Ord, T>(table: &mut Vec<(K, T)>, key: K, init: impl FnOnce() -> T) -> &mut T {
    let i = match table.binary_search_by(|(k, _)| k.cmp(&key)) {
        Ok(i) => i,
        Err(i) => {
            table.insert(i, (key, init()));
            i
        }
    };
    &mut table[i].1
}
fn fresh<K: Ord>(keys: &mut Vec<K>, key: K) -> bool {
    match keys.binary_search(&key) {
        Ok(_) => false,
        Err(i) => {
            keys.insert(i, key);
            true
        }
    }
}

// A correct forecast earns its literal-free unary suffix a chance to run
// on other sources, even when the ordinary search would prune its first step.
type Library = Vec<(Code, u32)>;
fn teach(net: &mut Net, book: &mut Library, model: &mut Model, x: &Input, y: &Output) -> bool {
    let t = fields(x, y);
    let mut refill = t.len() > model.len();
    for (i, set) in model.iter_mut().enumerate() {
        if i >= 3 && i % 3 == 1 && t.get(i - 1).map_or(true, V::is_empty) {
            continue;
        }
        let expected = t.get(i).map_or(&[][..], |v| v.as_slice());
        let mut win = None;
        let mut lose = None;
        for (_, h) in ranked(net, set) {
            if value(x, &h.p) == expected {
                win.get_or_insert(h);
            } else {
                lose.get_or_insert(h);
            }
        }
        if let Some(w) = win {
            if let Some(l) = lose {
                net.prefer(&w.f, &l.f)
            }
            let s = &w.p[1..];
            if !expected.is_empty()
                && w.p[0] != 0
                && (2..=4).contains(&s.len())
                && s.iter().all(|k| (102..720).contains(k))
            {
                *slot(book, s.to_vec(), || 0) += 1;
            }
        } else {
            refill = true
        }
        if lose.is_some() {
            set.retain(|h| value(x, &h.p) == expected)
        }
    }
    refill
}

struct Term {
    p: Code,
    y: Col,
    c: i32,
}
type Tests = Vec<(u64, (i32, Code))>;
fn mask(n: usize) -> u64 {
    u64::MAX >> (64 - n)
}
fn bits(m: u64) -> impl Iterator<Item = usize> {
    let mut z = m;
    (0..64).map_while(move |_| {
        if z == 0 {
            None
        } else {
            let i = z.trailing_zeros() as usize;
            z &= z - 1;
            Some(i)
        }
    })
}
fn test(g: &mut Tests, m: u64, n: usize, c: i32, p: Code) {
    if m != 0 && m != mask(n) {
        let a = slot(g, m, || (i32::MAX, vec![]));
        if c < a.0 {
            *a = (c, p)
        }
    }
}
fn cuts(g: &mut Tests, t: &Term, labels: bool) {
    let n = t.y.len();
    let mut nz = 0;
    for (i, y) in t.y.iter().enumerate() {
        if !y.is_empty() {
            nz |= 1 << i;
        }
        if labels && !y.is_empty() && y.len() <= 40 && !t.y[..i].contains(y) {
            let m = bits(mask(n)).filter(|&j| t.y[j] == *y).fold(0, |m, j| m | (1 << j));
            test(g, m, n, t.c + 6 + y.len() as i32, combine(&t.p, &literal(y), 1002));
        }
    }
    test(g, nz, n, t.c, t.p.clone());
}
fn key(col: &Col) -> u64 {
    let mut h = 7u64;
    for a in col {
        h = h.wrapping_mul(1000003) ^ a.len() as u64;
        for &b in a {
            h = h.wrapping_mul(257).wrapping_add(b as u64)
        }
    }
    h
}

// A budget for materialized columns bounds search even on long byte streams.
// Equal columns share expansion work, but can remain distinct for experiments.
struct Bank<'a> {
    rows: &'a Rows,
    terms: Vec<Term>,
    guards: Tests,
    space: usize,
}
impl Bank<'_> {
    fn add(&mut self, p: Code, c: i32, op: u16, ids: &[usize], guard: bool) -> usize {
        let i = self.terms.len();
        let col = self
            .rows
            .iter()
            .enumerate()
            .map(|(j, (x, _))| {
                let get = |k| ids.get(k).map_or(&[][..], |&q: &usize| self.terms[q].y[j].as_slice());
                if op == 0 {
                    value(x, &p)
                } else {
                    calc(x, op, get(0), get(1), get(2))
                }
            })
            .collect::<Col>();
        let t = Term { p, c, y: col };
        if guard || matches!(op, 101 | 114 | 115 | 1001..=1004 | 1010) {
            cuts(&mut self.guards, &t, guard && matches!(t.p[0],3|7|8|10..=41|51..=59));
            if !guard {
                return i;
            }
        }
        self.space = self.space.saturating_sub(t.y.iter().map(|a| a.len() + 24).sum::<usize>());
        self.terms.push(t);
        i
    }
    fn unary(&mut self, i: usize, k: u16, c: i32) {
        if self.space == 0 {
            return;
        }
        let t = &self.terms[i];
        let mut p = t.p.clone();
        p.push(k);
        self.add(p, c + t.c, k, &[i], false);
    }
    fn binary(&mut self, i: usize, j: usize, k: u16, c: i32) {
        if self.space == 0 {
            return;
        }
        let a = &self.terms[i];
        let b = &self.terms[j];
        self.add(combine(&a.p, &b.p, k), c + a.c + b.c, k, &[i, j], false);
    }
    fn expand(&mut self, i: usize, args: &[usize], depth: u8) {
        let y = &self.terms[i].y;
        if y.iter().all(V::is_empty) || self.space == 0 {
            return;
        }
        let mut seen = [false; 256];
        let mut len = 0;
        for a in y {
            len = len.max(a.len());
            for &b in a {
                seen[b as usize] = true
            }
        }
        let lines = seen[10];
        let digits = (48..=57).any(|j| seen[j]);
        let number = y.iter().any(|a| !a.is_empty() && a.iter().all(u8::is_ascii_digit));
        let seps = [10, 32, 9, 44, 58, 47, 61, 32, 0, 124];
        let useful = |d: usize| match d {
            7 => lines || seen[32] || seen[9],
            8 => len <= 1024 && depth == 0,
            _ => seen[seps[d]],
        };
        for k in 102..=118 {
            if matches!(k, 111..=113 | 115) && !digits {
                continue;
            }
            self.unary(i, k, if k == 109 { 7 } else { 10 });
        }
        if lines && depth <= 1 {
            for k in [104, 105, 109, 112] {
                self.unary(i, k + 400, 14)
            }
        }
        for (pos, &j) in args.iter().enumerate() {
            if i == j || pos >= if depth == 0 { 6 } else { 3 } {
                continue;
            }
            let numeric = self.terms[j].y.iter().any(|v| v.iter().any(u8::is_ascii_digit));
            if depth == 0 {
                for k in [1001, 1002, 1003, 1004, 1010] {
                    self.binary(i, j, k, 4)
                }
                for k in [1011, 1012] {
                    self.binary(i, j, k, 9)
                }
                if lines {
                    for k in [1400, 1413] {
                        self.binary(i, j, k, 12)
                    }
                }
            }
            if number && numeric {
                for k in 1005..=1009 {
                    self.binary(i, j, k, 7)
                }
            }
            for d in [0, 7, 8, 1, 3, 4, 2, 5, 6, 9] {
                if !useful(d) && d != 0 {
                    continue;
                }
                let base = 1020 + d as u16 * 20;
                if d == 0 || (depth == 0 && d != 8) {
                    for jop in 0..=if d == 0 { 7 } else { 1 } {
                        self.binary(i, j, base + jop, 9)
                    }
                    self.binary(i, j, base + 13, 10);
                    self.binary(i, j, base + 14, 11);
                }
                if numeric {
                    for jop in 8..=12 {
                        self.binary(i, j, base + jop, 9)
                    }
                    if lines && d != 0 {
                        self.binary(i, j, base + 412, 13)
                    }
                }
            }
        }
        for d in [0, 7, 8, 1, 3, 4, 2, 5, 6, 9] {
            if !useful(d) && (d != 0 || depth > 0) {
                continue;
            }
            let base = 120 + d as u16 * 20;
            for j in 0..20 {
                if matches!(j, 9 | 16) && !digits {
                    continue;
                }
                if d == 8 && matches!(j, 0 | 6 | 9 | 12 | 16 | 17 | 19) {
                    continue;
                }
                self.unary(i, base + j, if d == 0 || d == 7 { 10 } else { 13 });
                if d != 0 && lines && depth <= 1 && matches!(j,0..=4|13..=15) {
                    self.unary(i, base + 400 + j, 15);
                }
            }
        }
    }
}

// Pull each goal back through reversible operations. A meet in the middle
// outranks surface similarity. For lossy steps, measure retained byte mass
// and adjacent pairs. Do not let a constant status swamp varying streams.
fn pull(rows: &Rows, targets: &[Col]) -> Vec<u64> {
    let mut back = Vec::new();
    for y in targets {
        if y.iter().all(V::is_empty) || y.iter().map(V::len).sum::<usize>() > 32768 {
            continue;
        }
        for k in [104, 108, 126, 146, 166, 186, 206, 226, 246, 504] {
            let col: Col = y.iter().zip(rows).map(|(a, (x, _))| calc(x, k, a, &[], &[])).collect();
            if &col != y {
                fresh(&mut back, key(&col));
            }
        }
    }
    back
}
fn affinity(a: &[u8], b: &[u8]) -> i32 {
    if a.is_empty() || b.is_empty() {
        return 0;
    }
    if a == b {
        return 120;
    }
    if a.len() * 4 < b.len() || b.len() * 4 < a.len() {
        return 0;
    }
    let mut bag = [0i32; 512];
    let mut prev = 0;
    for &u in a {
        let z = u as usize;
        bag[z] += 1;
        bag[256 + (z ^ prev)] += 1;
        prev = u.rotate_left(3) as usize;
    }
    let mut overlap = 0;
    prev = 0;
    for &u in b {
        let z = u as usize;
        for i in [z, 256 + (z ^ prev)] {
            if bag[i] > 0 {
                bag[i] -= 1;
                overlap += 1
            }
        }
        prev = u.rotate_left(3) as usize;
    }
    90 * overlap / (a.len() + b.len()) as i32
}
fn promise(t: &Term, targets: &[Col]) -> i32 {
    let mut best = 0;
    for (i, col) in targets.iter().enumerate() {
        if i == 2 || col.iter().all(|a| a == &col[0]) && col.len() > 1 {
            continue;
        }
        let score = t.y.iter().zip(col).map(|(a, b)| affinity(a, b)).sum::<i32>();
        best = best.max(score);
    }
    best * 5 / t.y.len() as i32 - t.c
}
fn table<'a>(rows: &'a Rows, targets: &[Col], book: &Library) -> Bank<'a> {
    let mut b = Bank { rows, terms: vec![], guards: Tests::new(), space: 18_000_000 };
    let argc = rows.iter().map(|(x, _)| x.argv.len() - 1).max().unwrap().min(32);
    let files = rows.iter().map(|(x, _)| x.files.len()).max().unwrap().min(8);
    let flags = rows.iter().any(|(x, _)| x.argv.iter().skip(1).any(|a| a.starts_with('-')));
    let mut roots = vec![0];
    let mut args = vec![];
    b.add(vec![1], 5, 0, &[], true);
    for k in (10..10 + argc as u16)
        .chain([3, 59])
        .chain(42..42 + files as u16)
        .chain(51..51 + if flags { argc.min(8) as u16 } else { 0 })
    {
        let c = match k {
            10..=41 => 7,
            42..=49 => 10,
            3 => 8,
            _ => 11,
        };
        let i = b.add(vec![k], c, 0, &[], true);
        if b.terms[i].y.iter().all(V::is_empty) {
            continue;
        }
        if (10..42).contains(&k) {
            args.push(i)
        }
        roots.push(i);
        if files > 0 {
            b.unary(i, 101, 3);
            let r = b.add(vec![k, 100], c + 5, 100, &[i], true);
            if b.terms[r].y.iter().any(|z| !z.is_empty()) {
                roots.push(r)
            }
        }
    }
    for k in [2, 4, 5, 6, 7, 8, 9, 50] {
        let id = b.add(vec![k], if k == 50 { 13 } else { 10 }, 0, &[], true);
        if !matches!(k, 2 | 7 | 8) {
            roots.push(id)
        }
    }
    if files > 0 {
        for (p, _) in rows.iter().flat_map(|(x, _)| &x.files).take(12) {
            let v = p.as_bytes();
            if v.len() <= 80 && !b.terms.iter().any(|t| t.y.iter().all(|z| z == v)) {
                let i = b.add(literal(v), 13 + v.len() as i32, 0, &[], false);
                b.unary(i, 101, 3);
                let r = b.add(combine(&b.terms[i].p, &[], 100), 17 + v.len() as i32, 100, &[i], true);
                roots.push(r);
            }
        }
    }
    let mut seen = Vec::new();
    roots.sort_by_key(|&i| b.terms[i].c);
    roots.retain(|&i| fresh(&mut seen, key(&b.terms[i].y)));
    let first = b.terms.len();
    let mut library: Vec<_> = book.iter().collect();
    library.sort_by_key(|(_, n)| u32::MAX - *n);
    for (suffix, _) in library.into_iter().take(6) {
        for &i in roots.iter().take(8) {
            if b.space == 0 {
                break;
            }
            let mut p = b.terms[i].p.clone();
            p.extend(suffix);
            b.add(p, b.terms[i].c + 12 + suffix.len() as i32, 0, &[], false);
        }
    }
    for &i in roots.iter().take(14) {
        if b.space == 0 {
            break;
        }
        for &j in args.iter().take(4) {
            for &l in args.iter().take(4) {
                if b.space == 0 || i == j || j == l || i == l {
                    continue;
                }
                let t = &b.terms;
                let p = [&t[i].p[..], &t[j].p, &t[l].p, &[2001]].concat();
                b.add(p, t[i].c + t[j].c + t[l].c + 10, 2001, &[i, j, l], false);
            }
        }
        b.expand(i, &args, 0);
    }
    let back = pull(rows, targets);
    let mut start = first;
    for depth in 1..=2 {
        if b.space == 0 {
            break;
        }
        let mut todo = vec![];
        for i in start..b.terms.len() {
            let t = &b.terms[i];
            let h = key(&t.y);
            if t.y.iter().all(V::is_empty) || !fresh(&mut seen, h) {
                continue;
            }
            let s = promise(t, targets) + if back.binary_search(&h).is_ok() { 700 } else { 0 };
            if s > 0 || (depth == 1 && t.y.iter().any(|a| a.contains(&10))) {
                todo.push((-s, i))
            }
        }
        todo.sort_unstable();
        start = b.terms.len();
        for &(_, i) in todo.iter().take(if depth == 1 { 18 } else { 7 }) {
            b.expand(i, &args, depth)
        }
    }
    b
}

fn price(v: &[u8]) -> i32 {
    match v {
        [] => 1,
        [10] | [32] => 3,
        _ => 9 + 2 * v.len() as i32,
    }
}
fn append(p: &[u16], q: &[u16]) -> Code {
    if p.is_empty() {
        q.to_vec()
    } else {
        combine(p, q, 1000)
    }
}
type Fit = (i32, Code);

// Search in a product of output strings. A state has a cursor for every row.
// An edge consumes either a common literal or the whole column of a term.
// The cursors can advance by different distances, including zero.
fn stitch(m: u64, t: &Col, bank: &[Term], limit: i32) -> Option<Fit> {
    let mut ids: Vec<_> = bits(m).collect();
    ids.sort_by_key(|&i| t[i].len());
    let anchor = *ids.last()?;
    if t[anchor].is_empty() || t[anchor].len() > 4096 {
        return None;
    }
    let mut pool = vec![];
    for h in bank {
        if h.c >= limit || h.p[0] == 0 && h.p.len() == h.p[1] as usize + 2 {
            continue;
        }
        if ids.iter().any(|&i| h.y[i].len() > t[i].len()) {
            continue;
        }
        if ids.iter().all(|&i| h.y[i].is_empty()) {
            continue;
        }
        if !has(&t[anchor], &h.y[anchor]) {
            continue;
        }
        pool.push(h);
    }
    pool.sort_by_key(|h| h.c);
    let mut work = 100_000usize;
    let mut queue = vec![((0, vec![0; ids.len()]), Code::new())];
    let mut visited = Vec::new();
    let mut answer = None;
    let mut best = limit;
    'search: for _ in 0..40 {
        if queue.is_empty() {
            break;
        }
        let ((cost, at), code) = queue.remove(0);
        if cost >= best {
            break;
        }
        if !fresh(&mut visited, at.clone()) {
            continue;
        }
        let tail = |j: usize| &t[ids[j]][at[j]..];
        let mut l = tail(0).len();
        for j in 1..ids.len() {
            l = tail(0)[..l].iter().zip(tail(j)).take_while(|(a, b)| a == b).count();
        }
        if (0..ids.len()).all(|j| tail(j).len() == l) {
            let c = cost + if l == 0 { 0 } else { price(tail(0)) + 2 };
            if c < best && !code.is_empty() {
                best = c;
                answer = Some((c, if l == 0 { code.clone() } else { append(&code, &literal(tail(0))) }));
            }
        }
        let mut next = Vec::new();
        for &h in &pool {
            if cost + h.c >= best {
                break;
            }
            let probe = if h.y[anchor].is_empty() {
                ids.iter().position(|&i| !h.y[i].is_empty()).unwrap()
            } else {
                ids.len() - 1
            };
            let v = &h.y[ids[probe]];
            let s = tail(probe);
            if v.len() > s.len() {
                continue;
            }
            let mut hits = 0;
            for off in 0..=l.min(s.len() - v.len()) {
                if work == 0 {
                    break 'search;
                }
                work -= 1;
                let c = cost
                    + h.c
                    + if code.is_empty() { 0 } else { 2 }
                    + if off == 0 { 0 } else { price(&s[..off]) + 2 };
                if c >= best {
                    break;
                }
                if !s[off..].starts_with(v) || !(0..ids.len()).all(|j| tail(j)[off..].starts_with(&h.y[ids[j]])) {
                    continue;
                }
                let to: Vec<_> = ids.iter().enumerate().map(|(j, &i)| at[j] + off + h.y[i].len()).collect();
                if visited.binary_search(&to).is_ok() {
                    continue;
                }
                let entry = slot(&mut next, to, || (i32::MAX, 0, h));
                if c < entry.0 {
                    *entry = (c, off, h)
                }
                hits += 1;
                if hits == 3 {
                    break;
                }
            }
        }
        for (to, (c, off, h)) in next {
            let prefix = if off == 0 { code.clone() } else { append(&code, &literal(&tail(0)[..off])) };
            *slot(&mut queue, (c, to), Code::new) = append(&prefix, &h.p);
        }
    }
    answer
}

// Fit a short decision tree on an observation mask. Rank candidate splits
// with a one-step covering cost before recursing into the surviving ones.
// A residual error has finite cost, so incomplete rules survive failed fits.
struct Solver<'a> {
    goal: &'a Col,
    terms: &'a [Term],
    guards: &'a Tests,
    leaves: Vec<(u64, i32, Code)>,
    memo: Vec<(u64, Fit)>,
    fuel: usize,
}
impl Solver<'_> {
    fn bound(&self, m: u64) -> i32 {
        self.leaves.iter().map(|(s, c, _)| *c + 32 * (m & !s).count_ones() as i32).min().unwrap_or(10000)
    }
    fn solve(&mut self, m: u64, depth: usize, all: &mut Vec<Fit>) -> Fit {
        if let Some((_, h)) = self.memo.iter().find(|(key, _)| *key == m) {
            return h.clone();
        }
        let (s, c, p) = self.leaves.iter().min_by_key(|(s, c, _)| *c + 80 * (m & !s).count_ones() as i32).unwrap();
        let mut best = (*c + 80 * (m & !s).count_ones() as i32, p.clone());
        if self.fuel == 0 {
            return best;
        }
        self.fuel -= 1;
        if (best.0 > 12 || depth == 0) && bits(m).any(|i| !self.goal[i].is_empty()) {
            let limit = if depth == 0 { best.0 + 26 } else { best.0 };
            if let Some(h) = stitch(m, self.goal, self.terms, limit) {
                if depth == 0 {
                    all.push(h.clone())
                }
                if h.0 < best.0 {
                    best = h
                }
            }
        }
        if depth < 5 && best.0 > 17 && m.count_ones() > 1 {
            let mut splits = vec![];
            let mut seen = Vec::new();
            for (idx, &(g, (c, _))) in self.guards.iter().enumerate() {
                let l = g & m;
                let r = m ^ l;
                if l == 0 || r == 0 || c + 8 >= best.0 + 8 {
                    continue;
                }
                let hint = self.bound(l) + self.bound(r) + c + 6;
                splits.push((hint, c, idx));
            }
            splits.sort_unstable();
            for (_, c, idx) in splits {
                let (g, (_, ref guard)) = self.guards[idx];
                let l = m & g;
                let r = m ^ l;
                if !fresh(&mut seen, l.min(r)) {
                    continue;
                }
                if seen.len() > if depth == 0 { 4 } else { 2 } || self.fuel == 0 {
                    break;
                }
                let a = self.solve(l, depth + 1, all);
                let b = self.solve(r, depth + 1, all);
                let total = a.0 + b.0 + c + 6;
                if total < best.0 || (depth == 0 && total < best.0 + 32) {
                    let mut p = guard.clone();
                    p.extend(a.1);
                    p.extend(b.1);
                    p.push(2000);
                    if depth == 0 {
                        all.push((total, p.clone()))
                    }
                    if total < best.0 {
                        best = (total, p)
                    }
                }
            }
        }
        self.memo.push((m, best.clone()));
        best
    }
}

fn explain(b: &Bank, t: &Col, field: usize, full: u64) -> Vec<Rival> {
    let mut leaves = Vec::new();
    let mut fits = Vec::new();
    let mut offer = |m: u64, c: i32, p: &Code| {
        if m == 0 {
            return;
        }
        if m == full {
            fits.push((c, p.clone()))
        }
        let slot = slot(&mut leaves, m, || (i32::MAX, Code::new()));
        if c < slot.0 {
            *slot = (c, p.clone())
        }
    };
    for (i, y) in t.iter().enumerate() {
        if y.len() > 4096 || t[..i].contains(y) {
            continue;
        }
        let m = bits(full).filter(|&j| t[j] == *y).fold(0, |m, j| m | (1 << j));
        offer(m, if field == 2 { 3 } else { price(y) }, &literal(y));
    }
    for h in &b.terms {
        let m = bits(full).filter(|&j| t[j] == h.y[j]).fold(0, |m, j| m | (1 << j));
        offer(m, h.c, &h.p)
    }
    if leaves.is_empty() {
        leaves.push((0, (1, literal(&[]))));
    }
    let mut solver = Solver {
        goal: t,
        terms: &b.terms,
        guards: &b.guards,
        leaves: leaves.into_iter().map(|(s, (c, p))| (s, c, p)).collect(),
        memo: Vec::new(),
        fuel: 22,
    };
    let best = solver.solve(full, 0, &mut fits);
    fits.push(best);
    fits.sort_by_key(|v| v.0);
    let mut group = vec![];
    for (cost, p) in fits {
        if group.iter().any(|r: &Rival| r.p == p) {
            continue;
        }
        if group.len() == 8 || group.first().map_or(false, |h| cost > h.cost + 36) {
            break;
        }
        let f = describe(&p, field, t, full.count_ones());
        group.push(Rival { p, cost, f });
    }
    group
}
fn induce(rows: &Rows, book: &Library) -> Model {
    let tuples: Vec<_> = rows.iter().map(|(x, y)| fields(x, y)).collect();
    let size = tuples.iter().map(Col::len).max().unwrap();
    let targets: Vec<Col> =
        (0..size).map(|j| tuples.iter().map(|v| v.get(j).cloned().unwrap_or_default()).collect()).collect();
    let b = table(rows, &targets, book);
    let full = mask(rows.len());
    let active = |k: &Col| bits(full).filter(|&i| !k[i].is_empty()).fold(0, |s, i| s | (1 << i));
    let mut model: Model = (0..3).map(|j| explain(&b, &targets[j], j, full)).collect();
    for j in (3..size).step_by(3) {
        let mut keys = explain(&b, &targets[j], j, full);
        let mut data = explain(&b, &targets[j + 1], j + 1, active(&targets[j]).max(1));
        let mut dels = explain(&b, &targets[j + 2], j + 2, full);
        // File deltas are ambiguous. A silent row might be a write of the
        // old bytes, or removal of a missing name. Try lifting a key that
        // fits the visible edits to the full post-state, then charge for
        // its payload as well. Unused payloads impose no constraint.
        for h in b.terms.iter().filter(|h| h.p.len() == 1 && matches!(h.p[0],3|10..=49|51..=59)) {
            let compatible = |k: usize, write: bool| {
                bits(full).all(|i| {
                    let key = &h.y[i];
                    let s = path(key);
                    *key == targets[k][i]
                        || (targets[k][i].is_empty()
                            && if write {
                                rows[i].1.files.contains_key(&s)
                                    && rows[i].1.files.get(&s) == rows[i].0.files.get(&s)
                            } else {
                                !rows[i].1.files.contains_key(&s)
                            })
                })
            };
            let single = |field| {
                vec![Rival { p: h.p.clone(), cost: h.c, f: describe(&h.p, field, &h.y, full.count_ones()) }]
            };
            if h.c < dels[0].cost && compatible(j + 2, false) {
                dels = single(j + 2)
            }
            if h.c < keys[0].cost && compatible(j, true) {
                let goal: Col =
                    bits(full).map(|i| rows[i].1.files.get(&path(&h.y[i])).cloned().unwrap_or_default()).collect();
                let alt = explain(&b, &goal, j + 1, active(&h.y).max(1));
                if h.c + alt[0].cost < keys[0].cost + data[0].cost {
                    keys = single(j);
                    data = alt
                }
            }
        }
        model.extend([keys, data, dels]);
    }
    model
}

// Large examples are editable experimental designs too. Bound the material
// to be transformed during search. No truncation is applied to predictions.
fn compact(x: &mut Input) {
    x.stdin.truncate(4096);
    let mut room = 16384;
    for a in x.files.values_mut() {
        a.truncate(room.min(4096));
        room -= a.len();
    }
}
fn valid(x: &Input) -> bool {
    if x.argv.is_empty()
        || x.argv.len() > 256
        || x.stdin.len() > 65536
        || x.files.len() > 512
        || x.argv.iter().any(|s| s.as_bytes().contains(&0))
        || x.argv.iter().map(|s| s.len() + 1).sum::<usize>() > 65536
        || x.files.values().map(V::len).sum::<usize>() > 4194304
    {
        return false;
    }
    for s in x.files.keys() {
        if s.len() > 1024
            || s.chars().any(char::is_control)
            || s.split('/').count() > 32
            || s.split('/').any(|p| p.is_empty() || p == "." || p == "..")
            || s.match_indices('/').any(|(i, _)| x.files.contains_key(&s[..i]))
        {
            return false;
        }
    }
    true
}
fn small(x: &Input) -> usize {
    x.stdin.len()
        + x.argv.iter().map(String::len).sum::<usize>()
        + x.files.iter().map(|(p, y)| p.len() + y.len()).sum::<usize>()
}
fn shape(x: &Input) -> Vec<String> {
    let mut v = vec![format!("{}{}", x.stdin.is_empty(), x.files.len().min(2))];
    for s in x.argv.iter().skip(1) {
        v.push(if x.files.contains_key(s) {
            "f".into()
        } else if s.starts_with('-') || s.len() == 1 && !s.as_bytes()[0].is_ascii_alphanumeric() {
            s.clone()
        } else if s.parse::<i64>().is_ok() {
            "n".into()
        } else {
            "a".into()
        })
    }
    v
}
struct Task {
    examples: Vec<Input>,
    rows: Rows,
    model: Model,
    next: Option<(f32, Input)>,
}
// Approximate the probability that two cost-weighted hypotheses disagree
// by partitioning the vote into supporters and opponents of the favorite.
fn contrast(net: &Net, model: &Model, x: &Input) -> f32 {
    let mut score = 0.;
    for (i, set) in model.iter().enumerate().take(9) {
        if set.len() < 2 {
            continue;
        }
        let ranked = ranked(net, set);
        let (base, top) = ranked[0];
        let pred = value(x, &top.p);
        let mut total = 1.;
        let mut disagree = 0.;
        for (c, h) in &ranked[1..] {
            let w = ((base - c) / 7.).exp();
            total += w;
            if value(x, &h.p) != pred {
                disagree += w
            }
        }
        let fraction = disagree / total;
        score += fraction * (1. - fraction) * if i == 2 { 2. } else { 4. };
    }
    score
}

// Cross an observed argument shape with fresh data. Preserve relationships
// in one experiment, break them in another, and try post-state as input.
fn plan(task: &Task, net: &Net, seed: &mut u64, carry: &Option<Files>) -> Option<(f32, Input)> {
    let rows = &task.rows;
    let round = rows.len();
    let shapes: Vec<_> = rows.iter().map(|(x, _)| shape(x)).collect();
    let mut candidates = vec![];
    let total = task.examples.len();
    let start = toss(seed) as usize % total;
    for i in 0..total.min(14) {
        let x = &task.examples[(i + start) % total];
        candidates.push((x.clone(), 1.1));
        if round == 0 || i >= 3 || small(x) > 32768 {
            continue;
        }
        let mut changed = x.clone();
        let token = x
            .argv
            .iter()
            .skip(1)
            .find(|a| !a.starts_with('-') && !x.files.contains_key(*a) && a.len() <= 32)
            .map_or("q", String::as_str);
        let data = [
            format!("z9 {}\nA 2\nA 2\n{}:b\n", token, token),
            format!("7\n2\n7\n13"),
            format!("{}\nx{} y\n\nR\t3\n{}", token, token, token),
            format!("t,7\na,1\n{},7\n", token),
        ];
        let probe = |j: usize| data[(round + i + j - 1) % data.len()].as_bytes().to_vec();
        changed.stdin = probe(0);
        candidates.push((changed.clone(), if x.stdin.is_empty() { 0.5 } else { 1.05 }));
        changed.stdin.clear();
        candidates.push((changed, 0.66));
        let mut changed = x.clone();
        for (j, a) in changed.files.values_mut().enumerate().take(8) {
            *a = probe(j + 1)
        }
        candidates.push((changed, 1.05));
        if !x.files.is_empty() {
            let mut missing = x.clone();
            missing.files.clear();
            candidates.push((missing, 0.6));
        }
        for (j, s) in x.argv.iter().enumerate().skip(1).take(4) {
            let mut a = x.clone();
            if let Some(y) = a.files.remove(s) {
                candidates.push((a.clone(), 0.73));
                a.argv[j] = format!("r{}{}", round, j);
                a.files.insert(a.argv[j].clone(), y);
            } else {
                if !s.starts_with('-') {
                    let mut present = x.clone();
                    present.files.insert(s.clone(), probe(j));
                    candidates.push((present, 0.53));
                }
                a.argv[j] = if s.parse::<i64>().is_ok() {
                    ((round + j) % 4 + 1).to_string()
                } else {
                    format!("v{}{}", round, j)
                };
            }
            candidates.push((a, 0.84));
            if s.starts_with('-') {
                let mut drop = x.clone();
                drop.argv.remove(j);
                candidates.push((drop, 0.71));
            }
        }
        if let Some((_, y)) = rows.iter().rev().find(|(z, y)| z.files != y.files) {
            let mut follow = x.clone();
            follow.files = y.files.clone();
            candidates.push((follow, 1.13));
        }
    }
    if round > 0 {
        let mut x = task.examples[start].clone();
        if let Some(files) = carry {
            let mut cross = x.clone();
            cross.files = files.clone();
            candidates.push((cross, 0.92));
        }
        x.argv.truncate(1);
        x.files.clear();
        x.stdin.clear();
        candidates.push((x.clone(), 0.47));
        x.stdin = format!("B\n{}\na\nB\n", round).into_bytes();
        candidates.push((x.clone(), 0.45));
        x.argv.push(format!("a{}", round));
        candidates.push((x, 0.33));
    }
    let mut best = None;
    for (mut x, prior) in candidates {
        compact(&mut x);
        if !valid(&x) || rows.iter().any(|(a, _)| a == &x) {
            continue;
        }
        let sig = shape(&x);
        let fresh = if shapes.contains(&sig) { 0. } else { 0.48 };
        let rich = if x.stdin.len() > 1 || !x.files.is_empty() { 0.25 } else { 0. };
        let jitter = (toss(seed) % 100) as f32 * 0.001;
        let info = if small(&x) <= 32768 { contrast(net, &task.model, &x) } else { -0.4 };
        let score = (prior + fresh + rich + jitter + 1.7 * info) / (round.max(1) as f32).sqrt();
        if best.as_ref().map_or(true, |(s, _)| score > *s) {
            best = Some((score, x))
        }
    }
    best
}

// The runner gets data (one winning program per field) and a closed copy
// of the primitive evaluator. Numeric literals keep observed bytes opaque.
fn emit(tasks: &[(String, Task)], net: &Net) -> String {
    let mut out = MACHINE.to_string();
    out.push_str(
        r"
fn run(x:Input)->Output {
    let key=x.argv.first().map(|s|s.as_bytes()).unwrap_or_default();
    let p:&[&[u16]]=match key {
",
    );
    for (name, t) in tasks {
        if t.model.is_empty() {
            continue;
        }
        let mut arm = format!("{:?}=>&[", name.as_bytes());
        for set in &t.model {
            let r = ranked(net, set)[0].1;
            arm.push_str(&format!("&{:?},", r.p));
        }
        if out.len() + arm.len() < 2_090_000 {
            out.push_str(&arm);
            out.push_str("],\n");
        }
    }
    out.push_str(
        r"
        _=>&[]
    };
    let get=|i|value(&x,p[i]);
    let mut y=Output::default();
    y.files=x.files.clone();
    if p.len()>=3 {
        y.stdout=get(0);y.stderr=get(1);y.exit_code=num(&get(2)) as i32;
        for j in (3..p.len()).step_by(3) {
            let d=path(&get(j+2));
            if !d.is_empty(){y.files.remove(&d);}
        }
        for j in (3..p.len()).step_by(3) {
            let s=path(&get(j));
            if !s.is_empty(){y.files.insert(s,get(j+1));}
        }
    }
    y
}
",
    );
    out
}

fn learn(examples: Vec<Input>, ask: &mut dyn FnMut(Input) -> Output, memory: Vec<u8>, seed: u64) -> Submission {
    let mut net = Net::load(&memory, seed);
    let mut book = Library::new();
    let mut carry = None;
    let mut rng = seed;
    let mut tasks = Vec::new();
    for mut x in examples {
        compact(&mut x);
        if !valid(&x) {
            continue;
        }
        let t = slot(&mut tasks, x.argv[0].clone(), || Task {
            examples: vec![],
            rows: vec![],
            model: vec![],
            next: None,
        });
        t.examples.push(x);
    }
    for (_, t) in &mut tasks {
        t.next = plan(t, &net, &mut rng, &carry);
    }
    for n in 0..64 {
        let score = |t: &Task| if t.rows.is_empty() { 100. } else { t.next.as_ref().unwrap().0 };
        let Some(t) = tasks
            .iter_mut()
            .map(|(_, t)| t)
            .filter(|t| t.next.is_some())
            .max_by(|a, b| score(a).total_cmp(&score(b)))
        else {
            break;
        };
        let (_, x) = t.next.take().unwrap();
        let y = ask(x.clone());
        let refill = teach(&mut net, &mut book, &mut t.model, &x, &y);
        if x.files != y.files && y.files.values().map(V::len).sum::<usize>() <= 32768 {
            carry = Some(y.files.clone());
        }
        t.rows.push((x, y));
        // Retain surviving forecasts between searches. Reopen the grammar
        // on a contradiction and at geometrically spaced checkpoints.
        if refill || t.rows.len().is_power_of_two() {
            t.model = induce(&t.rows, &book);
        }
        if n < 63 {
            t.next = plan(t, &net, &mut rng, &carry)
        }
    }
    Submission { source: emit(&tasks, &net), memory: net.save() }
}

const MACHINE: &str = r"type V = Vec<u8>;
fn num(a:&[u8])->i64 {
    String::from_utf8_lossy(a).trim().parse().unwrap_or(0)
}
fn dec(n:i64)->V { n.to_string().into_bytes() }
fn truth(t:bool)->V { if t {vec![1]} else {vec![]} }
fn edge(a:&[u8],left:bool,right:bool)->&[u8] {
    let mut t=a;
    if left { while t.first().map_or(false,u8::is_ascii_whitespace) { t=&t[1..]; } }
    if right { while t.last().map_or(false,u8::is_ascii_whitespace) { t=&t[..t.len()-1]; } }
    t
}
fn has(a:&[u8],b:&[u8])->bool {
    b.is_empty() || a.windows(b.len()).any(|w|w==b)
}
fn path(a:&[u8])->String { String::from_utf8_lossy(a).into_owned() }
fn parts(a:&[u8],d:u16)->(Vec<&[u8]>,V,bool) {
    if d==8 {return (a.chunks(1).collect(),V::new(),false)}
    let sep=[10,32,9,44,58,47,61,32,0,124][d as usize];
    if d==7 { return (a.split(u8::is_ascii_whitespace).filter(|s|!s.is_empty()).collect(),vec![sep],false) }
    let trail=d==0 && a.last()==Some(&sep);
    let mut v:Vec<_>=a.split(|&t|t==sep).collect();
    if trail || a.is_empty(){v.pop();}
    (v,vec![sep],trail)
}
// Opcode ranges also encode arity. Below 100 select input channels,
// 100..1000 transform one value, 1000..2000 combine two, the rest three.
// Record operations factor into a separator and a local operation. Adding
// 400 to a local operation lifts it over newline-delimited records.
fn calc(x:&Input,k:u16,a:&[u8],b:&[u8],c:&[u8])->V {
    let arg=|i:usize|x.argv.get(i).map_or_else(V::new,|v|v.as_bytes().to_vec());
    let args=||x.argv.iter().skip(1);
    let names=||x.files.keys().map(|p|p.as_bytes());
    match k {
        1=>x.stdin.clone(), 2=>arg(0), 3=>arg(x.argv.len().saturating_sub(1).max(1)),
        4|5=>args().map(|p|p.as_bytes()).collect::<Vec<_>>().join(&[if k==4 {32} else {10}][..]),
        6=>names().collect::<Vec<_>>().join(&[10][..]),
        7=>dec(args().count() as i64), 8=>dec(x.files.len() as i64),
        9=>x.files.values().flat_map(|v|v.iter().copied()).collect(),
        10..=41=>arg((k-9) as usize),
        42..=49=>names().nth((k-42) as usize).unwrap_or_default().to_vec(),
        50=>args().filter(|v|!v.starts_with('-')).map(|v|v.as_bytes()).collect::<Vec<_>>().join(&[10][..]),
        51..=58=>args().filter(|v|!v.starts_with('-')).nth((k-51) as usize).map_or_else(V::new,|v|v.as_bytes().to_vec()),
        59=>args().rev().nth(1).map_or_else(V::new,|v|v.as_bytes().to_vec()),
        100=>x.files.get(&path(a)).cloned().unwrap_or_default(),
        101=>truth(x.files.contains_key(&path(a))),
        102=>a.to_ascii_lowercase(), 103=>a.to_ascii_uppercase(), 104=>a.iter().rev().copied().collect(),
        105..=107=>edge(a,k!=107,k!=106).to_vec(),
        108=>a.strip_suffix(&[10]).unwrap_or(a).to_vec(),
        109=>dec(a.len() as i64), 110=>dec(a.iter().filter(|&&q|q==10).count() as i64),
        111=>dec(num(a)), 112=>dec(num(a).saturating_add(1)), 113=>dec(num(a).saturating_sub(1)),
        114=>truth(!a.is_empty()), 115=>truth(num(a)>0),
        116=>dec(a.iter().map(|&t|t as i64).sum()), 117=>a.iter().filter(|t|!t.is_ascii_whitespace()).copied().collect(),
        118=>dec(String::from_utf8_lossy(a).chars().count() as i64),
        120..=319|1020..=1219=>{
            let (d,j)=if k<1000 {((k-120)/20,k%20)} else {((k-1020)/20,20+k%20)};
            let (mut t,s,end)=parts(a,d);
            let n=t.len();
            let m=if j>=28 {num(b).max(0) as usize} else {0};
            match j {
                0=>return dec(n as i64),
                1|2|13..=15|32=>return t.get(match j{1=>0,2=>n.saturating_sub(1),32=>m.wrapping_sub(1),_=>j as usize-12}).copied().unwrap_or_default().to_vec(),
                3=>{if n>0 {t.remove(0);}}, 4=>{t.pop();},
                5=>t.sort(), 6=>t.reverse(), 7=>t.dedup(),
                8=>{
                    let mut ids:Vec<_>=(0..n).collect();
                    ids.sort_by_key(|&i|t[i]);
                    ids.dedup_by_key(|i|t[*i]);
                    ids.sort_unstable();
                    t=ids.into_iter().map(|i|t[i]).collect();
                },
                9=>return dec(t.iter().fold(0i64,|u,v|u.saturating_add(num(v)))),
                10=>return t.into_iter().min().unwrap_or_default().to_vec(),
                11=>return t.into_iter().max().unwrap_or_default().to_vec(),
                12=>t.retain(|r|!r.is_empty()), 16=>t.sort_by_cached_key(|r|num(r)),
                17=>t.sort_by_key(|r|r.len()), 18=>t.sort_by(|p,q|q.cmp(p)),
                19=>t=t.into_iter().map(|r|edge(r,true,true)).collect(),
                20..=27=>t.retain(|r| (match (j-20)/2 {0=>has(r,b),1=>r.starts_with(b),2=>r.ends_with(b),_=>*r==b})==(j%2==0)),
                28=>t.truncate(m), 29=>t=t.into_iter().skip(m).collect(),
                30=>t=t.into_iter().skip(n.saturating_sub(m)).collect(), 31=>t.truncate(n.saturating_sub(m)),
                33=>{if n.saturating_mul(b.len())>4194304{return V::new()} return t.join(b)},
                34=>return dec(t.iter().filter(|r|has(r,b)).count() as i64),
                35=>return dec(t.iter().position(|&r|r==b).map_or(-1,|i|i as i64)),
                _=>return V::new()
            }
            let mut r=t.join(s.as_slice());
            if end && !t.is_empty(){r.extend(s)}
            r
        }
        400..=719|1400..=1619=>{
            let (t,_,end)=parts(a,0);
            let mut r=V::new();
            for (i,v) in t.iter().enumerate(){
                if i>0 { r.push(10); }
                r.extend(calc(x,k-400,v,b,c));
                if r.len()>4194304 {return V::new()}
            }
            if end {r.push(10)}
            r
        }
        1000=>[a,b].concat(), 1001=>truth(has(a,b)), 1002=>truth(a==b),
        1003=>truth(a.starts_with(b)), 1004=>truth(a.ends_with(b)),
        1005=>dec(num(a).saturating_add(num(b))), 1006=>dec(num(a).saturating_sub(num(b))),
        1007=>dec(num(a).saturating_mul(num(b))), 1008=>dec(num(a).checked_div(num(b)).unwrap_or(0)),
        1009=>dec(num(a).checked_rem(num(b)).unwrap_or(0)), 1010=>truth(num(a)<num(b)),
        1011=>a.strip_prefix(b).unwrap_or(a).to_vec(), 1012=>a.strip_suffix(b).unwrap_or(a).to_vec(),
        1013=>[b,a].concat(),
        2000=>if a.is_empty(){c.to_vec()}else{b.to_vec()},
        2001=>{
            if b.is_empty(){return a.to_vec()}
            let mut r=V::new();
            let mut p=a;
            while !p.is_empty() {
                if p.starts_with(b){r.extend(c);p=&p[b.len()..]}else{r.push(p[0]);p=&p[1..]}
                if r.len()>4194304{return V::new()}
            }
            r
        }
        _=>V::new()
    }
}
fn value(x:&Input,p:&[u16])->V {
    let mut s:Vec<V>=Vec::new();
    let mut i=0;
    while i<p.len(){
        let k=p[i]; i+=1;
        if k==0 {
            let n=p[i] as usize; i+=1;
            s.push(p[i..i+n].iter().map(|&v|v as u8).collect()); i+=n;
        } else {
            let mut pop=|t| if k>=t {s.pop().unwrap_or_default()} else {V::new()};
            let c=pop(2000); let b=pop(1000); let a=pop(100);
            let y=calc(x,k,&a,&b,&c);
            if y.len()>8388608{return V::new()}
            s.push(y);
        }
    }
    s.pop().unwrap_or_default()
}
";
