// Skeinfin. Postfix expressions over integer sequences. A scalar is a
// singleton. Every operation is total, including on an absent source.
type SfCode = Vec<i32>;
const SF_END: i32 = 16777216;
const SF_LIMIT: usize = 4194304;

fn sf_bytes(a: &[i32]) -> Vec<u8> {
    a.iter().map(|&n| n as u8).collect()
}
fn sf_nums(a: &[u8]) -> SfCode {
    a.iter().map(|&n| n as i32).collect()
}
fn sf_at(a: &[i32], i: usize) -> i32 {
    a.get(i).copied().unwrap_or(0)
}
fn sf_index(i: i32, n: usize) -> usize {
    if i < 0 {
        n.saturating_sub(i.unsigned_abs() as usize)
    } else {
        i as usize
    }
}
fn sf_take<'a>(p: &mut &'a [i32], n: usize) -> &'a [i32] {
    let (a, b) = p.split_at(n.min(p.len()));
    *p = b;
    a
}
fn sf_read(p: &mut &[i32]) -> i32 {
    sf_at(sf_take(p, 1), 0)
}
fn sf_fun(f: i32, a: i32, b: i32) -> i32 {
    match f {
        0 => a.wrapping_add(b),
        1 => a.wrapping_sub(b),
        2 => a.wrapping_mul(b),
        3 => {
            if b == 0 {
                0
            } else {
                a.wrapping_div_euclid(b)
            }
        }
        4 => {
            if b == 0 {
                0
            } else {
                a.wrapping_rem_euclid(b)
            }
        }
        5 => a ^ b,
        6 => a & b,
        7 => a | b,
        8 => a.min(b),
        9 => a.max(b),
        10 => (a == b) as i32,
        11 => (a != b) as i32,
        12 => (a < b) as i32,
        13 => (a > b) as i32,
        14 => (a <= b) as i32,
        15 => (a >= b) as i32,
        16 => a.wrapping_shl(b as u32),
        17 => a.wrapping_shr(b as u32),
        18 => b.wrapping_sub(a),
        19 => a.wrapping_sub(b).wrapping_abs(),
        20 => (a as u8).rotate_left(b as u32) as i32,
        21 => b,
        _ => a,
    }
}

// One transducer cell. The three gates write registers 7, 8, 9 in order.
// Other registers are item, auxiliary item, state, step, parameter, one,
// zero. The selected count register controls conditional emission.
fn sf_fold(a: &[i32], b: Option<&[i32]>, w: &[i32], mut state: i32) -> SfCode {
    let n = b.map_or(a.len(), |v| a.len().min(v.len()));
    let backwards = w[0] != 0;
    let mut out = Vec::with_capacity(n.min(SF_LIMIT));
    let mut r = [0, 0, 0, 0, w[1], 1, 0, 0, 0, 0];
    for j in 0..n {
        let i = if backwards { n - 1 - j } else { j };
        r[0] = a[i];
        r[1] = b.map_or(0, |v| v[i]);
        r[2] = state;
        r[3] = j as i32;
        for k in 0..3 {
            let t = 2 + 3 * k;
            r[7 + k] = sf_fun(w[t], r[w[t + 1] as usize], r[w[t + 2] as usize]);
        }
        state = r[w[11] as usize];
        let count = r[w[13] as usize].clamp(0, 256) as usize;
        if count > 0 {
            out.resize((out.len() + count).min(SF_LIMIT), r[w[12] as usize]);
            if out.len() >= SF_LIMIT {
                break;
            }
        }
    }
    if w[14] == 1 || (w[14] == 2 && state != 0) {
        out.push(state)
    }
    if backwards {
        out.reverse()
    }
    out
}

// Sparse recurrent network. Five input wires feed a rectified hidden
// unit and a linear readout. Feedback uses the quantized output.
fn sf_unit(w: &[i32], u: [i32; 5]) -> i32 {
    let mut h = w[5];
    let mut z = w[12];
    for j in 0..5 {
        h = h.wrapping_add(u[j].wrapping_mul(w[j]));
        z = z.wrapping_add(u[j].wrapping_mul(w[6 + j]));
    }
    z.wrapping_add(h.max(0).wrapping_mul(w[11]))
}
fn sf_net(a: &[i32], b: Option<&[i32]>, w: &[i32]) -> SfCode {
    let n = b.map_or(a.len(), |v| a.len().min(v.len()));
    let mut out = vec![0; n];
    let (mut s, mut prev) = (w[14], 0);
    for j in 0..n {
        let i = if w[13] == 0 { j } else { n - 1 - j };
        let z = sf_unit(w, [a[i], s, prev, b.map_or(0, |v| v[i]), j as i32]);
        s = if w[15] == 0 { z } else { z.wrapping_rem_euclid(w[15]) };
        out[i] = s;
        prev = a[i];
    }
    out
}
fn sf_number(a: &[i32]) -> i32 {
    let mut n = 0i32;
    for &x in a {
        if (48..=57).contains(&x) {
            n = n.wrapping_mul(10).wrapping_add(x - 48)
        }
    }
    if a.first() == Some(&45) {
        n.wrapping_neg()
    } else {
        n
    }
}
// Instructions 0 through 7 load sources or literals. 8 through 13
// convert and rearrange sequences. 14 through 19 combine them. 20 and
// 21 run learned cells. Remaining instructions compare, split or index.
fn sf_eval(x: &Input, mut p: &[i32]) -> SfCode {
    let mut stack: Vec<SfCode> = Vec::new();
    while !p.is_empty() {
        let op = sf_read(&mut p);
        let mut a = if op >= 4 && op != 6 && op != 7 { stack.pop().unwrap_or_default() } else { Vec::new() };
        match op {
            0 => a = sf_nums(&x.stdin),
            1 => {
                let i = sf_index(sf_read(&mut p), x.argv.len());
                if i > 0 {
                    if let Some(s) = x.argv.get(i) {
                        a = sf_nums(s.as_bytes())
                    }
                }
            }
            2 => {
                let i = sf_index(sf_read(&mut p), x.files.len());
                if let Some(s) = x.files.keys().nth(i) {
                    a = sf_nums(s.as_bytes())
                }
            }
            3 => {
                let n = sf_read(&mut p) as usize;
                a = sf_take(&mut p, n).to_vec()
            }
            4 | 5 => {
                let key = String::from_utf8(sf_bytes(&a)).unwrap_or_default();
                let f = x.files.get(&key);
                a = if op == 5 { vec![f.is_some() as i32] } else { f.map_or_else(Vec::new, |v| sf_nums(v)) };
            }
            6 => a.push(x.argv.len().saturating_sub(1) as i32),
            7 => a.push(x.files.len() as i32),
            8 => a = vec![sf_number(&a)],
            9 => a = sf_nums(sf_at(&a, 0).to_string().as_bytes()),
            10 => a = vec![a.len() as i32],
            11 => a.reverse(),
            12 => {
                let l = sf_index(sf_read(&mut p), a.len()).min(a.len());
                let h = sf_index(sf_read(&mut p), a.len()).min(a.len());
                a.truncate(h);
                a.drain(..l.min(h));
            }
            13 => {
                let mut b = stack.pop().unwrap_or_default();
                b.extend(a.into_iter().take(SF_LIMIT.saturating_sub(b.len())));
                a = b
            }
            // Strict positional zip stops at the shorter input, even for length one.
            14 => {
                let f = sf_read(&mut p);
                let b = stack.pop().unwrap_or_default();
                a.truncate(b.len());
                for (v, u) in a.iter_mut().zip(b) {
                    *v = sf_fun(f, u, *v)
                }
            }
            // Broadcast requires exactly one item on the right.
            15 | 16 => {
                let f = sf_read(&mut p);
                let mut b = stack.pop().unwrap_or_default();
                if a.len() != 1 {
                    b.clear()
                } else {
                    for v in &mut b {
                        *v = if op == 15 { sf_fun(f, *v, a[0]) } else { sf_fun(f, a[0], *v) }
                    }
                }
                a = b
            }
            17 => {
                let d = sf_read(&mut p);
                let pad = sf_read(&mut p);
                a = (0..a.len())
                    .map(|i| a.get((i as i32).wrapping_add(d) as usize).copied().unwrap_or(pad))
                    .collect()
            }
            18 => {
                let b = stack.pop().unwrap_or_default();
                a = b.into_iter().zip(a).filter_map(|(u, v)| if v != 0 { Some(u) } else { None }).collect()
            }
            19 => stack.push(a.clone()),
            20 => {
                let mut s = sf_read(&mut p);
                let mode = sf_read(&mut p);
                if mode & 2 != 0 {
                    s = sf_at(&a, 0);
                    a = stack.pop().unwrap_or_default()
                }
                let w = sf_take(&mut p, 15);
                a = if mode & 1 != 0 {
                    sf_fold(&stack.pop().unwrap_or_default(), Some(&a), w, s)
                } else {
                    sf_fold(&a, None, w, s)
                }
            }
            21 => {
                let two = sf_read(&mut p);
                let w = sf_take(&mut p, 16);
                a = if two != 0 {
                    sf_net(&stack.pop().unwrap_or_default(), Some(&a), w)
                } else {
                    sf_net(&a, None, w)
                }
            }
            22 => a = vec![(stack.pop().unwrap_or_default() == a) as i32],
            23 => {
                let d = sf_read(&mut p);
                let i = sf_read(&mut p);
                a = if i >= 0 {
                    a.split(|v| *v == d).nth(i as usize)
                } else {
                    a.rsplit(|v| *v == d).nth((-1 - i) as usize)
                }
                .unwrap_or_default()
                .to_vec()
            }
            24 => {
                let d = sf_read(&mut p);
                a = a.split(|v| *v == d).filter(|s| !s.is_empty()).map(sf_number).collect()
            }
            25 => {
                let d = sf_read(&mut p);
                let mut b = Vec::new();
                for u in a {
                    if !b.is_empty() {
                        b.push(d)
                    }
                    b.extend(sf_nums(u.to_string().as_bytes()));
                    if b.len() >= SF_LIMIT {
                        break;
                    }
                }
                a = b
            }
            26 => {
                let k = sf_read(&mut p);
                a.retain(|&v| v != k)
            }
            27 => {
                let mut b = stack.pop().unwrap_or_default();
                b.truncate(sf_at(&a, 0).max(0) as usize);
                a = b
            }
            28 => {
                let b = stack.pop().unwrap_or_default();
                a = a.into_iter().map(|v| sf_at(&b, v as usize)).collect()
            }
            29 => {
                let d = sf_read(&mut p);
                a = a.split(|v| *v == d).map(|s| s.len() as i32).collect()
            }
            30 => {
                let n = sf_read(&mut p);
                if !a.is_empty() {
                    let k = n.rem_euclid(a.len() as i32);
                    a.rotate_left(k as usize)
                }
            }
            31 => {
                let d = sf_read(&mut p);
                for (j, v) in a.iter_mut().enumerate() {
                    *v = sf_fun(d, *v, j as i32)
                }
            }
            _ => {}
        }
        stack.push(a)
    }
    stack.pop().unwrap_or_default()
}
fn sf_path(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 1024
        && !s.chars().any(|v| v.is_control())
        && s.split('/').count() <= 32
        && s.split('/').all(|t| !t.is_empty() && t != "." && t != "..")
}
// Each record holds a port, path expression, signed guard expressions
// and a value expression. Negative guard lengths negate the condition.
// Values -1 and -2 stand for deletion and preservation of a file.
fn sf_apply(x: &Input, mut p: &[i32]) -> Output {
    let mut y = Output { files: x.files.clone(), ..Output::default() };
    while !p.is_empty() {
        let port = sf_read(&mut p);
        let n = sf_read(&mut p) as usize;
        let name = sf_take(&mut p, n);
        let count = sf_read(&mut p);
        let mut pass = true;
        for _ in 0..count {
            let l = sf_read(&mut p);
            let test = sf_take(&mut p, l.unsigned_abs() as usize);
            if pass {
                pass = (sf_at(&sf_eval(x, test), 0) != 0) == (l > 0)
            }
        }
        let l = sf_read(&mut p) as usize;
        let code = sf_take(&mut p, l);
        if !pass || code == [-2] {
            continue;
        }
        let data = sf_eval(x, code);
        match port {
            0 => y.exit_code = sf_at(&data, 0),
            1 => y.stdout = sf_bytes(&data),
            2 => y.stderr = sf_bytes(&data),
            _ => {
                if let Ok(k) = String::from_utf8(sf_bytes(&sf_eval(x, name))) {
                    if sf_path(&k) {
                        if code == [-1] {
                            y.files.remove(&k);
                        } else {
                            y.files.insert(k, sf_bytes(&data));
                        }
                    }
                }
            }
        }
    }
    y
}

