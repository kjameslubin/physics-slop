// Skeinfin IV. Postfix expressions over integer sequences. A scalar is a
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

// A basic cell has three gates. A wide cell also has two lag wires,
// a second parameter and two more gates. Select gates use a previous
// gate as their condition. Unused registers start at zero on every step.
fn sf_step(w: &[i32], x: i32, aux: i32, state: i32, j: usize, prev: i32, lag: i32) -> (i32, i32, usize) {
    let mut r = [x, aux, state, j as i32, w[1], 1, 0, 0, 0, 0, prev, lag, sf_at(w, 15), 0, 0];
    for k in 0..if w.len() == 22 { 5 } else { 3 } {
        let (t, dst) = if k < 3 { (2 + 3 * k, 7 + k) } else { (16 + 3 * (k - 3), 10 + k) };
        let (a, b) = (r[w[t + 1] as usize], r[w[t + 2] as usize]);
        r[dst] = match w[t] {
            26 => {
                if j == 0 {
                    b
                } else {
                    a
                }
            }
            23..=25 => {
                if r[(w[t] - 16) as usize] != 0 {
                    a
                } else {
                    b
                }
            }
            f => sf_fun(f, a, b),
        }
    }
    (r[w[11] as usize], r[w[12] as usize], r[w[13] as usize].clamp(0, 256) as usize)
}
fn sf_fold(a: &[i32], b: Option<&[i32]>, w: &[i32], mut state: i32) -> SfCode {
    let n = b.map_or(a.len(), |v| a.len().min(v.len()));
    let mut out = Vec::with_capacity(n.min(SF_LIMIT));
    let (mut prev, mut lag) = (0, 0);
    for j in 0..n {
        let i = if w[0] == 0 { j } else { n - 1 - j };
        let (next, value, count) = sf_step(w, a[i], b.map_or(0, |v| v[i]), state, j, prev, lag);
        lag = prev;
        prev = a[i];
        state = next;
        if count > 0 {
            out.resize((out.len() + count).min(SF_LIMIT), value);
            if out.len() >= SF_LIMIT {
                break;
            }
        }
    }
    if w[14] == 1 || w[14] == 2 && state != 0 {
        out.push(state)
    }
    if w[0] != 0 {
        out.reverse()
    }
    out
}

