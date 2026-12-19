// PARALLAX
//
// Treat a discovery as a shorter message from someone who knows the
// answer to someone who knows the input. That message can be incomplete
// as a predictor and still be complete as a lossless code. The bytes it
// still has to transmit are new supervised learning problems. The same
// code measures what an experiment could change.
//
// What is supplied
//
// The interpreter and the search over terms build on Wickfold III.
// A value is a list of byte strings. Sources are empty, standard input,
// arguments excluding the name, file keys and literals. Operations cover
// splitting, joining, row selection, reversal, lengths, integer conversion,
// arithmetic, sums, comparison counts, indexing, membership, filtering,
// file lookup, routing and concatenation. Each output has a decision tree.
// Three trees act together on the incoming files by deleting and writing.
// The learner can edit expressions, branch tests, connections and weights.
// The initial pool offers empty and decimal zero literals, short slices,
// file reads, observed constants and frequent single bytes as separators.
//
// A neuron has a signed integer bias and sparse signed edges. It can see
// byte or numeric row values, neighbors, positions, extents, endpoints,
// row information and previous neurons. Activation is affine or a step.
// A circuit can map or gate bytes or rows, or decide a branch. The search
// solves small integer systems and looks for jumps in residuals ordered by
// a projection. The pins, local wiring options and projection search are
// inductive biases. The chosen sources, wires, thresholds, coefficients, guards,
// target spans, delimiters, exceptions and composition are inferred.
// There are no name features. The names only select studies and programs.
//
// What is learned
//
// A stream equation alternates computed spans with free spans. A free
// span can itself have a computed length. For example, the learner can
// know what occurs in the middle without knowing either end. On compatible
// rows, factor extracts the values still due. Splitting and fitting those
// values use the same expression space as fitting the full stream. Bound
// parts reenter that space, including neural functions. An incompatible
// row can be sent literally. Every refinement is priced on all rows.
// Trace equivalence reduces search. A second spelling, subtree cuts and
// rewiring restore some distinctions that a future input might reveal.
//
// At a fixed input history the bill for a claim is its program plus all
// repairs. The interpreter, names, inputs and incoming library are shared.
// One common tag distinguishes a stream equation from a closed tree.
// Omit that bit and one common leading bit per observation per port.
// For trees the latter is match or repair (the first gamma bit for status).
// For equations it selects an instantiation or a literal exception.
// An equation pays gamma(part count), one tag per part, one length flag
// per gap and the actual terms. Send each free span as its length plus
// eight bits per byte. With a length model send the signed difference.
// Alignment is only an encoder decision. All gap boundaries are decodable.
// Closed streams pay the cheapest of literal, splice and sparse repairs.
// Status pays for a signed delta. Files pay for a single map edit script.
// Six bits cover the instruction alphabet. Arity delimits subtrees. A
// branch pays for its test and both continuations. Gamma codes pay for
// variable integers without an assumed upper scale. Five bits address
// the 24 possible neuron slots. See price, Codes, correction and form_bits.
//
// For candidate input x, each retained theory proposes an outcome. For a
// free span, imagine transports bytes from the nearest observation under
// the input edit code, repeating or cutting to fit a predicted length.
// It uses zeros if necessary. This is a planning assumption only.
// Let B(h,y) be the current bill of h plus the cost of explaining y at x.
// The value of seeing y before choosing h is
//
//     min_h E[B(h,y)] - E[min_h B(h,y)].
//
// Use weights proportional to 2 raised to minus the current bill of each
// proposing theory. These are relative code weights on a finite set.
// Sum the values across ports and divide by one plus the edit bits from
// the nearest observation. Thus a cheap intervention that changes the
// preferred theory can beat large changes with predictable consequences.
// Seed controls, field exchanges, mutations and threshold probes supply
// possibilities. If the value rounds to zero, prefer a new distant input.
// Only ask supplies evidence. record charges every theory for the answer.
// A defeat or a missed prediction can trigger a fresh search mid-budget.
//
// Only closed trees are eligible for emission. Reusable terms come from
// claims that beat the empty model and also saved bits on later answers.
// Abstract one subtree as an argument. Rank the stored contexts by use
// count with a size tie break. A library call costs an opcode, a gamma
// rank and its argument. The current run cannot lower its own prices.
// Emit expanded expressions so the predictor needs no library.
//
// Invented experiment, empty memory, seed 1, eight calls
//
// The test callback returned concatenated argument bytes followed by each
// file byte in key order plus seven modulo 256. Files stayed unchanged.
// The two seed inputs set both argument and standard input to copper-bells
// and winter-rain respectively. The sole file x held byte 4 then byte 64.
// Two prefix equations each cost 34 bits, 12 for the form and 11 for each
// unexplained byte with length. The best closed predictor needed 48 bits.
//
// Call 3 shortened only standard input to copells. The argument survived
// in full. The argument equation reached 45 bits. Its rival reached 145.
// With the same seed and history, withholding open claims from planning
// chose empty standard input. The full planner valued this control at zero
// and the selected edit at 9.54 bits before dividing by intervention cost.
// An empty prefix makes a weak test because a gap can absorb the answer.
//
// After call 4 the shortest closed tree paired argument rows with file
// rows. It used a learned neuron with input weight 1 and bias 7. Call 5
// removed the file while keeping winter-rain and empty standard input.
// Pairing predicted no bytes. The answer was winter-rain. The old tree
// now cost 51 + 96 = 147 bits. Appending the two sequences retained the
// argument and neuron and cost 51 bits on the same five observations.
//
// I compiled the returned source separately. Across four argument cases,
// zero to three files and lengths 0, 1, 3 and 17, all 64 predictions
// matched. Replacing pulse by its current input left 28 matches, all
// with no file bytes. For argument ab and bytes [2,9,250] the suffix
// changed from [9,16,1] to [2,9,250]. The prediction kept ab both times.
//
// The returned 352 bytes contained seven contexts. A new callback added
// seven to standard input alone. Given just [60] -> [67], a cold learner
// chose a literal. With memory it predicted [9,16,1] for [2,9,250] but
// also copied any arguments. Its fourth call added argument 997 while
// keeping input 86907. It then dropped the spurious prefix and retained
// the neuron. Separate checks used zero and 256 calls and a shared budget
// of 64 across four invented callbacks. One study learned a step at 128
// and output b + 9 - 14 times that step, checked on every byte value.
//
// Limits. This is bounded MDL search. It gives no global minimum guarantee.
// Width limits, leftmost alignment and trace merging can hide useful laws.
// Free spans cover the two byte streams. Other ports have whole predictions
// and repairs. The planner samples outcomes and can miss novel alternatives.
// Later savings test a parent claim, so a stored part can still be wrong.
// These are self-tests on invented cases. No external evaluation was run.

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
        40..=48 => {
            let m = b.len();
            if n == 0 || m == 0 {
                return z;
            }
            let count = if n == 1 || m == 1 { n.max(m) } else { n.min(m) };
            if op == 48 {
                z.resize(n, Vec::new())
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
                        if h >= 0 && (h as usize) < n {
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
        let mut by_root = vec![Vec::new(); 52];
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
                if i + 2 < p.len() && root < 52 {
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
    let raw = 1 + payload(b.len());
    if a.is_empty() || b.is_empty() {
        return raw;
    }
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
        self.push(&[40], a, b);
        if wide {
            self.push(&[49], a, b);
        }
        if left && right {
            for op in 41..=44 {
                self.push(&[op], a, b);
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
                    self.push(&[op, k], a, b);
                }
            }
        }
    }
}

// Obtain local teaching signals by inverting map and deletion. An incompatible
// example is left to the outer program selector. All candidates are run forward.
fn labels(t: &Trace, y: &Trace, kind: i32, debt: &[i64]) -> Option<(i64, Vec<(W, i32)>)> {
    let mut d = Vec::new();
    let mut remaining = debt.iter().sum::<i64>();
    for (index, (a, b)) in t.iter().zip(y).enumerate() {
        if a.is_empty() || b.is_empty() {
            continue;
        }
        let n = d.len();
        let mut good = true;
        if kind == 22 {
            if a.len() != b.len() {
                continue;
            }
            for (i, v) in b.iter().enumerate() {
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
    ids.truncate(240);
    ids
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
        model[k] = q.p;
        rivals[k] = q.alt;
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

// A form is a byte equation. (true,p) contributes the bytes of p.
// (false,p) is a free variable. If p is present it predicts its length.
// The variables are local to each observation. They are never constants
// in the emitted code. A solved equation is just an ordinary expression.
type Form = Vec<(bool, P)>;
fn hole() -> (bool, P) {
    (false, Vec::new())
}
fn null_model() -> Model {
    vec![vec![0, 1, 0]; 6]
}
fn plain(p: &[i32]) -> P {
    let mut v = vec![0];
    v.extend(p);
    v
}
fn sequence(left: &[i32], right: &[i32]) -> P {
    if left.is_empty() {
        return right.to_vec();
    }
    if right.is_empty() {
        return left.to_vec();
    }
    let mut p = left.to_vec();
    p.extend(right);
    p.extend([1, 49]);
    p
}
fn replace(f: &Form, j: usize, piece: Form) -> Form {
    let mut out = Form::new();
    for (bound, p) in f[..j].iter().chain(&piece).chain(&f[j + 1..]) {
        if *bound && out.last().is_some_and(|v| v.0) {
            let last = out.last_mut().unwrap();
            last.1 = sequence(&last.1, p);
        } else {
            out.push((*bound, p.clone()))
        }
    }
    out
}
fn project(f: &Form) -> P {
    let mut p = Vec::new();
    for (known, term) in f {
        if *known {
            p = sequence(&p, term)
        }
    }
    p
}
fn form_bits(f: &Form, c: &Codes) -> i64 {
    // Positive part count, then a tag per piece. A gap has one more
    // bit saying whether there is a length expression.
    let mut bill = gamma(f.len() as u64) as i64;
    for (known, p) in f {
        bill += 1 + (!*known) as i64;
        if !p.is_empty() {
            bill += c.term(p) as i64
        }
    }
    bill
}
fn stream(y: &Output, k: usize) -> &[u8] {
    if k == 1 {
        &y.stdout
    } else {
        &y.stderr
    }
}
fn materialize(f: &Form, x: &Input) -> T {
    f.iter().map(|(_, p)| flat(&exec(p, x, 4194304))).collect()
}
fn width(bytes: &[u8]) -> usize {
    num(bytes).unwrap_or(0).max(0) as usize
}
fn locate(whole: &[u8], word: &[u8]) -> Option<usize> {
    if word.is_empty() {
        return Some(0);
    }
    if whole.len().saturating_mul(word.len()) > 2_000_000 {
        return None;
    }
    whole.windows(word.len()).position(|p| p == word)
}

// The decoder concatenates bound parts and the transmitted gap bytes.
// Choose a leftmost occurrence for interior anchors and respect both ends.
fn factor(f: &Form, values: &T, y: &[u8]) -> Option<(i64, Vec<(usize, usize)>)> {
    let mut extents = Vec::with_capacity(f.len());
    let mut at = 0;
    let mut bits = 0i64;
    for (j, (bound, p)) in f.iter().enumerate() {
        let from = at;
        if *bound {
            if !y[at..].starts_with(&values[j]) {
                return None;
            }
            at += values[j].len()
        } else {
            at = if j + 1 == f.len() {
                y.len()
            } else if j + 2 == f.len() {
                let n = y.len().checked_sub(values[j + 1].len())?;
                if n < at {
                    return None;
                }
                n
            } else {
                at + locate(&y[at..], &values[j + 1])?
            };
            let n = at - from;
            bits += 8 * n as i64
                + if p.is_empty() {
                    natural(n)
                } else {
                    signed(n as i64 - width(&values[j]) as i64)
                } as i64;
        }
        extents.push((from, at));
    }
    if at != y.len() {
        return None;
    }
    Some((bits, extents))
}
fn open_loss(f: &Form, v: &T, y: &[u8]) -> i64 {
    // One common bit selects raw exception or an instantiation.
    let raw = payload(y.len());
    factor(f, v, y).map_or(raw, |(n, _)| raw.min(n))
}
fn form_cost(l: &Lab, k: usize, f: &Form) -> i64 {
    form_bits(f, &l.codes)
        + l.xs
            .iter()
            .zip(l.ys)
            .map(|(x, y)| open_loss(f, &materialize(f, x), stream(y, k)))
            .sum::<i64>()
}
fn captures(l: &Lab, k: usize, f: &Form) -> Vec<Trace> {
    let mut gaps = vec![vec![T::new(); l.xs.len()]; f.len()];
    for (i, x) in l.xs.iter().enumerate() {
        let y = stream(&l.ys[i], k);
        let a = materialize(f, x);
        let raw = payload(y.len());
        if let Some((b, span)) = factor(f, &a, y) {
            if b <= raw {
                for (j, &(lo, hi)) in span.iter().enumerate() {
                    if !f[j].0 {
                        gaps[j][i] = vec![y[lo..hi].to_vec()]
                    }
                }
            }
        }
    }
    gaps
}

// Fit each remaining variable as another induction problem. Its labels
// come only from the unexplained bytes of a compatible observation.
struct Part {
    id: usize,
    rows: T,
}
fn materials(l: &Lab) -> Vec<Part> {
    let mut ids: Vec<_> = (1..l.pool.len())
        .filter(|&i| {
            let a = &l.pool[i];
            a.p.len() <= 128 && a.cost < 140 && weight(&a.t) < 60000
        })
        .collect();
    ids.sort_by_key(|&i| l.pool[i].cost);
    let mut chosen = l.rank(ids.clone(), if l.deep { 72 } else { 20 });
    chosen.extend(ids.into_iter().take(if l.deep { 128 } else { 40 }));
    chosen.sort_unstable();
    chosen.dedup();
    chosen
        .into_iter()
        .map(|id| Part {
            id,
            rows: l.pool[id].t.iter().map(flat).collect(),
        })
        .collect()
}
fn inject(l: &mut Lab, p: &[i32]) -> Option<usize> {
    if p.is_empty() || p.len() > 512 || l.space == 0 {
        return None;
    }
    let op = ops(p);
    let tag = op.last().unwrap()[0];
    let t: Trace = l.xs.iter().map(|x| exec(p, x, l.cap)).collect();
    if weight(&t) > 180000 {
        return None;
    }
    Some(l.intern(t, p.to_vec(), l.codes.term(p), tag))
}

fn splits(l: &Lab, atoms: &[Part], g: &Trace) -> Vec<Form> {
    // A bound span can be anywhere inside the variable. The MDL comparison
    // pays for the position by transmitting the lengths of adjacent gaps.
    let mut proposals = Vec::new();
    let mut lengths = Vec::new();
    let n = g.iter().filter(|a| !a.is_empty()).count();
    if n == 0 {
        return proposals;
    }
    let mut scored = Vec::new();
    for (idx, a) in atoms.iter().enumerate() {
        let c = &l.pool[a.id];
        let mut saved = [0i64; 4];
        let mut size_gain = 0;
        for (i, t) in g.iter().enumerate() {
            if t.is_empty() {
                continue;
            }
            let y = &t[0];
            let v = &a.rows[i];
            let len = y.len();
            let predicted = width(v);
            size_gain += natural(len) as i64 - signed(len as i64 - predicted as i64) as i64;
            if v.is_empty() || v.len() > len {
                continue;
            }
            let left = len - v.len();
            let raw = payload(len);
            if y == v {
                saved[0] += raw
            }
            if y.starts_with(v) {
                saved[1] += raw - payload(left)
            }
            if y.ends_with(v) {
                saved[2] += raw - payload(left)
            }
            if let Some(at) = locate(y, v) {
                saved[3] += raw - payload(at) - payload(left - at)
            }
        }
        for (shape, gain) in saved.into_iter().enumerate() {
            if gain > 0 {
                scored.push((c.cost as i64 - gain, idx, shape))
            }
        }
        if size_gain > 0 {
            lengths.push((c.cost as i64 - size_gain, idx))
        }
    }
    scored.sort_unstable();
    lengths.sort_unstable();
    for (_, idx, shape) in scored.into_iter().take(if l.deep { 18 } else { 9 }) {
        let c = &l.pool[atoms[idx].id];
        // Preserve both bindings when the current observations cannot
        // distinguish them. This is often the most useful next experiment.
        for p in [&c.p, &c.alt] {
            if p.is_empty() || p.len() > 128 {
                continue;
            }
            let mut child = Form::new();
            if shape & 2 != 0 {
                child.push(hole())
            }
            child.push((true, p.clone()));
            if shape & 1 != 0 {
                child.push(hole())
            }
            proposals.push(child)
        }
    }
    for (_, idx) in lengths.into_iter().take(3) {
        proposals.push(vec![(false, l.pool[atoms[idx].id].p.clone())])
    }
    proposals
}

fn fit_gap(l: &mut Lab, atoms: &[Part], g: &Trace, limit: usize) -> Vec<P> {
    let mut jobs = Vec::new();
    let mut seen = Ordered::new();
    let raw: Vec<_> = g
        .iter()
        .map(|r| if r.is_empty() { 0 } else { payload(size(r)) })
        .collect();
    for a in atoms {
        let c = &l.pool[a.id];
        if c.tag == 4 {
            continue;
        }
        for kind in 20..=23 {
            if kind == 23 && c.t.iter().all(|t| t.len() <= 1) {
                continue;
            }
            if let Some((debt, d)) = labels(&c.t, g, kind, &raw) {
                jobs.push((debt + c.cost as i64, a.id, kind, d));
            }
        }
    }
    jobs.sort_by_key(|q| q.0);
    let mut out = Vec::new();
    let mut spent = 0;
    for (_, id, kind, points) in jobs {
        if spent >= limit {
            break;
        }
        if !seen.put((kind, points.clone()), ()) {
            continue;
        }
        spent += 1;
        let source = l.pool[id].p.clone();
        for (_, o) in circuits(&points, kind, l.deep).into_iter().take(3) {
            let mut program = source.clone();
            program.extend(instr(&o));
            if program.len() <= 256 {
                inject(l, &program);
                out.push(program)
            }
        }
    }
    out
}

// Score a claim only on the output that it purports to explain. Keys,
// contents and deletions have observable meaning only as one file map.
struct Claim {
    model: Model,
    form: Form,
    total: i64,
    earned: i64,
}
fn cost_of(codes: &Codes, m: &Model, k: usize) -> i64 {
    let end = if k == 3 { 6 } else { k + 1 };
    m[k..end].iter().map(|p| codes.rule(p) as i64).sum()
}
fn rule_output(x: &Input, m: &Model, k: usize) -> Output {
    if k == 3 {
        return predict(x, m);
    }
    let r = flat(&exec(leaf(&m[k], x), x, 4194304));
    let mut y = Output::default();
    match k {
        0 => y.exit_code = num(&r).unwrap_or(0),
        1 => y.stdout = r,
        _ => y.stderr = r,
    }
    y
}
fn assess(h: &Claim, k: usize, x: &Input, y: &Output) -> i64 {
    if h.form.is_empty() {
        correction(&rule_output(x, &h.model, k), y, k)
    } else {
        open_loss(&h.form, &materialize(&h.form, x), stream(y, k))
    }
}
fn add_law(l: &Lab, k: usize, shelf: &mut Vec<Claim>, m: Model) {
    let end = if k == 3 { 6 } else { k + 1 };
    if shelf
        .iter()
        .any(|h| h.form.is_empty() && h.model[k..end] == m[k..end])
    {
        return;
    }
    let total = cost_of(&l.codes, &m, k)
        + l.xs
            .iter()
            .zip(l.ys)
            .map(|(x, y)| correction(&rule_output(x, &m, k), y, k))
            .sum::<i64>();
    shelf.push(Claim {
        model: m,
        form: Vec::new(),
        total,
        earned: 0,
    })
}
fn partial(f: Form, total: i64) -> Claim {
    Claim {
        model: Vec::new(),
        form: f,
        total,
        earned: 0,
    }
}

// Complete candidates and equations share the code length scale. A small
// separate beam for unfinished equations stops a cheap default from
// discarding useful parts before their complements have been discovered.
fn trim(shelf: &mut Vec<Claim>) {
    shelf.sort_by_key(|h| h.total);
    let mut closed = 0;
    let mut open = 0;
    shelf.retain(|h| {
        if h.form.is_empty() {
            closed += 1;
            closed <= 7
        } else {
            open += 1;
            open <= 6
        }
    });
}
fn discover(l: &mut Lab, k: usize, prior: &[Claim]) -> Vec<Claim> {
    let root = vec![hole()];
    let mut beam = vec![root.clone()];
    let mut open = Vec::new();
    let mut seen = Ordered::<Form, ()>::new();
    for h in prior.iter().filter(|h| !h.form.is_empty()).take(4) {
        let f = h.form.clone();
        beam.push(f.clone());
        open.push(partial(f.clone(), form_cost(l, k, &f)));
        seen.put(f, ());
    }
    let mut questions = Ordered::<u64, Vec<P>>::new();
    let mut calls = if l.deep { 14 } else { 5 };
    for depth in 0..if l.deep { 3 } else { 2 } {
        // A learned binding is available as a source for the next
        // deduction, including deductions on a different residual.
        let atoms = materials(l);
        let mut next = Vec::new();
        for f in beam {
            let gaps = captures(l, k, &f);
            for (j, g) in gaps.iter().enumerate() {
                if f[j].0 || g.iter().all(|t| size(t) == 0) {
                    continue;
                }
                let mut proposals = splits(l, &atoms, g);
                let signature = fingerprint(g);
                if let Some(stored) = questions.get(&signature) {
                    for p in stored {
                        proposals.push(vec![(true, p.clone())])
                    }
                } else if calls > 0 {
                    calls -= 1;
                    let limit = if f == root {
                        if l.deep {
                            36
                        } else {
                            9
                        }
                    } else if l.deep {
                        10
                    } else {
                        4
                    };
                    let learned = fit_gap(l, &atoms, g, limit);
                    for p in &learned {
                        proposals.push(vec![(true, p.clone())])
                    }
                    questions.put(signature, learned);
                }
                for proposal in proposals {
                    let child = replace(&f, j, proposal);
                    if child == f
                        || child.len() > 9
                        || child.iter().map(|v| v.1.len()).sum::<usize>() > 448
                        || !seen.put(child.clone(), ())
                    {
                        continue;
                    }
                    let closed = project(&child);
                    if !closed.is_empty() {
                        inject(l, &closed);
                    }
                    if child.iter().all(|v| v.0) {
                        continue;
                    }
                    let cost = form_cost(l, k, &child);
                    next.push((cost, child));
                }
            }
        }
        next.sort_by_key(|(cost, _)| *cost);
        next.truncate(if l.deep { 9 } else { 4 });
        beam = Vec::new();
        for (cost, f) in next {
            if depth < 2 {
                beam.push(f.clone())
            }
            open.push(partial(f, cost));
        }
        if beam.is_empty() {
            break;
        }
    }
    trim(&mut open);
    open
}

// Re-enter earlier equations as ingredients. Replaying them is mandatory:
// an expression that was compressed on yesterday's observations has no
// special privilege in today's comparison.
type Record = Vec<Vec<Claim>>;
fn winner(record: &Record) -> Model {
    let mut result = null_model();
    for (k, shelf) in record.iter().enumerate() {
        if let Some(h) = shelf
            .iter()
            .filter(|h| h.form.is_empty())
            .min_by_key(|h| h.total)
        {
            let end = if k == 3 { 6 } else { k + 1 };
            result[k..end].clone_from_slice(&h.model[k..end]);
        }
    }
    result
}
fn reopen(l: &mut Lab, old: &Record) {
    let mut terms = Vec::new();
    for (k, v) in old.iter().enumerate() {
        for c in v.iter().take(6) {
            if c.form.is_empty() {
                for p in &c.model[k..if k == 3 { 6 } else { k + 1 }] {
                    parts(p, &mut terms)
                }
            } else {
                for (_, p) in &c.form {
                    terms.push(p.clone())
                }
            }
        }
    }
    let mut distinct_terms = Ordered::new();
    for term in terms {
        if !term.is_empty() && distinct_terms.put(term.clone(), ()) {
            inject(l, &term);
        }
    }
}
fn investigate(l: &mut Lab, old: &Record, learn_gaps: bool) -> Record {
    let mut record: Record = (0..4).map(|_| Vec::new()).collect();
    let boundary = l.pool.len();
    if learn_gaps {
        for k in l.active.clone() {
            if k == 1 || k == 2 {
                record[k] = discover(l, k, &old[k]);
            } else if distinct(&l.goals[k]) {
                let atoms = materials(l);
                let g = l.goals[k].clone();
                fit_gap(l, &atoms, &g, if l.deep { 24 } else { 5 });
            }
        }
    } else {
        for k in [1, 2] {
            for h in &old[k] {
                if !h.form.is_empty() {
                    record[k].push(partial(h.form.clone(), form_cost(l, k, &h.form)))
                }
            }
        }
    }
    if l.deep {
        let front = l.rank((boundary..l.pool.len()).collect(), 44);
        for &id in &front {
            l.unary(id, true);
            for b in 1..boundary.min(9) {
                l.binary(id, b, false);
                l.binary(b, id, false);
            }
        }
    }
    let mut ties = Ties::new();
    let (m, other) = expose(l, &mut ties);
    for k in 0..4 {
        let shelf = &mut record[k];
        add_law(l, k, shelf, m.clone());
        add_law(l, k, shelf, null_model());
        for h in old[k].iter().filter(|v| v.form.is_empty()) {
            add_law(l, k, shelf, h.model.clone());
        }
        let end = if k == 3 { 6 } else { k + 1 };
        for j in k..end {
            // An unused channel with no observations of a change has no
            // fitted subexpression to challenge.
            if !l.active.contains(&j) {
                continue;
            }
            let mut r = m.clone();
            r[j] = other[j].clone();
            add_law(l, k, shelf, r);
            for id in shortlist(l, j).into_iter().take(5) {
                let c = &l.pool[id];
                for term in [&c.p, &c.alt] {
                    if !term.is_empty() {
                        let mut r = m.clone();
                        r[j] = plain(term);
                        add_law(l, k, shelf, r);
                    }
                }
            }
            for edit in cuts(&m[j], &ties).into_iter().take(24) {
                let mut r = m.clone();
                r[j] = edit;
                add_law(l, k, shelf, r);
            }
        }
        trim(shelf);
    }
    record
}

fn survey(xs: &[Input], ys: &[Output], book: &Book, shared: &Book, old: &Record, deep: bool) -> Record {
    let mut l = Lab::new(xs, ys, deep, book);
    l.initial();
    reopen(&mut l, old);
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
    recall(&mut l, shared, &slots);
    for &a in early.iter().take(16) {
        for &b in early.iter().take(8) {
            if a != b {
                l.push(&[51, 1], a, b);
                l.push(&[51, 0], a, b);
            }
        }
    }
    // Skip another expansion only if each active column already has a short exact fit.
    if xs.len() >= 4
        && l.active
            .iter()
            .all(|&k| l.pool.iter().any(|c| c.debt[k] == 0 && c.cost <= 40))
    {
        return investigate(&mut l, old, false);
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

    investigate(&mut l, old, true)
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
type Ties = Vec<(P, P)>;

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
                    ties.push((p.to_vec(), term));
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
                            ties.push((p.to_vec(), other.clone()));
                        }
                    }
                }
            }
        }
    }
    pair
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
fn wire_edits(o: &[i32]) -> Vec<P> {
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
                edits.push(z);
            }
        }
        if o[i + 1] != 0 {
            let mut z = o.to_vec();
            z[i + 1] = 0;
            edits.push(z);
        }
        for j in (i + 3..end).step_by(2) {
            let mut z = o.to_vec();
            z.drain(j..j + 2);
            z[i + 2] -= 1;
            edits.push(z);
            if o[j + 1].unsigned_abs() > 1 {
                let mut z = o.to_vec();
                z[j + 1] = o[j + 1].signum();
                edits.push(z);
            }
        }
        i = end;
    }
    edits
}
fn rewrite(p: &[i32], ties: &Ties) -> Vec<P> {
    let mut out = Vec::new();
    for s in spans(p).into_iter().rev() {
        let op = &p[s.at + 1..s.hi];
        let old = &p[s.lo..s.hi];
        let mut change = |new: &[i32]| {
            if new == old || out.len() >= 64 {
                return;
            }
            let mut q = p[..s.lo].to_vec();
            q.extend(new);
            q.extend(&p[s.hi..]);
            if q.len() <= 512 {
                out.push(q)
            }
        };
        for (a, b) in ties {
            if a == old {
                change(b)
            }
        }
        for &(lo, hi) in &s.children {
            change(&p[lo..hi])
        }
        if op[0] != 0 {
            change(&[1, 0])
        }
        if op[0] <= 4 {
            for k in 1..=3 {
                change(&[1, k])
            }
        }
        let mut changes = Vec::new();
        match op[0] {
            20..=23 => changes = wire_edits(op),
            10 | 11 if op.len() > 1 => changes.push(vec![op[0]]),
            15 => {
                for j in 1..=2 {
                    for d in [-1, 1] {
                        let mut z = op.to_vec();
                        z[j] = z[j].saturating_add(d);
                        changes.push(z);
                    }
                }
            }
            24 if op[1] == 2 || op[1] == 3 => {
                for d in [-1, 1] {
                    let mut z = op.to_vec();
                    z[2] = z[2].saturating_add(d).max(0);
                    changes.push(z);
                }
            }
            _ => (),
        }
        for z in changes {
            let mut term = p[s.lo..s.at].to_vec();
            term.extend(instr(&z));
            change(&term)
        }
    }
    out
}
fn cuts(p: &[i32], ties: &Ties) -> Vec<P> {
    if p[0] == 0 {
        return rewrite(&p[1..], ties)
            .into_iter()
            .map(|q| plain(&q))
            .collect();
    }
    let m = 2 + p[0] as usize;
    let n = m + p[1] as usize;
    let (g, a, b) = (&p[2..m], &p[m..n], &p[n..]);
    let mut out = vec![a.to_vec(), b.to_vec()];
    out.extend(
        rewrite(g, ties)
            .into_iter()
            .take(16)
            .map(|q| glue(&q, a, b)),
    );
    out.extend(cuts(a, ties).into_iter().take(40).map(|q| glue(g, &q, b)));
    out.extend(cuts(b, ties).into_iter().take(40).map(|q| glue(g, a, &q)));
    out
}