// Training only. Set true to remove circuit fitting and freeze the prior.
const SF_FREEZE: bool = false;
type SfPair = (Input, Output);
type SfGuard = Vec<(SfCode, bool)>;

fn sf_cat(a: &[i32], b: &[i32]) -> SfCode {
    [a, b].concat()
}
fn sf_lit(v: &[i32]) -> SfCode {
    sf_cat(&[3, v.len() as i32], v)
}
fn sf_k(v: i32) -> SfCode {
    vec![3, 1, v]
}
fn sf_bin(a: &[i32], b: &[i32], op: &[i32]) -> SfCode {
    [a, b, op].concat()
}
fn sf_append(a: &[i32], b: &[i32]) -> SfCode {
    if a.is_empty() {
        b.to_vec()
    } else if b.is_empty() {
        a.to_vec()
    } else {
        sf_bin(a, b, &[13])
    }
}
fn sf_cost(v: i32) -> i64 {
    1 + (32 - v.unsigned_abs().leading_zeros() as i64) / 3
}
fn sf_fee(mut p: &[i32]) -> i64 {
    let mut fee = 1;
    while !p.is_empty() {
        let op = sf_read(&mut p);
        fee += match op {
            -2 => 0,
            -1 => 4,
            0 => 2,
            1 => {
                sf_read(&mut p);
                3
            }
            2 => {
                sf_read(&mut p);
                8
            }
            3 => {
                let n = sf_read(&mut p) as usize;
                let a = sf_take(&mut p, n);
                2 + a.iter().map(|&x| sf_cost(x) + 1).sum::<i64>()
            }
            4 | 5 | 6 | 7 => 3,
            12 | 17 | 23 => {
                sf_take(&mut p, 2);
                6
            }
            14..=16 | 24..=26 | 29..=31 => {
                sf_read(&mut p);
                4
            }
            20 => {
                let w = sf_take(&mut p, 17);
                9 + sf_cost(w[0])
                    + sf_cost(w[3])
                    + 3 * (w[4..13].chunks(3).filter(|t| t[0] != 22).count() as i64)
                    + (w[16] != 0) as i64 * 3
            }
            21 => {
                sf_read(&mut p);
                let w = sf_take(&mut p, 16);
                12 + w.iter().filter(|&&v| v != 0).map(|&v| 2 + sf_cost(v)).sum::<i64>()
            }
            _ => 3,
        }
    }
    fee
}
// Charge each incorrect port an exact-match penalty plus a bounded
// symmetric mismatch cost. Missing files and empty files are distinct.
fn sf_loss(a: Option<&[i32]>, b: Option<&[i32]>) -> i64 {
    if a == b {
        return 0;
    }
    let x = a.unwrap_or_default();
    let y = b.unwrap_or_default();
    let d = x.len().abs_diff(y.len()) + x.iter().zip(y).take(256).filter(|(m, n)| m != n).count();
    96 + 3 * d.min(512) as i64 + 16 * (a.is_none() || b.is_none()) as i64
}
fn sf_path_of(x: &Input, p: &[i32]) -> String {
    String::from_utf8(sf_bytes(&sf_eval(x, p))).unwrap_or_default()
}
fn sf_add_unique(v: &mut Vec<SfCode>, c: SfCode) {
    if !v.contains(&c) {
        v.push(c)
    }
}
fn sf_unique(v: &mut SfCode, c: i32) {
    if !v.contains(&c) {
        v.push(c)
    }
}

struct SfChoice {
    p: SfCode,
    cost: i64,
    loss: Vec<i64>,
    shape: SfCode,
}
struct SfTest {
    p: SfCode,
    yes: Vec<bool>,
    cost: i64,
}
struct SfField<'a> {
    pairs: &'a [SfPair],
    port: i32,
    path: SfCode,
    truth: Vec<Option<SfCode>>,
    before: Vec<Option<SfCode>>,
    pool: Vec<SfChoice>,
    seen: BTreeSet<SfCode>,
}
impl<'a> SfField<'a> {
    fn new(pairs: &'a [SfPair], port: i32, path: SfCode) -> Self {
        let mut before = Vec::new();
        let mut truth = Vec::new();
        for (x, y) in pairs {
            let t = match port {
                0 => Some(vec![y.exit_code]),
                1 => Some(sf_nums(&y.stdout)),
                2 => Some(sf_nums(&y.stderr)),
                _ => {
                    let k = sf_path_of(x, &path);
                    before.push(x.files.get(&k).map(|v| sf_nums(v)));
                    y.files.get(&k).map(|v| sf_nums(v))
                }
            };
            truth.push(t);
        }
        Self { pairs, port, path, truth, before, pool: Vec::new(), seen: BTreeSet::new() }
    }
    fn add(&mut self, p: SfCode, shape: SfCode) {
        if p.len() > 24576 || !self.seen.insert(p.clone()) {
            return;
        }
        let mut loss = Vec::new();
        let mut hit = false;
        for (i, (x, _)) in self.pairs.iter().enumerate() {
            let t = self.truth[i].as_deref();
            let err = if p == [-2] {
                sf_loss(self.before[i].as_deref(), t)
            } else if p == [-1] {
                sf_loss(None, t)
            } else {
                let mut a = sf_eval(x, &p);
                if self.port != 0 {
                    for v in &mut a {
                        *v &= 255
                    }
                } else {
                    a = vec![sf_at(&a, 0)]
                }
                sf_loss(Some(&a), t)
            };
            if err == 0 {
                hit = true
            }
            loss.push(err)
        }
        if hit || self.pool.is_empty() || p == [-1] {
            // A variable integer readout can interpolate a small status alphabet
            // by chance. Pay for selecting it over a branch on a shared condition.
            let numeric = self.port == 0 && !(p.len() == 3 && p[0] == 3);
            let cost = sf_fee(&p) + if numeric { 28 } else { 0 };
            self.pool.push(SfChoice { p, cost, loss, shape })
        }
    }
    fn best(&self, ids: &[usize]) -> (i64, usize, usize) {
        let mut best = (i64::MAX, 0);
        let mut next = (i64::MAX, 0);
        for (j, c) in self.pool.iter().enumerate() {
            let mut s = c.cost;
            for &i in ids {
                s += c.loss[i];
                if s >= next.0 {
                    break;
                }
            }
            if s < best.0 {
                next = best;
                best = (s, j)
            } else if s < next.0 {
                next = (s, j)
            }
        }
        (best.0, best.1, if next.0 <= best.0 + 42 { next.1 } else { best.1 })
    }
    fn cheap(&mut self, src: &[SfCode]) {
        if self.port == 3 {
            self.add(vec![-2], vec![]);
            self.add(vec![-1], vec![])
        }
        self.add(if self.port == 0 { sf_k(0) } else { sf_lit(&[]) }, vec![]);
        let mut freq: BTreeMap<SfCode, usize> = BTreeMap::new();
        for t in self.truth.iter().flatten() {
            if t.len() <= 4096 {
                *freq.entry(t.clone()).or_default() += 1
            }
        }
        let mut top: Vec<_> = freq.into_iter().map(|(a, n)| (n, a)).collect();
        top.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.len().cmp(&b.1.len())));
        for (_, lit) in top.into_iter().take(20) {
            self.add(sf_lit(&lit), vec![])
        }
        if self.truth.iter().all(|v| *v == self.truth[0])
            && (self.port == 0 || self.truth[0].as_ref().map_or(true, |v| v.is_empty()))
        {
            return;
        }
        for s in src {
            self.add(s.clone(), vec![]);
            if s.len() < 8 {
                for op in [8, 10, 11] {
                    self.add(sf_cat(s, &[op]), vec![])
                }
                if self.port != 0 {
                    self.add(sf_cat(s, &[10, 9]), vec![])
                }
            }
        }
    }
    fn write(&self, guard: &SfGuard, j: usize, out: &mut SfCode) {
        let c = &self.pool[j].p;
        if c == &[-2]
            || (self.port == 0 && c == &sf_k(0))
            || (self.port == 1 || self.port == 2) && c == &[3, 0]
        {
            return;
        }
        out.extend([self.port, self.path.len() as i32]);
        out.extend(&self.path);
        out.push(guard.len() as i32);
        for (p, b) in guard {
            out.push(p.len() as i32 * if *b { 1 } else { -1 });
            out.extend(p)
        }
        out.push(c.len() as i32);
        out.extend(c)
    }
    fn grow(
        &self,
        ids: &[usize],
        tests: &[SfTest],
        guard: &mut SfGuard,
        plan: &mut SfCode,
        alt: &mut SfCode,
        learned: &mut Vec<SfCode>,
    ) {
        let (score, winner, second) = self.best(ids);
        let mut split = None;
        let mut low = score;
        if ids.len() > 1 && guard.len() < 5 && (score > self.pool[winner].cost || self.port == 0) {
            for t in tests {
                if t.cost + 10 >= low {
                    continue;
                }
                let (l, r): (Vec<_>, Vec<_>) = ids.iter().copied().partition(|&i| t.yes[i]);
                if l.is_empty() || r.is_empty() {
                    continue;
                }
                let a = self.best(&l).0;
                if a + t.cost + 10 >= low {
                    continue;
                }
                let z = a + self.best(&r).0 + t.cost + 10;
                if z < low {
                    low = z;
                    split = Some((t, l, r))
                }
            }
        }
        if let Some((t, l, r)) = split {
            for (b, part) in [(true, l), (false, r)] {
                guard.push((t.p.clone(), b));
                self.grow(&part, tests, guard, plan, alt, learned);
                guard.pop();
            }
        } else {
            self.write(guard, winner, plan);
            self.write(guard, second, alt);
            let w = &self.pool[winner];
            if !w.shape.is_empty() && ids.len() >= 2 && score == w.cost {
                learned.push(w.shape.clone())
            }
        }
    }
}
fn sf_sources(pairs: &[SfPair]) -> (Vec<SfCode>, Vec<SfCode>) {
    let argc = pairs.iter().map(|v| v.0.argv.len()).max().unwrap_or(1).min(10);
    let nf = pairs.iter().map(|v| v.0.files.len()).max().unwrap_or(0).min(4);
    let mut src = vec![vec![0]];
    let mut keys = Vec::new();
    for i in 1..argc {
        keys.push(vec![1, i as i32]);
        src.push(vec![1, i as i32])
    }
    if argc > 2 {
        keys.push(vec![1, -1]);
        src.push(vec![1, -1])
    }
    for i in 0..nf {
        keys.push(vec![2, i as i32]);
        src.push(vec![2, i as i32])
    }
    let mut paths = BTreeMap::new();
    for (x, y) in pairs {
        for k in x.files.keys().chain(y.files.keys()) {
            if k.len() <= 256 {
                *paths.entry(k.clone()).or_insert(0usize) += 1
            }
        }
    }
    let mut ranked: Vec<_> = paths.into_iter().map(|(k, n)| (n, k)).collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, k) in ranked.into_iter().take(12) {
        keys.push(sf_lit(&sf_nums(k.as_bytes())))
    }
    for k in &keys {
        if pairs.iter().any(|(x, _)| x.files.contains_key(&sf_path_of(x, k))) {
            src.push(sf_cat(k, &[4]))
        }
    }
    src.extend([vec![6], vec![7]]);
    (src, keys)
}
fn sf_tests(pairs: &[SfPair], keys: &[SfCode]) -> Vec<SfTest> {
    let mut unique: BTreeMap<Vec<bool>, SfTest> = BTreeMap::new();
    let mut push = |p: SfCode| {
        let yes: Vec<_> = pairs.iter().map(|(x, _)| sf_at(&sf_eval(x, &p), 0) != 0).collect();
        if yes.iter().all(|&v| v == yes[0]) {
            return;
        }
        let key: Vec<_> = yes.iter().map(|&b| b == yes[0]).collect();
        let cost = sf_fee(&p);
        if unique.get(&key).map_or(true, |t| t.cost > cost) {
            unique.insert(key, SfTest { p, yes, cost });
        }
    };
    let mut counts = vec![vec![6], vec![7], vec![0, 10]];
    for (l, r) in [(0, 1), (-1, SF_END)] {
        let mut vals = BTreeMap::new();
        for (x, _) in pairs {
            if let Some(&c) = if l == 0 { x.stdin.first() } else { x.stdin.last() } {
                *vals.entry(c).or_insert(0) += 1;
            }
        }
        for (v, hits) in vals.into_iter().filter(|(_, n)| *n >= 2).take(6) {
            if hits < pairs.len() {
                push(sf_bin(&[0, 12, l, r], &sf_k(v as i32), &[22]))
            }
        }
    }
    for key in keys {
        push(sf_cat(key, &[5]));
        if key[0] == 1 {
            let mut vals = BTreeMap::new();
            for (x, _) in pairs {
                let v = sf_eval(x, key);
                if v.len() <= 64 {
                    *vals.entry(v).or_insert(0usize) += 1
                }
            }
            let mut vs: Vec<_> = vals.into_iter().map(|(v, n)| (n, v)).collect();
            vs.sort_by(|a, b| b.0.cmp(&a.0));
            for (_, v) in vs.into_iter().take(12) {
                push(sf_bin(key, &sf_lit(&v), &[22]))
            }
            counts.push(sf_cat(key, &[10]));
            if key[1] > 1 {
                push(sf_bin(&[1, 1], key, &[22]))
            }
        }
        if key[0] != 2 && pairs.iter().any(|(x, _)| x.files.contains_key(&sf_path_of(x, key))) {
            counts.push(sf_cat(key, &[4, 10]));
        }
    }
    for c in counts {
        push(c.clone());
        let mut ns = BTreeSet::new();
        for (x, _) in pairs {
            ns.insert(sf_at(&sf_eval(x, &c), 0));
        }
        if ns.len() > 1 {
            for k in ns.into_iter().take(6) {
                for f in [10, 13] {
                    push(sf_bin(&c, &sf_k(k), &[15, f]))
                }
            }
        }
    }
    let mut out: Vec<_> = unique.into_values().collect();
    out.sort_by_key(|v| v.cost);
    out.truncate(96);
    out
}
fn sf_paths(pairs: &[SfPair], keys: &[SfCode]) -> Vec<SfCode> {
    let mut changes = BTreeSet::new();
    let mut candidates = keys.to_vec();
    for (i, (x, y)) in pairs.iter().enumerate() {
        for k in x.files.keys().chain(y.files.keys()) {
            if x.files.get(k) == y.files.get(k) || !changes.insert((i, k.as_str())) {
                continue;
            }
            if candidates.len() < 128 {
                sf_add_unique(&mut candidates, sf_lit(&sf_nums(k.as_bytes())))
            }
            for s in keys.iter().filter(|s| s[0] != 3) {
                if candidates.len() >= 128 {
                    break;
                }
                let v = sf_path_of(x, s);
                if v.is_empty() || v == *k {
                    continue;
                }
                if let Some((l, r)) = k.split_once(&v) {
                    let mut p = s.clone();
                    if !l.is_empty() {
                        p = sf_append(&sf_lit(&sf_nums(l.as_bytes())), &p)
                    }
                    if !r.is_empty() {
                        p = sf_append(&p, &sf_lit(&sf_nums(r.as_bytes())))
                    }
                    sf_add_unique(&mut candidates, p)
                }
            }
        }
    }
    let mut chosen = Vec::new();
    while !changes.is_empty() && chosen.len() < 12 {
        let mut best = 0;
        let mut pick = Vec::new();
        for p in &candidates {
            let hits = changes.iter().filter(|&&(i, k)| sf_path_of(&pairs[i].0, p) == k).count();
            let merit = hits as i64 * 10000 / (10 + sf_fee(p));
            if merit > best {
                best = merit;
                pick = p.clone()
            }
        }
        if best == 0 {
            break;
        }
        changes.retain(|&(i, k)| sf_path_of(&pairs[i].0, &pick) != k);
        chosen.push(pick)
    }
    chosen
}