// Index relative to the direction of traversal. Boundaries can use
// zero padding, a cyclic extension, or the nearest endpoint.
fn sf_neighbor_at(a: &[i32], j: usize, d: i32, offset: i32, edge: i32) -> i32 {
    if a.is_empty() {
        return 0;
    }
    let n = a.len() as i32;
    let t = (j as i32).wrapping_add(offset);
    let i = match edge {
        1 => t.rem_euclid(n),
        2 => t.clamp(0, n - 1),
        _ => {
            if t < 0 || t >= n {
                return 0;
            } else {
                t
            }
        }
    };
    a[if d == 0 { i } else { n - 1 - i } as usize]
}
fn sf_feature(a: &[i32], j: usize, d: i32, x: i32, s: i32, f: i32, edge: i32) -> i32 {
    match f {
        0 => x,
        1..=3 => sf_neighbor_at(a, j, d, -f, edge),
        4..=6 => sf_neighbor_at(a, j, d, f - 3, edge),
        7 => j as i32,
        8 => s,
        9 => x.wrapping_add(s),
        10 => x.wrapping_sub(s),
        11 => x.wrapping_sub(sf_neighbor_at(a, j, d, -1, edge)),
        12 => x.wrapping_add(sf_neighbor_at(a, j, d, -1, edge)),
        13 => x.wrapping_add(s).wrapping_sub(sf_neighbor_at(a, j, d, -1, edge)),
        14 => x.wrapping_add(s).wrapping_add(sf_neighbor_at(a, j, d, -1, edge)),
        _ => s.wrapping_add(sf_neighbor_at(a, j, d, -1, edge)),
    }
}
fn sf_move(action: i32, s: i32, x: i32, k: i32) -> i32 {
    match action {
        0 => s,
        1 => (s + 1) % k,
        2 => 0,
        3 => 1,
        4 => (s + k - 1) % k,
        5 => x.rem_euclid(k),
        6 => (s + 1).min(k - 1),
        7 => (s - 1).max(0),
        // An irregular quotient needs at most six three-bit destinations.
        _ => ((action >> (3 * s)) & 7) % k,
    }
}
fn sf_route(a: &[i32], j: usize, x: i32, s: i32, w: &[i32]) -> (i32, usize) {
    let f = sf_feature(a, j, w[0], x, s, w[1], w[8]);
    let cond = sf_fun(w[2], f, w[3]) != 0;
    let next = sf_move(if cond { w[5] } else { w[6] }, s, x, w[4]);
    let branch = match w[7] {
        0 => s,
        1 => next,
        2 => cond as i32,
        _ => (s + cond as i32) % w[4],
    };
    (next, branch as usize)
}
fn sf_linear(x: i32, prev: i32, r: &[i32]) -> i32 {
    x.wrapping_mul(r[0]).wrapping_add(prev.wrapping_mul(r[1])).wrapping_add(r[2])
}
fn sf_machine(a: &[i32], w: &[i32]) -> SfCode {
    let mut state = 0;
    let mut out = vec![0; a.len()];
    for j in 0..a.len() {
        let i = if w[0] == 0 { j } else { a.len() - 1 - j };
        let (next, branch) = sf_route(a, j, a[i], state, w);
        let prev = sf_neighbor_at(a, j, w[0], -1, w[8]);
        out[i] = sf_quant(sf_linear(a[i], prev, &w[10 + 3 * branch..]), w[9]);
        state = next
    }
    out
}
// A stride or a predicate closes the current segment. Reset, emission
// order, multiplicity and final partial delivery are independent choices.
fn sf_segments(a: &[i32], w: &[i32]) -> SfCode {
    let mut out = vec![];
    let mut state = w[7];
    let mut pending = false;
    for j in 0..a.len() {
        let x = sf_neighbor_at(a, j, w[0], 0, 0);
        let old = state;
        let value = sf_feature(a, j, w[0], x, state, w[13], w[14]);
        state = sf_quant(sf_fun(w[6], state, value), w[8]);
        let fire = if w[1] > 0 {
            j as i32 % w[1] == w[2]
        } else {
            sf_fun(w[4], sf_feature(a, j, w[0], x, old, w[3], w[14]), w[5]) != 0
        };
        pending = !fire;
        if w[12] == 1 {
            out.push(x)
        }
        if fire {
            let item = match w[10] {
                1 => x,
                2 => old,
                _ => state,
            };
            out.push(item);
            if w[12] == 2 {
                out.push(item)
            }
            if w[9] != 0 {
                state = w[7]
            }
        }
        if w[12] == 3 {
            out.push(x)
        }
        if out.len() >= SF_LIMIT {
            break;
        }
    }
    if pending && w[11] != 0 {
        out.push(state)
    }
    if w[0] != 0 {
        out.reverse()
    }
    out
}
fn sf_local(a: &[i32], j: usize, w: &[i32]) -> i32 {
    let x = sf_neighbor_at(a, j, w[7], 0, 0);
    let u = sf_neighbor_at(a, j, w[7], w[0], w[2]);
    let v = sf_neighbor_at(a, j, w[7], w[1], w[2]);
    sf_quant(sf_fun(w[4], sf_fun(w[3], x, u), v), w[5])
}
fn sf_windows(a: &[i32], w: &[i32]) -> SfCode {
    let mut out: SfCode = (w[6] as usize..a.len()).map(|j| sf_local(a, j, w)).collect();
    if w[7] != 0 {
        out.reverse()
    }
    out
}
// The hidden and readout units see x, feedback, two selectable window
// positions, an auxiliary item and the step number.
fn sf_unit(w: &[i32], u: [i32; 6]) -> i32 {
    let mut h = w[5].wrapping_add(w[16].wrapping_mul(u[5]));
    let mut z = w[12].wrapping_add(w[17].wrapping_mul(u[5]));
    for j in 0..5 {
        h = h.wrapping_add(u[j].wrapping_mul(w[j]));
        z = z.wrapping_add(u[j].wrapping_mul(w[6 + j]));
    }
    z.wrapping_add(h.max(0).wrapping_mul(w[11]))
}
fn sf_quant(z: i32, q: i32) -> i32 {
    if q == 0 {
        z
    } else {
        z.wrapping_rem_euclid(q)
    }
}
fn sf_net_inputs(
    a: &[i32],
    b: Option<&[i32]>,
    n: usize,
    d: i32,
    j: usize,
    s: i32,
    window: &[i32],
) -> [i32; 6] {
    let index = |k| if d == 0 { k } else { n - 1 - k };
    let i = index(j);
    [
        a[i],
        s,
        if window.is_empty() {
            if j > 0 {
                a[index(j - 1)]
            } else {
                0
            }
        } else {
            sf_neighbor_at(&a[..n], j, d, window[0], window[2])
        },
        b.map_or(0, |v| v[i]),
        j as i32,
        if window.is_empty() {
            if j >= 2 {
                a[index(j - 2)]
            } else {
                0
            }
        } else {
            sf_neighbor_at(&a[..n], j, d, window[1], window[2])
        },
    ]
}
fn sf_net(a: &[i32], b: Option<&[i32]>, w: &[i32]) -> SfCode {
    let n = b.map_or(a.len(), |v| a.len().min(v.len()));
    let skip = w[18] as usize;
    let m = n.saturating_sub(skip);
    let mut out = vec![0; m];
    let mut s = w[14];
    for j in 0..m {
        let u = sf_net_inputs(a, b, n, w[13], j + skip, s, &w[19..]);
        s = sf_quant(sf_unit(w, u), w[15]);
        out[if w[13] == 0 { j } else { m - 1 - j }] = s;
    }
    out
}
fn sf_join<'a>(items: impl Iterator<Item = &'a String>, sep: &[i32], tail: bool) -> SfCode {
    let mut out = vec![];
    let mut any = false;
    for item in items {
        if any {
            out.extend(sep)
        }
        any = true;
        out.extend(item.bytes().map(i32::from))
    }
    if tail && any {
        out.extend(sep)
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
        let mut a = if op >= 4 && op != 6 && op != 7 && op != 32 {
            stack.pop().unwrap_or_default()
        } else {
            Vec::new()
        };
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
            32 => {
                let kind = sf_read(&mut p);
                let tail = sf_read(&mut p) != 0;
                let len = sf_read(&mut p) as usize;
                let sep = sf_take(&mut p, len);
                a = if kind == 0 {
                    sf_join(x.files.keys(), sep, tail)
                } else {
                    sf_join(x.argv.iter().skip(1), sep, tail)
                }
            }
            33 | 34 => {
                let end = sf_read(&mut p);
                let found = a.last() == Some(&end);
                if op == 33 {
                    if found {
                        a.pop();
                    }
                } else {
                    a = if found { vec![end] } else { vec![] }
                }
            }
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
                let w = sf_take(&mut p, if mode & 4 != 0 { 22 } else { 15 });
                a = if mode & 1 != 0 {
                    sf_fold(&stack.pop().unwrap_or_default(), Some(&a), w, s)
                } else {
                    sf_fold(&a, None, w, s)
                }
            }
            21 => {
                let two = sf_read(&mut p);
                let w = sf_take(&mut p, if two == 2 { 22 } else { 19 });
                a = if two == 1 {
                    sf_net(&stack.pop().unwrap_or_default(), Some(&a), w)
                } else {
                    sf_net(&a, None, w)
                }
            }
            35 => {
                let n = 10 + 3 * sf_at(p, 4) as usize;
                a = sf_machine(&a, sf_take(&mut p, n))
            }
            36 => a = sf_segments(&a, sf_take(&mut p, 15)),
            37 => a = sf_windows(&a, sf_take(&mut p, 8)),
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
        // A final record represents a learned absence constraint.
        // Evaluate it after the predicted status and file edits are known.
        if port == 4 {
            if (code[0] != 0 && y.files != x.files) || code[1..].contains(&y.exit_code) {
                y.stderr.clear()
            }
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

// Training only. Set true to disable neural fitting and neural prior updates.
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
            14..=16 | 24..=26 | 29..=31 | 33 | 34 => {
                sf_read(&mut p);
                4
            }
            32 => {
                let head = sf_take(&mut p, 3);
                let sep = sf_take(&mut p, head[2] as usize);
                5 + sep.iter().map(|&v| sf_cost(v)).sum::<i64>()
            }
            20 => {
                let wide = sf_at(p, 1) & 4 != 0;
                let w = sf_take(&mut p, if wide { 24 } else { 17 });
                9 + sf_cost(w[0])
                    + sf_cost(w[3])
                    + 3 * (w[4..13].chunks(3).filter(|t| t[0] != 22).count() as i64)
                    + (w[16] != 0) as i64 * 3
                    + if wide { 6 + sf_cost(w[17]) } else { 0 }
            }
            21 => {
                let kind = sf_read(&mut p);
                let w = sf_take(&mut p, if kind == 2 { 22 } else { 19 });
                12 + w.iter().filter(|&&v| v != 0).map(|&v| 2 + sf_cost(v)).sum::<i64>()
            }
            35 => {
                let k = sf_at(p, 4) as usize;
                let w = sf_take(&mut p, 10 + 3 * k);
                16 + 4 * k as i64
                    + w[5..7].iter().filter(|&&f| f > 7).count() as i64 * 10
                    + sf_cost(w[3])
                    + sf_cost(w[9])
                    + w[10..].iter().map(|&v| sf_cost(v)).sum::<i64>()
            }
            36 => {
                let w = sf_take(&mut p, 15);
                12 + sf_cost(w[1])
                    + sf_cost(w[5])
                    + sf_cost(w[8])
                    + w.iter().filter(|&&x| x != 0).count() as i64
            }
            37 => {
                let w = sf_take(&mut p, 8);
                12 + sf_cost(w[5]) + sf_cost(w[0]) + sf_cost(w[1])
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
    fn add(&mut self, p: SfCode) {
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
            let shape = sf_instructions(&p);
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
            self.add(vec![-2]);
            self.add(vec![-1])
        }
        self.add(if self.port == 0 { sf_k(0) } else { sf_lit(&[]) });
        let mut freq: BTreeMap<SfCode, usize> = BTreeMap::new();
        for t in self.truth.iter().flatten() {
            if t.len() <= 4096 {
                *freq.entry(t.clone()).or_default() += 1
            }
        }
        let mut top: Vec<_> = freq.into_iter().map(|(a, n)| (n, a)).collect();
        top.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.len().cmp(&b.1.len())));
        for (_, lit) in top.into_iter().take(20) {
            self.add(sf_lit(&lit))
        }
        if self.truth.iter().all(|v| *v == self.truth[0])
            && (self.port == 0 || self.truth[0].as_ref().map_or(true, |v| v.is_empty()))
        {
            return;
        }
        for s in src {
            self.add(s.clone());
            if s.len() < 8 {
                for op in [10, 11] {
                    self.add(sf_cat(s, &[op]))
                }
                if self.port != 0 {
                    self.add(sf_cat(s, &[10, 9]))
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
        if matches!(self.port, 1 | 2)
            && ids.iter().all(|&i| self.truth[i].as_ref().is_some_and(Vec::is_empty))
        {
            return;
        }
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
            if w.p != [-2] && ids.iter().any(|&i| w.loss[i] == 0) {
                for (test, _) in guard.iter() {
                    let pattern = sf_layout(test);
                    if !pattern.is_empty() {
                        learned.push(pattern)
                    }
                }
            }
            if !w.shape.is_empty() {
                let hits = ids.iter().filter(|&&i| w.loss[i] == 0).count();
                // Save every selected cell. One vote for a weak rule,
                // up to eight votes for a repeatedly confirmed one.
                let votes = (hits * 8 + ids.len() - 1) / ids.len();
                for _ in 0..votes.min(hits) {
                    if let Some((a, b)) = sf_pair_cells(&w.shape) {
                        learned.push(a.to_vec());
                        learned.push(b.to_vec())
                    }
                    learned.push(w.shape.clone())
                }
            }
        }
    }
}
// Decode complete instructions to avoid mistaking integer literals for
// learned cells. Remove the readout bias before transferring a network.
fn sf_stencil(mut p: &[i32]) -> (usize, SfCode) {
    let size = p.len();
    while !p.is_empty() {
        let n = match p[0] {
            1 | 2 | 14..=16 | 24..=26 | 29..=31 | 33 | 34 => 2,
            12 | 17 | 23 => 3,
            3 => 2 + sf_at(p, 1) as usize,
            32 => 4 + sf_at(p, 3) as usize,
            20 => {
                if sf_at(p, 2) & 4 != 0 {
                    25
                } else {
                    18
                }
            }
            21 => {
                if sf_at(p, 1) == 2 {
                    24
                } else {
                    21
                }
            }
            35 => 11 + 3 * sf_at(p, 5) as usize,
            36 => 16,
            37 => 9,
            _ => 1,
        };
        let cell = sf_take(&mut p, n);
        if matches!(cell[0], 20 | 21 | 35..=37) && sf_valid_cell(cell) {
            let mut c = cell.to_vec();
            if c[0] == 21 {
                c[14] = 0
            }
            // The transition and slopes are reusable. Intercepts are
            // fitted on the new responses, as is the input expression.
            if c[0] == 35 {
                for r in c[11..].chunks_mut(3) {
                    r[2] = 0
                }
            }
            return (size - p.len() - n, c);
        }
    }
    (0, vec![])
}
// Recover separator hypotheses from the gap after the first member.
// A candidate must reproduce the complete collection on at least one
// observation. Other rows, including empty collections, score it normally.
fn sf_collections(pairs: &[SfPair], src: &mut Vec<SfCode>) {
    let mut counts = BTreeMap::new();
    for (x, y) in pairs {
        for kind in 0..=1 {
            let items: Vec<_> =
                if kind == 0 { x.files.keys().collect() } else { x.argv.iter().skip(1).collect() };
            if items.is_empty() {
                continue;
            }
            for data in [&y.stdout, &y.stderr]
                .into_iter()
                .chain(y.files.iter().filter(|(k, v)| x.files.get(*k) != Some(*v)).map(|(_, v)| v).take(4))
            {
                if !data.starts_with(items[0].as_bytes()) || data.is_empty() {
                    continue;
                }
                let size: usize = items.iter().map(|s| s.len()).sum();
                if size > data.len() {
                    continue;
                }
                for tail in [0, 1] {
                    let gaps = items.len() - 1 + tail;
                    if gaps == 0 || (data.len() - size) % gaps != 0 {
                        continue;
                    }
                    let n = (data.len() - size) / gaps;
                    if n > 32 || tail != 0 && n == 0 {
                        continue;
                    }
                    let sep = sf_nums(&data[items[0].len()..items[0].len() + n]);
                    if sf_bytes(&sf_join(items.iter().copied(), &sep, tail != 0)) == *data {
                        let p = sf_cat(&[32, kind, tail as i32, n as i32], &sep);
                        *counts.entry(p).or_insert(0usize) += items.len().min(8)
                    }
                }
            }
        }
    }
    let mut ranked: Vec<_> = counts.into_iter().collect();
    ranked.sort_by_key(|(_, n)| usize::MAX - *n);
    for (p, _) in ranked.into_iter().take(16) {
        src.push(p)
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
    sf_collections(pairs, &mut src);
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
        // A named dependency distinguishes absent data from an
        // unrelated collection of exactly the same size.
        let cost = match p.as_slice() {
            [1, i, 5] if *i > 0 => 3,
            [6, 3, 1, _, 15, 10] => 4,
            _ => sf_fee(&p),
        };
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
    // Compose existence, arity and value tests. Keep the guards that
    // also predict an observed status boundary.
    let arity = pairs.iter().map(|t| t.0.argv.len() - 1).max().unwrap_or(0).min(8);
    let mut conditions = Vec::new();
    for i in 1..=arity as i32 {
        conditions.push(vec![6, 3, 1, i, 15, 15]);
        conditions.push(vec![6, 3, 1, i, 15, 10]);
        conditions.push(vec![1, i, 10, 3, 1, 0, 15, 11]);
        if i > 1 {
            conditions.push(vec![1, 1, 1, i, 22, 3, 1, 0, 15, 10])
        }
    }
    if pairs.iter().any(|(_, y)| y.exit_code != pairs[0].1.exit_code) {
        for i in 1..=arity as i32 {
            let exists = [1, i, 5];
            if !pairs.iter().any(|(x, _)| sf_at(&sf_eval(x, &exists), 0) != 0) {
                continue;
            }
            for test in &conditions {
                let and = sf_bin(&exists, test, &[14, 6]);
                let mut by_status = BTreeMap::new();
                if pairs.iter().all(|(x, y)| {
                    let pass = sf_at(&sf_eval(x, &and), 0) != 0;
                    *by_status.entry(y.exit_code).or_insert(pass) == pass
                }) {
                    push(and)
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
// Only split canonical integer sequences with an observed internal
// separator. A string of digits alone gives no evidence for tokenization.
fn sf_delimiter(rows: &[SfCode]) -> Option<i32> {
    let digit = |v: i32| (b'0' as i32..=b'9' as i32).contains(&v);
    let sep = rows.iter().flatten().copied().find(|&v| !digit(v) && v != b'-' as i32)?;
    let mut split = false;
    for row in rows {
        let mut n = 0;
        for field in row.split(|&v| v == sep).filter(|v| !v.is_empty()) {
            let body = field.strip_prefix(&[b'-' as i32]).unwrap_or(field);
            if body.is_empty() || !body.iter().copied().all(digit) {
                return None;
            }
            n += 1;
        }
        split |= n >= 2;
    }
    split.then_some(sep)
}
// The first comparison has a separate result. Every integer, including
// a negative one, is available to the data and the carried state.
fn sf_adjacent(d: i32, f: i32, first: bool) -> SfCode {
    vec![20, 0, 0, d, 0, f, 0, 2, 26, 7, if first { 5 } else { 6 }, 22, 6, 6, 0, 0, 8, 0]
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
            if let Some(d) = sf_delimiter(&a) {
                queue.push(sf_cat(&p, &[24, d]))
            }
            if a.iter().any(|r| r.last() == Some(&10)) {
                let body: Vec<_> = a.iter().map(|r| r.strip_suffix(&[10]).unwrap_or(r).to_vec()).collect();
                if let Some(d) = sf_delimiter(&body) {
                    queue.push(sf_cat(&p, &[33, 10, 24, d]))
                }
            }
            // A decimal argument may seed a separate tape, but
            // never replace an undelimited stream with a scalar.
            if p.len() == 2
                && p[0] == 1
                && xs.iter().any(|x| !x.stdin.is_empty() || !x.files.is_empty() || x.argv.len() > 2)
                && a.iter().all(|r| r.len() <= 10 && sf_nums(sf_number(r).to_string().as_bytes()) == *r)
            {
                queue.push(sf_cat(&p, &[8]))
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
        let Some(d) = sf_delimiter(&vs[i].y) else { continue };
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
    let mut ks = sf_moduli(s, v);
    ks.extend([0, 1, -1]);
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
    prior: &'a SfPrior,
}
fn sf_dirs(h: &SfHint) -> [i32; 2] {
    if h.dir < 0 {
        [1, 0]
    } else {
        [0, 1]
    }
}
// Test cells without constructing an output buffer for a failed prefix.
// Match in traversal order so the same check covers both directions.
fn sf_accept(fuel: &mut i64, s: &SfTerm, b: Option<&SfTerm>, v: &SfView, seed: i32, w: &[i32]) -> bool {
    for (row, a) in s.a.iter().enumerate() {
        let y = &v.y[row];
        let n = b.map_or(a.len(), |t| a.len().min(t.a[row].len()));
        let (mut state, mut prev, mut lag, mut z) = (seed, 0, 0, 0);
        for j in 0..n {
            // Pay for long matching prefixes, even when the last item fails.
            if j % 16 == 15 {
                *fuel -= 4;
                if *fuel <= 0 {
                    return false;
                }
            }
            let i = if w[0] == 0 { j } else { n - 1 - j };
            let (next, value, count) = sf_step(w, a[i], b.map_or(0, |t| t.a[row][i]), state, j, prev, lag);
            lag = prev;
            prev = a[i];
            state = next;
            if z + count > y.len() {
                return false;
            }
            for _ in 0..count {
                if !v.same(value, y[if w[0] == 0 { z } else { y.len() - 1 - z }]) {
                    return false;
                }
                z += 1
            }
        }
        if w[14] == 1 || w[14] == 2 && state != 0 {
            if z >= y.len() || !v.same(state, y[if w[0] == 0 { z } else { y.len() - 1 - z }]) {
                return false;
            }
            z += 1
        }
        if z != y.len() {
            return false;
        }
    }
    true
}
fn sf_moduli(s: &SfTerm, v: &SfView) -> SfCode {
    let mut result = vec![];
    let mut bounds = Vec::new();
    for a in [&s.a, &v.y] {
        let (mut l, mut h) = (i32::MAX, i32::MIN);
        for &x in a.iter().flatten() {
            l = l.min(x);
            h = h.max(x)
        }
        if h >= l {
            bounds.push((l, h))
        }
    }
    if bounds.len() == 2 {
        bounds.insert(0, (bounds[0].0.min(bounds[1].0), bounds[0].1.max(bounds[1].1)))
    }
    for (l, h) in bounds {
        for m in [h.saturating_sub(l).saturating_add(1), h.saturating_add(1)] {
            if (2..=65536).contains(&m) {
                sf_unique(&mut result, m)
            }
        }
    }
    if let Some(&q) = result.first() {
        if q < 96 {
            sf_unique(&mut result, q + 1);
            sf_unique(&mut result, q + 2)
        }
    }
    sf_unique(&mut result, if v.bytes { u8::MAX as i32 + 1 } else { 0 });
    sf_unique(&mut result, 0);
    if v.bytes {
        sf_unique(&mut result, u8::MAX as i32 + 1)
    }
    result
}
// The additional gates can express a conditional state update followed
// by a separate output map. A second family composes two overlapping
// windows and selects the number of initial positions to suppress.
// Fit the residual within each induced state. For a candidate pair of
// slopes, all positions in the cluster must agree on a single bias.
// The same state assignment is checked on all remaining sequence steps.
fn sf_cluster(points: &[(i32, i32, i32)], q: i32, prior: &[i32], fuel: &mut i64) -> Option<[i32; 3]> {
    let &(x, p, y) = points.first()?;
    let mut try_pair = |a: i32, b: i32| {
        *fuel -= 1;
        let mut r = [a, b, 0];
        let z = sf_quant(y.wrapping_sub(sf_linear(x, p, &r)), q);
        r[2] = if q > 0 && z > q / 2 { z - q } else { z };
        if points.iter().all(|&(u, h, t)| sf_quant(sf_linear(u, h, &r), q) == t) {
            Some(r)
        } else {
            None
        }
    };
    if !prior.is_empty() {
        if let Some(r) = try_pair(prior[0], prior[1]) {
            return Some(r);
        }
    }
    for b in [0, 1, -1, 2, -2] {
        for a in [1, -1, 0, 2, -2, 3, -3] {
            if let Some(r) = try_pair(a, b) {
                return Some(r);
            }
        }
        if let Some(&(u, h, t)) = points.iter().find(|z| z.0 != x) {
            let dx = u as i64 - x as i64;
            let dy = t as i64 - y as i64 - (h as i64 - p as i64) * b as i64;
            let bound = if q == 0 { 0 } else { dx.abs().min(24) };
            for turn in -bound..=bound {
                let diff = dy + turn * q as i64;
                if diff % dx == 0 && (diff / dx).abs() > 3 {
                    if let Some(r) = try_pair((diff / dx) as i32, b) {
                        return Some(r);
                    }
                }
            }
        }
    }
    None
}
// Infer an action from observed destinations. Prefer one arithmetic
// update for every state. Unconstrained edges use that same action or
// hold until a coverage probe supplies the missing evidence.
fn sf_action(edges: &[Option<i32>]) -> i32 {
    let k = edges.len() as i32;
    for f in [0, 1, 2, 3, 4, 6, 7] {
        if edges.iter().enumerate().all(|(i, &to)| to.map_or(true, |z| sf_move(f, i as i32, 0, k) == z)) {
            return f;
        }
    }
    edges.iter().enumerate().fold(1 << 18, |bits, (i, v)| bits | (v.unwrap_or(i as i32) << (3 * i)))
}
// When affine slopes are shared, the residual can reveal the state
// directly. Consecutive residuals give labeled edges. Find a predicate
// making both outgoing transitions deterministic, then verify all rows.
fn sf_graph(s: &SfTerm, v: &SfView, qs: &[i32], dirs: [i32; 2], fuel: &mut i64) -> Option<SfCode> {
    let mut best = None;
    let mut cost = i64::MAX;
    for d in dirs {
        for &q in qs {
            'slopes: for (u, h) in [(1, 0), (-1, 0), (0, 0), (1, 1), (1, -1), (2, 0), (0, 1)] {
                if *fuel <= 0 {
                    return best;
                }
                let mut labels = vec![];
                let mut counts = [0usize; 6];
                let mut traces = vec![];
                let mut total = 0;
                for (a, y) in s.a.iter().zip(&v.y) {
                    let mut path = vec![];
                    for j in 0..a.len().min(96) {
                        let i = if d == 0 { j } else { a.len() - 1 - j };
                        let prev = sf_neighbor_at(a, j, d, -1, 0);
                        let z = sf_quant(y[i].wrapping_sub(sf_linear(a[i], prev, &[u, h, 0])), q);
                        let id = labels.iter().position(|&x| x == z).unwrap_or(labels.len());
                        if id == 6 || j == 0 && id != 0 {
                            continue 'slopes;
                        }
                        if id == labels.len() {
                            labels.push(z)
                        }
                        counts[id] += 1;
                        path.push(id);
                        total += 1;
                    }
                    traces.push(path);
                    if total >= 384 {
                        break;
                    }
                }
                let k = labels.len();
                if k < 2 || counts[..k].iter().any(|&n| n < 2) {
                    continue;
                }
                for f in [0, 1, 9, 10, 11, 12, 13, 14, 15, 2, 3, 7] {
                    for cut in sf_cuts(s, f, d) {
                        'tests: for pred in [15, 10] {
                            if *fuel <= 0 {
                                return best;
                            }
                            *fuel -= 4;
                            let mut edges = [[None; 6]; 2];
                            for (path, a) in traces.iter().zip(&s.a) {
                                for (j, pair) in path.windows(2).enumerate() {
                                    if j % 16 == 0 {
                                        *fuel -= 2
                                    }
                                    let x = sf_neighbor_at(a, j, d, 0, 0);
                                    let z = sf_feature(a, j, d, x, pair[0] as i32, f, 0);
                                    let b = (sf_fun(pred, z, cut) == 0) as usize;
                                    let slot = &mut edges[b][pair[0]];
                                    if slot.is_some_and(|r| r != pair[1] as i32) {
                                        continue 'tests;
                                    }
                                    *slot = Some(pair[1] as i32)
                                }
                            }
                            let mut w = vec![
                                d,
                                f,
                                pred,
                                cut,
                                k as i32,
                                sf_action(&edges[0][..k]),
                                sf_action(&edges[1][..k]),
                                0,
                                0,
                                q,
                            ];
                            for &z in &labels {
                                w.extend([u, h, if q > 0 && z > q / 2 { z - q } else { z }])
                            }
                            let p = sf_bin(&s.p, &[35], &w);
                            let fee = sf_fee(&p);
                            if fee >= cost {
                                continue;
                            }
                            for (i, a) in s.a.iter().enumerate() {
                                *fuel -= 1 + a.len() as i64 / 4;
                                if !v.matches(&sf_machine(a, &w), i) {
                                    continue 'tests;
                                }
                            }
                            cost = fee;
                            best = Some(p);
                            if w[5] < 8 && w[6] < 8 {
                                return best;
                            }
                        }
                    }
                }
            }
        }
    }
    best
}
// Minimize the reachable machine over the two predicate outcomes.
// Equal affine readouts and equal successor classes must both hold.
// State-valued features and item-dependent jumps need the original labels.
fn sf_min_modes(w: &[i32]) -> SfCode {
    if matches!(w[1],8..=10|13..=15) || w[5..7].contains(&5) || w[7] > 1 {
        return w.to_vec();
    }
    let k = w[4] as usize;
    let step = |i: usize, b: usize| sf_move(w[5 + b], i as i32, 0, k as i32) as usize;
    let mut reach = vec![0usize];
    let mut j = 0;
    while j < reach.len() {
        for b in 0..2 {
            let to = step(reach[j], b);
            if !reach.contains(&to) {
                reach.push(to)
            }
        }
        j += 1;
    }
    let rule = |i: usize| &w[10 + 3 * i..13 + 3 * i];
    let mut label = [0usize; 6];
    let mut reps = vec![];
    loop {
        let mut next = label;
        reps.clear();
        for &i in &reach {
            let equiv =
                |&h: &usize| rule(h) == rule(i) && (0..2).all(|b| label[step(i, b)] == label[step(h, b)]);
            next[i] = if let Some(n) = reps.iter().position(equiv) {
                n
            } else {
                reps.push(i);
                reps.len() - 1
            };
        }
        if next == label {
            break;
        }
        label = next;
    }
    let n = reps.len() as i32;
    if n < 2 || n == w[4] {
        return w.to_vec();
    }
    let mut out = w[..10].to_vec();
    out[4] = n;
    for b in 0..2 {
        let dest = |i: usize| label[step(reps[i], b)] as i32;
        let edges: Vec<_> = (0..reps.len()).map(|i| Some(dest(i))).collect();
        out[5 + b] = sf_action(&edges);
    }
    for i in reps {
        out.extend(rule(i))
    }
    out
}
fn sf_partition(
    s: &SfTerm,
    v: &SfView,
    mut w: SfCode,
    qs: &[i32],
    prior: &[i32],
    fuel: &mut i64,
) -> Option<SfCode> {
    let k = w[4] as usize;
    let mut rows: Vec<Vec<(i32, i32, i32)>> = vec![vec![]; k];
    let mut used = 0;
    for (a, y) in s.a.iter().zip(&v.y) {
        let mut state = 0;
        for j in 0..a.len().min(64) {
            let i = if w[0] == 0 { j } else { a.len() - 1 - j };
            let (next, branch) = sf_route(a, j, a[i], state, &w);
            let p = sf_neighbor_at(a, j, w[0], -1, w[8]);
            let cluster = &mut rows[branch];
            if cluster.iter().take(8).any(|&(x, h, t)| x == a[i] && h == p && t != y[i]) {
                return None;
            }
            cluster.push((a[i], p, y[i]));
            state = next;
            used += 1;
        }
        if used >= 160 && rows.iter().all(|r| r.len() >= 6) {
            break;
        }
    }
    if rows.iter().any(|r| r.len() < 2) {
        return None;
    }
    'rings: for &q in qs {
        w[9] = q;
        w.truncate(10);
        for (j, r) in rows.iter().enumerate() {
            if *fuel <= 0 {
                return None;
            }
            let old = prior.get(11 + 3 * j..14 + 3 * j).unwrap_or_default();
            let Some(rule) = sf_cluster(r, q, old, fuel) else { continue 'rings };
            w.extend(rule)
        }
        if w[10..].chunks(3).all(|r| r == &w[10..13]) {
            continue;
        }
        for (i, a) in s.a.iter().enumerate() {
            *fuel -= 1 + a.len() as i64 / 4;
            if !v.matches(&sf_machine(a, &w), i) {
                continue 'rings;
            }
        }
        return Some(sf_bin(&s.p, &[35], &sf_min_modes(&w)));
    }
    None
}
fn sf_cuts(s: &SfTerm, f: i32, d: i32) -> SfCode {
    let mut values = BTreeSet::new();
    for a in &s.a {
        for j in 0..a.len().min(96) {
            let x = sf_neighbor_at(a, j, d, 0, 0);
            for state in 0..if matches!(f,8..=10|13..=15) { 6 } else { 1 } {
                values.insert(sf_feature(a, j, d, x, state, f, 0));
            }
        }
    }
    let m = values.len();
    let mut v: SfCode = values.into_iter().collect();
    if m > 32 {
        v = (0..32).map(|j| v[j * (m - 1) / 31]).collect()
    }
    v
}
fn sf_modes(s: &SfTerm, v: &SfView, e: &mut SfEngine, warm: bool) -> Option<SfCode> {
    if !v.aligned(s) || s.a.iter().map(Vec::len).sum::<usize>() < 6 {
        return None;
    }
    let max = *v.y.iter().flatten().max()?;
    let min = *v.y.iter().flatten().min()?;
    let mut qs = sf_moduli(s, v);
    qs.retain(|&q| q == 0 || min >= 0 && q > max);
    if warm {
        for (c, _) in &e.prior.entries {
            if c[0] != 35 {
                continue;
            }
            let mut w = c[1..11].to_vec();
            for cut in [w[3]].into_iter().chain(sf_cuts(s, w[1], w[0])) {
                if e.fuel <= 0 {
                    return None;
                }
                w[3] = cut;
                e.fuel -= 8;
                if let Some(p) = sf_partition(s, v, w.clone(), &qs, c, &mut e.fuel) {
                    return Some(p);
                }
            }
        }
        return None;
    }
    let units = e.fuel.min(36000);
    let mut residual = units;
    let graph = sf_graph(s, v, &qs, sf_dirs(e.hint), &mut residual);
    e.fuel -= units - residual;
    if let Some(p) = &graph {
        let at = s.p.len() + 6;
        if p[at] < 8 && p[at + 1] < 8 {
            return graph;
        }
    }
    // The features are item, lagged or future item, step, state and
    // differences. Prioritize the direction observed in interventions.
    // Try inexpensive symbolic updates before more specialized modes.
    // Within each family, search in increasing order of state count.
    let features = [0, 1, 9, 10, 11, 12, 13, 14, 15, 2, 3, 7, 4, 5, 6, 8];
    let mut lattice = vec![];
    for f in features {
        for d in sf_dirs(e.hint) {
            lattice.push((f, d, sf_cuts(s, f, d)))
        }
    }
    for pass in 0..3 {
        for k in 2..=6 {
            for (feature, d, cuts) in &lattice {
                let updates: &[(i32, i32)] = match pass {
                    0 if *feature == 0 => &[(1, 0), (3, 2), (1, 2), (6, 7)],
                    1 if *feature != 0 => &[(1, 0)],
                    2 => &[(1, 2), (6, 7), (1, 4), (6, 0), (5, 0), (3, 2)],
                    _ => continue,
                };
                for &(yes, no) in updates {
                    if yes == 3 && k > 2
                        || yes == 6 && k == 2
                        || pass == 2 && *feature == 0 && (no == 2 && yes == 1 || no == 7)
                    {
                        continue;
                    }
                    for &cut in cuts {
                        for pred in [15, 10, 12, 11] {
                            for when in [0, 1] {
                                if e.fuel <= 0 {
                                    return graph;
                                }
                                e.fuel -= 8;
                                let w = vec![*d, *feature, pred, cut, k, yes, no, when, 0, 0];
                                if let Some(p) = sf_partition(s, v, w, &qs, &[], &mut e.fuel) {
                                    return Some(p);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    graph
}
// Reject impossible strides from lengths before fitting reductions.
// The accumulator can also be sampled without resetting it.
fn sf_phase_size(n: usize, k: usize, phase: usize, flush: i32, flow: i32) -> usize {
    let fires = if n <= phase { 0 } else { 1 + (n - 1 - phase) / k };
    let rest = (flush != 0 && n > 0 && (n - 1) % k != phase) as usize;
    fires * (1 + (flow == 2) as usize) + rest + if flow == 1 || flow == 3 { n } else { 0 }
}
fn sf_seg_ok(s: &SfTerm, v: &SfView, w: &[i32], fuel: &mut i64) -> bool {
    for (i, a) in s.a.iter().enumerate() {
        *fuel -= 3 + a.len() as i64 / 4;
        if *fuel <= 0 || !v.matches(&sf_segments(a, w), i) {
            return false;
        }
    }
    true
}
fn sf_phases(s: &SfTerm, v: &SfView, e: &mut SfEngine, warm: bool) -> Option<SfCode> {
    if v.aligned(s) || !s.a.iter().any(|a| a.len() > 1) {
        return None;
    }
    let qs = sf_moduli(s, v);
    let longest = s.a.iter().map(Vec::len).max().unwrap_or(0).min(96);
    let limits = |k: usize, p: usize, flush: i32, flow: i32| {
        s.a.iter().zip(&v.y).all(|(a, y)| sf_phase_size(a.len(), k, p, flush, flow) == y.len())
    };
    if warm {
        for (c, _) in &e.prior.entries {
            if c[0] != 36 {
                continue;
            }
            let mut w = c[1..].to_vec();
            let vars = if w[1] == 0 { sf_cuts(s, w[3], w[0]) } else { (1..=longest as i32).collect() };
            for var in [if w[1] == 0 { w[5] } else { w[1] }].into_iter().chain(vars) {
                if w[1] == 0 {
                    w[5] = var
                } else {
                    w[1] = var;
                    w[2] = if c[3] == c[2] - 1 { var - 1 } else { c[3] };
                    if w[2] >= var || !limits(var as usize, w[2] as usize, w[11], w[12]) {
                        continue;
                    }
                }
                for q in [c[9]].into_iter().chain(qs.iter().copied()) {
                    if e.fuel <= 0 {
                        return None;
                    }
                    w[8] = q;
                    if sf_seg_ok(s, v, &w, &mut e.fuel) {
                        return Some(sf_bin(&s.p, &[36], &w));
                    }
                }
            }
        }
        return None;
    }
    let dirs = sf_dirs(e.hint);
    let mut seeds = vec![0, 1];
    if let Some(&u) = s.a.iter().flatten().max() {
        sf_unique(&mut seeds, u)
    }
    let attempt = |mut w: [i32; 15], fuel: &mut i64| {
        for &seed in &seeds {
            for f in [0, 5, 1, 18, 21, 8, 9, 2, 19, 6, 7] {
                for &q in &qs {
                    if *fuel <= 0 {
                        return None;
                    }
                    w[6] = f;
                    w[7] = seed;
                    w[8] = q;
                    if sf_seg_ok(s, v, &w, fuel) {
                        return Some(sf_bin(&s.p, &[36], &w));
                    }
                }
            }
        }
        None
    };
    for k in 1..=longest {
        for phase in (0..k).rev() {
            for flow in [0, 1, 2, 3] {
                for flush in [0, 1] {
                    if !limits(k, phase, flush, flow) {
                        continue;
                    }
                    for d in dirs {
                        for reset in [1, 0] {
                            if e.fuel <= 0 {
                                return None;
                            }
                            let w =
                                [d, k as i32, phase as i32, 0, 0, 0, 0, 0, 0, reset, 0, flush, flow, 0, 0];
                            if let Some(p) = attempt(w, &mut e.fuel) {
                                return Some(p);
                            }
                        }
                    }
                }
            }
        }
    }
    for feature in [0, 1, 2, 3, 11] {
        for d in dirs {
            for cut in sf_cuts(s, feature, d) {
                for pred in [10, 15, 12, 11] {
                    if e.fuel <= 0 {
                        return None;
                    }
                    let mut counts = Vec::new();
                    for a in &s.a {
                        e.fuel -= 1 + a.len() as i64 / 4;
                        let mut hits = 0;
                        let mut tail = false;
                        for j in 0..a.len() {
                            let x = sf_neighbor_at(a, j, d, 0, 0);
                            tail = sf_fun(pred, sf_feature(a, j, d, x, 0, feature, 0), cut) == 0;
                            if !tail {
                                hits += 1
                            }
                        }
                        counts.push((a.len(), hits, tail))
                    }
                    for flow in [0, 1, 2, 3] {
                        for flush in [0, 1] {
                            if !counts.iter().zip(&v.y).all(|(&(n, h, t), y)| {
                                y.len()
                                    == h * (1 + (flow == 2) as usize)
                                        + (t && flush != 0) as usize
                                        + if flow == 1 || flow == 3 { n } else { 0 }
                            }) {
                                continue;
                            }
                            for reset in [1, 0] {
                                let w = [d, 0, 0, feature, pred, cut, 0, 0, 0, reset, 0, flush, flow, 0, 0];
                                if let Some(p) = attempt(w, &mut e.fuel) {
                                    return Some(p);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    None
}
// A pair of signed taps can span the current position. The symbolic
// gates and neural cell use exactly the same boundary convention.
fn sf_taps(s: &SfTerm, v: &SfView, e: &mut SfEngine, warm: bool) -> Option<SfCode> {
    let skip = (0..=3).find(|&k| s.a.iter().zip(&v.y).all(|(a, y)| a.len().saturating_sub(k) == y.len()))?;
    if v.y.iter().map(Vec::len).sum::<usize>() < 5 {
        return None;
    }
    let qs = sf_moduli(s, v);
    let dirs = sf_dirs(e.hint);
    let mut layouts = vec![];
    if warm {
        for (c, _) in &e.prior.entries {
            match c.as_slice() {
                [21, 2, ..] if !SF_FREEZE => layouts.push((c[15], c[21], c[22], c[23], c.as_slice())),
                [37, ..] => layouts.push((c[8], c[1], c[2], c[3], c.as_slice())),
                _ => {}
            }
        }
    } else {
        for d in dirs {
            for edge in [0, 1, 2] {
                for l in [-3, -2, -1, 1, 2, 3] {
                    for r in [-1, -2, -3, 1, 2, 3] {
                        if l != r {
                            layouts.push((d, l, r, edge, &[][..]))
                        }
                    }
                }
            }
        }
        let radius = e.hint.reach.min(3) as i32;
        layouts.sort_by_key(|&(d, l, r, edge, _)| (d != dirs[0], l.abs().max(r.abs()) != radius, edge))
    }
    let first = v.y.iter().position(|a| !a.is_empty())?;
    for (d, l, r, edge, stored) in layouts {
        if e.fuel <= 0 {
            return None;
        }
        let win = [l, r, edge];
        if stored.first() != Some(&21) {
            let mut pairs = vec![];
            if stored.is_empty() {
                for f in [0, 1, 5, 18, 2, 8, 9, 19, 21] {
                    for g in [22, 0, 1, 5, 18, 8, 9, 19] {
                        pairs.push((f, g))
                    }
                }
            } else {
                pairs.push((stored[4], stored[5]))
            }
            for (f, g) in pairs {
                for &q in &qs {
                    e.fuel -= 1;
                    let w = [l, r, edge, f, g, q, skip as i32, d];
                    if s.a.iter().zip(&v.y).all(|(a, y)| {
                        y.iter().enumerate().all(|(j, &z)| {
                            let ix = if d == 0 { j } else { y.len() - 1 - j };
                            v.same(sf_local(a, ix + skip, &w), z)
                        })
                    }) {
                        return Some(sf_bin(&s.p, &[37], &w));
                    }
                }
            }
        }
        if SF_FREEZE || stored.first() == Some(&37) {
            continue;
        }
        let mut training = vec![];
        for (a, y) in s.a.iter().zip(&v.y).skip(first) {
            let mut last = 0;
            for j in 0..y.len().min(24) {
                let u = sf_net_inputs(a, None, a.len(), d, j + skip, last, &win);
                last = y[if d == 0 { j } else { y.len() - 1 - j }];
                training.push((u, last))
            }
            if training.len() >= 40 {
                break;
            }
        }
        let mut fit = |mut w: [i32; 22]| {
            w[12] = 0;
            w[13] = d;
            w[14] = 0;
            w[18] = skip as i32;
            w[19..].copy_from_slice(&win);
            let delta = training[0].1.wrapping_sub(sf_unit(&w, training[0].0));
            for &q in &qs {
                e.fuel -= 1;
                w[15] = q;
                let m = sf_quant(delta, q);
                w[12] = if q > 0 && m > q / 2 { m - q } else { m };
                if !training.iter().skip(1).all(|&(u, t)| v.same(sf_quant(sf_unit(&w, u), q), t)) {
                    continue;
                }
                if s.a.iter().enumerate().all(|(i, a)| v.matches(&sf_net(a, None, &w), i)) {
                    return Some(sf_bin(&s.p, &[21, 2], &w));
                }
            }
            None
        };
        if !stored.is_empty() {
            let mut w = [0; 22];
            w.copy_from_slice(&stored[2..]);
            if let Some(p) = fit(w) {
                return Some(p);
            }
            continue;
        }
        for a in [0, 1, -1, 2, -2, 3, -3, 4, -4] {
            for b in [1, -1, 2, -2, 3, -3, 4, -4] {
                for c in [0, 1, -1, 2, -2, 3, -3] {
                    let mut w = [0; 22];
                    w[6] = a;
                    w[8] = b;
                    w[17] = c;
                    if let Some(p) = fit(w) {
                        return Some(p);
                    }
                }
            }
        }
        let mut biases = vec![0];
        for &(u, _) in training.iter().take(8) {
            sf_unique(&mut biases, u[0].wrapping_neg())
        }
        for bias in biases {
            for sign in [1, -1] {
                for h in [1, -1, 2, -2] {
                    for (x, u, z) in [(1, 0, 1), (1, 0, 0), (0, 0, 1), (1, 1, 0), (1, 0, -1)] {
                        let mut w = [0; 22];
                        w[0] = 1;
                        w[2] = sign;
                        w[5] = bias;
                        w[6] = x;
                        w[8] = u;
                        w[17] = z;
                        w[11] = h;
                        if let Some(p) = fit(w) {
                            return Some(p);
                        }
                    }
                }
            }
        }
    }
    None
}
fn sf_induce(s: &SfTerm, v: &SfView, e: &mut SfEngine) -> Option<SfCode> {
    if e.fuel <= 0 || s.a.len() < 2 {
        return None;
    }
    for warm in [true, false] {
        if warm && e.prior.entries.is_empty() {
            continue;
        }
        let mut families = [0, 1, 2];
        families.sort_by_key(|&f| {
            let votes = e.prior.weights[8 + f];
            let evidence = if f == 1 && !v.aligned(s)
                || f == 0 && e.hint.reach > 3
                || f == 2 && (1..=3).contains(&e.hint.reach)
            {
                10
            } else {
                0
            };
            -(votes + evidence)
        });
        for f in families {
            if e.fuel <= 0 {
                return None;
            }
            let units = e.fuel.min(if warm { 35000 } else { [340000, 90000, 310000][f] });
            let mut part = SfEngine { fuel: units, hint: e.hint, prior: e.prior };
            let p = match f {
                0 => sf_modes(s, v, &mut part, warm),
                1 => sf_phases(s, v, &mut part, warm),
                _ => sf_taps(s, v, &mut part, warm),
            };
            e.fuel -= units - part.fuel;
            if p.is_some() {
                return p;
            }
        }
    }
    None
}
fn sf_wide(s: &SfTerm, v: &SfView, e: &mut SfEngine) -> Option<SfCode> {
    let equal = v.aligned(s);
    let mut cuts = vec![];
    for &x in s.a.iter().flatten().take(128) {
        sf_unique(&mut cuts, x)
    }
    let mut qs = sf_moduli(s, v);
    qs.retain(|&q| q > 1);
    let window = (0..=2).find(|&k| s.a.iter().zip(&v.y).all(|(a, y)| a.len().saturating_sub(k) == y.len()));
    for d in sf_dirs(e.hint) {
        for &q in qs.iter().take(4) {
            if let Some(k) = window {
                for f in [0, 1, 18, 5, 2, 8, 9, 19, 21] {
                    for g in [0, 1, 18, 5, 2, 8, 9, 19, 22] {
                        for left in [0, 2, 11] {
                            for right in [11, 2, 0, 10] {
                                if e.fuel <= 0 {
                                    return None;
                                }
                                e.fuel -= 3;
                                let w = [
                                    d, k as i32, f, left, 10, g, 7, right, 4, 8, 12, 9, 9, 13, 0, q, 15, 3,
                                    4, 22, 6, 6,
                                ];
                                if sf_accept(&mut e.fuel, s, None, v, 0, &w) {
                                    return Some(sf_bin(&s.p, &[20, 0, 4], &w));
                                }
                            }
                        }
                    }
                }
            }
            // The mode can toggle, reset, latch, or choose one of two
            // updates. Emit under the old mode, the new mode, or a mask.
            if !equal && s.a.iter().zip(&v.y).any(|(a, y)| y.len() > a.len()) {
                continue;
            }
            for &cut in cuts.iter().take(24) {
                for pred in [10, 13, 12, 11] {
                    for seed in [0, 1] {
                        for (u, wire, yes, no) in [
                            (5, 5, 8, 2),
                            (0, 0, 6, 8),
                            (0, 0, 8, 2),
                            (1, 0, 6, 8),
                            (5, 0, 8, 2),
                            (22, 5, 5, 2),
                            (22, 5, 5, 6),
                            (22, 5, 0, 2),
                            (18, 0, 6, 8),
                        ] {
                            for f in [0, 1, 5, 18, 2, 21, 19] {
                                for source in [9, 2] {
                                    if e.fuel <= 0 {
                                        return None;
                                    }
                                    e.fuel -= 3;
                                    let mut w = [
                                        d, cut, pred, 0, 4, u, 2, wire, 23, yes, no, 9, 14, 5, 0, q, f, 0,
                                        source, 4, 13, 12,
                                    ];
                                    if equal {
                                        if sf_accept(&mut e.fuel, s, None, v, seed, &w) {
                                            return Some(sf_bin(&s.p, &[20, seed, 4], &w));
                                        }
                                    } else {
                                        // Suppress transitions or emit only while a mode is set.
                                        for counter in [7, 9] {
                                            w[13] = counter;
                                            if sf_accept(&mut e.fuel, s, None, v, seed, &w) {
                                                return Some(sf_bin(&s.p, &[20, seed, 4], &w));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    None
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
    if !e.prior.entries.is_empty() {
        let qs = sf_moduli(s, v);
        for (c, _) in &e.prior.entries {
            if c[0] != 20 || (c[2] & 1 != 0) != b.is_some() || c[2] & 2 != 0 {
                continue;
            }
            if e.fuel <= 0 {
                return None;
            }
            let mut tuned = c.clone();
            let index = if c.len() == 25 { 18 } else { 4 };
            for k in [c[index]].into_iter().chain(qs.iter().copied().filter(|&k| k > 1)) {
                tuned[index] = k;
                if sf_accept(&mut e.fuel, s, b, v, c[1], &tuned[3..]) {
                    return Some(sf_cat(&base, &tuned));
                }
            }
        }
    }
    let charge = 2 + (s.a[0].len().min(64) as i64) / 8;
    let mut attempt = |seed, w: [i32; 15]| {
        if e.fuel <= 0 {
            return None;
        }
        e.fuel -= charge;
        if sf_accept(&mut e.fuel, s, b, v, seed, &w) {
            Some(sf_bin(&base, &[20, seed, b.is_some() as i32], &w))
        } else {
            None
        }
    };
    let mut params = sf_moduli(s, v);
    for k in [0, 1] {
        sf_unique(&mut params, k)
    }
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
                let mut seeds = vec![0, 1, u8::MAX as i32, -1];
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
                for f in [11, 10, 12, 13, 14, 15] {
                    for first in [true, false] {
                        let cell = sf_adjacent(d, f, first);
                        let mut w = [0; 15];
                        w.copy_from_slice(&cell[3..]);
                        if let Some(p) = attempt(0, w) {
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
    if b.is_none() && e.fuel > 0 {
        if let Some(c) = sf_induce(s, v, e) {
            return Some(c);
        }
        return sf_wide(s, v, e);
    }
    None
}

// For each possible window alignment collect teacher-forced activations.
// Fit the bias in the candidate ring, then unroll the closed loop using
// exactly the quantizer and state update that will run in the student.
fn sf_fit_net(s: &SfTerm, b: Option<&SfTerm>, v: &SfView, e: &mut SfEngine, warm: bool) -> Option<SfCode> {
    if SF_FREEZE || e.fuel <= 0 || v.y.iter().map(Vec::len).sum::<usize>() < 4 {
        return None;
    }
    let len = |i: usize| b.map_or(s.a[i].len(), |t| s.a[i].len().min(t.a[i].len()));
    let skip = (0..=2).find(|&k| v.y.iter().enumerate().all(|(i, y)| len(i).saturating_sub(k) == y.len()))?;
    let mut qs = sf_moduli(s, v);
    let hi = v.y.iter().flatten().copied().max()?;
    let lo = v.y.iter().flatten().copied().min()?;
    qs.retain(|&q| q == 0 || lo >= 0 && hi < q);
    if warm {
        for (c, _) in e.prior.entries.iter().filter(|(c, _)| c[0] == 21).take(4) {
            if c[17] > hi && lo >= 0 {
                sf_unique(&mut qs, c[17])
            }
        }
    }
    let mut dirs = sf_dirs(e.hint);
    if e.hint.dir == 0 && e.prior.weights[5] > e.prior.weights[4] {
        dirs = [1, 0]
    }
    for d in dirs {
        let mut train = Vec::new();
        for (i, a) in s.a.iter().enumerate() {
            let mut last = 0;
            let y = &v.y[i];
            for j in 0..y.len().min(32) {
                let k = if d == 0 { j } else { y.len() - 1 - j };
                let u = sf_net_inputs(a, b.map(|t| t.a[i].as_slice()), len(i), d, j + skip, last, &[]);
                train.push((u, y[k]));
                last = y[k];
            }
            if train.len() >= 72 {
                break;
            }
        }
        if train.is_empty() {
            continue;
        }
        let fit = |mut w: [i32; 19], fuel: &mut i64| {
            if *fuel <= 0 {
                return None;
            }
            w[12] = 0;
            w[13] = d;
            w[14] = 0;
            w[18] = skip as i32;
            let bias = train[0].1.wrapping_sub(sf_unit(&w, train[0].0));
            'rings: for &q in &qs {
                *fuel -= 1;
                w[15] = q;
                let z = sf_quant(bias, q);
                w[12] = if q > 0 && z > q / 2 { z - q } else { z };
                for &(u, y) in train.iter().skip(1) {
                    if !v.same(sf_quant(sf_unit(&w, u), q), y) {
                        continue 'rings;
                    }
                }
                for (i, a) in s.a.iter().enumerate() {
                    *fuel -= 1 + a.len() as i64 / 8;
                    if *fuel <= 0 {
                        return None;
                    }
                    if !v.matches(&sf_net(a, b.map(|t| t.a[i].as_slice()), &w), i) {
                        continue 'rings;
                    }
                }
                let mut c = s.p.clone();
                if let Some(t) = b {
                    c.extend(&t.p)
                }
                c.extend([21, b.is_some() as i32]);
                c.extend(w);
                return Some(c);
            }
            None
        };
        if warm {
            for (c, _) in &e.prior.entries {
                if c[0] != 21 || c[1] != b.is_some() as i32 || c[15] != d {
                    continue;
                }
                let mut w = [0; 19];
                w.copy_from_slice(&c[2..]);
                for delta in [0, -1, 1, -2, 2] {
                    w[5] = c[7].wrapping_add(delta);
                    if let Some(p) = fit(w, &mut e.fuel) {
                        return Some(p);
                    }
                }
            }
            continue;
        }
        // Output weights for feedback, lag one, lag two, position and
        // the optional second input. Test the lowest fan-in first.
        let wires: &[usize] = if b.is_some() { &[3] } else { &[1, 2, 5, 4] };
        let out = |i| if i == 5 { 17 } else { 6 + i };
        let hidden = |i| if i == 5 { 16 } else { i };
        for &i in wires {
            for x in [0, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5, 6, -6] {
                for t in [0, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5, 6, -6] {
                    let mut w = [0; 19];
                    w[6] = x;
                    w[out(i)] = t;
                    if let Some(p) = fit(w, &mut e.fuel) {
                        return Some(p);
                    }
                }
            }
        }
        for &(i, j) in if b.is_some() {
            &[(3, 1), (3, 2), (3, 5)][..]
        } else {
            &[(2, 5), (1, 2), (1, 5), (1, 4), (2, 4)][..]
        } {
            for x in -4..=4 {
                for r in -4..=4 {
                    for t in -4..=4 {
                        let mut w = [0; 19];
                        w[6] = x;
                        w[out(i)] = r;
                        w[out(j)] = t;
                        if let Some(p) = fit(w, &mut e.fuel) {
                            return Some(p);
                        }
                    }
                }
            }
        }
        let mut thresholds = vec![0];
        for &(u, _) in train.iter().take(24) {
            sf_unique(&mut thresholds, u[0].wrapping_neg());
            sf_unique(&mut thresholds, u[2].wrapping_sub(u[0]));
        }
        for &(x, _) in train.iter().take(12) {
            sf_unique(&mut thresholds, x[0].wrapping_neg())
        }
        for &i in wires {
            for &bias in &thresholds {
                if e.fuel <= 0 {
                    return None;
                }
                for (a, r) in [(1, -1), (-1, 1), (1, 1), (-1, -1), (1, 0), (-1, 0), (2, -1), (-1, 2)] {
                    if r == 0 && i != 1 {
                        continue;
                    }
                    for (u, z) in [(1, 0), (0, 0), (0, 1), (1, 1), (-1, 0), (1, -1), (2, 0), (2, 1), (-1, 1)]
                    {
                        for h in [1, -1, 2, -2, 3, -3] {
                            let mut w = [0; 19];
                            w[0] = a;
                            w[hidden(i)] = r;
                            w[5] = bias;
                            w[6] = u;
                            w[out(i)] = z;
                            w[11] = h;
                            if let Some(p) = fit(w, &mut e.fuel) {
                                return Some(p);
                            }
                        }
                    }
                }
            }
        }
        // Cross-gate compositions can read a second lag separately
        // from the two wires feeding the rectifier.
        for &(i, j) in if b.is_some() {
            &[(3, 1), (1, 3)][..]
        } else {
            &[(2, 5), (5, 2), (1, 2), (2, 1), (1, 5), (5, 1)][..]
        } {
            for &bias in thresholds.iter().take(16) {
                if e.fuel <= 0 {
                    return None;
                }
                for r in [-1, 1] {
                    for h in [-2, -1, 1, 2] {
                        for (x, y, z) in [(1, 0, 1), (0, 1, 1), (1, 1, 1), (1, 0, -1), (2, 0, 1), (0, 0, 1)] {
                            let mut w = [0; 19];
                            w[0] = 1;
                            w[hidden(i)] = r;
                            w[5] = bias;
                            w[6] = x;
                            w[out(i)] = y;
                            w[out(j)] = z;
                            w[11] = h;
                            if let Some(p) = fit(w, &mut e.fuel) {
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

// Translation and terminal handling are independent of the cell. Infer
// the observed ending policy, including mixed rows that echo the input
// terminator. Exclude the terminator from the alphabet estimate.
fn sf_origin(s: &SfTerm, ts: &[SfTerm], v: &SfView, e: &mut SfEngine) -> Option<SfCode> {
    if !v.bytes {
        return None;
    }
    let has_end = s.a.iter().chain(&v.y).any(|r| r.last() == Some(&10));
    let internal = s.a.iter().chain(&v.y).any(|r| r[..r.len().saturating_sub(1)].contains(&10));
    let likely = has_end
        && (!internal
            || s.a.iter().all(|r| r.last() == Some(&10)) && v.y.iter().all(|r| r.last() == Some(&10)));
    for framed in [likely, !likely] {
        if framed && !has_end {
            continue;
        }
        let units = if has_end && framed == likely { e.fuel.min(2050000) } else { e.fuel };
        let mut slice = SfEngine { fuel: units, hint: e.hint, prior: e.prior };
        let p = sf_frame(s, ts, v, &mut slice, framed);
        e.fuel -= units - slice.fuel;
        if p.is_some() {
            return p;
        }
    }
    None
}
fn sf_frame(s: &SfTerm, ts: &[SfTerm], v: &SfView, e: &mut SfEngine, framed: bool) -> Option<SfCode> {
    let trim = |a: &SfCode| if framed { a.strip_suffix(&[10]).unwrap_or(a).to_vec() } else { a.clone() };
    let output = framed && v.y.iter().any(|y| y.last() == Some(&10));
    let fixed = framed && v.y.iter().all(|y| y.last() == Some(&10));
    let echo = s.a.iter().zip(&v.y).all(|(a, y)| (a.last() == Some(&10)) == (y.last() == Some(&10)));
    if output && !fixed && !echo {
        return None;
    }
    let a: Vec<_> = s.a.iter().map(trim).collect();
    let y: Vec<_> = v.y.iter().map(trim).collect();
    let low = a.iter().chain(&y).flatten().copied().min()?;
    let high = a.iter().chain(&y).flatten().copied().max()?;
    if low < 0 || high > u8::MAX as i32 {
        return None;
    }
    // An intervention may add a value far outside the usual interval.
    // Keep the output interval as a separate hypothesis when most
    // original items still lie in it.
    let lower = *y.iter().flatten().min()?;
    let upper = *y.iter().flatten().max()?;
    let inside = a.iter().flatten().filter(|&&x| x >= lower && x <= upper).count();
    let mut origins = vec![];
    if lower != low && upper > lower && inside * 4 >= a.iter().map(Vec::len).sum::<usize>() * 3 {
        origins.push(lower)
    }
    sf_unique(&mut origins, low);
    for width in [2, 4, 8, 16, 32] {
        sf_unique(&mut origins, low / width * width)
    }
    let wrap = |mut p: SfCode, k: i32| {
        if k != 0 {
            p = sf_bin(&p, &sf_k(k), &[15, 0])
        }
        if fixed {
            p = sf_append(&p, &sf_k(10))
        } else if output {
            p = sf_append(&p, &sf_cat(&s.p, &[34, 10]))
        }
        p
    };
    for base in origins {
        if e.fuel <= 0 {
            break;
        }
        let shift = |p: &SfCode, rows: &[SfCode]| {
            let mut c = p.clone();
            if framed && rows.iter().any(|a| a.last() == Some(&10)) {
                c.extend([33, 10])
            }
            if base != 0 {
                c = sf_bin(&c, &sf_k(base), &[15, 1])
            }
            SfTerm {
                p: c,
                a: rows.iter().map(|u| trim(u).iter().map(|x| x.wrapping_sub(base)).collect()).collect(),
            }
        };
        let t = shift(&s.p, &s.a);
        let goal = SfView {
            left: vec![],
            right: vec![],
            bytes: false,
            y: y.iter().map(|row| row.iter().map(|&x| x - base).collect()).collect(),
        };
        if t.a == goal.y {
            return Some(wrap(t.p, base));
        }
        if let Some(op) = sf_simple(&t, &goal, &mut e.fuel) {
            return Some(wrap(sf_cat(&t.p, &op), base));
        }
        // Provide adjacent windows of either orientation to the binary
        // instruction search, including strict zip on shrinking rows.
        for k in [1, 2, 3] {
            let l = SfTerm {
                p: sf_cat(&t.p, &[12, 0, -k]),
                a: t.a.iter().map(|a| a[..a.len().saturating_sub(k as usize)].to_vec()).collect(),
            };
            let r = SfTerm {
                p: sf_cat(&t.p, &[12, k, SF_END]),
                a: t.a.iter().map(|a| a[(k as usize).min(a.len())..].to_vec()).collect(),
            };
            if let Some(p) = sf_two(&l, &r, &goal).or_else(|| sf_two(&r, &l, &goal)) {
                return Some(wrap(p, base));
            }
        }
        for b in ts.iter().filter(|b| b.p != s.p && sf_vary(&b.a)).take(10) {
            let aux = shift(&b.p, &b.a);
            if let Some(p) = sf_two(&t, &aux, &goal) {
                return Some(wrap(p, base));
            }
        }
        // Before a broad search, rebind saved cells to a fresh origin,
        // period, comparison cut and output coefficients. Test the
        // unmodified tape as well as the inferred residue representation.
        let hi_out = goal.y.iter().flatten().max().copied().unwrap_or(0);
        let hi_in = t.a.iter().flatten().max().copied().unwrap_or(0);
        let ring = hi_out.saturating_add(1);
        let normalized = if ring > 1
            && (hi_in >= ring || t.a.iter().flatten().any(|&x| x < 0))
            && goal.y.iter().flatten().any(|&v| v == 0)
        {
            Some(SfTerm {
                p: sf_bin(&t.p, &sf_k(ring), &[15, 4]),
                a: t.a.iter().map(|row| row.iter().map(|&x| x.rem_euclid(ring)).collect()).collect(),
            })
        } else {
            None
        };
        if !e.prior.entries.is_empty() {
            for data in normalized.iter().chain([&t]) {
                if let Some(p) = sf_modes(data, &goal, e, true)
                    .or_else(|| sf_phases(data, &goal, e, true))
                    .or_else(|| sf_taps(data, &goal, e, true))
                {
                    return Some(wrap(p, base));
                }
            }
        }
        if !e.prior.entries.is_empty() && normalized.is_some() {
            if let Some(p) = sf_chain(&t, &goal, e, true).or_else(|| sf_fit_net(&t, None, &goal, e, true)) {
                return Some(wrap(p, base));
            }
        }
        if let Some(data) = &normalized {
            let units = e.fuel.min(500000);
            let mut slice = SfEngine { fuel: units, hint: e.hint, prior: e.prior };
            let fit = sf_induce(data, &goal, &mut slice);
            e.fuel -= units - slice.fuel;
            if let Some(p) = fit {
                return Some(wrap(p, base));
            }
        }
        if let Some(p) = sf_deep(&t, &goal, e) {
            return Some(wrap(p, base));
        }
    }
    None
}
fn sf_seeded(s: &SfTerm, b: &SfTerm, v: &SfView, e: &SfEngine) -> Option<SfCode> {
    if !b.a.iter().all(|t| t.len() == 1) || !v.aligned(s) {
        return None;
    }
    for (c, _) in &e.prior.entries {
        if c[0] == 20
            && c[2] == 2
            && s.a
                .iter()
                .zip(&b.a)
                .enumerate()
                .all(|(i, (a, t))| v.matches(&sf_fold(a, None, &c[3..], t[0]), i))
        {
            return Some([s.p.as_slice(), &b.p, c].concat());
        }
    }
    for dir in sf_dirs(e.hint) {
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
fn sf_hit(v: &SfView, p: SfCode) -> Option<SfCode> {
    Some(v.wrap(&p))
}
// A pair in memory describes two consecutive unary cells. The runtime
// only needs the two original instructions, with no special pair opcode.
fn sf_pair_cells(c: &[i32]) -> Option<(&[i32], &[i32])> {
    if c.first() != Some(&38) || c.len() < 20 || c[1] < 9 || c[1] as usize + 2 >= c.len() {
        return None;
    }
    let (a, b) = c[2..].split_at(c[1] as usize);
    let unary = |u: &[i32]| match u {
        [20, _, 0, ..] => true,
        [21, 0 | 2, ..] => true,
        [36 | 37, ..] => true,
        _ => false,
    };
    if unary(a) && unary(b) && sf_valid_cell(a) && sf_valid_cell(b) {
        Some((a, b))
    } else {
        None
    }
}
// Preserve positional source and guard patterns without path names,
// payloads or command identifiers. Separators are refitted on each task.
fn sf_layout(p: &[i32]) -> SfCode {
    match p {
        [1, i, op @ (4 | 5 | 10)] => vec![39, *op, *i, 0],
        [1, i, 1, j, 22] => vec![39, 22, *i, *j],
        [6, 3, 1, k, 15, f] => vec![39, 6, *k, *f],
        [32, k, tail, ..] => vec![39, 32, *k, *tail],
        _ => vec![],
    }
}
fn sf_preference(p: &[i32], prior: &SfPrior) -> i32 {
    let pattern = sf_layout(p);
    if pattern.is_empty() {
        return 0;
    }
    prior.entries.iter().find(|(u, _)| *u == pattern).map_or(0, |(_, n)| *n)
}
fn sf_instructions(p: &[i32]) -> SfCode {
    let (start, a) = sf_stencil(p);
    if a.is_empty() {
        // A zero-padded zip learned by the cheap search is a window
        // skeleton too, even when it bypasses the full window search.
        if let [0, 19, 17, d, 0, 14, f] = p {
            return vec![37, *d, 0, 0, *f, 22, 0, 0, 0];
        }
        return sf_layout(p);
    }
    let (gap, b) = sf_stencil(&p[start + a.len()..]);
    if gap == 0 && !b.is_empty() {
        let pair = sf_bin(&[38, a.len() as i32], &a, &b);
        if sf_pair_cells(&pair).is_some() {
            return pair;
        }
    }
    a
}
fn sf_integrator(d: i32, f: i32, q: i32) -> SfCode {
    vec![20, 0, 0, d, q, f, 0, 2, if q == 0 { 22 } else { 4 }, 7, 4, 22, 6, 6, 8, 8, 5, 0]
}
fn sf_rebind(c: &[i32], q: i32) -> SfCode {
    let mut u = c.to_vec();
    let slot = match c[0] {
        20 if c[8] == 4 && c[10] == 4 && q > 1 => 4,
        21 => 17,
        36 => 9,
        37 => 6,
        _ => return u,
    };
    if c[slot] != 0 {
        u[slot] = q
    }
    u
}
fn sf_intermediate(s: &SfTerm, c: &[i32], fuel: &mut i64) -> Option<SfTerm> {
    let mut rows = vec![];
    for a in &s.a {
        *fuel -= 8 + a.len() as i64;
        if *fuel <= 0 {
            return None;
        }
        rows.push(match c[0] {
            20 => sf_fold(a, None, &c[3..], c[1]),
            21 => sf_net(a, None, &c[2..]),
            36 => sf_segments(a, &c[1..]),
            37 => sf_windows(a, &c[1..]),
            _ => return None,
        });
    }
    if rows == s.a || !sf_vary(&rows) {
        return None;
    }
    Some(SfTerm { p: sf_cat(&s.p, c), a: rows })
}
// Infer the additive term of the readout from the first nonempty row.
// Verify closed-loop, including feedback and quantization, on all rows.
fn sf_finish(t: &SfTerm, v: &SfView, mut c: SfCode, fuel: &mut i64) -> Option<SfCode> {
    *fuel -= 6;
    if *fuel <= 0 {
        return None;
    }
    let ok = match c[0] {
        20 => sf_accept(fuel, t, None, v, c[1], &c[3..]),
        36 => sf_seg_ok(t, v, &c[1..], fuel),
        37 => t.a.iter().enumerate().all(|(i, a)| v.matches(&sf_windows(a, &c[1..]), i)),
        21 if !SF_FREEZE => {
            let w = &mut c[2..];
            let (a, y) = t.a.iter().zip(&v.y).find(|(_, y)| !y.is_empty())?;
            if a.len() <= w[18] as usize {
                return None;
            }
            w[12] = 0;
            let u = sf_net_inputs(a, None, a.len(), w[13], w[18] as usize, w[14], &w[19..]);
            let target = y[if w[13] == 0 { 0 } else { y.len() - 1 }];
            w[12] = sf_quant(target.wrapping_sub(sf_unit(w, u)), w[15]);
            t.a.iter().enumerate().all(|(i, a)| {
                *fuel -= 1 + a.len() as i64 / 2;
                *fuel > 0 && v.matches(&sf_net(a, None, w), i)
            })
        }
        _ => false,
    };
    if ok {
        Some(sf_cat(&t.p, &c))
    } else {
        None
    }
}
fn sf_chain(s: &SfTerm, v: &SfView, e: &mut SfEngine, warm: bool) -> Option<SfCode> {
    if e.fuel <= 0 || s.a.len() < 2 || v.y.iter().map(Vec::len).sum::<usize>() < 4 {
        return None;
    }
    let mut qs = sf_moduli(s, v);
    qs.truncate(3);
    sf_unique(&mut qs, 0);
    if warm {
        for (c, _) in &e.prior.entries {
            let Some((a, b)) = sf_pair_cells(c) else { continue };
            if SF_FREEZE && (a[0] == 21 || b[0] == 21) {
                continue;
            }
            for &q in &qs {
                let Some(t) = sf_intermediate(s, &sf_rebind(a, q), &mut e.fuel) else { continue };
                for &r in [q].iter().chain(&qs) {
                    if let Some(p) = sf_finish(&t, v, sf_rebind(b, r), &mut e.fuel) {
                        return Some(p);
                    }
                }
            }
        }
        return None;
    }
    let dirs = sf_dirs(e.hint);
    let mut cells = vec![sf_adjacent(0, 11, true)];
    let mut rings = vec![qs[0]];
    sf_unique(&mut rings, 0);
    for &q in &rings {
        for d in dirs {
            for f in [0, 1, 18, 5, 8, 9] {
                if q == 0 || !matches!(f, 8 | 9) {
                    cells.push(sf_integrator(d, f, q))
                }
            }
        }
    }
    // A window can cross the boundary in either direction. Prefer
    // short offsets and full length before dropping incomplete windows.
    for &q in &rings {
        for skip in [false, true] {
            for off in [-1i32, 1, -2, 2, -3, 3] {
                if skip && off > 0 {
                    continue;
                }
                for edge in 0..if skip { 1 } else { 3 } {
                    for f in [0, 1, 5, 18] {
                        cells.push(vec![37, off, 0, edge, f, 22, q, if skip { -off } else { 0 }, 0]);
                    }
                }
            }
        }
    }
    let mut signatures = BTreeSet::new();
    for cell in cells {
        if e.fuel <= 0 {
            break;
        }
        let Some(t) = sf_intermediate(s, &cell, &mut e.fuel) else { continue };
        let signature: Vec<_> = t.a.iter().flat_map(|a| a.iter().take(24).copied()).take(96).collect();
        if !signatures.insert(signature) {
            continue;
        }
        if v.aligned(&t) {
            for d in dirs {
                for &q in &qs {
                    for f in [0, 1, 18, 5, 8, 9] {
                        if let Some(p) = sf_finish(&t, v, sf_integrator(d, f, q), &mut e.fuel) {
                            return Some(p);
                        }
                    }
                }
            }
            if !SF_FREEZE {
                for d in dirs {
                    for &q in &rings {
                        for (x, state, lag) in
                            [(1, 1, 0), (1, -1, 0), (2, 1, 0), (1, 2, 0), (1, 1, 1), (1, 1, -1), (-1, 1, 0)]
                        {
                            let mut c = vec![0; 21];
                            c[0] = 21;
                            c[8] = x;
                            c[9] = state;
                            c[10] = lag;
                            c[15] = d;
                            c[17] = q;
                            if let Some(p) = sf_finish(&t, v, c, &mut e.fuel) {
                                return Some(p);
                            }
                        }
                    }
                }
            }
        } else {
            for k in 2..=t.a.iter().map(Vec::len).max().unwrap_or(0).min(32) {
                for flush in [0, 1] {
                    if !t
                        .a
                        .iter()
                        .zip(&v.y)
                        .all(|(a, y)| sf_phase_size(a.len(), k, k - 1, flush, 0) == y.len())
                    {
                        continue;
                    }
                    for d in dirs {
                        for &q in &qs {
                            for f in [0, 5, 1, 18, 8, 9] {
                                let c = vec![
                                    36,
                                    d,
                                    k as i32,
                                    k as i32 - 1,
                                    0,
                                    0,
                                    0,
                                    f,
                                    0,
                                    q,
                                    1,
                                    0,
                                    flush,
                                    0,
                                    0,
                                    0,
                                ];
                                if let Some(p) = sf_finish(&t, v, c, &mut e.fuel) {
                                    return Some(p);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    None
}
// Reserve work for compositional candidates even when the search for
// simpler circuits finds many nearly consistent fits.
fn sf_deep(s: &SfTerm, v: &SfView, e: &mut SfEngine) -> Option<SfCode> {
    if !e.prior.entries.is_empty() {
        if let Some(p) = sf_chain(s, v, e, true).or_else(|| sf_fit_net(s, None, v, e, true)) {
            return Some(p);
        }
    }
    for family in 0..3 {
        if e.fuel <= 0 {
            return None;
        }
        let units = e.fuel.min([1350000, 500000, 650000][family]);
        let mut sub = SfEngine { fuel: units, hint: e.hint, prior: e.prior };
        let fit = match family {
            0 => sf_scan(s, None, v, &mut sub),
            1 => sf_fit_net(s, None, v, &mut sub, false),
            _ => sf_chain(s, v, &mut sub, false),
        };
        e.fuel -= units - sub.fuel;
        if let Some(p) = fit {
            // Periodic training words can make a multi-state clock
            // interpolate a short recurrence. Compare description lengths
            // with a small recurrent circuit before retaining that clock.
            if family == 0 && p.get(s.p.len()) == Some(&35) && !SF_FREEZE {
                let units = e.fuel.min(12000);
                let mut linear = SfEngine { fuel: units, hint: e.hint, prior: e.prior };
                let other = sf_fit_net(s, None, v, &mut linear, false);
                e.fuel -= units - linear.fuel;
                if let Some(net) = other {
                    if sf_fee(&net) < sf_fee(&p) {
                        return Some(net);
                    }
                }
            }
            return Some(p);
        }
    }
    None
}

fn sf_exact(ts: &[SfTerm], vs: &[SfView], e: &mut SfEngine) -> Option<SfCode> {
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
    // A numeric scan needs evidence on both tapes. Keep the original
    // byte tape available even when the token hypothesis is plausible.
    for v in vs.iter().filter(|v| v.right.first() == Some(&25)) {
        for s in ts.iter().filter(|s| s.p.len() >= 2 && s.p[s.p.len() - 2] == 24) {
            let units = e.fuel.min(1550000);
            let mut part = SfEngine { fuel: units, hint: e.hint, prior: e.prior };
            let fit = sf_deep(s, v, &mut part);
            e.fuel -= units - part.fuel;
            if let Some(p) = fit {
                return sf_hit(v, p);
            }
        }
    }
    // Try translation before spending the raw search on encoded data.
    for v in vs {
        for &s in relevant.iter().take(5) {
            if e.fuel <= 0 {
                return None;
            }
            let units = e.fuel.min(3000000);
            let mut sub = SfEngine { fuel: units, hint: e.hint, prior: e.prior };
            let fit = sf_origin(s, ts, v, &mut sub);
            e.fuel -= units - sub.fuel;
            if let Some(p) = fit {
                return sf_hit(v, p);
            }
        }
    }
    if !e.prior.entries.is_empty() {
        for v in vs {
            for &s in &relevant {
                for b in [None].into_iter().chain(relevant.iter().copied().filter(|t| t.p != s.p).map(Some)) {
                    if let Some(p) = sf_fit_net(s, b, v, e, true) {
                        return sf_hit(v, p);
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
                if let Some(p) = sf_seeded(s, t, v, e) {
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
            if let Some(p) = sf_fit_net(s, None, v, e, false) {
                return sf_hit(v, p);
            }
        }
    }
    for v in vs {
        for &s in &relevant {
            if e.fuel <= 0 {
                return None;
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
                if let Some(p) = sf_fit_net(s, Some(t), v, e, false) {
                    return sf_hit(v, p);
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
// Generate proposals on overlapping groups. A single corrupt response
// can spoil one group without vetoing the rule on the others. Rank all
// proposals against the original rows, keeping diverse support masks.
fn sf_solve(
    xs: &[&Input],
    ids: &[usize],
    tests: &[SfTest],
    src: &[SfCode],
    truth: &[SfCode],
    bytes: bool,
    e: &mut SfEngine,
) -> Vec<SfCode> {
    let n = xs.len();
    let all: Vec<_> = (0..n).collect();
    let mut groups = vec![all.clone()];
    let mut add = |g: Vec<usize>| {
        if g.len() >= 2 && !groups.contains(&g) && g.iter().any(|&i| truth[i] != truth[g[0]]) {
            groups.push(g)
        }
    };
    let mut lengths = BTreeMap::new();
    for i in 0..n {
        let input = &xs[i].stdin;
        let a = input.strip_suffix(&[10]).unwrap_or(input).len();
        let b = truth[i].strip_suffix(&[10]).unwrap_or(&truth[i]).len();
        lengths.entry(b as i64 - a as i64).or_insert_with(Vec::new).push(i);
    }
    for g in lengths.into_values() {
        add(g)
    }
    // Prefer splits that generalize as cheap input predicates. Include
    // both sides, so branches can select different nonliteral programs.
    let mut partitions = vec![];
    for t in tests {
        let (l, r): (Vec<_>, Vec<_>) = all.iter().copied().partition(|&i| t.yes[ids[i]]);
        if l.len().min(r.len()) >= 2 {
            partitions.push((l.len().abs_diff(r.len()) as i64 + t.cost / 3, l, r))
        }
    }
    partitions.sort();
    if let Some((_, l, r)) = partitions.into_iter().next() {
        add(l);
        add(r)
    }
    for j in 0..2 {
        add((j..n).step_by(2).collect())
    }
    for j in 0..3 {
        add((j..n).step_by(3).collect())
    }
    for j in 0..n {
        add((0..n).filter(|&i| i != j).collect())
    }
    let mut found = BTreeSet::new();
    let mut ranks = Vec::new();
    let mut exact = false;
    for (round, g) in groups.iter().enumerate() {
        if e.fuel <= 0 || round >= 10 || exact && round > 0 {
            break;
        }
        let subset: Vec<_> = g.iter().map(|&i| xs[i]).collect();
        let ts = sf_terms(&subset, src);
        let vs = sf_views(g.iter().map(|&i| truth[i].clone()).collect(), bytes);
        let units = e.fuel.min(if round == 0 { 4800000 } else { 1300000 });
        let mut local = SfEngine { fuel: units, hint: e.hint, prior: e.prior };
        let result = sf_exact(&ts, &vs, &mut local);
        e.fuel -= (units - local.fuel).max(2000);
        let Some(p) = result else { continue };
        if !found.insert(p.clone()) {
            continue;
        }
        let mut mask = 0usize;
        let mut loss = sf_fee(&p);
        for (i, x) in xs.iter().enumerate() {
            let mut a = sf_eval(x, &p);
            if bytes {
                for k in &mut a {
                    *k &= 255
                }
            } else {
                a = vec![sf_at(&a, 0)]
            }
            let err = sf_loss(Some(&a), Some(&truth[i]));
            loss += err;
            if err == 0 {
                mask |= 1 << i
            }
        }
        if mask.count_ones() >= 2 {
            exact |= mask.count_ones() as usize == n;
            ranks.push((loss, mask, p));
        }
    }
    ranks.sort();
    let mut kept = BTreeMap::new();
    let mut out = vec![];
    for (_, mask, p) in ranks {
        let count = kept.entry(mask).or_insert(0);
        if *count < 2 {
            out.push(p);
            *count += 1
        }
        if out.len() == 8 {
            break;
        }
    }
    out
}
fn sf_infer(field: &mut SfField, tests: &[SfTest], ids: &[usize], src: &[SfCode], e: &mut SfEngine) {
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
        // Keep the latest interventions even if access words are short.
        for (slot, &i) in ids.iter().rev().take(3).enumerate() {
            if let Some(pos) = ix.iter().position(|&x| x == i) {
                if pos >= 12 {
                    ix.swap(9 - slot, pos)
                }
            }
        }
    }
    let pivot = ix[0];
    if let Some(j) = (1..ix.len()).find(|&j| field.truth[ix[j]] != field.truth[pivot]) {
        ix.swap(1, j)
    } else {
        return;
    }
    ix.truncate(12);
    let xs: Vec<_> = ix.iter().map(|&i| &field.pairs[i].0).collect();
    let truth: Vec<_> = ix.iter().map(|&i| field.truth[i].clone().unwrap()).collect();
    for c in sf_solve(&xs, &ix, tests, src, &truth, field.port != 0, e) {
        // If a cell learned a ring, also test whether the input
        // belongs to that ring before comparisons and mode changes.
        // Score this alternative on all rows, including off-range probes.
        let (pos, cell) = sf_stencil(&c);
        let q = match cell.as_slice() {
            [21, 0 | 2, ..] => cell[17],
            [35, ..] => cell[10],
            [36, ..] => cell[9],
            [37, ..] => cell[6],
            [20, _, 4, ..] => cell[18],
            [20, _, 0, ..] if cell[5..14].chunks(3).any(|g| g[0] == 4 && g[2] == 4) => cell[4],
            _ => 0,
        };
        if q > 1 && q <= u8::MAX as i32 {
            field.add(sf_bin(&c[..pos], &[3, 1, q, 15, 4], &c[pos..]));
        }
        field.add(c)
    }
}
// Infer independent output expressions and guarded edits to the initial
// file map. All guards and right hand sides read the original request.
// Learn one small decision tree for the observed status partition.
// A single outcome can arise in multiple ways. Allow a repeated label
// on different leaves for cheap tests of arity, argument presence and
// path existence. Reuse the same predicates across all output ports.
fn sf_regions(
    pairs: &[SfPair],
    tests: &[SfTest],
    ids: &[usize],
    depth: usize,
) -> Option<(i64, Vec<(SfGuard, Vec<usize>)>)> {
    let labels: BTreeSet<_> = ids.iter().map(|&i| pairs[i].1.exit_code).collect();
    if labels.len() == 1 {
        return Some((0, vec![(vec![], ids.to_vec())]));
    }
    if depth == 0 || labels.len() > 5 {
        return None;
    }
    let mut selected = None;
    let mut cost = i64::MAX;
    let mut partitions = BTreeSet::new();
    let mut branches = 0;
    for t in tests {
        if t.cost >= cost {
            break;
        }
        let mut assigned = BTreeMap::new();
        let shared =
            ids.iter().all(|&i| *assigned.entry(pairs[i].1.exit_code).or_insert(t.yes[i]) == t.yes[i]);
        if !shared
            && (branches >= 5
                || !matches!(t.p.as_slice(), [1, _, 5 | 10] | [6, 3, 1, _, 15, 10] | [1, 1, 1, _, 22]))
        {
            continue;
        }
        let bits: Vec<_> = ids.iter().map(|&i| t.yes[i] == t.yes[ids[0]]).collect();
        if !partitions.insert(bits) {
            continue;
        }
        let (l, r): (Vec<_>, Vec<_>) = ids.iter().copied().partition(|&i| t.yes[i]);
        if l.is_empty() || r.is_empty() {
            continue;
        }
        if !shared {
            if ![&l, &r]
                .iter()
                .any(|side| labels.iter().any(|&v| side.iter().all(|&i| pairs[i].1.exit_code != v)))
            {
                continue;
            }
            branches += 1;
        }
        let Some((lc, mut left)) = sf_regions(pairs, tests, &l, depth - 1) else { continue };
        let Some((rc, right)) = sf_regions(pairs, tests, &r, depth - 1) else { continue };
        let fee = t.cost + lc + rc;
        if fee < cost {
            cost = fee;
            left.extend(right);
            for (guard, samples) in &mut left {
                guard.insert(0, (t.p.clone(), t.yes[samples[0]]))
            }
            selected = Some((cost, left))
        }
    }
    selected
}
fn sf_build(pairs: &[SfPair], e: &mut SfEngine) -> (SfCode, SfCode, Vec<SfCode>) {
    let mut plan = Vec::new();
    let mut alt = Vec::new();
    let mut learned = Vec::new();
    if pairs.is_empty() {
        return (plan, alt, learned);
    }
    let (mut src, keys) = sf_sources(pairs);
    let mut tests = sf_tests(pairs, &keys);
    if e.prior.weights[12] > 0 {
        src.sort_by_key(|p| -sf_preference(p, e.prior));
        // Never override the description-length cost with a prior.
        tests.sort_by_key(|t| (t.cost, -sf_preference(&t.p, e.prior)));
    }
    let all: Vec<_> = (0..pairs.len()).collect();
    let split = if !keys.is_empty() && pairs.iter().any(|(x, y)| !x.files.is_empty() || !y.files.is_empty()) {
        sf_regions(pairs, &tests, &all, 4).filter(|(_, regions)| regions.len() > 1)
    } else {
        None
    };
    let mut fields = vec![(0, vec![]), (1, vec![]), (2, vec![])];
    for path in sf_paths(pairs, &keys) {
        fields.push((3, path))
    }
    for (port, path) in fields {
        let mut a = SfField::new(pairs, port, path);
        a.cheap(&src);
        if let Some((_, regions)) = &split {
            for (_, ids) in regions {
                let mut slice = SfEngine { fuel: e.fuel.min(5500000), hint: e.hint, prior: e.prior };
                let units = slice.fuel;
                sf_infer(&mut a, &tests, ids, &src, &mut slice);
                e.fuel -= units - slice.fuel;
            }
            for (guard, ids) in regions {
                a.grow(ids, &tests, &mut guard.clone(), &mut plan, &mut alt, &mut learned)
            }
            continue;
        }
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
            let limit = e.fuel.min(if port == 0 { 420000 } else { 13000000 });
            let mut slice = SfEngine { fuel: limit, hint: e.hint, prior: e.prior };
            sf_infer(&mut a, &tests, &ids, &src, &mut slice);
            e.fuel -= limit - slice.fuel;
            let (loss, j, _) = a.best(&all);
            if loss == a.pool[j].cost {
                break;
            }
        }
        a.grow(&all, &tests, &mut vec![], &mut plan, &mut alt, &mut learned)
    }
    // Infer which outcomes are always quiet. Never suppress an observed
    // warning, even when a file is changed or the status is successful.
    if pairs.iter().any(|(x, y)| x.files != y.files) && pairs.iter().any(|(_, y)| !y.stderr.is_empty()) {
        let edits_quiet = pairs.iter().all(|(x, y)| x.files == y.files || y.stderr.is_empty());
        let mut quiet = BTreeMap::new();
        for (_, y) in pairs {
            *quiet.entry(y.exit_code).or_insert(true) &= y.stderr.is_empty()
        }
        let mut code = vec![edits_quiet as i32];
        for (status, silent) in quiet {
            if silent {
                code.push(status)
            }
        }
        if edits_quiet || code.len() > 1 {
            for out in [&mut plan, &mut alt] {
                out.extend([4, 0, 0, code.len() as i32]);
                out.extend(&code)
            }
        }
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
// Make local changes within the observed support whenever possible.
// No character classes are assumed for a stream of items.
fn sf_neighbor(x: u8, step: usize, values: &[u8]) -> u8 {
    if values.len() < 2 {
        return if x == u8::MAX { x - 1 } else { x + 1 };
    }
    let i = values.binary_search(&x).unwrap_or(0);
    values[(i + 1 + (step - 1) % (values.len() - 1)) % values.len()]
}
fn sf_mutate(x: &Input, k: &SfSite, kind: usize, r: &mut u64) -> (Input, usize) {
    let mut z = x.clone();
    let mut a = sf_data(x, k).to_vec();
    let n = a.len();
    // Mutate whole fields if repeated boundaries give evidence of an
    // integer tape. A run of digits without a delimiter stays bytewise.
    let body = a.strip_suffix(&[10]).unwrap_or(&a);
    if let Some(sep) = sf_delimiter(&[sf_nums(body)]) {
        let mut items: Vec<_> =
            body.split(|&v| v == sep as u8).filter(|v| !v.is_empty()).map(|v| v.to_vec()).collect();
        if items.len() >= 3 {
            let mut j = sf_rand(r) % items.len();
            if kind < 3 {
                j = items.len() * [5, 2, 8][kind] / 10
            }
            let offset = items[..j].iter().map(|v| v.len() + 1).sum();
            match kind {
                3 | 12 => items.insert(j, items[j].clone()),
                4 | 5 => items.truncate(1),
                6 => items.extend_from_within(..),
                7 => items.reverse(),
                8 => {
                    items.remove(j);
                }
                9 => {
                    let item = items[j].clone();
                    items.fill(item)
                }
                11 => {
                    let len = items.len();
                    for i in 0..len {
                        items.swap(i, sf_rand(r) % len)
                    }
                }
                _ => {
                    let x = sf_number(&sf_nums(&items[j]));
                    let y = if kind == 0 {
                        x.wrapping_add(1)
                    } else if kind == 1 {
                        x.wrapping_sub(1)
                    } else {
                        x.wrapping_neg()
                    };
                    items[j] = y.to_string().into_bytes();
                }
            }
            let mut changed = items.join(&(sep as u8));
            if a.len() > body.len() {
                changed.push(10)
            }
            sf_set(&mut z, k, changed);
            return (z, offset);
        }
    }
    let mut values = Vec::new();
    if kind <= 2 || kind == 11 || kind >= 13 {
        let mut seen = [false; u8::MAX as usize + 1];
        for &v in a.strip_suffix(&[10]).unwrap_or(&a) {
            seen[v as usize] = true
        }
        values.extend(seen.iter().enumerate().filter_map(|(i, &has)| if has { Some(i as u8) } else { None }));
    }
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
                a[i] = sf_neighbor(a[i], 1 + kind, &values);
            }
            3 => {
                i = n / 2;
                a.insert(i, a[i])
            }
            4 => a.clear(),
            5 => a.truncate(1),
            6 => {
                let terminal = a.last() == Some(&10);
                if terminal {
                    a.pop();
                }
                a.extend_from_within(..);
                a.truncate(65536 - terminal as usize);
                if terminal {
                    a.push(10)
                }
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
                    *b = sf_neighbor(*b, 1 + sf_rand(r) % values.len().max(1), &values)
                }
            }
            12 => {
                let b = a[i];
                a.splice(i..i, [b, b, b]);
            }
            _ => a[i] = sf_neighbor(a[i], 1 + sf_rand(r) % values.len().max(1), &values),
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
    fn propose(&mut self, r: &mut u64, prior: &SfPrior, quota: &mut i64, carry: &[Files]) -> (Input, usize) {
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
        // Factor path existence from data and from the other arguments.
        // Challenge each access with an independent old value. This
        // probes the effect of an edit even when its destination exists.
        if self.phase == 5 && x.argv.len() > 1 && sf_size(x) < 65536 {
            let y = &self.pairs[self.base].1;
            let mut probes = Vec::new();
            let named: Vec<_> = x.argv.iter().skip(1).filter(|k| sf_path(k)).take(4).collect();
            let mut filled = x.clone();
            for key in &named {
                if !filled.files.contains_key(*key) {
                    filled.files.insert((*key).clone(), self.extra.as_bytes().to_vec());
                }
            }
            if named.iter().any(|k| x.files.contains_key(*k)) || y.files != x.files || y.exit_code != 0 {
                for key in &named {
                    if !x.files.contains_key(*key) {
                        continue;
                    }
                    let mut z = filled.clone();
                    z.files.remove(*key);
                    if z.files.is_empty() {
                        z.files.insert(self.extra.clone(), vec![]);
                    }
                    probes.push(z);
                }
                // Challenge any guard that accidentally learned a fixed
                // path, a lexical ordering, or the number of files.
                let mut renamed = x.clone();
                for (i, k) in x.argv.iter().enumerate().skip(1).take(4) {
                    let alias = format!("{}{}", self.extra, i);
                    if let Some(v) = renamed.files.remove(k) {
                        renamed.files.insert(alias.clone(), v);
                    }
                    renamed.argv[i] = alias;
                }
                probes.push(renamed);
                probes.push(filled.clone());
                if self.pairs.iter().any(|(u, r)| u.argv.len() > x.argv.len() && r.exit_code != y.exit_code) {
                    let mut shorter = x.clone();
                    shorter.argv.pop();
                    probes.push(shorter);
                    let mut none = x.clone();
                    none.argv.truncate(1);
                    probes.push(none);
                    let mut longer = x.clone();
                    longer.argv.push(self.extra.clone());
                    longer.files.insert(self.extra.clone(), self.extra.as_bytes().to_vec());
                    probes.push(longer)
                }
                for key in &named {
                    if !x.files.contains_key(*key) {
                        continue;
                    }
                    let mut z = x.clone();
                    z.files.insert((*key).clone(), vec![]);
                    probes.push(z);
                }
                if y.files != x.files && named.len() > 1 && x.argv.len() == 3 {
                    let mut z = x.clone();
                    z.argv[2] = x.argv[1].clone();
                    probes.push(z);
                }
                for q in probes {
                    if sf_valid(&q) && !self.seen.contains(&sf_key(&q)) {
                        self.phase = 4;
                        return (q, 0);
                    }
                }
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
            let site = sf_site(x);
            let data = sf_data(x, &site);
            let (q, i) = if kind == 3 && data.last() == Some(&10) {
                let mut z = x.clone();
                sf_set(&mut z, &site, data[..data.len() - 1].to_vec());
                (z, data.len() - 1)
            } else {
                sf_mutate(x, &site, kind, r)
            };
            if sf_valid(&q) && !self.seen.contains(&sf_key(&q)) {
                return (q, i);
            }
        }
        if self.pairs.len() >= self.fitted.max(4) && *quota > 0 {
            let units = (*quota).min(1300000);
            let mut e = SfEngine { fuel: units, hint: &self.hint, prior };
            let (p, a, _) = sf_build(&self.pairs, &mut e);
            *quota -= (units - e.fuel).max(35000);
            self.main = p;
            self.rival = a;
            self.fitted = self.pairs.len() * 2 + 2;
        }
        if self.phase <= 32 {
            if let Some(q) = self.cover() {
                return (q, 0);
            }
        }
        (self.contest(r, carry), 0)
    }
    // Trace the current hypothesis on confirmed requests. Replay the
    // shortest access word for each state, then challenge an unobserved
    // outgoing symbol. The suffix exposes delayed transition errors.
    fn cover(&self) -> Option<Input> {
        let mut plan = self.main.as_slice();
        while !plan.is_empty() {
            let port = sf_read(&mut plan);
            let n = sf_read(&mut plan);
            sf_take(&mut plan, n as usize);
            let guards = sf_read(&mut plan);
            for _ in 0..guards {
                let n = sf_read(&mut plan);
                sf_take(&mut plan, n.unsigned_abs() as usize);
            }
            let n = sf_read(&mut plan);
            let code = sf_take(&mut plan, n as usize);
            if port != 1 {
                continue;
            }
            let (pos, cell) = sf_stencil(code);
            if cell.first() != Some(&35) || !code.starts_with(&[0]) {
                continue;
            }
            let w = &cell[1..];
            let prefix = &code[..pos];
            let mut seen = BTreeSet::new();
            let mut access = BTreeMap::<i32, (Vec<u8>, usize, bool)>::new();
            let mut alphabet = BTreeSet::new();
            for (idx, (x, y)) in self.pairs.iter().enumerate() {
                if x.stdin.is_empty() || x.stdin.len() > 4096 || sf_bytes(&sf_eval(x, code)) != y.stdout {
                    continue;
                }
                let a = sf_eval(x, prefix);
                let tail = a.len() + 1 == x.stdin.len() && x.stdin.last() == Some(&10);
                if a.len() + tail as usize != x.stdin.len() {
                    continue;
                }
                let mut state = 0;
                let mut path = vec![];
                for j in 0..a.len().min(512) {
                    let i = if w[0] == 0 { j } else { a.len() - 1 - j };
                    let b = x.stdin[i];
                    if access.get(&state).map_or(true, |z| z.0.len() > j) {
                        access.insert(state, (path.clone(), idx, tail));
                    }
                    alphabet.insert(b);
                    seen.insert((state, b));
                    path.push(b);
                    state = sf_route(&a, j, a[i], state, w).0;
                }
            }
            let (&lo, &hi) = (alphabet.first()?, alphabet.last()?);
            let mut priority: Vec<_> = access.into_iter().collect();
            priority.sort_by_key(|(state, _)| seen.range((*state, lo)..=(*state, hi)).count());
            for (state, (path, idx, tail)) in priority {
                for b in alphabet.iter().copied().chain(lo..=hi) {
                    if seen.contains(&(state, b)) {
                        continue;
                    }
                    let mut v = path.clone();
                    v.extend([b, lo, hi, b]);
                    if w[0] != 0 {
                        v.reverse()
                    }
                    if tail {
                        v.push(10)
                    }
                    let mut q = self.pairs[idx].0.clone();
                    q.stdin = v;
                    if sf_valid(&q) && !self.seen.contains(&sf_key(&q)) {
                        return Some(q);
                    }
                }
            }
        }
        None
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

// Each entry holds a reusable cell with open input expressions. Counters
// weight the family, direction, lag, and individual stencil. Actual
// source programs, example data and executable names stay out of memory.
struct SfPrior {
    entries: Vec<(SfCode, i32)>,
    weights: [i32; 13],
}
fn sf_class(c: &[i32]) -> [usize; 3] {
    if c[0] == 39 {
        return [12, 12, 12];
    }
    if let Some((a, b)) = sf_pair_cells(c) {
        return [11, sf_class(a)[0], sf_class(b)[0]];
    }
    if c[0] == 35 {
        return [8, 4 + (c[1] != 0) as usize, 7];
    }
    if c[0] == 36 {
        return [9, 4 + (c[1] != 0) as usize, 6 + (c[2] != 0) as usize];
    }
    if c[0] == 37 {
        return [10, 4 + (c[8] != 0) as usize, 7];
    }
    if c[0] == 21 && c[1] == 2 {
        return [10, 4 + (c[15] != 0) as usize, 11];
    }
    if c[0] == 20 {
        [if c.len() == 25 { 1 } else { 0 }, 4 + (c[3] != 0) as usize, 6 + (c.len() == 25) as usize]
    } else {
        [
            if c[13] == 0 { 2 } else { 3 },
            4 + (c[15] != 0) as usize,
            6 + (c[18] != 0 || c[19] != 0 || c[20] != 0) as usize,
        ]
    }
}
fn sf_valid_cell(c: &[i32]) -> bool {
    if c.first() == Some(&38) {
        return sf_pair_cells(c).is_some();
    }
    if c.first() == Some(&39) {
        return matches!(c, [39, 4 | 5 | 6 | 10 | 22 | 32, _, _]);
    }
    if c.first() == Some(&35) {
        return c.len() >= 17
            && (2..=6).contains(&c[5])
            && c.len() == 11 + 3 * c[5] as usize
            && (0..=1).contains(&c[1])
            && (0..=15).contains(&c[2])
            && (10..=15).contains(&c[3])
            && c[6..8].iter().all(|&v| (0..=7).contains(&v) || (1 << 18..1 << 19).contains(&v))
            && (0..=3).contains(&c[8])
            && (0..=2).contains(&c[9])
            && c[10] >= 0;
    }
    if c.first() == Some(&36) {
        return c.len() == 16
            && (0..=96).contains(&c[2])
            && c[3] >= 0
            && (c[2] == 0 || c[3] < c[2])
            && (0..=1).contains(&c[1])
            && c[9] >= 0;
    }
    if c.first() == Some(&37) {
        return c.len() == 9 && (0..=3).contains(&c[7]) && c[6] >= 0 && (0..=1).contains(&c[8]);
    }
    if c.first() == Some(&21) {
        return ((c.len() == 21 && (0..=1).contains(&c[1])) || (c.len() == 24 && c[1] == 2))
            && (0..=1).contains(&c[15])
            && c[17] >= 0
            && (0..=3).contains(&c[20]);
    }
    if c.first() != Some(&20)
        || c.len() < 18
        || !(0..=7).contains(&c[2])
        || c.len() != if c[2] & 4 == 0 { 18 } else { 25 }
    {
        return false;
    }
    let w = &c[3..];
    (0..=1).contains(&w[0])
        && w[11..14].iter().all(|v| (0..15).contains(v))
        && [2, 5, 8, 16, 19]
            .into_iter()
            .take(if w.len() == 15 { 3 } else { 5 })
            .all(|j| (0..15).contains(&w[j + 1]) && (0..15).contains(&w[j + 2]))
}
fn sf_load(mem: &[u8]) -> SfPrior {
    let mut p = SfPrior { entries: vec![], weights: [0; 13] };
    if mem.starts_with(b"SFIN1") {
        for raw in mem[5..].chunks_exact(64).take(48) {
            let mut c = vec![21, 0];
            c.extend(raw.chunks_exact(4).map(|q| i32::from_le_bytes([q[0], q[1], q[2], q[3]])));
            c[1] = (c[5] != 0 || c[11] != 0) as i32;
            c.extend([0, 0, 0]);
            if sf_valid_cell(&c) {
                p.entries.push((c, 1))
            }
        }
    } else if mem.starts_with(b"SFIN2") || mem.starts_with(b"SFIN3") || mem.starts_with(b"SFIN4") {
        let mut words = mem[5..].chunks_exact(4).map(|q| i32::from_le_bytes([q[0], q[1], q[2], q[3]]));
        for v in p.weights.iter_mut().take(match mem[4] {
            b'2' => 8,
            b'3' => 12,
            _ => 13,
        }) {
            *v = words.next().unwrap_or(0).clamp(0, 100000)
        }
        for _ in 0..64 {
            let Some(n) = words.next() else { break };
            if !(4..=60).contains(&n) {
                break;
            }
            let score = words.next().unwrap_or(0).clamp(0, 100000);
            let mut c: Vec<_> = words.by_ref().take(n as usize).collect();
            if c.len() == 18
                && c[0] == 20
                && c[2] == 0
                && c[5] == 11
                && c[6..8] == [0, 2]
                && c[14..17] == [0, 0, 7]
            {
                c = sf_adjacent(c[3], 11, true)
            }
            if sf_valid_cell(&c) {
                p.entries.push((c, score))
            }
        }
    }
    p
}
fn sf_save(new: Vec<SfCode>, mut p: SfPrior) -> Vec<u8> {
    for c in new {
        if !sf_valid_cell(&c) {
            continue;
        }
        let features = sf_class(&c);
        for (j, &i) in features.iter().enumerate() {
            if !features[..j].contains(&i) {
                p.weights[i] = (p.weights[i] + 1).min(100000)
            }
        }
        if let Some((_, weight)) = p.entries.iter_mut().find(|(a, _)| a == &c) {
            *weight = (*weight + 1).min(100000)
        } else {
            p.entries.push((c, 1))
        }
    }
    if p.entries.is_empty() {
        return vec![];
    }
    p.entries.sort_by_key(|(c, k)| -(8 * k + sf_class(c).iter().map(|&i| p.weights[i]).sum::<i32>()));
    let mut kept = BTreeSet::new();
    let mut entries = vec![];
    for (c, score) in &p.entries {
        if kept.insert(c[0]) {
            entries.push((c.clone(), *score))
        }
    }
    for (c, score) in p.entries {
        if entries.len() >= 64 {
            break;
        }
        if !entries.iter().any(|(a, _)| *a == c) {
            entries.push((c, score))
        }
    }
    let mut out = b"SFIN4".to_vec();
    for k in p.weights {
        out.extend(k.to_le_bytes())
    }
    for (c, k) in entries {
        out.extend((c.len() as i32).to_le_bytes());
        out.extend(k.to_le_bytes());
        for v in c {
            out.extend(v.to_le_bytes())
        }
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
    let mut quota = 8000000i64;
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
    let mut remaining = 96000000i64;
    for (name, dock) in names.iter().zip(&docks) {
        if dock.pairs.is_empty() {
            continue;
        }
        let units = remaining.min(32000000);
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
    Submission {
        source,
        memory: if budget == 0 || SF_FREEZE && learned.is_empty() { memory } else { sf_save(learned, prior) },
    }
}

// Identical runtime compiled into the standalone predictor.
const SF_WIRE: &str = "// Skeinfin IV. Postfix expressions over integer sequences. A scalar is a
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

// A basic cell has three gates. A wide cell also has two lag wires,
// a second parameter and two more gates. Select gates use a previous
// gate as their condition. Unused registers start at zero on every step.
fn sf_step(w: &[i32], x: i32, aux: i32, state: i32, j: usize, prev: i32, lag: i32) -> (i32, i32, usize) {
    let mut r = [x, aux, state, j as i32, w[1], 1, 0, 0, 0, 0, prev, lag, sf_at(w, 15), 0, 0];
    for k in 0..if w.len() == 22 { 5 } else { 3 } {
        let (t, dst) = if k < 3 { (2 + 3 * k, 7 + k) } else { (16 + 3 * (k - 3), 10 + k) };
        let (a, b) = (r[w[t + 1] as usize], r[w[t + 2] as usize]);
        r[dst] = match w[t] {
            26 => {
                if j == 0 {
                    b
                } else {
                    a
                }
            }
            23..=25 => {
                if r[(w[t] - 16) as usize] != 0 {
                    a
                } else {
                    b
                }
            }
            f => sf_fun(f, a, b),
        }
    }
    (r[w[11] as usize], r[w[12] as usize], r[w[13] as usize].clamp(0, 256) as usize)
}
fn sf_fold(a: &[i32], b: Option<&[i32]>, w: &[i32], mut state: i32) -> SfCode {
    let n = b.map_or(a.len(), |v| a.len().min(v.len()));
    let mut out = Vec::with_capacity(n.min(SF_LIMIT));
    let (mut prev, mut lag) = (0, 0);
    for j in 0..n {
        let i = if w[0] == 0 { j } else { n - 1 - j };
        let (next, value, count) = sf_step(w, a[i], b.map_or(0, |v| v[i]), state, j, prev, lag);
        lag = prev;
        prev = a[i];
        state = next;
        if count > 0 {
            out.resize((out.len() + count).min(SF_LIMIT), value);
            if out.len() >= SF_LIMIT {
                break;
            }
        }
    }
    if w[14] == 1 || w[14] == 2 && state != 0 {
        out.push(state)
    }
    if w[0] != 0 {
        out.reverse()
    }
    out
}

// Index relative to the direction of traversal. Boundaries can use
// zero padding, a cyclic extension, or the nearest endpoint.
fn sf_neighbor_at(a: &[i32], j: usize, d: i32, offset: i32, edge: i32) -> i32 {
    if a.is_empty() {
        return 0;
    }
    let n = a.len() as i32;
    let t = (j as i32).wrapping_add(offset);
    let i = match edge {
        1 => t.rem_euclid(n),
        2 => t.clamp(0, n - 1),
        _ => {
            if t < 0 || t >= n {
                return 0;
            } else {
                t
            }
        }
    };
    a[if d == 0 { i } else { n - 1 - i } as usize]
}
fn sf_feature(a: &[i32], j: usize, d: i32, x: i32, s: i32, f: i32, edge: i32) -> i32 {
    match f {
        0 => x,
        1..=3 => sf_neighbor_at(a, j, d, -f, edge),
        4..=6 => sf_neighbor_at(a, j, d, f - 3, edge),
        7 => j as i32,
        8 => s,
        9 => x.wrapping_add(s),
        10 => x.wrapping_sub(s),
        11 => x.wrapping_sub(sf_neighbor_at(a, j, d, -1, edge)),
        12 => x.wrapping_add(sf_neighbor_at(a, j, d, -1, edge)),
        13 => x.wrapping_add(s).wrapping_sub(sf_neighbor_at(a, j, d, -1, edge)),
        14 => x.wrapping_add(s).wrapping_add(sf_neighbor_at(a, j, d, -1, edge)),
        _ => s.wrapping_add(sf_neighbor_at(a, j, d, -1, edge)),
    }
}
fn sf_move(action: i32, s: i32, x: i32, k: i32) -> i32 {
    match action {
        0 => s,
        1 => (s + 1) % k,
        2 => 0,
        3 => 1,
        4 => (s + k - 1) % k,
        5 => x.rem_euclid(k),
        6 => (s + 1).min(k - 1),
        7 => (s - 1).max(0),
        // An irregular quotient needs at most six three-bit destinations.
        _ => ((action >> (3 * s)) & 7) % k,
    }
}
fn sf_route(a: &[i32], j: usize, x: i32, s: i32, w: &[i32]) -> (i32, usize) {
    let f = sf_feature(a, j, w[0], x, s, w[1], w[8]);
    let cond = sf_fun(w[2], f, w[3]) != 0;
    let next = sf_move(if cond { w[5] } else { w[6] }, s, x, w[4]);
    let branch = match w[7] {
        0 => s,
        1 => next,
        2 => cond as i32,
        _ => (s + cond as i32) % w[4],
    };
    (next, branch as usize)
}
fn sf_linear(x: i32, prev: i32, r: &[i32]) -> i32 {
    x.wrapping_mul(r[0]).wrapping_add(prev.wrapping_mul(r[1])).wrapping_add(r[2])
}
fn sf_machine(a: &[i32], w: &[i32]) -> SfCode {
    let mut state = 0;
    let mut out = vec![0; a.len()];
    for j in 0..a.len() {
        let i = if w[0] == 0 { j } else { a.len() - 1 - j };
        let (next, branch) = sf_route(a, j, a[i], state, w);
        let prev = sf_neighbor_at(a, j, w[0], -1, w[8]);
        out[i] = sf_quant(sf_linear(a[i], prev, &w[10 + 3 * branch..]), w[9]);
        state = next
    }
    out
}
// A stride or a predicate closes the current segment. Reset, emission
// order, multiplicity and final partial delivery are independent choices.
fn sf_segments(a: &[i32], w: &[i32]) -> SfCode {
    let mut out = vec![];
    let mut state = w[7];
    let mut pending = false;
    for j in 0..a.len() {
        let x = sf_neighbor_at(a, j, w[0], 0, 0);
        let old = state;
        let value = sf_feature(a, j, w[0], x, state, w[13], w[14]);
        state = sf_quant(sf_fun(w[6], state, value), w[8]);
        let fire = if w[1] > 0 {
            j as i32 % w[1] == w[2]
        } else {
            sf_fun(w[4], sf_feature(a, j, w[0], x, old, w[3], w[14]), w[5]) != 0
        };
        pending = !fire;
        if w[12] == 1 {
            out.push(x)
        }
        if fire {
            let item = match w[10] {
                1 => x,
                2 => old,
                _ => state,
            };
            out.push(item);
            if w[12] == 2 {
                out.push(item)
            }
            if w[9] != 0 {
                state = w[7]
            }
        }
        if w[12] == 3 {
            out.push(x)
        }
        if out.len() >= SF_LIMIT {
            break;
        }
    }
    if pending && w[11] != 0 {
        out.push(state)
    }
    if w[0] != 0 {
        out.reverse()
    }
    out
}
fn sf_local(a: &[i32], j: usize, w: &[i32]) -> i32 {
    let x = sf_neighbor_at(a, j, w[7], 0, 0);
    let u = sf_neighbor_at(a, j, w[7], w[0], w[2]);
    let v = sf_neighbor_at(a, j, w[7], w[1], w[2]);
    sf_quant(sf_fun(w[4], sf_fun(w[3], x, u), v), w[5])
}
fn sf_windows(a: &[i32], w: &[i32]) -> SfCode {
    let mut out: SfCode = (w[6] as usize..a.len()).map(|j| sf_local(a, j, w)).collect();
    if w[7] != 0 {
        out.reverse()
    }
    out
}
// The hidden and readout units see x, feedback, two selectable window
// positions, an auxiliary item and the step number.
fn sf_unit(w: &[i32], u: [i32; 6]) -> i32 {
    let mut h = w[5].wrapping_add(w[16].wrapping_mul(u[5]));
    let mut z = w[12].wrapping_add(w[17].wrapping_mul(u[5]));
    for j in 0..5 {
        h = h.wrapping_add(u[j].wrapping_mul(w[j]));
        z = z.wrapping_add(u[j].wrapping_mul(w[6 + j]));
    }
    z.wrapping_add(h.max(0).wrapping_mul(w[11]))
}
fn sf_quant(z: i32, q: i32) -> i32 {
    if q == 0 {
        z
    } else {
        z.wrapping_rem_euclid(q)
    }
}
fn sf_net_inputs(
    a: &[i32],
    b: Option<&[i32]>,
    n: usize,
    d: i32,
    j: usize,
    s: i32,
    window: &[i32],
) -> [i32; 6] {
    let index = |k| if d == 0 { k } else { n - 1 - k };
    let i = index(j);
    [
        a[i],
        s,
        if window.is_empty() {
            if j > 0 {
                a[index(j - 1)]
            } else {
                0
            }
        } else {
            sf_neighbor_at(&a[..n], j, d, window[0], window[2])
        },
        b.map_or(0, |v| v[i]),
        j as i32,
        if window.is_empty() {
            if j >= 2 {
                a[index(j - 2)]
            } else {
                0
            }
        } else {
            sf_neighbor_at(&a[..n], j, d, window[1], window[2])
        },
    ]
}
fn sf_net(a: &[i32], b: Option<&[i32]>, w: &[i32]) -> SfCode {
    let n = b.map_or(a.len(), |v| a.len().min(v.len()));
    let skip = w[18] as usize;
    let m = n.saturating_sub(skip);
    let mut out = vec![0; m];
    let mut s = w[14];
    for j in 0..m {
        let u = sf_net_inputs(a, b, n, w[13], j + skip, s, &w[19..]);
        s = sf_quant(sf_unit(w, u), w[15]);
        out[if w[13] == 0 { j } else { m - 1 - j }] = s;
    }
    out
}
fn sf_join<'a>(items: impl Iterator<Item = &'a String>, sep: &[i32], tail: bool) -> SfCode {
    let mut out = vec![];
    let mut any = false;
    for item in items {
        if any {
            out.extend(sep)
        }
        any = true;
        out.extend(item.bytes().map(i32::from))
    }
    if tail && any {
        out.extend(sep)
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
        let mut a = if op >= 4 && op != 6 && op != 7 && op != 32 {
            stack.pop().unwrap_or_default()
        } else {
            Vec::new()
        };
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
            32 => {
                let kind = sf_read(&mut p);
                let tail = sf_read(&mut p) != 0;
                let len = sf_read(&mut p) as usize;
                let sep = sf_take(&mut p, len);
                a = if kind == 0 {
                    sf_join(x.files.keys(), sep, tail)
                } else {
                    sf_join(x.argv.iter().skip(1), sep, tail)
                }
            }
            33 | 34 => {
                let end = sf_read(&mut p);
                let found = a.last() == Some(&end);
                if op == 33 {
                    if found {
                        a.pop();
                    }
                } else {
                    a = if found { vec![end] } else { vec![] }
                }
            }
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
                let w = sf_take(&mut p, if mode & 4 != 0 { 22 } else { 15 });
                a = if mode & 1 != 0 {
                    sf_fold(&stack.pop().unwrap_or_default(), Some(&a), w, s)
                } else {
                    sf_fold(&a, None, w, s)
                }
            }
            21 => {
                let two = sf_read(&mut p);
                let w = sf_take(&mut p, if two == 2 { 22 } else { 19 });
                a = if two == 1 {
                    sf_net(&stack.pop().unwrap_or_default(), Some(&a), w)
                } else {
                    sf_net(&a, None, w)
                }
            }
            35 => {
                let n = 10 + 3 * sf_at(p, 4) as usize;
                a = sf_machine(&a, sf_take(&mut p, n))
            }
            36 => a = sf_segments(&a, sf_take(&mut p, 15)),
            37 => a = sf_windows(&a, sf_take(&mut p, 8)),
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
        // A final record represents a learned absence constraint.
        // Evaluate it after the predicted status and file edits are known.
        if port == 4 {
            if (code[0] != 0 && y.files != x.files) || code[1..].contains(&y.exit_code) {
                y.stderr.clear()
            }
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