struct Bid {
    input: Input,
    value: i64,
    distance: i64,
}
struct Study {
    name: String,
    ex: Vec<Input>,
    xs: Vec<Input>,
    ys: Vec<Output>,
    record: Record,
    age: usize,
    stale: bool,
    urgent: usize,
    bid: Option<Bid>,
}
fn argument_bytes(x: &Input) -> Vec<u8> {
    let mut v = Vec::new();
    for s in x.argv.iter().skip(1) {
        v.extend_from_slice(s.as_bytes());
        v.push(0)
    }
    v
}
fn distance(a: &Input, b: &Input) -> i64 {
    patch(&a.stdin, &b.stdin)
        + patch(&argument_bytes(a), &argument_bytes(b))
        + map_patch(&a.files, &b.files)
}

// Generate a possible observation by transporting the free variables of
// one measured example. This intervention asks what would happen if only
// the claimed part changed. Speculation never enters the observations.
struct Prediction {
    y: Output,
    parts: T,
}
fn imagine(h: &Claim, k: usize, x: &Input, anchor: &Input, y: &Output) -> Prediction {
    if h.form.is_empty() {
        return Prediction {
            y: rule_output(x, &h.model, k),
            parts: T::new(),
        };
    }
    let f = &h.form;
    let old = stream(y, k);
    let parts = materialize(f, x);
    let parsed = factor(f, &materialize(f, anchor), old);
    let mut out = Vec::new();
    for (j, (bound, p)) in f.iter().enumerate() {
        if *bound {
            out.extend(&parts[j]);
            continue;
        }
        let r = if let Some((_, spans)) = &parsed {
            let (a, b) = spans[j];
            &old[a..b]
        } else {
            &[]
        };
        let n = if p.is_empty() {
            r.len()
        } else {
            width(&parts[j]).min(8192)
        };
        if r.is_empty() {
            out.resize(out.len() + n, 0)
        } else {
            out.extend(r.iter().copied().cycle().take(n))
        }
    }
    let mut answer = Output::default();
    if k == 1 {
        answer.stdout = out
    } else {
        answer.stderr = out
    }
    Prediction { y: answer, parts }
}

