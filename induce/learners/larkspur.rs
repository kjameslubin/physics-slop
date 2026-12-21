// Larkspur
//
// The persistent unit is an executable program with evidence. An episode
// stores its byte expressions, the input distribution as sparse features,
// and a bounded set of requests. A retained request must reproduce the
// complete observed result. This lets the next run reconstruct that label
// without storing a second copy of file contents.
//
// Model
//   A decision list selects the first matching action. Each action computes
//   the status, both streams and a patch to the file map. A patch can retain,
//   write or remove paths. All expressions read the same input snapshot.
//   The student contains only the interpreter, the selected programs and
//   dispatch. The two strings at the end are the interpreter text and the
//   dispatch template. The interpreter is also compiled into the learner.
//
// Induction
//   Search over columns of values across observations. Use observational
//   equivalence to prune the integer basis. Invert arithmetic expressions,
//   and search a graph of simultaneous output prefixes for concatenations.
//   Lift a request to a set of local examples when rows can be aligned.
//   Learn filters and order from that correspondence. Also try intermediate
//   tables from grouping, ordered scans and projected sorts. Check proposed
//   actions by execution. If joint synthesis fails, search for a condition
//   that separates different outcomes and recurse on the two subsets.
//
// Transfer
//   Train a 40 unit tanh network with stochastic gradient descent and feature
//   dropout. Its labels are program structures with literal slots abstracted.
//   The input consists of hashed name fragments, argument and file features,
//   field shapes, sizes and token statistics. Combine the learned logits
//   with feature overlap and name identity. Refit literal slots on a mismatch.
//   Rebuild weights from the current buffer to handle eviction and new labels.
//   Set NEURAL to false for the symbolic control on identical input memory.
//   A first run has no prior weights. It can transfer across peers if some
//   names receive no calls. Unqueried guesses never enter the buffer.
//
// Acquisition
//   Spread calls across names. Prefer diverse cases, disagreements and file
//   presence contrasts. On a file change, try the new state as input. Use
//   prediction errors on later calls to adjust allocation. The rollout policy
//   is deterministic. Only the actual pair returned by observe_pair is a label.
//
// Supplied knowledge and limits
//   The operators, feature extractor, cost rules and search limits are fixed.
//   There is no dictionary mapping tool names to behavior. Literal contents,
//   operator compositions, branch conditions, patches, class labels and
//   network weights come from observations. There is no guarantee that the
//   cheapest matching rule is correct. Equivalent training columns, missing
//   branches, a reused name with different semantics and long state sequences
//   can all lead to errors. Arithmetic uses bounded machine integers.
//   Candidate counts, table sizes, expression execution and the search
//   frontier are capped. Large requests use a reduced search. The policy
//   allows at most 512 proposals per run and 28 per name.
//
// Local development
//   A 20 process set exposed memorization of order changes and missed file
//   errors. With 40 calls, exact matches rose from 173 to 179 of 240 after
//   file contrasts, to 212 after arithmetic and row inference, and to 220
//   with adaptive scheduling. The last change lost four matches at 25 calls.
//   A repeated 20 call run originally used no new requests. With witnesses
//   it used 20 new requests.
//   Learning updates through continued probes improved a nine
//   process set from 44 to 162 of 162 steps at 72 calls. These are development
//   checks. The separate reserved comparison uses new names and fixed budgets.
//
// The sections cover the interpreter, expression induction, branch induction,
// episodic learning, query policy, then standalone source text.

