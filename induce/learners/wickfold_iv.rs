// Wickfold IV
//
// The error code charges for a spurious stream as well as a missing one.
// Operators 40 through 48 pair rows strictly. Instruction 52 explicitly
// selects a scalar side and a row operation. Both interpreters agree.
// Short runs first compare starters, then test arguments and files together.
// Only the pair returned by observe_pair supplies training evidence.

type T = Vec<Vec<u8>>;
type P = Vec<i32>;

fn dec(x: i32) -> Vec<u8> {
    x.to_string().into_bytes()
}
fn num(b: &[u8]) -> Option<i32> {
    if b.is_empty() || b.len() > 11 {
        return None;
    }
    let neg = b[0] == 45;
    if neg && b.len() == 1 {
        return None;
    }
    let mut z = 0i64;
    for &v in &b[neg as usize..] {
        if !v.is_ascii_digit() {
            return None;
        }
        z = z * 10 + (v - 48) as i64;
    }
    i32::try_from(if neg { -z } else { z }).ok()
}
fn lit(v: &[i32]) -> Vec<u8> {
    v.iter().map(|&b| b as u8).collect()
}
fn chars(v: &[u8]) -> Option<String> {
    String::from_utf8(v.to_vec()).ok()
}
fn size(t: &T) -> usize {
    t.iter().map(|v| v.len()).sum()
}
fn flat(t: &T) -> Vec<u8> {
    t.concat()
}

// A wire is local to a point on a tape. The two address spaces use the same circuit.
type W = [i32; 10];
fn pins(t: &T, i: usize, j: usize, rows: bool) -> W {
    let r = &t[i];
    let val = |k: usize| {
        if rows {
            t.get(k).and_then(|a| num(a)).unwrap_or(0)
        } else {
            r.get(k).copied().unwrap_or(0) as i32
        }
    };
    let (k, n) = if rows { (i, t.len()) } else { (j, r.len()) };
    [
        val(k),
        val(k.wrapping_sub(1)),
        val(k + 1),
        k as i32,
        (n - k - 1) as i32,
        n as i32,
        *r.first().unwrap_or(&0) as i32,
        *r.last().unwrap_or(&0) as i32,
        if rows { r.len() } else { i } as i32,
        if rows {
            t.get(i.wrapping_sub(1)).map_or(0, |v| v.len())
        } else {
            t.len()
        } as i32,
    ]
}

// Each instruction appends one neuron. Its operands can use earlier neurons.
fn pulse(p: &[i32], w: W) -> i32 {
    let mut s = [0i32; 24];
    s[..10].copy_from_slice(&w);
    let mut n = 10;
    let mut k = 0;
    while k + 3 <= p.len() && n < s.len() {
        let mut v = p[k + 1] as i64;
        let stop = k + 3 + 2 * p[k + 2] as usize;
        let f = p[k];
        k += 3;
        while k + 1 < stop && k + 1 < p.len() {
            v = v.saturating_add(s[p[k] as usize] as i64 * p[k + 1] as i64);
            k += 2;
        }
        s[n] = if f == 1 {
            (v >= 0) as i32
        } else {
            v.clamp(-2147483648, 2147483647) as i32
        };
        n += 1;
    }
    s[n - 1]
}
fn arity(op: i32) -> usize {
    if op < 10 {
        0
    } else if op < 40 {
        1
    } else {
        2
    }
}
fn pieces(a: &T, sep: &[u8], cap: usize) -> T {
    let mut t = T::new();
    for r in a {
        if sep.is_empty() {
            if r.len() + t.len() > cap {
                return T::new();
            }
            for &v in r {
                t.push(vec![v]);
            }
        } else {
            let mut start = 0;
            for (i, &b) in r.iter().enumerate() {
                if b == sep[0] {
                    if t.len() >= cap {
                        return T::new();
                    }
                    t.push(r[start..i].to_vec());
                    start = i + 1;
                }
            }
            t.push(r[start..].to_vec());
        }
    }
    t
}
fn coord(v: i32, n: usize) -> usize {
    if v < 0 {
        n.saturating_sub(v.unsigned_abs() as usize)
    } else {
        (v as usize).min(n)
    }
}
fn step(o: &[i32], a: &T, b: &T, x: &Input, cap: usize) -> T {
    let op = o[0];
    let p = &o[1..];
    let n = a.len();
    let mut z = T::new();
    let mut total = 0usize;
    match op {
        0 => (),
        1 => z.push(x.stdin.clone()),
        2 => z.extend(x.argv.iter().skip(1).map(|v| v.as_bytes().to_vec())),
        3 => z.extend(x.files.keys().map(|k| k.as_bytes().to_vec())),
        4 => z.push(lit(p)),
        10 => {
            let d = lit(p);
            if size(a) + n.saturating_sub(1) * d.len() <= cap {
                z.push(a.join(d.as_slice()))
            }
        }
        11 => z = pieces(a, &lit(p), cap.min(131072)),
        12 => z.push(dec(n as i32)),
        13 => z.extend(a.iter().map(|r| dec(r.len() as i32))),
        14 => z.extend(a.iter().rev().cloned()),
        15 => {
            let lo = coord(p[0], n);
            let hi = if p[1] == 0 { n } else { coord(p[1], n) };
            if hi > lo {
                z.extend_from_slice(&a[lo..hi])
            }
        }
        16 => {
            for k in a {
                if k.len() <= 1024 {
                    if let Some(v) = chars(k).and_then(|u| x.files.get(&u)) {
                        total += v.len();
                        if total > cap {
                            return T::new();
                        }
                        z.push(v.clone())
                    }
                }
            }
        }
        17 => z.push(dec(a
            .iter()
            .fold(0i32, |s, r| s.saturating_add(num(r).unwrap_or(0))))),
        18 => {
            // Count pairwise comparisons. The optional prefix limits the reduction.
            if n > 2048 || n * size(a) > 16000000 {
                return z;
            }
            for (i, u) in a.iter().enumerate() {
                let m = if p[0] == 0 { i } else { n };
                let c = a[..m]
                    .iter()
                    .filter(|&v| if p[1] == 0 { v == u } else { v < u })
                    .count() as i32;
                z.push(dec(c))
            }
        }
        19 => {
            for r in a {
                if p[0] == 0 {
                    z.push(vec![num(r).unwrap_or(0) as u8])
                } else {
                    z.push(dec(*r.first().unwrap_or(&0) as i32))
                }
            }
        }
        20..=23 => {
            let rows = op >= 22;
            let gate = op % 2 != 0;
            if !rows && size(a) > 1048576 {
                return z;
            }
            for (i, r) in a.iter().enumerate() {
                if rows {
                    let v = pulse(p, pins(a, i, 0, true));
                    if !gate {
                        z.push(dec(v))
                    } else if v != 0 {
                        z.push(r.clone())
                    }
                } else {
                    let mut out = Vec::with_capacity(r.len());
                    for (j, &u) in r.iter().enumerate() {
                        let v = pulse(p, pins(a, i, j, false));
                        if !gate {
                            out.push(v as u8)
                        } else if v != 0 {
                            out.push(u)
                        }
                    }
                    z.push(out)
                }
            }
        }
        24 => {
            let pass = match p[0] {
                0 => !a.is_empty(),
                1 => a.iter().any(|v| !v.is_empty()),
                2 => n == p[1] as usize,
                3 => n > p[1] as usize,
                4 => a.len() == 1 && a[0] == lit(&p[1..]),
                _ => a.contains(&lit(&p[1..])),
            };
            if pass {
                z.push(vec![49])
            }
        }
        25 => {
            for r in a {
                if !r.is_empty() {
                    z.push(r.clone())
                }
            }
        }
        40..=48 | 52 => {
            let m = b.len();
            // A singleton is still a sequence. Only an explicit broadcast
            // can repeat an operand, and only on the designated side.
            let (op, p, count) = if op == 52 {
                let count = match p[1] {
                    0 if n == 1 => m,
                    1 if m == 1 => n,
                    _ => return z,
                };
                (p[0], &p[2..], count)
            } else {
                (op, p, n.min(m))
            };
            if op == 48 {
                z.resize(count, Vec::new())
            }
            let mut work = 0usize;
            for i in 0..count {
                let u = &a[i % n];
                let v = &b[i % m];
                work = work.saturating_add(u.len() + v.len());
                if work > cap * 4 {
                    return T::new();
                }
                let h = num(v).unwrap_or(0);
                match op {
                    40 => {
                        let mut w = u.clone();
                        w.extend(v);
                        z.push(w)
                    }
                    41 => z.push(dec(num(u).unwrap_or(0).saturating_add(h))),
                    42 => z.push(dec(num(u).unwrap_or(0).saturating_sub(h))),
                    43 => z.push(dec(num(u).unwrap_or(0).saturating_mul(h))),
                    44 => z.push(dec(num(u).unwrap_or(0).checked_rem(h).unwrap_or(0))),
                    45 => {
                        if (u == v) == (p[0] != 0) {
                            z.push(u.clone())
                        }
                    }
                    46 => {
                        if v.len().saturating_mul(u.len()) > 8000000 {
                            return T::new();
                        }
                        let ok = v.is_empty() || u.windows(v.len()).any(|w| w == v);
                        if ok == (p[0] != 0) {
                            z.push(u.clone())
                        }
                    }
                    47 => {
                        if (h != 0) == (p[0] != 0) {
                            z.push(u.clone())
                        }
                    }
                    _ => {
                        if h >= 0 && (h as usize) < count {
                            z[h as usize] = u.clone()
                        }
                    }
                }
            }
        }
        49 => {
            z.extend_from_slice(a);
            z.extend_from_slice(b)
        }
        50 => {
            if let Some(h) = b.first().and_then(|w| num(w)) {
                let k = coord(h, n);
                match p[0] {
                    0 => {
                        if k < n {
                            z.push(a[k].clone())
                        }
                    }
                    1 => z.extend_from_slice(&a[..k]),
                    _ => z.extend_from_slice(&a[k..]),
                }
            }
        }
        51 => {
            if a.len().saturating_mul(b.len()) > 4000000 {
                return z;
            }
            for r in a {
                if b.contains(r) == (p[0] != 0) {
                    z.push(r.clone())
                }
            }
        }
        _ => (),
    }
    z
}
fn exec(p: &[i32], x: &Input, cap: usize) -> T {
    let mut at = 0;
    let mut stack = Vec::<T>::new();
    let blank = T::new();
    while at < p.len() {
        let k = at + 1 + p[at] as usize;
        let o = &p[at + 1..k];
        let m = arity(o[0]);
        let s = stack.len() - m;
        let t = step(
            o,
            stack.get(s).unwrap_or(&blank),
            stack.get(s + 1).unwrap_or(&blank),
            x,
            cap,
        );
        if size(&t) > cap || t.len() > cap.min(131072) {
            return T::new();
        }
        stack.truncate(s);
        stack.push(t);
        at = k;
    }
    stack.pop().unwrap_or_default()
}
fn leaf<'a>(mut p: &'a [i32], x: &Input) -> &'a [i32] {
    while p[0] != 0 {
        let k = p[0] as usize + 2;
        let j = k + p[1] as usize;
        p = if !exec(&p[2..k], x, 4194304).is_empty() {
            &p[k..j]
        } else {
            &p[j..]
        };
    }
    &p[1..]
}
fn act(x: &Input, r: &[&[i32]]) -> Output {
    let get = |i: usize| exec(leaf(r[i], x), x, 4194304);
    let mut y = Output {
        exit_code: num(&flat(&get(0))).unwrap_or(0),
        stdout: flat(&get(1)),
        stderr: flat(&get(2)),
        files: x.files.clone(),
    };
    for k in get(3) {
        if let Some(s) = chars(&k) {
            y.files.remove(&s);
        }
    }
    let keys = get(4);
    if !keys.is_empty() {
        let values = get(5);
        let mut used = 0;
        for (i, k) in keys.iter().take(512).enumerate() {
            if let Some(s) = chars(k) {
                let v = values
                    .get(if values.len() == 1 { 0 } else { i })
                    .cloned()
                    .unwrap_or_default();
                used += v.len();
                if used > 4194304 {
                    break;
                }
                y.files.insert(s, v);
            }
        }
    }
    y
}

// Self-delimiting integers. gamma(n) is the Elias gamma length for n >= 1.
// Zigzag puts 0, -1, 1, -2, 2 ... in increasing order before adding one.
fn gamma(n: u64) -> i32 {
    debug_assert!(n > 0);
    127 - 2 * n.leading_zeros() as i32
}
fn natural(n: usize) -> i32 {
    gamma(n as u64 + 1)
}
fn signed(n: i64) -> i32 {
    gamma(1 + 2 * n.unsigned_abs() - (n < 0) as u64)
}
fn payload(n: usize) -> i64 {
    natural(n) as i64 + 8 * n as i64
}

// Six-bit opcodes, traversed root first. Arity determines where each child
// ends. The in-memory instruction lengths and jumps need no extra bits.
fn price(o: &[i32]) -> i32 {
    let params = match o[0] {
        4 | 10 | 11 => payload(o.len() - 1) as i32,
        // Four bits select the operation and one selects the scalar side.
        52 => 5 + o[3..].iter().map(|&v| signed(v as i64)).sum::<i32>(),
        20..=23 => {
            let mut at = 1;
            let mut units = 0;
            let mut body = 0;
            while at < o.len() {
                let n = o[at + 2] as usize;
                units += 1;
                body += 1 + signed(o[at + 1] as i64) + natural(n);
                for i in 0..n {
                    body += 5 + signed(o[at + 4 + 2 * i] as i64)
                }
                at += 3 + 2 * n;
            }
            gamma(units) + body
        }
        24 => {
            3 + match o[1] {
                0 | 1 => 0,
                2 | 3 => natural(o[2] as usize),
                _ => payload(o.len() - 2) as i32,
            }
        }
        _ => o[1..].iter().map(|&v| signed(v as i64)).sum(),
    };
    6 + params
}

// A reference uses reserved opcode 63, gamma(rank+1), then one argument.
// A ranked book is shared side information. Search and replay both price
// the expanded term by its shortest parse in that same book.
struct Codes {
    by_root: Vec<Vec<(P, P, i32)>>,
}
impl Codes {
    fn new(book: &Book) -> Self {
        let mut by_root = vec![Vec::new(); 53];
        for (rank, (_, p)) in book.iter().enumerate() {
            let mut at = 0;
            let mut hole = None;
            let mut root = 0;
            while at < p.len() {
                root = p[at + 1] as usize;
                if root == 5 {
                    hole = Some(at)
                }
                at += 1 + p[at] as usize;
            }
            if let Some(i) = hole {
                if i + 2 < p.len() && root < by_root.len() {
                    by_root[root].push((p[..i].to_vec(), p[i + 2..].to_vec(), 6 + natural(rank)));
                }
            }
        }
        Self { by_root }
    }
    fn term(&self, p: &[i32]) -> i32 {
        // The best parse up to each instruction boundary is for the single
        // complete subtree ending there. A hole must span exactly one tree.
        let mut stack = Vec::new();
        let mut ends = vec![(usize::MAX, 0); p.len() + 1];
        let mut at = 0;
        while at < p.len() {
            let end = at + 1 + p[at] as usize;
            let o = &p[at + 1..end];
            let mut start = at;
            let mut cost = price(o);
            for _ in 0..arity(o[0]) {
                let (lo, sub) = ends[stack.pop().unwrap()];
                cost += sub;
                start = lo;
            }
            let body = &p[start..end];
            for (left, right, reference) in &self.by_root[o[0] as usize] {
                if left.len() + right.len() + 2 <= body.len()
                    && body.starts_with(left)
                    && body.ends_with(right)
                {
                    let (lo, sub) = ends[end - right.len()];
                    if lo == start + left.len() {
                        cost = cost.min(reference + sub)
                    }
                }
            }
            ends[end] = (start, cost);
            stack.push(end);
            at = end;
        }
        ends[p.len()].1
    }
    fn extend(&self, p: &[i32], tag: i32, plain: i32) -> i32 {
        if self.by_root[tag as usize].is_empty() {
            plain
        } else {
            self.term(p)
        }
    }
    fn rule(&self, p: &[i32]) -> i32 {
        if p[0] == 0 {
            return 1 + self.term(&p[1..]);
        }
        let a = 2 + p[0] as usize;
        let b = a + p[1] as usize;
        1 + self.term(&p[2..a]) + self.rule(&p[a..b]) + self.rule(&p[b..])
    }
}

// Each port pays one leading bit per observation. The score omits this
// common constant. The rest describes how to recover truth from prediction.
// A wrong byte string starts with 0 (literal), 10 (splice), or 11 (sparse).
fn patch(a: &[u8], b: &[u8]) -> i64 {
    if a == b {
        return 0;
    }
    // A mismatch against silence transmits the nonempty side. When b
    // is empty, the literal is a deletion of the entire predicted span.
    // A constant can save at most this much per nonempty observation.
    if a.is_empty() || b.is_empty() {
        return 1 + payload(a.len().max(b.len()));
    }
    let raw = 1 + payload(b.len());
    let head = a.iter().zip(b).take_while(|(u, v)| u == v).count();
    let tail = a[head..]
        .iter()
        .rev()
        .zip(b[head..].iter().rev())
        .take_while(|(u, v)| u == v)
        .count();
    let mut best =
        raw.min(2 + natural(head) as i64 + natural(tail) as i64 + payload(b.len() - head - tail));
    if a.len() == b.len() {
        let mut substitutions = 0;
        let mut next = 0;
        let mut cost = 2i64;
        for i in head..b.len() - tail {
            if a[i] != b[i] {
                substitutions += 1;
                cost += natural(i - next) as i64 + 8;
                if cost >= best {
                    return best;
                }
                next = i + 1;
            }
        }
        best = best.min(cost + gamma(substitutions) as i64)
    }
    best
}
fn status_bits(a: i32, b: i32) -> i64 {
    (signed(b as i64 - a as i64) - 1) as i64
}