// Rows are possible answers, columns are decisions made before learning
// the answer. Row i has weight proportional to the code probability of
// theory i on the observations so far. Identical answers add their mass.
// Subtract each row minimum before averaging, to remove irreducible cost.
// Minimize AFTER averaging. Reversing this order would always give zero.
fn regret(v: &[Claim], k: usize, x: &Input, anchor: &Input, actual: &Output) -> f64 {
    if v.len() < 2 {
        return 0.0;
    }
    let predictions: Vec<_> = v.iter().map(|h| imagine(h, k, x, anchor, actual)).collect();
    let mut risk = vec![0.0; v.len()];
    let mut bill = vec![0; v.len()];
    let mut mass = 0.0;
    let base = v.iter().map(|h| h.total).min().unwrap();
    for (i, outcome) in predictions.iter().enumerate() {
        let weight = ((base - v[i].total) as f64).exp2();
        if weight == 0.0 {
            continue;
        }
        mass += weight;
        for (j, h) in v.iter().enumerate() {
            let cost = if h.form.is_empty() {
                correction(&predictions[j].y, &outcome.y, k)
            } else {
                open_loss(&h.form, &predictions[j].parts, stream(&outcome.y, k))
            };
            bill[j] = h.total + cost;
        }
        let best = *bill.iter().min().unwrap();
        for (r, &a) in risk.iter_mut().zip(&bill) {
            *r += weight * (a - best) as f64
        }
    }
    risk.into_iter().fold(f64::INFINITY, f64::min) / mass
}
fn consider(w: &Study, x: Input, best: &mut Option<Bid>) {
    if x.argv.first() != Some(&w.name) || mass(&x) > 8192 || !allowed(&x) || w.xs.contains(&x) {
        return;
    }
    let (distance, i) =
        w.xs.iter()
            .enumerate()
            .map(|(j, a)| (distance(a, &x), j))
            .min()
            .unwrap();
    let bits = w
        .record
        .iter()
        .enumerate()
        .map(|(k, v)| regret(v, k, &x, &w.xs[i], &w.ys[i]))
        .sum::<f64>();
    let value = (bits * 1048576.0 / (1 + distance) as f64) as i64;
    // With no material disagreement, seek the input least compressible
    // using an observed neighbor. Otherwise prefer an isolated contrast.
    let key = |val: i64, d: i64| (val, if val == 0 { d } else { -d });
    if best
        .as_ref()
        .is_none_or(|b| key(value, distance) > key(b.value, b.distance))
    {
        *best = Some(Bid {
            input: x,
            value,
            distance,
        })
    }
}
fn propose(w: &Study, carry: &[Files], s: &mut u64) -> Bid {
    let n = w.xs.len();
    if n < 2 {
        if let Some(x) = w.ex.iter().find(|x| !w.xs.contains(x)) {
            return Bid {
                input: x.clone(),
                value: 0,
                distance: 0,
            };
        }
    }
    if n == 0 {
        return Bid {
            input: Input {
                argv: vec![w.name.clone()],
                ..Input::default()
            },
            value: 0,
            distance: 0,
        };
    }
    let mut best = None;
    let mut abc = Vec::new();
    for x in w.xs.iter().take(10) {
        abc.extend(x.stdin.iter().take(64));
        for r in x.files.values().take(4) {
            abc.extend(r.iter().take(32))
        }
        for a in x.argv.iter().skip(1).take(4) {
            abc.extend(a.as_bytes().iter().take(32))
        }
    }
    for x in w.ex.iter().take(12) {
        consider(w, x.clone(), &mut best)
    }
    let mut edges = thresholds(&winner(&w.record));
    for h in w.record.iter().flatten() {
        for (_, p) in &h.form {
            if !p.is_empty() {
                edges.extend(thresholds(&vec![plain(p)]))
            }
        }
    }
    edges.sort_unstable();
    edges.dedup();
    // Single-port controls, exchanges between observations, and mutations
    // all go through the same comparison. No bonus for any particular edit.
    for _ in 0..4 {
        let x = &w.xs[pick(s, n)];
        let donor = &w.xs[pick(s, n)];
        for k in 0..3 {
            let mut v = x.clone();
            match k {
                0 => v.stdin = donor.stdin.clone(),
                1 => v.argv = donor.argv.clone(),
                _ => v.files = donor.files.clone(),
            }
            consider(w, v, &mut best);
        }
    }
    for &edge in edges.iter().take(5) {
        let x = &w.xs[pick(s, n)];
        let r = vec![
            edge.wrapping_sub(1) as u8,
            edge as u8,
            edge.wrapping_add(1) as u8,
        ];
        let mut v = x.clone();
        v.stdin = r.clone();
        consider(w, v, &mut best);
        if let Some(k) = x.files.keys().nth(pick(s, x.files.len())) {
            let mut v = x.clone();
            v.files.insert(k.clone(), r);
            consider(w, v, &mut best)
        }
        if x.argv.len() > 1 {
            let mut v = x.clone();
            let j = 1 + pick(s, x.argv.len() - 1);
            v.argv[j] = edge.to_string();
            consider(w, v, &mut best)
        }
    }
    for turn in 0..32 {
        let mut x = if turn >= 23 && best.is_some() {
            best.as_ref().unwrap().input.clone()
        } else {
            w.xs[pick(s, n)].clone()
        };
        let file = if !carry.is_empty() && pick(s, 2) == 0 {
            carry.get(pick(s, carry.len()))
        } else {
            Some(&w.ys[pick(s, n)].files)
        };
        tweak(&mut x, s, &abc, &edges, file);
        consider(w, x, &mut best)
    }
    best.unwrap_or_else(|| Bid {
        input: Input {
            argv: vec![w.name.clone()],
            stdin: fresh(s, &abc),
            files: Files::new(),
        },
        value: 0,
        distance: 0,
    })
}