// Each row of a term is the value of one expression on one observation.
// A view is a possible inverse of a short output context.
struct SfTerm {
    p: SfCode,
    a: Vec<SfCode>,
}
struct SfView {
    left: SfCode,
    right: SfCode,
    y: Vec<SfCode>,
    bytes: bool,
}
impl SfView {
    fn wrap(&self, c: &[i32]) -> SfCode {
        sf_cat(&sf_append(&self.left, c), &self.right)
    }
    fn same(&self, n: i32, t: i32) -> bool {
        if self.bytes {
            n & 255 == t
        } else {
            n == t
        }
    }
    fn matches(&self, a: &[i32], i: usize) -> bool {
        let y = &self.y[i];
        a.len() == y.len() && a.iter().zip(y).all(|(&v, &t)| self.same(v, t))
    }
    fn aligned(&self, t: &SfTerm) -> bool {
        t.a.iter().zip(&self.y).all(|(a, b)| a.len() == b.len())
    }
}
fn sf_vary(v: &[SfCode]) -> bool {
    v.iter().skip(1).any(|a| a != &v[0])
}
fn sf_terms(xs: &[&Input], src: &[SfCode]) -> Vec<SfTerm> {
    let mut ts: Vec<SfTerm> = Vec::new();
    let mut queue = src.to_vec();
    let mut j = 0;
    while j < queue.len() && ts.len() < 38 {
        let p = queue[j].clone();
        j += 1;
        let mut a = Vec::new();
        for x in xs {
            let v = sf_eval(x, &p);
            if v.len() > 8192 {
                break;
            }
            a.push(v)
        }
        if a.len() != xs.len() || a.iter().all(Vec::is_empty) || ts.iter().any(|s| s.a == a) {
            continue;
        }
        if j <= src.len() && p != [6] && p != [7] {
            queue.push(sf_cat(&p, &[10]));
            if a.iter().any(|t| t.iter().any(|v| (48..=57).contains(v))) {
                queue.push(sf_cat(&p, &[8]));
                let mut ds = BTreeSet::new();
                for t in &a {
                    for &v in t {
                        if !(48..=57).contains(&v) && v != 45 {
                            ds.insert(v);
                        }
                    }
                }
                if ds.len() <= 3 {
                    for d in ds {
                        queue.push(sf_cat(&p, &[24, d]))
                    }
                }
            }
            if a[0].len() > 1 {
                let n = a[0].len() - 1;
                if a.iter().all(|v| v.last() == a[0].last()) {
                    queue.push(sf_cat(&p, &[12, 0, -1]))
                }
                if a.iter().all(|v| v.first() == a[0].first()) {
                    queue.push(sf_cat(&p, &[12, 1, SF_END]))
                }
                if a[0][..n].contains(&a[0][n]) && n > 2 {
                    queue.push(sf_cat(&p, &[29, a[0][n]]))
                }
            }
        }
        ts.push(SfTerm { p, a })
    }
    ts.sort_by_key(|s| (!sf_vary(&s.a), sf_fee(&s.p)));
    ts
}
fn sf_views(y: Vec<SfCode>, bytes: bool) -> Vec<SfView> {
    let mut vs = vec![SfView { left: vec![], right: vec![], y: y.clone(), bytes }];
    if !bytes {
        return vs;
    }
    let m = y.iter().map(Vec::len).min().unwrap_or(0).min(64);
    let l = (0..m).take_while(|&i| y.iter().all(|v| v[i] == y[0][i])).count();
    let r = (1..=m).take_while(|&i| y.iter().all(|v| v[v.len() - i] == y[0][y[0].len() - i])).count();
    for (a, b) in [(0, r), (l, 0), (l, r), (0, 1)] {
        if a + b == 0 || a + b > m || b > r {
            continue;
        }
        let left = if a == 0 { vec![] } else { sf_lit(&y[0][..a]) };
        let right = if b == 0 { vec![] } else { sf_cat(&sf_lit(&y[0][y[0].len() - b..]), &[13]) };
        if vs.iter().any(|v| v.left == left && v.right == right) {
            continue;
        }
        vs.push(SfView {
            left,
            right,
            y: y.iter().map(|v| v[a..v.len() - b].to_vec()).collect(),
            bytes: true,
        });
    }
    let n = vs.len();
    for i in 0..n {
        let mut ds = BTreeSet::new();
        for a in &vs[i].y {
            for &v in a {
                if !(48..=57).contains(&v) && v != 45 {
                    ds.insert(v);
                }
            }
        }
        if ds.len() > 1 {
            continue;
        }
        let d = ds.first().copied().unwrap_or(32);
        let ys: Vec<_> = vs[i]
            .y
            .iter()
            .map(|a| a.split(|v| *v == d).filter(|s| !s.is_empty()).map(sf_number).collect::<SfCode>())
            .collect();
        if !ys.iter().zip(&vs[i].y).all(|(a, b)| {
            a.iter().map(i32::to_string).collect::<Vec<_>>().join(&(d as u8 as char).to_string()).as_bytes()
                == sf_bytes(b)
        }) {
            continue;
        }
        if !vs[i].left.is_empty() {
            continue;
        }
        vs.push(SfView { left: vec![], right: sf_cat(&[25, d], &vs[i].right), y: ys, bytes: false });
    }
    vs
}
fn sf_weave(v: &SfView, ts: &[SfTerm], pos: &[usize], depth: usize, tries: &mut i32) -> Option<SfCode> {
    *tries -= 1;
    if *tries < 0 {
        return None;
    }
    if pos.iter().zip(&v.y).all(|(&n, y)| n == y.len()) {
        return Some(vec![]);
    }
    if depth == 0 {
        return None;
    }
    let mut ok = Vec::new();
    for s in ts {
        if s.a
            .iter()
            .zip(pos)
            .zip(&v.y)
            .all(|((a, &n), y)| n + a.len() <= y.len() && a.iter().zip(&y[n..]).all(|(&u, &t)| v.same(u, t)))
        {
            ok.push(s)
        }
    }
    ok.sort_by_key(|s| sf_fee(&s.p) - s.a.iter().map(|a| a.len() as i64).sum::<i64>() * 4);
    for s in ok.into_iter().take(6) {
        let next: Vec<_> = pos.iter().zip(&s.a).map(|(i, a)| i + a.len()).collect();
        if let Some(t) = sf_weave(v, ts, &next, depth - 1, tries) {
            return Some(sf_append(&s.p, &t));
        }
    }
    let mut lit = Vec::new();
    for n in 0..96 {
        if let Some(&k) = v.y[0].get(pos[0] + n) {
            if pos.iter().zip(&v.y).all(|(&i, y)| y.get(i + n) == Some(&k)) {
                lit.push(k);
                continue;
            }
        }
        break;
    }
    while !lit.is_empty() {
        let next: Vec<_> = pos.iter().map(|i| i + lit.len()).collect();
        if let Some(t) = sf_weave(v, ts, &next, depth - 1, tries) {
            return Some(sf_append(&sf_lit(&lit), &t));
        }
        lit.pop();
        if *tries < 0 {
            break;
        }
    }
    None
}
fn sf_lifts(s: &SfTerm, v: &SfView) -> SfCode {
    let mut ks = vec![0, 1, 2, 3, 4, 5, 7, 8, 9, 10, 16, 32, 64, 128, 255, 256, -1];
    for (a, b) in s.a.iter().zip(&v.y).take(3) {
        for (&x, &y) in a.iter().zip(b).take(4) {
            for k in [
                x,
                y,
                x ^ y,
                x.wrapping_sub(y),
                y.wrapping_sub(x),
                x.wrapping_add(y),
                sf_fun(3, y, x),
                sf_fun(3, x, y),
            ] {
                sf_unique(&mut ks, k)
            }
        }
    }
    ks.truncate(56);
    ks
}
fn sf_simple(s: &SfTerm, v: &SfView, work: &mut i64) -> Option<SfCode> {
    let ok = |op: &[i32]| -> bool {
        s.a.iter().enumerate().all(|(i, a)| {
            let n = a.len();
            let y = &v.y[i];
            match op[0] {
                11 => n == y.len() && a.iter().rev().zip(y).all(|(&x, &b)| v.same(x, b)),
                12 => {
                    let l = sf_index(op[1], n).min(n);
                    let r = sf_index(op[2], n).min(n);
                    v.matches(&a[l.min(r)..r], i)
                }
                30 => {
                    n == y.len()
                        && y.iter()
                            .enumerate()
                            .all(|(j, &t)| v.same(a[(j as i32 + op[1]).rem_euclid(n as i32) as usize], t))
                }
                31 => {
                    n == y.len()
                        && a.iter()
                            .zip(y)
                            .enumerate()
                            .all(|(j, (&x, &t))| v.same(sf_fun(op[1], x, j as i32), t))
                }
                15 => n == y.len() && a.iter().zip(y).all(|(&x, &t)| v.same(sf_fun(op[1], x, op[2]), t)),
                17 => {
                    n == y.len()
                        && y.iter().enumerate().all(|(j, &t)| {
                            v.same(
                                sf_fun(
                                    op[3],
                                    a[j],
                                    a.get((j as i32 + op[1]) as usize).copied().unwrap_or(op[2]),
                                ),
                                t,
                            )
                        })
                }
                23 => {
                    let part = if op[2] >= 0 {
                        a.split(|&u| u == op[1]).nth(op[2] as usize)
                    } else {
                        a.rsplit(|&u| u == op[1]).next()
                    };
                    v.matches(part.unwrap_or_default(), i)
                }
                _ => false,
            }
        })
    };
    if v.aligned(s) {
        if ok(&[11]) {
            return Some(vec![11]);
        }
        for f in 0..=20 {
            if ok(&[31, f]) {
                return Some(vec![31, f]);
            }
        }
        let ks = sf_lifts(s, v);
        *work -= ks.len() as i64 * 21;
        for k in ks {
            for f in 0..=20 {
                if ok(&[15, f, k]) {
                    return Some(vec![3, 1, k, 15, f]);
                }
            }
        }
        for d in [-1, 1, -2, 2, -3, 3, -4, 4, -8, 8] {
            if ok(&[30, d]) {
                return Some(vec![30, d]);
            }
            for k in [0, 1, 255] {
                for f in [0, 1, 5, 2, 6, 7, 8, 9, 18, 19, 21] {
                    if ok(&[17, d, k, f]) {
                        return Some(vec![19, 17, d, k, 14, f]);
                    }
                }
            }
        }
    }
    let a = &s.a[0];
    let b = &v.y[0];
    if b.len() <= a.len() {
        let starts: Vec<_> = if b.is_empty() {
            vec![0]
        } else {
            a.windows(b.len()).enumerate().filter(|(_, q)| *q == b).take(8).map(|(i, _)| i).collect()
        };
        for start in starts {
            let end = start + b.len();
            for i in [start as i32, start as i32 - a.len() as i32] {
                for j in [if end == a.len() { SF_END } else { end as i32 - a.len() as i32 }, end as i32] {
                    if ok(&[12, i, j]) {
                        return Some(vec![12, i, j]);
                    }
                }
            }
        }
        let mut ds = BTreeSet::new();
        for &d in a.iter().take(64) {
            if !ds.insert(d) {
                continue;
            }
            if s.a
                .iter()
                .enumerate()
                .all(|(i, a)| v.matches(&a.iter().copied().filter(|&u| u != d).collect::<Vec<_>>(), i))
            {
                return Some(vec![26, d]);
            }
            for j in [0, 1, -1, 2, 3] {
                if ok(&[23, d, j]) {
                    return Some(vec![23, d, j]);
                }
            }
        }
    }
    None
}
fn sf_two(s: &SfTerm, b: &SfTerm, v: &SfView) -> Option<SfCode> {
    if s.a.iter().zip(&b.a).enumerate().all(|(i, (a, b))| {
        let c: Vec<_> = a.iter().zip(b).filter_map(|(&u, &k)| if k != 0 { Some(u) } else { None }).collect();
        v.matches(&c, i)
    }) {
        return Some(sf_bin(&s.p, &b.p, &[18]));
    }
    for how in [14, 15, 16] {
        if !s.a.iter().zip(&b.a).zip(&v.y).all(|((a, c), y)| {
            if how == 14 {
                a.len().min(c.len()) == y.len()
            } else {
                c.len() == 1 && a.len() == y.len()
            }
        }) {
            continue;
        }
        for f in 0..=20 {
            if s.a.iter().zip(&b.a).zip(&v.y).all(|((a, c), y)| {
                y.iter().enumerate().all(|(i, &z)| {
                    let u = a[i];
                    let t = if how == 14 { c[i] } else { c[0] };
                    v.same(if how == 16 { sf_fun(f, t, u) } else { sf_fun(f, u, t) }, z)
                })
            }) {
                return Some(sf_bin(&s.p, &b.p, &[how, f]));
            }
        }
    }
    if s.a
        .iter()
        .zip(&b.a)
        .enumerate()
        .all(|(i, (a, c))| v.matches(&a[..a.len().min(sf_at(c, 0).max(0) as usize)], i))
    {
        return Some(sf_bin(&s.p, &b.p, &[27]));
    }
    if b.a.iter().zip(&v.y).all(|(a, y)| a.len() == y.len())
        && s.a
            .iter()
            .zip(&b.a)
            .zip(&v.y)
            .all(|((a, c), y)| y.iter().zip(c).all(|(&t, &i)| v.same(sf_at(a, i as usize), t)))
    {
        return Some(sf_bin(&s.p, &b.p, &[28]));
    }
    None
}