// Entries are in key order. Indices refer to the original prediction,
// before any edits. Transmit edits as two ordered groups (existing, new).
fn map_patch(a: &Files, b: &Files) -> i64 {
    if a == b {
        return 0;
    }
    let mut count = 0;
    let mut cost = 0i64;
    for (index, (key, value)) in a.iter().enumerate() {
        match b.get(key) {
            Some(r) if r == value => continue,
            Some(r) => cost += patch(value, r),
            None => (),
        }
        // existing-key tag, ordinal, delete/replace tag. A replacement
        // is known to differ, so the inner match bit is redundant.
        cost += 2 + natural(index) as i64;
        count += 1;
    }
    for (key, value) in b {
        if !a.contains_key(key) {
            cost += 1 + payload(key.len()) + payload(value.len());
            count += 1;
        }
    }
    gamma(count) as i64 + cost
}
fn correction(a: &Output, b: &Output, k: usize) -> i64 {
    match k {
        0 => status_bits(a.exit_code, b.exit_code),
        1 => patch(&a.stdout, &b.stdout),
        2 => patch(&a.stderr, &b.stderr),
        _ => map_patch(&a.files, &b.files),
    }
}

fn instr(o: &[i32]) -> P {
    let mut p = vec![o.len() as i32];
    p.extend(o);
    p
}
fn ops(p: &[i32]) -> Vec<&[i32]> {
    let mut at = 0;
    let mut v = Vec::new();
    while at < p.len() {
        let k = at + 1 + p[at] as usize;
        v.push(&p[at + 1..k]);
        at = k;
    }
    v
}
fn bits(p: &[i32]) -> i32 {
    ops(p).into_iter().map(price).sum()
}
fn constant(b: &[u8]) -> P {
    let mut p = vec![4];
    p.extend(b.iter().map(|&v| v as i32));
    p
}
fn residue(v: i64, byte: bool) -> i32 {
    if byte {
        v.wrapping_add(128).rem_euclid(256) as i32 - 128
    } else {
        v.clamp(-2147483647, 2147483647) as i32
    }
}
fn neuron(f: i32, b: i32, w: &[(usize, i32)]) -> P {
    let mut p = vec![f, b, w.len() as i32];
    for &(i, v) in w {
        p.extend([i as i32, v]);
    }
    p
}
fn dot(w: &W, e: &[(usize, i32)]) -> i64 {
    e.iter().map(|&(i, a)| w[i] as i64 * a as i64).sum()
}
fn keep_circuit(found: &mut Vec<(i32, P)>, net: P) {
    let c = price(&net);
    if found.len() < 6 || c < found.last().unwrap().0 {
        if found.iter().all(|(_, p)| *p != net) {
            found.push((c, net));
            found.sort_by_key(|a| a.0);
            found.truncate(6);
        }
    }
}
// Infer a sparse skip connection, then synthesize hidden units on its residual.
// A projection order represents all integer thresholds at once. Only changes
// of residual can require a paid edge. Each jump determines its own weight.
fn circuits(d: &[(W, i32)], kind: i32, deep: bool) -> Vec<(i32, P)> {
    let byte = kind == 20;
    let mut out = Vec::new();
    if d.len() < 2 || d.iter().all(|a| a.1 == d[0].1) {
        return out;
    }
    let mut axes = Vec::<usize>::new();
    for i in 0..10 {
        if d.iter().any(|a| a.0[i] != d[0].0[i])
            && !axes.iter().any(|&j| d.iter().all(|a| a.0[i] == a.0[j]))
        {
            axes.push(i)
        }
    }
    let mut dirs = Vec::<Vec<(usize, i32)>>::new();
    for &i in &axes {
        dirs.push(vec![(i, 1)])
    }
    for (a, &i) in axes.iter().enumerate() {
        for &j in &axes[a + 1..] {
            for k in [1, -1] {
                dirs.push(vec![(i, 1), (j, k)])
            }
            if deep && axes.len() <= 6 {
                for k in [2, -2] {
                    dirs.push(vec![(i, 1), (j, k)]);
                    dirs.push(vec![(i, 2), (j, k.signum())]);
                }
            }
        }
    }
    let mut bases = vec![vec![]];
    for (j, dir) in dirs.iter().enumerate() {
        let x = dot(&d[0].0, dir);
        let mut slopes = vec![1, -1];
        if let Some((w, v)) = d.iter().find(|a| dot(&a.0, dir) != x) {
            let dx = dot(w, dir) - x;
            for wrap in -1..=1 {
                if !byte && wrap != 0 {
                    continue;
                }
                let dy = *v as i64 - d[0].1 as i64 + wrap * 256;
                if dy % dx == 0 && (dy / dx).abs() <= 65536 && dy != 0 {
                    slopes.push((dy / dx) as i32)
                }
            }
        }
        slopes.sort_unstable();
        slopes.dedup();
        for k in slopes {
            let edge: Vec<_> = dir.iter().map(|&(i, t)| (i, t * k)).collect();
            let b = residue(d[0].1 as i64 - dot(&d[0].0, &edge), byte);
            if d.iter()
                .all(|(w, v)| residue(*v as i64 - dot(w, &edge) - b as i64, byte) == 0)
            {
                let mut p = vec![kind];
                p.extend(neuron(0, b, &edge));
                keep_circuit(&mut out, p);
            }
            if j < axes.len() && (k == 1 || (j == 0 && deep)) {
                bases.push(edge);
            }
        }
    }
    // Solve two free integer edge weights by elimination on independent witnesses.
    if deep {
        for (j, &a) in axes.iter().enumerate() {
            for &b in &axes[j + 1..] {
                let delta = |(w, y): &(W, i32)| {
                    (
                        w[a] as i128 - d[0].0[a] as i128,
                        w[b] as i128 - d[0].0[b] as i128,
                        *y as i128 - d[0].1 as i128,
                    )
                };
                let Some((u, v, r)) = d.iter().map(delta).find(|q| q.0 != 0 || q.1 != 0) else {
                    continue;
                };
                let Some((s, t, h)) = d.iter().map(delta).find(|q| u * q.1 != v * q.0) else {
                    continue;
                };
                let m = u * t - v * s;
                let (g, k) = (r * t - v * h, h * u - r * s);
                if g % m != 0 || k % m != 0 || (g / m).abs() > 65536 || (k / m).abs() > 65536 {
                    continue;
                }
                let e = [(a, (g / m) as i32), (b, (k / m) as i32)];
                let bias = residue(d[0].1 as i64 - dot(&d[0].0, &e), byte);
                if d.iter()
                    .all(|(w, y)| residue(*y as i64 - dot(w, &e) - bias as i64, byte) == 0)
                {
                    let mut p = vec![kind];
                    p.extend(neuron(0, bias, &e));
                    keep_circuit(&mut out, p)
                }
            }
        }
    }
    let mut rs = Vec::new();
    for base in &bases {
        let mut y = Vec::new();
        let mut seen = Vec::new();
        for (w, v) in d {
            let r = residue(*v as i64 - dot(w, base), byte);
            if !seen.contains(&r) {
                seen.push(r);
                if seen.len() > 6 {
                    break;
                }
            }
            y.push(r);
        }
        if seen.len() >= 2 && seen.len() <= 6 {
            rs.push((base, y))
        }
    }
    if rs.is_empty() {
        return out;
    }
    for dir in &dirs {
        let mut idx: Vec<_> = d
            .iter()
            .enumerate()
            .map(|(i, (w, _))| (dot(w, dir), i))
            .collect();
        idx.sort_unstable();
        for (base, y) in &rs {
            let start = y[idx[0].1];
            let mut edges = (*base).clone();
            let mut k = 10;
            let mut net = vec![kind];
            let mut ok = true;
            for pair in idx.windows(2) {
                let ((x, i), (u, j)) = (pair[0], pair[1]);
                if y[j] == y[i] {
                    continue;
                }
                if k >= 15 || u == x || x < -2147483646 || u > 2147483647 {
                    ok = false;
                    break;
                }
                let mid = x + (u - x + 1) / 2;
                // A single threshold unit can itself be the output.
                if base.is_empty()
                    && k == 10
                    && (y[j] == 0 || y[j] == 1)
                    && y[i] == 1 - y[j]
                    && idx
                        .iter()
                        .rev()
                        .take_while(|v| v.0 >= u)
                        .all(|v| y[v.1] == y[j])
                {
                    let sign = if y[j] == 1 { 1 } else { -1 };
                    let e: Vec<_> = dir.iter().map(|&(a, b)| (a, b * sign)).collect();
                    let mut q = vec![kind];
                    q.extend(neuron(
                        1,
                        if sign == 1 {
                            -(mid as i32)
                        } else {
                            mid as i32 - 1
                        },
                        &e,
                    ));
                    keep_circuit(&mut out, q)
                }
                net.extend(neuron(1, -(mid as i32), dir));
                edges.push((k, residue(y[j] as i64 - y[i] as i64, byte)));
                k += 1;
            }
            if ok {
                net.extend(neuron(0, start, &edges));
                keep_circuit(&mut out, net)
            }
        }
    }
    out
}

// The harness exports the file type, but its collection imports are private.
// Keep keys ordered for deterministic tie breaking. Splitting a full page
// bounds the number of entries shifted by an insertion in the trace index.
struct Ordered<K, V>(Vec<Vec<(K, V)>>);

impl<K: Ord, V> Ordered<K, V> {
    fn new() -> Self {
        Self(Vec::new())
    }

    fn page(&self, key: &K) -> usize {
        self.0
            .partition_point(|p| &p.last().unwrap().0 < key)
            .min(self.0.len().saturating_sub(1))
    }

    fn get(&self, key: &K) -> Option<&V> {
        let page = self.0.get(self.page(key))?;
        let j = page.binary_search_by(|(k, _)| k.cmp(key)).ok()?;
        Some(&page[j].1)
    }

    fn update(&mut self, key: K, make: impl FnOnce() -> V, replace: bool) -> (&mut V, bool) {
        let mut i = self.page(&key);
        if self.0.is_empty() {
            self.0.push(Vec::new());
        }
        let mut j = match self.0[i].binary_search_by(|(k, _)| k.cmp(&key)) {
            Ok(j) => {
                let slot = &mut self.0[i][j].1;
                if replace {
                    *slot = make();
                }
                return (slot, false);
            }
            Err(j) => j,
        };
        if self.0[i].len() == 128 {
            let upper = self.0[i].split_off(64);
            self.0.insert(i + 1, upper);
            if j >= 64 {
                i += 1;
                j -= 64;
            }
        }
        self.0[i].insert(j, (key, make()));
        (&mut self.0[i][j].1, true)
    }

    fn ensure(&mut self, key: K, make: impl FnOnce() -> V) -> &mut V {
        self.update(key, make, false).0
    }

    fn put(&mut self, key: K, value: V) -> bool {
        self.update(key, || value, true).1
    }

    fn pairs(self) -> impl Iterator<Item = (K, V)> {
        self.0.into_iter().flatten()
    }
}

type Trace = Vec<T>;
// One bit per observation. High words come first so key comparisons preserve
// the original unsigned ordering, including when a mask is used to break ties.
// All masks in one search have the same width. Unused high bits stay clear.
type Mask = Vec<u64>;

fn full_mask(n: usize) -> Mask {
    let mut words = vec![u64::MAX; n.div_ceil(64)];
    if n % 64 != 0 {
        words[0] = (1u64 << (n % 64)) - 1;
    }
    words
}
fn mark(words: &mut [u64], i: usize) {
    let j = words.len() - 1 - i / 64;
    words[j] |= 1u64 << (i % 64);
}
fn marked(words: &[u64], i: usize) -> bool {
    words[words.len() - 1 - i / 64] & (1u64 << (i % 64)) != 0
}
fn support(words: &[u64]) -> i32 {
    words.iter().map(|word| word.count_ones() as i32).sum()
}
fn intersection(a: &[u64], b: &[u64]) -> Mask {
    a.iter().zip(b).map(|(x, y)| x & y).collect()
}
fn difference(a: &[u64], b: &[u64]) -> Mask {
    a.iter().zip(b).map(|(x, y)| x & !y).collect()
}
fn split_key(mask: &Mask, all: &Mask) -> Mask {
    let opposite = difference(all, mask);
    if mask < &opposite {
        mask.clone()
    } else {
        opposite
    }
}