// Larkspur byte expressions. A node occupies its entire slice. Binary
// nodes carry one child length, so evaluation never needs a parser.
type V = Vec<u8>;
type Act = Vec<V>;
type Forest = Vec<(Act, Act)>;
const CAP: usize = 4194304;
fn take4(s: &mut &[u8]) -> usize {
    if s.len() < 4 {
        *s = &[];
        return 0;
    }
    let n = u32::from_le_bytes([s[0], s[1], s[2], s[3]]);
    *s = &s[4..];
    n as usize
}
fn piece<'a>(s: &mut &'a [u8]) -> &'a [u8] {
    let n = take4(s).min(s.len());
    let (l, r) = s.split_at(n);
    *s = r;
    l
}
fn number(i: i64) -> V {
    i.to_string().into_bytes()
}
fn blank(x: u8) -> bool {
    x.is_ascii_whitespace()
}
fn strip(mut a: &[u8]) -> &[u8] {
    while a.first().is_some_and(|&b| blank(b)) {
        a = &a[1..]
    }
    while a.last().is_some_and(|&b| blank(b)) {
        a = &a[..a.len() - 1]
    }
    a
}
fn int(a: &[u8]) -> Option<i64> {
    String::from_utf8(strip(a).to_vec())
        .ok()?
        .parse::<i64>()
        .ok()
}
fn val(a: &[u8]) -> i64 {
    int(a).unwrap_or(0)
}
fn chop(v: &[u8]) -> &[u8] {
    v.strip_suffix(b"\n").unwrap_or(v)
}
fn delim(k: u8) -> &'static [u8] {
    match k {
        0 | 6 => b" ",
        1 => b"\n",
        2 => b",",
        3 => b"\t",
        4 => b":",
        5 => b"|",
        7 => b"/",
        8 => b"=",
        9 => b";",
        10 => b"-",
        11 => b".",
        12 => b"_",
        13 => b"",
        14 => b", ",
        _ => b" ",
    }
}
fn parts(v: &[u8], k: u8) -> Vec<&[u8]> {
    if v.is_empty() {
        return vec![];
    }
    if k == 13 {
        return v.chunks(1).take(100000).collect();
    }
    if k == 0 {
        return v
            .split(|&b| blank(b))
            .filter(|a| !a.is_empty())
            .take(100000)
            .collect();
    }
    if k == 15 {
        let mut r = vec![];
        let mut i = 0;
        while i < v.len() && r.len() < 100000 {
            if v[i].is_ascii_digit() || v[i] == 45 && v.get(i + 1).is_some_and(u8::is_ascii_digit) {
                let start = i;
                i += 1;
                while i < v.len() && v[i].is_ascii_digit() {
                    i += 1
                }
                r.push(&v[start..i]);
            } else {
                i += 1
            }
        }
        return r;
    }
    let sep = delim(k)[0];
    let iter = if k == 1 { chop(v) } else { v };
    let f = iter.split(|&b| b == sep).take(100000);
    if k == 14 {
        f.map(strip).collect()
    } else {
        f.collect()
    }
}
fn cat(mut x: V, y: &[u8]) -> V {
    if x.len() + y.len() <= CAP {
        x.extend_from_slice(y)
    }
    x
}
fn has(a: &[u8], b: &[u8]) -> bool {
    b.is_empty()
        || b.len() <= a.len() && a.windows(b.len()).take(20000000 / b.len()).any(|v| v == b)
}
fn lark_predicate(k: u8, a: &[u8], b: &[u8]) -> bool {
    match k {
        0 => a == b,
        1 => has(a, b),
        2 => a.starts_with(b),
        3 => a.ends_with(b),
        4 => val(a) < val(b),
        5 => val(a) > val(b),
        6 => int(a).is_some(),
        7 => strip(a).is_empty(),
        8 => parts(a, 0).contains(&b),
        9 => val(a).wrapping_rem(if val(b) == 0 { 2 } else { val(b) }) == 0,
        10 => a < b,
        _ => false,
    }
}
fn calc(k: u8, a: i64, b: i64) -> i64 {
    match k {
        0 => a.wrapping_add(b),
        1 => a.wrapping_sub(b),
        2 => a.wrapping_mul(b),
        3 if b != 0 => a.wrapping_div(b),
        4 if b != 0 => a.wrapping_rem(b),
        5 => a.min(b),
        6 => a.max(b),
        7 => a ^ b,
        8 => a & b,
        9 => a | b,
        10 => a.wrapping_pow(b.clamp(0, 63) as u32),
        11 if b != 0 => a.wrapping_rem_euclid(b),
        12 => a.wrapping_sub(b).wrapping_abs(),
        _ => 0,
    }
}
fn reduce(k: u8, a: &[u8]) -> V {
    let ns: Vec<i64> = parts(a, 15).into_iter().filter_map(int).collect();
    let s = ns.iter().fold(0i64, |t, &v| t.wrapping_add(v));
    number(match k {
        0 => s,
        1 => ns.iter().fold(1i64, |t, &v| t.wrapping_mul(v)),
        2 => *ns.iter().min().unwrap_or(&0),
        3 => *ns.iter().max().unwrap_or(&0),
        4 => ns.len() as i64,
        5 => s / (ns.len().max(1) as i64),
        6 => ns.iter().fold(0, |t, &v| t ^ v),
        7 => ns
            .iter()
            .fold(0i64, |t, &v| t.wrapping_add(v.wrapping_mul(v))),
        8 => ns.iter().enumerate().fold(0i64, |t, (i, &v)| {
            t.wrapping_add(v.wrapping_mul(i as i64 + 1))
        }),
        _ => ns.iter().copied().collect::<BTreeSet<_>>().len() as i64,
    })
}
fn counted(k: u8, a: &[u8]) -> V {
    if k == 19 {
        return number(a.iter().map(|&b| b as i64).sum());
    }
    if k == 20 {
        return number(a.iter().fold(0, |x, y| x ^ y) as i64);
    }
    let z = match k {
        16 => a.len(),
        17 => a.iter().filter(|&&b| b == 10).count(),
        18 => String::from_utf8_lossy(a).chars().count(),
        21 => parts(a, 0).into_iter().collect::<BTreeSet<_>>().len(),
        22 => parts(a, 1).into_iter().collect::<BTreeSet<_>>().len(),
        23 => a.iter().filter(|b| b.is_ascii_digit()).count(),
        24 => a.iter().filter(|b| !blank(**b)).count(),
        _ => parts(a, k).len(),
    };
    number(z as i64)
}
fn change(k: u8, a: &[u8]) -> V {
    match k {
        0 => strip(a).to_vec(),
        1 => a.to_ascii_uppercase(),
        2 => a.to_ascii_lowercase(),
        3 => a.iter().copied().rev().collect(),
        4 => chop(a).to_vec(),
        5 => a.iter().copied().filter(|&b| !blank(b)).collect(),
        6 => a.iter().copied().filter(u8::is_ascii_digit).collect(),
        7 => a.iter().copied().filter(u8::is_ascii_alphabetic).collect(),
        8 => a
            .iter()
            .copied()
            .filter(u8::is_ascii_alphanumeric)
            .collect(),
        9 => {
            let mut r = a.to_vec();
            let mut t = true;
            for b in &mut r {
                let was = blank(*b);
                *b = if t {
                    b.to_ascii_uppercase()
                } else {
                    b.to_ascii_lowercase()
                };
                t = was
            }
            r
        }
        10 => {
            let mut r = a.to_vec();
            r.sort_unstable();
            r
        }
        11 => a
            .iter()
            .copied()
            .map(|b| {
                if b.is_ascii_uppercase() {
                    b + 32
                } else {
                    b.to_ascii_uppercase()
                }
            })
            .collect(),
        12 => String::from_utf8_lossy(a)
            .chars()
            .rev()
            .collect::<String>()
            .into_bytes(),
        13 => number(val(a).wrapping_abs()),
        14 => number(val(a).wrapping_neg()),
        15 => number(val(a)),
        16 => format!("{:x}", val(a)).into_bytes(),
        17 => format!("{:b}", val(a)).into_bytes(),
        18 => number(i64::from_str_radix(&String::from_utf8_lossy(strip(a)), 16).unwrap_or(0)),
        19 => number(i64::from_str_radix(&String::from_utf8_lossy(strip(a)), 2).unwrap_or(0)),
        20 => {
            let h = b"0123456789abcdef";
            a.iter()
                .take(CAP / 2)
                .flat_map(|b| [h[(b / 16) as usize], h[(b % 16) as usize]])
                .collect()
        }
        21 => a
            .chunks_exact(2)
            .filter_map(|p| u8::from_str_radix(&String::from_utf8_lossy(p), 16).ok())
            .collect(),
        22 => a
            .iter()
            .copied()
            .map(|b| {
                if b.is_ascii_alphabetic() {
                    let l = if b < 97 { 65 } else { 97 };
                    l + (b - l + 13) % 26
                } else {
                    b
                }
            })
            .collect(),
        23 => a.iter().copied().filter(|&b| b != 13).collect(),
        24 => a
            .iter()
            .copied()
            .map(|b| if b.is_ascii_alphanumeric() { b } else { 32 })
            .collect(),
        25 => {
            let mut r = a.to_vec();
            r.dedup();
            r
        }
        26 => {
            let mut t = BTreeSet::new();
            a.iter().copied().filter(|b| t.insert(*b)).collect()
        }
        27 => a
            .iter()
            .map(|b| number(*b as i64))
            .collect::<Vec<_>>()
            .join(&32),
        28 => parts(a, 0).iter().map(|s| val(s) as u8).collect(),
        _ => a.to_vec(),
    }
}
fn seq(k: u8, a: &[u8]) -> V {
    let d = k / 16;
    let mut t = parts(a, d);
    match k % 16 {
        0 => t.reverse(),
        1 => t.sort(),
        2 => {
            t.sort();
            t.reverse()
        }
        3 => {
            t.sort();
            t.dedup()
        }
        4 => t.dedup(),
        5 => {
            let mut set = BTreeSet::new();
            t.retain(|b| set.insert(*b));
        }
        6 => t.sort_by_cached_key(|b| val(b)),
        7 => t.sort_by_cached_key(|b| val(b).wrapping_neg()),
        8 => t.sort_by_key(|b| b.len()),
        9 => t.sort_by_cached_key(|b| b.to_ascii_lowercase()),
        10 => t.retain(|b| !strip(b).is_empty()),
        11 => {
            if !t.is_empty() {
                t.remove(0);
            }
        }
        12 => {
            t.pop();
        }
        13 => {
            if !t.is_empty() {
                t.rotate_left(1)
            }
        }
        14 => {
            if !t.is_empty() {
                t.rotate_right(1)
            }
        }
        _ => {}
    }
    t.join(delim(d))
}
fn unary(op: u8, k: u8, a: &[u8], x: &Input) -> V {
    match op {
        10 => x
            .files
            .get(String::from_utf8_lossy(a).as_ref())
            .cloned()
            .unwrap_or_default(),
        11 => change(k, a),
        12 => counted(k, a),
        13 => reduce(k, a),
        14 => {
            let t = parts(a, k / 16);
            let i = (k % 16) as usize;
            let j = if i < 12 {
                i
            } else {
                t.len().saturating_sub(16 - i)
            };
            t.get(j).copied().unwrap_or_default().to_vec()
        }
        15 => seq(k, a),
        16 => parts(a, k / 16).join(delim(k % 16)),
        17 => a[..(k as usize).min(a.len())].to_vec(),
        18 => a[a.len().saturating_sub(k as usize)..].to_vec(),
        19 => a[(k as usize).min(a.len())..].to_vec(),
        20 => a[..a.len().saturating_sub(k as usize)].to_vec(),
        21 => vec![x.files.contains_key(String::from_utf8_lossy(a).as_ref()) as u8],
        22 => vec![(a != [1]) as u8],
        23 => a.iter().map(|b| b ^ k).collect(),
        24 => a.iter().map(|b| b.wrapping_add(k)).collect(),
        25 => a
            .iter()
            .map(|&b| {
                if b.is_ascii_alphabetic() {
                    let l = if b < 97 { 65 } else { 97 };
                    l + (b - l + k % 26) % 26
                } else {
                    b
                }
            })
            .collect(),
        26 => format!("{:0w$}", val(a), w = k as usize).into_bytes(),
        27 => vec![(x.argv.iter().any(|v| v.as_bytes() == a)) as u8],
        28 => a.iter().copied().filter(|&b| b != k).collect(),
        29 => number(a.iter().filter(|&&b| b == k).count() as i64),
        30 => vec![val(a) as u8],
        31 => a.iter().copied().take_while(|&b| b != k).collect(),
        32 => a.splitn(2, |&b| b == k).nth(1).unwrap_or_default().to_vec(),
        36 => {
            let mut p = a.split(|&b| b == k).filter(|v| !v.is_empty());
            p.next_back().unwrap_or_default().to_vec()
        }
        35 => {
            if a.is_empty() {
                vec![]
            } else {
                cat(a.to_vec(), &[k])
            }
        }
        _ => vec![],
    }
}
fn binary(op: u8, k: u8, a: &[u8], b: &[u8]) -> V {
    match op {
        64 => cat(a.to_vec(), b),
        65 => number(calc(k, val(a), val(b))),
        66 => vec![lark_predicate(k, a, b) as u8],
        67 => a.repeat(
            (val(b).max(0) as usize)
                .min(CAP / a.len().max(1))
                .min(65536),
        ),
        68 | 69 | 70 => {
            let d = k / 16;
            let rows = parts(a, d);
            let h = k % 16;
            let mut out = vec![];
            for r in rows {
                let yes = lark_predicate(h % 8, r, b);
                if yes == (h < 8) {
                    out.push(r)
                }
            }
            if op == 68 {
                out.join(delim(d))
            } else if op == 69 {
                number(out.len() as i64)
            } else {
                out.first().copied().unwrap_or_default().to_vec()
            }
        }
        71 | 72 => {
            let t = parts(a, k / 16);
            let i = val(b).clamp(0, t.len() as i64) as usize;
            if op == 71 {
                t[..i].join(delim(k % 16))
            } else {
                t[i..].join(delim(k % 16))
            }
        }
        73 | 74 | 75 => {
            let d = delim(k)[0];
            let mut keep = vec![];
            for row in parts(a, 1) {
                let mut it = row.splitn(2, |&z| z == d);
                if it.next() == Some(b) {
                    if op == 73 {
                        return it.next().unwrap_or_default().to_vec();
                    }
                    if op == 74 {
                        return row.to_vec();
                    }
                } else {
                    keep.push(row)
                }
            }
            if op == 75 {
                keep.join(&10)
            } else {
                vec![]
            }
        }
        76 => {
            let n = (val(b) as usize).min(a.len());
            a[..n].to_vec()
        }
        77 => {
            let n = (val(b) as usize).min(a.len());
            a[n..].to_vec()
        }
        78 => parts(a, k).join(if b.len() * (a.len().min(100000) + 1) < CAP {
            b
        } else {
            b""
        }),
        83 => {
            if a.is_empty() {
                b.to_vec()
            } else {
                a.to_vec()
            }
        }
        79 => {
            let t = parts(a, k / 16);
            let i = val(b).wrapping_sub((k % 16) as i64) as usize;
            t.get(i).copied().unwrap_or_default().to_vec()
        }
        _ => vec![],
    }
}
fn lark_execute(p: &[u8], x: &Input, row: &[u8], idx: usize, fuel: &mut usize) -> V {
    if p.is_empty() || *fuel == 0 {
        return vec![];
    }
    *fuel -= 1;
    let op = p[0];
    let k = p.get(1).copied().unwrap_or(0);
    let n = k as usize;
    let mut s = p.get(2..).unwrap_or_default();
    let z = match op {
        0 => p[1..].to_vec(),
        1 => x.stdin.clone(),
        2 => x
            .argv
            .get(n)
            .map(|v| v.as_bytes().to_vec())
            .unwrap_or_default(),
        3 => x
            .argv
            .iter()
            .rev()
            .nth(n)
            .map(|v| v.as_bytes().to_vec())
            .unwrap_or_default(),
        4 => x
            .files
            .keys()
            .nth(n)
            .map(|v| v.as_bytes().to_vec())
            .unwrap_or_default(),
        5 => x.files.values().nth(n).cloned().unwrap_or_default(),
        6 => row.to_vec(),
        7 => number(idx as i64 + n as i64),
        8 => x
            .files
            .keys()
            .map(|v| v.as_bytes())
            .collect::<Vec<_>>()
            .join(delim(k)),
        9 => x
            .argv
            .iter()
            .skip((k / 16) as usize)
            .map(|v| v.as_bytes())
            .collect::<Vec<_>>()
            .join(delim(k % 16)),
        33 => number(x.argv.len() as i64 - n as i64),
        34 => number(x.files.len() as i64),
        10..=63 => unary(op, k, &lark_execute(s, x, row, idx, fuel), x),
        _ => {
            let l = piece(&mut s);
            let a = lark_execute(l, x, row, idx, fuel);
            if op == 84 {
                let mut bins: BTreeMap<V, Vec<&[u8]>> = BTreeMap::new();
                for (i, line) in parts(&a, k).into_iter().enumerate() {
                    if *fuel == 0 {
                        break;
                    }
                    bins.entry(lark_execute(s, x, line, i, fuel))
                        .or_default()
                        .push(line);
                }
                let mut result = vec![];
                for (mut key, items) in bins {
                    if result.len() + key.len() + 30 > CAP {
                        break;
                    }
                    if !result.is_empty() {
                        result.push(10)
                    }
                    key.push(9);
                    key.extend(number(items.len() as i64));
                    key.push(9);
                    result.extend(key);
                    result.extend(items.join(&32))
                }
                result.truncate(CAP);
                result
            } else if op == 85 {
                let mut acc = None;
                let mut result = vec![];
                for (i, line) in parts(&a, k / 16).into_iter().enumerate() {
                    if *fuel == 0 || result.len() + line.len() + 24 > CAP {
                        break;
                    }
                    let b = val(&lark_execute(s, x, line, i, fuel));
                    let t = acc.map_or(b, |v| calc(k % 16, v, b));
                    acc = Some(t);
                    if i > 0 {
                        result.push(10)
                    }
                    result.extend(line);
                    result.push(9);
                    result.extend(number(t));
                }
                result
            } else if op == 86 {
                s = s.get(2..).unwrap_or_default();
                let needle = lark_execute(piece(&mut s), x, row, idx, fuel);
                let sub = lark_execute(s, x, row, idx, fuel);
                let mut r = vec![];
                let mut i = 0;
                while i < a.len() && r.len() < CAP {
                    if !needle.is_empty() && needle.len() <= 1024 && a[i..].starts_with(&needle) {
                        if r.len() + sub.len() > CAP {
                            break;
                        }
                        r.extend(&sub);
                        i += needle.len();
                    } else {
                        r.push(a[i]);
                        i += 1
                    }
                }
                r
            } else if op == 81 {
                let mut out = vec![];
                for (i, line) in parts(&a, k).into_iter().enumerate() {
                    if *fuel == 0 {
                        break;
                    }
                    if lark_execute(s, x, line, i, fuel) == [1] {
                        out.push(line)
                    }
                }
                out.join(delim(k))
            } else if op == 82 {
                let mut out = vec![];
                for (i, line) in parts(&a, k / 16).into_iter().enumerate() {
                    if *fuel == 0 {
                        break;
                    }
                    let key = lark_execute(s, x, line, i, fuel);
                    out.push((key, line));
                }
                out.sort_by(|a, b| {
                    let cmp = if k % 2 == 1 {
                        val(&a.0).cmp(&val(&b.0))
                    } else {
                        a.0.cmp(&b.0)
                    };
                    if k % 16 >= 2 {
                        cmp.reverse()
                    } else {
                        cmp
                    }
                });
                out.into_iter()
                    .map(|(_, v)| v)
                    .collect::<Vec<_>>()
                    .join(delim(k / 16))
            } else if op == 80 {
                let mut r = vec![];
                for (i, line) in parts(&a, k / 16).into_iter().enumerate() {
                    if *fuel == 0 {
                        break;
                    }
                    let t = lark_execute(s, x, line, i, fuel);
                    if r.len() + t.len() + 2 > CAP {
                        break;
                    }
                    if i > 0 {
                        r.extend(delim(k % 16))
                    }
                    r.extend(t)
                }
                r
            } else {
                let b = lark_execute(s, x, row, idx, fuel);
                binary(op, k, &a, &b)
            }
        }
    };
    *fuel = fuel.saturating_sub(z.len() / 16);
    z
}
fn predict(m: &Forest, x: &Input) -> Output {
    let mut fuel = 3000000;
    let mut ev = |p: &[u8]| lark_execute(p, x, &[], 0, &mut fuel);
    let mut out = Output {
        files: x.files.clone(),
        ..Output::default()
    };
    for (g, a) in m {
        if a.len() < 3 || !g.iter().all(|p| ev(p) == [1]) {
            continue;
        }
        out.exit_code = val(&ev(&a[0])) as i32;
        out.stdout = ev(&a[1]);
        out.stderr = ev(&a[2]);
        for pair in a[3..].chunks_exact(2) {
            let path = String::from_utf8_lossy(&ev(&pair[0])).into_owned();
            if pair[1].is_empty() {
                out.files.remove(&path);
            } else if !path.is_empty() {
                out.files.insert(path, ev(&pair[1]));
            }
        }
        break;
    }
    out
}
fn read_act(s: &mut &[u8]) -> Act {
    let mut a = piece(s);
    let mut r = vec![];
    while !a.is_empty() {
        r.push(piece(&mut a).to_vec())
    }
    r
}
fn read_tree(s: &mut &[u8]) -> Forest {
    let mut a = piece(s);
    let mut r = vec![];
    while !a.is_empty() {
        r.push((read_act(&mut a), read_act(&mut a)))
    }
    r
}
fn lark_pack(s: &mut V, v: &[u8]) {
    s.extend((v.len() as u32).to_le_bytes());
    s.extend(v)
}
fn lit(v: &[u8]) -> V {
    let mut p = vec![0];
    p.extend(v);
    p
}
fn one(op: u8, k: u8, p: &[u8]) -> V {
    let mut v = vec![op, k];
    v.extend(p);
    v
}
fn two(op: u8, k: u8, p: &[u8], q: &[u8]) -> V {
    let mut v = vec![op, k];
    lark_pack(&mut v, p);
    v.extend(q);
    v
}
fn plus(p: &[u8], q: &[u8]) -> V {
    if p == [0] {
        q.to_vec()
    } else if q == [0] {
        p.to_vec()
    } else {
        two(64, 0, p, q)
    }
}
fn arithmetic(k: u8, p: &[u8], q: &[u8]) -> V {
    two(65, k, p, q)
}
fn num(i: i64) -> V {
    lit(&number(i))
}
fn lark_hash(a: &[u8]) -> u64 {
    a.iter().fold(1469598103934665603u64, |h, &v| {
        (h ^ v as u64).wrapping_mul(1099511628211)
    })
}
type Sample<'a> = (&'a Input, &'a [u8], usize);
type C = (u32, V, Act);
fn values(p: &[u8], xs: &[Sample]) -> Act {
    let mut fuel = 600000;
    xs.iter()
        .map(|(x, r, i)| lark_execute(p, x, r, *i, &mut fuel))
        .collect()
}
fn same<T: PartialEq>(v: &[T]) -> bool {
    v.windows(2).all(|p| p[0] == p[1])
}
fn weight(v: &[u8]) -> u32 {
    if v.is_empty() {
        return 0;
    }
    46 + v
        .iter()
        .take(300)
        .map(|b| {
            if b.is_ascii_digit() {
                210
            } else if b.is_ascii_alphabetic() {
                103
            } else {
                16
            }
        })
        .sum::<u32>()
}
struct Search<'a> {
    y: &'a [V],
    exact: Option<(u32, V)>,
    edges: Vec<C>,
    seen: BTreeMap<u64, usize>,
    nums: Vec<(u32, V, Vec<i64>)>,
    nseen: BTreeMap<Vec<i64>, usize>,
    want_num: bool,
    limit: usize,
}
impl Search<'_> {
    fn best(&self) -> u32 {
        self.exact.as_ref().map_or(999999, |z| z.0)
    }
    fn save(&mut self, c: u32, p: &[u8]) {
        if c < self.best() {
            self.exact = Some((c, p.to_vec()));
        }
    }
    fn keep(&mut self, c: u32, p: &[u8], v: &[V]) {
        if v == self.y {
            self.save(c, p);
            return;
        }
        if c + 45 >= self.best()
            || self.edges.len() > 800
            || self.limit == 0
            || v.iter().all(V::is_empty)
        {
            return;
        }
        if !v.iter().zip(self.y).all(|(b, t)| has(t, b)) {
            return;
        }
        let h = v
            .iter()
            .fold(0u64, |a, b| a.wrapping_mul(3011) ^ lark_hash(b));
        if let Some(&i) = self.seen.get(&h) {
            if c < self.edges[i].0 {
                self.edges[i] = (c, p.to_vec(), v.to_vec())
            }
            return;
        }
        self.limit = self
            .limit
            .saturating_sub(v.iter().map(V::len).sum::<usize>());
        self.seen.insert(h, self.edges.len());
        self.edges.push((c, p.to_vec(), v.to_vec()));
    }
    fn offer(&mut self, c: u32, p: &[u8], v: &[V]) {
        if c >= self.best() {
            return;
        }
        self.keep(c, p, v);
        if self.want_num && self.nums.len() < 400 && v.iter().all(|a| a.len() <= 22) {
            if let Some(n) = v.iter().map(|a| int(a)).collect::<Option<Vec<_>>>() {
                if n.len() > 1 && same(&n) {
                    return;
                }
                if let Some(&i) = self.nseen.get(&n) {
                    if self.nums[i].0 > c {
                        self.nums[i] = (c, p.to_vec(), n)
                    }
                } else {
                    self.nseen.insert(n.clone(), self.nums.len());
                    self.nums.push((c, p.to_vec(), n))
                }
            }
        }
    }
    fn unary(&mut self, c: u32, op: u8, k: u8, f: &C, xs: &[Sample]) {
        if c + f.0 >= self.best() {
            return;
        }
        let v: Act =
            f.2.iter()
                .zip(xs)
                .map(|(a, s)| unary(op, k, a, s.0))
                .collect();
        self.offer(c + f.0, &one(op, k, &f.1), &v);
    }
    fn binary(&mut self, c: u32, op: u8, k: u8, f: &C, g: &C) {
        if c + f.0 >= self.best() {
            return;
        }
        let v: Act =
            f.2.iter()
                .zip(&g.2)
                .map(|(a, b)| binary(op, k, a, b))
                .collect();
        self.offer(c + f.0, &two(op, k, &f.1, &g.1), &v);
    }
    // The frontier stores one shortest explanation per vector of consumed
    // output lengths. A transition must agree on all examples simultaneously.
    fn cover(&mut self) {
        if self.edges.is_empty() || self.best() < 155 || self.y.iter().any(|v| v.len() > 8192) {
            return;
        }
        self.edges.sort_by_key(|e| e.0);
        self.edges.truncate(260);
        let lens: Vec<usize> = self.y.iter().map(V::len).collect();
        let start = vec![0usize; lens.len()];
        let mut heap = BinaryHeap::new();
        let mut costs = BTreeMap::new();
        heap.push((u32::MAX, start, lit(b""), 0usize));
        let mut steps = 0;
        while let Some((neg, pos, p, depth)) = heap.pop() {
            let base = u32::MAX - neg;
            if base >= self.best() {
                break;
            }
            if pos == lens {
                self.save(base, &p);
                break;
            }
            if depth >= 14 || costs.contains_key(&pos) {
                continue;
            }
            costs.insert(pos.clone(), base);
            steps += 1;
            if steps > 120 || heap.len() > 5000 {
                break;
            }
            let s = &self.y[0][pos[0]..];
            let mut j = 0;
            while j < s.len()
                && self
                    .y
                    .iter()
                    .zip(&pos)
                    .all(|(v, &i)| v.get(i + j) == Some(&s[j]))
            {
                j += 1
            }
            let mut offsets: Vec<usize> = (0..=j.min(60)).collect();
            if j > 60 {
                offsets.push(j)
            }
            for skip in offsets {
                let cost = base + weight(&s[..skip]) + if skip > 0 && depth > 0 { 30 } else { 0 };
                if cost >= self.best() {
                    break;
                }
                let mut pre = None;
                if self.y.iter().zip(&pos).all(|(t, &i)| i + skip == t.len()) {
                    self.save(cost, &plus(&p, &lit(&s[..skip])));
                    break;
                }
                for (w, q, v) in &self.edges {
                    let next = cost + w + if skip + depth > 0 { 30 } else { 0 };
                    if next >= self.best() {
                        break;
                    }
                    if !self
                        .y
                        .iter()
                        .zip(&pos)
                        .zip(v)
                        .all(|((t, &i), b)| t[i + skip..].starts_with(b))
                    {
                        continue;
                    }
                    let at: Vec<usize> =
                        pos.iter().zip(v).map(|(i, b)| i + skip + b.len()).collect();
                    if costs.contains_key(&at) {
                        continue;
                    }
                    let pp = pre.get_or_insert_with(|| plus(&p, &lit(&s[..skip])));
                    heap.push((u32::MAX - next, at, plus(pp, q), depth + 1));
                }
            }
        }
    }
}
// Integer synthesis over observationally distinct columns. Infer constants
// by inverting the desired operation instead of enumerating their values.
fn affine(p: &[u8], m: i64, b: i64) -> V {
    let a = if m == 1 {
        p.to_vec()
    } else {
        arithmetic(2, p, &num(m))
    };
    if b == 0 {
        a
    } else {
        arithmetic(0, &a, &num(b))
    }
}
fn penalty(i: i64) -> u32 {
    if i == 0 {
        0
    } else if i.unsigned_abs() == 1 {
        75
    } else {
        140 + number(i).len() as u32 * 12
    }
}
fn fit_line(x: &[i64], y: &[i64]) -> Option<(i64, i64)> {
    let j = x.iter().position(|v| *v != x[0])?;
    let m = (y[j] as i128 - y[0] as i128) / (x[j] as i128 - x[0] as i128);
    if m == 0 || m.unsigned_abs() > 1000000000 {
        return None;
    }
    let b = y[0] as i128 - m * x[0] as i128;
    if b.unsigned_abs() > 1000000000000
        || !x
            .iter()
            .zip(y)
            .all(|(&v, &t)| m * v as i128 + b == t as i128)
    {
        return None;
    }
    Some((m as i64, b as i64))
}
fn integers(z: &mut Search) {
    let groups: Vec<_> = z.y.iter().map(|v| parts(v, 15)).collect();
    let mut cols = vec![];
    for j in 0..groups.iter().map(Vec::len).min().unwrap_or(0).min(10) {
        if let Some(ns) = groups.iter().map(|r| int(r[j])).collect::<Option<Vec<_>>>() {
            if ns.len() > 1 && same(&ns) {
                continue;
            }
            let pad = groups[0][j].len();
            let width = if pad < 64
                && groups.iter().all(|r| r[j].len() == pad)
                && groups.iter().any(|r| r[j].first() == Some(&48) && pad > 1)
            {
                pad as u8
            } else {
                0
            };
            cols.push((ns, width));
        }
    }
    if cols.is_empty() {
        return;
    }
    let mut ns = z.nums.clone();
    ns.sort_by_key(|r| r.0);
    ns.truncate(40);
    for (goal, width) in cols {
        let mut best = (99999, vec![]);
        for (c, p, x) in &ns {
            if *c >= best.0 {
                continue;
            }
            if goal == *x {
                best = (*c, one(11, 15, p));
                continue;
            }
            if let Some((m, b)) = fit_line(x, &goal) {
                let w = c + penalty(if m == 1 { 0 } else { m }) + penalty(b);
                if w < best.0 {
                    best = (w, affine(p, m, b))
                }
            }
            for k in [3, 4, 11] {
                for m in 2..=32 {
                    if c + 180 < best.0 && x.iter().zip(&goal).all(|(&v, &y)| calc(k, v, m) == y) {
                        best = (c + 180, arithmetic(k, p, &num(m)));
                        break;
                    }
                }
            }
            for (d, q, y) in &ns {
                let base = c + d.saturating_sub(30) + 78;
                if base >= best.0 {
                    break;
                }
                for k in 0..=12 {
                    if [0, 2, 5, 6, 7, 8, 9, 12].contains(&k) && d < c {
                        continue;
                    }
                    let cost = base
                        + if k <= 2 {
                            0
                        } else if k < 7 {
                            23
                        } else {
                            70
                        };
                    if cost >= best.0 {
                        continue;
                    }
                    let v = calc(k, x[0], y[0]);
                    if v == goal[0] && (1..goal.len()).all(|i| calc(k, x[i], y[i]) == goal[i]) {
                        best = (cost, arithmetic(k, p, q));
                        continue;
                    }
                    if k <= 2 && goal.len() >= 3 && cost + 75 < best.0 {
                        let b = goal[0].wrapping_sub(v);
                        if (1..goal.len()).all(|i| calc(k, x[i], y[i]).wrapping_add(b) == goal[i])
                            && cost + penalty(b) < best.0
                        {
                            best = (cost + penalty(b), affine(&arithmetic(k, p, q), 1, b))
                        }
                        if k == 2 && goal.len() >= 4 {
                            let vs: Vec<_> =
                                x.iter().zip(y).map(|(&a, &b)| calc(k, a, b)).collect();
                            if let Some((m, b)) = fit_line(&vs, &goal) {
                                let w = cost + penalty(m) + penalty(b);
                                if w < best.0 {
                                    best = (w, affine(&arithmetic(k, p, q), m, b))
                                }
                            }
                        }
                    }
                }
                if goal.len() >= 3 && base + 75 < best.0 && x != y {
                    for &scale in &[1i64, -1, 2, -2, 3, 4, 5, 10] {
                        let res: Vec<_> = goal
                            .iter()
                            .zip(y)
                            .map(|(&t, &v)| t.wrapping_sub(v.wrapping_mul(scale)))
                            .collect();
                        if let Some((m, b)) = fit_line(x, &res) {
                            let w = base
                                + if m == 1 { 0 } else { penalty(m) }
                                + if scale.unsigned_abs() == 1 {
                                    0
                                } else {
                                    penalty(scale)
                                }
                                + penalty(b);
                            if w < best.0 {
                                best = (
                                    w,
                                    affine(
                                        &arithmetic(
                                            if scale < 0 { 1 } else { 0 },
                                            &affine(p, m, 0),
                                            &affine(q, scale.wrapping_abs(), 0),
                                        ),
                                        1,
                                        b,
                                    ),
                                )
                            }
                        }
                    }
                }
            }
        }
        compose_int(&ns, &goal, &mut best);
        if best.0 < 99999 {
            let mut p = best.1;
            let mut vs: Act = goal.iter().map(|&v| number(v)).collect();
            if width > 0 {
                p = one(26, width, &p);
                vs = vs.iter().map(|a| change_width(width, a)).collect()
            }
            z.keep(best.0, &p, &vs);
        }
    }
}
fn change_width(w: u8, v: &[u8]) -> V {
    format!("{:0width$}", val(v), width = w as usize).into_bytes()
}
fn roots(xs: &[Sample], inner: bool) -> Vec<C> {
    let mut r = vec![];
    let mut add = |cost, p: V| {
        let v = values(&p, xs);
        if v.iter().any(|b| !b.is_empty()) {
            r.push((cost, p, v))
        }
    };
    let extra = if inner { 108 } else { 0 };
    if inner {
        add(30, vec![6, 0]);
        add(85, vec![7, 1]);
        add(106, vec![7, 0]);
    }
    let argc = xs.iter().map(|t| t.0.argv.len()).max().unwrap_or(0).min(17);
    let nf = xs.iter().map(|t| t.0.files.len()).max().unwrap_or(0).min(6);
    if !inner {
        add(40, vec![1, 0])
    }
    for i in 1..argc {
        add(extra + 50, vec![2, i as u8]);
        if !inner && nf > 0 {
            add(62, one(10, 0, &[2, i as u8]));
        }
    }
    if !inner {
        if argc > 1 {
            add(65, vec![3, 0]);
        }
        for i in 0..nf {
            add(75 + i as u32, vec![5, i as u8]);
            add(78 + i as u32, vec![4, i as u8]);
        }
        if nf > 0 {
            for k in xs
                .iter()
                .flat_map(|e| e.0.files.keys())
                .collect::<BTreeSet<_>>()
                .iter()
                .take(5)
            {
                if xs.iter().filter(|s| s.0.files.contains_key(*k)).count() * 2 >= xs.len() {
                    add(71, one(10, 0, &lit(k.as_bytes())))
                }
            }
            for k in [1, 0, 2, 14] {
                add(95, vec![8, k])
            }
        }
        for i in 1..argc.min(5) {
            if argc <= i + 1 {
                break;
            }
            for k in [0, 1, 2, 3, 5, 10, 13, 14] {
                add(71 + k as u32, vec![9, i as u8 * 16 + k])
            }
        }
        add(125, vec![2, 0]);
        add(124, vec![33, 1]);
        add(150, vec![33, 0]);
        add(117, vec![34, 0]);
    }
    r.sort_by_key(|r| r.0);
    r
}
fn useful(v: &[V], d: u8) -> bool {
    if d == 0 {
        return v.iter().any(|a| a.iter().any(|&b| blank(b)));
    }
    if d >= 13 {
        return true;
    }
    v.iter().any(|a| a.contains(&delim(d)[0]))
}
fn project(xs: &[Sample], f: &C, fields: &mut Vec<C>, z: &mut Search) {
    if f.2.iter().map(V::len).sum::<usize>() > 64000 {
        return;
    }
    for d in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 15, 13] {
        if !useful(&f.2, d) || d == 15 && !z.want_num {
            continue;
        }
        let lists: Vec<_> = f.2.iter().map(|v| parts(v, d)).collect();
        let len = lists.iter().map(Vec::len).max().unwrap_or(0);
        if len < 2 && d != 15 && d != 1 {
            continue;
        }
        for i in 0..=15 {
            if i >= len.min(10) && i < 14
                || i >= 14 && same(&lists.iter().map(Vec::len).collect::<Vec<_>>()) && len <= 10
            {
                continue;
            }
            let col: Act = lists
                .iter()
                .map(|a| {
                    a.get(if i >= 14 {
                        a.len().saturating_sub(16 - i)
                    } else {
                        i
                    })
                    .copied()
                    .unwrap_or_default()
                    .to_vec()
                })
                .collect();
            if col.iter().all(V::is_empty) {
                continue;
            }
            let w =
                f.0 + if d == 13 {
                    124
                } else if d == 15 {
                    114
                } else {
                    78
                } + if i >= 14 { 4 } else { 0 };
            let p = one(14, d * 16 + i as u8, &f.1);
            z.offer(w, &p, &col);
            if fields.len() < 60 && (d < 13 || d == 15) && !fields.iter().any(|t| t.2 == col) {
                fields.push((w, p, col))
            }
        }
    }
}
fn transform(z: &mut Search, f: &C, xs: &[Sample], deep: bool) {
    if f.0 + 44 >= z.best() {
        return;
    }
    let size = f.2.iter().map(V::len).sum::<usize>();
    if size > 128000 {
        return;
    }
    for k in 0..=if deep { 28 } else { 15 } {
        if !z.want_num && (13..=15).contains(&k) {
            continue;
        }
        z.unary(
            match k {
                0 | 4 => 40,
                1 | 2 | 3 => 55,
                5..=12 => 97,
                _ => 129,
            },
            11,
            k,
            f,
            xs,
        );
    }
    if z.want_num {
        for k in [16, 0, 1, 17, 18, 19, 20, 21, 22, 23, 24, 2, 3, 4, 5] {
            if !deep && k != 16 && k != 0 {
                continue;
            }
            if (2..=5).contains(&k) && !useful(&f.2, k) {
                continue;
            }
            z.unary(
                if k == 16 {
                    53
                } else if k <= 1 || k == 17 {
                    70
                } else {
                    126
                },
                12,
                k,
                f,
                xs,
            );
        }
        if deep && f.2.iter().any(|b| b.iter().any(u8::is_ascii_digit)) {
            for k in 0..=9 {
                z.unary(if k == 0 { 69 } else { 115 }, 13, k, f, xs)
            }
        }
    }
    if !deep || size > 24000 {
        return;
    }
    for d in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 15] {
        if !useful(&f.2, d) {
            continue;
        }
        if d < 13 {
            for k in 0..16 {
                z.unary(97 + if k >= 6 { 18 } else { 0 }, 15, d * 16 + k, f, xs);
            }
        }
        for j in 0..=14 {
            if j != 13 && !z.y.iter().any(|v| has(v, delim(j))) {
                continue;
            }
            z.unary(94, 16, d * 16 + j, f, xs);
        }
    }
    if let Some((a, b)) =
        f.2.iter()
            .zip(z.y)
            .find(|(a, b)| !a.is_empty() && !b.is_empty())
    {
        if a.len() == b.len() {
            for (op, k) in [
                (23, a[0] ^ b[0]),
                (24, b[0].wrapping_sub(a[0])),
                (25, (b[0] as u16 + 260 - a[0] as u16) as u8 % 26),
            ] {
                z.unary(152, op, k, f, xs)
            }
        }
        if b.len() < a.len() {
            for n in [b.len(), a.len() - b.len()] {
                if n < 256 {
                    for op in 17..=20 {
                        z.unary(158, op, n as u8, f, xs)
                    }
                }
            }
        }
    }
    let set: BTreeSet<u8> = f.2[0]
        .iter()
        .copied()
        .filter(|&b| !b.is_ascii_alphanumeric())
        .take(96)
        .collect();
    for k in set {
        for op in [28, 29, 31, 32] {
            z.unary(149, op, k, f, xs)
        }
    }
}
fn interactions(z: &mut Search, rs: &[C], xs: &[Sample]) {
    for f in rs.iter().filter(|t| matches!(t.1[0], 1 | 2 | 5 | 10 | 6)) {
        if f.2.iter().map(V::len).sum::<usize>() > 24000 {
            continue;
        }
        for g in rs.iter().filter(|t| t.1[0] == 2 && t.1[1] != 0).take(6) {
            if f.1 == g.1 {
                continue;
            }
            if g.2.iter().all(|v| int(v).is_some()) {
                if g.2.iter().all(|v| {
                    val(v) >= 0 && val(v) <= 2048 && val(v) as usize * f.2[0].len() < 48000
                }) {
                    z.binary(135, 67, 0, f, g)
                }
                for op in [76, 77] {
                    z.binary(122, op, 0, f, g)
                }
                for d in [0, 1, 2, 3, 4, 5] {
                    if !useful(&f.2, d) {
                        continue;
                    }
                    for op in [71, 72] {
                        z.binary(132, op, d * 16 + d, f, g)
                    }
                    for j in 0..2 {
                        z.binary(145, 79, d * 16 + j, f, g)
                    }
                }
            }
            for d in [0, 1, 2, 3, 4, 5, 8] {
                if !useful(&f.2, d) {
                    continue;
                }
                if g.2.iter().all(|v| v.len() < 30) {
                    z.binary(130, 78, d, f, g)
                }
                if d != 1 {
                    for op in 73..=75 {
                        let w = f.0 + 117;
                        let p = two(op, d, &f.1, &g.1);
                        let v = values(&p, xs);
                        z.offer(w, &p, &v);
                        if op == 73 && v.iter().any(|b| !b.is_empty()) {
                            if let Some(i) = v.iter().position(V::is_empty) {
                                if z.y[i].len() < 60 {
                                    let q = two(83, 0, &p, &lit(&z.y[i]));
                                    z.offer(w + 100, &q, &values(&q, xs))
                                }
                            }
                            transform(z, &(w, p, v), xs, false)
                        }
                    }
                }
                if d <= 2 {
                    for k in [0, 1, 2, 3, 4, 5, 8, 9, 10, 11] {
                        for op in 68..=70 {
                            z.binary(125 + (k % 8) as u32 * 6, op, d * 16 + k, f, g)
                        }
                    }
                }
            }
        }
    }
}
fn maps(z: &mut Search, rs: &[C], xs: &[Sample], quota: &mut usize) {
    if z.best() < 180 || z.y.iter().map(V::len).sum::<usize>() > 32000 {
        return;
    }
    let mut attempts = 0;
    for f in rs
        .iter()
        .filter(|r| matches!(r.1[0], 1 | 2 | 10 | 5 | 9 | 71 | 72 | 82 | 84 | 85))
    {
        if f.2.iter().map(V::len).sum::<usize>() > 18000 {
            continue;
        }
        for d in [1, 0, 2, 3, 5, 9, 4, 13] {
            if !useful(&f.2, d) {
                continue;
            }
            let lists: Vec<_> = f.2.iter().map(|v| parts(v, d)).collect();
            if lists.iter().map(Vec::len).max().unwrap_or(0) < 2 {
                continue;
            }
            let mut distinct = BTreeSet::new();
            for j in [1, 0, 2, 3, 5, 9, 4, 14, 13] {
                if !distinct.insert(delim(j)) || d == 13 && j == 13 {
                    continue;
                }
                let suffix = z.y.iter().all(|v| v.ends_with(b"\n"));
                let sep = delim(j);
                let targets: Vec<_> =
                    z.y.iter()
                        .map(|t| {
                            let v = if suffix { chop(t) } else { t };
                            if j == 1 && !v.is_empty() {
                                v.split(|&b| b == 10).collect()
                            } else {
                                parts(v, j)
                            }
                        })
                        .collect();
                if !lists.iter().zip(&targets).all(|(l, t)| l.len() == t.len()) {
                    continue;
                }
                if j == 0 && !targets.iter().zip(z.y).all(|(t, y)| t.join(sep) == chop(y)) {
                    continue;
                }
                if attempts >= 5 || *quota == 0 {
                    return;
                }
                attempts += 1;
                let mut sub = vec![];
                let mut res = vec![];
                for i in 0..lists.len() {
                    for (h, &row) in lists[i].iter().enumerate().take(1 + 18 / xs.len()) {
                        sub.push((xs[i].0, row, h));
                        res.push(targets[i][h].to_vec());
                    }
                }
                if let Some((c, q)) = fit(&sub, &res, &[], true, quota) {
                    let mut p = two(80, d * 16 + j, &f.1, &q);
                    if suffix {
                        p = plus(&p, &lit(b"\n"))
                    }
                    if values(&p, xs) == z.y {
                        z.save(f.0 + 98 + c + if suffix { 20 } else { 0 }, &p)
                    }
                }
            }
        }
    }
}
fn fit(xs: &[Sample], y: &[V], hints: &[V], inner: bool, quota: &mut usize) -> Option<(u32, V)> {
    if y.iter().all(V::is_empty) {
        return Some((0, lit(b"")));
    }
    if y.iter().map(V::len).sum::<usize>() > 400000 {
        return None;
    }
    let constant = same(y);
    let mut z = Search {
        y,
        exact: None,
        edges: vec![],
        seen: BTreeMap::new(),
        nums: vec![],
        nseen: BTreeMap::new(),
        want_num: y.iter().any(|v| v.iter().any(u8::is_ascii_digit)),
        limit: 400000,
    };
    if constant && y[0].len() < 80000 {
        z.save(
            if y.len() > 1 {
                if inner {
                    95
                } else {
                    36
                }
            } else {
                weight(&y[0])
            },
            &lit(&y[0]),
        );
    }
    for (i, p) in hints.iter().enumerate() {
        if !p.is_empty() && values(p, xs) == y {
            z.save(
                if i == 0 {
                    25
                } else if p[0] == 0 {
                    105
                } else {
                    67
                },
                p,
            );
        }
    }
    if z.best() < 30 || *quota == 0 {
        return z.exact;
    }
    *quota -= 1;
    let rs = roots(xs, inner);
    for (c, p, v) in &rs {
        z.offer(*c, p, v)
    }
    if z.best() <= 75 {
        return z.exact;
    }
    let data_size: usize = rs.iter().flat_map(|f| &f.2).map(V::len).sum();
    if data_size > 260000 {
        for f in &rs {
            if f.2.iter().map(V::len).sum::<usize>() > 1600000 {
                continue;
            }
            for h in [0, 1, 2, 3, 4] {
                z.unary(76, 11, h, f, xs)
            }
            z.unary(60, 12, 16, f, xs);
        }
        z.cover();
        return z.exact;
    }
    *quota = quota.saturating_sub(data_size / 6000);
    let mut fields = vec![];
    for f in &rs {
        if f.0 >= z.best() {
            continue;
        }
        if matches!(f.1[0], 1 | 6 | 10 | 5 | 2 | 4 | 9) {
            if f.1 == [2, 0] || f.1[0] == 9 && f.1[1] % 16 != 0 {
                continue;
            }
            let deep = !inner || f.1[0] == 6;
            transform(&mut z, f, xs, deep);
            if deep && f.1[0] != 9 {
                project(xs, f, &mut fields, &mut z)
            }
        }
    }
    for f in &fields {
        transform(&mut z, f, xs, false)
    }
    if z.best() > 145 && !inner {
        interactions(&mut z, &rs, xs);
        updates(&mut z, &rs, xs, quota)
    }
    if z.want_num && z.best() > 110 {
        integers(&mut z)
    }
    if !inner {
        text_depth(&mut z, &rs, xs)
    }
    z.cover();
    if !inner && z.best() > 205 {
        maps(&mut z, &rs, xs, quota);
        align(&mut z, &rs, xs, quota);
        explore(&mut z, xs, &rs, quota)
    }
    z.exact
}
// A bounded second pass for arithmetic with three operands, offsets and
// cyclic counters. Keep only solutions that explain the whole column.
fn compose_int(ns: &[(u32, V, Vec<i64>)], goal: &[i64], best: &mut (u32, V)) {
    if goal.len() < 3 || best.0 < 235 {
        return;
    }
    let period = |c: u32, p: &[u8], v: &[i64], best: &mut (u32, V)| {
        if goal.len() < 4 || c + 160 >= best.0 || goal.iter().any(|&x| !(0..1024).contains(&x)) {
            return;
        }
        let low = 1 + goal.iter().copied().max().unwrap_or(0);
        for m in (low.max(2)..=128).chain([256, 512, 1000, 1024]) {
            let bias = goal[0].wrapping_sub(v[0]).rem_euclid(m);
            let b = if bias > m / 2 { bias - m } else { bias };
            if !goal
                .iter()
                .zip(v)
                .all(|(&y, &x)| x.wrapping_add(b).rem_euclid(m) == y)
            {
                continue;
            }
            let w = c + 160 + penalty(b);
            if w < best.0 {
                *best = (w, arithmetic(11, &affine(p, 1, b), &num(m)))
            }
        }
    };
    for (i, (a, p, u)) in ns.iter().take(14).enumerate() {
        period(*a, p, u, best);
        for (j, (b, q, v)) in ns.iter().take(14).enumerate() {
            let w = a + b + 45;
            if w + 60 >= best.0 {
                continue;
            }
            for k in [0, 1, 2, 3, 4, 5, 6, 7] {
                if i > j && [0, 2, 5, 6, 7].contains(&k) {
                    continue;
                }
                let vs: Vec<_> = u.iter().zip(v).map(|(&x, &y)| calc(k, x, y)).collect();
                let e = arithmetic(k, p, q);
                if i < 5 && j < 5 && k <= 2 {
                    period(w, &e, &vs, best)
                }
                if k >= 3 {
                    if let Some((m, b)) = fit_line(&vs, goal) {
                        let cost = w + penalty(if m == 1 { 0 } else { m }) + penalty(b) + 22;
                        if cost < best.0 {
                            *best = (cost, affine(&e, m, b))
                        }
                    }
                }
                for (d, r, t) in ns.iter().take(12) {
                    let cost = w + d + 52 + if k > 2 { 30 } else { 0 };
                    if cost >= best.0 {
                        break;
                    }
                    for h in 0..=6 {
                        if (0..goal.len()).all(|g| calc(h, vs[g], t[g]) == goal[g]) {
                            *best = (cost, arithmetic(h, &e, r));
                            break;
                        }
                    }
                }
            }
        }
    }
}
// Learn list wiring from the output. Test a proposed order, projection and
// separator together against all rows, including rows omitted by a filter.
fn stitch(z: &mut Search, xs: &[Sample], f: &C, d: u8) {
    if z.best() < 200 {
        return;
    }
    let Some((idx, _)) = f.2.iter().enumerate().max_by_key(|(_, v)| v.len()) else {
        return;
    };
    let y = &z.y[idx];
    let base = parts(&f.2[idx], d);
    if base.len() < 2 || base.len() > 160 || base.iter().any(|b| b.is_empty()) {
        return;
    }
    for k in [15, 0, 1, 2, 3, 5, 6, 7, 8, 9] {
        let (src, s) = if k == 15 {
            (f.1.clone(), f.2[idx].clone())
        } else {
            (one(15, d * 16 + k, &f.1), seq(d * 16 + k, &f.2[idx]))
        };
        let rows = parts(&s, d);
        if rows.len() < 2 {
            continue;
        }
        for trans in [255, 0, 1, 2, 3, 9] {
            let w = f.0 + 91 + if k == 15 { 0 } else { 75 } + if trans == 255 { 0 } else { 63 };
            if w >= z.best() {
                continue;
            }
            let data: Act = rows
                .iter()
                .map(|r| {
                    if trans == 255 {
                        r.to_vec()
                    } else {
                        change(trans, r)
                    }
                })
                .collect();
            let a = &data[0];
            let len: usize = data.iter().map(V::len).sum();
            if len > y.len() || a.is_empty() {
                continue;
            }
            let Some(start) = y.windows(a.len()).take(36).position(|v| v == a) else {
                continue;
            };
            if start + len > y.len() {
                continue;
            }
            let mut q = src.clone();
            if trans != 255 {
                q = two(80, d * 16 + d, &q, &one(11, trans, &[6, 0]))
            }
            for m in 0..=((y.len() - len - start) / (data.len() - 1)).min(28) {
                let end = start + len + (data.len() - 1) * m;
                if y.len() - end > 36 {
                    continue;
                }
                let sep = &y[start + a.len()..start + a.len() + m];
                if data.join(sep) != y[start..end] {
                    continue;
                }
                let cost =
                    w + if delim(d) == sep {
                        0
                    } else {
                        20 + sep.len() as u32 * 5
                    } + if start == 0 { 0 } else { weight(&y[..start]) }
                        + if end == y.len() { 0 } else { weight(&y[end..]) };
                if cost >= z.best() {
                    continue;
                }
                let joined = if delim(d) == sep {
                    q.clone()
                } else {
                    two(78, d, &q, &lit(sep))
                };
                let p = plus(&plus(&lit(&y[..start]), &joined), &lit(&y[end..]));
                if values(&p, xs) == z.y {
                    z.save(cost, &p)
                }
            }
        }
    }
}
fn column_keys(rows: &[&[u8]]) -> Act {
    let mut r = vec![vec![6, 0]];
    for d in [0, 2, 3, 4, 5, 8, 9, 15] {
        let n = rows
            .iter()
            .take(5)
            .map(|v| parts(v, d).len())
            .max()
            .unwrap_or(0);
        if n >= 2 || n == 1 && d == 15 {
            for i in 0..n.min(5) {
                r.push(one(14, d * 16 + i as u8, &[6, 0]))
            }
        }
    }
    r
}
fn row_score(a: &[u8], b: &[u8]) -> i32 {
    if a == b {
        return 1000;
    }
    if a.eq_ignore_ascii_case(b) {
        return 850;
    }
    if b.len() >= 2 && has(a, b) {
        return 600;
    }
    if a.len() >= 2 && has(b, a) {
        return 570;
    }
    let la = a.to_ascii_lowercase();
    let lb = b.to_ascii_lowercase();
    lb.split(|c| !c.is_ascii_alphanumeric())
        .filter(|t| !t.is_empty() && has(&la, t))
        .map(|t| 2 + t.len().min(30) as i32)
        .sum()
}
fn wiring(
    xs: &[Sample],
    f: &C,
    d: u8,
    lists: &[Vec<&[u8]>],
    targets: &[Vec<&[u8]>],
) -> Option<(u32, V)> {
    let mut chosen = vec![];
    let mut selected = vec![];
    let mut local = vec![];
    let mut ordered = true;
    let mut filtered = false;
    for (i, (a, b)) in lists.iter().zip(targets).enumerate() {
        if a.len() < b.len() || a.len() > 80 {
            return None;
        }
        let mut ids = vec![];
        let mut keep = vec![false; a.len()];
        for (pos, t) in b.iter().enumerate() {
            let (value, j) = a
                .iter()
                .enumerate()
                .filter(|(j, _)| !keep[*j])
                .map(|(j, r)| {
                    (
                        row_score(r, t) * 1000
                            - if j < pos || j > pos + a.len() - b.len() {
                                500
                            } else {
                                0
                            }
                            - (j.abs_diff(pos) as i32),
                        j,
                    )
                })
                .max()?;
            if value <= 0 {
                return None;
            }
            ids.push(j);
            keep[j] = true
        }
        ordered &= ids.windows(2).all(|p| p[0] < p[1]);
        if a.len() > b.len() {
            filtered = true
        }
        for (j, r) in a.iter().enumerate() {
            local.push((xs[i].0, *r, j))
        }
        chosen.push(ids);
        selected.extend(keep)
    }
    if !filtered && ordered || local.len() > 280 {
        return None;
    }
    let keys = column_keys(&local.iter().map(|s| s.1).collect::<Vec<_>>());
    let mut cost = 0;
    let mut src = f.1.clone();
    if filtered {
        let mut options = vec![];
        for j in 1..xs[0].0.argv.len().min(6) {
            options.push(vec![2, j as u8])
        }
        options.extend([num(0), lit(b"")]);
        let mut answer = None;
        let mut trials = 0;
        for key in &keys {
            let mut opts = options.clone();
            let column = values(key, &local);
            if key[0] != 6 {
                for b in column.iter().take(10) {
                    if !b.is_empty() && b.len() < 18 {
                        opts.push(lit(b))
                    }
                }
            }
            for arg in &opts {
                let ys = values(arg, &local);
                for kind in [0, 2, 3, 1, 4, 5, 9] {
                    trials += 1;
                    if trials > 1500 {
                        break;
                    }
                    for polarity in [true, false] {
                        if !(0..local.len()).all(|j| {
                            lark_predicate(kind, &column[j], &ys[j]) == (selected[j] == polarity)
                        }) {
                            continue;
                        }
                        let mut pred = two(66, kind, key, arg);
                        if !polarity {
                            pred = one(22, 0, &pred)
                        }
                        let weight = if arg[0] == 0 { 195 } else { 92 }
                            + if key[0] == 6 { 0 } else { 35 }
                            + if kind <= 3 { kind as u32 * 4 } else { 17 };
                        if answer.as_ref().is_none_or(|(w, _)| weight < *w) {
                            answer = Some((weight, pred))
                        }
                    }
                }
            }
        }
        let (w, pred) = answer?;
        src = two(81, d, &src, &pred);
        cost += w;
    }
    let want: Act = lists
        .iter()
        .zip(&chosen)
        .map(|(a, ids)| ids.iter().map(|&i| a[i]).collect::<Vec<_>>().join(delim(d)))
        .collect();
    if !ordered {
        for key in &keys {
            for k in 0..4 {
                let p = two(82, d * 16 + k, &src, key);
                if values(&p, xs) == want {
                    return Some((cost + 93 + if key[0] == 6 { 0 } else { 52 }, p));
                }
            }
        }
        return None;
    }
    if values(&src, xs) == want {
        Some((cost, src))
    } else {
        None
    }
}
fn align(z: &mut Search, rs: &[C], xs: &[Sample], quota: &mut usize) {
    if z.best() < 204 || z.y.iter().map(V::len).sum::<usize>() > 8000 {
        return;
    }
    let mut attempts = 0;
    for f in rs
        .iter()
        .filter(|f| {
            matches!(f.1[0], 1 | 2 | 10 | 5 | 9)
                && f.1 != [2, 0]
                && (f.1[0] != 9 || f.1[1] % 16 == 0)
        })
        .take(9)
    {
        if f.2.iter().map(V::len).sum::<usize>() > 14000 {
            continue;
        }
        for d in [1, 0, 2, 3, 4, 5, 7, 8, 9, 10, 11, 12] {
            if !useful(&f.2, d) {
                continue;
            }
            let lists: Vec<_> = f.2.iter().map(|v| parts(v, d)).collect();
            if lists.iter().map(Vec::len).max().unwrap_or(0) < 2 {
                continue;
            }
            stitch(z, xs, f, d);
            if d > 5 || z.best() < 245 {
                continue;
            }
            for j in [1, 0, 2, 3, 4, 5, 9] {
                let suffix = z.y.iter().all(|v| v.is_empty() || v.ends_with(b"\n"));
                let targets: Vec<_> =
                    z.y.iter()
                        .map(|y| parts(if suffix { chop(y) } else { y }, j))
                        .collect();
                if j != 1 && !targets.iter().any(|a| a.len() >= 2) {
                    continue;
                }
                if attempts >= 12 || *quota == 0 {
                    return;
                }
                if !lists
                    .iter()
                    .zip(&targets)
                    .all(|(a, b)| a.len() >= b.len() && a.len() < 81)
                {
                    continue;
                }
                attempts += 1;
                let Some((w, p)) = wiring(xs, f, d, &lists, &targets) else {
                    continue;
                };
                let ordered = values(&p, xs);
                let mut sub = vec![];
                let mut res = vec![];
                for i in 0..ordered.len() {
                    for (h, (&r, &v)) in parts(&ordered[i], d)
                        .iter()
                        .zip(&targets[i])
                        .enumerate()
                        .take(1 + 20 / xs.len())
                    {
                        sub.push((xs[i].0, r, h));
                        res.push(v.to_vec());
                    }
                }
                if sub.is_empty() {
                    continue;
                }
                if let Some((c, q)) = fit(&sub, &res, &[], true, quota) {
                    let mut program = two(80, d * 16 + j, &p, &q);
                    if suffix {
                        program = one(35, 10, &program)
                    }
                    if values(&program, xs) == z.y {
                        z.save(f.0 + w + c + 65, &program)
                    }
                }
            }
        }
    }
}
// Look for a common retained subsequence and synthesize only the new
// row. Check composition and ordering by executing the entire update.
fn updates(z: &mut Search, rs: &[C], xs: &[Sample], quota: &mut usize) {
    if z.y.iter().map(V::len).sum::<usize>() > 12000 || z.best() < 240 {
        return;
    }
    let mut tries = 0;
    for f in rs.iter().filter(|t| matches!(t.1[0], 5 | 10)).take(7) {
        if f.2.iter().map(V::len).sum::<usize>() > 16000 {
            continue;
        }
        if z.want_num
            && f.2.iter().any(V::is_empty)
            && f.2.iter().all(|v| v.is_empty() || int(v).is_some())
        {
            for g in rs
                .iter()
                .filter(|t| matches!(t.1[0], 1 | 2) && t.2.iter().all(|v| int(v).is_some()))
            {
                for k in [5, 6] {
                    let p = arithmetic(k, &two(83, 0, &f.1, &g.1), &g.1);
                    z.offer(f.0 + 105, &p, &values(&p, xs))
                }
            }
        }
        if !z.y.iter().any(|v| parts(v, 1).len() >= 2) {
            continue;
        }
        for g in rs.iter().filter(|t| t.1[0] == 2 && t.1[1] > 0).take(5) {
            for d in [8, 4, 3, 2, 5, 0] {
                if !useful(z.y, d) {
                    continue;
                }
                let mut fresh = vec![];
                for (y, key) in z.y.iter().zip(&g.2) {
                    let mut rows = parts(y, 1)
                        .into_iter()
                        .filter(|r| r.split(|&b| b == delim(d)[0]).next() == Some(key));
                    if let Some(row) = rows.next() {
                        if rows.next().is_none() {
                            fresh.push(row.to_vec())
                        }
                    }
                }
                if fresh.len() != xs.len() {
                    continue;
                }
                tries += 1;
                if tries > 5 {
                    return;
                }
                let Some((w, row)) = fit(xs, &fresh, &[], false, quota) else {
                    continue;
                };
                let rest = two(75, d, &f.1, &g.1);
                let mut options = vec![plus(&one(35, 10, &rest), &row)];
                options.push(one(15, 17, &options[0]));
                options.push(one(11, 4, &plus(&plus(&row, &lit(b"\n")), &rest)));
                for mut p in options {
                    if z.y.iter().all(|v| v.ends_with(b"\n")) {
                        p = plus(&p, &lit(b"\n"))
                    }
                    if values(&p, xs) == z.y {
                        z.save(f.0 + w + 170, &p)
                    }
                }
            }
        }
    }
}
// Second pass over derived columns. Use cardinalities and content overlap
// to select promising intermediate tables before calling row synthesis.
fn explore(z: &mut Search, xs: &[Sample], rs: &[C], quota: &mut usize) {
    if *quota == 0 || z.best() < 260 || z.y.iter().map(V::len).sum::<usize>() > 6000 {
        return;
    }
    let mut jobs = vec![];
    let mut visited = BTreeSet::new();
    let out: Vec<_> = z.y.iter().map(|v| parts(v, 1)).collect();
    let multi = out.iter().any(|v| v.len() > 1);
    let mut room = 200;
    for f in rs
        .iter()
        .filter(|v| matches!(v.1[0], 1 | 5 | 10 | 2) && v.1 != [2, 0])
        .take(7)
    {
        if f.2.iter().map(V::len).sum::<usize>() > 6000 || room == 0 {
            continue;
        }
        let mut opts = vec![];
        for d in [1, 0, 2, 5, 9, 3] {
            if !useful(&f.2, d) {
                continue;
            }
            let lists: Vec<_> = f.2.iter().map(|v| parts(v, d)).collect();
            if lists.iter().map(Vec::len).max().unwrap_or(0) < 2
                || lists.iter().any(|a| a.len() > 150)
            {
                continue;
            }
            for arg in rs
                .iter()
                .filter(|a| a.1[0] == 2 && a.1[1] != 0 && a.2.iter().all(|v| int(v).is_some()))
                .take(3)
            {
                for op in [71, 72] {
                    opts.push((126, d, two(op, d * 16 + d, &f.1, &arg.1)))
                }
            }
            let sample: Vec<_> = lists.iter().flatten().copied().take(7).collect();
            let keys = column_keys(&sample);
            for key in keys.iter().take(8) {
                if multi && z.want_num && lists.iter().zip(&out).any(|(a, b)| a.len() > b.len()) {
                    opts.push((146, 1, two(84, d, &f.1, key)));
                }
                if key[0] == 6 && d != 1 {
                    continue;
                }
                let numeric = sample.iter().any(|v| v.iter().any(u8::is_ascii_digit));
                if numeric && key[0] == 6 {
                    continue;
                }
                if numeric
                    && z.want_num
                    && multi
                    && lists.iter().zip(&out).all(|(a, b)| a.len() == b.len())
                {
                    for op in [0, 2, 5, 6] {
                        opts.push((144, 1, two(85, d * 16 + op, &f.1, key)))
                    }
                }
                for k in 0..4 {
                    if k % 2 == 0 || numeric {
                        opts.push((133, d, two(82, d * 16 + k, &f.1, key)))
                    }
                }
            }
        }
        for (w, d, p) in opts {
            if room == 0 {
                break;
            }
            room -= 1;
            let v = values(&p, xs);
            if v == f.2
                || v.iter().all(V::is_empty)
                || !visited.insert(v.iter().fold(0u64, |h, a| h.wrapping_mul(7) ^ lark_hash(a)))
            {
                continue;
            }
            let rows: Vec<_> = v.iter().map(|a| parts(a, d)).collect();
            let weight = f.0 + w;
            if !multi {
                if rows.iter().any(|r| r.is_empty()) {
                    continue;
                }
                for index in [0, 15] {
                    let expr = one(14, d * 16 + index, &p);
                    let vs = values(&expr, xs);
                    for k in column_keys(&vs.iter().map(V::as_slice).collect::<Vec<_>>())
                        .into_iter()
                        .take(10)
                    {
                        let q = if k[0] == 6 {
                            expr.clone()
                        } else {
                            one(14, k[1], &expr)
                        };
                        let g = values(&q, xs);
                        if g == z.y {
                            z.save(weight + 92, &q)
                        } else if g
                            .iter()
                            .zip(z.y)
                            .all(|(a, b)| b.ends_with(b"\n") && a == chop(b))
                        {
                            z.save(weight + 142, &plus(&q, &lit(b"\n")))
                        }
                    }
                }
                continue;
            }
            if !rows.iter().zip(&out).all(|(a, b)| a.len() == b.len()) {
                continue;
            }
            let score: i32 = rows
                .iter()
                .zip(&out)
                .flat_map(|(a, b)| a.iter().zip(b))
                .take(50)
                .map(|(a, b)| row_score(a, b).min(100))
                .sum();
            jobs.push((score, weight, p, v));
        }
    }
    jobs.sort_by_key(|v| -v.0);
    for (_, w, p, v) in jobs.into_iter().take(5) {
        if z.best() < w + 98 || *quota == 0 {
            continue;
        }
        maps(z, &[(w, p, v)], xs, quota);
    }
}
fn text_depth(z: &mut Search, rs: &[C], xs: &[Sample]) {
    if z.best() < 220 || z.y.iter().map(V::len).sum::<usize>() > 10000 {
        return;
    }
    let mut tried = BTreeSet::new();
    for f in rs
        .iter()
        .filter(|r| matches!(r.1[0], 1 | 2 | 5 | 10 | 6) && r.1 != [2, 0])
        .take(6)
    {
        if f.2.iter().map(V::len).sum::<usize>() > 8000 {
            continue;
        }
        let args: Vec<_> = rs
            .iter()
            .filter(|r| r.1[0] == 2 && r.1[1] != 0 && r.1 != f.1)
            .take(5)
            .collect();
        for a in &args {
            for b in &args {
                if a.1 == b.1 || a.2.iter().any(V::is_empty) || b.2.iter().any(|v| v.len() > 45) {
                    continue;
                }
                let q = two(86, 0, &f.1, &two(64, 0, &a.1, &b.1));
                z.offer(f.0 + 164, &q, &values(&q, xs))
            }
        }
        for k in f.2[0]
            .iter()
            .copied()
            .filter(u8::is_ascii_punctuation)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .take(8)
        {
            for op in [31, 36] {
                let source = one(op, k, &f.1);
                let v = values(&source, xs);
                if v == f.2 {
                    continue;
                }
                for h in [0, 1, 2, 4] {
                    let mut p = one(11, h, &source);
                    if h == 1 || h == 2 {
                        p = one(11, h, &one(11, 0, &source))
                    }
                    z.offer(f.0 + 152, &p, &values(&p, xs));
                }
            }
        }
        for a in [0, 3, 4, 5, 6, 7, 8, 23, 24, 25, 26] {
            let q = one(11, a, &f.1);
            let vs = values(&q, xs);
            if vs == f.2 || !tried.insert(lark_hash(&vs[0])) {
                continue;
            }
            for b in [1, 2, 3, 5, 9, 10, 20, 26] {
                let t = one(11, b, &q);
                let vals = values(&t, xs);
                z.offer(f.0 + 144, &t, &vals);
                if b == 3 || b == 10 {
                    for h in [1, 2] {
                        let p = one(11, h, &t);
                        z.offer(f.0 + 194, &p, &values(&p, xs));
                    }
                }
            }
        }
    }
}
type Pair = (Input, Output);
fn edits(x: &Input, y: &Output) -> Vec<(V, Option<V>)> {
    let mut r = vec![];
    for (k, v) in &y.files {
        if x.files.get(k) != Some(v) {
            r.push((k.as_bytes().to_vec(), Some(v.clone())))
        }
    }
    for k in x.files.keys() {
        if !y.files.contains_key(k) {
            r.push((k.as_bytes().to_vec(), None))
        }
    }
    r
}
fn effects(x: &Input, y: &Output) -> Vec<Option<V>> {
    let mut a = vec![
        Some(number(y.exit_code as i64)),
        Some(y.stdout.clone()),
        Some(y.stderr.clone()),
    ];
    for (key, v) in edits(x, y) {
        a.push(Some(key));
        a.push(v)
    }
    a
}
fn joint(data: &[&Pair], prior: &[&Act], quota: &mut usize) -> Option<(u32, Act)> {
    let xs: Vec<Sample> = data.iter().map(|e| (&e.0, &[][..], 0)).collect();
    let mut ys: Vec<_> = data.iter().map(|e| effects(&e.0, &e.1)).collect();
    if ys.iter().any(|r| r.len() != ys[0].len()) {
        let paths: BTreeSet<V> = ys
            .iter()
            .flat_map(|r| r.iter().skip(3).step_by(2).flatten().cloned())
            .collect();
        if paths.len() > 6 {
            return None;
        }
        for (r, e) in ys.iter_mut().zip(data) {
            r.truncate(3);
            for path in &paths {
                r.push(Some(path.clone()));
                r.push(
                    e.1.files
                        .get(String::from_utf8_lossy(path).as_ref())
                        .cloned(),
                );
            }
        }
    }
    let mut a = vec![];
    let mut cost = 0;
    if ys[0].len() > 43 || !ys.iter().all(|y| y.len() == ys[0].len()) {
        return None;
    }
    for i in 0..ys[0].len() {
        if ys.iter().all(|y| y[i].is_none()) {
            a.push(vec![]);
            continue;
        }
        let vs: Act = ys.iter().map(|y| y[i].clone()).collect::<Option<_>>()?;
        if i == 0 && same(&vs) {
            a.push(lit(&vs[0]));
            continue;
        }
        let hints: Act = prior
            .iter()
            .filter_map(|r| r.get(i))
            .take(6)
            .cloned()
            .collect();
        let (c, p) = fit(&xs, &vs, &hints, false, quota)?;
        a.push(p);
        cost += c;
    }
    let m = vec![(vec![], a.clone())];
    if data.iter().all(|e| predict(&m, &e.0) == e.1) {
        Some((cost, a))
    } else {
        None
    }
}
fn eval_bool(p: &[u8], x: &Input) -> bool {
    lark_execute(p, x, &[], 0, &mut 200000) == [1]
}
fn shape(a: &[u8]) -> V {
    let mut r = vec![];
    for b in a.iter().take(150) {
        let t = if b.is_ascii_digit() {
            1
        } else if b.is_ascii_alphabetic() {
            2
        } else {
            *b
        };
        if t > 2 || r.last() != Some(&t) {
            r.push(t)
        }
    }
    r
}
fn affinity(a: &Pair, b: &Pair) -> i32 {
    let (x, y) = (&a.1, &b.1);
    let mut d = 0;
    if x.exit_code != y.exit_code {
        d += 10
    }
    for (p, q) in [(&x.stdout, &y.stdout), (&x.stderr, &y.stderr)] {
        if p != q {
            d += if p.is_empty() || q.is_empty() {
                8
            } else if shape(p) == shape(q) {
                2
            } else {
                5
            };
            if p.first() != q.first() && p.last() != q.last() {
                d += 1
            }
        }
    }
    let e = edits(&a.0, x);
    let f = edits(&b.0, y);
    if e.len() != f.len() {
        d += 9
    } else if e != f {
        d += 2;
        if !e.iter().zip(f.iter()).all(|(u, v)| u.0 == v.0) {
            d += 2
        }
    }
    d
}
fn guards(data: &[&Pair]) -> Act {
    let mut g = vec![];
    for i in 1..=data
        .iter()
        .map(|e| e.0.argv.len())
        .max()
        .unwrap_or(0)
        .min(6)
    {
        let p = vec![2, i as u8];
        let args: BTreeSet<_> = data.iter().filter_map(|e| e.0.argv.get(i)).collect();
        if args.len() > 1 {
            for v in args
                .iter()
                .filter(|v| v.len() < 96 && int(v.as_bytes()).is_none())
                .take(24)
            {
                g.push(two(66, 0, &p, &lit(v.as_bytes())));
                if v.starts_with('-') {
                    g.push(one(27, 0, &lit(v.as_bytes())))
                }
            }
        }
    }
    let files = data.iter().any(|e| !e.0.files.is_empty());
    if files {
        for i in 1..=5 {
            g.push(one(21, 0, &[2, i]));
        }
        for key in data
            .iter()
            .flat_map(|e| e.0.files.keys())
            .collect::<BTreeSet<_>>()
            .iter()
            .take(10)
        {
            g.push(one(21, 0, &lit(key.as_bytes())));
        }
        g.push(two(66, 0, &[34, 0], &num(0)));
    }
    for n in 1..=8 {
        g.push(two(66, 0, &[33, 0], &num(n)))
    }
    for p in [vec![1, 0], vec![2, 1], vec![2, 2], vec![2, 3], vec![5, 0]] {
        for k in [7, 6, 4, 0, 9] {
            g.push(two(66, k, &p, &num(0)));
        }
        let vs: Act = data
            .iter()
            .map(|e| lark_execute(&p, &e.0, &[], 0, &mut 80000))
            .collect();
        if files {
            for i in 1..=3 {
                for k in [0, 1, 8] {
                    g.push(two(66, k, &p, &[2, i]))
                }
            }
        }
        for v in vs.iter().take(20) {
            if v.len() < 160 {
                g.push(two(66, 0, &p, &lit(v)))
            }
            if let Some(n) = int(v) {
                g.push(two(66, 4, &p, &num(n)));
                g.push(two(66, 5, &p, &num(n)))
            }
            if p[0] == 1 {
                for d in [0, 4, 2, 8] {
                    if let Some(t) = parts(v, d).first() {
                        if t.len() < 45 {
                            g.push(two(66, 0, &one(14, d * 16, &p), &lit(t)))
                        }
                    }
                }
            }
        }
    }
    g.sort_by_key(|p| {
        if p[0] == 21 || p[0] == 27 {
            0
        } else if p[0] == 66 && p[1] == 1 {
            1
        } else {
            2
        }
    });
    g
}
fn split(data: &[&Pair]) -> Option<(V, Vec<bool>, i64)> {
    let mut ds = vec![];
    for i in 0..data.len() {
        for j in 0..i {
            ds.push((i, j, affinity(data[i], data[j]) as i64))
        }
    }
    let mut best = None;
    let mut seen = BTreeSet::new();
    for (order, p) in guards(data).into_iter().enumerate() {
        let mask: Vec<bool> = data.iter().map(|e| eval_bool(&p, &e.0)).collect();
        if same(&mask) || !seen.insert(mask.clone()) {
            continue;
        }
        let n = mask
            .iter()
            .filter(|b| **b)
            .count()
            .min(mask.iter().filter(|b| !**b).count()) as i64;
        let mut sum = 0;
        for &(i, j, d) in &ds {
            if mask[i] != mask[j] {
                sum += d
            }
        }
        let recurrent = p.len() > 8
            && p[0] == 66
            && p[1] == 0
            && p[6] == 2
            && p[7] == 1
            && data.len() >= 4
            && mask.iter().filter(|&&b| b).count() > 1
            && int(&p[9..]).is_none();
        let score = sum * 1000 / (n * (data.len() as i64 - n)) + n * 47 - order as i64
            + if recurrent { 6300 } else { 0 };
        if best.as_ref().is_none_or(|(_, _, s)| score > *s) {
            best = Some((p, mask, score))
        }
    }
    best
}
fn train_branch(data: &[&Pair], prior: &[&Act], quota: &mut usize, depth: usize) -> Forest {
    if data.is_empty() || depth > 16 {
        return vec![];
    }
    let mixed_exit = data.iter().any(|e| e.1.exit_code != data[0].1.exit_code);
    let joint_result = if mixed_exit
        && data.iter().any(|e| {
            e.1.stdout.is_empty() != data[0].1.stdout.is_empty()
                || e.1.stderr.is_empty() != data[0].1.stderr.is_empty()
        }) {
        None
    } else {
        joint(data, prior, quota)
    };
    if let Some((_, a)) = joint_result {
        return vec![(vec![], a)];
    }
    if data.len() == 1 || *quota == 0 {
        return vec![];
    }
    if let Some((p, mask, _)) = split(data) {
        let mut r = vec![];
        for choice in [true, false] {
            let sub: Vec<_> = data
                .iter()
                .zip(&mask)
                .filter(|(_, b)| **b == choice)
                .map(|(e, _)| *e)
                .collect();
            let mut f = train_branch(&sub, prior, quota, depth + 1);
            if choice {
                for (g, _) in &mut f {
                    g.insert(0, p.clone())
                }
            }
            r.extend(f);
        }
        return r;
    }
    vec![]
}
fn train(data: &[Pair], prior: &Forest, quota: &mut usize) -> Forest {
    if data.is_empty() || !prior.is_empty() && data.iter().all(|(x, y)| predict(prior, x) == *y) {
        return prior.clone();
    }
    let rows: Vec<_> = data.iter().rev().take(28).rev().collect();
    let mut acts = vec![];
    for (g, a) in prior {
        if rows.iter().any(|e| g.iter().all(|p| eval_bool(p, &e.0))) {
            acts.push(a)
        }
    }
    let m = train_branch(&rows, &acts, quota, 0);
    if m.is_empty() {
        return prior.clone();
    }
    m
}
fn store_act(a: &Act) -> V {
    let mut t = vec![];
    for p in a {
        lark_pack(&mut t, p)
    }
    t
}
fn store_tree(m: &Forest) -> V {
    let mut t = vec![];
    for (g, a) in m {
        lark_pack(&mut t, &store_act(g));
        lark_pack(&mut t, &store_act(a))
    }
    t
}
struct Trace {
    key: V,
    desc: Vec<u16>,
    tree: V,
    support: u8,
    witnesses: V,
}
// Retain only inputs for which the stored program is an exact witness
// to the observed output. That program losslessly reconstructs the label.
fn witnesses(m: &Forest, data: &[Pair]) -> V {
    let mut r = vec![];
    for (x, y) in data.iter().rev() {
        if x.stdin.len() + x.files.values().map(V::len).sum::<usize>() > 3000 || predict(m, x) != *y
        {
            continue;
        }
        let mut z = vec![];
        lark_pack(
            &mut z,
            &store_act(&x.argv.iter().map(|s| s.as_bytes().to_vec()).collect()),
        );
        lark_pack(&mut z, &x.stdin);
        for (k, v) in &x.files {
            lark_pack(&mut z, k.as_bytes());
            lark_pack(&mut z, v)
        }
        if r.len() + z.len() < 3600 {
            lark_pack(&mut r, &z)
        }
    }
    r
}
fn review(t: &Trace, m: &Forest) -> Vec<Pair> {
    let mut r = vec![];
    let mut s = t.witnesses.as_slice();
    while !s.is_empty() && r.len() < 12 {
        let mut a = piece(&mut s);
        let mut x = Input::default();
        x.argv = read_act(&mut a)
            .into_iter()
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .collect();
        x.stdin = piece(&mut a).to_vec();
        while !a.is_empty() {
            x.files.insert(
                String::from_utf8_lossy(piece(&mut a)).into_owned(),
                piece(&mut a).to_vec(),
            );
        }
        if valid(&x) {
            let y = predict(m, &x);
            r.push((x, y))
        }
    }
    r.reverse();
    r
}
fn save_trace(t: &Trace) -> V {
    let mut r = vec![t.support];
    lark_pack(&mut r, &t.key);
    lark_pack(
        &mut r,
        &t.desc.iter().flat_map(|w| w.to_le_bytes()).collect::<V>(),
    );
    lark_pack(&mut r, &t.tree);
    lark_pack(&mut r, &t.witnesses);
    r
}
fn load_history(memory: &[u8]) -> Vec<Trace> {
    let mut r = vec![];
    let mut s = memory;
    if !s.starts_with(b"LS02") {
        return r;
    }
    s = &s[4..];
    while !s.is_empty() && r.len() < 320 {
        let support = s[0];
        s = &s[1..];
        let key = piece(&mut s).to_vec();
        let desc = piece(&mut s)
            .chunks_exact(2)
            .map(|v| u16::from_le_bytes([v[0], v[1]]))
            .collect();
        let tree = piece(&mut s).to_vec();
        let witnesses = piece(&mut s).to_vec();
        if !tree.is_empty() {
            r.push(Trace {
                key,
                desc,
                tree,
                witnesses,
                support,
            })
        }
    }
    r
}
fn restore(tree: &[u8]) -> Forest {
    let mut v = vec![];
    lark_pack(&mut v, tree);
    read_tree(&mut v.as_slice())
}
fn bucket(n: usize) -> u8 {
    if n < 5 {
        n as u8
    } else {
        (usize::BITS - n.leading_zeros() + 2) as u8
    }
}
fn feature(out: &mut BTreeSet<u16>, tag: u16, bytes: &[u8]) {
    out.insert(((lark_hash(bytes) ^ (tag as u64 * 40127)) % 65521) as u16);
}
fn describe_bytes(out: &mut BTreeSet<u16>, tag: u16, v: &[u8]) {
    feature(out, tag, &[bucket(v.len())]);
    let a = &v[..v.len().min(600)];
    let letters = a.iter().any(u8::is_ascii_alphabetic);
    let digits = a.iter().any(u8::is_ascii_digit);
    let punct = a.iter().any(u8::is_ascii_punctuation);
    let hi = a.iter().any(u8::is_ascii_uppercase);
    let lo = a.iter().any(u8::is_ascii_lowercase);
    let kind = letters as u8 + 2 * digits as u8 + 4 * punct as u8 + 8 * hi as u8 + 16 * lo as u8;
    feature(out, tag + 1, &[kind, a.ends_with(b"\n") as u8]);
    feature(out, tag + 2, &[kind]);
    feature(out, tag + 3, &shape(a));
    if v.len() < 32 {
        feature(out, tag + 4, v)
    }
    if let Some(n) = int(a) {
        feature(
            out,
            tag + 5,
            &[bucket(n.unsigned_abs() as usize), (n < 0) as u8],
        );
    }
    if a.is_empty() {
        return;
    }
    for c in a
        .iter()
        .copied()
        .filter(|b| !b.is_ascii_alphanumeric())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .take(12)
    {
        feature(out, tag + 6, &[c])
    }
    for d in [0, 1, 2, 3, 4, 5, 8, 9, 15] {
        let t = parts(a, d);
        if t.len() > 1 {
            feature(out, tag + 7, &[d, bucket(t.len())]);
            feature(out, tag + 8, &[d]);
        }
    }
    if letters {
        for b in a
            .split(|b| !b.is_ascii_alphanumeric())
            .filter(|b| b.len() > 1)
            .take(6)
        {
            feature(out, tag + 9, b);
        }
    }
}
fn describe(xs: &[Input]) -> Vec<u16> {
    let mut out = BTreeSet::new();
    let name = xs[0].argv[0].to_ascii_lowercase();
    for n in [2, 3, 4] {
        for w in name.as_bytes().windows(n).take(48) {
            if w.iter().all(u8::is_ascii_alphabetic) {
                feature(&mut out, 5, w)
            }
        }
    }
    let mut counts = BTreeMap::new();
    let count = xs.len().min(48);
    for x in xs.iter().take(count) {
        let mut a = BTreeSet::new();
        feature(
            &mut a,
            1,
            &[
                bucket(x.argv.len()),
                bucket(x.files.len()),
                x.stdin.is_empty() as u8,
            ],
        );
        for (i, arg) in x.argv.iter().skip(1).take(6).enumerate() {
            describe_bytes(&mut a, 20 + i as u16 * 10, arg.as_bytes());
            if arg.starts_with('-') || i == 0 && int(arg.as_bytes()).is_none() {
                feature(&mut a, 8, arg.as_bytes());
            }
            if x.files.contains_key(arg) {
                feature(&mut a, 9, &[i as u8]);
            }
        }
        describe_bytes(&mut a, 90, &x.stdin);
        for (k, v) in x.files.iter().take(3) {
            describe_bytes(&mut a, 100, k.as_bytes());
            describe_bytes(&mut a, 110, v);
        }
        for t in a {
            *counts.entry(t).or_insert(0usize) += 1
        }
    }
    for (k, n) in counts {
        if n * 5 >= count {
            out.insert(k);
        }
    }
    out.into_iter().take(256).collect()
}
fn overlap(a: &[u16], b: &[u16]) -> f32 {
    let mut i = 0;
    let mut j = 0;
    let mut n = 0;
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            i += 1;
            j += 1;
            n += 1
        } else if a[i] < b[j] {
            i += 1
        } else {
            j += 1
        }
    }
    2.0 * n as f32 / (a.len() + b.len()).max(1) as f32
}
fn lark_rng(r: &mut u64) -> u64 {
    *r ^= *r << 13;
    *r ^= *r >> 7;
    *r ^= *r << 17;
    *r
}
const NEURAL: bool = true;
const H: usize = 40;
const D: usize = 4096;
// Sparse tanh classifier with a growing action vocabulary. Traces are a
// replay buffer. Retraining avoids stale indices when old actions disappear.
struct Retriever {
    input: Vec<[f32; H]>,
    output: Vec<[f32; H]>,
    classes: Vec<usize>,
}
fn embedding(net: &Retriever, desc: &[u16], scale: f32) -> [f32; H] {
    let mut a = [0f32; H];
    for &w in desc {
        let row = &net.input[w as usize % D];
        for j in 0..H {
            a[j] += row[j]
        }
    }
    for t in &mut a {
        *t = (*t * scale).tanh()
    }
    a
}
fn logits(net: &Retriever, a: &[f32; H]) -> Vec<f32> {
    net.output
        .iter()
        .map(|w| a.iter().zip(w).map(|(x, y)| x * y).sum())
        .collect()
}
fn neural_fit(hist: &[Trace]) -> Retriever {
    let mut labels = BTreeMap::new();
    let mut classes = vec![];
    for t in hist {
        let n = labels.len();
        classes.push(*labels.entry(family(&t.tree)).or_insert(n));
    }
    let mut net = Retriever {
        classes,
        input: vec![],
        output: vec![],
    };
    if !NEURAL || labels.len() < 2 {
        return net;
    }
    net.input = vec![[0.; H]; D];
    net.output = vec![[0.; H]; labels.len()];
    let mut r = 7371391u64;
    for row in net.input.iter_mut().chain(net.output.iter_mut()) {
        for w in row {
            *w = ((lark_rng(&mut r) % 1001) as f32 - 500.) * 0.00044
        }
    }
    let mut ids: Vec<_> = (0..hist.len()).collect();
    let epochs = (7500 / hist.len()).clamp(14, 56);
    for epoch in 0..epochs {
        for j in (1..ids.len()).rev() {
            ids.swap(j, lark_rng(&mut r) as usize % (j + 1))
        }
        for &i in &ids {
            let t = &hist[i];
            let label = net.classes[i];
            let fs: Vec<_> = t
                .desc
                .iter()
                .copied()
                .filter(|_| lark_rng(&mut r) % 6 != 0)
                .collect();
            let scale = 1.0 / (fs.len().max(1) as f32).sqrt();
            let a = embedding(&net, &fs, scale);
            let mut z = logits(&net, &a);
            let max = z.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let mut sum = 0.;
            for u in &mut z {
                *u = (*u - max).exp();
                sum += *u
            }
            let mut grad = [0f32; H];
            let lr = (0.28 - 0.16 * epoch as f32 / epochs as f32)
                * if t.support == 1 { 0.6 } else { 1.0 };
            for (j, w) in net.output.iter_mut().enumerate() {
                let step = lr * ((j == label) as u8 as f32 - z[j] / sum);
                for k in 0..H {
                    grad[k] += step * w[k];
                    w[k] += step * a[k]
                }
            }
            for w in fs {
                let u = &mut net.input[w as usize % D];
                for k in 0..H {
                    u[k] += scale * grad[k] * (1. - a[k] * a[k])
                }
            }
        }
    }
    net
}
fn rank(hist: &[Trace], net: &Retriever, key: &[u8], desc: &[u16]) -> Vec<(f32, usize)> {
    let scores = if net.input.is_empty() {
        vec![]
    } else {
        logits(
            net,
            &embedding(net, desc, 1. / (desc.len().max(1) as f32).sqrt()),
        )
    };
    let mut ranked = vec![];
    for (i, t) in hist.iter().enumerate() {
        let sim = overlap(desc, &t.desc);
        let learned = scores
            .get(net.classes[i])
            .copied()
            .unwrap_or(0.)
            .clamp(-6., 8.);
        let score = sim
            + if t.key == key { 1.6 } else { 0. }
            + 0.037 * learned
            + if t.support > 1 { 0.025 } else { 0. };
        ranked.push((score, i))
    }
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut used = BTreeSet::new();
    ranked.retain(|(_, i)| used.insert(&hist[*i].tree));
    ranked.truncate(7);
    ranked
}
// Abstract out literal slots. The network can learn that an interface
// predicts a computation even if its fitted parameters keep changing.
fn schema(p: &[u8]) -> V {
    if p.len() < 2 {
        return p.to_vec();
    }
    let (op, k) = (p[0], p[1]);
    if op == 0 {
        return if int(&p[1..]).is_some() {
            num(1)
        } else if p[1..].iter().any(u8::is_ascii_alphanumeric) {
            lit(b"*")
        } else {
            p.to_vec()
        };
    }
    if (23..=25).contains(&op) {
        return one(op, 0, &schema(&p[2..]));
    }
    if op < 64 {
        return one(op, k, &schema(&p[2..]));
    }
    let mut s = &p[2..];
    let l = piece(&mut s);
    let mut a = schema(l);
    let mut b = schema(s);
    if op == 65 && [0, 2, 5, 6, 7, 8, 9, 12].contains(&k) && a > b {
        let q = a;
        a = b;
        b = q
    }
    two(op, k, &a, &b)
}
fn family(tree: &[u8]) -> V {
    let mut r = restore(tree);
    for (_, a) in &mut r {
        for p in a.iter_mut().skip(1) {
            *p = schema(p)
        }
    }
    store_tree(&r)
}
fn slots(p: &[u8], idx: &mut usize, target: usize, replace: &[u8], old: &mut V) -> V {
    if p.is_empty() {
        return vec![];
    }
    let op = p[0];
    if op == 0 || (23..=25).contains(&op) {
        *idx += 1;
        if *idx == target {
            if op == 0 {
                *old = p[1..].to_vec();
                return lit(replace);
            }
            *old = number(p[1] as i64);
            return one(op, val(replace) as u8, &p[2..]);
        }
        if op == 0 {
            return p.to_vec();
        }
    }
    if op < 64 {
        return one(op, p[1], &slots(&p[2..], idx, target, replace, old));
    }
    let mut s = &p[2..];
    let l = piece(&mut s);
    let a = slots(l, idx, target, replace, old);
    let b = slots(s, idx, target, replace, old);
    two(op, p[1], &a, &b)
}
fn revise(p: &[u8], x: &Input, want: &[u8]) -> Option<(V, u32)> {
    let ev = |q: &[u8]| lark_execute(q, x, &[], 0, &mut 120000);
    let now = ev(p);
    if now == want {
        return Some((p.to_vec(), 0));
    }
    if p.len() > 700 || want.len() > 2000 || now.len() > 2000 || p.first() == Some(&0) {
        return None;
    }
    let mut best = None;
    for i in 1..=14 {
        let mut idx = 0;
        let mut old = vec![];
        let trial = slots(p, &mut idx, i, b"0", &mut old);
        if idx < i {
            break;
        }
        let swap = |v: &[u8]| slots(p, &mut 0, i, v, &mut vec![]);
        let mut options = vec![];
        if let Some(n) = int(&old) {
            let zero = ev(&trial);
            let unit = ev(&swap(b"1"));
            for ((a, b), t) in parts(&zero, 15)
                .iter()
                .zip(parts(&unit, 15))
                .zip(parts(want, 15))
                .take(10)
            {
                let slope = val(b).wrapping_sub(val(a));
                if slope != 0 {
                    let v = val(t).wrapping_sub(val(a)).wrapping_div(slope);
                    options.push((number(v), v.abs_diff(n).min(1000) as u32));
                }
            }
            if let (Some(&b), Some(&t)) = (zero.first(), want.first()) {
                options.push((number((b ^ t) as i64), 44));
                options.push((number(t.wrapping_sub(b) as i64), 44));
            }
        }
        if !old.is_empty() && old.len() <= now.len() {
            for at in 0..=now.len() - old.len() {
                let end = now.len() - at - old.len();
                if now[at..].starts_with(&old)
                    && at + end <= want.len()
                    && now[..at] == want[..at]
                    && now[now.len() - end..] == want[want.len() - end..]
                {
                    let val = &want[at..want.len() - end];
                    if val.len() <= 70 {
                        options.push((val.to_vec(), 120 + val.len() as u32))
                    }
                }
            }
        }
        for (value, c) in options.into_iter().take(24) {
            if best.as_ref().is_some_and(|(_, score)| *score <= c) {
                continue;
            }
            let q = swap(&value);
            if ev(&q) == want {
                best = Some((q, c))
            }
        }
    }
    best
}
fn adapt(data: &[Pair], m: &Forest) -> Option<(Forest, u32)> {
    if data.is_empty() || m.is_empty() || data[0].1.files.len() > 18 {
        return None;
    }
    let mut result = m.clone();
    let mut cost = 0;
    for (x, y) in data {
        let (g, a) = result
            .iter_mut()
            .find(|(g, _)| g.iter().all(|p| eval_bool(p, x)))?;
        let _ = g;
        let vs = effects(x, y);
        if vs.len() != a.len() {
            return None;
        }
        for (p, v) in a.iter_mut().zip(vs) {
            if let Some(v) = v {
                let (q, c) = revise(p, x, &v)?;
                if *p != q {
                    cost += c + 60;
                    *p = q
                }
            } else if !p.is_empty() {
                return None;
            }
        }
        if cost > 1600 {
            return None;
        }
    }
    if data.iter().all(|(x, y)| predict(&result, x) == *y) {
        Some((result, cost))
    } else {
        None
    }
}
struct Task {
    score: i32,
    draft: Forest,
    confirmations: i32,
    prior: Vec<Pair>,
    xs: Vec<Input>,
    desc: Vec<u16>,
    templates: Vec<(f32, Forest)>,
    candidates: Vec<(f32, Forest)>,
    data: Vec<Pair>,
    sent: Vec<Input>,
    rejected: usize,
    size: usize,
}
fn valid(x: &Input) -> bool {
    !x.argv.is_empty()
        && x.argv.len() <= 256
        && x.argv.iter().map(|a| a.len() + 1).sum::<usize>() <= 65536
        && x.argv.iter().all(|a| !a.as_bytes().contains(&0))
        && x.stdin.len() <= 65536
        && x.files.len() <= 512
        && x.files.values().map(V::len).sum::<usize>() <= CAP
        && x.files.keys().all(|k| {
            k.len() <= 1024
                && k.split('/').count() <= 32
                && !k.chars().any(char::is_control)
                && k.split('/').all(|p| !p.is_empty() && p != "." && p != "..")
        })
}
fn novelty(a: &Input, b: &Input) -> i32 {
    let mut d = 0;
    if a.argv.len() != b.argv.len() {
        d += 35
    }
    for (i, (s, t)) in a.argv.iter().zip(&b.argv).enumerate() {
        if s != t {
            d += if s.starts_with('-') || t.starts_with('-') {
                38
            } else if i == 1 && int(s.as_bytes()).is_none() && a.argv.len() > 2 {
                25
            } else {
                8
            }
        }
    }
    if a.files.is_empty() != b.files.is_empty() {
        d += 38
    }
    for (s, t) in a.argv.iter().zip(&b.argv).skip(1).take(5) {
        if a.files.contains_key(s) != b.files.contains_key(t) {
            d += 45
        }
        if !s.is_empty()
            && !t.is_empty()
            && a.files.values().take(4).any(|v| has(v, s.as_bytes()))
                != b.files.values().take(4).any(|v| has(v, t.as_bytes()))
        {
            d += 35
        }
    }
    if a.files != b.files {
        d += 12
    }
    if a.stdin != b.stdin {
        d += 11
    }
    if a.stdin.is_empty() != b.stdin.is_empty() {
        d += 21
    }
    if a.stdin.ends_with(b"\n") != b.stdin.ends_with(b"\n") {
        d += 6
    }
    d
}
fn complexity(x: &Input) -> i32 {
    let mut f = BTreeSet::new();
    for a in x
        .argv
        .iter()
        .skip(1)
        .map(|a| a.as_bytes())
        .chain([x.stdin.as_slice()])
        .chain(x.files.values().take(3).map(V::as_slice))
    {
        for &b in a.iter().take(160) {
            f.insert(b);
        }
    }
    if x.argv.iter().skip(1).any(|s| x.files.contains_key(s)) {
        return 21 + (f.len().min(35) as i32) / 2;
    }
    (f.len().min(35) as i32) / 2 + if x.stdin.len() > 4096 { -20 } else { 0 }
}
fn mutate(a: &[u8], turn: usize) -> V {
    if turn % 6 == 5 {
        return vec![];
    }
    if int(a).is_some() {
        let mut r = number([7, 19, 3, 41, 2, 13, 29, 11, 5, 23][turn % 10]);
        if a.ends_with(b"\n") {
            r.push(10)
        }
        return r;
    }
    let mut j = 0;
    a.iter()
        .map(|&b| {
            j += 1;
            let u = (j * 7 + turn * 11) as u8;
            if b.is_ascii_digit() {
                49 + u % 9
            } else if b.is_ascii_lowercase() {
                97 + u % 26
            } else if b.is_ascii_uppercase() {
                65 + u % 26
            } else {
                b
            }
        })
        .collect()
}
fn probe(t: &Task) -> Option<Input> {
    if let Some(x) = follow(t) {
        return Some(x);
    }
    let mut best = None;
    let mut score = -10000;
    for x in &t.xs {
        if t.sent.contains(x) || t.data.iter().chain(&t.prior).any(|(a, _)| a == x) {
            continue;
        }
        let mut s = complexity(x);
        s += t
            .data
            .iter()
            .chain(&t.prior)
            .map(|(a, _)| novelty(a, x))
            .min()
            .unwrap_or(0);
        if t.candidates.len() >= 2
            && x.files.len() < 8
            && x.files.values().map(V::len).sum::<usize>() + x.stdin.len() < 24000
        {
            let base = predict(&t.candidates[0].1, x);
            for (_, m) in t.candidates.iter().skip(1).take(3) {
                if predict(m, x) != base {
                    s += 6
                }
            }
        }
        if s > score {
            best = Some(x.clone());
            score = s
        }
    }
    if best.is_some() {
        return best;
    }
    for j in 0..18 {
        let turn = t.sent.len() + j;
        let mut x = t.xs[turn % t.xs.len()].clone();
        if turn % 3 == 0 {
            if let Some((_, y)) = t.data.last() {
                if y.files != x.files && !y.files.is_empty() {
                    x.files = y.files.clone()
                }
            }
        }
        if turn % 3 != 0 || t.sent.contains(&x) {
            if !x.stdin.is_empty() {
                x.stdin = mutate(&x.stdin, turn)
            }
            for i in 1..x.argv.len() {
                if x.argv[i].starts_with('-')
                    || x.files.contains_key(&x.argv[i])
                    || i == 1
                        && x.argv.len() > 2
                        && int(x.argv[i].as_bytes()).is_none()
                        && turn % 5 != 0
                {
                    continue;
                }
                x.argv[i] =
                    String::from_utf8_lossy(&mutate(x.argv[i].as_bytes(), turn + i)).into_owned();
            }
            if x.argv.len() <= 1 && x.stdin.is_empty() && x.files.is_empty() {
                x.stdin = if turn % 2 == 0 {
                    b"7 3 7 11\n".to_vec()
                } else {
                    b"Zo a\npea\nZo a\n".to_vec()
                }
            }
            for v in x.files.values_mut().take(4) {
                *v = mutate(v, turn + 2)
            }
        }
        if valid(&x) && !t.sent.contains(&x) {
            return Some(x);
        }
    }
    None
}
fn priority(t: &Task) -> i32 {
    let n = t.data.len();
    let conf = t.candidates.first().map_or(0., |v| v.0);
    let gap = t.candidates.get(1).map_or(0.25, |z| conf - z.0);
    let known = if conf > 1.5 {
        145 + 5 * t.prior.len() as i32
    } else if conf > 0.59 {
        (conf * 55. + gap.min(0.4) * 130.) as i32
    } else {
        0
    };
    let fresh = if n == 0 {
        300 - known
    } else {
        let remaining =
            t.xs.iter()
                .take(40)
                .map(|x| t.data.iter().map(|(a, _)| novelty(a, x)).min().unwrap_or(0))
                .max()
                .unwrap_or(0);
        let (u, v) = &t.data[n - 1];
        let writes = u.files != v.files;
        let quantities = v.stdout.iter().any(u8::is_ascii_digit) && v.stdout.len() < 90;
        let complexity = t
            .draft
            .iter()
            .flat_map(|(_, a)| a)
            .map(V::len)
            .sum::<usize>();
        let uncertainty = if t.confirmations > 0 {
            -36 * t.confirmations.min(3)
        } else if n > 1 {
            26
        } else if quantities || writes {
            16
        } else if complexity <= 10 {
            -15
        } else {
            0
        };
        130 + uncertainty + remaining.min(53)
            - 10 * n as i32
            - if t.candidates.is_empty() {
                0
            } else if conf > 1.5 {
                115
            } else {
                70
            }
    };
    fresh - t.rejected as i32 * 90
}
fn learn(
    examples: Vec<Input>,
    _ask: &mut dyn FnMut(Input) -> Output,
    memory: Vec<u8>,
    _seed: u64,
) -> Submission {
    let hist = load_history(&memory);
    let net = neural_fit(&hist);
    let mut groups: BTreeMap<String, Vec<Input>> = BTreeMap::new();
    for x in examples {
        if valid(&x) {
            let g = groups.entry(x.argv[0].clone()).or_default();
            if g.len() < 128 {
                g.push(x)
            }
        }
    }
    let mut tasks = BTreeMap::new();
    for (key, xs) in groups {
        let desc = describe(&xs);
        let top = rank(&hist, &net, key.as_bytes(), &desc);
        let candidates: Vec<_> = top
            .iter()
            .map(|&(c, i)| (c, restore(&hist[i].tree)))
            .collect();
        let prior = if let Some(&(s, i)) = top.first() {
            if s > 1.9 && hist[i].key == key.as_bytes() {
                review(&hist[i], &candidates[0].1)
            } else {
                vec![]
            }
        } else {
            vec![]
        };
        tasks.insert(
            key,
            Task {
                score: 0,
                draft: vec![],
                confirmations: 0,
                prior,
                xs,
                desc,
                templates: candidates.clone(),
                candidates,
                data: vec![],
                sent: vec![],
                rejected: 0,
                size: 0,
            },
        );
    }
    let mut done = BTreeSet::new();
    for task in tasks.values_mut() {
        task.score = priority(task)
    }
    let mut trial_quota = 360;
    for _ in 0..query_budget().min(512) {
        let mut request = None;
        loop {
            let next = tasks
                .iter()
                .filter(|(k, t)| !done.contains(*k) && t.sent.len() < 28 && t.size < 1400000)
                .max_by_key(|(_, t)| t.score)
                .map(|(k, _)| k.clone());
            let Some(key) = next else { break };
            let t = tasks.get_mut(&key).unwrap();
            if let Some(x) = probe(t) {
                t.sent.push(x.clone());
                request = Some(x);
                break;
            }
            done.insert(key);
        }
        let Some(req) = request else { break };
        let name = req.argv[0].clone();
        let (x, y) = observe_pair(req);
        if y.exit_code == -1 || !valid(&x) {
            let t = tasks.get_mut(&name).unwrap();
            t.rejected += 1;
            t.score = priority(t);
            continue;
        }
        if let Some(t) = tasks.get_mut(&x.argv[0]) {
            t.candidates.retain(|(_, m)| predict(m, &x) == y);
            t.size += x.stdin.len()
                + y.stdout.len()
                + y.stderr.len()
                + x.files.values().map(V::len).sum::<usize>()
                + y.files.values().map(V::len).sum::<usize>();
            if t.size <= 4000000 && !t.data.iter().any(|(u, _)| *u == x) {
                let agrees = !t.draft.is_empty() && predict(&t.draft, &x) == y;
                t.data.push((x, y));
                if agrees {
                    t.confirmations += 1
                } else {
                    t.confirmations = 0;
                    if trial_quota > 0
                        && t.data.len() <= 7
                        && t.size < 18000
                        && t.candidates.is_empty()
                    {
                        t.draft = train(&t.data, &vec![], &mut trial_quota)
                    } else {
                        t.draft = vec![]
                    }
                }
            }
            t.score = priority(t);
        }
    }
    let mut quota = 900;
    let mut packed = vec![];
    let mut records = vec![];
    let mut unseen = vec![];
    for (key, mut t) in tasks {
        let fresh = !t.data.is_empty();
        if fresh
            && !t.prior.is_empty()
            && !t
                .data
                .iter()
                .any(|(x, y)| t.prior.iter().any(|(u, v)| x == u && y != v))
        {
            t.prior.retain(|(x, _)| !t.data.iter().any(|(u, _)| x == u));
            t.candidates
                .retain(|(_, m)| t.prior.iter().all(|(x, y)| predict(m, x) == *y));
            t.prior.append(&mut t.data);
            t.data = t.prior;
        }
        let m = if let Some((_, a)) = t.candidates.first() {
            a.clone()
        } else {
            let proposal = t
                .templates
                .iter()
                .filter(|(s, _)| *s > 0.43)
                .filter_map(|(s, tree)| {
                    adapt(&t.data, tree).map(|(m, c)| (*s - (c as f32) * 0.0005, m))
                })
                .max_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, m)) = proposal {
                m
            } else {
                train(&t.data, &vec![], &mut quota)
            }
        };
        if m.is_empty() {
            if !fresh {
                unseen.push((key, t.desc))
            }
            continue;
        }
        let tree = store_tree(&m);
        if packed.len() + tree.len() + key.len() < 470000 {
            lark_pack(&mut packed, key.as_bytes());
            lark_pack(&mut packed, &tree);
        }
        if fresh {
            records.push(Trace {
                witnesses: witnesses(&m, &t.data),
                key: key.into_bytes(),
                desc: t.desc,
                tree,
                support: t.data.len() as u8,
            })
        }
    }
    // Peer transfer within a first run. Guesses do not enter the replay
    // buffer. Only programs with actual observations can become teachers.
    if !unseen.is_empty() && !records.is_empty() {
        let peers = neural_fit(&records);
        for (key, desc) in unseen {
            if let Some(&(s, i)) = rank(&records, &peers, key.as_bytes(), &desc).first() {
                let tree = &records[i].tree;
                if s > 0.56 && packed.len() + tree.len() + key.len() < 470000 {
                    lark_pack(&mut packed, key.as_bytes());
                    lark_pack(&mut packed, tree)
                }
            }
        }
    }
    let mut saved = b"LS02".to_vec();
    let mut seen = BTreeSet::new();
    for t in records.iter().chain(hist.iter()) {
        if seen.len() >= 320 {
            break;
        }
        if seen.insert((&t.key, &t.desc)) {
            let rec = save_trace(t);
            if saved.len() + rec.len() < 1048576 {
                saved.extend(rec)
            }
        }
    }
    let body = format!("vec!{:?}", packed).replace(", ", ",");
    let source = ENGINE.to_string()
        + &TAIL.replace(
            "PACKED",
            if packed.is_empty() {
                "Vec::<u8>::new()"
            } else {
                &body
            },
        );
    Submission {
        source,
        memory: saved,
    }
}
fn follow(t: &Task) -> Option<Input> {
    if t.xs.iter().any(|x| !x.files.is_empty()) {
        return None;
    }
    let last = t.data.last().or(t.prior.last())?;
    let size = t.data.len() + t.prior.len();
    if last.1.files.is_empty()
        || size % 6 == 5 && size != 0
        || last.1.files.values().map(V::len).sum::<usize>() > 64000
    {
        return None;
    }
    let mut best = None;
    let mut score = -10000;
    for base in &t.xs {
        let mut x = base.clone();
        x.files = last.1.files.clone();
        if !valid(&x) || t.sent.contains(&x) || t.prior.iter().any(|(u, _)| *u == x) {
            continue;
        }
        let mut s = complexity(&x);
        let familiar = x.argv.iter().skip(1).any(|arg| x.files.contains_key(arg));
        if familiar && size % 3 != 2 {
            s += 36
        }
        if x.stdin == last.0.stdin && x.argv == last.0.argv {
            s -= 32
        }
        if t.data
            .iter()
            .chain(&t.prior)
            .any(|(a, _)| a.argv == x.argv && a.stdin == x.stdin)
        {
            s -= 18
        }
        if x.argv.get(1) != last.0.argv.get(1) && !familiar {
            s += 10
        }
        if size >= 2 {
            s += t
                .data
                .iter()
                .chain(&t.prior)
                .map(|(a, _)| novelty(a, &x))
                .min()
                .unwrap_or(0);
        }
        if s > score {
            score = s;
            best = Some(x)
        }
    }
    best
}
const ENGINE: &str = "// Larkspur byte expressions. A node occupies its entire slice. Binary
// nodes carry one child length, so evaluation never needs a parser.
type V = Vec<u8>;
type Act = Vec<V>;
type Forest = Vec<(Act, Act)>;
const CAP: usize = 4194304;
fn take4(s: &mut &[u8]) -> usize {
    if s.len() < 4 {
        *s = &[];
        return 0;
    }
    let n = u32::from_le_bytes([s[0], s[1], s[2], s[3]]);
    *s = &s[4..];
    n as usize
}
fn piece<'a>(s: &mut &'a [u8]) -> &'a [u8] {
    let n = take4(s).min(s.len());
    let (l, r) = s.split_at(n);
    *s = r;
    l
}
fn number(i: i64) -> V {
    i.to_string().into_bytes()
}
fn blank(x: u8) -> bool {
    x.is_ascii_whitespace()
}
fn strip(mut a: &[u8]) -> &[u8] {
    while a.first().is_some_and(|&b| blank(b)) {
        a = &a[1..]
    }
    while a.last().is_some_and(|&b| blank(b)) {
        a = &a[..a.len() - 1]
    }
    a
}
fn int(a: &[u8]) -> Option<i64> {
    String::from_utf8(strip(a).to_vec())
        .ok()?
        .parse::<i64>()
        .ok()
}
fn val(a: &[u8]) -> i64 {
    int(a).unwrap_or(0)
}
fn chop(v: &[u8]) -> &[u8] {
    v.strip_suffix(b\"\\n\").unwrap_or(v)
}
fn delim(k: u8) -> &'static [u8] {
    match k {
        0 | 6 => b\" \",
        1 => b\"\\n\",
        2 => b\",\",
        3 => b\"\\t\",
        4 => b\":\",
        5 => b\"|\",
        7 => b\"/\",
        8 => b\"=\",
        9 => b\";\",
        10 => b\"-\",
        11 => b\".\",
        12 => b\"_\",
        13 => b\"\",
        14 => b\", \",
        _ => b\" \",
    }
}
fn parts(v: &[u8], k: u8) -> Vec<&[u8]> {
    if v.is_empty() {
        return vec![];
    }
    if k == 13 {
        return v.chunks(1).take(100000).collect();
    }
    if k == 0 {
        return v
            .split(|&b| blank(b))
            .filter(|a| !a.is_empty())
            .take(100000)
            .collect();
    }
    if k == 15 {
        let mut r = vec![];
        let mut i = 0;
        while i < v.len() && r.len() < 100000 {
            if v[i].is_ascii_digit() || v[i] == 45 && v.get(i + 1).is_some_and(u8::is_ascii_digit) {
                let start = i;
                i += 1;
                while i < v.len() && v[i].is_ascii_digit() {
                    i += 1
                }
                r.push(&v[start..i]);
            } else {
                i += 1
            }
        }
        return r;
    }
    let sep = delim(k)[0];
    let iter = if k == 1 { chop(v) } else { v };
    let f = iter.split(|&b| b == sep).take(100000);
    if k == 14 {
        f.map(strip).collect()
    } else {
        f.collect()
    }
}
fn cat(mut x: V, y: &[u8]) -> V {
    if x.len() + y.len() <= CAP {
        x.extend_from_slice(y)
    }
    x
}
fn has(a: &[u8], b: &[u8]) -> bool {
    b.is_empty()
        || b.len() <= a.len() && a.windows(b.len()).take(20000000 / b.len()).any(|v| v == b)
}
fn lark_predicate(k: u8, a: &[u8], b: &[u8]) -> bool {
    match k {
        0 => a == b,
        1 => has(a, b),
        2 => a.starts_with(b),
        3 => a.ends_with(b),
        4 => val(a) < val(b),
        5 => val(a) > val(b),
        6 => int(a).is_some(),
        7 => strip(a).is_empty(),
        8 => parts(a, 0).contains(&b),
        9 => val(a).wrapping_rem(if val(b) == 0 { 2 } else { val(b) }) == 0,
        10 => a < b,
        _ => false,
    }
}
fn calc(k: u8, a: i64, b: i64) -> i64 {
    match k {
        0 => a.wrapping_add(b),
        1 => a.wrapping_sub(b),
        2 => a.wrapping_mul(b),
        3 if b != 0 => a.wrapping_div(b),
        4 if b != 0 => a.wrapping_rem(b),
        5 => a.min(b),
        6 => a.max(b),
        7 => a ^ b,
        8 => a & b,
        9 => a | b,
        10 => a.wrapping_pow(b.clamp(0, 63) as u32),
        11 if b != 0 => a.wrapping_rem_euclid(b),
        12 => a.wrapping_sub(b).wrapping_abs(),
        _ => 0,
    }
}
fn reduce(k: u8, a: &[u8]) -> V {
    let ns: Vec<i64> = parts(a, 15).into_iter().filter_map(int).collect();
    let s = ns.iter().fold(0i64, |t, &v| t.wrapping_add(v));
    number(match k {
        0 => s,
        1 => ns.iter().fold(1i64, |t, &v| t.wrapping_mul(v)),
        2 => *ns.iter().min().unwrap_or(&0),
        3 => *ns.iter().max().unwrap_or(&0),
        4 => ns.len() as i64,
        5 => s / (ns.len().max(1) as i64),
        6 => ns.iter().fold(0, |t, &v| t ^ v),
        7 => ns
            .iter()
            .fold(0i64, |t, &v| t.wrapping_add(v.wrapping_mul(v))),
        8 => ns.iter().enumerate().fold(0i64, |t, (i, &v)| {
            t.wrapping_add(v.wrapping_mul(i as i64 + 1))
        }),
        _ => ns.iter().copied().collect::<BTreeSet<_>>().len() as i64,
    })
}
fn counted(k: u8, a: &[u8]) -> V {
    if k == 19 {
        return number(a.iter().map(|&b| b as i64).sum());
    }
    if k == 20 {
        return number(a.iter().fold(0, |x, y| x ^ y) as i64);
    }
    let z = match k {
        16 => a.len(),
        17 => a.iter().filter(|&&b| b == 10).count(),
        18 => String::from_utf8_lossy(a).chars().count(),
        21 => parts(a, 0).into_iter().collect::<BTreeSet<_>>().len(),
        22 => parts(a, 1).into_iter().collect::<BTreeSet<_>>().len(),
        23 => a.iter().filter(|b| b.is_ascii_digit()).count(),
        24 => a.iter().filter(|b| !blank(**b)).count(),
        _ => parts(a, k).len(),
    };
    number(z as i64)
}
fn change(k: u8, a: &[u8]) -> V {
    match k {
        0 => strip(a).to_vec(),
        1 => a.to_ascii_uppercase(),
        2 => a.to_ascii_lowercase(),
        3 => a.iter().copied().rev().collect(),
        4 => chop(a).to_vec(),
        5 => a.iter().copied().filter(|&b| !blank(b)).collect(),
        6 => a.iter().copied().filter(u8::is_ascii_digit).collect(),
        7 => a.iter().copied().filter(u8::is_ascii_alphabetic).collect(),
        8 => a
            .iter()
            .copied()
            .filter(u8::is_ascii_alphanumeric)
            .collect(),
        9 => {
            let mut r = a.to_vec();
            let mut t = true;
            for b in &mut r {
                let was = blank(*b);
                *b = if t {
                    b.to_ascii_uppercase()
                } else {
                    b.to_ascii_lowercase()
                };
                t = was
            }
            r
        }
        10 => {
            let mut r = a.to_vec();
            r.sort_unstable();
            r
        }
        11 => a
            .iter()
            .copied()
            .map(|b| {
                if b.is_ascii_uppercase() {
                    b + 32
                } else {
                    b.to_ascii_uppercase()
                }
            })
            .collect(),
        12 => String::from_utf8_lossy(a)
            .chars()
            .rev()
            .collect::<String>()
            .into_bytes(),
        13 => number(val(a).wrapping_abs()),
        14 => number(val(a).wrapping_neg()),
        15 => number(val(a)),
        16 => format!(\"{:x}\", val(a)).into_bytes(),
        17 => format!(\"{:b}\", val(a)).into_bytes(),
        18 => number(i64::from_str_radix(&String::from_utf8_lossy(strip(a)), 16).unwrap_or(0)),
        19 => number(i64::from_str_radix(&String::from_utf8_lossy(strip(a)), 2).unwrap_or(0)),
        20 => {
            let h = b\"0123456789abcdef\";
            a.iter()
                .take(CAP / 2)
                .flat_map(|b| [h[(b / 16) as usize], h[(b % 16) as usize]])
                .collect()
        }
        21 => a
            .chunks_exact(2)
            .filter_map(|p| u8::from_str_radix(&String::from_utf8_lossy(p), 16).ok())
            .collect(),
        22 => a
            .iter()
            .copied()
            .map(|b| {
                if b.is_ascii_alphabetic() {
                    let l = if b < 97 { 65 } else { 97 };
                    l + (b - l + 13) % 26
                } else {
                    b
                }
            })
            .collect(),
        23 => a.iter().copied().filter(|&b| b != 13).collect(),
        24 => a
            .iter()
            .copied()
            .map(|b| if b.is_ascii_alphanumeric() { b } else { 32 })
            .collect(),
        25 => {
            let mut r = a.to_vec();
            r.dedup();
            r
        }
        26 => {
            let mut t = BTreeSet::new();
            a.iter().copied().filter(|b| t.insert(*b)).collect()
        }
        27 => a
            .iter()
            .map(|b| number(*b as i64))
            .collect::<Vec<_>>()
            .join(&32),
        28 => parts(a, 0).iter().map(|s| val(s) as u8).collect(),
        _ => a.to_vec(),
    }
}
fn seq(k: u8, a: &[u8]) -> V {
    let d = k / 16;
    let mut t = parts(a, d);
    match k % 16 {
        0 => t.reverse(),
        1 => t.sort(),
        2 => {
            t.sort();
            t.reverse()
        }
        3 => {
            t.sort();
            t.dedup()
        }
        4 => t.dedup(),
        5 => {
            let mut set = BTreeSet::new();
            t.retain(|b| set.insert(*b));
        }
        6 => t.sort_by_cached_key(|b| val(b)),
        7 => t.sort_by_cached_key(|b| val(b).wrapping_neg()),
        8 => t.sort_by_key(|b| b.len()),
        9 => t.sort_by_cached_key(|b| b.to_ascii_lowercase()),
        10 => t.retain(|b| !strip(b).is_empty()),
        11 => {
            if !t.is_empty() {
                t.remove(0);
            }
        }
        12 => {
            t.pop();
        }
        13 => {
            if !t.is_empty() {
                t.rotate_left(1)
            }
        }
        14 => {
            if !t.is_empty() {
                t.rotate_right(1)
            }
        }
        _ => {}
    }
    t.join(delim(d))
}
fn unary(op: u8, k: u8, a: &[u8], x: &Input) -> V {
    match op {
        10 => x
            .files
            .get(String::from_utf8_lossy(a).as_ref())
            .cloned()
            .unwrap_or_default(),
        11 => change(k, a),
        12 => counted(k, a),
        13 => reduce(k, a),
        14 => {
            let t = parts(a, k / 16);
            let i = (k % 16) as usize;
            let j = if i < 12 {
                i
            } else {
                t.len().saturating_sub(16 - i)
            };
            t.get(j).copied().unwrap_or_default().to_vec()
        }
        15 => seq(k, a),
        16 => parts(a, k / 16).join(delim(k % 16)),
        17 => a[..(k as usize).min(a.len())].to_vec(),
        18 => a[a.len().saturating_sub(k as usize)..].to_vec(),
        19 => a[(k as usize).min(a.len())..].to_vec(),
        20 => a[..a.len().saturating_sub(k as usize)].to_vec(),
        21 => vec![x.files.contains_key(String::from_utf8_lossy(a).as_ref()) as u8],
        22 => vec![(a != [1]) as u8],
        23 => a.iter().map(|b| b ^ k).collect(),
        24 => a.iter().map(|b| b.wrapping_add(k)).collect(),
        25 => a
            .iter()
            .map(|&b| {
                if b.is_ascii_alphabetic() {
                    let l = if b < 97 { 65 } else { 97 };
                    l + (b - l + k % 26) % 26
                } else {
                    b
                }
            })
            .collect(),
        26 => format!(\"{:0w$}\", val(a), w = k as usize).into_bytes(),
        27 => vec![(x.argv.iter().any(|v| v.as_bytes() == a)) as u8],
        28 => a.iter().copied().filter(|&b| b != k).collect(),
        29 => number(a.iter().filter(|&&b| b == k).count() as i64),
        30 => vec![val(a) as u8],
        31 => a.iter().copied().take_while(|&b| b != k).collect(),
        32 => a.splitn(2, |&b| b == k).nth(1).unwrap_or_default().to_vec(),
        36 => {
            let mut p = a.split(|&b| b == k).filter(|v| !v.is_empty());
            p.next_back().unwrap_or_default().to_vec()
        }
        35 => {
            if a.is_empty() {
                vec![]
            } else {
                cat(a.to_vec(), &[k])
            }
        }
        _ => vec![],
    }
}
fn binary(op: u8, k: u8, a: &[u8], b: &[u8]) -> V {
    match op {
        64 => cat(a.to_vec(), b),
        65 => number(calc(k, val(a), val(b))),
        66 => vec![lark_predicate(k, a, b) as u8],
        67 => a.repeat(
            (val(b).max(0) as usize)
                .min(CAP / a.len().max(1))
                .min(65536),
        ),
        68 | 69 | 70 => {
            let d = k / 16;
            let rows = parts(a, d);
            let h = k % 16;
            let mut out = vec![];
            for r in rows {
                let yes = lark_predicate(h % 8, r, b);
                if yes == (h < 8) {
                    out.push(r)
                }
            }
            if op == 68 {
                out.join(delim(d))
            } else if op == 69 {
                number(out.len() as i64)
            } else {
                out.first().copied().unwrap_or_default().to_vec()
            }
        }
        71 | 72 => {
            let t = parts(a, k / 16);
            let i = val(b).clamp(0, t.len() as i64) as usize;
            if op == 71 {
                t[..i].join(delim(k % 16))
            } else {
                t[i..].join(delim(k % 16))
            }
        }
        73 | 74 | 75 => {
            let d = delim(k)[0];
            let mut keep = vec![];
            for row in parts(a, 1) {
                let mut it = row.splitn(2, |&z| z == d);
                if it.next() == Some(b) {
                    if op == 73 {
                        return it.next().unwrap_or_default().to_vec();
                    }
                    if op == 74 {
                        return row.to_vec();
                    }
                } else {
                    keep.push(row)
                }
            }
            if op == 75 {
                keep.join(&10)
            } else {
                vec![]
            }
        }
        76 => {
            let n = (val(b) as usize).min(a.len());
            a[..n].to_vec()
        }
        77 => {
            let n = (val(b) as usize).min(a.len());
            a[n..].to_vec()
        }
        78 => parts(a, k).join(if b.len() * (a.len().min(100000) + 1) < CAP {
            b
        } else {
            b\"\"
        }),
        83 => {
            if a.is_empty() {
                b.to_vec()
            } else {
                a.to_vec()
            }
        }
        79 => {
            let t = parts(a, k / 16);
            let i = val(b).wrapping_sub((k % 16) as i64) as usize;
            t.get(i).copied().unwrap_or_default().to_vec()
        }
        _ => vec![],
    }
}
fn lark_execute(p: &[u8], x: &Input, row: &[u8], idx: usize, fuel: &mut usize) -> V {
    if p.is_empty() || *fuel == 0 {
        return vec![];
    }
    *fuel -= 1;
    let op = p[0];
    let k = p.get(1).copied().unwrap_or(0);
    let n = k as usize;
    let mut s = p.get(2..).unwrap_or_default();
    let z = match op {
        0 => p[1..].to_vec(),
        1 => x.stdin.clone(),
        2 => x
            .argv
            .get(n)
            .map(|v| v.as_bytes().to_vec())
            .unwrap_or_default(),
        3 => x
            .argv
            .iter()
            .rev()
            .nth(n)
            .map(|v| v.as_bytes().to_vec())
            .unwrap_or_default(),
        4 => x
            .files
            .keys()
            .nth(n)
            .map(|v| v.as_bytes().to_vec())
            .unwrap_or_default(),
        5 => x.files.values().nth(n).cloned().unwrap_or_default(),
        6 => row.to_vec(),
        7 => number(idx as i64 + n as i64),
        8 => x
            .files
            .keys()
            .map(|v| v.as_bytes())
            .collect::<Vec<_>>()
            .join(delim(k)),
        9 => x
            .argv
            .iter()
            .skip((k / 16) as usize)
            .map(|v| v.as_bytes())
            .collect::<Vec<_>>()
            .join(delim(k % 16)),
        33 => number(x.argv.len() as i64 - n as i64),
        34 => number(x.files.len() as i64),
        10..=63 => unary(op, k, &lark_execute(s, x, row, idx, fuel), x),
        _ => {
            let l = piece(&mut s);
            let a = lark_execute(l, x, row, idx, fuel);
            if op == 84 {
                let mut bins: BTreeMap<V, Vec<&[u8]>> = BTreeMap::new();
                for (i, line) in parts(&a, k).into_iter().enumerate() {
                    if *fuel == 0 {
                        break;
                    }
                    bins.entry(lark_execute(s, x, line, i, fuel))
                        .or_default()
                        .push(line);
                }
                let mut result = vec![];
                for (mut key, items) in bins {
                    if result.len() + key.len() + 30 > CAP {
                        break;
                    }
                    if !result.is_empty() {
                        result.push(10)
                    }
                    key.push(9);
                    key.extend(number(items.len() as i64));
                    key.push(9);
                    result.extend(key);
                    result.extend(items.join(&32))
                }
                result.truncate(CAP);
                result
            } else if op == 85 {
                let mut acc = None;
                let mut result = vec![];
                for (i, line) in parts(&a, k / 16).into_iter().enumerate() {
                    if *fuel == 0 || result.len() + line.len() + 24 > CAP {
                        break;
                    }
                    let b = val(&lark_execute(s, x, line, i, fuel));
                    let t = acc.map_or(b, |v| calc(k % 16, v, b));
                    acc = Some(t);
                    if i > 0 {
                        result.push(10)
                    }
                    result.extend(line);
                    result.push(9);
                    result.extend(number(t));
                }
                result
            } else if op == 86 {
                s = s.get(2..).unwrap_or_default();
                let needle = lark_execute(piece(&mut s), x, row, idx, fuel);
                let sub = lark_execute(s, x, row, idx, fuel);
                let mut r = vec![];
                let mut i = 0;
                while i < a.len() && r.len() < CAP {
                    if !needle.is_empty() && needle.len() <= 1024 && a[i..].starts_with(&needle) {
                        if r.len() + sub.len() > CAP {
                            break;
                        }
                        r.extend(&sub);
                        i += needle.len();
                    } else {
                        r.push(a[i]);
                        i += 1
                    }
                }
                r
            } else if op == 81 {
                let mut out = vec![];
                for (i, line) in parts(&a, k).into_iter().enumerate() {
                    if *fuel == 0 {
                        break;
                    }
                    if lark_execute(s, x, line, i, fuel) == [1] {
                        out.push(line)
                    }
                }
                out.join(delim(k))
            } else if op == 82 {
                let mut out = vec![];
                for (i, line) in parts(&a, k / 16).into_iter().enumerate() {
                    if *fuel == 0 {
                        break;
                    }
                    let key = lark_execute(s, x, line, i, fuel);
                    out.push((key, line));
                }
                out.sort_by(|a, b| {
                    let cmp = if k % 2 == 1 {
                        val(&a.0).cmp(&val(&b.0))
                    } else {
                        a.0.cmp(&b.0)
                    };
                    if k % 16 >= 2 {
                        cmp.reverse()
                    } else {
                        cmp
                    }
                });
                out.into_iter()
                    .map(|(_, v)| v)
                    .collect::<Vec<_>>()
                    .join(delim(k / 16))
            } else if op == 80 {
                let mut r = vec![];
                for (i, line) in parts(&a, k / 16).into_iter().enumerate() {
                    if *fuel == 0 {
                        break;
                    }
                    let t = lark_execute(s, x, line, i, fuel);
                    if r.len() + t.len() + 2 > CAP {
                        break;
                    }
                    if i > 0 {
                        r.extend(delim(k % 16))
                    }
                    r.extend(t)
                }
                r
            } else {
                let b = lark_execute(s, x, row, idx, fuel);
                binary(op, k, &a, &b)
            }
        }
    };
    *fuel = fuel.saturating_sub(z.len() / 16);
    z
}
fn predict(m: &Forest, x: &Input) -> Output {
    let mut fuel = 3000000;
    let mut ev = |p: &[u8]| lark_execute(p, x, &[], 0, &mut fuel);
    let mut out = Output {
        files: x.files.clone(),
        ..Output::default()
    };
    for (g, a) in m {
        if a.len() < 3 || !g.iter().all(|p| ev(p) == [1]) {
            continue;
        }
        out.exit_code = val(&ev(&a[0])) as i32;
        out.stdout = ev(&a[1]);
        out.stderr = ev(&a[2]);
        for pair in a[3..].chunks_exact(2) {
            let path = String::from_utf8_lossy(&ev(&pair[0])).into_owned();
            if pair[1].is_empty() {
                out.files.remove(&path);
            } else if !path.is_empty() {
                out.files.insert(path, ev(&pair[1]));
            }
        }
        break;
    }
    out
}
fn read_act(s: &mut &[u8]) -> Act {
    let mut a = piece(s);
    let mut r = vec![];
    while !a.is_empty() {
        r.push(piece(&mut a).to_vec())
    }
    r
}
fn read_tree(s: &mut &[u8]) -> Forest {
    let mut a = piece(s);
    let mut r = vec![];
    while !a.is_empty() {
        r.push((read_act(&mut a), read_act(&mut a)))
    }
    r
}
";
const TAIL: &str = "fn run(x: Input) -> Output {
    let packed = PACKED;
    let key = x.argv.first().map(String::as_bytes).unwrap_or_default();
    let mut data = packed.as_slice();
    while !data.is_empty() {
        let name = piece(&mut data);
        if name == key {
            return predict(&read_tree(&mut data), &x);
        }
        piece(&mut data);
    }
    Output {
        files: x.files,
        ..Output::default()
    }
}
";