struct SfHint {
    dir: i32,
    reach: usize,
    stretch: bool,
}
struct SfEngine<'a> {
    fuel: i64,
    hint: &'a SfHint,
    prior: &'a [SfCode],
}
fn sf_dirs(h: &SfHint) -> [i32; 2] {
    if h.dir < 0 {
        [1, 0]
    } else {
        [0, 1]
    }
}
// Search short register programs by connecting the gates to one another,
// the input tapes, and the state. A register can control more than one
// output, for example both a remainder and the next state.
fn sf_scan(s: &SfTerm, b: Option<&SfTerm>, v: &SfView, e: &mut SfEngine) -> Option<SfCode> {
    let mut equal = true;
    let mut plus = true;
    let mut scalar = true;
    for (i, (a, y)) in s.a.iter().zip(&v.y).enumerate() {
        let n = b.map_or(a.len(), |q| a.len().min(q.a[i].len()));
        equal &= n == y.len();
        plus &= n <= y.len() && y.len() <= n + 1;
        scalar &= y.len() == 1;
    }
    let base = if let Some(t) = b { sf_cat(&s.p, &t.p) } else { s.p.clone() };
    let charge = 2 + s.a[0].len() as i64 / 4;
    let mut attempt = |seed, w: [i32; 15]| {
        if e.fuel <= 0 {
            return None;
        }
        e.fuel -= charge;
        for (i, a) in s.a.iter().enumerate() {
            let aux = b.map(|t| t.a[i].as_slice());
            if !v.matches(&sf_fold(a, aux, &w, seed), i) {
                return None;
            }
        }
        Some(sf_bin(&base, &[20, seed, b.is_some() as i32], &w))
    };
    let mut params = vec![2, 10, 16, 256, 3, 4, 5, 7, 8, 9, 32, 64, 100, 128, 255, 0, 1];
    for q in [&s.a, &v.y] {
        if let Some(&k) = q.iter().flatten().max() {
            sf_unique(&mut params, k.saturating_add(1));
        }
        for &k in q.iter().flatten().take(16) {
            sf_unique(&mut params, k)
        }
    }
    for d in sf_dirs(e.hint) {
        if b.is_none() {
            if equal || scalar {
                let mut seeds = vec![0, 1, 255, -1];
                for (a, y) in s.a.iter().zip(&v.y) {
                    if a.is_empty() || y.is_empty() {
                        continue;
                    }
                    let j = if d == 0 { 0 } else { a.len() - 1 };
                    let z = if d == 0 { y[0] } else { y[y.len() - 1] };
                    for k in [z, z ^ a[j], z.wrapping_sub(a[j]), a[j].wrapping_sub(z)] {
                        sf_unique(&mut seeds, k)
                    }
                    break;
                }
                for seed in seeds {
                    for f in [0, 5, 1, 18, 2, 8, 9, 6, 7, 19, 3, 4] {
                        for (next, emit, count, tail) in
                            [(7, 7, 5, 0), (7, 2, 5, 0), (0, 7, 5, 0), (7, 7, 6, 1)]
                        {
                            if count == 6 && !scalar || count == 5 && !equal {
                                continue;
                            }
                            let w = [d, 0, f, 2, 0, 22, 6, 6, 22, 6, 6, next, emit, count, tail];
                            if let Some(p) = attempt(seed, w) {
                                return Some(p);
                            }
                        }
                    }
                }
            }
            if !equal {
                for seed in [-1, 256, 0] {
                    for f in 10..=15 {
                        let w = [d, 0, f, 0, 2, 22, 6, 6, 22, 6, 6, 0, 0, 7, 0];
                        if let Some(p) = attempt(seed, w) {
                            return Some(p);
                        }
                    }
                }
                let mut cuts = params.clone();
                for &x in v.y.iter().flatten().take(64) {
                    sf_unique(&mut cuts, x.saturating_sub(1));
                    sf_unique(&mut cuts, x.saturating_add(1));
                }
                for &k in &cuts {
                    for f in 10..=15 {
                        for copies in [1, 2] {
                            let w =
                                [d, k, f, 0, 4, 0, 7, 7, 22, 6, 6, 0, 0, if copies == 1 { 7 } else { 8 }, 0];
                            if let Some(p) = attempt(0, w) {
                                return Some(p);
                            }
                        }
                    }
                    for (emit, count) in [(0, 4), (4, 0)] {
                        let w = [d, k, 22, 6, 6, 22, 6, 6, 22, 6, 6, 0, emit, count, 0];
                        if let Some(p) = attempt(0, w) {
                            return Some(p);
                        }
                    }
                }
            }
        } else if !equal {
            for f in 10..=15 {
                let w = [d, 0, f, 0, 1, 22, 6, 6, 22, 6, 6, 0, 0, 7, 0];
                if let Some(p) = attempt(0, w) {
                    return Some(p);
                }
            }
            let w = [d, 0, 22, 6, 6, 22, 6, 6, 22, 6, 6, 0, 0, 1, 0];
            if let Some(p) = attempt(0, w) {
                return Some(p);
            }
        }
        if !plus && !scalar {
            continue;
        }
        for &k in params.iter().take(24) {
            if k < 2 {
                continue;
            }
            for seed in [0, 1] {
                for f in [0, 1, 18, 5] {
                    if b.is_none() {
                        for (next, emit) in [(8, 9), (9, 8), (9, 9), (8, 8)] {
                            for tail in if equal { &[0][..] } else { &[2, 1][..] } {
                                let w = [d, k, f, 0, 2, 3, 7, 4, 4, 7, 4, next, emit, 5, *tail];
                                if let Some(p) = attempt(seed, w) {
                                    return Some(p);
                                }
                            }
                        }
                        for t in [2, 0, 1] {
                            let w = [
                                d,
                                k,
                                t,
                                2,
                                4,
                                f,
                                7,
                                0,
                                22,
                                6,
                                6,
                                8,
                                8,
                                if scalar { 6 } else { 5 },
                                scalar as i32,
                            ];
                            if let Some(p) = attempt(seed, w) {
                                return Some(p);
                            }
                        }
                    } else {
                        for h in [4, 3] {
                            let w = [d, k, f, 0, 1, 0, 7, 2, h, 8, 4, 9, 9, 5, 0];
                            if let Some(p) = attempt(seed, w) {
                                return Some(p);
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

// A stored circuit has holes for source expressions, optional auxiliary
// expression, and readout bias. Solve the bias from one sample. Check
// sparse connections by teacher forcing, then unroll the closed loop.
fn sf_fit_net(
    s: &SfTerm,
    b: Option<&SfTerm>,
    v: &SfView,
    e: &mut SfEngine,
    warm: bool,
) -> Option<(SfCode, SfCode)> {
    if SF_FREEZE
        || !v.aligned(s)
        || v.y.iter().map(Vec::len).sum::<usize>() < 5
        || b.is_some_and(|q| !v.aligned(q))
    {
        return None;
    }
    let q = if v.bytes { 256 } else { 0 };
    for d in sf_dirs(e.hint) {
        let mut train = Vec::new();
        for (i, a) in s.a.iter().enumerate() {
            let mut last = 0;
            let mut prev = 0;
            for j in 0..a.len().min(24) {
                let k = if d == 0 { j } else { a.len() - 1 - j };
                let y = v.y[i][k];
                train.push(([a[k], last, prev, b.map_or(0, |t| t.a[i][k]), j as i32], y));
                last = y;
                prev = a[k];
            }
            if train.len() >= 48 {
                break;
            }
        }
        let mut fit = |mut w: [i32; 16]| {
            e.fuel -= 1;
            w[12] = 0;
            w[13] = d;
            w[14] = 0;
            w[15] = q;
            let bias = train[0].1.wrapping_sub(sf_unit(&w, train[0].0));
            w[12] = if q == 0 { bias } else { bias as i8 as i32 };
            for &(u, z) in train.iter().skip(1) {
                if !v.same(sf_unit(&w, u), z) {
                    return None;
                }
            }
            for (i, a) in s.a.iter().enumerate() {
                if !v.matches(&sf_net(a, b.map(|t| t.a[i].as_slice()), &w), i) {
                    return None;
                }
            }
            let mut c = s.p.clone();
            if let Some(t) = b {
                c.extend(&t.p)
            }
            c.extend([21, b.is_some() as i32]);
            c.extend(w);
            w[12] = 0;
            Some((c, w.to_vec()))
        };
        if warm {
            for stencil in e.prior {
                if stencil.len() != 16
                    || stencil[13] != d
                    || (stencil[3] != 0 || stencil[9] != 0) != b.is_some()
                {
                    continue;
                }
                let mut w = [0; 16];
                w.copy_from_slice(stencil);
                if let Some(p) = fit(w) {
                    return Some(p);
                }
                for delta in [-1, 1, -2, 2] {
                    w[5] = stencil[5].wrapping_add(delta);
                    if let Some(p) = fit(w) {
                        return Some(p);
                    }
                }
            }
            continue;
        }
        let wires: &[usize] = if b.is_some() { &[3] } else { &[1, 2, 4] };
        for &i in wires {
            for u in -5..=5 {
                for a in -5..=5 {
                    let mut w = [0; 16];
                    w[6] = u;
                    w[6 + i] = a;
                    if let Some(p) = fit(w) {
                        return Some(p);
                    }
                }
            }
        }
        let mut thresholds =
            vec![0, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5, 6, -6, 7, -7, 8, -8, -16, -32, -64, -128];
        for &(x, _) in train.iter().take(10) {
            sf_unique(&mut thresholds, x[0].wrapping_neg());
        }
        for &i in wires {
            for &bias in &thresholds {
                for (a, r) in [(1, -1), (-1, 1), (1, 1), (-1, -1), (1, 0), (-1, 0), (2, -1), (-1, 2)] {
                    if r == 0 && i != 1 {
                        continue;
                    }
                    for (u, z) in [(1, 0), (0, 0), (0, 1), (1, 1), (-1, 0), (1, -1), (2, 0)] {
                        for h in [1, -1, 2, -2, 3, -3] {
                            let mut w = [0; 16];
                            w[0] = a;
                            w[i] = r;
                            w[5] = bias;
                            w[6] = u;
                            w[6 + i] = z;
                            w[11] = h;
                            if let Some(p) = fit(w) {
                                return Some(p);
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

// Compose output and input translations around a cell. Candidate origins
// come from observed ranges. A singleton second operand can instead
// initialize the state, a different operation from zipping.
fn sf_origin(s: &SfTerm, v: &SfView, e: &mut SfEngine) -> Option<SfCode> {
    if !s.a.iter().zip(&v.y).all(|(a, y)| a.len() <= y.len() && y.len() <= a.len() + 1) {
        return None;
    }
    let low = s.a.iter().chain(&v.y).flatten().copied().min()?;
    let high = s.a.iter().chain(&v.y).flatten().copied().max()?;
    if low <= 0 || high.saturating_sub(low) > 96 {
        return None;
    }
    let mut origins = vec![low];
    for width in [2, 4, 8, 16, 32] {
        sf_unique(&mut origins, low / width * width)
    }
    for base in origins.into_iter().filter(|&v| v > 0) {
        if e.fuel <= 0 {
            break;
        }
        let t = SfTerm {
            p: sf_bin(&s.p, &sf_k(base), &[15, 1]),
            a: s.a.iter().map(|a| a.iter().map(|&x| x - base).collect()).collect(),
        };
        let goal = SfView {
            left: vec![],
            right: vec![],
            bytes: false,
            y: v.y.iter().map(|a| a.iter().map(|&x| x - base).collect()).collect(),
        };
        if let Some(p) = sf_scan(&t, None, &goal, e) {
            return Some(sf_bin(&p, &sf_k(base), &[15, 0]));
        }
    }
    None
}
fn sf_seeded(s: &SfTerm, b: &SfTerm, v: &SfView, h: &SfHint) -> Option<SfCode> {
    if !b.a.iter().all(|t| t.len() == 1) || !v.aligned(s) {
        return None;
    }
    for dir in sf_dirs(h) {
        for f in [0, 1, 5, 18, 2, 6, 7, 8, 9] {
            for (next, emit) in [(7, 7), (0, 7), (7, 2)] {
                let w = [dir, 0, f, 2, 0, 22, 6, 6, 22, 6, 6, next, emit, 5, 0];
                if s.a
                    .iter()
                    .zip(&b.a)
                    .enumerate()
                    .all(|(i, (x, y))| v.matches(&sf_fold(x, None, &w, y[0]), i))
                {
                    return Some([s.p.as_slice(), &b.p, &[20, 0, 2], &w].concat());
                }
            }
        }
    }
    None
}
fn sf_affine(s: &SfTerm, v: &SfView, e: &mut SfEngine) -> Option<SfCode> {
    if !v.aligned(s) {
        return None;
    }
    let first = s.a.iter().flatten().next().copied()?;
    let label = v.y.iter().flatten().next().copied()?;
    // Directly solve the outer constant of two successive maps.
    for f in [2, 5, 4, 3, 6, 7, 16, 17, 20] {
        for k in sf_lifts(s, v) {
            e.fuel -= 2;
            let u = sf_fun(f, first, k);
            for (g, z) in [(0, label.wrapping_sub(u)), (5, label ^ u)] {
                if s.a
                    .iter()
                    .flatten()
                    .zip(v.y.iter().flatten())
                    .all(|(&x, &y)| v.same(sf_fun(g, sf_fun(f, x, k), z), y))
                {
                    return Some(sf_cat(&s.p, &[3, 1, k, 15, f, 3, 1, z, 15, g]));
                }
            }
        }
    }
    None
}
fn sf_hit(v: &SfView, p: SfCode) -> Option<(SfCode, SfCode)> {
    Some((v.wrap(&p), vec![]))
}
fn sf_solve(ts: &[SfTerm], vs: &[SfView], e: &mut SfEngine) -> Option<(SfCode, SfCode)> {
    for v in vs {
        for s in ts {
            if s.a.iter().enumerate().all(|(i, a)| v.matches(a, i)) {
                return sf_hit(v, s.p.clone());
            }
        }
        if let Some(c) = sf_weave(v, ts, &vec![0; v.y.len()], 5, &mut 144) {
            if sf_fee(&c) < 140 {
                return sf_hit(v, c);
            }
        }
    }
    for v in vs {
        for s in ts {
            if e.fuel <= 0 {
                return None;
            }
            if let Some(op) = sf_simple(s, v, &mut e.fuel) {
                return sf_hit(v, sf_cat(&s.p, &op));
            }
        }
        for s in ts.iter().take(18) {
            for t in ts.iter().take(18) {
                if let Some(p) = sf_two(s, t, v) {
                    return sf_hit(v, p);
                }
            }
        }
    }
    let relevant: Vec<_> =
        ts.iter().filter(|s| sf_vary(&s.a) && s.a.iter().any(|a| a.len() > 1)).take(10).collect();
    if !e.prior.is_empty() {
        for v in vs {
            for &s in &relevant {
                for b in [None].into_iter().chain(relevant.iter().copied().filter(|t| t.p != s.p).map(Some)) {
                    if let Some((p, w)) = sf_fit_net(s, b, v, e, true) {
                        return Some((v.wrap(&p), w));
                    }
                }
            }
        }
    }
    for v in vs {
        for &s in &relevant {
            if e.fuel <= 0 {
                return None;
            }
            if let Some(p) = sf_affine(s, v, e) {
                return sf_hit(v, p);
            }
            for t in ts.iter().filter(|t| sf_vary(&t.a)) {
                if let Some(p) = sf_seeded(s, t, v, e.hint) {
                    return sf_hit(v, p);
                }
            }
            if let Some(p) = sf_scan(s, None, v, e) {
                return sf_hit(v, p);
            }
        }
    }
    for v in vs {
        for &s in &relevant {
            if e.fuel <= 0 {
                return None;
            }
            if let Some((p, w)) = sf_fit_net(s, None, v, e, false) {
                return Some((v.wrap(&p), w));
            }
        }
    }
    for v in vs {
        for &s in &relevant {
            if e.fuel <= 0 {
                return None;
            }
            if let Some(p) = sf_origin(s, v, e) {
                return sf_hit(v, p);
            }
            if e.hint.reach > 1 && v.aligned(s) {
                for f in [0, 5, 1, 18, 2] {
                    for d in [-1, 1] {
                        let t = SfTerm {
                            p: sf_cat(&s.p, &[19, 17, d, 0, 14, f]),
                            a: s.a
                                .iter()
                                .map(|a| {
                                    a.iter()
                                        .enumerate()
                                        .map(|(j, &x)| sf_fun(f, x, sf_at(a, (j as i32 + d) as usize)))
                                        .collect()
                                })
                                .collect(),
                        };
                        if let Some(p) = sf_scan(&t, None, v, e) {
                            return sf_hit(v, p);
                        }
                        if e.fuel <= 0 {
                            return None;
                        }
                    }
                }
            }
        }
    }
    for v in vs {
        for &s in relevant.iter().take(6) {
            for &t in relevant.iter().take(6) {
                if s.p == t.p {
                    continue;
                }
                if e.fuel <= 0 {
                    return None;
                }
                if let Some(p) = sf_scan(s, Some(t), v, e) {
                    return sf_hit(v, p);
                }
                if let Some((p, w)) = sf_fit_net(s, Some(t), v, e, false) {
                    return Some((v.wrap(&p), w));
                }
                for f in [0, 1, 5, 2] {
                    if e.fuel <= 0 {
                        return None;
                    }
                    let z = SfTerm {
                        p: sf_bin(&s.p, &t.p, &[14, f]),
                        a: s.a
                            .iter()
                            .zip(&t.a)
                            .map(|(a, b)| a.iter().zip(b).map(|(&x, &y)| sf_fun(f, x, y)).collect())
                            .collect(),
                    };
                    if let Some(p) = sf_scan(&z, None, v, e) {
                        return sf_hit(v, p);
                    }
                    if e.fuel <= 0 {
                        return None;
                    }
                }
            }
        }
    }
    None
}
fn sf_infer(field: &mut SfField, ids: &[usize], src: &[SfCode], e: &mut SfEngine) {
    if ids.len() < 2 || e.fuel <= 0 {
        return;
    }
    let (_, winner, _) = field.best(ids);
    if ids.iter().all(|&i| field.pool[winner].loss[i] == 0) {
        return;
    }
    let mut ix: Vec<_> =
        ids.iter().copied().filter(|&i| field.truth[i].as_ref().is_some_and(|t| t.len() <= 8192)).collect();
    if ix.len() < 2 {
        return;
    }
    ix.sort_by_key(|&i| {
        let n = field.truth[i].as_ref().unwrap().len();
        (n == 0, n.abs_diff(24))
    });
    // Retain both a short counterexample and a changed response.
    if ix.len() > 12 {
        let last = ix.len() - 1;
        ix.swap(11, last);
        let other = (1..ix.len()).max_by_key(|&j| sf_size(&field.pairs[ix[j]].0)).unwrap();
        ix.swap(10, other);
    }
    let pivot = ix[0];
    if let Some(j) = (1..ix.len()).find(|&j| field.truth[ix[j]] != field.truth[pivot]) {
        ix.swap(1, j)
    } else {
        return;
    }
    ix.truncate(12);
    let xs: Vec<_> = ix.iter().map(|&i| &field.pairs[i].0).collect();
    let ts = sf_terms(&xs, src);
    let vs = sf_views(ix.iter().map(|&i| field.truth[i].clone().unwrap()).collect(), field.port != 0);
    if let Some((c, shape)) = sf_solve(&ts, &vs, e) {
        field.add(c, shape)
    }
}
// Infer independent output expressions and guarded edits to the initial
// file map. All guards and right hand sides read the original request.
fn sf_build(pairs: &[SfPair], e: &mut SfEngine) -> (SfCode, SfCode, Vec<SfCode>) {
    let mut plan = Vec::new();
    let mut alt = Vec::new();
    let mut learned = Vec::new();
    if pairs.is_empty() {
        return (plan, alt, learned);
    }
    let (src, keys) = sf_sources(pairs);
    let tests = sf_tests(pairs, &keys);
    let all: Vec<_> = (0..pairs.len()).collect();
    let mut fields = vec![(0, vec![]), (1, vec![]), (2, vec![])];
    for path in sf_paths(pairs, &keys) {
        fields.push((3, path))
    }
    for (port, path) in fields {
        let mut a = SfField::new(pairs, port, path);
        a.cheap(&src);
        let mut sets = Vec::new();
        let mut live = Vec::new();
        for &i in &all {
            if let Some(t) = &a.truth[i] {
                if port == 3 && a.before[i] == a.truth[i] {
                    continue;
                }
                if !t.is_empty() {
                    live.push(i)
                }
            }
        }
        if live.len() != all.len() && live.len() >= 2 {
            sets.push(live)
        }
        if port == 1 {
            let nonid: Vec<_> =
                all.iter().copied().filter(|&i| pairs[i].1.stdout != pairs[i].0.stdin).collect();
            if nonid.len() >= 2 && nonid.len() + 1 < all.len() && !sets.contains(&nonid) {
                sets.push(nonid)
            }
        }
        for yes in [true, false] {
            let ids: Vec<_> = all.iter().copied().filter(|&i| (pairs[i].1.exit_code == 0) == yes).collect();
            if ids.len() >= 2 && ids.len() < all.len() && !sets.contains(&ids) {
                sets.push(ids)
            }
        }
        sets.push(all.clone());
        for ids in sets {
            sf_infer(&mut a, &ids, &src, e);
            let (loss, j, _) = a.best(&all);
            if loss == a.pool[j].cost {
                break;
            }
        }
        a.grow(&all, &tests, &mut Vec::new(), &mut plan, &mut alt, &mut learned)
    }
    (plan, alt, learned)
}

fn sf_valid(x: &Input) -> bool {
    if x.argv.is_empty()
        || x.argv.len() > 256
        || x.stdin.len() > 65536
        || x.files.len() > 512
        || x.argv.iter().any(|s| s.as_bytes().contains(&0))
        || x.argv.iter().map(|s| s.len() + 1).sum::<usize>() > 65536
        || x.files.values().map(Vec::len).sum::<usize>() > 4194304
    {
        return false;
    }
    x.files.keys().all(|k| sf_path(k) && k.match_indices('/').all(|(i, _)| !x.files.contains_key(&k[..i])))
}
fn sf_size(x: &Input) -> usize {
    x.stdin.len()
        + x.argv.iter().skip(1).map(String::len).sum::<usize>()
        + x.files.values().map(Vec::len).sum::<usize>()
}
fn sf_identity(x: &Input, y: &Output) -> bool {
    y.stdout == x.stdin && y.files == x.files
}
fn sf_rand(r: &mut u64) -> usize {
    *r = r.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*r >> 23) as usize
}
fn sf_mark(r: &mut u64) -> String {
    (0..5).map(|_| (97 + (sf_rand(r) % 26) as u8) as char).collect()
}
// Address one manipulable sequence without assigning a meaning to its name.
enum SfSite {
    Pipe,
    Disk(String),
    Arg(usize),
}
fn sf_site(x: &Input) -> SfSite {
    let mut chosen = SfSite::Pipe;
    let mut n = x.stdin.len();
    for (k, a) in &x.files {
        let referred = x.argv.iter().skip(1).any(|s| s == k);
        if (n == 0 || referred && a.len() > n) && !a.is_empty() {
            chosen = SfSite::Disk(k.clone());
            n = a.len()
        }
    }
    if n == 0 {
        for (i, s) in x.argv.iter().enumerate().skip(1) {
            if !x.files.contains_key(s) && s.len() > n && s.is_ascii() {
                chosen = SfSite::Arg(i);
                n = s.len()
            }
        }
    }
    chosen
}
fn sf_data<'a>(x: &'a Input, k: &SfSite) -> &'a [u8] {
    match k {
        SfSite::Pipe => &x.stdin,
        SfSite::Disk(s) => &x.files[s],
        SfSite::Arg(i) => x.argv[*i].as_bytes(),
    }
}
fn sf_set(x: &mut Input, k: &SfSite, v: Vec<u8>) {
    match k {
        SfSite::Pipe => x.stdin = v,
        SfSite::Disk(s) => {
            x.files.insert(s.clone(), v);
        }
        SfSite::Arg(i) => {
            if let Ok(s) = String::from_utf8(v) {
                x.argv[*i] = s
            }
        }
    }
}
fn sf_neighbor(x: u8, step: u8) -> u8 {
    for (l, h) in [(48, 57), (65, 90), (97, 122)] {
        if (l..=h).contains(&x) {
            return l + (x - l + step) % (h - l + 1);
        }
    }
    if x == 255 {
        254
    } else {
        x + 1
    }
}
fn sf_mutate(x: &Input, k: &SfSite, kind: usize, r: &mut u64) -> (Input, usize) {
    let mut z = x.clone();
    let mut a = sf_data(x, k).to_vec();
    let n = a.len();
    let mut i = if n == 0 { 0 } else { sf_rand(r) % n };
    if n == 0 {
        a = vec![65, 51, 109, 55, 81]
    } else {
        match kind {
            0 | 1 | 2 => {
                i = match kind {
                    0 => n / 2,
                    1 => n / 5,
                    _ => n * 4 / 5,
                };
                a[i] = sf_neighbor(a[i], 1 + kind as u8);
            }
            3 => {
                i = n / 2;
                a.insert(i, a[i])
            }
            4 => a.clear(),
            5 => a.truncate(1),
            6 => {
                a.extend_from_within(..n);
                a.truncate(65536)
            }
            7 => a.reverse(),
            8 => {
                a.remove(i);
            }
            9 => {
                let v = a[i];
                a.fill(v)
            }
            10 => a[i] = [0, 1, 127, 128, 255][sf_rand(r) % 5],
            11 => {
                for b in &mut a {
                    *b = sf_neighbor(*b, 1 + (sf_rand(r) % 7) as u8)
                }
            }
            12 => {
                let b = a[i];
                a.splice(i..i, [b, b, b]);
            }
            _ => a[i] = sf_neighbor(a[i], (sf_rand(r) % 8 + 1) as u8),
        }
    }
    sf_set(&mut z, k, a);
    (z, i)
}
fn sf_trace(h: &mut SfHint, u: &SfPair, v: &SfPair, i: usize, resize: bool) {
    let mut check = |a: &[u8], b: &[u8]| {
        if a.len() != b.len() {
            h.stretch = true
        }
        if resize {
            return;
        }
        let mut l = 0;
        let mut r = 0;
        for (j, (x, y)) in a.iter().zip(b).enumerate() {
            if x != y {
                l = l.max(i.saturating_sub(j));
                r = r.max(j.saturating_sub(i))
            }
        }
        if l.max(r) >= h.reach {
            h.reach = l.max(r);
            h.dir = if l > r {
                -1
            } else if r > l {
                1
            } else {
                0
            };
        }
    };
    check(&u.1.stdout, &v.1.stdout);
    check(&u.1.stderr, &v.1.stderr);
    for (k, a) in &u.1.files {
        if let Some(b) = v.1.files.get(k) {
            if u.0.files.get(k) != Some(a) || v.0.files.get(k) != Some(b) {
                check(a, b)
            }
        }
    }
}
// One probe schedule per opaque identifier. Phase 2 bundles channels,
// phases 3 and 4 isolate them only after a change. Phases 5 through 7
// measure locality. Later rounds challenge the best two explanations.
struct SfDock {
    seeds: Vec<Input>,
    pairs: Vec<SfPair>,
    hint: SfHint,
    phase: usize,
    base: usize,
    extra: String,
    main: SfCode,
    rival: SfCode,
    fitted: usize,
    seen: BTreeSet<u64>,
}
fn sf_key(x: &Input) -> u64 {
    let mut h = 0u64;
    let mut add = |v: &[u8]| {
        h = h.wrapping_mul(65599).wrapping_add(v.len() as u64);
        for &b in v {
            h = h.wrapping_mul(257).wrapping_add(1 + b as u64)
        }
    };
    for s in &x.argv {
        add(s.as_bytes())
    }
    add(&x.stdin);
    for (k, v) in &x.files {
        add(k.as_bytes());
        add(v)
    }
    h
}
impl SfDock {
    fn new(mut seeds: Vec<Input>) -> Self {
        seeds.sort_by_key(|x| (sf_size(x), x.files.len(), x.argv.len()));
        seeds.dedup();
        Self {
            seeds,
            pairs: vec![],
            hint: SfHint { dir: 0, reach: 0, stretch: false },
            phase: 0,
            base: 0,
            extra: String::new(),
            main: vec![],
            rival: vec![],
            fitted: 0,
            seen: BTreeSet::new(),
        }
    }
    fn anchor(&self) -> usize {
        self.pairs
            .iter()
            .enumerate()
            .max_by_key(|(_, (x, y))| {
                (
                    !sf_identity(x, y),
                    y.exit_code == 0,
                    !sf_data(x, &sf_site(x)).is_empty(),
                    sf_size(x).min(384),
                )
            })
            .map_or(0, |(i, _)| i)
    }
    fn propose(&mut self, r: &mut u64, prior: &[SfCode], quota: &mut i64, carry: &[Files]) -> (Input, usize) {
        let long = self.seeds.last().unwrap();
        if self.phase == 0 {
            return (long.clone(), 0);
        }
        if self.pairs.is_empty() {
            self.phase = 1;
            return (self.seeds.iter().find(|s| !self.seen.contains(&sf_key(s))).unwrap_or(long).clone(), 0);
        }
        if self.phase == 1 {
            let short = &self.seeds[0];
            if short != long {
                return (short.clone(), 0);
            }
            let site = sf_site(long);
            let k = if sf_data(long, &site).len() > 1 { 5 } else { 6 };
            return sf_mutate(long, &site, k, r);
        }
        if self.phase == 2 && self.pairs.iter().all(|(x, y)| sf_identity(x, y) || y.exit_code != 0) {
            if let Some(s) = self.seeds.iter().rev().find(|s| !self.seen.contains(&sf_key(s))) {
                self.phase = 1;
                return (s.clone(), 0);
            }
        }
        if self.phase == 2 {
            self.base = self.anchor();
            self.extra = sf_mark(r);
        }
        let x = &self.pairs[self.base].0;
        if self.phase <= 4 {
            let mut q = x.clone();
            if self.phase != 4 {
                q.argv.push(self.extra.clone())
            }
            if self.phase != 3 {
                q.files.insert(self.extra.clone() + &self.extra, vec![81, 19, 104, 7]);
            }
            if sf_valid(&q) {
                return (q, 0);
            }
        }
        // If the screen exposed a status change at an argument boundary,
        // isolate the value from the count before changing other data.
        if self.phase == 5 {
            for (u, y) in self.pairs.iter().take(2) {
                let i = u.argv.len();
                if i > 0 && i < x.argv.len() && y.exit_code != self.pairs[self.base].1.exit_code {
                    let mut q = x.clone();
                    q.argv[i].clear();
                    if !self.seen.contains(&sf_key(&q)) {
                        self.phase = 4;
                        return (q, 0);
                    }
                }
            }
        }
        if (5..=7).contains(&self.phase) {
            let kind = [0, 1, 3][self.phase - 5];
            let (q, i) = sf_mutate(x, &sf_site(x), kind, r);
            if sf_valid(&q) && !self.seen.contains(&sf_key(&q)) {
                return (q, i);
            }
        }
        if self.pairs.len() >= self.fitted.max(4) && *quota > 0 {
            let units = (*quota).min(180000);
            let mut e = SfEngine { fuel: units, hint: &self.hint, prior };
            let (p, a, _) = sf_build(&self.pairs, &mut e);
            *quota -= (units - e.fuel).max(35000);
            self.main = p;
            self.rival = a;
            self.fitted = self.pairs.len() * 2 + 2;
        }
        (self.contest(r, carry), 0)
    }
    fn contest(&self, r: &mut u64, carry: &[Files]) -> Input {
        let mut best = None;
        let mut score = i64::MIN;
        let anchor = self.anchor();
        let x = &self.pairs[anchor].0;
        let mut pool = Vec::new();
        // Avoid geometrically expanding a large example on every new round.
        let ceiling = (sf_size(self.seeds.last().unwrap()) * 2 + 16).max(512);
        for s in &self.seeds {
            if !self.seen.contains(&sf_key(s)) {
                pool.push((s.clone(), 180));
                break;
            }
        }
        let mut starts = vec![x];
        if x != &self.pairs[self.base].0 && !sf_identity(&self.pairs[self.base].0, &self.pairs[self.base].1) {
            starts.push(&self.pairs[self.base].0)
        }
        if self.pairs.len() > 1 {
            let from = sf_rand(r) % self.pairs.len();
            for j in 0..self.pairs.len() {
                let (z, y) = &self.pairs[(j + from) % self.pairs.len()];
                if z != x && y.exit_code == 0 && !sf_identity(z, y) && sf_size(z) <= 32768 {
                    starts.push(z);
                    break;
                }
            }
        }
        let step = self.phase.saturating_sub(8);
        for s in starts {
            let site = sf_site(s);
            let focus = if self.hint.stretch {
                6
            } else if self.hint.reach > 0 {
                11
            } else {
                10
            };
            for k in [4, 5, 6, 7, 8, 9, 10, 11, 12, 13] {
                let (q, _) = sf_mutate(s, &site, k, r);
                let priority = if k == focus {
                    85
                } else if k == 4 || k == 5 {
                    74
                } else {
                    45
                };
                pool.push((q, priority))
            }
            if !s.files.is_empty() {
                let mut z = s.clone();
                z.files.clear();
                pool.push((z, 101));
                for (key, v) in s.files.iter().take(5) {
                    let mut z = s.clone();
                    z.files.remove(key);
                    pool.push((z, 78));
                    let mut z = s.clone();
                    z.files.insert(key.clone(), vec![]);
                    pool.push((z, 65));
                    let mut z = s.clone();
                    let name = sf_mark(r);
                    for a in z.argv.iter_mut().skip(1) {
                        if a == key {
                            *a = name.clone()
                        }
                    }
                    z.files.remove(key);
                    z.files.insert(name, v.clone());
                    pool.push((z, 79));
                    let (z, _) = sf_mutate(s, &SfSite::Disk(key.clone()), 11, r);
                    pool.push((z, 58))
                }
            }
            for i in 1..s.argv.len().min(7) {
                let mut z = s.clone();
                z.argv.truncate(i);
                pool.push((z, 96));
                let mut z = s.clone();
                z.argv[i] = sf_mark(r);
                pool.push((z, 66));
                let mut z = s.clone();
                z.argv[i].clear();
                // Empty and absent entries separate a count test from a value test.
                let novel = !self.pairs.iter().any(|(u, _)| u.argv.get(i).is_some_and(String::is_empty));
                pool.push((z, if novel { 148 } else { 53 }));
                let mut z = s.clone();
                z.argv[i] = sf_rand(r).wrapping_rem(12).to_string();
                pool.push((z, 48));
                if sf_path(&s.argv[i]) && !s.files.contains_key(&s.argv[i]) {
                    let mut z = s.clone();
                    z.files.insert(s.argv[i].clone(), vec![33, 69, 18, 109]);
                    pool.push((z, 89))
                }
            }
            if s.stdin.is_empty() {
                let mut z = s.clone();
                z.stdin = sf_mark(r).into_bytes();
                pool.push((z, 66))
            }
            for f in carry.iter().rev().take(4) {
                if f != &s.files {
                    let mut z = s.clone();
                    z.files = f.clone();
                    pool.push((z, 80))
                }
            }
        }
        for (z, priority) in pool {
            if sf_size(&z) > ceiling || !sf_valid(&z) || self.seen.contains(&sf_key(&z)) {
                continue;
            }
            let mut weight = priority + ((sf_rand(r) % 32) as i64);
            if self
                .pairs
                .iter()
                .filter(|(a, _)| {
                    a.stdin.len() == z.stdin.len()
                        && a.argv.len() == z.argv.len()
                        && a.files.len() == z.files.len()
                })
                .take(4)
                .count()
                >= 4
            {
                weight -= 32
            }
            if sf_size(&z) > 131072 {
                weight -= 25
            } else {
                let pred = sf_apply(&z, &self.main);
                if self.main != self.rival && pred != sf_apply(&z, &self.rival) {
                    weight += 116
                }
                if !self.pairs.iter().any(|(_, y)| y.exit_code == pred.exit_code) {
                    weight += 48
                }
                if sf_identity(&z, &pred) && !sf_identity(x, &self.pairs[anchor].1) {
                    weight -= 37
                }
                if step > 2 && self.pairs.iter().filter(|(_, y)| *y == pred).take(3).count() >= 3 {
                    weight -= 48
                }
            }
            if weight > score {
                best = Some(z);
                score = weight
            }
        }
        best.unwrap_or_else(|| {
            let mut z = x.clone();
            z.stdin = sf_mark(r).into_bytes();
            z
        })
    }
}

// The prior ranks recently confirmed neural skeletons first. It carries
// neither input names nor training samples. Each entry has sixteen words.
fn sf_load(mem: &[u8]) -> Vec<SfCode> {
    if !mem.starts_with(b"SFIN1") {
        return vec![];
    }
    mem[5..]
        .chunks_exact(64)
        .take(48)
        .map(|bytes| bytes.chunks_exact(4).map(|q| i32::from_le_bytes([q[0], q[1], q[2], q[3]])).collect())
        .collect()
}
fn sf_save(new: Vec<SfCode>, old: Vec<SfCode>) -> Vec<u8> {
    let mut out = b"SFIN1".to_vec();
    let mut shapes = Vec::new();
    for p in new.into_iter().chain(old) {
        sf_add_unique(&mut shapes, p)
    }
    for p in shapes.iter().take(48) {
        for k in p {
            out.extend(k.to_le_bytes())
        }
    }
    if out.len() == 5 {
        out.clear()
    }
    out
}
fn learn(
    examples: Vec<Input>,
    _ask: &mut dyn FnMut(Input) -> Output,
    memory: Vec<u8>,
    seed: u64,
) -> Submission {
    let budget = query_budget();
    let mut r = seed;
    let prior = sf_load(&memory);
    let mut groups: BTreeMap<String, Vec<Input>> = BTreeMap::new();
    for x in examples {
        if sf_valid(&x) {
            groups.entry(x.argv[0].clone()).or_default().push(x)
        }
    }
    let names: Vec<_> = groups.keys().cloned().collect();
    let mut docks: Vec<_> = groups.into_values().map(SfDock::new).collect();
    let mut carry: Vec<Files> = Vec::new();
    let mut quota = 1800000i64;
    for tick in 0..budget.min(512) {
        if docks.is_empty() {
            break;
        }
        let j = tick % docks.len();
        let dock = &mut docks[j];
        let (q, site) = dock.propose(&mut r, &prior, &mut quota, &carry);
        let req = if sf_valid(&q) { q } else { dock.seeds[0].clone() };
        dock.seen.insert(sf_key(&req));
        let actual = observe_pair(req.clone());
        let phase = dock.phase;
        dock.phase += 1;
        if phase == 2 {
            let mut expected = dock.pairs.get(dock.base).map(|q| q.1.clone()).unwrap_or_default();
            expected.files.insert(dock.extra.clone() + &dock.extra, vec![81, 19, 104, 7]);
            if actual.0 == req && actual.1 == expected {
                dock.phase = 5
            }
        }
        if actual.1.exit_code == -1 {
            continue;
        }
        if (5..=7).contains(&phase) && actual.0 == req {
            if let Some(base) = dock.pairs.get(dock.base) {
                sf_trace(&mut dock.hint, base, &actual, site, phase == 7)
            }
        }
        if actual.1.files != actual.0.files && actual.1.files.values().map(Vec::len).sum::<usize>() <= 65536 {
            if carry.len() == 6 {
                carry.remove(0);
            }
            carry.push(actual.1.files.clone())
        }
        if let Some(k) = actual.0.argv.first().and_then(|name| names.binary_search(name).ok()) {
            let target = &mut docks[k];
            target.seen.insert(sf_key(&actual.0));
            if !target.pairs.iter().any(|t| t.0 == actual.0) {
                target.pairs.push(actual)
            }
        }
    }
    let mut source = String::from(SF_WIRE);
    source.push_str(
        "fn run(x:Input)->Output{let p:&[i32]=match x.argv.first().map(|s|s.as_bytes()).unwrap_or_default(){",
    );
    let mut learned = Vec::new();
    let mut remaining = 16000000i64;
    for (name, dock) in names.iter().zip(&docks) {
        if dock.pairs.is_empty() {
            continue;
        }
        let units = remaining.min(4000000);
        let mut e = SfEngine { fuel: units, hint: &dock.hint, prior: &prior };
        let (p, _, updates) = sf_build(&dock.pairs, &mut e);
        remaining -= units - e.fuel;
        if p.is_empty() {
            continue;
        }
        let arm = format!("{:?}=>&{:?},", name.as_bytes(), p);
        if source.len() + arm.len() < 2097000 {
            source.push_str(&arm);
            learned.extend(updates)
        }
    }
    source.push_str("_=>&[]};sf_apply(&x,p)}");
    Submission { source, memory: if SF_FREEZE || budget == 0 { memory } else { sf_save(learned, prior) } }
}

// Exact copy of the execution engine for standalone source generation.
const SF_WIRE: &str = "// Skeinfin. Postfix expressions over integer sequences. A scalar is a
// singleton. Every operation is total, including on an absent source.
type SfCode = Vec<i32>;
const SF_END: i32 = 16777216;
const SF_LIMIT: usize = 4194304;

fn sf_bytes(a: &[i32]) -> Vec<u8> {
    a.iter().map(|&n| n as u8).collect()
}
fn sf_nums(a: &[u8]) -> SfCode {
    a.iter().map(|&n| n as i32).collect()
}
fn sf_at(a: &[i32], i: usize) -> i32 {
    a.get(i).copied().unwrap_or(0)
}
fn sf_index(i: i32, n: usize) -> usize {
    if i < 0 {
        n.saturating_sub(i.unsigned_abs() as usize)
    } else {
        i as usize
    }
}
fn sf_take<'a>(p: &mut &'a [i32], n: usize) -> &'a [i32] {
    let (a, b) = p.split_at(n.min(p.len()));
    *p = b;
    a
}
fn sf_read(p: &mut &[i32]) -> i32 {
    sf_at(sf_take(p, 1), 0)
}
fn sf_fun(f: i32, a: i32, b: i32) -> i32 {
    match f {
        0 => a.wrapping_add(b),
        1 => a.wrapping_sub(b),
        2 => a.wrapping_mul(b),
        3 => {
            if b == 0 {
                0
            } else {
                a.wrapping_div_euclid(b)
            }
        }
        4 => {
            if b == 0 {
                0
            } else {
                a.wrapping_rem_euclid(b)
            }
        }
        5 => a ^ b,
        6 => a & b,
        7 => a | b,
        8 => a.min(b),
        9 => a.max(b),
        10 => (a == b) as i32,
        11 => (a != b) as i32,
        12 => (a < b) as i32,
        13 => (a > b) as i32,
        14 => (a <= b) as i32,
        15 => (a >= b) as i32,
        16 => a.wrapping_shl(b as u32),
        17 => a.wrapping_shr(b as u32),
        18 => b.wrapping_sub(a),
        19 => a.wrapping_sub(b).wrapping_abs(),
        20 => (a as u8).rotate_left(b as u32) as i32,
        21 => b,
        _ => a,
    }
}

// One transducer cell. The three gates write registers 7, 8, 9 in order.
// Other registers are item, auxiliary item, state, step, parameter, one,
// zero. The selected count register controls conditional emission.
fn sf_fold(a: &[i32], b: Option<&[i32]>, w: &[i32], mut state: i32) -> SfCode {
    let n = b.map_or(a.len(), |v| a.len().min(v.len()));
    let backwards = w[0] != 0;
    let mut out = Vec::with_capacity(n.min(SF_LIMIT));
    let mut r = [0, 0, 0, 0, w[1], 1, 0, 0, 0, 0];
    for j in 0..n {
        let i = if backwards { n - 1 - j } else { j };
        r[0] = a[i];
        r[1] = b.map_or(0, |v| v[i]);
        r[2] = state;
        r[3] = j as i32;
        for k in 0..3 {
            let t = 2 + 3 * k;
            r[7 + k] = sf_fun(w[t], r[w[t + 1] as usize], r[w[t + 2] as usize]);
        }
        state = r[w[11] as usize];
        let count = r[w[13] as usize].clamp(0, 256) as usize;
        if count > 0 {
            out.resize((out.len() + count).min(SF_LIMIT), r[w[12] as usize]);
            if out.len() >= SF_LIMIT {
                break;
            }
        }
    }
    if w[14] == 1 || (w[14] == 2 && state != 0) {
        out.push(state)
    }
    if backwards {
        out.reverse()
    }
    out
}

// Sparse recurrent network. Five input wires feed a rectified hidden
// unit and a linear readout. Feedback uses the quantized output.
fn sf_unit(w: &[i32], u: [i32; 5]) -> i32 {
    let mut h = w[5];
    let mut z = w[12];
    for j in 0..5 {
        h = h.wrapping_add(u[j].wrapping_mul(w[j]));
        z = z.wrapping_add(u[j].wrapping_mul(w[6 + j]));
    }
    z.wrapping_add(h.max(0).wrapping_mul(w[11]))
}
fn sf_net(a: &[i32], b: Option<&[i32]>, w: &[i32]) -> SfCode {
    let n = b.map_or(a.len(), |v| a.len().min(v.len()));
    let mut out = vec![0; n];
    let (mut s, mut prev) = (w[14], 0);
    for j in 0..n {
        let i = if w[13] == 0 { j } else { n - 1 - j };
        let z = sf_unit(w, [a[i], s, prev, b.map_or(0, |v| v[i]), j as i32]);
        s = if w[15] == 0 { z } else { z.wrapping_rem_euclid(w[15]) };
        out[i] = s;
        prev = a[i];
    }
    out
}
fn sf_number(a: &[i32]) -> i32 {
    let mut n = 0i32;
    for &x in a {
        if (48..=57).contains(&x) {
            n = n.wrapping_mul(10).wrapping_add(x - 48)
        }
    }
    if a.first() == Some(&45) {
        n.wrapping_neg()
    } else {
        n
    }
}
// Instructions 0 through 7 load sources or literals. 8 through 13
// convert and rearrange sequences. 14 through 19 combine them. 20 and
// 21 run learned cells. Remaining instructions compare, split or index.
fn sf_eval(x: &Input, mut p: &[i32]) -> SfCode {
    let mut stack: Vec<SfCode> = Vec::new();
    while !p.is_empty() {
        let op = sf_read(&mut p);
        let mut a = if op >= 4 && op != 6 && op != 7 { stack.pop().unwrap_or_default() } else { Vec::new() };
        match op {
            0 => a = sf_nums(&x.stdin),
            1 => {
                let i = sf_index(sf_read(&mut p), x.argv.len());
                if i > 0 {
                    if let Some(s) = x.argv.get(i) {
                        a = sf_nums(s.as_bytes())
                    }
                }
            }
            2 => {
                let i = sf_index(sf_read(&mut p), x.files.len());
                if let Some(s) = x.files.keys().nth(i) {
                    a = sf_nums(s.as_bytes())
                }
            }
            3 => {
                let n = sf_read(&mut p) as usize;
                a = sf_take(&mut p, n).to_vec()
            }
            4 | 5 => {
                let key = String::from_utf8(sf_bytes(&a)).unwrap_or_default();
                let f = x.files.get(&key);
                a = if op == 5 { vec![f.is_some() as i32] } else { f.map_or_else(Vec::new, |v| sf_nums(v)) };
            }
            6 => a.push(x.argv.len().saturating_sub(1) as i32),
            7 => a.push(x.files.len() as i32),
            8 => a = vec![sf_number(&a)],
            9 => a = sf_nums(sf_at(&a, 0).to_string().as_bytes()),
            10 => a = vec![a.len() as i32],
            11 => a.reverse(),
            12 => {
                let l = sf_index(sf_read(&mut p), a.len()).min(a.len());
                let h = sf_index(sf_read(&mut p), a.len()).min(a.len());
                a.truncate(h);
                a.drain(..l.min(h));
            }
            13 => {
                let mut b = stack.pop().unwrap_or_default();
                b.extend(a.into_iter().take(SF_LIMIT.saturating_sub(b.len())));
                a = b
            }
            // Strict positional zip stops at the shorter input, even for length one.
            14 => {
                let f = sf_read(&mut p);
                let b = stack.pop().unwrap_or_default();
                a.truncate(b.len());
                for (v, u) in a.iter_mut().zip(b) {
                    *v = sf_fun(f, u, *v)
                }
            }
            // Broadcast requires exactly one item on the right.
            15 | 16 => {
                let f = sf_read(&mut p);
                let mut b = stack.pop().unwrap_or_default();
                if a.len() != 1 {
                    b.clear()
                } else {
                    for v in &mut b {
                        *v = if op == 15 { sf_fun(f, *v, a[0]) } else { sf_fun(f, a[0], *v) }
                    }
                }
                a = b
            }
            17 => {
                let d = sf_read(&mut p);
                let pad = sf_read(&mut p);
                a = (0..a.len())
                    .map(|i| a.get((i as i32).wrapping_add(d) as usize).copied().unwrap_or(pad))
                    .collect()
            }
            18 => {
                let b = stack.pop().unwrap_or_default();
                a = b.into_iter().zip(a).filter_map(|(u, v)| if v != 0 { Some(u) } else { None }).collect()
            }
            19 => stack.push(a.clone()),
            20 => {
                let mut s = sf_read(&mut p);
                let mode = sf_read(&mut p);
                if mode & 2 != 0 {
                    s = sf_at(&a, 0);
                    a = stack.pop().unwrap_or_default()
                }
                let w = sf_take(&mut p, 15);
                a = if mode & 1 != 0 {
                    sf_fold(&stack.pop().unwrap_or_default(), Some(&a), w, s)
                } else {
                    sf_fold(&a, None, w, s)
                }
            }
            21 => {
                let two = sf_read(&mut p);
                let w = sf_take(&mut p, 16);
                a = if two != 0 {
                    sf_net(&stack.pop().unwrap_or_default(), Some(&a), w)
                } else {
                    sf_net(&a, None, w)
                }
            }
            22 => a = vec![(stack.pop().unwrap_or_default() == a) as i32],
            23 => {
                let d = sf_read(&mut p);
                let i = sf_read(&mut p);
                a = if i >= 0 {
                    a.split(|v| *v == d).nth(i as usize)
                } else {
                    a.rsplit(|v| *v == d).nth((-1 - i) as usize)
                }
                .unwrap_or_default()
                .to_vec()
            }
            24 => {
                let d = sf_read(&mut p);
                a = a.split(|v| *v == d).filter(|s| !s.is_empty()).map(sf_number).collect()
            }
            25 => {
                let d = sf_read(&mut p);
                let mut b = Vec::new();
                for u in a {
                    if !b.is_empty() {
                        b.push(d)
                    }
                    b.extend(sf_nums(u.to_string().as_bytes()));
                    if b.len() >= SF_LIMIT {
                        break;
                    }
                }
                a = b
            }
            26 => {
                let k = sf_read(&mut p);
                a.retain(|&v| v != k)
            }
            27 => {
                let mut b = stack.pop().unwrap_or_default();
                b.truncate(sf_at(&a, 0).max(0) as usize);
                a = b
            }
            28 => {
                let b = stack.pop().unwrap_or_default();
                a = a.into_iter().map(|v| sf_at(&b, v as usize)).collect()
            }
            29 => {
                let d = sf_read(&mut p);
                a = a.split(|v| *v == d).map(|s| s.len() as i32).collect()
            }
            30 => {
                let n = sf_read(&mut p);
                if !a.is_empty() {
                    let k = n.rem_euclid(a.len() as i32);
                    a.rotate_left(k as usize)
                }
            }
            31 => {
                let d = sf_read(&mut p);
                for (j, v) in a.iter_mut().enumerate() {
                    *v = sf_fun(d, *v, j as i32)
                }
            }
            _ => {}
        }
        stack.push(a)
    }
    stack.pop().unwrap_or_default()
}
fn sf_path(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 1024
        && !s.chars().any(|v| v.is_control())
        && s.split('/').count() <= 32
        && s.split('/').all(|t| !t.is_empty() && t != \".\" && t != \"..\")
}
// Each record holds a port, path expression, signed guard expressions
// and a value expression. Negative guard lengths negate the condition.
// Values -1 and -2 stand for deletion and preservation of a file.
fn sf_apply(x: &Input, mut p: &[i32]) -> Output {
    let mut y = Output { files: x.files.clone(), ..Output::default() };
    while !p.is_empty() {
        let port = sf_read(&mut p);
        let n = sf_read(&mut p) as usize;
        let name = sf_take(&mut p, n);
        let count = sf_read(&mut p);
        let mut pass = true;
        for _ in 0..count {
            let l = sf_read(&mut p);
            let test = sf_take(&mut p, l.unsigned_abs() as usize);
            if pass {
                pass = (sf_at(&sf_eval(x, test), 0) != 0) == (l > 0)
            }
        }
        let l = sf_read(&mut p) as usize;
        let code = sf_take(&mut p, l);
        if !pass || code == [-2] {
            continue;
        }
        let data = sf_eval(x, code);
        match port {
            0 => y.exit_code = sf_at(&data, 0),
            1 => y.stdout = sf_bytes(&data),
            2 => y.stderr = sf_bytes(&data),
            _ => {
                if let Ok(k) = String::from_utf8(sf_bytes(&sf_eval(x, name))) {
                    if sf_path(&k) {
                        if code == [-1] {
                            y.files.remove(&k);
                        } else {
                            y.files.insert(k, sf_bytes(&data));
                        }
                    }
                }
            }
        }
    }
    y
}
";