struct Cell {
    p: P,
    cost: i32,
    t: Trace,
    alt: P,
    fit: [Mask; 6],
    loss: [Vec<i64>; 6],
    debt: [i64; 6],
    relative: i64,
    tag: i32,
}
struct Lab<'a> {
    ys: &'a [Output],
    codes: Codes,
    xs: &'a [Input],
    goals: Vec<Trace>,
    active: Vec<usize>,
    pool: Vec<Cell>,
    index: Ordered<u64, usize>,
    fuel: usize,
    space: usize,
    cap: usize,
    deep: bool,
    separators: Vec<u8>,
}
fn target(x: &Input, y: &Output) -> Vec<T> {
    let mut del = T::new();
    let mut to = T::new();
    let mut data = T::new();
    for k in x.files.keys() {
        if !y.files.contains_key(k) {
            del.push(k.as_bytes().to_vec())
        }
    }
    for (k, v) in &y.files {
        if x.files.get(k) != Some(v) {
            to.push(k.as_bytes().to_vec());
            data.push(v.clone())
        }
    }
    vec![
        vec![dec(y.exit_code)],
        vec![y.stdout.clone()],
        vec![y.stderr.clone()],
        del,
        to,
        data,
    ]
}
fn fingerprint(t: &Trace) -> u64 {
    let mut s = 17u64;
    for a in t {
        s = s.wrapping_mul(1000003) ^ a.len() as u64;
        for r in a {
            s = s.wrapping_mul(1000033) ^ r.len() as u64;
            for &b in r {
                s = (s ^ b as u64).wrapping_mul(1099511628211)
            }
        }
    }
    s
}
// A complete file prediction has three interacting expressions. While
// proposing one term, hold the other two fixed. The first proposal uses
// the observed columns as scaffolding. Completed hypotheses always pay
// for all three rules and one patch to their actual resulting map.
fn file_result(x: &Input, del: &T, keys: &T, values: &T) -> Files {
    let mut f = x.files.clone();
    for k in del {
        if let Some(s) = chars(k) {
            f.remove(&s);
        }
    }
    let mut used = 0;
    for (i, k) in keys.iter().take(512).enumerate() {
        if let Some(s) = chars(k) {
            let v = values
                .get(if values.len() == 1 { 0 } else { i })
                .cloned()
                .unwrap_or_default();
            used += v.len();
            if used > 4194304 {
                break;
            }
            f.insert(s, v);
        }
    }
    f
}
fn residual(x: &Input, y: &Output, k: usize, t: &T, files: [&T; 3]) -> i64 {
    if k < 3 {
        let joined;
        let bytes = if t.len() == 1 {
            t[0].as_slice()
        } else {
            joined = flat(t);
            &joined
        };
        return match k {
            0 => status_bits(num(bytes).unwrap_or(0), y.exit_code),
            1 => patch(bytes, &y.stdout),
            _ => patch(bytes, &y.stderr),
        };
    }
    let f = file_result(
        x,
        if k == 3 { t } else { files[0] },
        if k == 4 { t } else { files[1] },
        if k == 5 { t } else { files[2] },
    );
    map_patch(&f, &y.files)
}
impl Cell {
    fn mdl(&self, k: usize) -> i64 {
        1 + self.cost as i64 + self.debt[k]
    }
    fn rank(&self) -> i64 {
        self.cost as i64 + self.relative
    }
}
fn weight(t: &Trace) -> usize {
    t.iter().map(|a| 1 + a.len() * 8 + size(a)).sum()
}
fn distinct(t: &Trace) -> bool {
    t.iter().skip(1).any(|a| a != &t[0])
}
fn sep_list(xs: &[Input], ys: &[Output]) -> Vec<u8> {
    let mut hist = [0i32; 256];
    let mut hits = [0i32; 256];
    for (x, y) in xs.iter().zip(ys) {
        for r in x
            .files
            .values()
            .take(8)
            .chain([&x.stdin, &y.stdout, &y.stderr])
            .chain(y.files.values().take(8))
        {
            let mut c = [0; 256];
            for &v in r.iter().take(4096) {
                c[v as usize] += 1
            }
            for k in 0..256 {
                if c[k] > 0 {
                    hist[k] += c[k].min(8);
                    hits[k] += 1
                }
            }
        }
    }
    let mut h: Vec<_> = (0..256).filter(|&k| hist[k] != 0).collect();
    h.sort_by_key(|&k| -(hits[k] * 3 + hist[k]));
    h.into_iter().take(18).map(|k| k as u8).collect()
}
impl<'a> Lab<'a> {
    fn new(xs: &'a [Input], ys: &'a [Output], deep: bool, book: &Book) -> Self {
        let mut goals = vec![Trace::new(); 6];
        for (x, y) in xs.iter().zip(ys) {
            for (k, v) in target(x, y).into_iter().enumerate() {
                goals[k].push(v)
            }
        }
        let active = (0..6)
            .filter(|&k| {
                goals[k]
                    .iter()
                    .any(|a| if k < 3 { size(a) > 0 } else { !a.is_empty() })
            })
            .collect();
        let size_hint = xs.iter().map(|x| mass(x)).max().unwrap_or(0);
        let fuel = if deep {
            36000
        } else {
            if xs.len() <= 2 {
                1400
            } else {
                5000
            }
        };
        Lab {
            xs,
            ys,
            codes: Codes::new(book),
            goals,
            active,
            pool: Vec::new(),
            index: Ordered::new(),
            fuel,
            space: if deep { 20000000 } else { 4000000 },
            cap: (2 * size_hint + 256).clamp(1024, 65536),
            deep,
            separators: sep_list(xs, ys),
        }
    }
    fn error(&self, k: usize, i: usize, t: &T) -> i64 {
        residual(
            &self.xs[i],
            &self.ys[i],
            k,
            t,
            [&self.goals[3][i], &self.goals[4][i], &self.goals[5][i]],
        )
    }
    fn intern(&mut self, t: Trace, p: P, cost: i32, tag: i32) -> usize {
        let cost = self.codes.extend(&p, tag, cost);
        let sig = fingerprint(&t);
        if let Some(&id) = self.index.get(&sig) {
            let q = &mut self.pool[id];
            if q.t == t && p != q.p {
                if cost < q.cost {
                    q.alt = q.p.clone();
                    q.cost = cost;
                    q.p = p;
                    q.tag = tag;
                } else if q.alt.is_empty() || cost < self.codes.term(&q.alt) && tag != q.tag {
                    q.alt = p
                }
            }
            return id;
        }
        let mut fit: [Mask; 6] = Default::default();
        let mut loss: [Vec<i64>; 6] = Default::default();
        let mut debt = [0i64; 6];
        let mut relative = i64::MAX;
        for &k in &self.active {
            fit[k] = vec![0; t.len().div_ceil(64)];
            let mut errors = Vec::with_capacity(t.len());
            for (i, a) in t.iter().enumerate() {
                let r = self.error(k, i, a);
                if r == 0 {
                    mark(&mut fit[k], i)
                }
                debt[k] += r;
                errors.push(r);
            }
            loss[k] = errors;
            // Compare across ports against the same empty-expression
            // model. All other ports make the same contribution.
            let base = self.pool.first().map_or(debt[k], |c| c.debt[k]);
            relative = relative.min(debt[k] - base);
        }
        if self.active.is_empty() {
            relative = 0
        }
        let id = self.pool.len();
        self.index.put(sig, id);
        self.space = self.space.saturating_sub(weight(&t));
        self.pool.push(Cell {
            p,
            cost,
            t,
            alt: P::new(),
            fit,
            loss,
            debt,
            relative,
            tag,
        });
        id
    }
    fn push(&mut self, o: &[i32], a: usize, b: usize) -> Option<usize> {
        let m = arity(o[0]);
        if m != 0 && (self.fuel == 0 || self.space == 0) {
            return None;
        }
        self.fuel = self.fuel.saturating_sub(1);
        let cost = price(o)
            + if m > 0 { self.pool[a].cost } else { 0 }
            + if m > 1 { self.pool[b].cost } else { 0 };
        if cost > 900 && m != 0 {
            return None;
        }
        let mut t = Vec::with_capacity(self.xs.len());
        let blank = T::new();
        let mut used = 0;
        for (i, x) in self.xs.iter().enumerate() {
            let aa = if m > 0 { &self.pool[a].t[i] } else { &blank };
            let bb = if m > 1 { &self.pool[b].t[i] } else { &blank };
            let v = step(o, aa, bb, x, self.cap);
            used += size(&v) + 8 * v.len();
            if m > 0 && (used > 180000 || v.len() > 8192 || size(&v) > self.cap) {
                return None;
            }
            t.push(v)
        }
        self.fuel = self.fuel.saturating_sub(used / 4000);
        let mut p = P::new();
        if m > 0 {
            p.extend_from_slice(&self.pool[a].p)
        }
        if m > 1 {
            p.extend_from_slice(&self.pool[b].p)
        }
        p.extend(instr(o));
        if p.len() > 512 {
            return None;
        }
        Some(self.intern(t, p, cost, o[0]))
    }
    fn rank(&self, ids: Vec<usize>, limit: usize) -> Vec<usize> {
        let mut v = ids;
        v.sort_by_key(|&i| self.pool[i].rank());
        v.truncate(limit);
        v
    }
    fn initial(&mut self) {
        let roots: Vec<_> = (0..4).map(|i| self.push(&[i], 0, 0).unwrap()).collect();
        self.push(&[4], 0, 0);
        self.push(&[4, 48], 0, 0);
        for &a in &roots[2..] {
            let n = self.pool[a]
                .t
                .iter()
                .map(|t| t.len())
                .max()
                .unwrap_or(0)
                .min(12);
            for j in 0..n {
                self.push(&[15, j as i32, j as i32 + 1], a, 0);
            }
            self.push(&[15, -1, 0], a, 0);
        }
        let stop = self.pool.len();
        for i in 1..stop {
            if self.xs.iter().any(|x| !x.files.is_empty()) {
                self.push(&[16], i, 0);
            }
        }
        let mut literals = Ordered::new();
        for &k in &self.active {
            for a in &self.goals[k] {
                for r in a.iter().take(6) {
                    if !r.is_empty() && r.len() <= 256 {
                        literals.put(r.clone(), ());
                    }
                }
            }
        }
        let mut cs: Vec<_> = literals.pairs().collect();
        cs.sort_by_cached_key(|(v, _)| {
            let t = vec![v.clone()];
            let residual = self
                .active
                .iter()
                .map(|&k| {
                    (0..self.xs.len())
                        .map(|i| self.error(k, i, &t))
                        .sum::<i64>()
                        - self.pool[0].debt[k]
                })
                .min()
                .unwrap_or(0);
            price(&constant(v)) as i64 + residual
        });
        for (v, _) in cs.into_iter().take(36) {
            self.push(&constant(&v), 0, 0);
        }
        for b in self.separators.clone() {
            self.push(&[4, b as i32], 0, 0);
        }
    }
    fn unary(&mut self, a: usize, wide: bool) {
        if self.fuel == 0 || self.space == 0 {
            return;
        }
        let c = &self.pool[a];
        if matches!(c.tag, 0 | 4) {
            return;
        }
        let t = &c.t;
        let many = t.iter().any(|v| v.len() > 1);
        let void = t.iter().flatten().any(|r| r.is_empty());
        let digits = t.iter().flatten().any(|r| num(r).is_some());
        let one = t.iter().flatten().all(|r| r.len() <= 1);
        let mut plan = vec![vec![12], vec![13]];
        if void {
            plan.push(vec![25])
        }
        if digits {
            plan.push(vec![17]);
            plan.push(vec![19, 0]);
        }
        if one {
            plan.push(vec![19, 1])
        }
        if wide && self.xs.iter().any(|x| !x.files.is_empty()) {
            plan.push(vec![16])
        }
        if many {
            plan.extend([
                vec![10],
                vec![14],
                vec![15, 0, 1],
                vec![15, -1, 0],
                vec![15, 1, 0],
                vec![15, 0, -1],
            ]);
            if wide {
                if t.iter().map(|rows| rows.len() * rows.len()).sum::<usize>() <= 160000 {
                    for extent in 0..=1 {
                        for cmp in 0..=1 {
                            plan.push(vec![18, extent, cmp]);
                        }
                    }
                }
                for j in 1..=3 {
                    plan.push(vec![15, j, j + 1]);
                    plan.push(vec![15, 0, j + 1]);
                    plan.push(vec![15, j + 1, 0])
                }
            }
            for &d in self.separators.iter().take(if wide { 12 } else { 4 }) {
                plan.push(vec![10, d as i32])
            }
        }
        if !one && t.iter().map(|v| size(v)).sum::<usize>() < 8192 {
            plan.push(vec![11]);
            let mut seen = [false; 256];
            for &v in t.iter().flatten().flatten() {
                seen[v as usize] = true
            }
            for &d in self.separators.iter().take(if wide { 18 } else { 6 }) {
                if seen[d as usize] {
                    plan.push(vec![11, d as i32])
                }
            }
        }
        for o in plan {
            self.push(&o, a, 0);
        }
    }
    fn pair(&mut self, op: &[i32], a: usize, b: usize, scalar: Option<i32>) {
        self.push(op, a, b);
        if let Some(side) = scalar {
            let mut explicit = vec![52, op[0], side];
            explicit.extend_from_slice(&op[1..]);
            self.push(&explicit, a, b);
        }
    }
    fn binary(&mut self, a: usize, b: usize, wide: bool) {
        if self.fuel == 0 || self.space == 0 {
            return;
        }
        let u = &self.pool[a];
        let v = &self.pool[b];
        if u.tag == 0 || v.tag == 0 || (u.tag == 4 && v.tag == 4) {
            return;
        }
        let many = u.t.iter().any(|t| t.len() > 1);
        let right = v.t.iter().flatten().any(|r| num(r).is_some());
        let left = u.t.iter().flatten().any(|r| num(r).is_some());
        // Offer broadcast only when the examples distinguish it from zip.
        let scalar = if many && v.t.iter().all(|t| t.len() == 1) {
            Some(1)
        } else if u.t.iter().all(|t| t.len() == 1) && v.t.iter().any(|t| t.len() > 1) {
            Some(0)
        } else {
            None
        };
        self.pair(&[40], a, b, scalar);
        if wide {
            self.push(&[49], a, b);
        }
        if left && right {
            for op in 41..=44 {
                self.pair(&[op], a, b, scalar);
            }
        }
        if many && right && wide {
            for k in 0..3 {
                self.push(&[50, k], a, b);
            }
        }
        if many && wide {
            for op in [45, 46] {
                for k in 0..=1 {
                    self.pair(&[op, k], a, b, scalar);
                }
            }
        }
    }
}

// Unstitch a target in both directions. The missing half is a fresh synthesis task.
// Use row concatenation for streams, or pointwise concatenation for a file column.
struct Need {
    k: usize,
    y: Trace,
    a: usize,
    right: bool,
    score: i64,
}
fn peel(t: &Trace, y: &Trace, k: usize, right: bool) -> Option<Trace> {
    let mut rest = Trace::new();
    let mut used = false;
    for (a, b) in t.iter().zip(y) {
        if b.len() != 1 {
            return None;
        }
        if k >= 3 && a.len() != 1 {
            return None;
        }
        let m = size(a);
        let r = &b[0];
        if m > r.len() {
            return None;
        }
        let s = if right { &r[r.len() - m..] } else { &r[..m] };
        if !a.iter().flatten().eq(s.iter()) {
            return None;
        }
        used |= m > 0;
        rest.push(vec![if right {
            r[..r.len() - m].to_vec()
        } else {
            r[m..].to_vec()
        }])
    }
    if !used || rest.iter().all(|a| a[0].is_empty()) {
        return None;
    }
    Some(rest)
}
fn attach(l: &mut Lab, d: &Need, id: usize) -> Option<usize> {
    if d.a == 0 {
        return Some(id);
    }
    let (a, b) = if d.right { (id, d.a) } else { (d.a, id) };
    l.push(&[if d.k < 3 { 49 } else { 40 }], a, b)
}
fn needs(l: &mut Lab) -> Vec<Need> {
    let mut wants = Vec::new();
    let mut ids: Vec<_> = (1..l.pool.len()).collect();
    ids.sort_by_key(|&i| l.pool[i].cost);
    let mut exact = Ordered::new();
    for &id in &ids {
        let a = &l.pool[id];
        if a.t.iter().all(|t| t.len() == 1) {
            exact.ensure(fingerprint(&a.t), || id);
        } else if a.relative <= 0 {
            let t: Trace = a.t.iter().map(|v| vec![flat(v)]).collect();
            exact.ensure(fingerprint(&t), || id);
        }
    }
    for k in l.active.clone() {
        let y = &l.goals[k];
        if !distinct(y) && (k == 0 || y.iter().all(|t| size(t) < 2)) {
            continue;
        }
        if weight(y) > 32768 {
            continue;
        }
        let mut sub = Vec::new();
        let mut done = Ordered::new();
        for &id in &ids {
            let c = &l.pool[id];
            if c.cost > 160 && c.tag != 4 {
                continue;
            }
            for right in [true, false] {
                if let Some(t) = peel(&c.t, y, k, right) {
                    let key = fingerprint(&t);
                    if done.put(key, ()) {
                        sub.push(Need {
                            k,
                            y: t,
                            a: id,
                            right,
                            score: c.mdl(k),
                        });
                    }
                }
            }
            if sub.len() > 64 {
                break;
            }
        }
        sub.sort_by_key(|d| d.score);
        wants.push(Need {
            k,
            y: y.clone(),
            a: 0,
            right: false,
            score: l.pool[0].mdl(k),
        });
        for d in sub.into_iter().take(if l.deep { 18 } else { 5 }) {
            let mut hit = exact.get(&fingerprint(&d.y)).copied();
            if hit.is_none() && !distinct(&d.y) && d.y[0][0].len() < 96 {
                hit = l.push(&constant(&d.y[0][0]), 0, 0)
            }
            if let Some(i) = hit {
                attach(l, &d, i);
            }
            wants.push(d);
        }
    }
    wants
}

// Obtain local teaching signals by inverting map and deletion. An incompatible
// example is left to the outer program selector. All candidates are run forward.
fn labels(t: &Trace, y: &Trace, kind: i32, sep: i32, debt: &[i64]) -> Option<(i64, Vec<(W, i32)>)> {
    let mut d = Vec::new();
    let mut remaining = debt.iter().sum::<i64>();
    for (index, (a, b)) in t.iter().zip(y).enumerate() {
        if a.is_empty() || b.is_empty() {
            continue;
        }
        let n = d.len();
        let mut good = true;
        if kind == 22 {
            let tmp;
            let target = if sep >= 0 {
                tmp = pieces(b, &[sep as u8], 256);
                &tmp
            } else {
                b
            };
            if a.len() != target.len() {
                continue;
            }
            for (i, v) in target.iter().enumerate() {
                if let Some(h) = num(v) {
                    d.push((pins(a, i, 0, true), h))
                } else {
                    good = false;
                    break;
                }
            }
        } else {
            let len = size(a);
            let m = size(b);
            if m > len || (kind == 20 && m != len) || len == 0 || len > 4096 {
                continue;
            }
            let r = flat(b);
            let mut u = 0;
            for (i, v) in a.iter().enumerate() {
                if kind == 23 {
                    let yes = r[u..].starts_with(v);
                    d.push((pins(a, i, 0, true), yes as i32));
                    if yes {
                        u += v.len()
                    }
                } else {
                    for (j, &c) in v.iter().enumerate() {
                        let yes = kind == 20 || r.get(u) == Some(&c);
                        let h = if kind == 20 { r[u] as i32 } else { yes as i32 };
                        d.push((pins(a, i, j, false), h));
                        if yes {
                            u += 1
                        }
                    }
                }
            }
            good = u == r.len();
        }
        if !good {
            d.truncate(n)
        } else {
            remaining -= debt[index];
        }
        if d.len() > 4096 {
            break;
        }
    }
    if d.len() < 2 || d.iter().all(|a| a.1 == d[0].1) {
        return None;
    }
    if kind == 20 && d.iter().all(|(w, y)| w[0] == *y) {
        return None;
    }
    if d.len() > 1024 {
        let step = d.len() / 900;
        d = d.into_iter().step_by(step).take(1024).collect()
    }
    Some((remaining, d))
}
fn grow_nets(l: &mut Lab, wants: &[Need]) {
    let mut order: Vec<_> = (1..l.pool.len())
        .filter(|&i| {
            let a = &l.pool[i];
            a.tag != 4 && a.cost < 100 && weight(&a.t) < 18000
        })
        .collect();
    order.sort_by_key(|&i| l.pool[i].rank());
    order.truncate(if l.deep { 88 } else { 22 });
    let mut queue = Vec::new();
    let mut unique = Ordered::new();
    for (j, d) in wants.iter().enumerate().take(if l.deep { 46 } else { 14 }) {
        if d.k == 0 && !distinct(&d.y) {
            continue;
        }
        if d.a != 0 && !distinct(&d.y) {
            continue;
        }
        for &id in &order {
            let c = &l.pool[id];
            let many = c.t.iter().any(|a| a.len() > 1);
            let mut plan = vec![(20, -1), (21, -1), (22, -1)];
            if many {
                plan.push((23, -1));
                if j < 8 {
                    for &s in l.separators.iter().take(8) {
                        if c.t.iter().zip(&d.y).any(|(a, b)| {
                            a.len() > 1
                                && b.iter().flatten().filter(|&&v| v == s).count() + 1 == a.len()
                        }) {
                            plan.push((22, s as i32));
                        }
                    }
                }
            }
            // Before the weights exist, estimate the remaining bill. Give
            // compatible rows an optimistic zero repair cost. Keep the
            // current partial program's repair costs on the other rows.
            let mut assembled = Vec::new();
            let mut base = c.cost;
            if d.a != 0 {
                let link = if d.k < 3 { 49 } else { 40 };
                let part = &l.pool[d.a];
                base += part.cost + price(&[link]);
                for (i, x) in l.xs.iter().enumerate() {
                    let (a, b) = if d.right {
                        (&c.t[i], &part.t[i])
                    } else {
                        (&part.t[i], &c.t[i])
                    };
                    assembled.push(l.error(d.k, i, &step(&[link], a, b, x, l.cap)));
                }
            }
            let debt = if d.a == 0 { &c.loss[d.k] } else { &assembled };
            for (kind, sep) in plan {
                if let Some((remaining, data)) = labels(&c.t, &d.y, kind, sep, debt) {
                    let key = (kind, data.clone());
                    if !unique.put(key, ()) {
                        continue;
                    }
                    let join = if sep < 0 { 0 } else { price(&[10, sep]) };
                    let estimate = remaining - l.pool[0].debt[d.k] + (base + join) as i64;
                    queue.push((estimate, id, j, kind, sep, data))
                }
            }
        }
    }
    queue.sort_by_key(|a| a.0);
    let limit = if l.deep { 100 } else { 12 };
    for (_, id, j, kind, sep, d) in queue.into_iter().take(limit) {
        for (_, op) in circuits(&d, kind, l.deep) {
            let Some(mut a) = l.push(&op, id, 0) else {
                return;
            };
            if sep >= 0 {
                if let Some(q) = l.push(&[10, sep], a, 0) {
                    a = q
                }
            }
            attach(l, &wants[j], a);
        }
    }
}
// Test type-compatible wiring, independent of how either side was discovered.
fn relational(l: &mut Lab, ids: &[usize]) {
    let mut by_shape = Ordered::<Vec<usize>, Vec<usize>>::new();
    for (i, c) in l.pool.iter().enumerate() {
        if c.t.iter().all(|a| a.len() < 2 || a.len() > 160) {
            continue;
        }
        if c.t.iter().flatten().all(|v| num(v).is_some()) {
            by_shape
                .ensure(c.t.iter().map(|a| a.len()).collect(), Vec::new)
                .push(i);
        }
    }
    for &a in ids {
        let shape: Vec<_> = l.pool[a].t.iter().map(|v| v.len()).collect();
        if let Some(v) = by_shape.get(&shape) {
            for &h in v.iter().take(14) {
                l.push(&[48], a, h);
                for k in 0..2 {
                    l.push(&[47, k], a, h);
                }
            }
        }
    }
}