fn same_explanation(a: &Claim, b: &Claim, k: usize) -> bool {
    if a.form != b.form {
        return false;
    }
    if !a.form.is_empty() {
        return true;
    }
    let end = if k == 3 { 6 } else { k + 1 };
    a.model[k..end] == b.model[k..end]
}
fn revise(w: &mut Study, prior: &Book, shared: &Book, deep: bool) {
    let mut next = survey(&w.xs, &w.ys, prior, shared, &w.record, deep);
    for (k, v) in next.iter_mut().enumerate() {
        for h in v {
            if let Some(old) = w.record[k].iter().find(|a| same_explanation(a, h, k)) {
                h.earned = old.earned;
            }
        }
    }
    w.record = next;
    w.age = w.xs.len();
    w.stale = false
}
fn record(w: &mut Study, x: Input, y: Output) {
    let null = Output {
        files: x.files.clone(),
        ..Output::default()
    };
    for (k, shelf) in w.record.iter_mut().enumerate() {
        let reference = correction(&null, &y, k);
        let mut leader = 0;
        for (i, h) in shelf.iter_mut().enumerate() {
            let extra = assess(h, k, &x, &y);
            h.total += extra;
            h.earned += reference - extra;
            if i == 0 {
                leader = h.total;
                if !h.form.is_empty() && extra == payload(stream(&y, k).len()) {
                    w.stale = true
                }
            } else if h.total < leader {
                w.stale = true
            }
        }
        // A correction to a previously closed explanation is also a
        // new residual problem even if no existing rival anticipated it.
        if let Some(h) = shelf.iter().find(|h| h.form.is_empty()) {
            if assess(h, k, &x, &y) > 0 {
                w.stale = true
            }
        }
        shelf.sort_by_key(|h| h.total)
    }
    w.xs.push(x);
    w.ys.push(y);
}
fn dispatch(w: &mut Study, prior: &Book, shared: &Book, carry: &[Files], s: &mut u64) {
    let n = w.xs.len();
    if n > 0
        && (n <= 2
            || n >= w.age * 2
            || n >= w.age + 24
            || w.stale && (w.urgent < 6 || n >= w.age + (w.age / 3).max(1)))
    {
        if w.stale {
            w.urgent += 1
        }
        revise(w, prior, shared, n >= 2);
    }
    w.bid = Some(propose(w, carry, s))
}