// Parse several strings at once. A word advances each cursor by its own
// length, which can differ between observations. A literal advances all
// cursors equally. Merge paths meeting at the same vector of cursors.
fn spell(l: &mut Lab, k: usize) {
    if k != 1 && k != 2 && k != 5 {
        return;
    }
    let y = &l.goals[k];
    if !distinct(y) || y.iter().any(|t| t.len() != 1) || weight(y) > 24000 {
        return;
    }
    let all: Vec<_> = (0..y.len()).collect();
    let messages: Vec<_> = all
        .iter()
        .copied()
        .filter(|&i| !y[i][0].is_empty())
        .collect();
    spell_rows(l, k, &all);
    // A guarded leaf need only explain the messages. The guard itself
    // must still be synthesized and paid for on the full observations.
    if k < 3 && messages.len() >= 2 && 2 * messages.len() < all.len() {
        spell_rows(l, k, &messages);
    }
}
fn spell_rows(l: &mut Lab, k: usize, rows: &[usize]) {
    let y: Vec<_> = rows.iter().map(|&i| &l.goals[k][i]).collect();
    // A completed parse must improve on the best leaf on these rows.
    let mut limit = l
        .pool
        .iter()
        .map(|c| {
            if rows.len() == l.xs.len() {
                c.mdl(k) - 1
            } else {
                c.cost as i64 + rows.iter().map(|&i| c.loss[k][i]).sum::<i64>()
            }
        })
        .min()
        .unwrap_or(600)
        .min(i32::MAX as i64) as i32;
    if limit < 26 {
        return;
    }
    let mut ids: Vec<_> = (1..l.pool.len())
        .filter(|&i| {
            let c = &l.pool[i];
            c.cost < limit && c.cost < 156 && c.tag != 4 && distinct(&c.t)
        })
        .collect();
    ids.sort_by_key(|&i| l.pool[i].cost);
    let goal: Vec<_> = y.iter().map(|r| r[0].len()).collect();
    let anchor = (0..y.len()).max_by_key(|&i| goal[i]).unwrap();
    let mut words = Vec::new();
    let mut unique = Ordered::new();
    let mut scanned = 0;
    for id in ids.into_iter().take(2600) {
        let t = &l.pool[id].t;
        if k == 5 && t.iter().any(|a| a.len() != 1) {
            continue;
        }
        if rows.iter().zip(&goal).any(|(&i, &n)| size(&t[i]) > n) {
            continue;
        }
        let r = flat(&t[rows[anchor]]);
        scanned += r.len() * goal[anchor];
        if scanned > 6000000 {
            break;
        }
        if !r.is_empty() && !y[anchor][0].windows(r.len()).any(|v| v == r) {
            continue;
        }
        let word: T = rows.iter().map(|&i| flat(&t[i])).collect();
        if word.iter().all(|row| row == &word[0]) || !unique.put(word.clone(), ()) {
            continue;
        }
        words.push((id, word));
        if words.len() >= 320 {
            break;
        }
    }
    let mut front = vec![(0, vec![0usize; y.len()], P::new())];
    let mut seen = Ordered::<Vec<usize>, i32>::new();
    let mut answer = P::new();
    let link = if k == 5 { 40 } else { 49 };
    for _ in 0..8 {
        let mut layer = Vec::new();
        for (cost, pos, p) in front {
            let mut extend = |new: Vec<usize>, q: &[i32], word_cost: i32| {
                let plain = cost + word_cost + if p.is_empty() { 0 } else { price(&[link]) };
                let mut path = p.clone();
                path.extend(q);
                if !p.is_empty() {
                    path.extend([1, link]);
                }
                let value = if p.is_empty() {
                    plain
                } else {
                    l.codes.extend(&path, link, plain)
                };
                if value >= limit || seen.get(&new).is_some_and(|&c| c <= value) {
                    return;
                }
                if path.len() > 512 {
                    return;
                }
                if new == goal {
                    limit = value;
                    answer = path;
                    return;
                }
                seen.put(new.clone(), value);
                layer.push((value, new, path));
            };
            for (id, word) in &words {
                if word
                    .iter()
                    .enumerate()
                    .all(|(i, r)| y[i][0][pos[i]..].starts_with(r))
                {
                    let new = pos.iter().zip(word).map(|(n, r)| n + r.len()).collect();
                    extend(new, &l.pool[*id].p, l.pool[*id].cost);
                }
            }
            let r = &y[anchor][0][pos[anchor]..];
            for i in 1..=r.len().min(48) {
                if !pos
                    .iter()
                    .enumerate()
                    .all(|(j, &u)| y[j][0][u..].starts_with(&r[..i]))
                {
                    break;
                }
                let op = constant(&r[..i]);
                extend(pos.iter().map(|v| v + i).collect(), &instr(&op), price(&op));
            }
        }
        if layer.is_empty() {
            break;
        }
        layer.sort_by_cached_key(|(c, pos, _)| {
            *c as i64
                + pos
                    .iter()
                    .enumerate()
                    .map(|(i, &end)| {
                        let r = &y[i][0];
                        if k < 3 {
                            patch(&r[..end], r)
                        } else {
                            l.error(k, rows[i], &vec![r[..end].to_vec()])
                        }
                    })
                    .sum::<i64>()
        });
        layer.truncate(20);
        front = layer;
    }
    if !answer.is_empty() {
        let t = l.xs.iter().map(|x| exec(&answer, x, l.cap)).collect();
        l.intern(t, answer, limit, link);
    }
}

struct Test {
    mask: Mask,
    cost: i64,
    p: P,
}
fn tests(l: &Lab, all: &Mask) -> Vec<Test> {
    let mut table = Ordered::<Mask, Test>::new();
    let mut ids: Vec<_> = (1..l.pool.len())
        .filter(|&i| l.pool[i].cost <= 55 && distinct(&l.pool[i].t))
        .collect();
    ids.sort_by_key(|&i| l.pool[i].cost);
    for id in ids.into_iter().take(if l.deep { 180 } else { 45 }) {
        let c = &l.pool[id];
        let mut kinds = vec![vec![24, 0], vec![24, 1]];
        let mut seen = Ordered::new();
        for t in &c.t {
            if t.len() < 32 {
                for op in [2, 3] {
                    let v = vec![24, op, t.len() as i32];
                    if seen.put(v.clone(), ()) {
                        kinds.push(v)
                    }
                }
            }
            if c.cost <= 25 {
                for r in t.iter().take(8) {
                    if r.len() > 24 {
                        continue;
                    }
                    let mut v = vec![24, if t.len() > 1 { 5 } else { 4 }];
                    v.extend(r.iter().map(|&v| v as i32));
                    if seen.put(v.clone(), ()) {
                        kinds.push(v)
                    }
                }
            }
            if kinds.len() > 60 {
                break;
            }
        }
        for op in kinds {
            let mut mask = vec![0; all.len()];
            let blank = Vec::new();
            for (i, t) in c.t.iter().enumerate() {
                if !step(&op, t, &blank, &l.xs[i], l.cap).is_empty() {
                    mark(&mut mask, i)
                }
            }
            if support(&mask) == 0 || &mask == all {
                continue;
            }
            let key = split_key(&mask, all);
            let cost = 1 + (c.cost + price(&op)) as i64;
            if table.get(&key).map_or(true, |a| cost < a.cost) {
                let mut p = c.p.clone();
                p.extend(instr(&op));
                table.put(key, Test { mask, cost, p });
            }
        }
    }
    let mut v: Vec<_> = table.pairs().map(|(_, t)| t).collect();
    v.sort_by_key(|q| q.cost);
    v.truncate(if l.deep { 144 } else { 48 });
    v
}
struct Plan {
    cost: i64,
    p: P,
    alt: P,
}
fn fork(t: &Test, y: &[i32], n: &[i32]) -> P {
    let mut a = vec![t.p.len() as i32, y.len() as i32];
    a.extend(&t.p);
    a.extend(y);
    a.extend(n);
    a
}
struct Leaf {
    id: usize,
    errors: Vec<i64>,
}
fn single(l: &Lab, leaves: &[Leaf], mask: &[u64]) -> Plan {
    let mut best = (i64::MAX, 0);
    let mut second = (i64::MAX, 0);
    for leaf in leaves {
        let id = leaf.id;
        let mut cost = 1 + l.pool[id].cost as i64;
        for (word, &active) in mask.iter().rev().enumerate() {
            let mut row = active;
            while row != 0 {
                let i = word * 64 + row.trailing_zeros() as usize;
                cost += leaf.errors[i];
                row &= row - 1;
            }
            if cost >= second.0 {
                break;
            }
        }
        if cost < best.0 {
            second = best;
            best = (cost, id)
        } else if cost < second.0 {
            second = (cost, id)
        }
    }
    let c = &l.pool[best.1];
    let mut p = vec![0];
    p.extend(&c.p);
    let mut alt = vec![0];
    if c.alt.is_empty() {
        alt.extend(&l.pool[second.1].p)
    } else {
        alt.extend(&c.alt)
    }
    Plan {
        p,
        alt,
        cost: best.0,
    }
}
fn choose(
    l: &Lab,
    leaves: &[Leaf],
    ts: &[Test],
    mask: &Mask,
    depth: usize,
    cache: &mut Ordered<Mask, Plan>,
) -> Plan {
    let base = cache.ensure(mask.clone(), || single(l, leaves, mask));
    let mut win = Plan {
        cost: base.cost,
        p: base.p.clone(),
        alt: base.alt.clone(),
    };
    if depth == 0 || support(mask) < 2 || win.cost <= 21 {
        return win;
    }
    let mut pairs = Vec::new();
    for (i, t) in ts.iter().enumerate() {
        let m = intersection(&t.mask, mask);
        if support(&m) == 0 || &m == mask || t.cost + 14 >= win.cost {
            continue;
        }
        let other = difference(mask, &m);
        let a = cache.ensure(m.clone(), || single(l, leaves, &m)).cost;
        let b = cache
            .ensure(other.clone(), || single(l, leaves, &other))
            .cost;
        pairs.push((t.cost + a + b, i));
    }
    pairs.sort_unstable();
    for (estimate, i) in pairs.into_iter().take(if depth == 1 { 1 } else { 4 }) {
        let t = &ts[i];
        if t.cost >= win.cost || (depth == 1 && estimate >= win.cost) {
            continue;
        }
        let m = intersection(&t.mask, mask);
        let a = choose(l, leaves, ts, &m, depth - 1, cache);
        let b = choose(l, leaves, ts, &difference(mask, &m), depth - 1, cache);
        let cost = t.cost + a.cost + b.cost;
        if cost < win.cost {
            let alt = fork(t, &a.alt, &b.alt);
            win = Plan {
                cost,
                p: fork(t, &a.p, &b.p),
                alt,
            };
        }
    }
    win
}
type Model = Vec<P>;

// Two incomplete explanations can teach a routing circuit. A point votes
// only when exactly one explanation succeeds. Agreement is a don't-care,
// as is joint failure. Run the learned router on the full trace before pricing it.
fn arbitrate(l: &Lab, ts: &mut Vec<Test>, all: &Mask) {
    if l.xs.len() < 5 {
        return;
    }
    let mut seen = Ordered::new();
    for t in ts.iter() {
        seen.put(split_key(&t.mask, all), t.cost);
    }
    let mut sources: Vec<_> = (1..l.pool.len())
        .filter(|&i| {
            let c = &l.pool[i];
            c.cost <= 34 && c.t.iter().all(|a| a.len() == 1) && distinct(&c.t)
        })
        .collect();
    sources.sort_by_key(|&i| l.pool[i].cost);
    sources.truncate(if l.deep { 18 } else { 6 });
    let mut choices = Vec::new();
    for &k in &l.active {
        let mut cheapest = Ordered::<&Mask, usize>::new();
        let mut cap = i64::MAX;
        for (id, c) in l.pool.iter().enumerate() {
            cap = cap.min(c.mdl(k));
            let m = &c.fit[k];
            if support(m) >= 2 && m != all {
                let old = cheapest.ensure(m, || id);
                if c.mdl(k) < l.pool[*old].mdl(k) {
                    *old = id
                }
            }
        }
        let mut v: Vec<_> = cheapest.pairs().map(|(_, id)| id).collect();
        v.sort_by_key(|&id| l.pool[id].mdl(k));
        v.truncate(12);
        for (j, &id) in v.iter().enumerate() {
            let a = &l.pool[id];
            for &other in &v[..j] {
                let b = &l.pool[other];
                let pos = difference(&a.fit[k], &b.fit[k]);
                let neg = difference(&b.fit[k], &a.fit[k]);
                if support(&pos) < 2 || support(&neg) < 2 {
                    continue;
                }
                // Optimistic bound before the router exists. Even a perfect
                // selector must pay for both leaves and the better patch at
                // every row. The synthesized test is charged in choose.
                let residual = a.loss[k]
                    .iter()
                    .zip(&b.loss[k])
                    .map(|(x, y)| *x.min(y))
                    .sum::<i64>();
                let bound = 3 + (a.cost + b.cost) as i64 + residual;
                if bound < cap {
                    choices.push((bound - cap, pos, neg))
                }
            }
        }
    }
    choices.sort_unstable();
    choices.dedup();
    for (_, pos, neg) in choices.into_iter().take(if l.deep { 10 } else { 2 }) {
        for &id in &sources {
            let c = &l.pool[id];
            let points: Vec<_> =
                c.t.iter()
                    .enumerate()
                    .filter_map(|(i, t)| {
                        let positive = marked(&pos, i);
                        if !positive && !marked(&neg, i) {
                            None
                        } else {
                            Some((pins(t, 0, 0, true), positive as i32))
                        }
                    })
                    .collect();
            for (_, o) in circuits(&points, 23, false).into_iter().take(2) {
                let mut mask = vec![0; all.len()];
                for (i, t) in c.t.iter().enumerate() {
                    if pulse(&o[1..], pins(t, 0, 0, true)) != 0 {
                        mark(&mut mask, i)
                    }
                }
                if mask
                    .iter()
                    .zip(&pos)
                    .zip(&neg)
                    .any(|((&m, &p), &n)| m & p != p || m & n != 0)
                {
                    continue;
                }
                let key = split_key(&mask, all);
                let mut p = c.p.clone();
                p.extend(instr(&o));
                let cost = 1 + l.codes.extend(&p, o[0], c.cost + price(&o)) as i64;
                if seen.get(&key).map_or(true, |&v| cost < v) {
                    ts.push(Test { mask, cost, p });
                    seen.put(key, cost);
                }
            }
        }
    }
}
// Equal exact-match masks can have very different repair costs.
// Only merge leaves when their per-observation bills are identical.
fn shortlist(l: &Lab, k: usize) -> Vec<usize> {
    let mut best = Ordered::<&[i64], usize>::new();
    for (id, c) in l.pool.iter().enumerate() {
        let old = best.ensure(&c.loss[k], || id);
        if c.cost < l.pool[*old].cost {
            *old = id
        }
    }
    let mut ids: Vec<_> = best.pairs().map(|(_, id)| id).collect();
    ids.sort_by_key(|&i| l.pool[i].mdl(k));
    // The empty candidate's repairs identify the rows that carry bytes.
    // Retain potential guarded messages before ranking on the full trace.
    let mut extra = Vec::new();
    if k == 1 || k == 2 {
        extra.push(0);
        let rows: Vec<_> = (0..l.xs.len())
            .filter(|&i| l.pool[0].loss[k][i] != 0)
            .collect();
        if ids.len() > 240 && rows.len() * 2 < l.xs.len() {
            let mut branch = ids.clone();
            branch.sort_by_cached_key(|&id| {
                let c = &l.pool[id];
                c.cost as i64 + rows.iter().map(|&i| c.loss[k][i]).sum::<i64>()
            });
            extra.extend(branch.into_iter().take(16));
        }
    }
    ids.truncate(240);
    for id in extra {
        if !ids.contains(&id) {
            ids.push(id)
        }
    }
    ids
}
// Symmetric costs rule out a constant on a mostly silent stream. A
// variable term could still buy a few long matches with many short false
// alarms. Reject a whole rule that misses every silent observation when
// silence is the majority. Individual branch leaves remain unrestricted.
fn always_spurious(xs: &[Input], ys: &[Output], k: usize, rule: &[i32]) -> bool {
    if !(k == 1 || k == 2) {
        return false;
    }
    let quiet = |y: &Output| {
        if k == 1 {
            y.stdout.is_empty()
        } else {
            y.stderr.is_empty()
        }
    };
    ys.iter().filter(|y| quiet(y)).count() > ys.len() / 2
        && xs
            .iter()
            .zip(ys)
            .filter(|(_, y)| quiet(y))
            .all(|(x, _)| size(&exec(leaf(rule, x), x, 4194304)) > 0)
}
fn bill(l: &Lab, m: &Model, k: usize) -> i64 {
    let last = if k < 3 { k + 1 } else { 6 };
    let code = m[k..last]
        .iter()
        .map(|p| l.codes.rule(p) as i64)
        .sum::<i64>();
    code + l
        .xs
        .iter()
        .zip(l.ys)
        .map(|(x, y)| correction(&predict(x, m), y, k))
        .sum::<i64>()
}
fn select(l: &Lab) -> (Model, Model) {
    let mask = full_mask(l.xs.len());
    let mut ts = tests(l, &mask);
    arbitrate(l, &mut ts, &mask);
    let mut model = vec![vec![0, 1, 0]; 6];
    let mut rivals = model.clone();
    let depth = if l.deep { 4 } else { 2 };
    let mut lists = vec![Vec::new(); 6];
    for &k in &l.active {
        let ids = shortlist(l, k);
        let leaves: Vec<_> = ids
            .iter()
            .map(|&id| Leaf {
                id,
                errors: l.pool[id].loss[k].clone(),
            })
            .collect();
        let q = choose(l, &leaves, &ts, &mask, depth, &mut Ordered::new());
        if always_spurious(l.xs, l.ys, k, &q.p) {
            rivals[k] = q.p;
        } else {
            model[k] = q.p;
            rivals[k] = q.alt;
        }
        lists[k] = ids;
    }
    if l.active.iter().any(|&k| k >= 3) {
        // Reprice the same candidate leaves with their actual partners.
        // The conditional pass is only a proposal. Never add three repairs
        // for one file map, and never trade away a cheaper complete plan.
        let mut best = bill(l, &model, 3);
        let mut empty = model.clone();
        for p in &mut empty[3..] {
            *p = vec![0, 1, 0]
        }
        for k in 3..6 {
            if lists[k].is_empty() {
                continue;
            }
            let ports: Vec<Trace> = (3..6)
                .map(|j| {
                    l.xs.iter()
                        .map(|x| exec(leaf(&model[j], x), x, 4194304))
                        .collect()
                })
                .collect();
            if (3..6).all(|j| j == k || ports[j - 3] == l.goals[j]) {
                continue;
            }
            let leaves: Vec<_> = lists[k]
                .iter()
                .map(|&id| {
                    let errors =
                        l.xs.iter()
                            .enumerate()
                            .map(|(i, x)| {
                                residual(
                                    x,
                                    &l.ys[i],
                                    k,
                                    &l.pool[id].t[i],
                                    [&ports[0][i], &ports[1][i], &ports[2][i]],
                                )
                            })
                            .collect();
                    Leaf { id, errors }
                })
                .collect();
            let q = choose(l, &leaves, &ts, &mask, depth, &mut Ordered::new());
            let mut candidate = model.clone();
            candidate[k] = q.p;
            let score = bill(l, &candidate, 3);
            if score < best {
                best = score;
                model = candidate;
                rivals[k] = q.alt
            }
        }
        if bill(l, &empty, 3) < best {
            rivals[3..].clone_from_slice(&model[3..]);
            model = empty;
        }
    }
    (model, rivals)
}

// Library elements are executable open terms. Opcode 5 is a bound hole.
// Counts affect the call price. Expansion, including in the final source, is exact.
type Book = Vec<(i32, P)>;
fn parts(p: &[i32], out: &mut Vec<P>) {
    if p[0] == 0 {
        out.push(p[1..].to_vec());
        return;
    }
    let n = p[0] as usize + 2;
    out.push(p[2..n].to_vec());
    parts(&p[n..n + p[1] as usize], out);
    parts(&p[n + p[1] as usize..], out)
}
fn mine(book: &mut Book, m: &Model) {
    let mut codes = Vec::new();
    for p in m {
        parts(p, &mut codes)
    }
    let mut more = Ordered::new();
    for p in codes {
        let v = ops(&p);
        if v.len() > 80 {
            continue;
        }
        let mut start = Vec::<usize>::new();
        let mut stack = Vec::new();
        for (i, o) in v.iter().enumerate() {
            let mut at = i;
            for _ in 0..arity(o[0]) {
                at = stack.pop().unwrap()
            }
            start.push(at);
            stack.push(at);
            if at == i || o[0] == 24 {
                continue;
            }
            for end in at..i {
                let mut f = P::new();
                for (j, part) in v.iter().enumerate().take(i + 1).skip(at) {
                    if j == end {
                        f.extend([1, 5])
                    } else if j < start[end] || j > end {
                        if part[0] == 4 && part.len() > 5 {
                            f.clear();
                            break;
                        }
                        f.extend(instr(part))
                    }
                }
                if !f.is_empty() && f.len() <= 128 {
                    let value = bits(&f) - price(&[5]);
                    if value >= 6 {
                        more.put(f, ());
                    }
                }
            }
        }
    }
    for (p, ()) in more.pairs() {
        if let Some(t) = book.iter_mut().find(|a| a.1 == p) {
            t.0 = (t.0 + 1).min(10000)
        } else {
            book.push((1, p))
        }
    }
    book.sort_by_key(|(n, p)| -(*n * 100 + bits(p).min(90)));
    book.truncate(96)
}
fn recall(l: &mut Lab, book: &Book, ids: &[usize]) {
    for (_, f) in book.iter().take(if l.deep { 48 } else { 12 }) {
        let v = ops(f);
        for &id in ids.iter().take(if l.deep { 24 } else { 10 }) {
            if l.fuel < 5 || l.space == 0 {
                return;
            }
            let c = &l.pool[id];
            if c.tag == 0 || c.tag == 4 {
                continue;
            }
            let mut p = P::new();
            for op in &v {
                if op[0] == 5 {
                    p.extend(&c.p)
                } else {
                    p.extend(instr(op))
                }
            }
            if p.len() > 256 {
                continue;
            }
            let cost = l.codes.term(&p);
            let t: Trace = l.xs.iter().map(|x| exec(&p, x, l.cap)).collect();
            l.fuel = l.fuel.saturating_sub(v.len() + weight(&t) / 4000);
            if weight(&t) < 180000 {
                l.intern(t, p, cost, v.last().unwrap()[0]);
            }
        }
    }
}
fn pack(book: &Book) -> Vec<u8> {
    let mut b = vec![87, 70, 3, 0];
    for (n, p) in book {
        for v in [*n, p.len() as i32].iter().chain(p) {
            b.extend(v.to_le_bytes())
        }
    }
    b
}
fn valid(p: &[i32]) -> bool {
    let mut k = 0;
    let mut stack = 0;
    let mut holes = 0;
    while k < p.len() {
        if p[k] < 1 || p[k] > 128 {
            return false;
        }
        let j = k + 1 + p[k] as usize;
        if j > p.len() {
            return false;
        }
        let o = &p[k + 1..j];
        let op = o[0];
        let m = arity(op);
        if stack < m {
            return false;
        }
        stack = stack + 1 - m;
        if op == 5 {
            holes += 1
        }
        match op {
            0..=5 | 10..=14 | 16 | 17 | 25 | 40..=44 | 48 | 49 => (),
            15 | 18 if o.len() == 3 => (),
            19 | 45..=47 | 50 | 51 if o.len() == 2 => (),
            52 if o.len() >= 3
                && (40..=48).contains(&o[1])
                && (0..=1).contains(&o[2])
                && o.len() == 3 + (45..=47).contains(&o[1]) as usize =>
            {
                ()
            }
            20..=23 => {
                let mut i = 1;
                let mut w = 10;
                while i < o.len() {
                    if w >= 24 || i + 3 > o.len() || !(0..=24).contains(&o[i + 2]) {
                        return false;
                    }
                    let stop = i + 3 + 2 * o[i + 2] as usize;
                    if stop > o.len() {
                        return false;
                    }
                    for h in (i + 3..stop).step_by(2) {
                        if !(0..w).contains(&o[h]) {
                            return false;
                        }
                    }
                    w += 1;
                    i = stop;
                }
                if w == 10 {
                    return false;
                }
            }
            _ => return false,
        }
        k = j
    }
    stack == 1 && holes == 1
}
fn unpack(b: &[u8]) -> Book {
    if !b.starts_with(&[87, 70, 3, 0]) {
        return Vec::new();
    }
    let v: Vec<_> = b[4..]
        .chunks_exact(4)
        .map(|a| i32::from_le_bytes([a[0], a[1], a[2], a[3]]))
        .collect();
    let mut out = Vec::new();
    let mut k = 0;
    while k + 2 <= v.len() && out.len() < 96 {
        if !(1..=128).contains(&v[k + 1]) {
            break;
        }
        let j = k + 2 + v[k + 1] as usize;
        if j > v.len() {
            break;
        }
        if valid(&v[k + 2..j]) {
            out.push((v[k].clamp(1, 10000), v[k + 2..j].to_vec()))
        }
        k = j
    }
    out
}

fn solve(xs: &[Input], ys: &[Output], book: &Book, deep: bool, ties: &mut Ties) -> (Model, Model) {
    let mut l = Lab::new(xs, ys, deep, book);
    l.initial();
    let seeds = l.pool.len();
    let early: Vec<_> = (1..seeds).filter(|&i| l.pool[i].tag != 4).collect();
    for &id in &early {
        l.unary(id, true);
    }
    let mut slots = early.clone();
    for i in seeds..l.pool.len() {
        if l.pool[i].tag == 11 || l.pool[i].tag == 15 {
            slots.push(i)
        }
    }
    recall(&mut l, book, &slots);
    // Keep the early search budget of 40 bits plus the leaf tag. Charge
    // outstanding repairs against that same allowance.
    for &a in early.iter().take(16) {
        for &b in early.iter().take(8) {
            if a != b {
                l.push(&[51, 1], a, b);
                l.push(&[51, 0], a, b);
            }
        }
    }
    if xs.len() >= 4
        && l.active
            .iter()
            .all(|&k| l.pool.iter().any(|c| c.mdl(k) <= 41))
    {
        return expose(&l, ties);
    }
    let top = l.rank((seeds..l.pool.len()).collect(), if deep { 120 } else { 26 });
    let mut wave = slots.clone();
    wave.extend(top);
    wave.sort_unstable();
    wave.dedup();
    let mut next = l.pool.len();
    for &id in wave
        .iter()
        .filter(|&&i| i >= seeds)
        .take(if deep { 150 } else { 35 })
    {
        l.unary(id, true);
    }
    let mut left = early.clone();
    left.extend(l.rank((seeds..next).collect(), if deep { 34 } else { 10 }));
    let mut right = early.clone();
    right.extend(l.rank((seeds..l.pool.len()).collect(), if deep { 16 } else { 4 }));
    let mut budget = l.fuel / 3;
    for &a in left.iter().take(56) {
        for &b in right.iter().take(35) {
            if l.fuel <= budget {
                break;
            }
            l.binary(a, b, true);
        }
    }
    relational(&mut l, &wave);
    if deep {
        for limit in [160, 130, 80] {
            let stop = l.pool.len();
            let front = l.rank((next..stop).collect(), limit);
            next = stop;
            for (j, &id) in front.iter().enumerate() {
                if l.fuel < 4000 {
                    break;
                }
                l.unary(id, j < 48)
            }
            if l.fuel > 5000 {
                relational(&mut l, &front);
            }
        }
        let top = l.rank(
            (1..l.pool.len()).filter(|&i| l.pool[i].tag != 4).collect(),
            50,
        );
        budget = l.fuel / 2;
        for &a in &top {
            for &b in &top {
                if l.fuel <= budget {
                    break;
                }
                l.binary(a, b, false);
            }
        }
    }
    l.fuel += if deep { 6000 } else { 600 };
    l.space += if deep { 6500000 } else { 1700000 };
    let wants = needs(&mut l);
    let boundary = l.pool.len();
    if xs.len() > 1 || deep {
        grow_nets(&mut l, &wants);
    }
    if deep {
        for id in boundary..l.pool.len() {
            l.unary(id, true);
        }
        let top = l.rank((boundary..l.pool.len()).collect(), 44);
        for &a in &top {
            for &b in early.iter().take(9) {
                l.binary(a, b, false);
                l.binary(b, a, false);
            }
        }
        needs(&mut l);
        for k in l.active.clone() {
            spell(&mut l, k);
        }
    }
    expose(&l, ties)
}
fn predict(x: &Input, m: &Model) -> Output {
    if m.len() != 6 {
        return Output {
            files: x.files.clone(),
            ..Output::default()
        };
    }
    let v: Vec<_> = m.iter().map(|p| p.as_slice()).collect();
    act(x, &v)
}
fn mass(x: &Input) -> usize {
    x.stdin.len()
        + x.files
            .iter()
            .map(|(k, v)| k.len() + v.len())
            .sum::<usize>()
        + x.argv.iter().map(|a| a.len()).sum::<usize>()
}
fn path_ok(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 1024
        && s.split('/').count() <= 32
        && s.split('/')
            .all(|c| !c.is_empty() && c != "." && c != ".." && !c.chars().any(|v| v.is_control()))
}
fn allowed(x: &Input) -> bool {
    !x.argv.is_empty()
        && x.argv.len() <= 256
        && x.argv.iter().all(|s| !s.as_bytes().contains(&0))
        && x.argv.iter().map(|s| s.len() + 1).sum::<usize>() <= 65536
        && x.stdin.len() <= 65536
        && x.files.len() <= 512
        && x.files.keys().all(|k| {
            path_ok(k)
                && !k
                    .match_indices('/')
                    .any(|(j, _)| x.files.contains_key(&k[..j]))
        })
        && x.files.values().map(|v| v.len()).sum::<usize>() <= 4194304
}
fn pick(s: &mut u64, n: usize) -> usize {
    *s = s
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    ((*s >> 20) as usize) % n.max(1)
}
struct World {
    name: String,
    ex: Vec<Input>,
    screen: usize,
    xs: Vec<Input>,
    ys: Vec<Output>,
    m: Model,
    alt: Model,
    surprise: usize,
    age: usize,
    failed: bool,
    invalidated: bool,
    exact: [bool; 4],
    rushes: usize,
    doubts: Vec<Doubt>,
}
fn fresh(s: &mut u64, alphabet: &[u8]) -> Vec<u8> {
    let n = 1 + pick(s, 10);
    let mode = pick(s, 5);
    (0..n)
        .map(|_| match mode {
            0 if !alphabet.is_empty() => alphabet[pick(s, alphabet.len())],
            1 => 48 + pick(s, 10) as u8,
            2 => pick(s, 256) as u8,
            _ => 32 + pick(s, 95) as u8,
        })
        .collect()
}
fn mutate(r: &mut Vec<u8>, s: &mut u64, alphabet: &[u8], edges: &[i32]) {
    let n = r.len();
    let i = pick(s, n);
    match pick(s, 8) {
        0 => r.clear(),
        1 if n > 0 => {
            let j = i + 1 + pick(s, n - i);
            r.drain(i..j);
        }
        2 if n > 0 => {
            let v = r[i..i + 1 + pick(s, n - i)].to_vec();
            r.splice(i..i, v);
        }
        3 if n > 1 => r.swap(i, pick(s, n)),
        4 if !edges.is_empty() => {
            let k = edges[pick(s, edges.len())].saturating_add(pick(s, 3) as i32 - 1);
            if num(r).is_some() {
                *r = dec(k)
            } else if n == 0 {
                r.push(k as u8)
            } else {
                r[i] = k as u8
            }
        }
        5 if n > 0 => r[i] = pick(s, 256) as u8,
        6 => {
            let at = pick(s, n + 1);
            r.splice(at..at, fresh(s, alphabet));
        }
        _ => *r = fresh(s, alphabet),
    }
}
fn thresholds(m: &Model) -> P {
    let mut edges = P::new();
    let mut codes = Vec::new();
    for p in m {
        parts(p, &mut codes)
    }
    for c in codes {
        for op in ops(&c) {
            if (20..=23).contains(&op[0]) {
                let mut i = 1;
                while i < op.len() {
                    if op[i] == 1 && op[i + 2] == 1 && op[i + 4] != 0 {
                        edges.push(op[i + 1].saturating_neg() / op[i + 4])
                    }
                    i += 3 + 2 * op[i + 2] as usize
                }
            }
        }
    }
    edges
}
fn tweak(x: &mut Input, s: &mut u64, abc: &[u8], edges: &[i32], prior: Option<&Files>) {
    let nargs = x.argv.len() - 1;
    let index = 1 + pick(s, nargs);
    let key = x.files.keys().nth(pick(s, x.files.len())).cloned();
    match pick(s, 13) {
        0..=3 => mutate(&mut x.stdin, s, abc, edges),
        4 if nargs > 0 => {
            x.argv.remove(index);
        }
        5 if nargs > 1 => x.argv.swap(index, 1 + pick(s, nargs)),
        6 if nargs > 0 => {
            let mut r = x.argv[index].as_bytes().to_vec();
            mutate(&mut r, s, abc, edges);
            x.argv[index] = String::from_utf8_lossy(&r).replace(char::from(0), "");
        }
        7 => {
            let r = fresh(s, abc);
            let v = key.unwrap_or_else(|| String::from_utf8_lossy(&r).replace(char::from(0), ""));
            x.argv.insert(1 + pick(s, nargs + 1), v);
        }
        8 if key.is_some() => {
            x.files.remove(&key.unwrap());
        }
        9 if key.is_some() => mutate(x.files.get_mut(&key.unwrap()).unwrap(), s, abc, edges),
        10 if prior.is_some() => x.files = prior.unwrap().clone(),
        _ => {
            let k = if nargs > 0 && pick(s, 3) != 0 {
                x.argv[index].clone()
            } else {
                format!("v{}", pick(s, 37))
            };
            if path_ok(&k) {
                x.files.insert(k, fresh(s, abc));
            }
        }
    }
}
fn delta(a: &Output, b: &Output) -> usize {
    (a.stdout != b.stdout) as usize
        + (a.stderr != b.stderr) as usize
        + (a.exit_code != b.exit_code) as usize
        + (a.files != b.files) as usize
}
// With a small share of the budget, screen a few distinct controls first.
// Start long, then maximize distance to the closest selected lengths.
fn order_starters(ex: &mut [Input], limit: usize) -> usize {
    let mut n = 0;
    while n < limit && n < ex.len() {
        let (seen, rest) = ex.split_at(n);
        let best = rest
            .iter()
            .enumerate()
            .filter(|(_, x)| !seen.contains(x))
            .max_by_key(|(_, x)| {
                let gap = seen
                    .iter()
                    .map(|y| {
                        (
                            x.stdin.len().abs_diff(y.stdin.len()),
                            x.argv.len().abs_diff(y.argv.len()),
                            x.files.len().abs_diff(y.files.len()),
                            mass(x).abs_diff(mass(y)),
                        )
                    })
                    .min();
                (gap, x.stdin.len(), mass(x))
            });
        let Some((j, _)) = best else { break };
        ex.swap(n, n + j);
        n += 1;
    }
    n
}
fn control(w: &World) -> Option<Input> {
    let n = w.xs.len();
    let k = w.screen;
    if k == 0 || n > k + 2 {
        return None;
    }
    if n < k {
        return Some(w.ex[n].clone());
    }
    // Hold a nonidentity starter fixed. Use the extra argument to name
    // the extra file, keeping the contents distinct from both.
    let j = (0..k).max_by_key(|&i| {
        let x = &w.xs[i];
        (w.ys[i].stdout != x.stdin, x.stdin.len(), mass(x))
    })?;
    let base = &w.xs[j];
    let mut both = base.clone();
    let key = (0..=base.files.len())
        .map(|i| format!("v{}", i))
        .find(|key| {
            !base
                .files
                .keys()
                .any(|s| s.split('/').next() == Some(key.as_str()))
        })?;
    both.argv.push(key.clone());
    both.files
        .insert(key.clone(), format!("{}!", key).into_bytes());
    if !allowed(&both) || mass(&both) > 8192 {
        return None;
    }
    if n > k {
        // Compare the actions on files, so carrying the new file through
        // unchanged cannot trigger two unnecessary follow-up calls.
        if w.xs[k] != both || target(base, &w.ys[j]) == target(&both, &w.ys[k]) {
            return None;
        }
        if n == k + 1 {
            both.files = base.files.clone();
        } else {
            both.argv = base.argv.clone();
        }
    }
    (!w.xs.contains(&both)).then_some(both)
}
// Empty means there is no restriction on mutation anchors.
fn focus(w: &World) -> Vec<usize> {
    if w.screen == 0 {
        return Vec::new();
    }
    (0..w.xs.len())
        .filter(|&i| w.ys[i].stdout != w.xs[i].stdin)
        .collect()
}
fn trial(w: &World, s: &mut u64, carry: &[Files], anchors: &[usize]) -> Input {
    let n = w.xs.len();
    let anchor = |s: &mut u64| {
        if anchors.is_empty() {
            pick(s, n)
        } else {
            anchors[pick(s, anchors.len())]
        }
    };
    let mut candidates = Vec::new();
    let mut abc = Vec::new();
    for x in w.ex.iter().chain(&w.xs).take(20) {
        abc.extend(x.stdin.iter().take(64));
        for r in x.files.values().take(5) {
            abc.extend(r.iter().take(64))
        }
        for v in x.argv.iter().skip(1).take(6) {
            abc.extend(v.as_bytes().iter().take(32))
        }
    }
    let edges = thresholds(&w.m);
    let mut best = Input {
        argv: vec![w.name.clone()],
        ..Input::default()
    };
    let mut score = -1i32;
    for x in w.ex.iter().take(40) {
        candidates.push((true, x.clone()));
    }
    // Propose counterfactuals directly adjacent to learned cuts. Use the
    // current data path when possible, and let competing programs score them.
    if n > 0 {
        for &cut in edges.iter().take(4) {
            let mut x = w.xs[anchor(s)].clone();
            let r = vec![cut.wrapping_sub(1) as u8, cut as u8];
            x.stdin.extend(&r);
            candidates.push((false, x));
            let mut u = w.xs[anchor(s)].clone();
            if let Some(k) = u.files.keys().nth(pick(s, u.files.len())).cloned() {
                u.files.get_mut(&k).unwrap().extend(r);
                candidates.push((false, u));
            }
        }
    }
    for _ in 0..if n == 0 { 0 } else { 32 } {
        let mut x = if anchors.is_empty() && !w.ex.is_empty() && pick(s, 2) == 0 {
            w.ex[pick(s, w.ex.len())].clone()
        } else {
            w.xs[anchor(s)].clone()
        };
        let prior = if !carry.is_empty() && pick(s, 3) == 0 {
            carry.get(pick(s, carry.len()))
        } else {
            Some(&w.ys[pick(s, n)].files)
        };
        for _ in 0..1 + pick(s, 2) {
            tweak(&mut x, s, &abc, &edges, prior);
        }
        candidates.push((false, x));
    }
    for (given, x) in candidates {
        if !allowed(&x) || w.xs.contains(&x) || mass(&x) > 8192 {
            continue;
        }
        let mut value = pick(s, 14) as i32;
        for &cut in edges.iter().take(3) {
            let pair = [cut.wrapping_sub(1) as u8, cut as u8];
            if !w.xs.iter().any(|u| {
                u.stdin.windows(2).any(|p| p == pair)
                    || u.files.values().any(|v| v.windows(2).any(|p| p == pair))
            }) && (x.stdin.ends_with(&pair) || x.files.values().any(|v| v.ends_with(&pair)))
            {
                value += 38
            }
        }
        if given {
            value += if n < 2 { 100 } else { 15 }
        }
        let a = predict(&x, &w.m);
        let b = predict(&x, &w.alt);
        value += delta(&a, &b) as i32 * 24;
        if !w.xs.iter().any(|y| y.argv.len() == x.argv.len()) {
            value += 12
        }
        if !w.xs.iter().any(|y| y.argv == x.argv) {
            value += 7
        }
        if !w.xs.iter().any(|y| y.stdin == x.stdin) {
            value += 9
        }
        if !w.xs.iter().any(|y| y.files == x.files) {
            value += 8
        }
        if !w.xs.iter().any(|y| y.files.keys().eq(x.files.keys())) {
            value += 4
        }
        if !w
            .ys
            .iter()
            .any(|y| y.stdout == a.stdout && y.stderr == a.stderr && y.exit_code == a.exit_code)
        {
            value += 6
        }
        let inputs = x
            .files
            .values()
            .chain([&x.stdin])
            .filter(|a| !a.is_empty())
            .count();
        value += inputs.min(3) as i32 * 3;
        value += (x.stdin.len() + x.argv.len()).min(12) as i32 / 2;
        let redundant = x.files.values().any(|v| v == &x.stdin);
        if redundant && !given {
            value -= 6
        }
        if value > score {
            score = value;
            best = x;
        }
    }
    if score < 0 && w.xs.contains(&best) {
        best.stdin = fresh(s, &abc);
    }
    best
}