// Publish only discoveries that saved bits on answers received AFTER
// their invention and also beat the empty program on all the data.
// New fragments may suggest experiments now. They cannot give themselves
// shorter codes in the same session. Only the incoming book sets prices.
fn publish(w: &Study, book: &mut Book) {
    let null = null_model();
    for (k, shelf) in w.record.iter().enumerate() {
        let empty =
            w.xs.iter()
                .zip(&w.ys)
                .map(|(x, y)| {
                    correction(
                        &Output {
                            files: x.files.clone(),
                            ..Output::default()
                        },
                        y,
                        k,
                    )
                })
                .sum::<i64>()
                + if k == 3 { 21 } else { 7 };
        for open in [false, true] {
            if let Some(h) = shelf
                .iter()
                .find(|h| (!h.form.is_empty()) == open && h.earned > 0 && h.total < empty)
            {
                if open {
                    for (_, p) in &h.form {
                        if !p.is_empty() {
                            mine(book, &vec![plain(p)])
                        }
                    }
                } else {
                    let end = if k == 3 { 6 } else { k + 1 };
                    let mut m = null.clone();
                    m[k..end].clone_from_slice(&h.model[k..end]);
                    mine(book, &m)
                }
            }
        }
    }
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
    ask: &mut dyn FnMut(Input) -> Output,
    memory: Vec<u8>,
    seed: u64,
) -> Submission {
    let prior = unpack(&memory);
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
    let mut studies: Vec<_> = names
        .pairs()
        .map(|(name, ex)| Study {
            name,
            ex,
            xs: Vec::new(),
            ys: Vec::new(),
            age: 0,
            urgent: 0,
            stale: false,
            bid: None,
            record: (0..4).map(|_| Vec::new()).collect(),
        })
        .collect();
    let mut shared = Book::new();
    let mut carry = Vec::<Files>::new();
    for _ in 0..query_budget() {
        if studies.is_empty() {
            break;
        }
        for w in &mut studies {
            if w.bid.is_none() {
                dispatch(w, &prior, &shared, &carry, &mut s)
            }
        }
        // Acquire initial controls, then allocate calls by the best
        // offered experiment with diminishing share for repeated visits.
        let j = (0..studies.len())
            .max_by_key(|&i| {
                let w = &studies[i];
                let n = w.xs.len();
                (
                    2usize.saturating_sub(n),
                    w.bid.as_ref().unwrap().value / (1 + n as i64),
                    usize::MAX - n,
                )
            })
            .unwrap();
        let w = &mut studies[j];
        let x = w.bid.take().unwrap().input;
        if !allowed(&x) {
            break;
        }
        let y = ask(x.clone());
        if y.files != x.files
            && y.files.len() <= 64
            && y.files.values().map(|a| a.len()).sum::<usize>() <= 8192
            && !carry.contains(&y.files)
        {
            carry.push(y.files.clone())
        }
        record(w, x, y);
        if w.xs.len() >= 4 && w.xs.len().is_power_of_two() {
            publish(w, &mut shared)
        }
    }
    let mut memory = prior.clone();
    let mut models = Vec::new();
    for mut w in studies {
        if w.xs.is_empty() {
            continue;
        }
        publish(&w, &mut memory);
        revise(&mut w, &prior, &shared, true);
        models.push((w.name, winner(&w.record)));
    }
    Submission {
        source: emit(&models),
        memory: pack(&memory),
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
        40..=48 => {
            let m = b.len();
            if n == 0 || m == 0 {
                return z;
            }
            let count = if n == 1 || m == 1 { n.max(m) } else { n.min(m) };
            if op == 48 {
                z.resize(n, Vec::new())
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
                        if h >= 0 && (h as usize) < n {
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