// A term ends at an instruction boundary in a postfix expression. Recovery
// of the operand spans lets us cut out a node without guessing its arity.
struct Span {
    lo: usize,
    hi: usize,
    at: usize,
    children: Vec<(usize, usize)>,
}
fn spans(p: &[i32]) -> Vec<Span> {
    let mut stack = Vec::<(usize, usize)>::new();
    let mut result = Vec::new();
    let mut at = 0;
    while at < p.len() {
        let hi = at + 1 + p[at] as usize;
        let children = stack.split_off(stack.len() - arity(p[at + 1]));
        let lo = children.first().map_or(at, |v| v.0);
        result.push(Span {
            lo,
            hi,
            at,
            children,
        });
        stack.push((lo, hi));
        at = hi;
    }
    result
}

// Search normally merges identical columns. Recover the discarded spellings
// of the actual intermediates, before the search table goes away.
type Ties = Vec<(P, P, u8)>;

// A threshold can appear fully supported while its choice of input wire
// has no support at all. Use the neuron's own decisions as temporary labels.
// Find other projections that reproduce that partition. Do not use the
// temporary labels as observations. Only the callback can resolve the tie.
fn rewire(l: &Lab, p: &[i32], at: usize, ties: &mut Ties) {
    let op = &p[at + 1..];
    let rows = op[0] >= 22;
    let mut points = Vec::new();
    for x in l.xs {
        let t = exec(&p[..at], x, l.cap);
        for (i, r) in t.iter().enumerate() {
            let count = if rows { 1 } else { r.len() };
            for j in 0..count.min(256) {
                points.push(pins(&t, i, j, rows));
                if points.len() == 1024 {
                    break;
                }
            }
            if points.len() == 1024 {
                break;
            }
        }
        if points.len() == 1024 {
            break;
        }
    }
    let mut i = 1;
    while i + 3 <= op.len() {
        let n = op[i + 2] as usize;
        let end = i + 3 + n * 2;
        if op[i] == 1 {
            let mut lo = [[i64::MAX; 10]; 2];
            let mut hi = [[i64::MIN; 10]; 2];
            for &w in &points {
                let class = pulse(&op[1..end], w) as usize;
                for j in 0..10 {
                    lo[class][j] = lo[class][j].min(w[j] as i64);
                    hi[class][j] = hi[class][j].max(w[j] as i64);
                }
            }
            if lo[0][0] != i64::MAX && lo[1][0] != i64::MAX {
                for j in 0..10 {
                    if n == 1 && op[i + 3] == j as i32 {
                        continue;
                    }
                    let (bias, sign) = if hi[0][j] < lo[1][j] {
                        (-(hi[0][j] + (lo[1][j] - hi[0][j] + 1) / 2), 1)
                    } else if hi[1][j] < lo[0][j] {
                        (hi[1][j] + (lo[0][j] - hi[1][j]) / 2, -1)
                    } else {
                        continue;
                    };
                    let mut alt = op[..i].to_vec();
                    alt.extend(neuron(1, bias as i32, &[(j, sign)]));
                    alt.extend(&op[end..]);
                    let mut term = p[..at].to_vec();
                    term.extend(instr(&alt));
                    ties.push((p.to_vec(), term, PIVOT));
                }
            }
        }
        i = end;
    }
}

fn expose(l: &Lab, ties: &mut Ties) -> (Model, Model) {
    let pair = select(l);
    let mut codes = Vec::new();
    for p in &pair.0 {
        parts(p, &mut codes)
    }
    let mut examined = Vec::<P>::new();
    for code in codes {
        for node in spans(&code).into_iter().rev() {
            if examined.len() >= 40 {
                return pair;
            }
            let p = &code[node.lo..node.hi];
            if p == [1, 0] || examined.iter().any(|prev| prev == p) {
                continue;
            }
            examined.push(p.to_vec());
            if (20..=23).contains(&code[node.at + 1]) && ties.len() < 40 {
                rewire(l, p, node.at - node.lo, ties);
            }
            let t: Trace = l.xs.iter().map(|x| exec(p, x, l.cap)).collect();
            if let Some(&id) = l.index.get(&fingerprint(&t)) {
                let c = &l.pool[id];
                if t == c.t {
                    for other in [&c.p, &c.alt] {
                        if !other.is_empty() && other != p && other.len() <= 128 {
                            ties.push((p.to_vec(), other.clone(), TIE));
                        }
                    }
                }
            }
        }
    }
    pair
}

const TRIM: u8 = 0;
const BORDER: u8 = 1;
const TIE: u8 = 2;
const WIRE: u8 = 3;
const SOURCE: u8 = 4;
const PIVOT: u8 = 5;
struct Cut {
    rule: P,
    clue: P,
    path: Vec<bool>,
    kind: u8,
}
fn glue(g: &[i32], a: &[i32], b: &[i32]) -> P {
    let mut r = vec![g.len() as i32, a.len() as i32];
    r.extend(g);
    r.extend(a);
    r.extend(b);
    r
}

// Edit a net in its native instruction format. Keeping each neuron slot
// preserves the indices of its consumers, even when all inputs are cut.
fn wire_edits(o: &[i32]) -> Vec<(P, u8)> {
    let mut edits = Vec::new();
    let mut i = 1;
    while i < o.len() {
        let n = o[i + 2] as usize;
        let end = i + 3 + n * 2;
        if o[i] == 1 {
            let step = if n == 1 {
                o[i + 4].saturating_abs().max(1)
            } else {
                1
            };
            for d in [-step, step] {
                let mut z = o.to_vec();
                z[i + 1] = z[i + 1].saturating_add(d);
                edits.push((z, BORDER));
            }
        }
        if o[i + 1] != 0 {
            let mut z = o.to_vec();
            z[i + 1] = 0;
            edits.push((z, WIRE));
        }
        for j in (i + 3..end).step_by(2) {
            let mut z = o.to_vec();
            z.drain(j..j + 2);
            z[i + 2] -= 1;
            edits.push((z, WIRE));
            if o[j + 1].unsigned_abs() > 1 {
                let mut z = o.to_vec();
                z[j + 1] = o[j + 1].signum();
                edits.push((z, WIRE));
            }
        }
        i = end;
    }
    edits
}
fn rewrite(p: &[i32], ties: &Ties) -> Vec<(P, P, u8)> {
    let mut out = Vec::new();
    for s in spans(p).into_iter().rev() {
        let op = &p[s.at + 1..s.hi];
        let old = &p[s.lo..s.hi];
        let mut change = |new: &[i32], kind: u8| {
            if new == old || out.len() >= 64 {
                return;
            }
            let mut q = p[..s.lo].to_vec();
            q.extend(new);
            q.extend(&p[s.hi..]);
            if q.len() <= 512 {
                out.push((q, op.to_vec(), kind))
            }
        };
        for (a, b, kind) in ties {
            if a == old {
                change(b, *kind)
            }
        }
        for &(lo, hi) in &s.children {
            change(&p[lo..hi], TRIM)
        }
        if op[0] != 0 {
            change(&[1, 0], TRIM)
        }
        if op[0] <= 4 {
            for k in 1..=3 {
                change(&[1, k], SOURCE)
            }
        }
        let mut changes = Vec::new();
        match op[0] {
            20..=23 => changes = wire_edits(op),
            10 | 11 if op.len() > 1 => changes.push((vec![op[0]], TRIM)),
            15 => {
                for j in 1..=2 {
                    for d in [-1, 1] {
                        let mut z = op.to_vec();
                        z[j] = z[j].saturating_add(d);
                        changes.push((z, BORDER));
                    }
                }
            }
            24 if op[1] == 2 || op[1] == 3 => {
                for d in [-1, 1] {
                    let mut z = op.to_vec();
                    z[2] = z[2].saturating_add(d).max(0);
                    changes.push((z, BORDER));
                }
            }
            _ => (),
        }
        for (z, kind) in changes {
            let mut term = p[s.lo..s.at].to_vec();
            term.extend(instr(&z));
            change(&term, kind)
        }
    }
    out
}
fn cuts(p: &[i32], ties: &Ties) -> Vec<Cut> {
    let mut result = Vec::new();
    if p[0] == 0 {
        for (q, clue, kind) in rewrite(&p[1..], ties) {
            let mut rule = vec![0];
            rule.extend(q);
            result.push(Cut {
                rule,
                clue,
                path: Vec::new(),
                kind,
            });
        }
    } else {
        let m = 2 + p[0] as usize;
        let n = m + p[1] as usize;
        let (g, a, b) = (&p[2..m], &p[m..n], &p[n..]);
        let clue = ops(g).last().unwrap().to_vec();
        for child in [a, b] {
            result.push(Cut {
                rule: child.to_vec(),
                clue: clue.clone(),
                path: Vec::new(),
                kind: TRIM,
            });
        }
        for (q, clue, kind) in rewrite(g, ties).into_iter().take(16) {
            result.push(Cut {
                rule: glue(&q, a, b),
                clue,
                path: Vec::new(),
                kind,
            });
        }
        for (yes, child) in [(true, a), (false, b)] {
            for mut c in cuts(child, ties).into_iter().take(40) {
                c.path.insert(0, yes);
                c.rule = if yes {
                    glue(g, &c.rule, b)
                } else {
                    glue(g, a, &c.rule)
                };
                result.push(c)
            }
        }
    }
    result
}
fn on_path(mut p: &[i32], path: &[bool], x: &Input) -> bool {
    for &yes in path {
        let m = 2 + p[0] as usize;
        let n = m + p[1] as usize;
        if exec(&p[2..m], x, 4194304).is_empty() == yes {
            return false;
        }
        p = if yes { &p[m..n] } else { &p[n..] };
    }
    true
}

// Only a difference at an observable port counts as evidence. In particular,
// a changed intermediate value can be masked by a branch, or by a file write.
fn same(a: &Output, b: &Output, k: usize) -> bool {
    match k {
        0 => a.exit_code == b.exit_code,
        1 => a.stdout == b.stdout,
        2 => a.stderr == b.stderr,
        _ => a.files == b.files,
    }
}
fn rival(x: &Input, m: &Model, k: usize, rule: &[i32]) -> Output {
    if k >= 3 {
        let mut r: Vec<_> = m.iter().map(|p| p.as_slice()).collect();
        r[k] = rule;
        return act(x, &r);
    }
    let v = flat(&exec(leaf(rule, x), x, 4194304));
    let mut y = Output::default();
    match k {
        0 => y.exit_code = num(&v).unwrap_or(0),
        1 => y.stdout = v,
        _ => y.stderr = v,
    }
    y
}
struct Doubt {
    k: usize,
    cut: Cut,
    saved: i32,
    // Replay and subsequent calls both visit observation indices in order.
    reached: Vec<usize>,
    wins: usize,
    losses: usize,
    split: usize,
    repair_delta: i64,
}
impl Doubt {
    fn record(&mut self, x: &Input, m: &Model, a: &Output, y: &Output, i: usize) {
        if !on_path(&m[self.k], &self.cut.path, x) {
            return;
        }
        self.reached.push(i);
        let b = rival(x, m, self.k, &self.cut.rule);
        if !same(a, &b, self.k) {
            self.repair_delta += correction(&b, y, self.k) - correction(a, y, self.k);
            self.split += 1;
            self.wins += same(a, y, self.k) as usize;
            self.losses += same(&b, y, self.k) as usize;
        }
    }
    fn priority(&self) -> i32 {
        let evidence = self.wins * 4 + self.split - self.losses;
        let kind = match self.cut.kind {
            PIVOT => 57,
            BORDER => 29,
            TIE => 25,
            WIRE => 17,
            TRIM => 13,
            _ => 4,
        };
        let bonus = if self.losses > self.wins { 38 } else { 0 };
        (60 + kind + self.saved.clamp(-16, 36) + bonus) * 6 / (6 + evidence as i32)
    }
}
fn investigate(w: &World, ties: &Ties, codes: &Codes) -> Vec<Doubt> {
    let mut pool = Vec::new();
    let mut seen = Ordered::new();
    for k in 0..6 {
        if k == 5 && w.m[4] == [0, 1, 0] {
            continue;
        }
        let mut drafts = cuts(&w.m[k], ties);
        if w.alt[k] != w.m[k] {
            drafts.push(Cut {
                rule: w.alt[k].clone(),
                kind: TIE,
                path: Vec::new(),
                clue: Vec::new(),
            })
        }
        let cost = codes.rule(&w.m[k]);
        let mut local = Vec::new();
        for cut in drafts {
            if cut.rule == w.m[k] || !seen.put((k, cut.rule.clone()), ()) {
                continue;
            }
            let saved = cost - codes.rule(&cut.rule);
            local.push(Doubt {
                k,
                cut,
                saved,
                reached: Vec::new(),
                wins: 0,
                losses: 0,
                split: 0,
                repair_delta: 0,
            })
        }
        local.sort_by_key(|d| -d.priority());
        pool.extend(local.into_iter().take(24));
    }
    for (i, (x, y)) in w.xs.iter().zip(&w.ys).enumerate() {
        let a = predict(x, &w.m);
        for d in &mut pool {
            d.record(x, &w.m, &a, y, i)
        }
    }
    pool.sort_by_key(|d| -d.priority());
    // Keep several kinds of doubt alive. One long decision tree should not
    // consume the entire budget simply by generating many similar prunings.
    let mut count = [[0usize; 6]; 6];
    pool.retain(|d| {
        let slot = &mut count[d.k][d.cut.kind as usize];
        *slot += 1;
        *slot <= 5 && (d.wins < 2 || d.losses > d.wins)
    });
    pool.truncate(18);
    pool
}

// The four observable ports are independent except for the file group.
// For an edited rule the accumulated delta includes examples where BOTH
// programs were wrong. Wins and losses affect experiment design only.
fn reconcile(w: &World, fresh: Model, book: &Book) -> Model {
    if w.m.is_empty() {
        return fresh;
    }
    let codes = Codes::new(book);
    let mut old = [0i64; 4];
    let mut new = [0i64; 4];
    for (x, y) in w.xs.iter().zip(&w.ys) {
        let a = predict(x, &w.m);
        let b = predict(x, &fresh);
        for j in 0..4 {
            old[j] += correction(&a, y, j);
            new[j] += correction(&b, y, j);
        }
    }
    let mut result = w.m.clone();
    for j in 0..4 {
        let end = if j == 3 { 6 } else { j + 1 };
        let length = |m: &Model| m[j..end].iter().map(|p| codes.rule(p) as i64).sum::<i64>();
        let orig = length(&w.m);
        let mut best = old[j] + orig;
        let proposed = new[j] + length(&fresh);
        if proposed < best || always_spurious(&w.xs, &w.ys, j, &w.m[j]) {
            best = proposed;
            result[j..end].clone_from_slice(&fresh[j..end]);
        }
        for d in &w.doubts {
            if d.k < j || d.k >= end {
                continue;
            }
            let edited = orig - codes.rule(&w.m[d.k]) as i64 + codes.rule(&d.cut.rule) as i64;
            let score = old[j] + d.repair_delta + edited;
            if score < best && !always_spurious(&w.xs, &w.ys, j, &d.cut.rule) {
                best = score;
                result[j..end].clone_from_slice(&w.m[j..end]);
                result[d.k] = d.cut.rule.clone();
            }
        }
    }
    result
}

// Read the constants, input ports and exposed cuts from the two programs
// under test. A suggested value is only a seed. Both programs must actually
// run on the resulting input and visibly disagree before it earns a vote.
struct Lens {
    ports: [bool; 3],
    atoms: T,
    numbers: P,
    sizes: Vec<usize>,
}
impl Lens {
    fn inspect(&mut self, op: &[i32]) {
        if op.is_empty() {
            return;
        }
        match op[0] {
            1..=3 => self.ports[op[0] as usize - 1] = true,
            16 => self.ports[2] = true,
            4 | 10 | 11 if op.len() > 1 && op.len() <= 65 => self.atoms.push(lit(&op[1..])),
            15 => {
                for &n in &op[1..] {
                    self.sizes.push(n.unsigned_abs() as usize)
                }
            }
            24 if op[1] >= 4 => self.atoms.push(lit(&op[2..])),
            24 if op.len() == 3 => self.sizes.push(op[2] as usize),
            20..=23 => {
                let mut i = 1;
                while i + 3 <= op.len() {
                    let n = op[i + 2] as usize;
                    if op[i] == 1 && n >= 1 {
                        for j in 0..n {
                            let pin = op[i + 3 + 2 * j];
                            let weight = op[i + 4 + 2 * j];
                            if weight == 0 || pin >= 10 {
                                continue;
                            }
                            let q = (-(op[i + 1] as i64) / (weight as i64))
                                .clamp(-2147483647, 2147483646)
                                as i32;
                            if (3..=5).contains(&pin) || pin >= 8 {
                                self.sizes.push(q.unsigned_abs() as usize)
                            } else {
                                self.numbers.push(q);
                                if op[0] < 22 || pin >= 6 {
                                    self.atoms.push(vec![
                                        q.wrapping_sub(1) as u8,
                                        q as u8,
                                        q.wrapping_add(1) as u8,
                                    ]);
                                }
                            }
                        }
                    }
                    i += 3 + n * 2;
                }
            }
            _ => (),
        }
    }
    fn read(p: &[i32], d: &Doubt) -> Self {
        let mut lens = Self {
            ports: [false; 3],
            atoms: Vec::new(),
            numbers: Vec::new(),
            sizes: Vec::new(),
        };
        lens.inspect(&d.cut.clue);
        let mut codes = Vec::new();
        parts(p, &mut codes);
        parts(&d.cut.rule, &mut codes);
        for c in codes {
            for o in ops(&c) {
                lens.inspect(o)
            }
        }
        lens.sizes.retain(|&n| n < 64);
        lens.numbers.dedup();
        lens.sizes.dedup();
        lens.atoms.dedup();
        lens
    }
    fn values(&self, base: &[u8], s: &mut u64) -> T {
        let mut v = Vec::new();
        for &n in self.numbers.iter().take(3) {
            for d in [-1, 0, 1] {
                v.push(dec(n + d))
            }
        }
        for a in self.atoms.iter().take(3) {
            v.push(a.clone());
            let at = pick(s, base.len() + 1);
            v.push([&base[..at], a, &base[at..]].concat());
            v.push([a.as_slice(), base, a.as_slice()].concat());
        }
        for &n in self.sizes.iter().take(2) {
            for k in [n.saturating_sub(1), n, n + 1] {
                let mut r = base.to_vec();
                r.resize(k, base.first().copied().unwrap_or(1));
                v.push(r);
            }
        }
        let mut local = base.to_vec();
        if local.is_empty() {
            local.push(1)
        } else {
            let j = pick(s, local.len());
            local[j] = local[j].wrapping_add(1);
        }
        v.push(local);
        if base.len() >= 2 {
            let mut swapped = base.to_vec();
            swapped.swap(0, base.len() - 1);
            v.push(swapped);
        }
        v.push(Vec::new());
        v.push([base, base].concat());
        v.push(fresh(s, base));
        v
    }
}
fn interventions(x: &Input, lens: &Lens, s: &mut u64) -> Vec<Input> {
    let mut probes = Vec::new();
    if lens.ports[0] {
        for r in lens.values(&x.stdin, s) {
            let mut y = x.clone();
            y.stdin = r;
            probes.push(y);
        }
    }
    if lens.ports[1] {
        let index = if x.argv.len() < 2 {
            1
        } else {
            1 + pick(s, x.argv.len() - 1)
        };
        let base = x.argv.get(index).map(|a| a.as_bytes()).unwrap_or_default();
        for r in lens.values(base, s) {
            if r.contains(&0) {
                continue;
            }
            if let Some(b) = chars(&r) {
                let mut y = x.clone();
                if index < y.argv.len() {
                    y.argv[index] = b
                } else {
                    y.argv.push(b)
                }
                probes.push(y);
            }
        }
        let mut sizes = vec![0, 1, x.argv.len(), x.argv.len().saturating_sub(2)];
        for &n in lens.sizes.iter().take(3) {
            sizes.extend([n.saturating_sub(1), n, n + 1])
        }
        for n in sizes {
            let mut y = x.clone();
            let fill = y
                .argv
                .get(index)
                .cloned()
                .unwrap_or_else(|| pick(s, 100).to_string());
            y.argv.resize(n + 1, fill);
            probes.push(y);
        }
        if x.argv.len() > 2 {
            let mut y = x.clone();
            y.argv.swap(1, x.argv.len() - 1);
            probes.push(y);
        }
    }
    if lens.ports[2] {
        let key = x.files.keys().nth(pick(s, x.files.len())).cloned();
        if let Some(k) = &key {
            let mut y = x.clone();
            y.files.remove(k);
            probes.push(y);
        }
        let named = x
            .argv
            .iter()
            .skip(1)
            .filter(|a| path_ok(a))
            .take(6)
            .cloned()
            .collect::<Vec<_>>();
        let name = if !named.is_empty() && (key.is_none() || pick(s, 2) == 0) {
            named[pick(s, named.len())].clone()
        } else {
            key.unwrap_or_else(|| format!("v{}", pick(s, 61)))
        };
        for r in lens.values(
            x.files.get(&name).map(|v| v.as_slice()).unwrap_or(&x.stdin),
            s,
        ) {
            let mut y = x.clone();
            y.files.insert(name.clone(), r);
            probes.push(y);
        }
        let mut y = x.clone();
        y.files
            .insert(format!("v{}", pick(s, 61)), fresh(s, &x.stdin));
        probes.push(y);
    }
    probes
}

// Reward a verified disagreement, with at most one vote from closely
// related edits at each port. Do not let many copies of a deletion win.
fn separates(w: &World, x: &Input) -> i32 {
    let a = predict(x, &w.m);
    let mut votes = [[0i32; 6]; 4];
    let mut partitions = Vec::<(usize, u8, Output)>::new();
    let mut extra = 0;
    for d in &w.doubts {
        let v = d.priority();
        let vote = &mut votes[d.k.min(3)][d.cut.kind as usize];
        let uncertain = d.split == 0 && matches!(d.cut.kind, PIVOT | TIE | BORDER);
        if (!uncertain && *vote >= v) || !on_path(&w.m[d.k], &d.cut.path, x) {
            continue;
        }
        let b = rival(x, &w.m, d.k, &d.cut.rule);
        if same(&a, &b, d.k) {
            continue;
        }
        *vote = (*vote).max(v);
        // Different predictions from equally supported alternatives let one
        // call resolve more than a binary question. Count each outcome once.
        if uncertain
            && !partitions
                .iter()
                .any(|(k, h, y)| *k == d.k && *h == d.cut.kind && same(y, &b, *k))
        {
            if partitions
                .iter()
                .any(|(k, h, _)| *k == d.k && *h == d.cut.kind)
            {
                extra += v;
            }
            partitions.push((d.k, d.cut.kind, b));
        }
    }
    let mut scores: Vec<_> = votes.iter().flatten().copied().collect();
    scores.sort_unstable_by(|a, b| b.cmp(a));
    scores[0] * 8 + scores[1] * 2 + scores[2] + extra.min(300)
}
fn expense(old: &Input, x: &Input) -> usize {
    let mut cost = 0;
    let mut count = |a: &[u8], b: &[u8]| {
        if a != b {
            cost += 8 + a.len().abs_diff(b.len()) + a.iter().zip(b).filter(|(u, v)| u != v).count()
        }
    };
    count(&old.stdin, &x.stdin);
    for (u, v) in old.argv.iter().zip(&x.argv) {
        count(u.as_bytes(), v.as_bytes())
    }
    for (k, v) in &x.files {
        if let Some(r) = old.files.get(k) {
            count(r, v)
        }
    }
    cost += old.argv.len().abs_diff(x.argv.len()) * 8;
    cost += old
        .files
        .keys()
        .filter(|k| !x.files.contains_key(*k))
        .count()
        * 8;
    cost += x
        .files
        .keys()
        .filter(|k| !old.files.contains_key(*k))
        .count()
        * 8;
    cost
}
struct Witness {
    x: Input,
    anchor: usize,
    value: i32,
    edits: usize,
}
fn consider(w: &World, x: Input, anchor: usize, best: &mut Option<Witness>) {
    if x.argv.first() != Some(&w.name) || mass(&x) > 8192 || !allowed(&x) || w.xs.contains(&x) {
        return;
    }
    let anchor_input = &w.xs[anchor];
    let changed = (x.argv != anchor_input.argv) as usize
        + (x.stdin != anchor_input.stdin) as usize
        + (x.files != anchor_input.files) as usize;
    let strength = separates(w, &x);
    let value = if changed == 1 {
        strength
    } else {
        strength * 3 / 4
    };
    if value == 0 {
        return;
    }
    let edits = expense(&w.xs[anchor], &x);
    if let Some(b) = best {
        if value < b.value || value == b.value && (edits, mass(&x)) >= (b.edits, mass(&b.x)) {
            return;
        }
    }
    *best = Some(Witness {
        x,
        anchor,
        value,
        edits,
    })
}
fn challenge(w: &World, s: &mut u64, scout: &Input, anchors: &[usize]) -> Option<Input> {
    let mut best = None;
    let recent = anchors.last().copied().unwrap_or(w.xs.len() - 1);
    consider(w, scout.clone(), recent, &mut best);
    let mut lenses = Vec::new();
    let mut tried = Vec::<Input>::new();
    for d in w.doubts.iter().take(9) {
        let lens = Lens::read(&w.m[d.k], d);
        let eligible;
        let contexts = if anchors.is_empty() {
            &d.reached
        } else {
            eligible = d
                .reached
                .iter()
                .copied()
                .filter(|i| anchors.contains(i))
                .collect();
            &eligible
        };
        if contexts.is_empty() {
            continue;
        }
        let i = contexts[pick(s, contexts.len())];
        let mut proposals = interventions(&w.xs[i], &lens, s);
        let mut budget = 18;
        while budget > 0 && !proposals.is_empty() {
            let j = pick(s, proposals.len());
            let x = proposals.swap_remove(j);
            if !w.xs.contains(&x) && !tried.contains(&x) && mass(&x) <= 8192 && allowed(&x) {
                tried.push(x.clone());
                consider(w, x, i, &mut best);
                budget -= 1;
            }
        }
        lenses.push(lens);
    }
    // A second edit can expose a dependency hidden by a gate. Start at
    // a separating input, or cross interventions if the first pass failed.
    for _ in 0..14 {
        if tried.is_empty() || lenses.is_empty() {
            break;
        }
        let (x, i) = if let Some(b) = &best {
            (&b.x, b.anchor)
        } else {
            (&tried[pick(s, tried.len())], recent)
        };
        let lens = &lenses[pick(s, lenses.len())];
        let mut more = interventions(x, lens, s);
        if !more.is_empty() {
            let at = pick(s, more.len());
            consider(w, more.swap_remove(at), i, &mut best)
        }
    }
    if let Some(b) = &best {
        let i = b.anchor;
        let x = b.x.clone();
        let old = &w.xs[i];
        // Undo entire ports if the remaining change still distinguishes
        // the explanations. Recheck every reduction at the output.
        for bits in 1..7 {
            let mut y = x.clone();
            if bits & 1 != 0 {
                y.stdin = old.stdin.clone()
            }
            if bits & 2 != 0 {
                y.argv = old.argv.clone()
            }
            if bits & 4 != 0 {
                y.files = old.files.clone()
            }
            if y != x {
                consider(w, y, i, &mut best)
            }
        }
    }
    best.map(|b| b.x)
}

fn refit(w: &mut World, book: &Book) {
    let n = w.xs.len();
    let mut ties = Ties::new();
    let (model, mut alt) = solve(&w.xs, &w.ys, book, n >= 2, &mut ties);
    let winner = reconcile(w, model.clone(), book);
    for k in 0..6 {
        if winner[k] != model[k] {
            alt[k] = model[k].clone()
        }
    }
    if w.invalidated {
        w.rushes += 1
    }
    w.m = winner;
    w.alt = alt;
    w.age = n;
    w.failed = false;
    w.invalidated = false;
    w.exact = [true; 4];
    for (x, y) in w.xs.iter().zip(&w.ys) {
        let a = predict(x, &w.m);
        for k in 0..4 {
            w.exact[k] &= same(&a, y, k)
        }
    }
    w.doubts = investigate(w, &ties, &Codes::new(book));
}
fn next_experiment(w: &mut World, s: &mut u64, carry: &[Files], book: &Book) -> Input {
    let n = w.xs.len();
    // Revisit the full search on an expanding schedule. A contradiction
    // brings the next visit forward. Keep a share for exploration even when
    // two cheap programs continue to disagree.
    if n > 0
        && (n <= 2
            || (w.invalidated && w.rushes < 9)
            || n >= w.age * 2
            || n >= w.age + 16
            || w.failed && n >= w.age + (w.age / 3).max(1))
    {
        refit(w, book);
    }
    if let Some(x) = control(w) {
        return x;
    }
    let anchors = focus(w);
    let scout = trial(w, s, carry, &anchors);
    if n >= 2 && n % 4 != 1 && !w.doubts.is_empty() {
        if let Some(x) = challenge(w, s, &scout, &anchors) {
            return x;
        }
    }
    scout
}
fn observe(w: &mut World, x: Input, y: Output) {
    let i = w.xs.len();
    if i > 0 {
        let a = predict(&x, &w.m);
        for d in &mut w.doubts {
            d.record(&x, &w.m, &a, &y, i)
        }
        w.doubts.sort_by_key(|d| -d.priority());
        if a != y {
            for k in 0..4 {
                if w.exact[k] && !same(&a, &y, k) {
                    w.invalidated = true;
                    w.exact[k] = false
                }
            }
            w.failed = true;
            w.surprise += 1;
        }
    }
    w.xs.push(x);
    w.ys.push(y)
}

fn emit(models: &[(String, Model)]) -> String {
    let mut src = String::from(ENGINE);
    src.push_str(
        "fn run(x:Input)->Output{let n=x.argv.first().map(|s|s.as_bytes()).unwrap_or_default();",
    );
    for (name, m) in models {
        let mut block = format!("if n==&{:?}{{return act(&x,&[", name.as_bytes());
        for p in m {
            block.push_str(&format!("&{:?},", p))
        }
        block.push_str("])}");
        if src.len() + block.len() < 2096800 {
            src.push_str(&block)
        }
    }
    src.push_str("Output{files:x.files,..Output::default()}}");
    src
}
fn learn(
    examples: Vec<Input>,
    _ask: &mut dyn FnMut(Input) -> Output,
    memory: Vec<u8>,
    seed: u64,
) -> Submission {
    let mut book = unpack(&memory);
    let mut s = seed;
    let mut names = Ordered::<String, Vec<Input>>::new();
    for mut x in examples {
        if x.argv.is_empty() {
            continue;
        }
        let name = x.argv[0].clone();
        if name.len() + 1 > 65536 || name.as_bytes().contains(&0) {
            continue;
        }
        let group = names.ensure(name, Vec::new);
        if group.len() >= 96 {
            continue;
        }
        if mass(&x) > 4096 {
            x.stdin.truncate(768);
            x.files = x
                .files
                .into_iter()
                .take(5)
                .map(|(k, mut v)| {
                    v.truncate(384);
                    (k, v)
                })
                .collect();
        }
        if allowed(&x) && mass(&x) <= 8192 {
            group.push(x)
        }
    }
    let mut worlds: Vec<_> = names
        .pairs()
        .map(|(name, ex)| World {
            name,
            ex,
            screen: 0,
            xs: Vec::new(),
            ys: Vec::new(),
            m: Vec::new(),
            alt: Vec::new(),
            surprise: 0,
            age: 0,
            failed: false,
            invalidated: false,
            exact: [false; 4],
            rushes: 0,
            doubts: Vec::new(),
        })
        .collect();
    let mut carry = Vec::<Files>::new();
    let budget = query_budget();
    let share = budget / worlds.len().max(1);
    if share <= 32 {
        for w in &mut worlds {
            w.screen = order_starters(&mut w.ex, 2 + share / 8);
        }
    }
    for _ in 0..budget {
        if worlds.is_empty() {
            break;
        }
        let j = (0..worlds.len())
            .min_by_key(|&i| {
                let w = &worlds[i];
                let n = w.xs.len();
                if n == 0 {
                    return 0;
                }
                1 + 1000 * n / (10 + 10 * w.surprise / n + 3 * w.failed as usize)
            })
            .unwrap();
        let w = &mut worlds[j];
        let x = next_experiment(w, &mut s, &carry, &book);
        if !allowed(&x) {
            break;
        }
        let (x, y) = observe_pair(x);
        if y.files != x.files
            && y.files.values().map(|a| a.len()).sum::<usize>() < 8192
            && y.files.len() <= 64
            && !carry.contains(&y.files)
        {
            carry.push(y.files.clone())
        }
        observe(w, x, y);
    }
    let mut models = Vec::new();
    for w in worlds {
        if w.xs.is_empty() {
            continue;
        }
        let (candidate, _) = solve(&w.xs, &w.ys, &book, true, &mut Ties::new());
        let m = reconcile(&w, candidate, &book);
        mine(&mut book, &m);
        models.push((w.name, m))
    }
    Submission {
        source: emit(&models),
        memory: pack(&book),
    }
}

const ENGINE: &str = "type T = Vec<Vec<u8>>;
type P = Vec<i32>;

fn dec(x: i32) -> Vec<u8> {
    x.to_string().into_bytes()
}
fn num(b: &[u8]) -> Option<i32> {
    if b.is_empty() || b.len() > 11 {
        return None;
    }
    let neg = b[0] == 45;
    if neg && b.len() == 1 {
        return None;
    }
    let mut z = 0i64;
    for &v in &b[neg as usize..] {
        if !v.is_ascii_digit() {
            return None;
        }
        z = z * 10 + (v - 48) as i64;
    }
    i32::try_from(if neg { -z } else { z }).ok()
}
fn lit(v: &[i32]) -> Vec<u8> {
    v.iter().map(|&b| b as u8).collect()
}
fn chars(v: &[u8]) -> Option<String> {
    String::from_utf8(v.to_vec()).ok()
}
fn size(t: &T) -> usize {
    t.iter().map(|v| v.len()).sum()
}
fn flat(t: &T) -> Vec<u8> {
    t.concat()
}

// A wire is local to a point on a tape. The two address spaces use the same circuit.
type W = [i32; 10];
fn pins(t: &T, i: usize, j: usize, rows: bool) -> W {
    let r = &t[i];
    let val = |k: usize| {
        if rows {
            t.get(k).and_then(|a| num(a)).unwrap_or(0)
        } else {
            r.get(k).copied().unwrap_or(0) as i32
        }
    };
    let (k, n) = if rows { (i, t.len()) } else { (j, r.len()) };
    [
        val(k),
        val(k.wrapping_sub(1)),
        val(k + 1),
        k as i32,
        (n - k - 1) as i32,
        n as i32,
        *r.first().unwrap_or(&0) as i32,
        *r.last().unwrap_or(&0) as i32,
        if rows { r.len() } else { i } as i32,
        if rows {
            t.get(i.wrapping_sub(1)).map_or(0, |v| v.len())
        } else {
            t.len()
        } as i32,
    ]
}

// Each instruction appends one neuron. Its operands can use earlier neurons.
fn pulse(p: &[i32], w: W) -> i32 {
    let mut s = [0i32; 24];
    s[..10].copy_from_slice(&w);
    let mut n = 10;
    let mut k = 0;
    while k + 3 <= p.len() && n < s.len() {
        let mut v = p[k + 1] as i64;
        let stop = k + 3 + 2 * p[k + 2] as usize;
        let f = p[k];
        k += 3;
        while k + 1 < stop && k + 1 < p.len() {
            v = v.saturating_add(s[p[k] as usize] as i64 * p[k + 1] as i64);
            k += 2;
        }
        s[n] = if f == 1 {
            (v >= 0) as i32
        } else {
            v.clamp(-2147483648, 2147483647) as i32
        };
        n += 1;
    }
    s[n - 1]
}
fn arity(op: i32) -> usize {
    if op < 10 {
        0
    } else if op < 40 {
        1
    } else {
        2
    }
}
fn pieces(a: &T, sep: &[u8], cap: usize) -> T {
    let mut t = T::new();
    for r in a {
        if sep.is_empty() {
            if r.len() + t.len() > cap {
                return T::new();
            }
            for &v in r {
                t.push(vec![v]);
            }
        } else {
            let mut start = 0;
            for (i, &b) in r.iter().enumerate() {
                if b == sep[0] {
                    if t.len() >= cap {
                        return T::new();
                    }
                    t.push(r[start..i].to_vec());
                    start = i + 1;
                }
            }
            t.push(r[start..].to_vec());
        }
    }
    t
}
fn coord(v: i32, n: usize) -> usize {
    if v < 0 {
        n.saturating_sub(v.unsigned_abs() as usize)
    } else {
        (v as usize).min(n)
    }
}
fn step(o: &[i32], a: &T, b: &T, x: &Input, cap: usize) -> T {
    let op = o[0];
    let p = &o[1..];
    let n = a.len();
    let mut z = T::new();
    let mut total = 0usize;
    match op {
        0 => (),
        1 => z.push(x.stdin.clone()),
        2 => z.extend(x.argv.iter().skip(1).map(|v| v.as_bytes().to_vec())),
        3 => z.extend(x.files.keys().map(|k| k.as_bytes().to_vec())),
        4 => z.push(lit(p)),
        10 => {
            let d = lit(p);
            if size(a) + n.saturating_sub(1) * d.len() <= cap {
                z.push(a.join(d.as_slice()))
            }
        }
        11 => z = pieces(a, &lit(p), cap.min(131072)),
        12 => z.push(dec(n as i32)),
        13 => z.extend(a.iter().map(|r| dec(r.len() as i32))),
        14 => z.extend(a.iter().rev().cloned()),
        15 => {
            let lo = coord(p[0], n);
            let hi = if p[1] == 0 { n } else { coord(p[1], n) };
            if hi > lo {
                z.extend_from_slice(&a[lo..hi])
            }
        }
        16 => {
            for k in a {
                if k.len() <= 1024 {
                    if let Some(v) = chars(k).and_then(|u| x.files.get(&u)) {
                        total += v.len();
                        if total > cap {
                            return T::new();
                        }
                        z.push(v.clone())
                    }
                }
            }
        }
        17 => z.push(dec(a
            .iter()
            .fold(0i32, |s, r| s.saturating_add(num(r).unwrap_or(0))))),
        18 => {
            // Count pairwise comparisons. The optional prefix limits the reduction.
            if n > 2048 || n * size(a) > 16000000 {
                return z;
            }
            for (i, u) in a.iter().enumerate() {
                let m = if p[0] == 0 { i } else { n };
                let c = a[..m]
                    .iter()
                    .filter(|&v| if p[1] == 0 { v == u } else { v < u })
                    .count() as i32;
                z.push(dec(c))
            }
        }
        19 => {
            for r in a {
                if p[0] == 0 {
                    z.push(vec![num(r).unwrap_or(0) as u8])
                } else {
                    z.push(dec(*r.first().unwrap_or(&0) as i32))
                }
            }
        }
        20..=23 => {
            let rows = op >= 22;
            let gate = op % 2 != 0;
            if !rows && size(a) > 1048576 {
                return z;
            }
            for (i, r) in a.iter().enumerate() {
                if rows {
                    let v = pulse(p, pins(a, i, 0, true));
                    if !gate {
                        z.push(dec(v))
                    } else if v != 0 {
                        z.push(r.clone())
                    }
                } else {
                    let mut out = Vec::with_capacity(r.len());
                    for (j, &u) in r.iter().enumerate() {
                        let v = pulse(p, pins(a, i, j, false));
                        if !gate {
                            out.push(v as u8)
                        } else if v != 0 {
                            out.push(u)
                        }
                    }
                    z.push(out)
                }
            }
        }
        24 => {
            let pass = match p[0] {
                0 => !a.is_empty(),
                1 => a.iter().any(|v| !v.is_empty()),
                2 => n == p[1] as usize,
                3 => n > p[1] as usize,
                4 => a.len() == 1 && a[0] == lit(&p[1..]),
                _ => a.contains(&lit(&p[1..])),
            };
            if pass {
                z.push(vec![49])
            }
        }
        25 => {
            for r in a {
                if !r.is_empty() {
                    z.push(r.clone())
                }
            }
        }
        40..=48 | 52 => {
            let m = b.len();
            // A singleton is still a sequence. Only an explicit broadcast
            // can repeat an operand, and only on the designated side.
            let (op, p, count) = if op == 52 {
                let count = match p[1] {
                    0 if n == 1 => m,
                    1 if m == 1 => n,
                    _ => return z,
                };
                (p[0], &p[2..], count)
            } else {
                (op, p, n.min(m))
            };
            if op == 48 {
                z.resize(count, Vec::new())
            }
            let mut work = 0usize;
            for i in 0..count {
                let u = &a[i % n];
                let v = &b[i % m];
                work = work.saturating_add(u.len() + v.len());
                if work > cap * 4 {
                    return T::new();
                }
                let h = num(v).unwrap_or(0);
                match op {
                    40 => {
                        let mut w = u.clone();
                        w.extend(v);
                        z.push(w)
                    }
                    41 => z.push(dec(num(u).unwrap_or(0).saturating_add(h))),
                    42 => z.push(dec(num(u).unwrap_or(0).saturating_sub(h))),
                    43 => z.push(dec(num(u).unwrap_or(0).saturating_mul(h))),
                    44 => z.push(dec(num(u).unwrap_or(0).checked_rem(h).unwrap_or(0))),
                    45 => {
                        if (u == v) == (p[0] != 0) {
                            z.push(u.clone())
                        }
                    }
                    46 => {
                        if v.len().saturating_mul(u.len()) > 8000000 {
                            return T::new();
                        }
                        let ok = v.is_empty() || u.windows(v.len()).any(|w| w == v);
                        if ok == (p[0] != 0) {
                            z.push(u.clone())
                        }
                    }
                    47 => {
                        if (h != 0) == (p[0] != 0) {
                            z.push(u.clone())
                        }
                    }
                    _ => {
                        if h >= 0 && (h as usize) < count {
                            z[h as usize] = u.clone()
                        }
                    }
                }
            }
        }
        49 => {
            z.extend_from_slice(a);
            z.extend_from_slice(b)
        }
        50 => {
            if let Some(h) = b.first().and_then(|w| num(w)) {
                let k = coord(h, n);
                match p[0] {
                    0 => {
                        if k < n {
                            z.push(a[k].clone())
                        }
                    }
                    1 => z.extend_from_slice(&a[..k]),
                    _ => z.extend_from_slice(&a[k..]),
                }
            }
        }
        51 => {
            if a.len().saturating_mul(b.len()) > 4000000 {
                return z;
            }
            for r in a {
                if b.contains(r) == (p[0] != 0) {
                    z.push(r.clone())
                }
            }
        }
        _ => (),
    }
    z
}
fn exec(p: &[i32], x: &Input, cap: usize) -> T {
    let mut at = 0;
    let mut stack = Vec::<T>::new();
    let blank = T::new();
    while at < p.len() {
        let k = at + 1 + p[at] as usize;
        let o = &p[at + 1..k];
        let m = arity(o[0]);
        let s = stack.len() - m;
        let t = step(
            o,
            stack.get(s).unwrap_or(&blank),
            stack.get(s + 1).unwrap_or(&blank),
            x,
            cap,
        );
        if size(&t) > cap || t.len() > cap.min(131072) {
            return T::new();
        }
        stack.truncate(s);
        stack.push(t);
        at = k;
    }
    stack.pop().unwrap_or_default()
}
fn leaf<'a>(mut p: &'a [i32], x: &Input) -> &'a [i32] {
    while p[0] != 0 {
        let k = p[0] as usize + 2;
        let j = k + p[1] as usize;
        p = if !exec(&p[2..k], x, 4194304).is_empty() {
            &p[k..j]
        } else {
            &p[j..]
        };
    }
    &p[1..]
}
fn act(x: &Input, r: &[&[i32]]) -> Output {
    let get = |i: usize| exec(leaf(r[i], x), x, 4194304);
    let mut y = Output {
        exit_code: num(&flat(&get(0))).unwrap_or(0),
        stdout: flat(&get(1)),
        stderr: flat(&get(2)),
        files: x.files.clone(),
    };
    for k in get(3) {
        if let Some(s) = chars(&k) {
            y.files.remove(&s);
        }
    }
    let keys = get(4);
    if !keys.is_empty() {
        let values = get(5);
        let mut used = 0;
        for (i, k) in keys.iter().take(512).enumerate() {
            if let Some(s) = chars(k) {
                let v = values
                    .get(if values.len() == 1 { 0 } else { i })
                    .cloned()
                    .unwrap_or_default();
                used += v.len();
                if used > 4194304 {
                    break;
                }
                y.files.insert(s, v);
            }
        }
    }
    y
}
";
