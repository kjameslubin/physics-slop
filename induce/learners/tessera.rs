// Tessera: Neural-Symbolic Compositional Executable Learner
// Pure Rust 2021 (prelude + harness types only).

const ENABLE_NEURAL_GUIDANCE: bool = true;

const STATIC_DIM: usize = 80;
const DYN_DIM: usize = 64;
const HIDDEN_DIM: usize = 64;
const NUM_FAMILIES: usize = 10;
const NUM_OPS: usize = 32;
const FLAG_TOK_DIM: usize = 24;
const FLAG_HID_DIM: usize = 40;
const NUM_FLAG_ROLES: usize = 40;
const MAX_PROTOS: usize = 96;
const MAX_REPLAY: usize = 220;
const MAX_MACROS: usize = 64;
const MEM_MAGIC: &[u8; 4] = b"TSR1";

// =========================================================================
// SECTION 1: PRNG, BINARY CODEC, UTILITIES & REQUEST SANITIZER
// =========================================================================

struct Rng {
    s: u64,
}
impl Rng {
    fn new(seed: u64) -> Self {
        Self {
            s: seed ^ 0x9E37_79B9_7F4A_7C15,
        }
    }
    fn next_u64(&mut self) -> u64 {
        self.s = self.s.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u64 << 24) as f32)
    }
    fn next_signed(&mut self) -> f32 {
        self.next_f32() * 2.0 - 1.0
    }
}

fn fnv1a_bytes(b: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &x in b {
        h ^= x as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn sigmoid_f32(x: f32) -> f32 {
    if x >= 0.0 {
        let e = (-x).exp();
        1.0 / (1.0 + e)
    } else {
        let e = x.exp();
        e / (1.0 + e)
    }
}

fn silu_f32(x: f32) -> f32 {
    x * sigmoid_f32(x)
}

fn silu_deriv(x: f32) -> f32 {
    let s = sigmoid_f32(x);
    s * (1.0 + x * (1.0 - s))
}

fn softmax_vec(logits: &[f32]) -> Vec<f32> {
    if logits.is_empty() {
        return Vec::new();
    }
    let mut m = logits[0];
    for &v in logits {
        if v > m {
            m = v;
        }
    }
    let mut out = Vec::with_capacity(logits.len());
    let mut sum = 0.0f32;
    for &v in logits {
        let e = (v - m).exp();
        out.push(e);
        sum += e;
    }
    if sum > 0.0 {
        for v in &mut out {
            *v /= sum;
        }
    }
    out
}

fn cosine_sim(a: &[f32], b: &[f32]) -> f32 {
    let n = a.len().min(b.len());
    let mut dot = 0.0f32;
    let mut na = 0.0f32;
    let mut nb = 0.0f32;
    for i in 0..n {
        dot += a[i] * b[i];
        na += a[i] * a[i];
        nb += b[i] * b[i];
    }
    let denom = na.sqrt() * nb.sqrt();
    if denom < 1e-8 {
        0.0
    } else {
        (dot / denom).max(-1.0).min(1.0)
    }
}

fn sanitize_request(req: &Input) -> Option<Input> {
    if req.argv.is_empty() || req.argv.len() > 256 {
        return None;
    }
    let mut argv_bytes = 0usize;
    for a in &req.argv {
        if a.as_bytes().contains(&0) {
            return None;
        }
        argv_bytes += a.len();
    }
    if argv_bytes > 65536 || req.stdin.len() > 65536 || req.files.len() > 512 {
        return None;
    }
    let mut total_f = 0usize;
    for (p, data) in &req.files {
        if !is_valid_rel_path(p) {
            return None;
        }
        total_f += data.len();
    }
    if total_f > 4 * 1024 * 1024 {
        return None;
    }
    Some(req.clone())
}

fn is_valid_rel_path(p: &str) -> bool {
    if p.is_empty() || p.len() > 1024 || p.starts_with('/') || p.ends_with('/') {
        return false;
    }
    if p.bytes().any(|b| b < 0x20 || b == 0x7f) {
        return false;
    }
    let mut count = 0usize;
    for comp in p.split('/') {
        count += 1;
        if count > 32 || comp.is_empty() || comp == "." || comp == ".." {
            return false;
        }
    }
    true
}

fn bytes_to_lossy_str(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn split_lines_lossless(data: &[u8]) -> Vec<Vec<u8>> {
    if data.is_empty() {
        return Vec::new();
    }
    let mut res = Vec::new();
    let mut start = 0usize;
    let n = data.len();
    for i in 0..n {
        if data[i] == b'\n' {
            let mut end = i;
            if end > start && data[end - 1] == b'\r' {
                end -= 1;
            }
            res.push(data[start..end].to_vec());
            start = i + 1;
        }
    }
    if start < n {
        res.push(data[start..n].to_vec());
    }
    res
}

fn trim_ascii_bytes(b: &[u8]) -> &[u8] {
    let mut s = 0usize;
    let mut e = b.len();
    while s < e && b[s].is_ascii_whitespace() {
        s += 1;
    }
    while e > s && b[e - 1].is_ascii_whitespace() {
        e -= 1;
    }
    &b[s..e]
}

fn parse_i64_bytes(b: &[u8]) -> Option<i64> {
    let t = trim_ascii_bytes(b);
    if t.is_empty() {
        return None;
    }
    String::from_utf8(t.to_vec()).ok()?.parse::<i64>().ok()
}

fn parse_i64_str(s: &str) -> Option<i64> {
    s.trim().parse::<i64>().ok()
}

fn parse_ints_whitespace(data: &[u8]) -> Vec<i64> {
    let s = bytes_to_lossy_str(data);
    let mut out = Vec::new();
    for tok in s.split_whitespace() {
        if let Ok(v) = tok.parse::<i64>() {
            out.push(v);
        }
    }
    out
}

fn split_on_bytes(hay: &[u8], delim: &[u8]) -> Vec<Vec<u8>> {
    if delim.is_empty() {
        return vec![hay.to_vec()];
    }
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut start = 0usize;
    let dlen = delim.len();
    while i + dlen <= hay.len() {
        if &hay[i..i + dlen] == delim {
            out.push(hay[start..i].to_vec());
            i += dlen;
            start = i;
        } else {
            i += 1;
        }
    }
    out.push(hay[start..].to_vec());
    out
}

fn split_once_bytes(hay: &[u8], delim: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    if delim.is_empty() || hay.len() < delim.len() {
        return None;
    }
    let dlen = delim.len();
    for i in 0..=(hay.len() - dlen) {
        if &hay[i..i + dlen] == delim {
            return Some((hay[..i].to_vec(), hay[i + dlen..].to_vec()));
        }
    }
    None
}

fn contains_bytes(hay: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    if hay.len() < needle.len() {
        return false;
    }
    for i in 0..=(hay.len() - needle.len()) {
        if &hay[i..i + needle.len()] == needle {
            return true;
        }
    }
    false
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn decode_hex_bytes(data: &[u8]) -> Option<Vec<u8>> {
    let mut clean = Vec::with_capacity(data.len());
    for &b in data {
        if !b.is_ascii_whitespace() {
            clean.push(b);
        }
    }
    if clean.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(clean.len() / 2);
    let mut i = 0;
    while i < clean.len() {
        let hi = hex_val(clean[i])?;
        let lo = hex_val(clean[i + 1])?;
        out.push((hi << 4) | lo);
        i += 2;
    }
    Some(out)
}

fn encode_hex_bytes(data: &[u8], upper: bool, trailing_nl: bool) -> Vec<u8> {
    let lut = if upper {
        b"0123456789ABCDEF"
    } else {
        b"0123456789abcdef"
    };
    let mut out = Vec::with_capacity(data.len() * 2 + if trailing_nl { 1 } else { 0 });
    for &b in data {
        out.push(lut[(b >> 4) as usize]);
        out.push(lut[(b & 0x0f) as usize]);
    }
    if trailing_nl {
        out.push(b'\n');
    }
    out
}

fn gcd_i64(mut a: i64, mut b: i64) -> i64 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn lcm_i64(a: i64, b: i64) -> i64 {
    let aa = a.abs();
    let bb = b.abs();
    if aa == 0 || bb == 0 {
        return 0;
    }
    let g = gcd_i64(aa, bb);
    (aa / g).saturating_mul(bb)
}

// Binary writer & reader for memory serialization
struct BinWriter {
    buf: Vec<u8>,
}
impl BinWriter {
    fn new() -> Self {
        Self { buf: Vec::new() }
    }
    fn u8(&mut self, v: u8) {
        self.buf.push(v);
    }
    fn bool(&mut self, v: bool) {
        self.buf.push(if v { 1 } else { 0 });
    }
    fn u32(&mut self, v: u32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }
    fn i32(&mut self, v: i32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }
    fn i64(&mut self, v: i64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }
    fn u64(&mut self, v: u64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }
    fn f32(&mut self, v: f32) {
        self.buf.extend_from_slice(&v.to_bits().to_le_bytes());
    }
    fn bytes(&mut self, b: &[u8]) {
        self.u32(b.len() as u32);
        self.buf.extend_from_slice(b);
    }
    fn str(&mut self, s: &str) {
        self.bytes(s.as_bytes());
    }
    fn f32_slice(&mut self, v: &[f32]) {
        self.u32(v.len() as u32);
        for &x in v {
            self.f32(x);
        }
    }
}

struct BinReader<'a> {
    data: &'a [u8],
    pos: usize,
}
impl<'a> BinReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }
    fn u8(&mut self) -> Option<u8> {
        if self.pos >= self.data.len() {
            return None;
        }
        let v = self.data[self.pos];
        self.pos += 1;
        Some(v)
    }
    fn bool(&mut self) -> Option<bool> {
        Some(self.u8()? != 0)
    }
    fn u32(&mut self) -> Option<u32> {
        if self.pos + 4 > self.data.len() {
            return None;
        }
        let mut a = [0u8; 4];
        a.copy_from_slice(&self.data[self.pos..self.pos + 4]);
        self.pos += 4;
        Some(u32::from_le_bytes(a))
    }
    fn i32(&mut self) -> Option<i32> {
        Some(self.u32()? as i32)
    }
    fn i64(&mut self) -> Option<i64> {
        if self.pos + 8 > self.data.len() {
            return None;
        }
        let mut a = [0u8; 8];
        a.copy_from_slice(&self.data[self.pos..self.pos + 8]);
        self.pos += 8;
        Some(i64::from_le_bytes(a))
    }
    fn u64(&mut self) -> Option<u64> {
        Some(self.i64()? as u64)
    }
    fn f32(&mut self) -> Option<f32> {
        Some(f32::from_bits(self.u32()?))
    }
    fn bytes(&mut self) -> Option<Vec<u8>> {
        let n = self.u32()? as usize;
        if n > 2_000_000 || self.pos + n > self.data.len() {
            return None;
        }
        let v = self.data[self.pos..self.pos + n].to_vec();
        self.pos += n;
        Some(v)
    }
    fn str(&mut self) -> Option<String> {
        String::from_utf8(self.bytes()?).ok()
    }
    fn f32_vec(&mut self) -> Option<Vec<f32>> {
        let n = self.u32()? as usize;
        if n > 200_000 {
            return None;
        }
        let mut v = Vec::with_capacity(n);
        for _ in 0..n {
            v.push(self.f32()?);
        }
        Some(v)
    }
}

// =========================================================================
// SECTION 2: DOMAIN-GENERAL STATIC & DYNAMIC FEATURE EXTRACTION
// =========================================================================

fn hash_token_vec(tok: &str, dim: usize) -> Vec<f32> {
    let mut v = vec![0.0f32; dim];
    let b = tok.as_bytes();
    if b.is_empty() || dim == 0 {
        return v;
    }
    // Whole token + char 1/2/3-grams (preserve exact case for CLI flags like -u vs -U!)
    let keep_case = b[0] == b'-';
    let norm_c = |c: u8| -> u8 { if keep_case { c } else { c.to_ascii_lowercase() } };
    let h_full = fnv1a_bytes(b);
    let idx0 = (h_full as usize) % dim;
    let sgn0 = if (h_full >> 63) == 0 { 1.0 } else { -1.0 };
    v[idx0] += 1.5 * sgn0;
    for &c in b {
        let h = fnv1a_bytes(&[b'1', norm_c(c)]);
        let idx = (h as usize) % dim;
        let sgn = if (h >> 63) == 0 { 1.0 } else { -1.0 };
        v[idx] += 0.5 * sgn;
    }
    if b.len() >= 2 {
        for i in 0..(b.len() - 1) {
            let g = [b'2', norm_c(b[i]), norm_c(b[i + 1])];
            let h = fnv1a_bytes(&g);
            let idx = (h as usize) % dim;
            let sgn = if (h >> 63) == 0 { 1.0 } else { -1.0 };
            v[idx] += 0.8 * sgn;
        }
    }
    if b.len() >= 3 {
        for i in 0..(b.len() - 2) {
            let g = [
                b'3',
                norm_c(b[i]),
                norm_c(b[i + 1]),
                norm_c(b[i + 2]),
            ];
            let h = fnv1a_bytes(&g);
            let idx = (h as usize) % dim;
            let sgn = if (h >> 63) == 0 { 1.0 } else { -1.0 };
            v[idx] += 0.7 * sgn;
        }
    }
    // L2 normalize
    let mut norm = 0.0f32;
    for &x in &v {
        norm += x * x;
    }
    let norm = norm.sqrt();
    if norm > 1e-6 {
        for x in &mut v {
            *x /= norm;
        }
    }
    v
}

fn looks_like_flag(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() < 2 || b[0] != b'-' {
        return false;
    }
    // Exclude negative numbers like "-5" or "-12"
    if b[1].is_ascii_digit() {
        return false;
    }
    true
}

fn looks_like_path(s: &str) -> bool {
    if s.is_empty() || looks_like_flag(s) || parse_i64_str(s).is_some() {
        return false;
    }
    s.contains('.') || s.contains('/')
}

fn extract_static_features(exe_name: &str, examples: &[Input], n_exes_in_run: usize) -> Vec<f32> {
    let mut f = vec![0.0f32; STATIC_DIM];
    // [0..24]: executable name hashed ngrams (downweighted slightly so renamed exes still transfer!)
    let name_h = hash_token_vec(exe_name, 24);
    for i in 0..24 {
        f[i] = name_h[i] * 0.45;
    }

    if examples.is_empty() {
        return f;
    }
    let n = examples.len() as f32;
    let mut flag_bag = vec![0.0f32; 24];
    let mut sum_arity = 0.0f32;
    let mut max_arity = 0.0f32;
    let mut any_flag = 0.0f32;
    let mut any_val_flag = 0.0f32;
    let mut int_arg_frac = 0.0f32;
    let mut path_arg_frac = 0.0f32;
    let mut arg_in_files = 0.0f32;
    let mut has_files = 0.0f32;
    let mut file_kv = 0.0f32;
    let mut file_int_lines = 0.0f32;
    let mut file_has_dir = 0.0f32;
    let mut stdin_nonempty = 0.0f32;
    let mut stdin_multiline = 0.0f32;
    let mut stdin_delim_hits = [0.0f32; 5]; // , : \t ; |
    let mut arg1_set: BTreeSet<String> = BTreeSet::new();
    let mut arg1_word_like = 0.0f32;

    let mut sum_log_len = 0.0f32;
    let mut digit_rate = 0.0f32;
    let mut alpha_rate = 0.0f32;
    let mut upper_rate = 0.0f32;
    let mut lower_rate = 0.0f32;
    let mut space_rate = 0.0f32;
    let mut trim_ws_rate = 0.0f32;
    let mut blank_line_rate = 0.0f32;
    let mut dup_line_rate = 0.0f32;
    let mut all_int_stdin = 0.0f32;
    let mut hex_like_stdin = 0.0f32;
    let mut rle_run_stdin = 0.0f32;
    let mut multi_col_stdin = 0.0f32;
    let mut file_kv_delim_eq = 0.0f32;

    for ex in examples {
        let arity = ex.argv.len().saturating_sub(1);
        sum_arity += arity as f32;
        if arity as f32 > max_arity {
            max_arity = arity as f32;
        }
        let mut ex_flag = false;
        let mut ex_vflag = false;
        let mut ex_int = 0usize;
        let mut ex_path = 0usize;
        let mut ex_match_file = false;

        if let Some(a1) = ex.argv.get(1) {
            if !looks_like_flag(a1) && parse_i64_str(a1).is_none() && !looks_like_path(a1) {
                arg1_set.insert(a1.clone());
                arg1_word_like += 1.0;
                let th = hash_token_vec(a1, 24);
                for j in 0..24 {
                    flag_bag[j] += th[j] * 0.7;
                }
            }
        }
        for i in 1..ex.argv.len() {
            let a = &ex.argv[i];
            if looks_like_flag(a) {
                ex_flag = true;
                let th = hash_token_vec(a, 24);
                for j in 0..24 {
                    flag_bag[j] += th[j];
                }
                if a.contains('=') {
                    ex_vflag = true;
                } else if i + 1 < ex.argv.len()
                    && !looks_like_flag(&ex.argv[i + 1])
                    && !ex.files.contains_key(&ex.argv[i + 1])
                {
                    ex_vflag = true;
                }
            } else {
                if parse_i64_str(a).is_some() {
                    ex_int += 1;
                }
                if looks_like_path(a) {
                    ex_path += 1;
                }
                if ex.files.contains_key(a) {
                    ex_match_file = true;
                }
            }
        }
        if ex_flag {
            any_flag += 1.0;
        }
        if ex_vflag {
            any_val_flag += 1.0;
        }
        if arity > 0 {
            int_arg_frac += (ex_int as f32) / (arity as f32);
            path_arg_frac += (ex_path as f32) / (arity as f32);
        }
        if ex_match_file {
            arg_in_files += 1.0;
        }

        if !ex.files.is_empty() {
            has_files += 1.0;
            let mut kv_hit = false;
            let mut eq_hit = false;
            let mut int_hit = false;
            let mut dir_hit = false;
            for (fp, data) in &ex.files {
                if fp.contains('/') {
                    dir_hit = true;
                }
                let lines = split_lines_lossless(data);
                if !lines.is_empty() {
                    let all_i = lines.iter().all(|l| parse_i64_bytes(l).is_some());
                    if all_i {
                        int_hit = true;
                    }
                    let kv_c = lines
                        .iter()
                        .filter(|l| {
                            l.contains(&b'=')
                                || l.contains(&b':')
                                || l.contains(&b'\t')
                                || l.contains(&b',')
                                || l.contains(&b'|')
                        })
                        .count();
                    if kv_c * 2 >= lines.len() {
                        kv_hit = true;
                    }
                    if lines.iter().any(|l| l.contains(&b'=')) {
                        eq_hit = true;
                    }
                }
            }
            if kv_hit {
                file_kv += 1.0;
            }
            if eq_hit {
                file_kv_delim_eq += 1.0;
            }
            if int_hit {
                file_int_lines += 1.0;
            }
            if dir_hit {
                file_has_dir += 1.0;
            }
        }

        if !ex.stdin.is_empty() {
            stdin_nonempty += 1.0;
            sum_log_len += (1.0 + ex.stdin.len() as f32).ln() / 10.0;
            let sl = ex.stdin.len() as f32;
            let mut nd = 0usize;
            let mut na = 0usize;
            let mut nu = 0usize;
            let mut nl = 0usize;
            let mut ns = 0usize;
            let mut nhex = 0usize;
            let mut max_run = 1usize;
            let mut cur_run = 1usize;
            for idx in 0..ex.stdin.len() {
                let b = ex.stdin[idx];
                if b.is_ascii_digit() {
                    nd += 1;
                }
                if b.is_ascii_alphabetic() {
                    na += 1;
                }
                if b.is_ascii_uppercase() {
                    nu += 1;
                }
                if b.is_ascii_lowercase() {
                    nl += 1;
                }
                if b.is_ascii_whitespace() {
                    ns += 1;
                }
                if b.is_ascii_hexdigit() || b.is_ascii_whitespace() {
                    nhex += 1;
                }
                if idx > 0 && ex.stdin[idx] == ex.stdin[idx - 1] {
                    cur_run += 1;
                    if cur_run > max_run {
                        max_run = cur_run;
                    }
                } else {
                    cur_run = 1;
                }
            }
            digit_rate += nd as f32 / sl;
            alpha_rate += na as f32 / sl;
            upper_rate += nu as f32 / sl;
            lower_rate += nl as f32 / sl;
            space_rate += ns as f32 / sl;
            if nhex == ex.stdin.len() && ex.stdin.len() >= 4 {
                hex_like_stdin += 1.0;
            }
            if max_run >= 3 {
                rle_run_stdin += 1.0;
            }

            let lines = split_lines_lossless(&ex.stdin);
            if lines.len() >= 2 {
                stdin_multiline += 1.0;
            }
            let mut seen_l: BTreeSet<Vec<u8>> = BTreeSet::new();
            let mut has_dup = false;
            let mut has_blank = false;
            let mut has_trim = false;
            let delims = [b',', b':', b'\t', b';', b'|'];
            let mut d_counts = [0usize; 5];
            for l in &lines {
                if trim_ascii_bytes(l).is_empty() {
                    has_blank = true;
                }
                if trim_ascii_bytes(l).len() < l.len() {
                    has_trim = true;
                }
                let norm: Vec<u8> = trim_ascii_bytes(l)
                    .iter()
                    .map(|b| b.to_ascii_lowercase())
                    .collect();
                if !norm.is_empty() && !seen_l.insert(norm) {
                    has_dup = true;
                }
                for di in 0..5 {
                    if l.contains(&delims[di]) {
                        d_counts[di] += 1;
                    }
                }
            }
            if has_trim {
                trim_ws_rate += 1.0;
            }
            if has_blank {
                blank_line_rate += 1.0;
            }
            if has_dup {
                dup_line_rate += 1.0;
            }
            for di in 0..5 {
                if !lines.is_empty() && d_counts[di] * 2 >= lines.len() {
                    stdin_delim_hits[di] += 1.0;
                }
            }
            if d_counts.iter().any(|&c| !lines.is_empty() && c * 2 >= lines.len()) {
                multi_col_stdin += 1.0;
            }
            let s_lossy = bytes_to_lossy_str(&ex.stdin);
            let toks2: Vec<&str> = s_lossy.split_whitespace().collect();
            if !toks2.is_empty() && toks2.iter().all(|t| t.parse::<i64>().is_ok()) {
                all_int_stdin += 1.0;
            }
        }
    }

    // [24..48]: normalized bag of flag/subcmd tokens
    let mut bnorm = 0.0f32;
    for &x in &flag_bag {
        bnorm += x * x;
    }
    let bnorm = bnorm.sqrt();
    if bnorm > 1e-6 {
        for j in 0..24 {
            f[24 + j] = flag_bag[j] / bnorm;
        }
    }

    // [48..64]: argv & files structural stats
    f[48] = (sum_arity / n).min(6.0) / 6.0;
    f[49] = max_arity.min(8.0) / 8.0;
    f[50] = any_flag / n;
    f[51] = any_val_flag / n;
    f[52] = int_arg_frac / n;
    f[53] = path_arg_frac / n;
    f[54] = arg_in_files / n;
    f[55] = has_files / n;
    f[56] = file_kv / n;
    f[57] = file_int_lines / n;
    f[58] = file_has_dir / n;
    f[59] = stdin_nonempty / n;
    f[60] = stdin_multiline / n;
    f[61] = if arg1_set.len() >= 2 && arg1_word_like / n >= 0.7 {
        1.0
    } else {
        0.0
    };
    f[62] = (arg1_set.len() as f32).min(8.0) / 8.0;
    f[63] = file_kv_delim_eq / n;

    // [64..80]: stdin & delim stats
    f[64] = sum_log_len / n;
    f[65] = digit_rate / n;
    f[66] = alpha_rate / n;
    f[67] = upper_rate / n;
    f[68] = lower_rate / n;
    f[69] = space_rate / n;
    f[70] = trim_ws_rate / n;
    f[71] = blank_line_rate / n;
    f[72] = dup_line_rate / n;
    f[73] = all_int_stdin / n;
    f[74] = hex_like_stdin / n;
    f[75] = rle_run_stdin / n;
    f[76] = multi_col_stdin / n;
    f[77] = (stdin_delim_hits[0] + stdin_delim_hits[3]) / n; // , or ;
    f[78] = (stdin_delim_hits[1] + stdin_delim_hits[2] + stdin_delim_hits[4]) / n; // : \t |
    f[79] = (n_exes_in_run as f32).min(6.0) / 6.0;

    f
}

fn extract_dynamic_features(obs: &[(Input, Output)]) -> Vec<f32> {
    let mut f = vec![0.0f32; DYN_DIM];
    if obs.is_empty() {
        return f;
    }
    let n = obs.len() as f32;
    f[0] = 1.0;
    f[1] = (1.0 + n).ln() / 4.0;

    let mut ec0 = 0.0f32;
    let mut ec_pos = 0.0f32;
    let mut out_nonempty = 0.0f32;
    let mut err_nonempty = 0.0f32;
    let mut files_changed = 0.0f32;
    let mut files_created = 0.0f32;
    let mut files_deleted = 0.0f32;
    let mut out_eq_in = 0.0f32;
    let mut out_len_eq_in = 0.0f32;
    let mut out_len_2x_in = 0.0f32;
    let mut out_lines_eq = 0.0f32;
    let mut out_lines_lt = 0.0f32;
    let mut out_lines_1 = 0.0f32;

    let mut is_sorted_out = 0.0f32;
    let mut is_lower_out = 0.0f32;
    let mut is_upper_out = 0.0f32;
    let mut is_num_out = 0.0f32;
    let mut is_hex_out = 0.0f32;
    let mut is_kv_out = 0.0f32;
    let mut is_numbered_out = 0.0f32;
    let mut xor_const = 0.0f32;
    let mut add_const = 0.0f32;
    let mut caesar_const = 0.0f32;
    let mut rle_like = 0.0f32;
    let mut out_has_colon = 0.0f32;
    let mut out_has_eq = 0.0f32;
    let mut out_has_pipe = 0.0f32;
    let mut out_has_tab = 0.0f32;
    let mut out_has_comma = 0.0f32;

    let mut mod_fixed_file = 0.0f32;
    let mut create_dir_file = 0.0f32;
    let mut file_append_line = 0.0f32;
    let mut file_shrink_line = 0.0f32;
    let mut file_kv_upd = 0.0f32;
    let mut file_int_upd = 0.0f32;
    let mut file_write_stdin = 0.0f32;
    let mut file_sorted_lines = 0.0f32;
    let mut file_has_eq = 0.0f32;
    let mut file_has_colon = 0.0f32;
    let mut file_has_tab = 0.0f32;
    let mut file_has_comma = 0.0f32;
    let mut file_has_pipe = 0.0f32;
    let mut file_all_ints = 0.0f32;
    let mut file_named_fsm = 0.0f32;
    let mut out_redirected_file = 0.0f32;

    let mut touched_files: BTreeSet<String> = BTreeSet::new();

    for (inp, out) in obs {
        if out.exit_code == 0 {
            ec0 += 1.0;
        } else if out.exit_code > 0 {
            ec_pos += 1.0;
        }
        if !out.stdout.is_empty() {
            out_nonempty += 1.0;
        }
        if !out.stderr.is_empty() {
            err_nonempty += 1.0;
        }
        let changed = out.files != inp.files;
        if changed {
            files_changed += 1.0;
        }
        let mut created_any = false;
        let mut deleted_any = false;
        for (k, v) in &out.files {
            if !inp.files.contains_key(k) {
                created_any = true;
                touched_files.insert(k.clone());
                if k.contains('/') {
                    create_dir_file += 1.0;
                }
                if *v == inp.stdin && !inp.stdin.is_empty() {
                    file_write_stdin += 1.0;
                }
                if out.stdout.is_empty() && inp.argv.iter().any(|a| a == k) {
                    out_redirected_file += 1.0;
                }
            } else if inp.files.get(k) != Some(v) {
                touched_files.insert(k.clone());
                let old_lines = split_lines_lossless(inp.files.get(k).unwrap());
                let new_lines = split_lines_lossless(v);
                if new_lines.len() > old_lines.len() {
                    file_append_line += 1.0;
                } else if new_lines.len() < old_lines.len() {
                    file_shrink_line += 1.0;
                }
                if new_lines.iter().any(|l| l.contains(&b'=') || l.contains(&b':') || l.contains(&b'\t') || l.contains(&b',')) {
                    file_kv_upd += 1.0;
                }
                if !new_lines.is_empty() && new_lines.iter().all(|l| parse_i64_bytes(l).is_some()) {
                    file_int_upd += 1.0;
                }
            }
            // Analyze file contents
            let flines = split_lines_lossless(v);
            if !flines.is_empty() {
                if flines.windows(2).all(|w| w[0] <= w[1]) {
                    file_sorted_lines += 1.0 / (out.files.len().max(1) as f32);
                }
                if flines.iter().all(|l| parse_i64_bytes(l).is_some()) {
                    file_all_ints += 1.0 / (out.files.len().max(1) as f32);
                }
                if flines.iter().any(|l| l.contains(&b'=')) {
                    file_has_eq += 1.0 / (out.files.len().max(1) as f32);
                }
                if flines.iter().any(|l| l.contains(&b':')) {
                    file_has_colon += 1.0 / (out.files.len().max(1) as f32);
                }
                if flines.iter().any(|l| l.contains(&b'\t')) {
                    file_has_tab += 1.0 / (out.files.len().max(1) as f32);
                }
                if flines.iter().any(|l| l.contains(&b',')) {
                    file_has_comma += 1.0 / (out.files.len().max(1) as f32);
                }
                if flines.iter().any(|l| l.contains(&b'|')) {
                    file_has_pipe += 1.0 / (out.files.len().max(1) as f32);
                }
                if flines.len() == 2 && flines[0].contains(&b'=') && flines[1].contains(&b'=') {
                    file_named_fsm += 1.0 / (out.files.len().max(1) as f32);
                }
            }
        }
        for k in inp.files.keys() {
            if !out.files.contains_key(k) {
                deleted_any = true;
            }
        }
        if created_any {
            files_created += 1.0;
        }
        if deleted_any {
            files_deleted += 1.0;
        }

        if out.exit_code == 0 {
            if out.stdout == inp.stdin {
                out_eq_in += 1.0;
            }
            if out.stdout.len() == inp.stdin.len() && !inp.stdin.is_empty() {
                out_len_eq_in += 1.0;
            }
            let out_trim = trim_ascii_bytes(&out.stdout);
            if !inp.stdin.is_empty() && out_trim.len() == 2 * inp.stdin.len() {
                out_len_2x_in += 1.0;
            }
            let in_l = split_lines_lossless(&inp.stdin);
            let out_l = split_lines_lossless(&out.stdout);
            if !in_l.is_empty() && out_l.len() == in_l.len() {
                out_lines_eq += 1.0;
            }
            if !in_l.is_empty() && out_l.len() < in_l.len() {
                out_lines_lt += 1.0;
            }
            if out_l.len() == 1 {
                out_lines_1 += 1.0;
            }
            if out_l.len() >= 2 && out_l.windows(2).all(|w| w[0] <= w[1]) {
                is_sorted_out += 1.0;
            }
            if !out.stdout.is_empty() && out.stdout.iter().any(|b| b.is_ascii_lowercase())
                && !out.stdout.iter().any(|b| b.is_ascii_uppercase())
            {
                is_lower_out += 1.0;
            }
            if !out.stdout.is_empty() && out.stdout.iter().any(|b| b.is_ascii_uppercase())
                && !out.stdout.iter().any(|b| b.is_ascii_lowercase())
            {
                is_upper_out += 1.0;
            }
            if out_l.len() == 1 && parse_i64_bytes(&out_l[0]).is_some() {
                is_num_out += 1.0;
            }
            if !out_trim.is_empty()
                && out_trim.len() % 2 == 0
                && out_trim.iter().all(|b| b.is_ascii_hexdigit())
            {
                is_hex_out += 1.0;
                if let Some(dec) = decode_hex_bytes(out_trim) {
                    if dec.len() == inp.stdin.len() && dec.len() >= 2 {
                        let d0 = dec[0].wrapping_sub(inp.stdin[0]);
                        if dec
                            .iter()
                            .zip(inp.stdin.iter())
                            .all(|(a, b)| a.wrapping_sub(*b) == d0)
                        {
                            add_const += 1.0;
                        }
                        let mut xok = false;
                        for p in 1..=4 {
                            if dec.len() > p
                                && (0..dec.len()).all(|i| (dec[i] ^ inp.stdin[i]) == (dec[i % p] ^ inp.stdin[i % p]))
                            {
                                xok = true;
                                break;
                            }
                        }
                        if xok {
                            xor_const += 1.0;
                        }
                    }
                }
            }
            if !out_l.is_empty() {
                if out_l.iter().all(|l| l.contains(&b'=') || l.contains(&b':') || l.contains(&b'|')) {
                    is_kv_out += 1.0;
                }
                if out_l[0].starts_with(b"1: ") || out_l[0].starts_with(b"1\t") {
                    is_numbered_out += 1.0;
                }
            }
            if out.stdout.len() == inp.stdin.len() && inp.stdin.len() >= 2 {
                let mut shift: Option<u8> = None;
                let mut ok = true;
                for (&a, &b) in inp.stdin.iter().zip(out.stdout.iter()) {
                    if a.is_ascii_lowercase() && b.is_ascii_lowercase() {
                        let s = (b + 26 - a) % 26;
                        if let Some(prev) = shift {
                            if prev != s {
                                ok = false;
                            }
                        } else {
                            shift = Some(s);
                        }
                    } else if a.is_ascii_uppercase() && b.is_ascii_uppercase() {
                        let s = (b + 26 - a) % 26;
                        if let Some(prev) = shift {
                            if prev != s {
                                ok = false;
                            }
                        } else {
                            shift = Some(s);
                        }
                    } else if a != b {
                        ok = false;
                    }
                }
                if ok && shift.is_some() && shift != Some(0) {
                    caesar_const += 1.0;
                }
            }
            if out.stdout.len() >= 2 && out.stdout[0].is_ascii_digit() && !out.stdout.contains(&b'\n') {
                rle_like += 1.0;
            }
            if out.stdout.contains(&b':') {
                out_has_colon += 1.0;
            }
            if out.stdout.contains(&b'=') {
                out_has_eq += 1.0;
            }
            if out.stdout.contains(&b'|') {
                out_has_pipe += 1.0;
            }
            if out.stdout.contains(&b'\t') {
                out_has_tab += 1.0;
            }
            if out.stdout.contains(&b',') {
                out_has_comma += 1.0;
            }
        }
    }
    if touched_files.len() == 1 {
        mod_fixed_file = 1.0;
    }

    f[2] = ec0 / n;
    f[3] = ec_pos / n;
    f[4] = out_nonempty / n;
    f[5] = err_nonempty / n;
    f[6] = files_changed / n;
    f[7] = files_created / n;
    f[8] = files_deleted / n;
    f[9] = 1.0 - files_changed / n;
    f[10] = out_eq_in / n;
    f[11] = out_len_eq_in / n;
    f[12] = out_len_2x_in / n;
    f[13] = out_lines_eq / n;
    f[14] = out_lines_lt / n;
    f[15] = out_lines_1 / n;

    f[16] = is_sorted_out / n;
    f[17] = is_lower_out / n;
    f[18] = is_upper_out / n;
    f[19] = is_num_out / n;
    f[20] = is_hex_out / n;
    f[21] = is_kv_out / n;
    f[22] = is_numbered_out / n;
    f[23] = xor_const / n;
    f[24] = add_const / n;
    f[25] = caesar_const / n;
    f[26] = rle_like / n;
    f[27] = out_has_colon / n;
    f[28] = out_has_eq / n;
    f[29] = out_has_pipe / n;
    f[30] = out_has_tab / n;
    f[31] = out_has_comma / n;

    f[32] = mod_fixed_file;
    f[33] = create_dir_file / n;
    f[34] = file_append_line / n;
    f[35] = file_shrink_line / n;
    f[36] = file_kv_upd / n;
    f[37] = file_int_upd / n;
    f[38] = file_write_stdin / n;
    f[39] = file_sorted_lines / n;
    f[40] = file_has_eq / n;
    f[41] = file_has_colon / n;
    f[42] = file_has_tab / n;
    f[43] = file_has_comma / n;
    f[44] = file_has_pipe / n;
    f[45] = file_all_ints / n;
    f[46] = file_named_fsm / n;
    f[47] = out_redirected_file / n;

    // [48..64]: pairwise differential signals across observations
    let mut diff_flag_changes_out = 0.0f32;
    let mut diff_cmd_changes_file = 0.0f32;
    let mut diff_arg_changes_num = 0.0f32;
    let mut pairs = 0usize;
    let lim = obs.len().min(12);
    for i in 0..lim {
        for j in (i + 1)..lim {
            pairs += 1;
            let (in1, o1) = &obs[i];
            let (in2, o2) = &obs[j];
            if in1.stdin == in2.stdin && in1.argv != in2.argv && o1.stdout != o2.stdout {
                diff_flag_changes_out += 1.0;
            }
            if in1.argv.get(1) != in2.argv.get(1) && (o1.files != in1.files || o2.files != in2.files) {
                diff_cmd_changes_file += 1.0;
            }
            if o1.exit_code == 0
                && o2.exit_code == 0
                && parse_i64_bytes(&o1.stdout).is_some()
                && parse_i64_bytes(&o2.stdout).is_some()
                && o1.stdout != o2.stdout
            {
                diff_arg_changes_num += 1.0;
            }
        }
    }
    if pairs > 0 {
        let pf = pairs as f32;
        f[48] = diff_flag_changes_out / pf;
        f[49] = diff_cmd_changes_file / pf;
        f[50] = diff_arg_changes_num / pf;
    }

    f
}

// =========================================================================
// SECTION 3: TESSERANET (MULTI-HEAD NEURAL RECOGNITION & EMBEDDING MODEL)
// =========================================================================

struct LinearLayer {
    in_dim: usize,
    out_dim: usize,
    w: Vec<f32>, // out_dim x in_dim
    b: Vec<f32>, // out_dim
    // Adam moments (not serialized in memory to save space; reinitialized cleanly per sleep)
    mw: Vec<f32>,
    vw: Vec<f32>,
    mb: Vec<f32>,
    vb: Vec<f32>,
}

impl LinearLayer {
    fn new(in_dim: usize, out_dim: usize, rng: &mut Rng, scale: f32) -> Self {
        let mut w = Vec::with_capacity(in_dim * out_dim);
        for _ in 0..(in_dim * out_dim) {
            w.push(rng.next_signed() * scale);
        }
        let b = vec![0.0f32; out_dim];
        Self {
            in_dim,
            out_dim,
            mw: vec![0.0; w.len()],
            vw: vec![0.0; w.len()],
            mb: vec![0.0; out_dim],
            vb: vec![0.0; out_dim],
            w,
            b,
        }
    }

    fn forward(&self, x: &[f32]) -> Vec<f32> {
        let mut y = self.b.clone();
        for o in 0..self.out_dim {
            let row = o * self.in_dim;
            let mut acc = y[o];
            for i in 0..self.in_dim {
                acc += self.w[row + i] * x[i];
            }
            y[o] = acc;
        }
        y
    }

    fn backward_acc(&self, x: &[f32], dy: &[f32], gw: &mut [f32], gb: &mut [f32]) -> Vec<f32> {
        let mut dx = vec![0.0f32; self.in_dim];
        for o in 0..self.out_dim {
            let d = dy[o];
            gb[o] += d;
            let row = o * self.in_dim;
            for i in 0..self.in_dim {
                gw[row + i] += d * x[i];
                dx[i] += self.w[row + i] * d;
            }
        }
        dx
    }

    fn adam_step(&mut self, gw: &[f32], gb: &[f32], lr: f32, wd: f32, step: u32) {
        let b1 = 0.9f32;
        let b2 = 0.999f32;
        let eps = 1e-6f32;
        let t = step.max(1) as f32;
        let bc1 = 1.0 - b1.powf(t);
        let bc2 = 1.0 - b2.powf(t);
        for i in 0..self.w.len() {
            let g = gw[i].max(-5.0).min(5.0);
            self.mw[i] = b1 * self.mw[i] + (1.0 - b1) * g;
            self.vw[i] = b2 * self.vw[i] + (1.0 - b2) * g * g;
            let mhat = self.mw[i] / bc1;
            let vhat = self.vw[i] / bc2;
            self.w[i] -= lr * (mhat / (vhat.sqrt() + eps) + wd * self.w[i]);
        }
        for i in 0..self.b.len() {
            let g = gb[i].max(-5.0).min(5.0);
            self.mb[i] = b1 * self.mb[i] + (1.0 - b1) * g;
            self.vb[i] = b2 * self.vb[i] + (1.0 - b2) * g * g;
            let mhat = self.mb[i] / bc1;
            let vhat = self.vb[i] / bc2;
            self.b[i] -= lr * (mhat / (vhat.sqrt() + eps));
        }
    }

    fn reset_moments(&mut self) {
        for v in &mut self.mw { *v = 0.0; }
        for v in &mut self.vw { *v = 0.0; }
        for v in &mut self.mb { *v = 0.0; }
        for v in &mut self.vb { *v = 0.0; }
    }

    fn write(&self, w: &mut BinWriter) {
        w.f32_slice(&self.w);
        w.f32_slice(&self.b);
    }

    fn read(in_dim: usize, out_dim: usize, r: &mut BinReader) -> Option<Self> {
        let w = r.f32_vec()?;
        let b = r.f32_vec()?;
        if w.len() != in_dim * out_dim || b.len() != out_dim {
            return None;
        }
        Some(Self {
            in_dim,
            out_dim,
            mw: vec![0.0; w.len()],
            vw: vec![0.0; w.len()],
            mb: vec![0.0; out_dim],
            vb: vec![0.0; out_dim],
            w,
            b,
        })
    }
}

fn rms_norm_fwd(x: &[f32]) -> (Vec<f32>, f32) {
    let mut ss = 0.0f32;
    for &v in x {
        ss += v * v;
    }
    let rms = (ss / (x.len().max(1) as f32) + 1e-4).sqrt();
    let out = x.iter().map(|&v| v / rms).collect();
    (out, rms)
}

fn rms_norm_bwd(x: &[f32], y: &[f32], rms: f32, dy: &[f32]) -> Vec<f32> {
    let n = x.len().max(1) as f32;
    let mut dot = 0.0f32;
    for i in 0..x.len() {
        dot += dy[i] * y[i];
    }
    let scale = dot / (n * rms);
    let mut dx = Vec::with_capacity(x.len());
    for i in 0..x.len() {
        dx.push(dy[i] / rms - y[i] * scale);
    }
    dx
}

struct NeuralPred {
    z: Vec<f32>,
    family_probs: Vec<f32>,
    op_probs: Vec<f32>,
    pred_difficulty: f32,
    confidence: f32,
}

struct TesseraNet {
    trained_steps: u32,
    l_static: LinearLayer,
    l_dyn: LinearLayer,
    l_gate: LinearLayer,
    l_trunk: LinearLayer,
    l_family: LinearLayer,
    l_ops: LinearLayer,
    l_diff: LinearLayer,
    l_flag1: LinearLayer,
    l_flag2: LinearLayer,
}

impl TesseraNet {
    fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed ^ 0x5445_5353);
        Self {
            trained_steps: 0,
            l_static: LinearLayer::new(STATIC_DIM, HIDDEN_DIM, &mut rng, 0.14),
            l_dyn: LinearLayer::new(DYN_DIM, HIDDEN_DIM, &mut rng, 0.14),
            l_gate: LinearLayer::new(HIDDEN_DIM * 2 + 1, HIDDEN_DIM, &mut rng, 0.08),
            l_trunk: LinearLayer::new(HIDDEN_DIM, HIDDEN_DIM, &mut rng, 0.14),
            l_family: LinearLayer::new(HIDDEN_DIM, NUM_FAMILIES, &mut rng, 0.03),
            l_ops: LinearLayer::new(HIDDEN_DIM, NUM_OPS, &mut rng, 0.03),
            l_diff: LinearLayer::new(HIDDEN_DIM, 1, &mut rng, 0.03),
            l_flag1: LinearLayer::new(HIDDEN_DIM + FLAG_TOK_DIM, FLAG_HID_DIM, &mut rng, 0.12),
            l_flag2: LinearLayer::new(FLAG_HID_DIM, NUM_FLAG_ROLES, &mut rng, 0.03),
        }
    }

    fn encode_z(&self, x_s: &[f32], x_d: &[f32]) -> (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, f32, Vec<f32>, Vec<f32>, f32) {
        let pre_s = self.l_static.forward(x_s);
        let hs: Vec<f32> = pre_s.iter().map(|&v| silu_f32(v)).collect();
        let pre_d = self.l_dyn.forward(x_d);
        let hd: Vec<f32> = pre_d.iter().map(|&v| silu_f32(v)).collect();
        let mut g_in = Vec::with_capacity(HIDDEN_DIM * 2 + 1);
        g_in.extend_from_slice(&hs);
        g_in.extend_from_slice(&hd);
        g_in.push(x_d[0]); // has_obs indicator
        let pre_g = self.l_gate.forward(&g_in);
        let g: Vec<f32> = pre_g.iter().map(|&v| sigmoid_f32(v)).collect();
        let mut fused_raw = Vec::with_capacity(HIDDEN_DIM);
        for i in 0..HIDDEN_DIM {
            fused_raw.push(hs[i] + g[i] * hd[i] * x_d[0]);
        }
        let (fused, rms1) = rms_norm_fwd(&fused_raw);
        let pre_t = self.l_trunk.forward(&fused);
        let mut z_raw = Vec::with_capacity(HIDDEN_DIM);
        for i in 0..HIDDEN_DIM {
            z_raw.push(fused[i] + silu_f32(pre_t[i]));
        }
        let (z, rms2) = rms_norm_fwd(&z_raw);
        (pre_s, hs, pre_d, hd, g_in, g, fused, rms1, pre_t, z, rms2)
    }

    fn predict(&self, x_s: &[f32], x_d: &[f32], max_seen_sim: f32) -> NeuralPred {
        if !ENABLE_NEURAL_GUIDANCE || self.trained_steps == 0 {
            return NeuralPred {
                z: vec![0.0; HIDDEN_DIM],
                family_probs: vec![1.0 / (NUM_FAMILIES as f32); NUM_FAMILIES],
                op_probs: vec![0.5; NUM_OPS],
                pred_difficulty: 0.5,
                confidence: 0.0,
            };
        }
        let (_, _, _, _, _, _, _, _, _, z, _) = self.encode_z(x_s, x_d);
        let fam_logits = self.l_family.forward(&z);
        let op_logits = self.l_ops.forward(&z);
        let diff_out = self.l_diff.forward(&z);
        let family_probs = softmax_vec(&fam_logits);
        let op_probs: Vec<f32> = op_logits.iter().map(|&v| sigmoid_f32(v)).collect();
        // OOD confidence gate: hard-zeroed ramp on raw input-space structural similarity!
        // Prevents single-domain neural embedding collapse from triggering false transfer on unrelated tasks.
        let maturity = ((self.trained_steps as f32) / 25.0).min(1.0);
        let ood_gate = ((max_seen_sim - 0.48) / 0.32).max(0.0).min(1.0);
        let confidence = maturity * ood_gate;
        NeuralPred {
            z,
            family_probs,
            op_probs,
            pred_difficulty: sigmoid_f32(diff_out[0]),
            confidence,
        }
    }

    fn embed_only(&self, x_s: &[f32], x_d: &[f32]) -> Vec<f32> {
        if !ENABLE_NEURAL_GUIDANCE || self.trained_steps == 0 {
            return vec![0.0; HIDDEN_DIM];
        }
        let (_, _, _, _, _, _, _, _, _, z, _) = self.encode_z(x_s, x_d);
        z
    }

    fn predict_flag_roles(&self, z: &[f32], tok: &str, confidence: f32) -> Vec<f32> {
        if !ENABLE_NEURAL_GUIDANCE || self.trained_steps == 0 || confidence < 0.02 {
            return vec![1.0 / (NUM_FLAG_ROLES as f32); NUM_FLAG_ROLES];
        }
        let tv = hash_token_vec(tok, FLAG_TOK_DIM);
        let mut fin = Vec::with_capacity(HIDDEN_DIM + FLAG_TOK_DIM);
        fin.extend_from_slice(z);
        fin.extend_from_slice(&tv);
        let pre1 = self.l_flag1.forward(&fin);
        let h1: Vec<f32> = pre1.iter().map(|&v| silu_f32(v)).collect();
        let logits = self.l_flag2.forward(&h1);
        let probs = softmax_vec(&logits);
        let unif = 1.0 / (NUM_FLAG_ROLES as f32);
        probs
            .into_iter()
            .map(|p| confidence * p + (1.0 - confidence) * unif)
            .collect()
    }

    fn train_on_replay(&mut self, replay: &[ReplaySample], seed: u64) {
        if !ENABLE_NEURAL_GUIDANCE || replay.is_empty() {
            return;
        }
        self.l_static.reset_moments();
        self.l_dyn.reset_moments();
        self.l_gate.reset_moments();
        self.l_trunk.reset_moments();
        self.l_family.reset_moments();
        self.l_ops.reset_moments();
        self.l_diff.reset_moments();
        self.l_flag1.reset_moments();
        self.l_flag2.reset_moments();

        let mut rng = Rng::new(seed ^ (replay.len() as u64).wrapping_mul(0x9E37));
        let epochs = if replay.len() <= 24 {
            45
        } else if replay.len() <= 80 {
            32
        } else {
            22
        };
        let batch_size = replay.len().min(24);
        let lr = 0.008f32;
        let wd = 1e-4f32;
        let mut step = 0u32;

        for _ep in 0..epochs {
            let mut order: Vec<usize> = (0..replay.len()).collect();
            for i in (1..order.len()).rev() {
                let j = (rng.next_u64() as usize) % (i + 1);
                order.swap(i, j);
            }
            let mut bstart = 0usize;
            while bstart < order.len() {
                let bend = (bstart + batch_size).min(order.len());
                let bsz = (bend - bstart) as f32;
                step += 1;

                let mut gs_w = vec![0.0; self.l_static.w.len()];
                let mut gs_b = vec![0.0; self.l_static.b.len()];
                let mut gd_w = vec![0.0; self.l_dyn.w.len()];
                let mut gd_b = vec![0.0; self.l_dyn.b.len()];
                let mut gg_w = vec![0.0; self.l_gate.w.len()];
                let mut gg_b = vec![0.0; self.l_gate.b.len()];
                let mut gt_w = vec![0.0; self.l_trunk.w.len()];
                let mut gt_b = vec![0.0; self.l_trunk.b.len()];
                let mut gf_w = vec![0.0; self.l_family.w.len()];
                let mut gf_b = vec![0.0; self.l_family.b.len()];
                let mut go_w = vec![0.0; self.l_ops.w.len()];
                let mut go_b = vec![0.0; self.l_ops.b.len()];
                let mut gr_w = vec![0.0; self.l_diff.w.len()];
                let mut gr_b = vec![0.0; self.l_diff.b.len()];
                let mut gfl1_w = vec![0.0; self.l_flag1.w.len()];
                let mut gfl1_b = vec![0.0; self.l_flag1.b.len()];
                let mut gfl2_w = vec![0.0; self.l_flag2.w.len()];
                let mut gfl2_b = vec![0.0; self.l_flag2.b.len()];

                for &idx in &order[bstart..bend] {
                    let s = &replay[idx];
                    // Executable-Name Dropout (50%): forces TesseraNet to learn name-invariant structural & flag generalization!
                    let mut x_s_view = s.x_static.clone();
                    if (rng.next_u64() & 1) == 0 {
                        for k in 0..24 {
                            x_s_view[k] = 0.0;
                        }
                    }
                    let (pre_s, hs, pre_d, hd, g_in, g, fused, rms1, pre_t, z, rms2) =
                        self.encode_z(&x_s_view, &s.x_dyn);

                    // Head 1: family cross-entropy
                    let fam_logits = self.l_family.forward(&z);
                    let fam_p = softmax_vec(&fam_logits);
                    let mut dfam = vec![0.0f32; NUM_FAMILIES];
                    for k in 0..NUM_FAMILIES {
                        let tgt = if k == s.family as usize { 1.0 } else { 0.0 };
                        dfam[k] = (fam_p[k] - tgt) / bsz;
                    }
                    let mut dz = self.l_family.backward_acc(&z, &dfam, &mut gf_w, &mut gf_b);

                    // Head 2: ops BCE
                    let op_logits = self.l_ops.forward(&z);
                    let mut dop = vec![0.0f32; NUM_OPS];
                    for k in 0..NUM_OPS {
                        let p = sigmoid_f32(op_logits[k]);
                        let tgt = if ((s.op_mask >> k) & 1) == 1 { 1.0 } else { 0.0 };
                        dop[k] = 0.6 * (p - tgt) / (bsz * 4.0);
                    }
                    let dz_op = self.l_ops.backward_acc(&z, &dop, &mut go_w, &mut go_b);
                    for i in 0..HIDDEN_DIM {
                        dz[i] += dz_op[i];
                    }

                    // Head 4: difficulty MSE
                    let d_out = self.l_diff.forward(&z);
                    let d_pred = sigmoid_f32(d_out[0]);
                    let dd = vec![0.3 * (d_pred - s.difficulty) * d_pred * (1.0 - d_pred) / bsz];
                    let dz_d = self.l_diff.backward_acc(&z, &dd, &mut gr_w, &mut gr_b);
                    for i in 0..HIDDEN_DIM {
                        dz[i] += dz_d[i];
                    }

                    // Head 3: flag/subcommand role classification
                    if !s.flag_labels.is_empty() {
                        let fscale = 1.0 / (bsz * (s.flag_labels.len() as f32));
                        for (tok, role) in &s.flag_labels {
                            let tv = hash_token_vec(tok, FLAG_TOK_DIM);
                            let mut fin = Vec::with_capacity(HIDDEN_DIM + FLAG_TOK_DIM);
                            fin.extend_from_slice(&z);
                            fin.extend_from_slice(&tv);
                            let pre1 = self.l_flag1.forward(&fin);
                            let h1: Vec<f32> = pre1.iter().map(|&v| silu_f32(v)).collect();
                            let fl_logits = self.l_flag2.forward(&h1);
                            let fl_p = softmax_vec(&fl_logits);
                            let mut dfl2 = vec![0.0f32; NUM_FLAG_ROLES];
                            for k in 0..NUM_FLAG_ROLES {
                                let tgt = if k == (*role as usize) { 1.0 } else { 0.0 };
                                dfl2[k] = 1.4 * (fl_p[k] - tgt) * fscale;
                            }
                            let dh1 = self.l_flag2.backward_acc(&h1, &dfl2, &mut gfl2_w, &mut gfl2_b);
                            let mut dpre1 = vec![0.0f32; FLAG_HID_DIM];
                            for i in 0..FLAG_HID_DIM {
                                dpre1[i] = dh1[i] * silu_deriv(pre1[i]);
                            }
                            let dfin = self.l_flag1.backward_acc(&fin, &dpre1, &mut gfl1_w, &mut gfl1_b);
                            for i in 0..HIDDEN_DIM {
                                dz[i] += 0.35 * dfin[i];
                            }
                        }
                    }

                    // Backprop through trunk RMSNorm + residual
                    let mut z_raw = Vec::with_capacity(HIDDEN_DIM);
                    for i in 0..HIDDEN_DIM {
                        z_raw.push(fused[i] + silu_f32(pre_t[i]));
                    }
                    let dz_raw = rms_norm_bwd(&z_raw, &z, rms2, &dz);
                    let mut dpre_t = vec![0.0f32; HIDDEN_DIM];
                    for i in 0..HIDDEN_DIM {
                        dpre_t[i] = dz_raw[i] * silu_deriv(pre_t[i]);
                    }
                    let mut dfused = self.l_trunk.backward_acc(&fused, &dpre_t, &mut gt_w, &mut gt_b);
                    for i in 0..HIDDEN_DIM {
                        dfused[i] += dz_raw[i];
                    }

                    // Backprop through fused RMSNorm & gate
                    let mut fused_raw = Vec::with_capacity(HIDDEN_DIM);
                    for i in 0..HIDDEN_DIM {
                        fused_raw.push(hs[i] + g[i] * hd[i] * s.x_dyn[0]);
                    }
                    let dfused_raw = rms_norm_bwd(&fused_raw, &fused, rms1, &dfused);
                    let mut dhs = dfused_raw.clone();
                    let mut dhd = vec![0.0f32; HIDDEN_DIM];
                    let mut dpre_g = vec![0.0f32; HIDDEN_DIM];
                    for i in 0..HIDDEN_DIM {
                        dhd[i] = dfused_raw[i] * g[i] * s.x_dyn[0];
                        let dg = dfused_raw[i] * hd[i] * s.x_dyn[0];
                        dpre_g[i] = dg * g[i] * (1.0 - g[i]);
                    }
                    let dg_in = self.l_gate.backward_acc(&g_in, &dpre_g, &mut gg_w, &mut gg_b);
                    for i in 0..HIDDEN_DIM {
                        dhs[i] += dg_in[i];
                        dhd[i] += dg_in[HIDDEN_DIM + i];
                    }
                    let mut dpre_s = vec![0.0f32; HIDDEN_DIM];
                    let mut dpre_d = vec![0.0f32; HIDDEN_DIM];
                    for i in 0..HIDDEN_DIM {
                        dpre_s[i] = dhs[i] * silu_deriv(pre_s[i]);
                        dpre_d[i] = dhd[i] * silu_deriv(pre_d[i]);
                    }
                    let _ = self.l_static.backward_acc(&x_s_view, &dpre_s, &mut gs_w, &mut gs_b);
                    let _ = self.l_dyn.backward_acc(&s.x_dyn, &dpre_d, &mut gd_w, &mut gd_b);
                }

                self.l_static.adam_step(&gs_w, &gs_b, lr, wd, step);
                self.l_dyn.adam_step(&gd_w, &gd_b, lr, wd, step);
                self.l_gate.adam_step(&gg_w, &gg_b, lr, wd, step);
                self.l_trunk.adam_step(&gt_w, &gt_b, lr, wd, step);
                self.l_family.adam_step(&gf_w, &gf_b, lr, wd, step);
                self.l_ops.adam_step(&go_w, &go_b, lr, wd, step);
                self.l_diff.adam_step(&gr_w, &gr_b, lr, wd, step);
                self.l_flag1.adam_step(&gfl1_w, &gfl1_b, lr, wd, step);
                self.l_flag2.adam_step(&gfl2_w, &gfl2_b, lr, wd, step);

                bstart = bend;
            }
        }
        self.trained_steps = self.trained_steps.saturating_add(step);
    }

    fn write(&self, w: &mut BinWriter) {
        w.u32(self.trained_steps);
        self.l_static.write(w);
        self.l_dyn.write(w);
        self.l_gate.write(w);
        self.l_trunk.write(w);
        self.l_family.write(w);
        self.l_ops.write(w);
        self.l_diff.write(w);
        self.l_flag1.write(w);
        self.l_flag2.write(w);
    }

    fn read(r: &mut BinReader) -> Option<Self> {
        let trained_steps = r.u32()?;
        let l_static = LinearLayer::read(STATIC_DIM, HIDDEN_DIM, r)?;
        let l_dyn = LinearLayer::read(DYN_DIM, HIDDEN_DIM, r)?;
        let l_gate = LinearLayer::read(HIDDEN_DIM * 2 + 1, HIDDEN_DIM, r)?;
        let l_trunk = LinearLayer::read(HIDDEN_DIM, HIDDEN_DIM, r)?;
        let l_family = LinearLayer::read(HIDDEN_DIM, NUM_FAMILIES, r)?;
        let l_ops = LinearLayer::read(HIDDEN_DIM, NUM_OPS, r)?;
        let l_diff = LinearLayer::read(HIDDEN_DIM, 1, r)?;
        let l_flag1 = LinearLayer::read(HIDDEN_DIM + FLAG_TOK_DIM, FLAG_HID_DIM, r)?;
        let l_flag2 = LinearLayer::read(FLAG_HID_DIM, NUM_FLAG_ROLES, r)?;
        Some(Self {
            trained_steps,
            l_static,
            l_dyn,
            l_gate,
            l_trunk,
            l_family,
            l_ops,
            l_diff,
            l_flag1,
            l_flag2,
        })
    }
}

struct ReplaySample {
    x_static: Vec<f32>,
    x_dyn: Vec<f32>,
    family: u8,
    op_mask: u32,
    difficulty: f32,
    flag_labels: Vec<(String, u8)>,
}

impl ReplaySample {
    fn write(&self, w: &mut BinWriter) {
        // Store features quantized to i16 (-32767..32767 for [-4.0, 4.0]) to keep memory compact!
        w.u8(self.family);
        w.u32(self.op_mask);
        w.f32(self.difficulty);
        w.u32(self.x_static.len() as u32);
        for &v in &self.x_static {
            let q = (v.max(-4.0).min(4.0) * 8000.0) as i16;
            w.u8((q & 0xff) as u8);
            w.u8(((q >> 8) & 0xff) as u8);
        }
        w.u32(self.x_dyn.len() as u32);
        for &v in &self.x_dyn {
            let q = (v.max(-4.0).min(4.0) * 8000.0) as i16;
            w.u8((q & 0xff) as u8);
            w.u8(((q >> 8) & 0xff) as u8);
        }
        w.u32(self.flag_labels.len() as u32);
        for (tok, role) in &self.flag_labels {
            w.str(tok);
            w.u8(*role);
        }
    }
    fn read(r: &mut BinReader) -> Option<Self> {
        let family = r.u8()?;
        let op_mask = r.u32()?;
        let difficulty = r.f32()?;
        let ns = r.u32()? as usize;
        if ns != STATIC_DIM {
            return None;
        }
        let mut x_static = Vec::with_capacity(ns);
        for _ in 0..ns {
            let lo = r.u8()? as u16;
            let hi = r.u8()? as u16;
            let q = (lo | (hi << 8)) as i16;
            x_static.push((q as f32) / 8000.0);
        }
        let nd = r.u32()? as usize;
        if nd != DYN_DIM {
            return None;
        }
        let mut x_dyn = Vec::with_capacity(nd);
        for _ in 0..nd {
            let lo = r.u8()? as u16;
            let hi = r.u8()? as u16;
            let q = (lo | (hi << 8)) as i16;
            x_dyn.push((q as f32) / 8000.0);
        }
        let nf = r.u32()? as usize;
        if nf > 64 {
            return None;
        }
        let mut flag_labels = Vec::with_capacity(nf);
        for _ in 0..nf {
            let tok = r.str()?;
            let role = r.u8()?;
            flag_labels.push((tok, role));
        }
        Some(Self {
            x_static,
            x_dyn,
            family,
            op_mask,
            difficulty,
            flag_labels,
        })
    }
}

// =========================================================================
// SECTION 4: COMPOSITIONAL SYMBOLIC IR, INTERPRETER & SERIALIZATION
// =========================================================================

enum Template {
    Lit(Vec<u8>),
    ArgWrap(Vec<u8>, Vec<u8>),
    TwoSlot(Vec<u8>, Vec<u8>, Vec<u8>),
}
impl Clone for Template {
    fn clone(&self) -> Self {
        match self {
            Template::Lit(a) => Template::Lit(a.clone()),
            Template::ArgWrap(a, b) => Template::ArgWrap(a.clone(), b.clone()),
            Template::TwoSlot(a, b, c) => Template::TwoSlot(a.clone(), b.clone(), c.clone()),
        }
    }
}
impl PartialEq for Template {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (Template::Lit(a), Template::Lit(b)) => a == b,
            (Template::ArgWrap(a1, a2), Template::ArgWrap(b1, b2)) => a1 == b1 && a2 == b2,
            (Template::TwoSlot(a1, a2, a3), Template::TwoSlot(b1, b2, b3)) => {
                a1 == b1 && a2 == b2 && a3 == b3
            }
            _ => false,
        }
    }
}
impl Template {
    fn render1(&self, arg: &[u8]) -> Vec<u8> {
        match self {
            Template::Lit(b) => b.clone(),
            Template::ArgWrap(p, s) => {
                let mut out = Vec::with_capacity(p.len() + arg.len() + s.len());
                out.extend_from_slice(p);
                out.extend_from_slice(arg);
                out.extend_from_slice(s);
                out
            }
            Template::TwoSlot(p0, p1, p2) => {
                let mut out = Vec::with_capacity(p0.len() + arg.len() + p1.len() + p2.len());
                out.extend_from_slice(p0);
                out.extend_from_slice(arg);
                out.extend_from_slice(p1);
                out.extend_from_slice(p2);
                out
            }
        }
    }
    fn render2(&self, s0: &[u8], s1: &[u8]) -> Vec<u8> {
        match self {
            Template::TwoSlot(p0, p1, p2) => {
                let mut out = Vec::with_capacity(p0.len() + s0.len() + p1.len() + s1.len() + p2.len());
                out.extend_from_slice(p0);
                out.extend_from_slice(s0);
                out.extend_from_slice(p1);
                out.extend_from_slice(s1);
                out.extend_from_slice(p2);
                out
            }
            _ => self.render1(s0),
        }
    }
    fn write(&self, w: &mut BinWriter) {
        match self {
            Template::Lit(b) => {
                w.u8(0);
                w.bytes(b);
            }
            Template::ArgWrap(p, s) => {
                w.u8(1);
                w.bytes(p);
                w.bytes(s);
            }
            Template::TwoSlot(a, b, c) => {
                w.u8(2);
                w.bytes(a);
                w.bytes(b);
                w.bytes(c);
            }
        }
    }
    fn read(r: &mut BinReader) -> Option<Self> {
        match r.u8()? {
            0 => Some(Template::Lit(r.bytes()?)),
            1 => Some(Template::ArgWrap(r.bytes()?, r.bytes()?)),
            2 => Some(Template::TwoSlot(r.bytes()?, r.bytes()?, r.bytes()?)),
            _ => None,
        }
    }
}

struct ErrSpec {
    code: i32,
    tpl: Template,
}
impl Clone for ErrSpec {
    fn clone(&self) -> Self {
        Self {
            code: self.code,
            tpl: self.tpl.clone(),
        }
    }
}
impl PartialEq for ErrSpec {
    fn eq(&self, o: &Self) -> bool {
        self.code == o.code && self.tpl == o.tpl
    }
}
impl ErrSpec {
    fn make(&self, arg: &[u8], files: Files) -> Output {
        Output {
            exit_code: self.code,
            stdout: Vec::new(),
            stderr: self.tpl.render1(arg),
            files,
        }
    }
    fn write_opt(opt: &Option<Self>, w: &mut BinWriter) {
        match opt {
            None => w.bool(false),
            Some(e) => {
                w.bool(true);
                w.i32(e.code);
                e.tpl.write(w);
            }
        }
    }
    fn read_opt(r: &mut BinReader) -> Option<Option<Self>> {
        if !r.bool()? {
            Some(None)
        } else {
            let code = r.i32()?;
            let tpl = Template::read(r)?;
            Some(Some(Self { code, tpl }))
        }
    }
}

fn write_opt_str(opt: &Option<String>, w: &mut BinWriter) {
    match opt {
        None => w.bool(false),
        Some(s) => {
            w.bool(true);
            w.str(s);
        }
    }
}
fn read_opt_str(r: &mut BinReader) -> Option<Option<String>> {
    if !r.bool()? {
        Some(None)
    } else {
        Some(Some(r.str()?))
    }
}
fn write_opt_bytes(opt: &Option<Vec<u8>>, w: &mut BinWriter) {
    match opt {
        None => w.bool(false),
        Some(b) => {
            w.bool(true);
            w.bytes(b);
        }
    }
}
fn read_opt_bytes(r: &mut BinReader) -> Option<Option<Vec<u8>>> {
    if !r.bool()? {
        Some(None)
    } else {
        Some(Some(r.bytes()?))
    }
}
fn write_opt_usize(opt: &Option<usize>, w: &mut BinWriter) {
    match opt {
        None => w.bool(false),
        Some(v) => {
            w.bool(true);
            w.u32(*v as u32);
        }
    }
}
fn read_opt_usize(r: &mut BinReader) -> Option<Option<usize>> {
    if !r.bool()? {
        Some(None)
    } else {
        Some(Some(r.u32()? as usize))
    }
}
fn write_opt_i64(opt: &Option<i64>, w: &mut BinWriter) {
    match opt {
        None => w.bool(false),
        Some(v) => {
            w.bool(true);
            w.i64(*v);
        }
    }
}
fn read_opt_i64(r: &mut BinReader) -> Option<Option<i64>> {
    if !r.bool()? {
        Some(None)
    } else {
        Some(Some(r.i64()?))
    }
}

enum CodecKind {
    Identity,
    ToUpper,
    ToLower,
    ReverseBytes,
    XorHex(Vec<u8>, bool, bool, Option<ErrSpec>),
    AddModHex(u8, bool, bool, Option<ErrSpec>),
    Caesar(i64),
    Rle(Option<ErrSpec>),
    Checksum(u64, u8, u8, Template),
    RawXor(Vec<u8>),
    RawAddMod(u8),
}
impl Clone for CodecKind {
    fn clone(&self) -> Self {
        match self {
            CodecKind::Identity => CodecKind::Identity,
            CodecKind::ToUpper => CodecKind::ToUpper,
            CodecKind::ToLower => CodecKind::ToLower,
            CodecKind::ReverseBytes => CodecKind::ReverseBytes,
            CodecKind::XorHex(k, u, nl, e) => CodecKind::XorHex(k.clone(), *u, *nl, e.clone()),
            CodecKind::AddModHex(k, u, nl, e) => CodecKind::AddModHex(*k, *u, *nl, e.clone()),
            CodecKind::Caesar(s) => CodecKind::Caesar(*s),
            CodecKind::Rle(e) => CodecKind::Rle(e.clone()),
            CodecKind::Checksum(m, s0, s1, t) => CodecKind::Checksum(*m, *s0, *s1, t.clone()),
            CodecKind::RawXor(k) => CodecKind::RawXor(k.clone()),
            CodecKind::RawAddMod(k) => CodecKind::RawAddMod(*k),
        }
    }
}
impl PartialEq for CodecKind {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (CodecKind::Identity, CodecKind::Identity) => true,
            (CodecKind::ToUpper, CodecKind::ToUpper) => true,
            (CodecKind::ToLower, CodecKind::ToLower) => true,
            (CodecKind::ReverseBytes, CodecKind::ReverseBytes) => true,
            (CodecKind::XorHex(a1, a2, a3, a4), CodecKind::XorHex(b1, b2, b3, b4)) => {
                a1 == b1 && a2 == b2 && a3 == b3 && a4 == b4
            }
            (CodecKind::AddModHex(a1, a2, a3, a4), CodecKind::AddModHex(b1, b2, b3, b4)) => {
                a1 == b1 && a2 == b2 && a3 == b3 && a4 == b4
            }
            (CodecKind::Caesar(a), CodecKind::Caesar(b)) => a == b,
            (CodecKind::Rle(a), CodecKind::Rle(b)) => a == b,
            (CodecKind::Checksum(a1, a2, a3, a4), CodecKind::Checksum(b1, b2, b3, b4)) => {
                a1 == b1 && a2 == b2 && a3 == b3 && a4 == b4
            }
            (CodecKind::RawXor(a), CodecKind::RawXor(b)) => a == b,
            (CodecKind::RawAddMod(a), CodecKind::RawAddMod(b)) => a == b,
            _ => false,
        }
    }
}

struct CodecProg {
    source_file_pos: bool,
    missing_file_err: Option<ErrSpec>,
    out_file_flag: Option<String>,
    decode_flag: Option<String>,
    rev_flag: Option<String>,
    shift_flag: Option<String>,
    kind: CodecKind,
}
impl Clone for CodecProg {
    fn clone(&self) -> Self {
        Self {
            source_file_pos: self.source_file_pos,
            missing_file_err: self.missing_file_err.clone(),
            out_file_flag: self.out_file_flag.clone(),
            decode_flag: self.decode_flag.clone(),
            rev_flag: self.rev_flag.clone(),
            shift_flag: self.shift_flag.clone(),
            kind: self.kind.clone(),
        }
    }
}
impl PartialEq for CodecProg {
    fn eq(&self, o: &Self) -> bool {
        self.source_file_pos == o.source_file_pos
            && self.missing_file_err == o.missing_file_err
            && self.out_file_flag == o.out_file_flag
            && self.decode_flag == o.decode_flag
            && self.rev_flag == o.rev_flag
            && self.shift_flag == o.shift_flag
            && self.kind == o.kind
    }
}

struct LinePipeProg {
    allow_combined_short: bool,
    unknown_flag_err: Option<ErrSpec>,
    source_file_pos: bool,
    missing_file_err: Option<ErrSpec>,
    out_file_flag: Option<String>,
    trim_lines: bool,
    drop_empty: bool,
    base_case: u8, // 0=none, 1=lower, 2=upper
    lower_flag: Option<String>,
    upper_flag: Option<String>,
    rec_mode: u8, // 0=plain, 1=delim_proj_filter, 2=group_rollup
    in_delim: Vec<u8>,
    in_delim_flag: Option<String>,
    trim_cols: bool,
    out_delim: Vec<u8>,
    proj_cols: Vec<usize>,
    col_flag: Option<String>,
    substr_default: Option<Vec<u8>>,
    substr_flag: Option<String>,
    invert_flag: Option<String>,
    prefix_col: Option<usize>,
    prefix_flag: Option<String>,
    num_filt_col: Option<usize>,
    num_filt_default: Option<i64>,
    num_filt_flag: Option<String>,
    group_key_col: usize,
    group_val_col: usize,
    group_default_agg: u8, // 0=sum, 1=count, 2=max, 3=min
    group_agg_flags: Vec<(String, u8)>,
    sort_mode: u8, // 0=off, 1=always_lex, 2=flag_lex, 3=always_num_col, 4=flag_num_col
    sort_flag: Option<String>,
    sort_key_col: usize,
    uniq_mode: u8, // 0=off, 1=always_global, 2=flag_global, 3=always_adj, 4=flag_adj
    uniq_flag: Option<String>,
    rev_mode: u8, // 0=off, 1=always, 2=flag
    rev_flag: Option<String>,
    head_default: Option<usize>,
    head_flag: Option<String>,
    tail_default: Option<usize>,
    tail_flag: Option<String>,
    num_mode: u8, // 0=off, 1=always, 2=flag
    num_flag: Option<String>,
    num_sep: Vec<u8>,
    count_mode: u8, // 0=off, 1=always, 2=flag
    count_flag: Option<String>,
}
impl LinePipeProg {
    fn default_plain() -> Self {
        Self {
            allow_combined_short: true,
            unknown_flag_err: None,
            source_file_pos: false,
            missing_file_err: None,
            out_file_flag: None,
            trim_lines: false,
            drop_empty: false,
            base_case: 0,
            lower_flag: None,
            upper_flag: None,
            rec_mode: 0,
            in_delim: Vec::new(),
            in_delim_flag: None,
            trim_cols: false,
            out_delim: Vec::new(),
            proj_cols: Vec::new(),
            col_flag: None,
            substr_default: None,
            substr_flag: None,
            invert_flag: None,
            prefix_col: None,
            prefix_flag: None,
            num_filt_col: None,
            num_filt_default: None,
            num_filt_flag: None,
            group_key_col: 0,
            group_val_col: 1,
            group_default_agg: 0,
            group_agg_flags: Vec::new(),
            sort_mode: 0,
            sort_flag: None,
            sort_key_col: 0,
            uniq_mode: 0,
            uniq_flag: None,
            rev_mode: 0,
            rev_flag: None,
            head_default: None,
            head_flag: None,
            tail_default: None,
            tail_flag: None,
            num_mode: 0,
            num_flag: None,
            num_sep: b": ".to_vec(),
            count_mode: 0,
            count_flag: None,
        }
    }
}
impl Clone for LinePipeProg {
    fn clone(&self) -> Self {
        Self {
            allow_combined_short: self.allow_combined_short,
            unknown_flag_err: self.unknown_flag_err.clone(),
            source_file_pos: self.source_file_pos,
            missing_file_err: self.missing_file_err.clone(),
            out_file_flag: self.out_file_flag.clone(),
            trim_lines: self.trim_lines,
            drop_empty: self.drop_empty,
            base_case: self.base_case,
            lower_flag: self.lower_flag.clone(),
            upper_flag: self.upper_flag.clone(),
            rec_mode: self.rec_mode,
            in_delim: self.in_delim.clone(),
            in_delim_flag: self.in_delim_flag.clone(),
            trim_cols: self.trim_cols,
            out_delim: self.out_delim.clone(),
            proj_cols: self.proj_cols.clone(),
            col_flag: self.col_flag.clone(),
            substr_default: self.substr_default.clone(),
            substr_flag: self.substr_flag.clone(),
            invert_flag: self.invert_flag.clone(),
            prefix_col: self.prefix_col,
            prefix_flag: self.prefix_flag.clone(),
            num_filt_col: self.num_filt_col,
            num_filt_default: self.num_filt_default,
            num_filt_flag: self.num_filt_flag.clone(),
            group_key_col: self.group_key_col,
            group_val_col: self.group_val_col,
            group_default_agg: self.group_default_agg,
            group_agg_flags: self.group_agg_flags.clone(),
            sort_mode: self.sort_mode,
            sort_flag: self.sort_flag.clone(),
            sort_key_col: self.sort_key_col,
            uniq_mode: self.uniq_mode,
            uniq_flag: self.uniq_flag.clone(),
            rev_mode: self.rev_mode,
            rev_flag: self.rev_flag.clone(),
            head_default: self.head_default,
            head_flag: self.head_flag.clone(),
            tail_default: self.tail_default,
            tail_flag: self.tail_flag.clone(),
            num_mode: self.num_mode,
            num_flag: self.num_flag.clone(),
            num_sep: self.num_sep.clone(),
            count_mode: self.count_mode,
            count_flag: self.count_flag.clone(),
        }
    }
}
impl PartialEq for LinePipeProg {
    fn eq(&self, o: &Self) -> bool {
        self.allow_combined_short == o.allow_combined_short
            && self.unknown_flag_err == o.unknown_flag_err
            && self.source_file_pos == o.source_file_pos
            && self.missing_file_err == o.missing_file_err
            && self.out_file_flag == o.out_file_flag
            && self.trim_lines == o.trim_lines
            && self.drop_empty == o.drop_empty
            && self.base_case == o.base_case
            && self.lower_flag == o.lower_flag
            && self.upper_flag == o.upper_flag
            && self.rec_mode == o.rec_mode
            && self.in_delim == o.in_delim
            && self.in_delim_flag == o.in_delim_flag
            && self.trim_cols == o.trim_cols
            && self.out_delim == o.out_delim
            && self.proj_cols == o.proj_cols
            && self.col_flag == o.col_flag
            && self.substr_default == o.substr_default
            && self.substr_flag == o.substr_flag
            && self.invert_flag == o.invert_flag
            && self.prefix_col == o.prefix_col
            && self.prefix_flag == o.prefix_flag
            && self.num_filt_col == o.num_filt_col
            && self.num_filt_default == o.num_filt_default
            && self.num_filt_flag == o.num_filt_flag
            && self.group_key_col == o.group_key_col
            && self.group_val_col == o.group_val_col
            && self.group_default_agg == o.group_default_agg
            && self.group_agg_flags == o.group_agg_flags
            && self.sort_mode == o.sort_mode
            && self.sort_flag == o.sort_flag
            && self.sort_key_col == o.sort_key_col
            && self.uniq_mode == o.uniq_mode
            && self.uniq_flag == o.uniq_flag
            && self.rev_mode == o.rev_mode
            && self.rev_flag == o.rev_flag
            && self.head_default == o.head_default
            && self.head_flag == o.head_flag
            && self.tail_default == o.tail_default
            && self.tail_flag == o.tail_flag
            && self.num_mode == o.num_mode
            && self.num_flag == o.num_flag
            && self.num_sep == o.num_sep
            && self.count_mode == o.count_mode
            && self.count_flag == o.count_flag
    }
}

struct IntStreamProg {
    source_file_pos: bool,
    missing_file_err: Option<ErrSpec>,
    base_op: u8, // 0=sum, 1=min, 2=max, 3=mean, 4=count, 5=diffs, 6=prefix_sums, 7=prod, 8=map_xor_add, 9=map_affine
    flag_ops: Vec<(String, u8)>,
    rev_flag: Option<String>,
    hex_flag: Option<String>,
    map_a: i64,
    map_b: i64,
    empty_err: Option<ErrSpec>,
    empty_err_ops: u16,
}
impl Clone for IntStreamProg {
    fn clone(&self) -> Self {
        Self {
            source_file_pos: self.source_file_pos,
            missing_file_err: self.missing_file_err.clone(),
            base_op: self.base_op,
            flag_ops: self.flag_ops.clone(),
            rev_flag: self.rev_flag.clone(),
            hex_flag: self.hex_flag.clone(),
            map_a: self.map_a,
            map_b: self.map_b,
            empty_err: self.empty_err.clone(),
            empty_err_ops: self.empty_err_ops,
        }
    }
}
impl PartialEq for IntStreamProg {
    fn eq(&self, o: &Self) -> bool {
        self.source_file_pos == o.source_file_pos
            && self.missing_file_err == o.missing_file_err
            && self.base_op == o.base_op
            && self.flag_ops == o.flag_ops
            && self.rev_flag == o.rev_flag
            && self.hex_flag == o.hex_flag
            && self.map_a == o.map_a
            && self.map_b == o.map_b
            && self.empty_err == o.empty_err
            && self.empty_err_ops == o.empty_err_ops
    }
}

struct ArgvMathProg {
    expected_arity: usize,
    arity_err: Option<ErrSpec>,
    parse_err: Option<ErrSpec>,
    kind: u8, // 0=affine, 1=mod_quad, 2=clamp, 3=gcd_lcm
    coeffs: [i64; 6],
    modulus: i64,
    alt_flag: Option<String>,
    guard_err: Option<ErrSpec>,
}
impl Clone for ArgvMathProg {
    fn clone(&self) -> Self {
        Self {
            expected_arity: self.expected_arity,
            arity_err: self.arity_err.clone(),
            parse_err: self.parse_err.clone(),
            kind: self.kind,
            coeffs: self.coeffs,
            modulus: self.modulus,
            alt_flag: self.alt_flag.clone(),
            guard_err: self.guard_err.clone(),
        }
    }
}
impl PartialEq for ArgvMathProg {
    fn eq(&self, o: &Self) -> bool {
        self.expected_arity == o.expected_arity
            && self.arity_err == o.arity_err
            && self.parse_err == o.parse_err
            && self.kind == o.kind
            && self.coeffs == o.coeffs
            && self.modulus == o.modulus
            && self.alt_flag == o.alt_flag
            && self.guard_err == o.guard_err
    }
}

enum KvCmd {
    InitEmpty,
    Put(Option<ErrSpec>),
    Get(Option<ErrSpec>, bool, Option<ErrSpec>), // missing_err, default_zero, arity_err
    Del(Option<ErrSpec>, Option<ErrSpec>),
    ListPairs(Vec<u8>),
    ListKeys,
    Count,
    SumVals,
    AddInt(bool, bool, Option<ErrSpec>, Option<ErrSpec>), // rej_neg, rej_zero, bad_val_err, bad_int_err
    SubInt(bool, bool, bool, Option<ErrSpec>, Option<ErrSpec>, Option<ErrSpec>), // rej_neg, rej_zero, drop_zero, bad_val_err, underflow_err, bad_int_err
}
impl Clone for KvCmd {
    fn clone(&self) -> Self {
        match self {
            KvCmd::InitEmpty => KvCmd::InitEmpty,
            KvCmd::Put(a) => KvCmd::Put(a.clone()),
            KvCmd::Get(a, b, c) => KvCmd::Get(a.clone(), *b, c.clone()),
            KvCmd::Del(a, b) => KvCmd::Del(a.clone(), b.clone()),
            KvCmd::ListPairs(d) => KvCmd::ListPairs(d.clone()),
            KvCmd::ListKeys => KvCmd::ListKeys,
            KvCmd::Count => KvCmd::Count,
            KvCmd::SumVals => KvCmd::SumVals,
            KvCmd::AddInt(a, b, c, d) => KvCmd::AddInt(*a, *b, c.clone(), d.clone()),
            KvCmd::SubInt(a, b, c, d, e, f) => KvCmd::SubInt(*a, *b, *c, d.clone(), e.clone(), f.clone()),
        }
    }
}
impl PartialEq for KvCmd {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (KvCmd::InitEmpty, KvCmd::InitEmpty) => true,
            (KvCmd::Put(a), KvCmd::Put(b)) => a == b,
            (KvCmd::Get(a1, a2, a3), KvCmd::Get(b1, b2, b3)) => a1 == b1 && a2 == b2 && a3 == b3,
            (KvCmd::Del(a1, a2), KvCmd::Del(b1, b2)) => a1 == b1 && a2 == b2,
            (KvCmd::ListPairs(a), KvCmd::ListPairs(b)) => a == b,
            (KvCmd::ListKeys, KvCmd::ListKeys) => true,
            (KvCmd::Count, KvCmd::Count) => true,
            (KvCmd::SumVals, KvCmd::SumVals) => true,
            (KvCmd::AddInt(a1, a2, a3, a4), KvCmd::AddInt(b1, b2, b3, b4)) => {
                a1 == b1 && a2 == b2 && a3 == b3 && a4 == b4
            }
            (KvCmd::SubInt(a1, a2, a3, a4, a5, a6), KvCmd::SubInt(b1, b2, b3, b4, b5, b6)) => {
                a1 == b1 && a2 == b2 && a3 == b3 && a4 == b4 && a5 == b5 && a6 == b6
            }
            _ => false,
        }
    }
}

struct StateKvProg {
    path_default: String,
    path_flag: Option<String>,
    delim: Vec<u8>,
    sorted: bool,
    val_is_int: bool,
    subcmd_dispatch: bool,
    cmds: Vec<(String, KvCmd)>,
    bad_cmd_err: Option<ErrSpec>,
}
impl Clone for StateKvProg {
    fn clone(&self) -> Self {
        Self {
            path_default: self.path_default.clone(),
            path_flag: self.path_flag.clone(),
            delim: self.delim.clone(),
            sorted: self.sorted,
            val_is_int: self.val_is_int,
            subcmd_dispatch: self.subcmd_dispatch,
            cmds: self.cmds.clone(),
            bad_cmd_err: self.bad_cmd_err.clone(),
        }
    }
}
impl PartialEq for StateKvProg {
    fn eq(&self, o: &Self) -> bool {
        self.path_default == o.path_default
            && self.path_flag == o.path_flag
            && self.delim == o.delim
            && self.sorted == o.sorted
            && self.val_is_int == o.val_is_int
            && self.subcmd_dispatch == o.subcmd_dispatch
            && self.cmds == o.cmds
            && self.bad_cmd_err == o.bad_cmd_err
    }
}

enum SeqCmd {
    PushBack(bool, Option<ErrSpec>),
    PushPair(Vec<u8>, bool, Option<ErrSpec>),
    PopBack(Option<ErrSpec>),
    PopFront(Option<ErrSpec>),
    PeekBack(Option<ErrSpec>),
    PeekFront(Option<ErrSpec>),
    DupBack(Option<ErrSpec>),
    BinOpBack(u8, Option<ErrSpec>), // 0=add, 1=mul, 2=sub
    Dump,
    Len,
    Clear,
    FilterSumByKey(Vec<u8>),
    PruneByKey(Vec<u8>),
}
impl Clone for SeqCmd {
    fn clone(&self) -> Self {
        match self {
            SeqCmd::PushBack(a, b) => SeqCmd::PushBack(*a, b.clone()),
            SeqCmd::PushPair(a, b, c) => SeqCmd::PushPair(a.clone(), *b, c.clone()),
            SeqCmd::PopBack(a) => SeqCmd::PopBack(a.clone()),
            SeqCmd::PopFront(a) => SeqCmd::PopFront(a.clone()),
            SeqCmd::PeekBack(a) => SeqCmd::PeekBack(a.clone()),
            SeqCmd::PeekFront(a) => SeqCmd::PeekFront(a.clone()),
            SeqCmd::DupBack(a) => SeqCmd::DupBack(a.clone()),
            SeqCmd::BinOpBack(a, b) => SeqCmd::BinOpBack(*a, b.clone()),
            SeqCmd::Dump => SeqCmd::Dump,
            SeqCmd::Len => SeqCmd::Len,
            SeqCmd::Clear => SeqCmd::Clear,
            SeqCmd::FilterSumByKey(d) => SeqCmd::FilterSumByKey(d.clone()),
            SeqCmd::PruneByKey(d) => SeqCmd::PruneByKey(d.clone()),
        }
    }
}
impl PartialEq for SeqCmd {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (SeqCmd::PushBack(a1, a2), SeqCmd::PushBack(b1, b2)) => a1 == b1 && a2 == b2,
            (SeqCmd::PushPair(a1, a2, a3), SeqCmd::PushPair(b1, b2, b3)) => a1 == b1 && a2 == b2 && a3 == b3,
            (SeqCmd::PopBack(a), SeqCmd::PopBack(b)) => a == b,
            (SeqCmd::PopFront(a), SeqCmd::PopFront(b)) => a == b,
            (SeqCmd::PeekBack(a), SeqCmd::PeekBack(b)) => a == b,
            (SeqCmd::PeekFront(a), SeqCmd::PeekFront(b)) => a == b,
            (SeqCmd::DupBack(a), SeqCmd::DupBack(b)) => a == b,
            (SeqCmd::BinOpBack(a1, a2), SeqCmd::BinOpBack(b1, b2)) => a1 == b1 && a2 == b2,
            (SeqCmd::Dump, SeqCmd::Dump) => true,
            (SeqCmd::Len, SeqCmd::Len) => true,
            (SeqCmd::Clear, SeqCmd::Clear) => true,
            (SeqCmd::FilterSumByKey(a), SeqCmd::FilterSumByKey(b)) => a == b,
            (SeqCmd::PruneByKey(a), SeqCmd::PruneByKey(b)) => a == b,
            _ => false,
        }
    }
}

struct StateSeqProg {
    path_default: String,
    path_flag: Option<String>,
    subcmd_dispatch: bool,
    cmds: Vec<(String, SeqCmd)>,
    bad_cmd_err: Option<ErrSpec>,
}
impl Clone for StateSeqProg {
    fn clone(&self) -> Self {
        Self {
            path_default: self.path_default.clone(),
            path_flag: self.path_flag.clone(),
            subcmd_dispatch: self.subcmd_dispatch,
            cmds: self.cmds.clone(),
            bad_cmd_err: self.bad_cmd_err.clone(),
        }
    }
}
impl PartialEq for StateSeqProg {
    fn eq(&self, o: &Self) -> bool {
        self.path_default == o.path_default
            && self.path_flag == o.path_flag
            && self.subcmd_dispatch == o.subcmd_dispatch
            && self.cmds == o.cmds
            && self.bad_cmd_err == o.bad_cmd_err
    }
}

enum VaultCmd {
    WriteStdin,
    Read(Option<ErrSpec>),
    Remove(Option<ErrSpec>),
    ListKeys,
    Exists(Vec<u8>, Vec<u8>),
}
impl Clone for VaultCmd {
    fn clone(&self) -> Self {
        match self {
            VaultCmd::WriteStdin => VaultCmd::WriteStdin,
            VaultCmd::Read(e) => VaultCmd::Read(e.clone()),
            VaultCmd::Remove(e) => VaultCmd::Remove(e.clone()),
            VaultCmd::ListKeys => VaultCmd::ListKeys,
            VaultCmd::Exists(a, b) => VaultCmd::Exists(a.clone(), b.clone()),
        }
    }
}
impl PartialEq for VaultCmd {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (VaultCmd::WriteStdin, VaultCmd::WriteStdin) => true,
            (VaultCmd::Read(a), VaultCmd::Read(b)) => a == b,
            (VaultCmd::Remove(a), VaultCmd::Remove(b)) => a == b,
            (VaultCmd::ListKeys, VaultCmd::ListKeys) => true,
            (VaultCmd::Exists(a1, a2), VaultCmd::Exists(b1, b2)) => a1 == b1 && a2 == b2,
            _ => false,
        }
    }
}

struct StateVaultProg {
    prefix: String,
    suffix: String,
    subcmd_dispatch: bool,
    cmds: Vec<(String, VaultCmd)>,
    bad_cmd_err: Option<ErrSpec>,
}
impl Clone for StateVaultProg {
    fn clone(&self) -> Self {
        Self {
            prefix: self.prefix.clone(),
            suffix: self.suffix.clone(),
            subcmd_dispatch: self.subcmd_dispatch,
            cmds: self.cmds.clone(),
            bad_cmd_err: self.bad_cmd_err.clone(),
        }
    }
}
impl PartialEq for StateVaultProg {
    fn eq(&self, o: &Self) -> bool {
        self.prefix == o.prefix
            && self.suffix == o.suffix
            && self.subcmd_dispatch == o.subcmd_dispatch
            && self.cmds == o.cmds
            && self.bad_cmd_err == o.bad_cmd_err
    }
}

enum FsmCmd {
    Transition(Vec<String>, Option<String>, i64, Option<i64>, Option<ErrSpec>),
    Status(Vec<u8>),
}
impl Clone for FsmCmd {
    fn clone(&self) -> Self {
        match self {
            FsmCmd::Transition(a, b, c, d, e) => {
                FsmCmd::Transition(a.clone(), b.clone(), *c, *d, e.clone())
            }
            FsmCmd::Status(s) => FsmCmd::Status(s.clone()),
        }
    }
}
impl PartialEq for FsmCmd {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (FsmCmd::Transition(a1, a2, a3, a4, a5), FsmCmd::Transition(b1, b2, b3, b4, b5)) => {
                a1 == b1 && a2 == b2 && a3 == b3 && a4 == b4 && a5 == b5
            }
            (FsmCmd::Status(a), FsmCmd::Status(b)) => a == b,
            _ => false,
        }
    }
}

struct StateFsmProg {
    path_default: String,
    state_key: String,
    count_key: String,
    delim: Vec<u8>,
    init_state: String,
    init_count: i64,
    cmds: Vec<(String, FsmCmd)>,
    bad_cmd_err: Option<ErrSpec>,
}
impl Clone for StateFsmProg {
    fn clone(&self) -> Self {
        Self {
            path_default: self.path_default.clone(),
            state_key: self.state_key.clone(),
            count_key: self.count_key.clone(),
            delim: self.delim.clone(),
            init_state: self.init_state.clone(),
            init_count: self.init_count,
            cmds: self.cmds.clone(),
            bad_cmd_err: self.bad_cmd_err.clone(),
        }
    }
}
impl PartialEq for StateFsmProg {
    fn eq(&self, o: &Self) -> bool {
        self.path_default == o.path_default
            && self.state_key == o.state_key
            && self.count_key == o.count_key
            && self.delim == o.delim
            && self.init_state == o.init_state
            && self.init_count == o.init_count
            && self.cmds == o.cmds
            && self.bad_cmd_err == o.bad_cmd_err
    }
}

struct FallbackProg {
    default_out: Output,
    echo_stdin: bool,
    table: Vec<(Input, Output)>,
}
impl Clone for FallbackProg {
    fn clone(&self) -> Self {
        Self {
            default_out: self.default_out.clone(),
            echo_stdin: self.echo_stdin,
            table: self.table.clone(),
        }
    }
}
impl PartialEq for FallbackProg {
    fn eq(&self, o: &Self) -> bool {
        self.default_out == o.default_out && self.echo_stdin == o.echo_stdin && self.table == o.table
    }
}

enum Prog {
    Codec(CodecProg),
    LinePipe(LinePipeProg),
    IntStream(IntStreamProg),
    ArgvMath(ArgvMathProg),
    StateKv(StateKvProg),
    StateSeq(StateSeqProg),
    StateVault(StateVaultProg),
    StateFsm(StateFsmProg),
    Fallback(FallbackProg),
}
impl Clone for Prog {
    fn clone(&self) -> Self {
        match self {
            Prog::Codec(p) => Prog::Codec(p.clone()),
            Prog::LinePipe(p) => Prog::LinePipe(p.clone()),
            Prog::IntStream(p) => Prog::IntStream(p.clone()),
            Prog::ArgvMath(p) => Prog::ArgvMath(p.clone()),
            Prog::StateKv(p) => Prog::StateKv(p.clone()),
            Prog::StateSeq(p) => Prog::StateSeq(p.clone()),
            Prog::StateVault(p) => Prog::StateVault(p.clone()),
            Prog::StateFsm(p) => Prog::StateFsm(p.clone()),
            Prog::Fallback(p) => Prog::Fallback(p.clone()),
        }
    }
}
impl PartialEq for Prog {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (Prog::Codec(a), Prog::Codec(b)) => a == b,
            (Prog::LinePipe(a), Prog::LinePipe(b)) => a == b,
            (Prog::IntStream(a), Prog::IntStream(b)) => a == b,
            (Prog::ArgvMath(a), Prog::ArgvMath(b)) => a == b,
            (Prog::StateKv(a), Prog::StateKv(b)) => a == b,
            (Prog::StateSeq(a), Prog::StateSeq(b)) => a == b,
            (Prog::StateVault(a), Prog::StateVault(b)) => a == b,
            (Prog::StateFsm(a), Prog::StateFsm(b)) => a == b,
            (Prog::Fallback(a), Prog::Fallback(b)) => a == b,
            _ => false,
        }
    }
}

// =========================================================================
// SECTION 4B: EXACT SYMBOLIC EVALUATOR, SERIALIZATION & DESCRIPTORS
// =========================================================================

fn parse_flags_general(
    argv: &[String],
    val_flags: &[&str],
    allow_combined: bool,
) -> (BTreeSet<String>, BTreeMap<String, String>, Vec<String>) {
    let mut bools: BTreeSet<String> = BTreeSet::new();
    let mut vals: BTreeMap<String, String> = BTreeMap::new();
    let mut pos: Vec<String> = Vec::new();
    let mut i = 1usize;
    let mut end_opts = false;
    while i < argv.len() {
        let a = &argv[i];
        if !end_opts && a == "--" {
            end_opts = true;
            i += 1;
            continue;
        }
        if !end_opts && looks_like_flag(a) {
            if let Some(eq) = a.find('=') {
                let k = &a[..eq];
                let v = &a[eq + 1..];
                vals.insert(k.to_string(), v.to_string());
                i += 1;
                continue;
            }
            if val_flags.iter().any(|&vf| vf == a.as_str()) {
                if i + 1 < argv.len() {
                    vals.insert(a.clone(), argv[i + 1].clone());
                    i += 2;
                    continue;
                }
            }
            if allow_combined && a.starts_with('-') && !a.starts_with("--") && a.len() > 2 {
                for ch in a.bytes().skip(1) {
                    let mut s = String::from("-");
                    s.push(ch as char);
                    bools.insert(s);
                }
            } else {
                bools.insert(a.clone());
            }
        } else {
            pos.push(a.clone());
        }
        i += 1;
    }
    (bools, vals, pos)
}

fn flag_on(bools: &BTreeSet<String>, f: &Option<String>) -> bool {
    match f {
        Some(k) => bools.contains(k),
        None => false,
    }
}

fn flag_val<'a>(vals: &'a BTreeMap<String, String>, f: &Option<String>) -> Option<&'a str> {
    match f {
        Some(k) => vals.get(k).map(|s| s.as_str()),
        None => None,
    }
}

fn eval_codec(p: &CodecProg, x: &Input) -> Output {
    let mut vf: Vec<&str> = Vec::new();
    if let Some(ref s) = p.out_file_flag { vf.push(s.as_str()); }
    if let Some(ref s) = p.shift_flag { vf.push(s.as_str()); }
    let (bools, vals, pos) = parse_flags_general(&x.argv, &vf, true);
    let data = if p.source_file_pos && !pos.is_empty() {
        let fp = &pos[0];
        match x.files.get(fp) {
            Some(d) => d.clone(),
            None => {
                if let Some(ref err) = p.missing_file_err {
                    return err.make(fp.as_bytes(), x.files.clone());
                }
                return Output {
                    exit_code: 1,
                    stdout: Vec::new(),
                    stderr: format!("missing file: {}\n", fp).into_bytes(),
                    files: x.files.clone(),
                };
            }
        }
    } else {
        x.stdin.clone()
    };

    let dec = flag_on(&bools, &p.decode_flag);
    let rev = flag_on(&bools, &p.rev_flag);
    let mut out_bytes: Vec<u8> = match &p.kind {
        CodecKind::Identity => data,
        CodecKind::ToUpper => data.iter().map(|b| b.to_ascii_uppercase()).collect(),
        CodecKind::ToLower => data.iter().map(|b| b.to_ascii_lowercase()).collect(),
        CodecKind::ReverseBytes => {
            let mut v = data;
            v.reverse();
            v
        }
        CodecKind::XorHex(key, upper, trailing_nl, bad_err) => {
            if dec {
                let Some(raw) = decode_hex_bytes(&data) else {
                    if let Some(ref err) = bad_err {
                        return err.make(b"", x.files.clone());
                    }
                    return Output {
                        exit_code: 1,
                        stdout: Vec::new(),
                        stderr: b"bad hex\n".to_vec(),
                        files: x.files.clone(),
                    };
                };
                if key.is_empty() {
                    raw
                } else {
                    raw.iter()
                        .enumerate()
                        .map(|(i, &b)| b ^ key[i % key.len()])
                        .collect()
                }
            } else {
                let xored: Vec<u8> = if key.is_empty() {
                    data
                } else {
                    data.iter()
                        .enumerate()
                        .map(|(i, &b)| b ^ key[i % key.len()])
                        .collect()
                };
                encode_hex_bytes(&xored, *upper, *trailing_nl)
            }
        }
        CodecKind::AddModHex(k, upper, trailing_nl, bad_err) => {
            if dec {
                let Some(raw) = decode_hex_bytes(&data) else {
                    if let Some(ref err) = bad_err {
                        return err.make(b"", x.files.clone());
                    }
                    return Output {
                        exit_code: 1,
                        stdout: Vec::new(),
                        stderr: b"bad hex\n".to_vec(),
                        files: x.files.clone(),
                    };
                };
                raw.iter().map(|&b| b.wrapping_sub(*k)).collect()
            } else {
                let shifted: Vec<u8> = data.iter().map(|&b| b.wrapping_add(*k)).collect();
                encode_hex_bytes(&shifted, *upper, *trailing_nl)
            }
        }
        CodecKind::Caesar(def_k) => {
            let k = flag_val(&vals, &p.shift_flag)
                .and_then(parse_i64_str)
                .unwrap_or(*def_k);
            let s = k.rem_euclid(26) as u8;
            data.into_iter()
                .map(|b| {
                    if b.is_ascii_lowercase() {
                        b'a' + (b - b'a' + s) % 26
                    } else if b.is_ascii_uppercase() {
                        b'A' + (b - b'A' + s) % 26
                    } else {
                        b
                    }
                })
                .collect()
        }
        CodecKind::Rle(bad_err) => {
            if dec {
                let mut out = Vec::new();
                let mut i = 0;
                while i < data.len() {
                    if !data[i].is_ascii_digit() {
                        if let Some(ref err) = bad_err {
                            return err.make(b"", x.files.clone());
                        }
                        return Output {
                            exit_code: 1,
                            stdout: Vec::new(),
                            stderr: b"bad rle\n".to_vec(),
                            files: x.files.clone(),
                        };
                    }
                    let mut n = 0usize;
                    while i < data.len() && data[i].is_ascii_digit() {
                        n = n.saturating_mul(10).saturating_add((data[i] - b'0') as usize);
                        i += 1;
                    }
                    if i >= data.len() {
                        if let Some(ref err) = bad_err {
                            return err.make(b"", x.files.clone());
                        }
                        return Output {
                            exit_code: 1,
                            stdout: Vec::new(),
                            stderr: b"bad rle\n".to_vec(),
                            files: x.files.clone(),
                        };
                    }
                    let ch = data[i];
                    i += 1;
                    for _ in 0..n.min(65536) {
                        out.push(ch);
                    }
                }
                out
            } else {
                let mut out = Vec::new();
                let mut i = 0;
                while i < data.len() {
                    let ch = data[i];
                    let mut j = i + 1;
                    while j < data.len() && data[j] == ch {
                        j += 1;
                    }
                    out.extend_from_slice((j - i).to_string().as_bytes());
                    out.push(ch);
                    i = j;
                }
                out
            }
        }
        CodecKind::Checksum(modulus, slot0, slot1, tpl) => {
            let calc = |slot: u8| -> u64 {
                match slot {
                    0 => {
                        let mut s = 0u64;
                        let m = (*modulus).max(1);
                        for &b in &data {
                            s = (s + b as u64) % m;
                        }
                        s
                    }
                    1 => data.len() as u64,
                    2 => {
                        let mut xr = 0u64;
                        for &b in &data {
                            xr ^= b as u64;
                        }
                        xr
                    }
                    3 => split_lines_lossless(&data).len() as u64,
                    4 => bytes_to_lossy_str(&data).split_whitespace().count() as u64,
                    _ => data.iter().map(|&b| b as u64).sum(),
                }
            };
            let v0 = calc(*slot0).to_string();
            let v1 = calc(*slot1).to_string();
            tpl.render2(v0.as_bytes(), v1.as_bytes())
        }
        CodecKind::RawXor(key) => {
            if key.is_empty() {
                data
            } else {
                data.iter()
                    .enumerate()
                    .map(|(i, &b)| b ^ key[i % key.len()])
                    .collect()
            }
        }
        CodecKind::RawAddMod(k) => {
            if dec {
                data.iter().map(|&b| b.wrapping_sub(*k)).collect()
            } else {
                data.iter().map(|&b| b.wrapping_add(*k)).collect()
            }
        }
    };
    if rev {
        out_bytes.reverse();
    }
    let mut files = x.files.clone();
    if let Some(out_p) = flag_val(&vals, &p.out_file_flag) {
        files.insert(out_p.to_string(), out_bytes);
        Output {
            exit_code: 0,
            stdout: Vec::new(),
            stderr: Vec::new(),
            files,
        }
    } else {
        Output {
            exit_code: 0,
            stdout: out_bytes,
            stderr: Vec::new(),
            files,
        }
    }
}

fn eval_line_pipe(p: &LinePipeProg, x: &Input) -> Output {
    let mut vf: Vec<&str> = Vec::new();
    if let Some(ref s) = p.out_file_flag { vf.push(s.as_str()); }
    if let Some(ref s) = p.in_delim_flag { vf.push(s.as_str()); }
    if let Some(ref s) = p.col_flag { vf.push(s.as_str()); }
    if let Some(ref s) = p.substr_flag { vf.push(s.as_str()); }
    if let Some(ref s) = p.prefix_flag { vf.push(s.as_str()); }
    if let Some(ref s) = p.num_filt_flag { vf.push(s.as_str()); }
    if let Some(ref s) = p.head_flag { vf.push(s.as_str()); }
    if let Some(ref s) = p.tail_flag { vf.push(s.as_str()); }
    let (bools, vals, pos) = parse_flags_general(&x.argv, &vf, p.allow_combined_short);

    // Check unknown flag error if configured
    if let Some(ref uerr) = p.unknown_flag_err {
        let mut known: BTreeSet<String> = BTreeSet::new();
        for f in [
            &p.lower_flag,
            &p.upper_flag,
            &p.invert_flag,
            &p.sort_flag,
            &p.uniq_flag,
            &p.rev_flag,
            &p.num_flag,
            &p.count_flag,
        ] {
            if let Some(s) = f {
                known.insert(s.clone());
            }
        }
        for (s, _) in &p.group_agg_flags {
            known.insert(s.clone());
        }
        for b in &bools {
            if !known.contains(b) {
                let arg_b = if b.starts_with('-') && b.len() >= 2 {
                    &b.as_bytes()[1..]
                } else {
                    b.as_bytes()
                };
                return uerr.make(arg_b, x.files.clone());
            }
        }
    }

    let data = if p.source_file_pos && !pos.is_empty() {
        let fp = &pos[0];
        match x.files.get(fp) {
            Some(d) => d.clone(),
            None => {
                if let Some(ref err) = p.missing_file_err {
                    return err.make(fp.as_bytes(), x.files.clone());
                }
                return Output {
                    exit_code: 1,
                    stdout: Vec::new(),
                    stderr: format!("missing file: {}\n", fp).into_bytes(),
                    files: x.files.clone(),
                };
            }
        }
    } else {
        x.stdin.clone()
    };

    let raw_lines = split_lines_lossless(&data);
    let do_sort = p.sort_mode == 1
        || p.sort_mode == 3
        || ((p.sort_mode == 2 || p.sort_mode == 4) && flag_on(&bools, &p.sort_flag));
    let sort_num_col = p.sort_mode == 3 || p.sort_mode == 4;
    let do_uniq_global = p.uniq_mode == 1 || (p.uniq_mode == 2 && flag_on(&bools, &p.uniq_flag));
    let do_uniq_adj = p.uniq_mode == 3 || (p.uniq_mode == 4 && flag_on(&bools, &p.uniq_flag));
    let do_rev = p.rev_mode == 1 || (p.rev_mode == 2 && flag_on(&bools, &p.rev_flag));
    let do_num = p.num_mode == 1 || (p.num_mode == 2 && flag_on(&bools, &p.num_flag));
    let do_count = p.count_mode == 1 || (p.count_mode == 2 && flag_on(&bools, &p.count_flag));
    let case_mode = if flag_on(&bools, &p.upper_flag) {
        2
    } else if flag_on(&bools, &p.lower_flag) {
        1
    } else {
        p.base_case
    };

    let mut out_lines: Vec<Vec<u8>> = Vec::new();
    if p.rec_mode == 2 {
        // Group-by rollup
        let mut agg = p.group_default_agg;
        for (fl, m) in &p.group_agg_flags {
            if bools.contains(fl) {
                agg = *m;
            }
        }
        let mut groups: BTreeMap<Vec<u8>, Vec<i64>> = BTreeMap::new();
        for l in &raw_lines {
            let cols = split_on_bytes(l, &p.in_delim);
            if cols.len() <= p.group_key_col || cols.len() <= p.group_val_col {
                continue;
            }
            let k = if p.trim_cols {
                trim_ascii_bytes(&cols[p.group_key_col]).to_vec()
            } else {
                cols[p.group_key_col].clone()
            };
            if let Some(v) = parse_i64_bytes(&cols[p.group_val_col]) {
                groups.entry(k).or_insert_with(Vec::new).push(v);
            }
        }
        for (k, vs) in groups {
            let val: i64 = match agg {
                1 => vs.len() as i64,
                2 => *vs.iter().max().unwrap_or(&0),
                3 => *vs.iter().min().unwrap_or(&0),
                _ => vs.iter().sum(),
            };
            let mut row = k;
            row.extend_from_slice(&p.out_delim);
            row.extend_from_slice(val.to_string().as_bytes());
            out_lines.push(row);
        }
        if do_rev {
            out_lines.reverse();
        }
    } else if p.rec_mode == 1 {
        // Delimited record filter + projection
        let delim: Vec<u8> = flag_val(&vals, &p.in_delim_flag)
            .map(|s| s.as_bytes().to_vec())
            .unwrap_or_else(|| p.in_delim.clone());
        let sub_pat: Option<Vec<u8>> = flag_val(&vals, &p.substr_flag)
            .map(|s| s.as_bytes().to_vec())
            .or_else(|| p.substr_default.clone());
        let invert = flag_on(&bools, &p.invert_flag);
        let pref_pat: Option<Vec<u8>> = flag_val(&vals, &p.prefix_flag).map(|s| s.as_bytes().to_vec());
        let min_thresh: Option<i64> = flag_val(&vals, &p.num_filt_flag)
            .and_then(parse_i64_str)
            .or(p.num_filt_default);
        let override_col: Option<usize> = flag_val(&vals, &p.col_flag)
            .and_then(|s| s.parse::<usize>().ok())
            .and_then(|c| if c >= 1 { Some(c - 1) } else { None });

        let mut keyed_rows: Vec<(i64, Vec<u8>)> = Vec::new();
        for l in &raw_lines {
            if p.drop_empty && trim_ascii_bytes(l).is_empty() {
                continue;
            }
            if let Some(ref pat) = sub_pat {
                let matched = contains_bytes(l, pat);
                if matched == invert {
                    continue;
                }
            }
            let cols = split_on_bytes(l, &delim);
            let max_needed = p
                .proj_cols
                .iter()
                .copied()
                .chain(p.num_filt_col.into_iter())
                .chain(p.prefix_col.into_iter())
                .max()
                .unwrap_or(0);
            if p.num_filt_col.is_some() && cols.len() <= max_needed {
                continue;
            }
            let mut sort_k = 0i64;
            if let Some(nc) = p.num_filt_col {
                if nc >= cols.len() {
                    continue;
                }
                let Some(v) = parse_i64_bytes(&cols[nc]) else {
                    continue;
                };
                if let Some(th) = min_thresh {
                    if v < th {
                        continue;
                    }
                }
                sort_k = v;
            } else if sort_num_col && p.sort_key_col < cols.len() {
                sort_k = parse_i64_bytes(&cols[p.sort_key_col]).unwrap_or(0);
            }
            if let (Some(pc), Some(ref pp)) = (p.prefix_col, &pref_pat) {
                if pc >= cols.len() {
                    continue;
                }
                let field = if p.trim_cols {
                    trim_ascii_bytes(&cols[pc])
                } else {
                    &cols[pc]
                };
                if !field.starts_with(pp) {
                    continue;
                }
            }
            let projected = if let Some(cidx) = override_col {
                let f = cols.get(cidx).map(|v| v.as_slice()).unwrap_or(b"");
                if p.trim_cols { trim_ascii_bytes(f).to_vec() } else { f.to_vec() }
            } else if !p.proj_cols.is_empty() {
                let mut row = Vec::new();
                for (pi, &ci) in p.proj_cols.iter().enumerate() {
                    if pi > 0 {
                        row.extend_from_slice(&p.out_delim);
                    }
                    let f = cols.get(ci).map(|v| v.as_slice()).unwrap_or(b"");
                    if p.trim_cols {
                        row.extend_from_slice(trim_ascii_bytes(f));
                    } else {
                        row.extend_from_slice(f);
                    }
                }
                row
            } else {
                l.clone()
            };
            keyed_rows.push((sort_k, projected));
        }
        if do_sort {
            if sort_num_col {
                keyed_rows.sort_by_key(|r| r.0);
            } else {
                keyed_rows.sort_by(|a, b| a.1.cmp(&b.1));
            }
        }
        out_lines = keyed_rows.into_iter().map(|(_, r)| r).collect();
        if do_uniq_global {
            let mut seen: BTreeSet<Vec<u8>> = BTreeSet::new();
            out_lines.retain(|r| seen.insert(r.clone()));
        } else if do_uniq_adj {
            out_lines.dedup();
        }
        if do_rev {
            out_lines.reverse();
        }
    } else {
        // Plain line pipeline
        for l in raw_lines {
            let mut cur = if p.trim_lines {
                trim_ascii_bytes(&l).to_vec()
            } else {
                l
            };
            if case_mode == 1 {
                for b in &mut cur { *b = b.to_ascii_lowercase(); }
            } else if case_mode == 2 {
                for b in &mut cur { *b = b.to_ascii_uppercase(); }
            }
            if p.drop_empty && cur.is_empty() {
                continue;
            }
            out_lines.push(cur);
        }
        let head_n = flag_val(&vals, &p.head_flag)
            .and_then(|s| s.parse::<usize>().ok())
            .or(p.head_default);
        if let Some(n) = head_n {
            out_lines.truncate(n);
        }
        let tail_n = flag_val(&vals, &p.tail_flag)
            .and_then(|s| s.parse::<usize>().ok())
            .or(p.tail_default);
        if let Some(n) = tail_n {
            if out_lines.len() > n {
                out_lines = out_lines.split_off(out_lines.len() - n);
            }
        }
        if do_sort {
            out_lines.sort();
        }
        if do_uniq_global {
            let mut seen: BTreeSet<Vec<u8>> = BTreeSet::new();
            out_lines.retain(|r| seen.insert(r.clone()));
        } else if do_uniq_adj {
            out_lines.dedup();
        }
        if do_rev {
            out_lines.reverse();
        }
    }

    let out_bytes: Vec<u8> = if do_count {
        format!("{}\n", out_lines.len()).into_bytes()
    } else {
        let mut buf = Vec::new();
        for (i, l) in out_lines.iter().enumerate() {
            if do_num {
                buf.extend_from_slice((i + 1).to_string().as_bytes());
                buf.extend_from_slice(&p.num_sep);
            }
            buf.extend_from_slice(l);
            buf.push(b'\n');
        }
        buf
    };

    let mut files = x.files.clone();
    if let Some(out_p) = flag_val(&vals, &p.out_file_flag) {
        files.insert(out_p.to_string(), out_bytes);
        Output {
            exit_code: 0,
            stdout: Vec::new(),
            stderr: Vec::new(),
            files,
        }
    } else {
        Output {
            exit_code: 0,
            stdout: out_bytes,
            stderr: Vec::new(),
            files,
        }
    }
}

fn eval_int_stream(p: &IntStreamProg, x: &Input) -> Output {
    let (bools, _vals, pos) = parse_flags_general(&x.argv, &[], true);
    let data = if p.source_file_pos && !pos.is_empty() {
        let fp = &pos[0];
        match x.files.get(fp) {
            Some(d) => d.clone(),
            None => {
                if let Some(ref err) = p.missing_file_err {
                    return err.make(fp.as_bytes(), x.files.clone());
                }
                return Output {
                    exit_code: 1,
                    stdout: Vec::new(),
                    stderr: format!("missing: {}\n", fp).into_bytes(),
                    files: x.files.clone(),
                };
            }
        }
    } else {
        x.stdin.clone()
    };

    let mut op = p.base_op;
    for a in x.argv.iter().skip(1) {
        for (fl, mop) in &p.flag_ops {
            if a == fl {
                op = *mop;
            }
        }
    }
    let do_rev = flag_on(&bools, &p.rev_flag);
    let do_hex = flag_on(&bools, &p.hex_flag);
    let nums = parse_ints_whitespace(&data);

    if nums.is_empty() && ((p.empty_err_ops >> (op as u16)) & 1) == 1 {
        if let Some(ref err) = p.empty_err {
            return err.make(b"", x.files.clone());
        }
        return Output {
            exit_code: 1,
            stdout: Vec::new(),
            stderr: b"empty input\n".to_vec(),
            files: x.files.clone(),
        };
    }

    let mut out = String::new();
    match op {
        0 => {
            let v: i64 = nums.iter().copied().sum();
            out.push_str(&format!("{}\n", v));
        }
        1 => {
            let v = *nums.iter().min().unwrap_or(&0);
            out.push_str(&format!("{}\n", v));
        }
        2 => {
            let v = *nums.iter().max().unwrap_or(&0);
            out.push_str(&format!("{}\n", v));
        }
        3 => {
            let v = if nums.is_empty() { 0 } else { nums.iter().sum::<i64>() / (nums.len() as i64) };
            out.push_str(&format!("{}\n", v));
        }
        4 => {
            out.push_str(&format!("{}\n", nums.len()));
        }
        5 => {
            let mut ds = Vec::new();
            for w in nums.windows(2) {
                ds.push(w[1] - w[0]);
            }
            if do_rev { ds.reverse(); }
            for v in ds {
                out.push_str(&format!("{}\n", v));
            }
        }
        6 => {
            let mut acc = 0i64;
            let mut ps = Vec::new();
            for v in nums {
                acc += v;
                ps.push(acc);
            }
            if do_rev { ps.reverse(); }
            for v in ps {
                out.push_str(&format!("{}\n", v));
            }
        }
        7 => {
            let v: i64 = nums.iter().copied().product();
            out.push_str(&format!("{}\n", v));
        }
        8 | 9 => {
            let mut ys = Vec::new();
            for v in nums {
                let y = if op == 8 {
                    (v ^ p.map_a).wrapping_add(p.map_b)
                } else {
                    p.map_a.wrapping_mul(v).wrapping_add(p.map_b)
                };
                ys.push(y);
            }
            if do_rev { ys.reverse(); }
            for y in ys {
                if do_hex {
                    out.push_str(&format!("{:x}\n", y));
                } else {
                    out.push_str(&format!("{}\n", y));
                }
            }
        }
        _ => {}
    }
    Output {
        exit_code: 0,
        stdout: out.into_bytes(),
        stderr: Vec::new(),
        files: x.files.clone(),
    }
}

fn eval_argv_math(p: &ArgvMathProg, x: &Input) -> Output {
    let (bools, _vals, pos) = parse_flags_general(&x.argv, &[], false);
    if pos.len() != p.expected_arity {
        if let Some(ref err) = p.arity_err {
            return err.make(b"", x.files.clone());
        }
        return Output {
            exit_code: 2,
            stdout: Vec::new(),
            stderr: b"bad arity\n".to_vec(),
            files: x.files.clone(),
        };
    }
    let mut ns = Vec::with_capacity(pos.len());
    for s in &pos {
        match parse_i64_str(s) {
            Some(v) => ns.push(v),
            None => {
                if let Some(ref err) = p.parse_err {
                    return err.make(s.as_bytes(), x.files.clone());
                }
                return Output {
                    exit_code: 2,
                    stdout: Vec::new(),
                    stderr: b"bad int\n".to_vec(),
                    files: x.files.clone(),
                };
            }
        }
    }
    let a = *ns.get(0).unwrap_or(&0);
    let b = *ns.get(1).unwrap_or(&0);
    let c = *ns.get(2).unwrap_or(&0);
    let res = match p.kind {
        0 => p.coeffs[0]
            .wrapping_add(p.coeffs[1].wrapping_mul(a))
            .wrapping_add(p.coeffs[2].wrapping_mul(b))
            .wrapping_add(p.coeffs[3].wrapping_mul(c)),
        1 => {
            let m = p.modulus.max(1);
            let raw = (p.coeffs[0] as i128)
                + (p.coeffs[1] as i128) * (a as i128)
                + (p.coeffs[2] as i128) * (b as i128)
                + (p.coeffs[3] as i128) * (a as i128) * (a as i128)
                + (p.coeffs[4] as i128) * (a as i128) * (b as i128)
                + (p.coeffs[5] as i128) * (b as i128) * (b as i128);
            raw.rem_euclid(m as i128) as i64
        }
        2 => {
            if b > c {
                if let Some(ref err) = p.guard_err {
                    return err.make(b"", x.files.clone());
                }
                return Output {
                    exit_code: 1,
                    stdout: Vec::new(),
                    stderr: b"bad bounds\n".to_vec(),
                    files: x.files.clone(),
                };
            }
            let raw = p.coeffs[0].wrapping_add(p.coeffs[1].wrapping_mul(a));
            raw.max(b).min(c)
        }
        3 => {
            if a == 0 && b == 0 {
                if let Some(ref err) = p.guard_err {
                    return err.make(b"", x.files.clone());
                }
                return Output {
                    exit_code: 1,
                    stdout: Vec::new(),
                    stderr: b"both zero\n".to_vec(),
                    files: x.files.clone(),
                };
            }
            if flag_on(&bools, &p.alt_flag) {
                lcm_i64(a, b)
            } else {
                gcd_i64(a, b)
            }
        }
        _ => 0,
    };
    Output {
        exit_code: 0,
        stdout: format!("{}\n", res).into_bytes(),
        stderr: Vec::new(),
        files: x.files.clone(),
    }
}

fn eval_state_kv(p: &StateKvProg, x: &Input) -> Output {
    let mut vf: Vec<&str> = Vec::new();
    if let Some(ref f) = p.path_flag { vf.push(f.as_str()); }
    let (_bools, vals, pos) = parse_flags_general(&x.argv, &vf, false);
    let path = flag_val(&vals, &p.path_flag)
        .map(|s| s.to_string())
        .unwrap_or_else(|| p.path_default.clone());
    let mut files = x.files.clone();

    let (cmd_name, args): (&str, &[String]) = if p.subcmd_dispatch {
        if pos.is_empty() {
            if let Some(ref err) = p.bad_cmd_err {
                return err.make(b"", files);
            }
            return Output { exit_code: 2, stdout: Vec::new(), stderr: b"missing command\n".to_vec(), files };
        }
        (pos[0].as_str(), &pos[1..])
    } else {
        ("", &pos[..])
    };

    let cmd = if p.subcmd_dispatch {
        p.cmds.iter().find(|(n, _)| n == cmd_name).map(|(_, c)| c)
    } else {
        p.cmds.first().map(|(_, c)| c)
    };
    let Some(cmd) = cmd else {
        if let Some(ref err) = p.bad_cmd_err {
            return err.make(cmd_name.as_bytes(), files);
        }
        return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad command\n".to_vec(), files };
    };

    let mut entries: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    if let Some(d) = files.get(&path) {
        for l in split_lines_lossless(d) {
            if let Some((k, v)) = split_once_bytes(&l, &p.delim) {
                if let Some(ex) = entries.iter_mut().find(|(ek, _)| *ek == k) {
                    ex.1 = v;
                } else {
                    entries.push((k, v));
                }
            }
        }
    }
    if p.sorted {
        entries.sort_by(|a, b| a.0.cmp(&b.0));
    }

    let save_entries = |fs: &mut Files, ents: &mut Vec<(Vec<u8>, Vec<u8>)>| {
        if p.sorted {
            ents.sort_by(|a, b| a.0.cmp(&b.0));
        }
        let mut buf = Vec::new();
        for (k, v) in ents.iter() {
            buf.extend_from_slice(k);
            buf.extend_from_slice(&p.delim);
            buf.extend_from_slice(v);
            buf.push(b'\n');
        }
        fs.insert(path.clone(), buf);
    };

    match cmd {
        KvCmd::InitEmpty => {
            files.insert(path, Vec::new());
            Output { exit_code: 0, stdout: Vec::new(), stderr: Vec::new(), files }
        }
        KvCmd::Put(arity_err) => {
            if args.len() != 2 {
                if let Some(ref e) = arity_err {
                    return e.make(b"", files);
                }
                if let Some(ref e) = p.bad_cmd_err {
                    return e.make(cmd_name.as_bytes(), files);
                }
                return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad args\n".to_vec(), files };
            }
            let kb = args[0].as_bytes().to_vec();
            let vb = args[1].as_bytes().to_vec();
            if let Some(ex) = entries.iter_mut().find(|(ek, _)| *ek == kb) {
                ex.1 = vb;
            } else {
                entries.push((kb, vb));
            }
            save_entries(&mut files, &mut entries);
            Output { exit_code: 0, stdout: Vec::new(), stderr: Vec::new(), files }
        }
        KvCmd::Get(missing_err, default_zero, arity_err) => {
            if args.len() != 1 {
                if let Some(ref e) = arity_err {
                    return e.make(b"", files);
                }
                if let Some(ref e) = p.bad_cmd_err {
                    return e.make(cmd_name.as_bytes(), files);
                }
                return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad args\n".to_vec(), files };
            }
            let kb = args[0].as_bytes();
            if let Some((_, v)) = entries.iter().find(|(ek, _)| ek.as_slice() == kb) {
                let mut out = v.clone();
                out.push(b'\n');
                Output { exit_code: 0, stdout: out, stderr: Vec::new(), files }
            } else if *default_zero {
                Output { exit_code: 0, stdout: b"0\n".to_vec(), stderr: Vec::new(), files }
            } else {
                if let Some(ref e) = missing_err {
                    return e.make(kb, files);
                }
                Output { exit_code: 1, stdout: Vec::new(), stderr: format!("not found: {}\n", args[0]).into_bytes(), files }
            }
        }
        KvCmd::Del(missing_err, arity_err) => {
            if args.len() != 1 {
                if let Some(ref e) = arity_err {
                    return e.make(b"", files);
                }
                if let Some(ref e) = p.bad_cmd_err {
                    return e.make(cmd_name.as_bytes(), files);
                }
                return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad args\n".to_vec(), files };
            }
            let kb = args[0].as_bytes();
            let before = entries.len();
            entries.retain(|(ek, _)| ek.as_slice() != kb);
            if entries.len() == before {
                if let Some(ref e) = missing_err {
                    return e.make(kb, files);
                }
                return Output { exit_code: 1, stdout: Vec::new(), stderr: format!("not found: {}\n", args[0]).into_bytes(), files };
            }
            save_entries(&mut files, &mut entries);
            Output { exit_code: 0, stdout: Vec::new(), stderr: Vec::new(), files }
        }
        KvCmd::ListPairs(out_delim) => {
            let mut buf = Vec::new();
            for (k, v) in &entries {
                buf.extend_from_slice(k);
                buf.extend_from_slice(out_delim);
                buf.extend_from_slice(v);
                buf.push(b'\n');
            }
            Output { exit_code: 0, stdout: buf, stderr: Vec::new(), files }
        }
        KvCmd::ListKeys => {
            let mut buf = Vec::new();
            for (k, _) in &entries {
                buf.extend_from_slice(k);
                buf.push(b'\n');
            }
            Output { exit_code: 0, stdout: buf, stderr: Vec::new(), files }
        }
        KvCmd::Count => Output {
            exit_code: 0,
            stdout: format!("{}\n", entries.len()).into_bytes(),
            stderr: Vec::new(),
            files,
        },
        KvCmd::SumVals => {
            let mut tot = 0i64;
            for (_, v) in &entries {
                if let Some(n) = parse_i64_bytes(v) {
                    tot += n;
                }
            }
            Output {
                exit_code: 0,
                stdout: format!("{}\n", tot).into_bytes(),
                stderr: Vec::new(),
                files,
            }
        }
        KvCmd::AddInt(rej_neg, rej_zero, bad_val_err, bad_int_err) => {
            if args.len() != 2 {
                if let Some(ref e) = p.bad_cmd_err { return e.make(cmd_name.as_bytes(), files); }
                return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad args\n".to_vec(), files };
            }
            let Some(amt) = parse_i64_str(&args[1]) else {
                if let Some(ref e) = bad_int_err { return e.make(args[1].as_bytes(), files); }
                return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad int\n".to_vec(), files };
            };
            if (*rej_neg && amt < 0) || (*rej_zero && amt == 0) {
                if let Some(ref e) = bad_val_err { return e.make(args[1].as_bytes(), files); }
                return Output { exit_code: 1, stdout: Vec::new(), stderr: b"bad amount\n".to_vec(), files };
            }
            let kb = args[0].as_bytes().to_vec();
            let cur = entries
                .iter()
                .find(|(ek, _)| *ek == kb)
                .and_then(|(_, v)| parse_i64_bytes(v))
                .unwrap_or(0);
            let next = (cur + amt).to_string().into_bytes();
            if let Some(ex) = entries.iter_mut().find(|(ek, _)| *ek == kb) {
                ex.1 = next;
            } else {
                entries.push((kb, next));
            }
            save_entries(&mut files, &mut entries);
            Output { exit_code: 0, stdout: Vec::new(), stderr: Vec::new(), files }
        }
        KvCmd::SubInt(rej_neg, rej_zero, drop_zero, bad_val_err, underflow_err, bad_int_err) => {
            if args.len() != 2 {
                if let Some(ref e) = p.bad_cmd_err { return e.make(cmd_name.as_bytes(), files); }
                return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad args\n".to_vec(), files };
            }
            let Some(amt) = parse_i64_str(&args[1]) else {
                if let Some(ref e) = bad_int_err { return e.make(args[1].as_bytes(), files); }
                return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad int\n".to_vec(), files };
            };
            if (*rej_neg && amt < 0) || (*rej_zero && amt == 0) {
                if let Some(ref e) = bad_val_err { return e.make(args[1].as_bytes(), files); }
                return Output { exit_code: 1, stdout: Vec::new(), stderr: b"bad amount\n".to_vec(), files };
            }
            let kb = args[0].as_bytes().to_vec();
            let cur = entries
                .iter()
                .find(|(ek, _)| *ek == kb)
                .and_then(|(_, v)| parse_i64_bytes(v))
                .unwrap_or(0);
            if cur < amt {
                if let Some(ref e) = underflow_err { return e.make(kb.as_slice(), files); }
                return Output { exit_code: 1, stdout: Vec::new(), stderr: b"insufficient\n".to_vec(), files };
            }
            let rem = cur - amt;
            if *drop_zero && rem == 0 {
                entries.retain(|(ek, _)| *ek != kb);
            } else {
                let next = rem.to_string().into_bytes();
                if let Some(ex) = entries.iter_mut().find(|(ek, _)| *ek == kb) {
                    ex.1 = next;
                } else {
                    entries.push((kb, next));
                }
            }
            save_entries(&mut files, &mut entries);
            Output { exit_code: 0, stdout: Vec::new(), stderr: Vec::new(), files }
        }
    }
}

fn eval_state_seq(p: &StateSeqProg, x: &Input) -> Output {
    let mut vf: Vec<&str> = Vec::new();
    if let Some(ref f) = p.path_flag { vf.push(f.as_str()); }
    let (_bools, vals, pos) = parse_flags_general(&x.argv, &vf, false);
    let path = flag_val(&vals, &p.path_flag)
        .map(|s| s.to_string())
        .unwrap_or_else(|| p.path_default.clone());
    let mut files = x.files.clone();

    let (cmd_name, args): (&str, &[String]) = if p.subcmd_dispatch {
        if pos.is_empty() {
            if let Some(ref err) = p.bad_cmd_err { return err.make(b"", files); }
            return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad cmd\n".to_vec(), files };
        }
        (pos[0].as_str(), &pos[1..])
    } else {
        ("", &pos[..])
    };
    let cmd = if p.subcmd_dispatch {
        p.cmds.iter().find(|(n, _)| n == cmd_name).map(|(_, c)| c)
    } else {
        p.cmds.first().map(|(_, c)| c)
    };
    let Some(cmd) = cmd else {
        if let Some(ref err) = p.bad_cmd_err { return err.make(cmd_name.as_bytes(), files); }
        return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad cmd\n".to_vec(), files };
    };

    let mut lines: Vec<Vec<u8>> = files
        .get(&path)
        .map(|d| split_lines_lossless(d))
        .unwrap_or_default();
    let save_lines = |fs: &mut Files, ls: &[Vec<u8>]| {
        let mut buf = Vec::new();
        for l in ls {
            buf.extend_from_slice(l);
            buf.push(b'\n');
        }
        fs.insert(path.clone(), buf);
    };

    match cmd {
        SeqCmd::PushBack(req_int, bad_int_err) => {
            if args.len() != 1 {
                if let Some(ref e) = p.bad_cmd_err { return e.make(cmd_name.as_bytes(), files); }
                return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad args\n".to_vec(), files };
            }
            if *req_int && parse_i64_str(&args[0]).is_none() {
                if let Some(ref e) = bad_int_err { return e.make(args[0].as_bytes(), files); }
                return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad int\n".to_vec(), files };
            }
            lines.push(args[0].as_bytes().to_vec());
            save_lines(&mut files, &lines);
            Output { exit_code: 0, stdout: Vec::new(), stderr: Vec::new(), files }
        }
        SeqCmd::PushPair(delim, req_int, bad_int_err) => {
            if args.len() != 2 {
                if let Some(ref e) = p.bad_cmd_err { return e.make(cmd_name.as_bytes(), files); }
                return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad args\n".to_vec(), files };
            }
            if *req_int && parse_i64_str(&args[1]).is_none() {
                if let Some(ref e) = bad_int_err { return e.make(args[1].as_bytes(), files); }
                return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad int\n".to_vec(), files };
            }
            let mut row = args[0].as_bytes().to_vec();
            row.extend_from_slice(delim);
            row.extend_from_slice(args[1].as_bytes());
            lines.push(row);
            save_lines(&mut files, &lines);
            Output { exit_code: 0, stdout: Vec::new(), stderr: Vec::new(), files }
        }
        SeqCmd::PopBack(empty_err) => match lines.pop() {
            Some(mut v) => {
                save_lines(&mut files, &lines);
                v.push(b'\n');
                Output { exit_code: 0, stdout: v, stderr: Vec::new(), files }
            }
            None => {
                if let Some(ref e) = empty_err { return e.make(b"", files); }
                Output { exit_code: 1, stdout: Vec::new(), stderr: b"underflow\n".to_vec(), files }
            }
        },
        SeqCmd::PopFront(empty_err) => {
            if lines.is_empty() {
                if let Some(ref e) = empty_err { return e.make(b"", files); }
                return Output { exit_code: 1, stdout: Vec::new(), stderr: b"empty\n".to_vec(), files };
            }
            let mut v = lines.remove(0);
            save_lines(&mut files, &lines);
            v.push(b'\n');
            Output { exit_code: 0, stdout: v, stderr: Vec::new(), files }
        }
        SeqCmd::PeekBack(empty_err) => match lines.last() {
            Some(v) => {
                let mut o = v.clone();
                o.push(b'\n');
                Output { exit_code: 0, stdout: o, stderr: Vec::new(), files }
            }
            None => {
                if let Some(ref e) = empty_err { return e.make(b"", files); }
                Output { exit_code: 1, stdout: Vec::new(), stderr: b"underflow\n".to_vec(), files }
            }
        },
        SeqCmd::PeekFront(empty_err) => match lines.first() {
            Some(v) => {
                let mut o = v.clone();
                o.push(b'\n');
                Output { exit_code: 0, stdout: o, stderr: Vec::new(), files }
            }
            None => {
                if let Some(ref e) = empty_err { return e.make(b"", files); }
                Output { exit_code: 1, stdout: Vec::new(), stderr: b"empty\n".to_vec(), files }
            }
        },
        SeqCmd::DupBack(empty_err) => match lines.last().cloned() {
            Some(v) => {
                lines.push(v);
                save_lines(&mut files, &lines);
                Output { exit_code: 0, stdout: Vec::new(), stderr: Vec::new(), files }
            }
            None => {
                if let Some(ref e) = empty_err { return e.make(b"", files); }
                Output { exit_code: 1, stdout: Vec::new(), stderr: b"underflow\n".to_vec(), files }
            }
        },
        SeqCmd::BinOpBack(op, empty_err) => {
            if lines.len() < 2 {
                if let Some(ref e) = empty_err { return e.make(b"", files); }
                return Output { exit_code: 1, stdout: Vec::new(), stderr: b"underflow\n".to_vec(), files };
            }
            let vb = parse_i64_bytes(&lines.pop().unwrap()).unwrap_or(0);
            let va = parse_i64_bytes(&lines.pop().unwrap()).unwrap_or(0);
            let res = match *op {
                1 => va.wrapping_mul(vb),
                2 => va.wrapping_sub(vb),
                _ => va.wrapping_add(vb),
            };
            lines.push(res.to_string().into_bytes());
            save_lines(&mut files, &lines);
            Output { exit_code: 0, stdout: Vec::new(), stderr: Vec::new(), files }
        }
        SeqCmd::Dump => {
            let mut buf = Vec::new();
            for l in &lines {
                buf.extend_from_slice(l);
                buf.push(b'\n');
            }
            Output { exit_code: 0, stdout: buf, stderr: Vec::new(), files }
        }
        SeqCmd::Len => Output {
            exit_code: 0,
            stdout: format!("{}\n", lines.len()).into_bytes(),
            stderr: Vec::new(),
            files,
        },
        SeqCmd::Clear => {
            files.insert(path, Vec::new());
            Output { exit_code: 0, stdout: Vec::new(), stderr: Vec::new(), files }
        }
        SeqCmd::FilterSumByKey(delim) => {
            if args.len() != 1 {
                if let Some(ref e) = p.bad_cmd_err { return e.make(cmd_name.as_bytes(), files); }
                return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad args\n".to_vec(), files };
            }
            let key = args[0].as_bytes();
            let mut tot = 0i64;
            for l in &lines {
                if let Some((k, v)) = split_once_bytes(l, delim) {
                    if k.as_slice() == key {
                        if let Some(n) = parse_i64_bytes(&v) {
                            tot += n;
                        }
                    }
                }
            }
            Output { exit_code: 0, stdout: format!("{}\n", tot).into_bytes(), stderr: Vec::new(), files }
        }
        SeqCmd::PruneByKey(delim) => {
            if args.len() != 1 {
                if let Some(ref e) = p.bad_cmd_err { return e.make(cmd_name.as_bytes(), files); }
                return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad args\n".to_vec(), files };
            }
            let key = args[0].as_bytes();
            lines.retain(|l| {
                if let Some((k, _)) = split_once_bytes(l, delim) {
                    k.as_slice() != key
                } else {
                    false
                }
            });
            save_lines(&mut files, &lines);
            Output { exit_code: 0, stdout: Vec::new(), stderr: Vec::new(), files }
        }
    }
}

fn eval_state_vault(p: &StateVaultProg, x: &Input) -> Output {
    let mut files = x.files.clone();
    let (cmd_name, args): (&str, &[String]) = if p.subcmd_dispatch {
        if x.argv.len() < 2 {
            if let Some(ref e) = p.bad_cmd_err { return e.make(b"", files); }
            return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad cmd\n".to_vec(), files };
        }
        (x.argv[1].as_str(), &x.argv[2..])
    } else {
        ("", x.argv.get(1..).unwrap_or(&[]))
    };
    let cmd = if p.subcmd_dispatch {
        p.cmds.iter().find(|(n, _)| n == cmd_name).map(|(_, c)| c)
    } else {
        p.cmds.first().map(|(_, c)| c)
    };
    let Some(cmd) = cmd else {
        if let Some(ref e) = p.bad_cmd_err { return e.make(cmd_name.as_bytes(), files); }
        return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad cmd\n".to_vec(), files };
    };
    let full_key = |k: &str| -> String { format!("{}{}{}", p.prefix, k, p.suffix) };
    match cmd {
        VaultCmd::WriteStdin => {
            if args.len() != 1 {
                if let Some(ref e) = p.bad_cmd_err { return e.make(cmd_name.as_bytes(), files); }
                return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad args\n".to_vec(), files };
            }
            files.insert(full_key(&args[0]), x.stdin.clone());
            Output { exit_code: 0, stdout: Vec::new(), stderr: Vec::new(), files }
        }
        VaultCmd::Read(missing_err) => {
            if args.len() != 1 {
                if let Some(ref e) = p.bad_cmd_err { return e.make(cmd_name.as_bytes(), files); }
                return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad args\n".to_vec(), files };
            }
            match files.get(&full_key(&args[0])) {
                Some(d) => Output { exit_code: 0, stdout: d.clone(), stderr: Vec::new(), files },
                None => {
                    if let Some(ref e) = missing_err { return e.make(args[0].as_bytes(), files); }
                    Output { exit_code: 1, stdout: Vec::new(), stderr: format!("missing: {}\n", args[0]).into_bytes(), files }
                }
            }
        }
        VaultCmd::Remove(missing_err) => {
            if args.len() != 1 {
                if let Some(ref e) = p.bad_cmd_err { return e.make(cmd_name.as_bytes(), files); }
                return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad args\n".to_vec(), files };
            }
            if files.remove(&full_key(&args[0])).is_none() {
                if let Some(ref e) = missing_err { return e.make(args[0].as_bytes(), files); }
                return Output { exit_code: 1, stdout: Vec::new(), stderr: format!("missing: {}\n", args[0]).into_bytes(), files };
            }
            Output { exit_code: 0, stdout: Vec::new(), stderr: Vec::new(), files }
        }
        VaultCmd::ListKeys => {
            let mut out = Vec::new();
            for k in files.keys() {
                if let Some(rest) = k.strip_prefix(&p.prefix) {
                    if let Some(inner) = rest.strip_suffix(&p.suffix) {
                        out.extend_from_slice(inner.as_bytes());
                        out.push(b'\n');
                    }
                }
            }
            Output { exit_code: 0, stdout: out, stderr: Vec::new(), files }
        }
        VaultCmd::Exists(yes_b, no_b) => {
            if args.len() != 1 {
                if let Some(ref e) = p.bad_cmd_err { return e.make(cmd_name.as_bytes(), files); }
                return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad args\n".to_vec(), files };
            }
            let out = if files.contains_key(&full_key(&args[0])) {
                yes_b.clone()
            } else {
                no_b.clone()
            };
            Output { exit_code: 0, stdout: out, stderr: Vec::new(), files }
        }
    }
}

fn eval_state_fsm(p: &StateFsmProg, x: &Input) -> Output {
    let mut files = x.files.clone();
    let mut state = p.init_state.clone();
    let mut count = p.init_count;
    if let Some(d) = files.get(&p.path_default) {
        for l in split_lines_lossless(d) {
            if let Some((k, v)) = split_once_bytes(&l, &p.delim) {
                if k == p.state_key.as_bytes() {
                    state = bytes_to_lossy_str(&v);
                } else if k == p.count_key.as_bytes() {
                    if let Some(n) = parse_i64_bytes(&v) {
                        count = n;
                    }
                }
            }
        }
    }
    let cmd_name = x.argv.get(1).map(|s| s.as_str()).unwrap_or("");
    let Some((_, cmd)) = p.cmds.iter().find(|(n, _)| n == cmd_name) else {
        if let Some(ref e) = p.bad_cmd_err { return e.make(cmd_name.as_bytes(), files); }
        return Output { exit_code: 2, stdout: Vec::new(), stderr: b"bad cmd\n".to_vec(), files };
    };
    match cmd {
        FsmCmd::Status(sep) => {
            let mut out = state.into_bytes();
            out.extend_from_slice(sep);
            out.extend_from_slice(count.to_string().as_bytes());
            out.push(b'\n');
            Output { exit_code: 0, stdout: out, stderr: Vec::new(), files }
        }
        FsmCmd::Transition(allowed, next_st, delta, reset_c, rej_err) => {
            if !allowed.is_empty() && !allowed.iter().any(|s| s == &state) {
                if let Some(ref e) = rej_err { return e.make(state.as_bytes(), files); }
                return Output { exit_code: 1, stdout: Vec::new(), stderr: b"invalid transition\n".to_vec(), files };
            }
            let ns = next_st.clone().unwrap_or(state);
            let nc = match reset_c {
                Some(v) => *v,
                None => count + *delta,
            };
            let mut buf = p.state_key.as_bytes().to_vec();
            buf.extend_from_slice(&p.delim);
            buf.extend_from_slice(ns.as_bytes());
            buf.push(b'\n');
            buf.extend_from_slice(p.count_key.as_bytes());
            buf.extend_from_slice(&p.delim);
            buf.extend_from_slice(nc.to_string().as_bytes());
            buf.push(b'\n');
            files.insert(p.path_default.clone(), buf);
            Output { exit_code: 0, stdout: Vec::new(), stderr: Vec::new(), files }
        }
    }
}

fn eval_prog(prog: &Prog, x: &Input) -> Output {
    match prog {
        Prog::Codec(p) => eval_codec(p, x),
        Prog::LinePipe(p) => eval_line_pipe(p, x),
        Prog::IntStream(p) => eval_int_stream(p, x),
        Prog::ArgvMath(p) => eval_argv_math(p, x),
        Prog::StateKv(p) => eval_state_kv(p, x),
        Prog::StateSeq(p) => eval_state_seq(p, x),
        Prog::StateVault(p) => eval_state_vault(p, x),
        Prog::StateFsm(p) => eval_state_fsm(p, x),
        Prog::Fallback(p) => {
            for (k, v) in &p.table {
                if k == x {
                    return v.clone();
                }
            }
            if p.echo_stdin {
                Output {
                    exit_code: 0,
                    stdout: x.stdin.clone(),
                    stderr: Vec::new(),
                    files: x.files.clone(),
                }
            } else {
                let mut o = p.default_out.clone();
                o.files = x.files.clone();
                o
            }
        }
    }
}

fn count_exact_matches(prog: &Prog, obs: &[(Input, Output)]) -> usize {
    let mut hits = 0usize;
    for (inp, out) in obs {
        if eval_prog(prog, inp) == *out {
            hits += 1;
        }
    }
    hits
}

fn prog_family(prog: &Prog) -> u8 {
    match prog {
        Prog::Codec(_) => 0,
        Prog::LinePipe(p) => {
            if p.rec_mode == 2 {
                3
            } else if p.rec_mode == 1 {
                2
            } else {
                1
            }
        }
        Prog::IntStream(_) => 4,
        Prog::ArgvMath(_) => 5,
        Prog::StateKv(_) => 6,
        Prog::StateSeq(_) => 7,
        Prog::StateVault(_) => 8,
        Prog::StateFsm(_) => 9,
        Prog::Fallback(_) => 1,
    }
}

fn prog_op_mask(prog: &Prog) -> u32 {
    let mut m = 0u32;
    let mut set = |b: usize| {
        if b < 32 {
            m |= 1u32 << b;
        }
    };
    match prog {
        Prog::LinePipe(p) => {
            if p.trim_lines { set(0); }
            if p.drop_empty { set(1); }
            if p.base_case == 1 || p.lower_flag.is_some() { set(2); }
            if p.base_case == 2 || p.upper_flag.is_some() { set(3); }
            if p.sort_mode > 0 { set(4); }
            if p.uniq_mode > 0 { set(5); }
            if p.rev_mode > 0 { set(6); }
            if p.num_mode > 0 { set(7); }
            if p.count_mode > 0 { set(8); }
            if p.substr_flag.is_some() || p.substr_default.is_some() { set(9); }
            if p.prefix_flag.is_some() { set(10); }
            if p.num_filt_col.is_some() { set(11); }
            if !p.proj_cols.is_empty() || p.col_flag.is_some() { set(12); }
            if p.rec_mode == 2 {
                set(13);
                if p.group_agg_flags.iter().any(|(_, a)| *a == 1) { set(14); }
                if p.group_agg_flags.iter().any(|(_, a)| *a == 2) { set(15); }
            }
            if p.head_flag.is_some() || p.tail_flag.is_some() { set(16); }
            if p.source_file_pos { set(17); }
            if p.out_file_flag.is_some() { set(18); }
        }
        Prog::IntStream(p) => {
            if p.source_file_pos { set(17); }
            if p.base_op <= 7 { set(19); } else { set(20); }
        }
        Prog::ArgvMath(p) => {
            if p.kind == 0 || p.kind == 2 { set(21); }
            if p.kind == 1 || p.kind == 3 { set(22); }
        }
        Prog::Codec(p) => {
            if p.source_file_pos { set(17); }
            if p.out_file_flag.is_some() { set(18); }
            match p.kind {
                CodecKind::XorHex(..) | CodecKind::RawXor(..) => set(23),
                CodecKind::AddModHex(..) | CodecKind::RawAddMod(..) => set(24),
                CodecKind::Caesar(..) => set(25),
                CodecKind::Rle(..) => set(26),
                CodecKind::Checksum(..) => set(27),
                _ => {}
            }
        }
        Prog::StateKv(p) => {
            if p.val_is_int { set(28); }
        }
        Prog::StateSeq(p) => {
            if p.cmds.iter().any(|(_, c)| matches!(c, SeqCmd::PopFront(_) | SeqCmd::PeekFront(_))) {
                set(29);
            }
            if p.cmds.iter().any(|(_, c)| matches!(c, SeqCmd::PopBack(_) | SeqCmd::BinOpBack(_, _))) {
                set(30);
            }
        }
        Prog::StateVault(_) => { set(31); }
        Prog::StateFsm(_) => { set(28); set(31); }
        Prog::Fallback(_) => {}
    }
    m
}

fn prog_flag_labels(prog: &Prog) -> Vec<(String, u8)> {
    let mut out = Vec::new();
    match prog {
        Prog::LinePipe(p) => {
            if let Some(ref f) = p.sort_flag { out.push((f.clone(), 0)); }
            if let Some(ref f) = p.uniq_flag { out.push((f.clone(), 1)); }
            if let Some(ref f) = p.rev_flag { out.push((f.clone(), 2)); }
            if let Some(ref f) = p.num_flag { out.push((f.clone(), 3)); }
            if let Some(ref f) = p.count_flag { out.push((f.clone(), 4)); }
            if let Some(ref f) = p.upper_flag { out.push((f.clone(), 5)); }
            if let Some(ref f) = p.lower_flag { out.push((f.clone(), 6)); }
            if let Some(ref f) = p.invert_flag { out.push((f.clone(), 7)); }
            for (f, agg) in &p.group_agg_flags {
                let r = match *agg { 1 => 10, 2 => 11, _ => 12 };
                out.push((f.clone(), r));
            }
            if let Some(ref f) = p.in_delim_flag { out.push((f.clone(), 17)); }
            if let Some(ref f) = p.col_flag { out.push((f.clone(), 18)); }
            if let Some(ref f) = p.num_filt_flag { out.push((f.clone(), 19)); }
            if let Some(ref f) = p.substr_flag { out.push((f.clone(), 20)); }
            if let Some(ref f) = p.prefix_flag { out.push((f.clone(), 21)); }
            if let Some(ref f) = p.head_flag { out.push((f.clone(), 23)); }
            if let Some(ref f) = p.tail_flag { out.push((f.clone(), 24)); }
            if let Some(ref f) = p.out_file_flag { out.push((f.clone(), 25)); }
        }
        Prog::Codec(p) => {
            if let Some(ref f) = p.rev_flag { out.push((f.clone(), 2)); }
            if let Some(ref f) = p.decode_flag { out.push((f.clone(), 8)); }
            if let Some(ref f) = p.shift_flag { out.push((f.clone(), 22)); }
            if let Some(ref f) = p.out_file_flag { out.push((f.clone(), 25)); }
        }
        Prog::IntStream(p) => {
            if let Some(ref f) = p.rev_flag { out.push((f.clone(), 2)); }
            if let Some(ref f) = p.hex_flag { out.push((f.clone(), 9)); }
            for (f, op) in &p.flag_ops {
                let r = match *op {
                    1 => 12,
                    2 => 11,
                    3 => 13,
                    4 => 10,
                    5 => 14,
                    7 => 15,
                    _ => 10,
                };
                out.push((f.clone(), r));
            }
        }
        Prog::ArgvMath(p) => {
            if let Some(ref f) = p.alt_flag { out.push((f.clone(), 16)); }
        }
        Prog::StateKv(p) => {
            if let Some(ref f) = p.path_flag { out.push((f.clone(), 26)); }
            if p.subcmd_dispatch {
                for (name, c) in &p.cmds {
                    let r = match c {
                        KvCmd::InitEmpty => 27,
                        KvCmd::Put(_) => 28,
                        KvCmd::Get(..) => 29,
                        KvCmd::Del(..) => 30,
                        KvCmd::ListPairs(_) => 31,
                        KvCmd::ListKeys => 32,
                        KvCmd::Count => 33,
                        KvCmd::AddInt(..) => 34,
                        KvCmd::SubInt(..) => 35,
                        KvCmd::SumVals => 36,
                    };
                    out.push((name.clone(), r));
                }
            }
        }
        Prog::StateSeq(p) => {
            if let Some(ref f) = p.path_flag { out.push((f.clone(), 26)); }
            if p.subcmd_dispatch {
                for (name, c) in &p.cmds {
                    let r = match c {
                        SeqCmd::Clear => 27,
                        SeqCmd::PushBack(..) | SeqCmd::PushPair(..) => 37,
                        SeqCmd::PopBack(_) | SeqCmd::PopFront(_) | SeqCmd::PruneByKey(_) => 38,
                        SeqCmd::PeekBack(_) | SeqCmd::PeekFront(_) => 39,
                        SeqCmd::Dump => 31,
                        SeqCmd::Len => 33,
                        SeqCmd::FilterSumByKey(_) => 36,
                        SeqCmd::DupBack(_) | SeqCmd::BinOpBack(..) => 34,
                    };
                    out.push((name.clone(), r));
                }
            }
        }
        Prog::StateVault(p) => {
            if p.subcmd_dispatch {
                for (name, c) in &p.cmds {
                    let r = match c {
                        VaultCmd::WriteStdin => 28,
                        VaultCmd::Read(_) | VaultCmd::Exists(..) => 29,
                        VaultCmd::Remove(_) => 30,
                        VaultCmd::ListKeys => 32,
                    };
                    out.push((name.clone(), r));
                }
            }
        }
        Prog::StateFsm(p) => {
            for (name, c) in &p.cmds {
                let r = match c {
                    FsmCmd::Status(_) => 29,
                    FsmCmd::Transition(_, _, _, Some(_), _) => 27,
                    _ => 34,
                };
                out.push((name.clone(), r));
            }
        }
        Prog::Fallback(_) => {}
    }
    out
}

fn prog_mdl(prog: &Prog) -> f32 {
    match prog {
        Prog::Codec(p) => {
            let mut c = 2.5f32;
            match &p.kind {
                CodecKind::Identity => c = 1.0,
                CodecKind::ToUpper | CodecKind::ToLower | CodecKind::ReverseBytes => c = 1.5,
                CodecKind::XorHex(k, ..) | CodecKind::RawXor(k) => c += 0.5 * (k.len() as f32),
                CodecKind::Checksum(..) => c += 2.0,
                _ => c += 1.0,
            }
            if p.source_file_pos { c += 0.5; }
            if p.decode_flag.is_some() { c += 0.5; }
            if p.rev_flag.is_some() { c += 0.5; }
            if p.shift_flag.is_some() { c += 0.5; }
            c
        }
        Prog::LinePipe(p) => {
            let mut c = 2.0f32;
            if p.trim_lines { c += 0.3; }
            if p.drop_empty { c += 0.3; }
            if p.base_case > 0 { c += 0.4; }
            if p.rec_mode > 0 { c += 1.5; }
            if p.sort_mode > 0 { c += 0.5; }
            if p.uniq_mode > 0 { c += 0.5; }
            if p.rev_mode > 0 { c += 0.4; }
            if p.num_mode > 0 { c += 0.5; }
            if p.count_mode > 0 { c += 0.4; }
            if p.source_file_pos { c += 0.4; }
            if p.out_file_flag.is_some() { c += 0.4; }
            c += 0.3 * (p.group_agg_flags.len() as f32);
            c
        }
        Prog::IntStream(p) => 2.5 + 0.4 * (p.flag_ops.len() as f32),
        Prog::ArgvMath(p) => match p.kind {
            0 => 2.5,
            3 => 3.0,
            2 => 3.5,
            1 => 4.5,
            _ => 5.0,
        },
        Prog::StateKv(p) => 3.5 + 0.4 * (p.cmds.len() as f32),
        Prog::StateSeq(p) => 3.5 + 0.4 * (p.cmds.len() as f32),
        Prog::StateVault(p) => 3.5 + 0.4 * (p.cmds.len() as f32),
        Prog::StateFsm(p) => 4.5 + 0.4 * (p.cmds.len() as f32),
        Prog::Fallback(p) => 20.0 + 2.0 * (p.table.len() as f32),
    }
}

fn write_prog(prog: &Prog, w: &mut BinWriter) {
    match prog {
        Prog::Codec(p) => {
            w.u8(0);
            w.bool(p.source_file_pos);
            ErrSpec::write_opt(&p.missing_file_err, w);
            write_opt_str(&p.out_file_flag, w);
            write_opt_str(&p.decode_flag, w);
            write_opt_str(&p.rev_flag, w);
            write_opt_str(&p.shift_flag, w);
            match &p.kind {
                CodecKind::Identity => w.u8(0),
                CodecKind::ToUpper => w.u8(1),
                CodecKind::ToLower => w.u8(2),
                CodecKind::ReverseBytes => w.u8(3),
                CodecKind::XorHex(k, u, nl, e) => {
                    w.u8(4); w.bytes(k); w.bool(*u); w.bool(*nl); ErrSpec::write_opt(e, w);
                }
                CodecKind::AddModHex(k, u, nl, e) => {
                    w.u8(5); w.u8(*k); w.bool(*u); w.bool(*nl); ErrSpec::write_opt(e, w);
                }
                CodecKind::Caesar(s) => { w.u8(6); w.i64(*s); }
                CodecKind::Rle(e) => { w.u8(7); ErrSpec::write_opt(e, w); }
                CodecKind::Checksum(m, s0, s1, t) => {
                    w.u8(8); w.u64(*m); w.u8(*s0); w.u8(*s1); t.write(w);
                }
                CodecKind::RawXor(k) => { w.u8(9); w.bytes(k); }
                CodecKind::RawAddMod(k) => { w.u8(10); w.u8(*k); }
            }
        }
        Prog::LinePipe(p) => {
            w.u8(1);
            w.bool(p.allow_combined_short);
            ErrSpec::write_opt(&p.unknown_flag_err, w);
            w.bool(p.source_file_pos);
            ErrSpec::write_opt(&p.missing_file_err, w);
            write_opt_str(&p.out_file_flag, w);
            w.bool(p.trim_lines);
            w.bool(p.drop_empty);
            w.u8(p.base_case);
            write_opt_str(&p.lower_flag, w);
            write_opt_str(&p.upper_flag, w);
            w.u8(p.rec_mode);
            w.bytes(&p.in_delim);
            write_opt_str(&p.in_delim_flag, w);
            w.bool(p.trim_cols);
            w.bytes(&p.out_delim);
            w.u32(p.proj_cols.len() as u32);
            for &c in &p.proj_cols { w.u32(c as u32); }
            write_opt_str(&p.col_flag, w);
            write_opt_bytes(&p.substr_default, w);
            write_opt_str(&p.substr_flag, w);
            write_opt_str(&p.invert_flag, w);
            write_opt_usize(&p.prefix_col, w);
            write_opt_str(&p.prefix_flag, w);
            write_opt_usize(&p.num_filt_col, w);
            write_opt_i64(&p.num_filt_default, w);
            write_opt_str(&p.num_filt_flag, w);
            w.u32(p.group_key_col as u32);
            w.u32(p.group_val_col as u32);
            w.u8(p.group_default_agg);
            w.u32(p.group_agg_flags.len() as u32);
            for (s, a) in &p.group_agg_flags { w.str(s); w.u8(*a); }
            w.u8(p.sort_mode);
            write_opt_str(&p.sort_flag, w);
            w.u32(p.sort_key_col as u32);
            w.u8(p.uniq_mode);
            write_opt_str(&p.uniq_flag, w);
            w.u8(p.rev_mode);
            write_opt_str(&p.rev_flag, w);
            write_opt_usize(&p.head_default, w);
            write_opt_str(&p.head_flag, w);
            write_opt_usize(&p.tail_default, w);
            write_opt_str(&p.tail_flag, w);
            w.u8(p.num_mode);
            write_opt_str(&p.num_flag, w);
            w.bytes(&p.num_sep);
            w.u8(p.count_mode);
            write_opt_str(&p.count_flag, w);
        }
        Prog::IntStream(p) => {
            w.u8(2);
            w.bool(p.source_file_pos);
            ErrSpec::write_opt(&p.missing_file_err, w);
            w.u8(p.base_op);
            w.u32(p.flag_ops.len() as u32);
            for (s, op) in &p.flag_ops { w.str(s); w.u8(*op); }
            write_opt_str(&p.rev_flag, w);
            write_opt_str(&p.hex_flag, w);
            w.i64(p.map_a);
            w.i64(p.map_b);
            ErrSpec::write_opt(&p.empty_err, w);
            w.u32(p.empty_err_ops as u32);
        }
        Prog::ArgvMath(p) => {
            w.u8(3);
            w.u32(p.expected_arity as u32);
            ErrSpec::write_opt(&p.arity_err, w);
            ErrSpec::write_opt(&p.parse_err, w);
            w.u8(p.kind);
            for &c in &p.coeffs { w.i64(c); }
            w.i64(p.modulus);
            write_opt_str(&p.alt_flag, w);
            ErrSpec::write_opt(&p.guard_err, w);
        }
        Prog::StateKv(p) => {
            w.u8(4);
            w.str(&p.path_default);
            write_opt_str(&p.path_flag, w);
            w.bytes(&p.delim);
            w.bool(p.sorted);
            w.bool(p.val_is_int);
            w.bool(p.subcmd_dispatch);
            w.u32(p.cmds.len() as u32);
            for (n, c) in &p.cmds {
                w.str(n);
                match c {
                    KvCmd::InitEmpty => w.u8(0),
                    KvCmd::Put(a) => { w.u8(1); ErrSpec::write_opt(a, w); }
                    KvCmd::Get(a, b, c2) => { w.u8(2); ErrSpec::write_opt(a, w); w.bool(*b); ErrSpec::write_opt(c2, w); }
                    KvCmd::Del(a, b) => { w.u8(3); ErrSpec::write_opt(a, w); ErrSpec::write_opt(b, w); }
                    KvCmd::ListPairs(d) => { w.u8(4); w.bytes(d); }
                    KvCmd::ListKeys => w.u8(5),
                    KvCmd::Count => w.u8(6),
                    KvCmd::SumVals => w.u8(7),
                    KvCmd::AddInt(a, b, c2, d) => { w.u8(8); w.bool(*a); w.bool(*b); ErrSpec::write_opt(c2, w); ErrSpec::write_opt(d, w); }
                    KvCmd::SubInt(a, b, c2, d, e, f) => {
                        w.u8(9); w.bool(*a); w.bool(*b); w.bool(*c2);
                        ErrSpec::write_opt(d, w); ErrSpec::write_opt(e, w); ErrSpec::write_opt(f, w);
                    }
                }
            }
            ErrSpec::write_opt(&p.bad_cmd_err, w);
        }
        Prog::StateSeq(p) => {
            w.u8(5);
            w.str(&p.path_default);
            write_opt_str(&p.path_flag, w);
            w.bool(p.subcmd_dispatch);
            w.u32(p.cmds.len() as u32);
            for (n, c) in &p.cmds {
                w.str(n);
                match c {
                    SeqCmd::PushBack(a, b) => { w.u8(0); w.bool(*a); ErrSpec::write_opt(b, w); }
                    SeqCmd::PushPair(a, b, c2) => { w.u8(1); w.bytes(a); w.bool(*b); ErrSpec::write_opt(c2, w); }
                    SeqCmd::PopBack(a) => { w.u8(2); ErrSpec::write_opt(a, w); }
                    SeqCmd::PopFront(a) => { w.u8(3); ErrSpec::write_opt(a, w); }
                    SeqCmd::PeekBack(a) => { w.u8(4); ErrSpec::write_opt(a, w); }
                    SeqCmd::PeekFront(a) => { w.u8(5); ErrSpec::write_opt(a, w); }
                    SeqCmd::DupBack(a) => { w.u8(6); ErrSpec::write_opt(a, w); }
                    SeqCmd::BinOpBack(a, b) => { w.u8(7); w.u8(*a); ErrSpec::write_opt(b, w); }
                    SeqCmd::Dump => w.u8(8),
                    SeqCmd::Len => w.u8(9),
                    SeqCmd::Clear => w.u8(10),
                    SeqCmd::FilterSumByKey(d) => { w.u8(11); w.bytes(d); }
                    SeqCmd::PruneByKey(d) => { w.u8(12); w.bytes(d); }
                }
            }
            ErrSpec::write_opt(&p.bad_cmd_err, w);
        }
        Prog::StateVault(p) => {
            w.u8(6);
            w.str(&p.prefix);
            w.str(&p.suffix);
            w.bool(p.subcmd_dispatch);
            w.u32(p.cmds.len() as u32);
            for (n, c) in &p.cmds {
                w.str(n);
                match c {
                    VaultCmd::WriteStdin => w.u8(0),
                    VaultCmd::Read(e) => { w.u8(1); ErrSpec::write_opt(e, w); }
                    VaultCmd::Remove(e) => { w.u8(2); ErrSpec::write_opt(e, w); }
                    VaultCmd::ListKeys => w.u8(3),
                    VaultCmd::Exists(y, no) => { w.u8(4); w.bytes(y); w.bytes(no); }
                }
            }
            ErrSpec::write_opt(&p.bad_cmd_err, w);
        }
        Prog::StateFsm(p) => {
            w.u8(7);
            w.str(&p.path_default);
            w.str(&p.state_key);
            w.str(&p.count_key);
            w.bytes(&p.delim);
            w.str(&p.init_state);
            w.i64(p.init_count);
            w.u32(p.cmds.len() as u32);
            for (n, c) in &p.cmds {
                w.str(n);
                match c {
                    FsmCmd::Status(sep) => { w.u8(0); w.bytes(sep); }
                    FsmCmd::Transition(al, ns, d, rc, re) => {
                        w.u8(1);
                        w.u32(al.len() as u32);
                        for s in al { w.str(s); }
                        write_opt_str(ns, w);
                        w.i64(*d);
                        write_opt_i64(rc, w);
                        ErrSpec::write_opt(re, w);
                    }
                }
            }
            ErrSpec::write_opt(&p.bad_cmd_err, w);
        }
        Prog::Fallback(p) => {
            w.u8(8);
            w.bool(p.echo_stdin);
            w.i32(p.default_out.exit_code);
            w.bytes(&p.default_out.stdout);
            w.bytes(&p.default_out.stderr);
        }
    }
}

fn read_prog(r: &mut BinReader) -> Option<Prog> {
    match r.u8()? {
        0 => {
            let source_file_pos = r.bool()?;
            let missing_file_err = ErrSpec::read_opt(r)?;
            let out_file_flag = read_opt_str(r)?;
            let decode_flag = read_opt_str(r)?;
            let rev_flag = read_opt_str(r)?;
            let shift_flag = read_opt_str(r)?;
            let kind = match r.u8()? {
                0 => CodecKind::Identity,
                1 => CodecKind::ToUpper,
                2 => CodecKind::ToLower,
                3 => CodecKind::ReverseBytes,
                4 => CodecKind::XorHex(r.bytes()?, r.bool()?, r.bool()?, ErrSpec::read_opt(r)?),
                5 => CodecKind::AddModHex(r.u8()?, r.bool()?, r.bool()?, ErrSpec::read_opt(r)?),
                6 => CodecKind::Caesar(r.i64()?),
                7 => CodecKind::Rle(ErrSpec::read_opt(r)?),
                8 => CodecKind::Checksum(r.u64()?, r.u8()?, r.u8()?, Template::read(r)?),
                9 => CodecKind::RawXor(r.bytes()?),
                10 => CodecKind::RawAddMod(r.u8()?),
                _ => return None,
            };
            Some(Prog::Codec(CodecProg {
                source_file_pos,
                missing_file_err,
                out_file_flag,
                decode_flag,
                rev_flag,
                shift_flag,
                kind,
            }))
        }
        1 => {
            let allow_combined_short = r.bool()?;
            let unknown_flag_err = ErrSpec::read_opt(r)?;
            let source_file_pos = r.bool()?;
            let missing_file_err = ErrSpec::read_opt(r)?;
            let out_file_flag = read_opt_str(r)?;
            let trim_lines = r.bool()?;
            let drop_empty = r.bool()?;
            let base_case = r.u8()?;
            let lower_flag = read_opt_str(r)?;
            let upper_flag = read_opt_str(r)?;
            let rec_mode = r.u8()?;
            let in_delim = r.bytes()?;
            let in_delim_flag = read_opt_str(r)?;
            let trim_cols = r.bool()?;
            let out_delim = r.bytes()?;
            let np = r.u32()? as usize;
            if np > 64 { return None; }
            let mut proj_cols = Vec::with_capacity(np);
            for _ in 0..np { proj_cols.push(r.u32()? as usize); }
            let col_flag = read_opt_str(r)?;
            let substr_default = read_opt_bytes(r)?;
            let substr_flag = read_opt_str(r)?;
            let invert_flag = read_opt_str(r)?;
            let prefix_col = read_opt_usize(r)?;
            let prefix_flag = read_opt_str(r)?;
            let num_filt_col = read_opt_usize(r)?;
            let num_filt_default = read_opt_i64(r)?;
            let num_filt_flag = read_opt_str(r)?;
            let group_key_col = r.u32()? as usize;
            let group_val_col = r.u32()? as usize;
            let group_default_agg = r.u8()?;
            let nga = r.u32()? as usize;
            if nga > 32 { return None; }
            let mut group_agg_flags = Vec::with_capacity(nga);
            for _ in 0..nga { group_agg_flags.push((r.str()?, r.u8()?)); }
            let sort_mode = r.u8()?;
            let sort_flag = read_opt_str(r)?;
            let sort_key_col = r.u32()? as usize;
            let uniq_mode = r.u8()?;
            let uniq_flag = read_opt_str(r)?;
            let rev_mode = r.u8()?;
            let rev_flag = read_opt_str(r)?;
            let head_default = read_opt_usize(r)?;
            let head_flag = read_opt_str(r)?;
            let tail_default = read_opt_usize(r)?;
            let tail_flag = read_opt_str(r)?;
            let num_mode = r.u8()?;
            let num_flag = read_opt_str(r)?;
            let num_sep = r.bytes()?;
            let count_mode = r.u8()?;
            let count_flag = read_opt_str(r)?;
            Some(Prog::LinePipe(LinePipeProg {
                allow_combined_short, unknown_flag_err, source_file_pos, missing_file_err, out_file_flag,
                trim_lines, drop_empty, base_case, lower_flag, upper_flag, rec_mode, in_delim, in_delim_flag,
                trim_cols, out_delim, proj_cols, col_flag, substr_default, substr_flag, invert_flag,
                prefix_col, prefix_flag, num_filt_col, num_filt_default, num_filt_flag,
                group_key_col, group_val_col, group_default_agg, group_agg_flags,
                sort_mode, sort_flag, sort_key_col, uniq_mode, uniq_flag, rev_mode, rev_flag,
                head_default, head_flag, tail_default, tail_flag, num_mode, num_flag, num_sep,
                count_mode, count_flag,
            }))
        }
        2 => {
            let source_file_pos = r.bool()?;
            let missing_file_err = ErrSpec::read_opt(r)?;
            let base_op = r.u8()?;
            let nf = r.u32()? as usize;
            if nf > 32 { return None; }
            let mut flag_ops = Vec::with_capacity(nf);
            for _ in 0..nf { flag_ops.push((r.str()?, r.u8()?)); }
            let rev_flag = read_opt_str(r)?;
            let hex_flag = read_opt_str(r)?;
            let map_a = r.i64()?;
            let map_b = r.i64()?;
            let empty_err = ErrSpec::read_opt(r)?;
            let empty_err_ops = r.u32()? as u16;
            Some(Prog::IntStream(IntStreamProg {
                source_file_pos, missing_file_err, base_op, flag_ops, rev_flag, hex_flag,
                map_a, map_b, empty_err, empty_err_ops,
            }))
        }
        3 => {
            let expected_arity = r.u32()? as usize;
            let arity_err = ErrSpec::read_opt(r)?;
            let parse_err = ErrSpec::read_opt(r)?;
            let kind = r.u8()?;
            let mut coeffs = [0i64; 6];
            for i in 0..6 { coeffs[i] = r.i64()?; }
            let modulus = r.i64()?;
            let alt_flag = read_opt_str(r)?;
            let guard_err = ErrSpec::read_opt(r)?;
            Some(Prog::ArgvMath(ArgvMathProg {
                expected_arity, arity_err, parse_err, kind, coeffs, modulus, alt_flag, guard_err,
            }))
        }
        4 => {
            let path_default = r.str()?;
            let path_flag = read_opt_str(r)?;
            let delim = r.bytes()?;
            let sorted = r.bool()?;
            let val_is_int = r.bool()?;
            let subcmd_dispatch = r.bool()?;
            let nc = r.u32()? as usize;
            if nc > 64 { return None; }
            let mut cmds = Vec::with_capacity(nc);
            for _ in 0..nc {
                let n = r.str()?;
                let c = match r.u8()? {
                    0 => KvCmd::InitEmpty,
                    1 => KvCmd::Put(ErrSpec::read_opt(r)?),
                    2 => KvCmd::Get(ErrSpec::read_opt(r)?, r.bool()?, ErrSpec::read_opt(r)?),
                    3 => KvCmd::Del(ErrSpec::read_opt(r)?, ErrSpec::read_opt(r)?),
                    4 => KvCmd::ListPairs(r.bytes()?),
                    5 => KvCmd::ListKeys,
                    6 => KvCmd::Count,
                    7 => KvCmd::SumVals,
                    8 => KvCmd::AddInt(r.bool()?, r.bool()?, ErrSpec::read_opt(r)?, ErrSpec::read_opt(r)?),
                    9 => KvCmd::SubInt(r.bool()?, r.bool()?, r.bool()?, ErrSpec::read_opt(r)?, ErrSpec::read_opt(r)?, ErrSpec::read_opt(r)?),
                    _ => return None,
                };
                cmds.push((n, c));
            }
            let bad_cmd_err = ErrSpec::read_opt(r)?;
            Some(Prog::StateKv(StateKvProg {
                path_default, path_flag, delim, sorted, val_is_int, subcmd_dispatch, cmds, bad_cmd_err,
            }))
        }
        5 => {
            let path_default = r.str()?;
            let path_flag = read_opt_str(r)?;
            let subcmd_dispatch = r.bool()?;
            let nc = r.u32()? as usize;
            if nc > 64 { return None; }
            let mut cmds = Vec::with_capacity(nc);
            for _ in 0..nc {
                let n = r.str()?;
                let c = match r.u8()? {
                    0 => SeqCmd::PushBack(r.bool()?, ErrSpec::read_opt(r)?),
                    1 => SeqCmd::PushPair(r.bytes()?, r.bool()?, ErrSpec::read_opt(r)?),
                    2 => SeqCmd::PopBack(ErrSpec::read_opt(r)?),
                    3 => SeqCmd::PopFront(ErrSpec::read_opt(r)?),
                    4 => SeqCmd::PeekBack(ErrSpec::read_opt(r)?),
                    5 => SeqCmd::PeekFront(ErrSpec::read_opt(r)?),
                    6 => SeqCmd::DupBack(ErrSpec::read_opt(r)?),
                    7 => SeqCmd::BinOpBack(r.u8()?, ErrSpec::read_opt(r)?),
                    8 => SeqCmd::Dump,
                    9 => SeqCmd::Len,
                    10 => SeqCmd::Clear,
                    11 => SeqCmd::FilterSumByKey(r.bytes()?),
                    12 => SeqCmd::PruneByKey(r.bytes()?),
                    _ => return None,
                };
                cmds.push((n, c));
            }
            let bad_cmd_err = ErrSpec::read_opt(r)?;
            Some(Prog::StateSeq(StateSeqProg {
                path_default, path_flag, subcmd_dispatch, cmds, bad_cmd_err,
            }))
        }
        6 => {
            let prefix = r.str()?;
            let suffix = r.str()?;
            let subcmd_dispatch = r.bool()?;
            let nc = r.u32()? as usize;
            if nc > 64 { return None; }
            let mut cmds = Vec::with_capacity(nc);
            for _ in 0..nc {
                let n = r.str()?;
                let c = match r.u8()? {
                    0 => VaultCmd::WriteStdin,
                    1 => VaultCmd::Read(ErrSpec::read_opt(r)?),
                    2 => VaultCmd::Remove(ErrSpec::read_opt(r)?),
                    3 => VaultCmd::ListKeys,
                    4 => VaultCmd::Exists(r.bytes()?, r.bytes()?),
                    _ => return None,
                };
                cmds.push((n, c));
            }
            let bad_cmd_err = ErrSpec::read_opt(r)?;
            Some(Prog::StateVault(StateVaultProg {
                prefix, suffix, subcmd_dispatch, cmds, bad_cmd_err,
            }))
        }
        7 => {
            let path_default = r.str()?;
            let state_key = r.str()?;
            let count_key = r.str()?;
            let delim = r.bytes()?;
            let init_state = r.str()?;
            let init_count = r.i64()?;
            let nc = r.u32()? as usize;
            if nc > 64 { return None; }
            let mut cmds = Vec::with_capacity(nc);
            for _ in 0..nc {
                let n = r.str()?;
                let c = match r.u8()? {
                    0 => FsmCmd::Status(r.bytes()?),
                    1 => {
                        let na = r.u32()? as usize;
                        if na > 32 { return None; }
                        let mut al = Vec::with_capacity(na);
                        for _ in 0..na { al.push(r.str()?); }
                        let ns = read_opt_str(r)?;
                        let d = r.i64()?;
                        let rc = read_opt_i64(r)?;
                        let re = ErrSpec::read_opt(r)?;
                        FsmCmd::Transition(al, ns, d, rc, re)
                    }
                    _ => return None,
                };
                cmds.push((n, c));
            }
            let bad_cmd_err = ErrSpec::read_opt(r)?;
            Some(Prog::StateFsm(StateFsmProg {
                path_default, state_key, count_key, delim, init_state, init_count, cmds, bad_cmd_err,
            }))
        }
        8 => {
            let echo_stdin = r.bool()?;
            let exit_code = r.i32()?;
            let stdout = r.bytes()?;
            let stderr = r.bytes()?;
            Some(Prog::Fallback(FallbackProg {
                echo_stdin,
                default_out: Output { exit_code, stdout, stderr, files: Files::new() },
                table: Vec::new(),
            }))
        }
        _ => None,
    }
}

// =========================================================================
// SECTION 5A: ANALYTIC SOLVERS (TEMPLATES, CODEC, ARGVMATH, INTSTREAM)
// =========================================================================

fn induce_err_template(samples: &[(Vec<u8>, i32, Vec<u8>)]) -> Option<ErrSpec> {
    // samples: (offending_arg_bytes, exit_code, stderr_bytes)
    if samples.is_empty() {
        return None;
    }
    let code = samples[0].1;
    let first_err = &samples[0].2;
    // Check if arg appears inside stderr across all samples consistently
    if !samples[0].0.is_empty() {
        let mut prefix_opt: Option<Vec<u8>> = None;
        let mut suffix_opt: Option<Vec<u8>> = None;
        let mut all_match = true;
        for (arg, _, err) in samples {
            if arg.is_empty() {
                all_match = false;
                break;
            }
            let mut found = None;
            if err.len() >= arg.len() {
                for i in 0..=(err.len() - arg.len()) {
                    if &err[i..i + arg.len()] == arg.as_slice() {
                        found = Some((err[..i].to_vec(), err[i + arg.len()..].to_vec()));
                        break;
                    }
                }
            }
            match found {
                Some((p, s)) => {
                    if let Some(ref p0) = prefix_opt {
                        if *p0 != p || suffix_opt.as_ref() != Some(&s) {
                            all_match = false;
                            break;
                        }
                    } else {
                        prefix_opt = Some(p);
                        suffix_opt = Some(s);
                    }
                }
                None => {
                    all_match = false;
                    break;
                }
            }
        }
        if all_match {
            if let (Some(p), Some(s)) = (prefix_opt, suffix_opt) {
                return Some(ErrSpec {
                    code,
                    tpl: Template::ArgWrap(p, s),
                });
            }
        }
    }
    Some(ErrSpec {
        code,
        tpl: Template::Lit(first_err.clone()),
    })
}

fn discover_cli_vocab(examples: &[Input], obs: &[(Input, Output)]) -> (Vec<String>, Vec<String>, Vec<String>) {
    // Returns (bool_flags, val_flags, subcommands)
    let mut flag_followed_val: BTreeMap<String, (usize, usize)> = BTreeMap::new(); // (yes, no)
    let mut subcmd_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut total_inputs = 0usize;

    let mut inspect = |inp: &Input| {
        total_inputs += 1;
        let mut i = 1usize;
        let mut first_pos_seen = false;
        while i < inp.argv.len() {
            let a = &inp.argv[i];
            if looks_like_flag(a) {
                if let Some(eq) = a.find('=') {
                    let k = a[..eq].to_string();
                    let e = flag_followed_val.entry(k).or_insert((0, 0));
                    e.0 += 2;
                    i += 1;
                    continue;
                }
                if a.starts_with('-') && !a.starts_with("--") && a.len() > 2 {
                    for b in a.bytes().skip(1) {
                        let k = format!("-{}", b as char);
                        let e = flag_followed_val.entry(k).or_insert((0, 0));
                        e.1 += 1;
                    }
                    i += 1;
                    continue;
                }
                let next_is_val = if i + 1 < inp.argv.len() {
                    let nxt = &inp.argv[i + 1];
                    if looks_like_flag(nxt) {
                        false
                    } else if inp.files.contains_key(nxt) {
                        // File arg followed by more args (e.g. -f store.kv put k v) is a value flag!
                        i + 2 < inp.argv.len()
                    } else if parse_i64_str(nxt).is_some() {
                        true
                    } else if nxt.len() == 1 && !nxt.as_bytes()[0].is_ascii_alphanumeric() {
                        true // delimiter like "," ":" ";" "|"
                    } else if i + 2 < inp.argv.len() {
                        // Followed by another flag, path, or subcommand when nxt is a path (like -f alt.kv put a 1)!
                        looks_like_path(nxt)
                            || looks_like_flag(&inp.argv[i + 2])
                            || looks_like_path(&inp.argv[i + 2])
                    } else {
                        // Last arg after flag: value (like -s ok, -o res.txt) unless it looks like an input file in files
                        !looks_like_path(nxt) || !inp.files.contains_key(nxt)
                    }
                } else {
                    false
                };
                let e = flag_followed_val.entry(a.clone()).or_insert((0, 0));
                if next_is_val {
                    e.0 += 1;
                    i += 2;
                    continue;
                } else {
                    e.1 += 1;
                }
            } else if !first_pos_seen {
                first_pos_seen = true;
                if parse_i64_str(a).is_none() && !looks_like_path(a) && !inp.files.contains_key(a) {
                    *subcmd_counts.entry(a.clone()).or_insert(0) += 1;
                }
            }
            i += 1;
        }
    };

    for ex in examples {
        inspect(ex);
    }
    for (inp, _) in obs {
        inspect(inp);
    }

    let mut bool_flags = Vec::new();
    let mut val_flags = Vec::new();
    for (f, (yv, nv)) in &flag_followed_val {
        if *yv > 0 && *nv == 0 {
            val_flags.push(f.clone());
        } else if *yv > *nv {
            val_flags.push(f.clone());
            bool_flags.push(f.clone());
        } else {
            bool_flags.push(f.clone());
            if *yv > 0 {
                val_flags.push(f.clone());
            }
        }
    }
    let mut subcmds = Vec::new();
    if total_inputs > 0 && !subcmd_counts.is_empty() {
        for (s, _) in &subcmd_counts {
            subcmds.push(s.clone());
        }
    }
    (bool_flags, val_flags, subcmds)
}

fn solve_repeating_xor(pairs: &[(Vec<u8>, Vec<u8>)]) -> Option<Vec<u8>> {
    // Find shortest key length p in 1..=16 consistent across all (plain, cipher) pairs
    let mut max_len = 0usize;
    for (a, b) in pairs {
        if a.len() != b.len() {
            return None;
        }
        if a.len() > max_len {
            max_len = a.len();
        }
    }
    if max_len == 0 {
        return None;
    }
    let max_p = max_len.min(16);
    for p in 1..=max_p {
        let mut key: Vec<Option<u8>> = vec![None; p];
        let mut ok = true;
        for (a, b) in pairs {
            for i in 0..a.len() {
                let kv = a[i] ^ b[i];
                let slot = i % p;
                match key[slot] {
                    None => key[slot] = Some(kv),
                    Some(prev) => {
                        if prev != kv {
                            ok = false;
                            break;
                        }
                    }
                }
            }
            if !ok {
                break;
            }
        }
        if ok && key.iter().all(|k| k.is_some()) {
            return Some(key.into_iter().map(|k| k.unwrap()).collect());
        }
    }
    None
}

fn solve_add_mod(pairs: &[(Vec<u8>, Vec<u8>)]) -> Option<u8> {
    let mut k_opt: Option<u8> = None;
    for (a, b) in pairs {
        if a.len() != b.len() {
            return None;
        }
        for i in 0..a.len() {
            let d = b[i].wrapping_sub(a[i]);
            match k_opt {
                None => k_opt = Some(d),
                Some(prev) => {
                    if prev != d {
                        return None;
                    }
                }
            }
        }
    }
    k_opt
}

fn learned_err_prior(mem: &MemoryStore, pred: &NeuralPred, fam: u8, slot: u8) -> Option<ErrSpec> {
    if !ENABLE_NEURAL_GUIDANCE || pred.confidence < 0.32 || mem.protos.is_empty() {
        return None;
    }
    let mut best_sim = 0.25f32;
    let mut best_err: Option<ErrSpec> = None;
    for ep in &mem.protos {
        if ep.family != fam {
            continue;
        }
        let sim = cosine_sim(&pred.z, &ep.embed);
        let mut cand = match (&ep.prog, slot) {
            (Prog::Codec(c), 0) => match &c.kind {
                CodecKind::XorHex(_, _, _, e) | CodecKind::AddModHex(_, _, _, e) | CodecKind::Rle(e) => e.clone(),
                _ => None,
            },
            (Prog::ArgvMath(m), 1) => m.arity_err.clone(),
            (Prog::ArgvMath(m), 2) => m.parse_err.clone(),
            (Prog::StateKv(kv), 3) => kv.cmds.iter().find_map(|(_, cmd)| match cmd {
                KvCmd::Get(e, false, _) | KvCmd::Del(e, _) => e.clone(),
                _ => None,
            }),
            (Prog::LinePipe(lp), 4) => lp.missing_file_err.clone(),
            (Prog::Codec(c), 4) => c.missing_file_err.clone(),
            _ => None,
        };
        // Never transfer an error template that embeds a foreign executable's literal name!
        if let Some(ref e) = cand {
            let rendered = e.tpl.render1(b"");
            if !ep.exe_name.is_empty() && contains_bytes(&rendered, ep.exe_name.as_bytes()) {
                cand = None;
            }
        }
        if cand.is_some() && sim > best_sim {
            best_sim = sim;
            best_err = cand;
        }
    }
    best_err
}

fn synth_codec_candidates(
    examples: &[Input],
    obs: &[(Input, Output)],
    pred: &NeuralPred,
    mem: &MemoryStore,
) -> Vec<Prog> {
    let net = &mem.net;
    let mut cands: Vec<Prog> = Vec::new();
    let (bool_flags, val_flags, _) = discover_cli_vocab(examples, obs);

    // Detect optional file input & missing file error (strictly verifying file arg is actually read!)
    let mut miss_errs: Vec<(Vec<u8>, i32, Vec<u8>)> = Vec::new();
    let mut has_file_pos = examples
        .iter()
        .any(|x| x.argv.iter().skip(1).any(|a| !looks_like_flag(a) && (x.files.contains_key(a) || looks_like_path(a))));
    for (inp, out) in obs {
        let (_, _, pos) = parse_flags_general(&inp.argv, &[], true);
        if let Some(fp) = pos.first() {
            if out.exit_code > 0 && looks_like_path(fp) && !inp.files.contains_key(fp) {
                has_file_pos = true;
                miss_errs.push((fp.as_bytes().to_vec(), out.exit_code, out.stderr.clone()));
            } else if out.exit_code == 0 && inp.files.contains_key(fp) && inp.stdin.is_empty() {
                if trim_ascii_bytes(&out.stdout).len() >= 2 && trim_ascii_bytes(&out.stdout) != b"0" {
                    has_file_pos = true;
                }
            }
        }
    }
    let missing_file_err = induce_err_template(&miss_errs);

    // Helper to extract primary input bytes for an observation
    let get_in_bytes = |inp: &Input, vfs: &[&str]| -> Option<Vec<u8>> {
        let (_, _, pos) = parse_flags_general(&inp.argv, vfs, true);
        if has_file_pos && !pos.is_empty() {
            inp.files.get(&pos[0]).cloned()
        } else {
            Some(inp.stdin.clone())
        }
    };

    // Detect candidate decode flag, rev flag, shift flag using observations + neural flag roles
    let mut dec_flag_cands: Vec<Option<String>> = vec![None];
    let mut rev_flag_cands: Vec<Option<String>> = vec![None];
    let mut shift_flag_cands: Vec<Option<String>> = vec![None];
    let mut scored_bf: Vec<(f32, String, usize)> = Vec::new();
    for bf in &bool_flags {
        let rprobs = net.predict_flag_roles(&pred.z, bf, pred.confidence);
        scored_bf.push((rprobs[8], bf.clone(), 8)); // FlagDecode
        scored_bf.push((rprobs[2], bf.clone(), 2)); // FlagRev
    }
    scored_bf.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, bf, role) in &scored_bf {
        if *role == 8 && !dec_flag_cands.contains(&Some(bf.clone())) {
            dec_flag_cands.push(Some(bf.clone()));
        }
        if *role == 2 && !rev_flag_cands.contains(&Some(bf.clone())) {
            rev_flag_cands.push(Some(bf.clone()));
        }
    }
    for vf in &val_flags {
        if !shift_flag_cands.contains(&Some(vf.clone())) {
            shift_flag_cands.push(Some(vf.clone()));
        }
    }

    // 1. Simple byte ops: Identity, ToUpper, ToLower, ReverseBytes
    // Skip emitting trivial Identity at 0 obs when examples have empty stdin & structured files (avoids beating StateKv at B=0!)
    let allow_trivial_zero = !obs.is_empty() || examples.iter().any(|e| !e.stdin.is_empty());
    if allow_trivial_zero {
        for kind in [
            CodecKind::Identity,
            CodecKind::ToUpper,
            CodecKind::ToLower,
            CodecKind::ReverseBytes,
        ] {
            let prog = Prog::Codec(CodecProg {
                source_file_pos: has_file_pos,
                missing_file_err: missing_file_err.clone(),
                out_file_flag: None,
                decode_flag: None,
                rev_flag: None,
                shift_flag: None,
                kind,
            });
            if obs.is_empty() || count_exact_matches(&prog, obs) == obs.len() {
                cands.push(prog);
            }
        }
    }

    // 2. XorHex & AddModHex (try each candidate decode flag!)
    for df in dec_flag_cands.iter().take(4) {
        let mut enc_pairs: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
        let mut upper_flag = false;
        let mut nl_flag = false;
        let mut bad_dec_errs: Vec<(Vec<u8>, i32, Vec<u8>)> = Vec::new();
        let mut hex_valid = true;
        let mut saw_encode = false;
        let mut saw_decode = false;

        for (inp, out) in obs {
            let (bools, _, _) = parse_flags_general(&inp.argv, &[], true);
            let is_dec = flag_on(&bools, df);
            let Some(in_b) = get_in_bytes(inp, &[]) else { continue; };
            if out.exit_code != 0 {
                if is_dec {
                    bad_dec_errs.push((Vec::new(), out.exit_code, out.stderr.clone()));
                }
                continue;
            }
            if is_dec {
                // Reject space-separated integer lists (e.g. "4 10 7\n") masquerading as hex!
                let has_interior_spaces = trim_ascii_bytes(&in_b).iter().any(|&b| b == b' ' || b == b'\t');
                if has_interior_spaces {
                    hex_valid = false;
                } else if let Some(raw_in) = decode_hex_bytes(&in_b) {
                    if raw_in.len() == out.stdout.len() {
                        saw_decode = true;
                        enc_pairs.push((out.stdout.clone(), raw_in));
                    } else {
                        hex_valid = false;
                    }
                } else {
                    hex_valid = false;
                }
            } else {
                let has_nl = out.stdout.ends_with(b"\n");
                let trim_o = trim_ascii_bytes(&out.stdout);
                if trim_o.len() == 2 * in_b.len() && trim_o.iter().all(|b| b.is_ascii_hexdigit()) {
                    if let Some(raw_o) = decode_hex_bytes(trim_o) {
                        saw_encode = true;
                        if has_nl { nl_flag = true; }
                        if trim_o.iter().any(|b| matches!(b, b'A'..=b'F')) { upper_flag = true; }
                        enc_pairs.push((in_b, raw_o));
                    }
                } else {
                    hex_valid = false;
                }
            }
        }
        let total_plain: usize = enc_pairs.iter().map(|(a, _)| a.len()).sum();
        if hex_valid && (saw_encode || (saw_decode && total_plain >= 4)) {
            let bad_err = induce_err_template(&bad_dec_errs)
                .or_else(|| learned_err_prior(mem, pred, 0, 0));
            // When only decode was observed so far, inherit (upper_flag, nl_flag) prior from closest Codec prototype!
            let mut nl_opts: Vec<bool> = vec![nl_flag];
            let mut up_val = upper_flag;
            if !saw_encode {
                let mut prior_nl = false;
                let mut prior_up = false;
                let mut found_p = false;
                if ENABLE_NEURAL_GUIDANCE && pred.confidence > 0.32 {
                    let mut best_sim = 0.25f32;
                    for ep in &mem.protos {
                        if ep.family == 0 {
                            let sim = cosine_sim(&pred.z, &ep.embed);
                            if sim > best_sim {
                                match &ep.prog {
                                    Prog::Codec(c) => match &c.kind {
                                        CodecKind::XorHex(_, u, nl, _) | CodecKind::AddModHex(_, u, nl, _) => {
                                            best_sim = sim;
                                            prior_up = *u;
                                            prior_nl = *nl;
                                            found_p = true;
                                        }
                                        _ => {}
                                    },
                                    _ => {}
                                }
                            }
                        }
                    }
                }
                if found_p {
                    up_val = prior_up;
                    nl_opts = vec![prior_nl, !prior_nl];
                } else {
                    nl_opts = vec![true, false];
                }
            }
            if let Some(key) = solve_repeating_xor(&enc_pairs) {
                if key.len() < total_plain || (saw_encode && key.len() <= 3 && total_plain >= 2) {
                    for &nl_try in &nl_opts {
                        let p = Prog::Codec(CodecProg {
                            source_file_pos: has_file_pos,
                            missing_file_err: missing_file_err.clone(),
                            out_file_flag: None,
                            decode_flag: df.clone(),
                            rev_flag: None,
                            shift_flag: None,
                            kind: CodecKind::XorHex(key.clone(), up_val, nl_try, bad_err.clone()),
                        });
                        if count_exact_matches(&p, obs) == obs.len() && !cands.contains(&p) {
                            cands.push(p);
                        }
                    }
                }
            }
            if total_plain >= 2 {
                if let Some(k) = solve_add_mod(&enc_pairs) {
                    for &nl_try in &nl_opts {
                        let p = Prog::Codec(CodecProg {
                            source_file_pos: has_file_pos,
                            missing_file_err: missing_file_err.clone(),
                            out_file_flag: None,
                            decode_flag: df.clone(),
                            rev_flag: None,
                            shift_flag: None,
                            kind: CodecKind::AddModHex(k, up_val, nl_try, bad_err.clone()),
                        });
                        if count_exact_matches(&p, obs) == obs.len() && !cands.contains(&p) {
                            cands.push(p);
                        }
                    }
                }
            }
        }
    }

    // 3. Caesar shift (with optional -k shift flag and -r rev flag!)
    for sf in shift_flag_cands.iter().take(4) {
        for rf in rev_flag_cands.iter().take(4) {
            let vfs: Vec<&str> = sf.iter().map(|s| s.as_str()).collect();
            let mut def_k: Option<i64> = None;
            let mut ok = true;
            let mut saw_alpha = false;
            for (inp, out) in obs {
                if out.exit_code != 0 { continue; }
                let (bools, vals, _) = parse_flags_general(&inp.argv, &vfs, true);
                let Some(in_b) = get_in_bytes(inp, &vfs) else { continue; };
                let mut target = out.stdout.clone();
                if flag_on(&bools, rf) {
                    target.reverse();
                }
                if in_b.len() != target.len() {
                    ok = false;
                    break;
                }
                let given_k = flag_val(&vals, sf).and_then(parse_i64_str);
                let mut obs_k: Option<u8> = None;
                for (&a, &b) in in_b.iter().zip(target.iter()) {
                    if a.is_ascii_lowercase() && b.is_ascii_lowercase() {
                        saw_alpha = true;
                        let s = (b + 26 - a) % 26;
                        if let Some(pk) = obs_k {
                            if pk != s { ok = false; break; }
                        } else {
                            obs_k = Some(s);
                        }
                    } else if a.is_ascii_uppercase() && b.is_ascii_uppercase() {
                        saw_alpha = true;
                        let s = (b + 26 - a) % 26;
                        if let Some(pk) = obs_k {
                            if pk != s { ok = false; break; }
                        } else {
                            obs_k = Some(s);
                        }
                    } else if a != b {
                        ok = false;
                        break;
                    }
                }
                if !ok { break; }
                if let Some(sk) = obs_k {
                    if let Some(gk) = given_k {
                        if gk.rem_euclid(26) as u8 != sk {
                            ok = false;
                            break;
                        }
                    } else {
                        if let Some(dk) = def_k {
                            if dk.rem_euclid(26) as u8 != sk {
                                ok = false;
                                break;
                            }
                        } else {
                            def_k = Some(sk as i64);
                        }
                    }
                }
            }
            if ok && saw_alpha {
                let p = Prog::Codec(CodecProg {
                    source_file_pos: has_file_pos,
                    missing_file_err: missing_file_err.clone(),
                    out_file_flag: None,
                    decode_flag: None,
                    rev_flag: rf.clone(),
                    shift_flag: sf.clone(),
                    kind: CodecKind::Caesar(def_k.unwrap_or(0)),
                });
                if count_exact_matches(&p, obs) == obs.len() {
                    cands.push(p);
                }
            }
        }
    }

    // 4. RLE encode/decode
    for df in dec_flag_cands.iter().take(4) {
        let mut bad_errs = Vec::new();
        for (inp, out) in obs {
            let (bools, _, _) = parse_flags_general(&inp.argv, &[], true);
            if out.exit_code != 0 && flag_on(&bools, df) {
                bad_errs.push((Vec::new(), out.exit_code, out.stderr.clone()));
            }
        }
        let p = Prog::Codec(CodecProg {
            source_file_pos: has_file_pos,
            missing_file_err: missing_file_err.clone(),
            out_file_flag: None,
            decode_flag: df.clone(),
            rev_flag: None,
            shift_flag: None,
            kind: CodecKind::Rle(induce_err_template(&bad_errs)),
        });
        if !obs.is_empty() && count_exact_matches(&p, obs) == obs.len() {
            cands.push(p);
        }
    }

    // 5. Byte Checksum + formatted template (e.g., "chk:294 len:3\n")
    if let Some((inp0, out0)) = obs.iter().find(|(_, o)| o.exit_code == 0 && !o.stdout.is_empty()) {
        // Extract numeric spans from out0.stdout
        let ob = &out0.stdout;
        let mut spans: Vec<(usize, usize)> = Vec::new();
        let mut i = 0;
        while i < ob.len() {
            if ob[i].is_ascii_digit() {
                let s = i;
                while i < ob.len() && ob[i].is_ascii_digit() { i += 1; }
                spans.push((s, i));
            } else {
                i += 1;
            }
        }
        if spans.len() == 2 {
            let p0 = ob[..spans[0].0].to_vec();
            let p1 = ob[spans[0].1..spans[1].0].to_vec();
            let p2 = ob[spans[1].1..].to_vec();
            let tpl = Template::TwoSlot(p0, p1, p2);
            let _ = inp0;
            for modulus in [65521u64, 65536, 256, 1000, 10000, 997, 1_000_000_007] {
                for s0 in 0..5u8 {
                    for s1 in 0..5u8 {
                        let p = Prog::Codec(CodecProg {
                            source_file_pos: has_file_pos,
                            missing_file_err: missing_file_err.clone(),
                            out_file_flag: None,
                            decode_flag: None,
                            rev_flag: None,
                            shift_flag: None,
                            kind: CodecKind::Checksum(modulus, s0, s1, tpl.clone()),
                        });
                        if count_exact_matches(&p, obs) == obs.len() {
                            cands.push(p);
                            break;
                        }
                    }
                }
            }
        }
    }

    cands
}

// Exact rational Gaussian elimination over i128 for linear/polynomial regression!
fn solve_linear_i64(rows: &[Vec<i64>], rhs: &[i64]) -> Option<Vec<i64>> {
    let m = rows.len();
    if m == 0 {
        return None;
    }
    let n = rows[0].len();
    if m < n {
        return None;
    }
    // Use f64 with full pivoting then exact i64 rounding + EXACT verification on all rows!
    let mut a: Vec<Vec<f64>> = Vec::with_capacity(m);
    for i in 0..m {
        let mut r = Vec::with_capacity(n + 1);
        for j in 0..n {
            r.push(rows[i][j] as f64);
        }
        r.push(rhs[i] as f64);
        a.push(r);
    }
    let mut piv_row = 0usize;
    for col in 0..n {
        let mut best = piv_row;
        let mut best_v = 0.0f64;
        for r in piv_row..m {
            let v = a[r][col].abs();
            if v > best_v {
                best_v = v;
                best = r;
            }
        }
        if best_v < 1e-9 {
            return None;
        }
        a.swap(piv_row, best);
        let div = a[piv_row][col];
        for j in col..=n {
            a[piv_row][j] /= div;
        }
        for r in 0..m {
            if r != piv_row {
                let factor = a[r][col];
                if factor.abs() > 1e-12 {
                    for j in col..=n {
                        let pv = a[piv_row][j];
                        a[r][j] -= factor * pv;
                    }
                }
            }
        }
        piv_row += 1;
        if piv_row == n {
            break;
        }
    }
    let mut sol = vec![0i64; n];
    for j in 0..n {
        let v = a[j][n];
        let rounded = v.round();
        if (v - rounded).abs() > 1e-4 || rounded.abs() > 1e9 {
            return None;
        }
        sol[j] = rounded as i64;
    }
    // Exact verification on EVERY row
    for i in 0..m {
        let mut acc: i128 = 0;
        for j in 0..n {
            acc += (rows[i][j] as i128) * (sol[j] as i128);
        }
        if acc != rhs[i] as i128 {
            return None;
        }
    }
    Some(sol)
}

fn mod_inv_i64(a: i64, m: i64) -> Option<i64> {
    let mut t = 0i64;
    let mut new_t = 1i64;
    let mut r = m;
    let mut new_r = a.rem_euclid(m);
    while new_r != 0 {
        let q = r / new_r;
        let nt = t - q * new_t;
        t = new_t;
        new_t = nt;
        let nr = r - q * new_r;
        r = new_r;
        new_r = nr;
    }
    if r != 1 {
        return None;
    }
    Some(t.rem_euclid(m))
}

fn solve_linear_mod_prime(rows: &[Vec<i64>], rhs: &[i64], m: i64) -> Option<Vec<i64>> {
    let nr = rows.len();
    if nr == 0 {
        return None;
    }
    let nc = rows[0].len();
    if nr < nc {
        return None;
    }
    let mut a: Vec<Vec<i64>> = Vec::with_capacity(nr);
    for i in 0..nr {
        let mut r = Vec::with_capacity(nc + 1);
        for j in 0..nc {
            r.push(rows[i][j].rem_euclid(m));
        }
        r.push(rhs[i].rem_euclid(m));
        a.push(r);
    }
    let mut pr = 0usize;
    for col in 0..nc {
        let mut found = None;
        for r in pr..nr {
            if a[r][col] != 0 && mod_inv_i64(a[r][col], m).is_some() {
                found = Some(r);
                break;
            }
        }
        let Some(best) = found else { return None; };
        a.swap(pr, best);
        let inv = mod_inv_i64(a[pr][col], m)?;
        for j in col..=nc {
            a[pr][j] = (a[pr][j] * inv).rem_euclid(m);
        }
        for r in 0..nr {
            if r != pr && a[r][col] != 0 {
                let fac = a[r][col];
                for j in col..=nc {
                    let pv = a[pr][j];
                    a[r][j] = (a[r][j] - fac * pv).rem_euclid(m);
                }
            }
        }
        pr += 1;
        if pr == nc {
            break;
        }
    }
    let mut sol = vec![0i64; nc];
    for j in 0..nc {
        // Normalize coefficients symmetrically around 0 (e.g. m-1 -> -1) if smaller
        let v = a[j][nc];
        sol[j] = if v > m / 2 { v - m } else { v };
    }
    for i in 0..nr {
        let mut acc: i128 = 0;
        for j in 0..nc {
            acc += (rows[i][j] as i128) * (sol[j] as i128);
        }
        if acc.rem_euclid(m as i128) != rhs[i].rem_euclid(m) as i128 {
            return None;
        }
    }
    Some(sol)
}

fn synth_argv_math_candidates(
    examples: &[Input],
    obs: &[(Input, Output)],
    pred: &NeuralPred,
    mem: &MemoryStore,
) -> Vec<Prog> {
    let mut cands = Vec::new();
    let (bool_flags, _, _) = discover_cli_vocab(examples, obs);

    // Infer expected positional arity from exit_code == 0 obs or examples
    let mut arity_counts: BTreeMap<usize, usize> = BTreeMap::new();
    for (inp, out) in obs {
        if out.exit_code == 0 {
            let (_, _, pos) = parse_flags_general(&inp.argv, &[], false);
            if !pos.is_empty() && pos.iter().all(|s| parse_i64_str(s).is_some()) {
                *arity_counts.entry(pos.len()).or_insert(0) += 1;
            }
        }
    }
    if arity_counts.is_empty() {
        for ex in examples {
            let (_, _, pos) = parse_flags_general(&ex.argv, &[], false);
            if !pos.is_empty() && pos.iter().all(|s| parse_i64_str(s).is_some()) {
                *arity_counts.entry(pos.len()).or_insert(0) += 1;
            }
        }
    }
    let Some((&arity, _)) = arity_counts.iter().max_by_key(|(_, &c)| c) else {
        return cands;
    };
    if arity == 0 || arity > 3 {
        return cands;
    }

    // Collect numeric samples and categorize errors
    let mut ok_pts: Vec<(BTreeSet<String>, Vec<i64>, i64)> = Vec::new();
    let mut arity_errs = Vec::new();
    let mut parse_errs = Vec::new();
    let mut guard_errs = Vec::new();

    for (inp, out) in obs {
        let (bools, _, pos) = parse_flags_general(&inp.argv, &[], false);
        if out.exit_code == 0 {
            if pos.len() != arity {
                return cands;
            }
            let mut ns = Vec::new();
            for s in &pos {
                let Some(v) = parse_i64_str(s) else { return cands; };
                ns.push(v);
            }
            let Some(y) = parse_i64_bytes(&out.stdout) else { return cands; };
            ok_pts.push((bools, ns, y));
        } else {
            if pos.len() != arity {
                arity_errs.push((Vec::new(), out.exit_code, out.stderr.clone()));
            } else if pos.iter().any(|s| parse_i64_str(s).is_none()) {
                parse_errs.push((Vec::new(), out.exit_code, out.stderr.clone()));
            } else {
                guard_errs.push((Vec::new(), out.exit_code, out.stderr.clone()));
            }
        }
    }
    if ok_pts.is_empty() {
        return cands;
    }
    let arity_err = induce_err_template(&arity_errs)
        .or_else(|| learned_err_prior(mem, pred, 5, 1));
    let parse_err = induce_err_template(&parse_errs)
        .or_else(|| learned_err_prior(mem, pred, 5, 2));
    let guard_err = induce_err_template(&guard_errs);

    // 1. Exact Affine Regression: c0 + c1*a + c2*b + c3*c
    let base_pts: Vec<(&Vec<i64>, i64)> = ok_pts
        .iter()
        .filter(|(fl, _, _)| fl.is_empty())
        .map(|(_, ns, y)| (ns, *y))
        .collect();
    if !base_pts.is_empty() {
        let mut rows = Vec::new();
        let mut rhs = Vec::new();
        for (ns, y) in &base_pts {
            let mut r = vec![1i64];
            for k in 0..arity {
                r.push(ns[k]);
            }
            rows.push(r);
            rhs.push(*y);
        }
        if let Some(sol) = solve_linear_i64(&rows, &rhs) {
            let mut coeffs = [0i64; 6];
            for j in 0..sol.len() {
                coeffs[j] = sol[j];
            }
            let p = Prog::ArgvMath(ArgvMathProg {
                expected_arity: arity,
                arity_err: arity_err.clone(),
                parse_err: parse_err.clone(),
                kind: 0,
                coeffs,
                modulus: 0,
                alt_flag: None,
                guard_err: guard_err.clone(),
            });
            if count_exact_matches(&p, obs) == obs.len() {
                cands.push(p);
            }
        }
        // Even with fewer than arity+1 points, propose diverse small-coeff affine hypotheses to drive EIG!
        if base_pts.len() <= arity && arity == 2 {
            let slopes: &[i64] = &[1, 2, 3, 4, 5, -1, -2, -3, 0, 6, -4, -5];
            for &c1 in slopes {
                for &c2 in slopes {
                    if c1 == 0 && c2 == 0 { continue; }
                    let (ns0, y0) = base_pts[0];
                    let c0 = y0 - c1 * ns0[0] - c2 * ns0[1];
                    if c0.abs() > 30 { continue; }
                    let p = Prog::ArgvMath(ArgvMathProg {
                        expected_arity: 2,
                        arity_err: arity_err.clone(),
                        parse_err: parse_err.clone(),
                        kind: 0,
                        coeffs: [c0, c1, c2, 0, 0, 0],
                        modulus: 0,
                        alt_flag: None,
                        guard_err: guard_err.clone(),
                    });
                    if count_exact_matches(&p, obs) == obs.len() && !cands.contains(&p) {
                        cands.push(p);
                        if cands.len() >= 18 { break; }
                    }
                }
                if cands.len() >= 18 { break; }
            }
        }
    }

    // 2. Modular Quadratic Regression (arity == 2): (c0 + c1*a + c2*b + c3*a^2 + c4*a*b + c5*b^2) rem_euclid M
    if arity == 2 && base_pts.len() >= 3 && base_pts.iter().all(|(_, y)| *y >= 0) {
        let ymax = base_pts.iter().map(|(_, y)| *y).max().unwrap_or(0);
        let mut qrows = Vec::new();
        let mut qrhs = Vec::new();
        for (ns, y) in &base_pts {
            let a = ns[0];
            let b = ns[1];
            qrows.push(vec![1, a, b, a * a, a * b, b * b]);
            qrhs.push(*y);
        }
        // Try both full 6-term quadratic and simpler 4-term (1, a, b, a^2) across prime moduli
        let mut qrows4 = Vec::new();
        for (ns, _) in &base_pts {
            let a = ns[0];
            let b = ns[1];
            qrows4.push(vec![1, a, b, a * a]);
        }
        // Generate candidate prime moduli > ymax up to 257
        let mut mods = Vec::new();
        for m in (ymax + 1).max(3)..=257 {
            let mut is_p = true;
            let mut d = 2i64;
            while d * d <= m {
                if m % d == 0 { is_p = false; break; }
                d += 1;
            }
            if is_p { mods.push(m); }
        }
        for &m in &mods {
            // Try 4-term first (needs only 4 points!)
            if let Some(sol4) = solve_linear_mod_prime(&qrows4, &qrhs, m) {
                let small_ok = sol4.iter().all(|c| c.abs() <= 16);
                if small_ok {
                    let p = Prog::ArgvMath(ArgvMathProg {
                        expected_arity: 2,
                        arity_err: arity_err.clone(),
                        parse_err: parse_err.clone(),
                        kind: 1,
                        coeffs: [sol4[0], sol4[1], sol4[2], sol4[3], 0, 0],
                        modulus: m,
                        alt_flag: None,
                        guard_err: guard_err.clone(),
                    });
                    if count_exact_matches(&p, obs) == obs.len() {
                        cands.push(p);
                        if cands.len() >= 18 { break; }
                    }
                }
            }
            if base_pts.len() >= 6 {
                if let Some(sol6) = solve_linear_mod_prime(&qrows, &qrhs, m) {
                    let small_ok = sol6.iter().all(|c| c.abs() <= 16);
                    if small_ok {
                        let p = Prog::ArgvMath(ArgvMathProg {
                            expected_arity: 2,
                            arity_err: arity_err.clone(),
                            parse_err: parse_err.clone(),
                            kind: 1,
                            coeffs: [sol6[0], sol6[1], sol6[2], sol6[3], sol6[4], sol6[5]],
                            modulus: m,
                            alt_flag: None,
                            guard_err: guard_err.clone(),
                        });
                        if count_exact_matches(&p, obs) == obs.len() {
                            cands.push(p);
                            if cands.len() >= 18 { break; }
                        }
                    }
                }
            }
        }
    }

    // 3. Piecewise Clamp (arity == 3): clamp(c0 + c1*a, b, c) with guard b > c
    if arity == 3 {
        let mut interior: Vec<(i64, i64)> = Vec::new();
        let mut bounds_ok = true;
        for (ns, y) in &base_pts {
            if *y < ns[1] || *y > ns[2] {
                bounds_ok = false;
                break;
            }
            if *y > ns[1] && *y < ns[2] {
                interior.push((ns[0], *y));
            }
        }
        if bounds_ok && !interior.is_empty() {
            let mut proposed_pairs: Vec<(i64, i64)> = Vec::new();
            if interior.len() >= 2 {
                let rows: Vec<Vec<i64>> = interior.iter().map(|&(x, _)| vec![1, x]).collect();
                let rhs: Vec<i64> = interior.iter().map(|&(_, y)| y).collect();
                if let Some(sol) = solve_linear_i64(&rows, &rhs) {
                    proposed_pairs.push((sol[0], sol[1]));
                }
            } else {
                let (x0, y0) = interior[0];
                for c1 in -5..=5i64 {
                    let c0 = y0 - c1 * x0;
                    if c0.abs() <= 20 {
                        proposed_pairs.push((c0, c1));
                    }
                }
            }
            for (c0, c1) in proposed_pairs {
                let p = Prog::ArgvMath(ArgvMathProg {
                    expected_arity: 3,
                    arity_err: arity_err.clone(),
                    parse_err: parse_err.clone(),
                    kind: 2,
                    coeffs: [c0, c1, 0, 0, 0, 0],
                    modulus: 0,
                    alt_flag: None,
                    guard_err: guard_err.clone(),
                });
                if count_exact_matches(&p, obs) == obs.len() {
                    cands.push(p);
                }
            }
        }
    }

    // 4. GCD / LCM (arity == 2)
    if arity == 2 {
        let mut alt_cands: Vec<Option<String>> = vec![None];
        for bf in &bool_flags {
            alt_cands.push(Some(bf.clone()));
        }
        for af in alt_cands {
            let p = Prog::ArgvMath(ArgvMathProg {
                expected_arity: 2,
                arity_err: arity_err.clone(),
                parse_err: parse_err.clone(),
                kind: 3,
                coeffs: [0; 6],
                modulus: 0,
                alt_flag: af,
                guard_err: guard_err.clone(),
            });
            if count_exact_matches(&p, obs) == obs.len() {
                cands.push(p);
            }
        }
    }

    cands
}

fn synth_int_stream_candidates(
    examples: &[Input],
    obs: &[(Input, Output)],
    pred: &NeuralPred,
    net: &TesseraNet,
) -> Vec<Prog> {
    let mut cands = Vec::new();
    let (bool_flags, _, _) = discover_cli_vocab(examples, obs);

    let mut has_file_pos = false;
    let mut miss_errs = Vec::new();
    let mut empty_errs = Vec::new();
    let mut empty_err_ops = 0u16;

    for (inp, out) in obs {
        let (_, _, pos) = parse_flags_general(&inp.argv, &[], true);
        if let Some(p0) = pos.first() {
            if out.exit_code > 0 && !inp.files.contains_key(p0) {
                has_file_pos = true;
                miss_errs.push((p0.as_bytes().to_vec(), out.exit_code, out.stderr.clone()));
                continue;
            }
            if out.exit_code == 0 && inp.files.contains_key(p0) && inp.stdin.is_empty() {
                if !trim_ascii_bytes(&out.stdout).is_empty() && trim_ascii_bytes(&out.stdout) != b"0" {
                    has_file_pos = true;
                }
            }
        }
        if out.exit_code > 0 && parse_ints_whitespace(&inp.stdin).is_empty() && pos.is_empty() {
            empty_errs.push((Vec::new(), out.exit_code, out.stderr.clone()));
        }
    }
    let missing_file_err = induce_err_template(&miss_errs);
    let empty_err = induce_err_template(&empty_errs);
    if empty_err.is_some() {
        empty_err_ops = (1 << 1) | (1 << 2) | (1 << 3); // min, max, mean fail on empty
    }

    // Separate observations with no flags vs single flags
    let get_nums = |inp: &Input| -> Option<Vec<i64>> {
        let (_, _, pos) = parse_flags_general(&inp.argv, &[], true);
        let d = if has_file_pos && !pos.is_empty() {
            inp.files.get(&pos[0])?
        } else {
            &inp.stdin
        };
        Some(parse_ints_whitespace(d))
    };

    // Require at least one observation containing actual integer tokens before claiming IntStream!
    let saw_any_int_obs = obs.iter().any(|(i, _)| {
        get_nums(i).map(|v| !v.is_empty()).unwrap_or(false)
    });
    if !obs.is_empty() && !saw_any_int_obs {
        return cands;
    }

    // Check which base_op matches flag-free exit-0 observations
    let base_obs: Vec<&(Input, Output)> = obs
        .iter()
        .filter(|(i, o)| o.exit_code == 0 && parse_flags_general(&i.argv, &[], true).0.is_empty())
        .collect();

    let mut candidate_bases: Vec<(u8, i64, i64)> = Vec::new();
    for op in 0..=7u8 {
        let test_p = IntStreamProg {
            source_file_pos: has_file_pos,
            missing_file_err: missing_file_err.clone(),
            base_op: op,
            flag_ops: Vec::new(),
            rev_flag: None,
            hex_flag: None,
            map_a: 0,
            map_b: 0,
            empty_err: empty_err.clone(),
            empty_err_ops,
        };
        if base_obs.iter().all(|(i, o)| eval_int_stream(&test_p, i) == *o) {
            candidate_bases.push((op, 0, 0));
        }
    }

    // Analytic solver for per-line map: (x ^ mask) + offset OR a*x + b
    let mut xy_pairs: Vec<(i64, i64)> = Vec::new();
    let mut map_valid = !base_obs.is_empty();
    for (inp, out) in &base_obs {
        let Some(xs) = get_nums(inp) else { map_valid = false; break; };
        let ys = parse_ints_whitespace(&out.stdout);
        if xs.len() != ys.len() {
            map_valid = false;
            break;
        }
        for i in 0..xs.len() {
            xy_pairs.push((xs[i], ys[i]));
        }
    }
    if map_valid && !xy_pairs.is_empty() {
        // Check affine a*x + b
        if xy_pairs.len() >= 2 {
            let rows: Vec<Vec<i64>> = xy_pairs.iter().map(|&(x, _)| vec![1, x]).collect();
            let rhs: Vec<i64> = xy_pairs.iter().map(|&(_, y)| y).collect();
            if let Some(sol) = solve_linear_i64(&rows, &rhs) {
                candidate_bases.push((9, sol[1], sol[0]));
            }
        }
        // Check (x ^ mask) + offset for mask in 0..=255
        for mask in 0..=255i64 {
            let off = xy_pairs[0].1 - (xy_pairs[0].0 ^ mask);
            if xy_pairs.iter().all(|&(x, y)| (x ^ mask) + off == y) {
                candidate_bases.push((8, mask, off));
                break;
            }
        }
    }

    if candidate_bases.is_empty() && !obs.is_empty() {
        // Maybe every observation had a flag; try default base_op = 0 (sum) or 6 (prefix_sums)
        candidate_bases.push((0, 0, 0));
        candidate_bases.push((6, 0, 0));
    }

    // For each candidate base, greedily infer every boolean flag's role!
    for (base_op, ma, mb) in candidate_bases.into_iter().take(6) {
        let mut flag_ops: Vec<(String, u8)> = Vec::new();
        let mut rev_flag: Option<String> = None;
        let mut hex_flag: Option<String> = None;

        for bf in &bool_flags {
            // Only use single-flag observations for isolating each flag cleanly!
            let bf_obs: Vec<&(Input, Output)> = obs
                .iter()
                .filter(|(i, _)| {
                    let b = parse_flags_general(&i.argv, &[], true).0;
                    b.len() == 1 && b.contains(bf)
                })
                .collect();
            if bf_obs.is_empty() {
                // Use neural flag role prior for unobserved flags!
                if ENABLE_NEURAL_GUIDANCE && pred.confidence > 0.25 {
                    let rprobs = net.predict_flag_roles(&pred.z, bf, pred.confidence);
                    let mut best_r = 0usize;
                    let mut best_p = 0.0f32;
                    for r in 0..NUM_FLAG_ROLES {
                        if rprobs[r] > best_p { best_p = rprobs[r]; best_r = r; }
                    }
                    if best_p > 0.35 {
                        match best_r {
                            2 => rev_flag = Some(bf.clone()),
                            9 => hex_flag = Some(bf.clone()),
                            10 => flag_ops.push((bf.clone(), 4)),
                            11 => flag_ops.push((bf.clone(), 2)),
                            12 => flag_ops.push((bf.clone(), 1)),
                            13 => flag_ops.push((bf.clone(), 3)),
                            14 => flag_ops.push((bf.clone(), 5)),
                            15 => flag_ops.push((bf.clone(), 7)),
                            _ => {}
                        }
                    }
                }
                continue;
            }
            // Test hex_flag
            if base_op == 8 || base_op == 9 {
                let tp = IntStreamProg {
                    source_file_pos: has_file_pos,
                    missing_file_err: missing_file_err.clone(),
                    base_op,
                    flag_ops: Vec::new(),
                    rev_flag: None,
                    hex_flag: Some(bf.clone()),
                    map_a: ma,
                    map_b: mb,
                    empty_err: empty_err.clone(),
                    empty_err_ops,
                };
                if bf_obs.iter().all(|(i, o)| eval_int_stream(&tp, i) == *o) {
                    hex_flag = Some(bf.clone());
                    continue;
                }
            }
            // Test rev_flag
            if base_op == 5 || base_op == 6 || base_op == 8 || base_op == 9 {
                let tp = IntStreamProg {
                    source_file_pos: has_file_pos,
                    missing_file_err: missing_file_err.clone(),
                    base_op,
                    flag_ops: Vec::new(),
                    rev_flag: Some(bf.clone()),
                    hex_flag: hex_flag.clone(),
                    map_a: ma,
                    map_b: mb,
                    empty_err: empty_err.clone(),
                    empty_err_ops,
                };
                if bf_obs.iter().all(|(i, o)| eval_int_stream(&tp, i) == *o) {
                    rev_flag = Some(bf.clone());
                    continue;
                }
            }
            // Test mode-switching ops 0..=7
            for mop in 0..=7u8 {
                let mut eops = empty_err_ops;
                if bf_obs.iter().any(|(i, o)| o.exit_code > 0 && parse_ints_whitespace(&i.stdin).is_empty()) {
                    eops |= 1 << (mop as u16);
                }
                let tp = IntStreamProg {
                    source_file_pos: has_file_pos,
                    missing_file_err: missing_file_err.clone(),
                    base_op,
                    flag_ops: vec![(bf.clone(), mop)],
                    rev_flag: None,
                    hex_flag: None,
                    map_a: ma,
                    map_b: mb,
                    empty_err: empty_err.clone(),
                    empty_err_ops: eops,
                };
                if bf_obs.iter().all(|(i, o)| eval_int_stream(&tp, i) == *o) {
                    flag_ops.push((bf.clone(), mop));
                    empty_err_ops = eops;
                    break;
                }
            }
        }
        let prog = Prog::IntStream(IntStreamProg {
            source_file_pos: has_file_pos,
            missing_file_err: missing_file_err.clone(),
            base_op,
            flag_ops,
            rev_flag,
            hex_flag,
            map_a: ma,
            map_b: mb,
            empty_err: empty_err.clone(),
            empty_err_ops,
        });
        if !obs.is_empty() && count_exact_matches(&prog, obs) == obs.len() {
            cands.push(prog);
        }
    }
    cands
}

// =========================================================================
// SECTION 5B: PIPELINE + FACTORED-FLAG & STATEFUL SYNTHESIZERS
// =========================================================================

fn extract_out_file_flag(obs: &[(Input, Output)], val_flags: &[String]) -> Option<String> {
    for vf in val_flags {
        let mut saw = false;
        let mut ok = true;
        for (inp, out) in obs {
            if out.exit_code != 0 { continue; }
            let (_, vals, _) = parse_flags_general(&inp.argv, &[vf.as_str()], true);
            if let Some(p) = vals.get(vf) {
                saw = true;
                if !out.stdout.is_empty() || !out.files.contains_key(p) {
                    ok = false;
                    break;
                }
            }
        }
        if saw && ok {
            return Some(vf.clone());
        }
    }
    None
}

fn get_pipe_io_bytes(
    inp: &Input,
    out: &Output,
    vfs: &[&str],
    has_file_pos: bool,
    out_file_flag: &Option<String>,
) -> Option<(Vec<u8>, Vec<u8>)> {
    let (_, vals, pos) = parse_flags_general(&inp.argv, vfs, true);
    let in_b = if has_file_pos && !pos.is_empty() {
        inp.files.get(&pos[0])?.clone()
    } else {
        inp.stdin.clone()
    };
    let out_b = if let Some(p) = flag_val(&vals, out_file_flag) {
        out.files.get(p)?.clone()
    } else {
        out.stdout.clone()
    };
    Some((in_b, out_b))
}

fn synth_line_pipe_candidates(
    examples: &[Input],
    obs: &[(Input, Output)],
    pred: &NeuralPred,
    net: &TesseraNet,
) -> Vec<Prog> {
    let mut cands: Vec<Prog> = Vec::new();
    let (bool_flags, val_flags, _) = discover_cli_vocab(examples, obs);
    let out_file_flag = extract_out_file_flag(obs, &val_flags);

    // Detect input file arg & error templates
    let mut miss_errs = Vec::new();
    let mut unk_flag_errs = Vec::new();
    let mut has_file_pos = false;

    let vfs_all: Vec<&str> = val_flags.iter().map(|s| s.as_str()).collect();
    for x in examples {
        let (_, _, pos) = parse_flags_general(&x.argv, &vfs_all, true);
        if let Some(p0) = pos.first() {
            if x.files.contains_key(p0) || looks_like_path(p0) {
                has_file_pos = true;
            }
        }
    }
    for (inp, out) in obs {
        let (bools, _, pos) = parse_flags_general(&inp.argv, &vfs_all, true);
        if out.exit_code == 0 {
            if let Some(p0) = pos.first() {
                if inp.files.contains_key(p0) && inp.stdin.is_empty() && !trim_ascii_bytes(&out.stdout).is_empty() && trim_ascii_bytes(&out.stdout) != b"0" {
                    has_file_pos = true;
                }
            }
        }
        if out.exit_code > 0 {
            if let Some(p0) = pos.first() {
                if !inp.files.contains_key(p0) && looks_like_path(p0) {
                    has_file_pos = true;
                    miss_errs.push((p0.as_bytes().to_vec(), out.exit_code, out.stderr.clone()));
                    continue;
                }
            }
            if let Some(bf) = bools.iter().next() {
                let arg_b = if bf.starts_with('-') && bf.len() >= 2 {
                    bf.as_bytes()[1..].to_vec()
                } else {
                    bf.as_bytes().to_vec()
                };
                unk_flag_errs.push((arg_b, out.exit_code, out.stderr.clone()));
            }
        }
    }
    let missing_file_err = induce_err_template(&miss_errs);
    let unknown_flag_err = induce_err_template(&unk_flag_errs);

    // --- SUB-FAMILY 1: Plain Line Pipeline (trim / drop_empty / case / head / tail / sort / uniq / rev / num / count) ---
    let skip_pipe_zero = obs.is_empty() && !has_file_pos && examples.iter().all(|e| e.stdin.is_empty());
    if !skip_pipe_zero {
        // Identify value flags that act as head/tail/out
        let mut head_flag_opt: Option<String> = None;
        let mut tail_flag_opt: Option<String> = None;
        let mut int_vflags: Vec<String> = Vec::new();
        for vf in &val_flags {
            if out_file_flag.as_deref() == Some(vf.as_str()) {
                continue;
            }
            let is_int_v = examples.iter().chain(obs.iter().map(|(i, _)| i)).any(|x| {
                let (_, vals, _) = parse_flags_general(&x.argv, &[vf.as_str()], true);
                vals.get(vf).and_then(|s| s.parse::<usize>().ok()).is_some()
            });
            if is_int_v {
                int_vflags.push(vf.clone());
            }
        }

        // Clean bool_flags excluding value flags that are strictly value flags
        let pure_bflags: Vec<String> = bool_flags
            .iter()
            .filter(|f| out_file_flag.as_deref() != Some(f.as_str()) && !int_vflags.contains(*f))
            .cloned()
            .collect();

        // Check if any exit-0 obs has line numbering separator like "1: " or "1\t"
        let mut num_sep = b": ".to_vec();
        for (inp, out) in obs {
            if out.exit_code != 0 { continue; }
            if let Some((_, ob)) = get_pipe_io_bytes(inp, out, &vfs_all, has_file_pos, &out_file_flag) {
                let ol = split_lines_lossless(&ob);
                if let Some(l0) = ol.first() {
                    if l0.starts_with(b"1: ") { num_sep = b": ".to_vec(); }
                    else if l0.starts_with(b"1\t") { num_sep = b"\t".to_vec(); }
                    else if l0.starts_with(b"1| ") { num_sep = b"| ".to_vec(); }
                }
            }
        }

        // First fit base pipeline (trim, drop_empty, base_case, base_sort, base_uniq, base_rev) on flag-free observations!
        let mut base_vflags: Vec<&str> = Vec::new();
        if let Some(ref f) = out_file_flag { base_vflags.push(f.as_str()); }
        for f in &int_vflags { base_vflags.push(f.as_str()); }

        let flag_free_obs: Vec<&(Input, Output)> = obs
            .iter()
            .filter(|(i, o)| {
                if o.exit_code != 0 { return false; }
                let (b, v, _) = parse_flags_general(&i.argv, &base_vflags, true);
                b.is_empty() && v.keys().all(|k| out_file_flag.as_deref() == Some(k.as_str()))
            })
            .collect();

        // Candidate base configurations (compact, fast!)
        let mut base_configs: Vec<(bool, bool, u8, u8, u8, u8)> = Vec::new();
        for &trim in &[false, true] {
            for &drop_e in &[false, true] {
                for &bcase in &[0u8, 1, 2] {
                    for &bsort in &[0u8, 1] {
                        for &buniq in &[0u8, 1] {
                            for &brev in &[0u8, 1] {
                                let mut tp = LinePipeProg::default_plain();
                                tp.source_file_pos = has_file_pos;
                                tp.missing_file_err = missing_file_err.clone();
                                tp.out_file_flag = out_file_flag.clone();
                                tp.trim_lines = trim;
                                tp.drop_empty = drop_e;
                                tp.base_case = bcase;
                                tp.sort_mode = bsort;
                                tp.uniq_mode = buniq;
                                tp.rev_mode = brev;
                                if flag_free_obs.iter().all(|(i, o)| eval_line_pipe(&tp, i) == *o) {
                                    base_configs.push((trim, drop_e, bcase, bsort, buniq, brev));
                                }
                            }
                        }
                    }
                }
            }
        }
        // Rank base configs: keep pure base transforms (bsort=0, buniq=0, brev=0) prioritized,
        // and when flag_free_obs is empty NEVER truncate away any of the 12 (trim, drop_e, bcase) combos!
        base_configs.sort_by(|a, b| {
            let score = |cfg: &(bool, bool, u8, u8, u8, u8)| -> f32 {
                let mut s = 0.0f32;
                if cfg.3 > 0 { s -= 1.8; }
                if cfg.4 > 0 { s -= 1.8; }
                if cfg.5 > 0 { s -= 1.8; }
                if cfg.0 { s -= 0.15; }
                if cfg.1 { s -= 0.15; }
                if cfg.2 > 0 { s -= 0.20; }
                if ENABLE_NEURAL_GUIDANCE && pred.confidence > 0.1 {
                    let c = pred.confidence * 1.1;
                    s += c * if cfg.0 { pred.op_probs[0] } else { 1.0 - pred.op_probs[0] };
                    s += c * if cfg.1 { pred.op_probs[1] } else { 1.0 - pred.op_probs[1] };
                    if cfg.2 == 1 { s += c * pred.op_probs[2]; }
                    if cfg.2 == 2 { s += c * pred.op_probs[3]; }
                }
                s
            };
            score(b).total_cmp(&score(a))
        });

        // For each int_vflag, check if it's head or tail!
        if !int_vflags.is_empty() && !obs.is_empty() {
            for iv in &int_vflags {
                let iv_obs: Vec<&(Input, Output)> = obs
                    .iter()
                    .filter(|(i, o)| {
                        o.exit_code == 0
                            && parse_flags_general(&i.argv, &base_vflags, true).1.contains_key(iv)
                            && parse_flags_general(&i.argv, &base_vflags, true).0.is_empty()
                    })
                    .collect();
                if !iv_obs.is_empty() {
                    let mut tp_h = LinePipeProg::default_plain();
                    tp_h.source_file_pos = has_file_pos;
                    tp_h.out_file_flag = out_file_flag.clone();
                    tp_h.head_flag = Some(iv.clone());
                    if iv_obs.iter().all(|(i, o)| eval_line_pipe(&tp_h, i) == *o) {
                        head_flag_opt = Some(iv.clone());
                    } else {
                        let mut tp_t = LinePipeProg::default_plain();
                        tp_t.source_file_pos = has_file_pos;
                        tp_t.out_file_flag = out_file_flag.clone();
                        tp_t.tail_flag = Some(iv.clone());
                        if iv_obs.iter().all(|(i, o)| eval_line_pipe(&tp_t, i) == *o) {
                            tail_flag_opt = Some(iv.clone());
                        }
                    }
                }
            }
            // If 2 int_vflags and one matched head, try the other as tail (or both orders if combined!)
            if head_flag_opt.is_none() && tail_flag_opt.is_none() && int_vflags.len() <= 2 {
                // Will be tested jointly below!
            }
        }

        // Now for the top base configs, solve boolean flag bindings jointly!
        // Possible boolean flag roles:
        // 0=none, 1=sort, 2=uniq, 3=rev, 4=num, 5=count, 6=upper, 7=lower
        // CRITICAL: Always apply Laplace uniform smoothing so unseen roles (like -U upper after training without upper!)
        // are NEVER pruned out of the symbolic search beam!
        let role_to_nn_idx = [99usize, 0, 1, 2, 3, 4, 5, 6];
        let mut flag_role_orders: Vec<Vec<(u8, f32)>> = Vec::new();
        for bf in &pure_bflags {
            let rprobs = net.predict_flag_roles(&pred.z, bf, pred.confidence);
            let mut choices: Vec<(u8, f32)> = Vec::new();
            for r in 1..=7u8 {
                let p_raw = rprobs[role_to_nn_idx[r as usize]];
                let p = 0.65 * p_raw + 0.35 * (1.0 / 8.0);
                choices.push((r, p));
            }
            choices.push((0, 0.04));
            choices.sort_by(|a, b| b.1.total_cmp(&a.1));
            flag_role_orders.push(choices);
        }

        let max_bases = if flag_free_obs.is_empty() {
            14
        } else if pure_bflags.len() <= 4 {
            6
        } else {
            3
        };
        let mut int_v_combos: Vec<(Option<String>, Option<String>)> = Vec::new();
        if head_flag_opt.is_some() || tail_flag_opt.is_some() {
            int_v_combos.push((head_flag_opt.clone(), tail_flag_opt.clone()));
            if head_flag_opt.is_some() && tail_flag_opt.is_none() {
                for iv in &int_vflags {
                    if head_flag_opt.as_deref() != Some(iv.as_str()) {
                        int_v_combos.push((head_flag_opt.clone(), Some(iv.clone())));
                    }
                }
            } else if tail_flag_opt.is_some() && head_flag_opt.is_none() {
                for iv in &int_vflags {
                    if tail_flag_opt.as_deref() != Some(iv.as_str()) {
                        int_v_combos.push((Some(iv.clone()), tail_flag_opt.clone()));
                    }
                }
            }
        } else if int_vflags.is_empty() {
            int_v_combos.push((None, None));
        } else if int_vflags.len() == 1 {
            int_v_combos.push((Some(int_vflags[0].clone()), None));
            int_v_combos.push((None, Some(int_vflags[0].clone())));
            int_v_combos.push((None, None));
        } else {
            int_v_combos.push((Some(int_vflags[0].clone()), Some(int_vflags[1].clone())));
            int_v_combos.push((Some(int_vflags[1].clone()), Some(int_vflags[0].clone())));
            int_v_combos.push((None, None));
        }

        for &(trim, drop_e, bcase, bsort, buniq, brev) in base_configs.iter().take(max_bases) {
            for (hf, tf) in &int_v_combos {
                // Build a beam of boolean flag assignments over pure_bflags (up to 5 flags)
                let nf = pure_bflags.len().min(5);
                let mut beam: Vec<(Vec<u8>, f32)> = vec![(Vec::new(), 0.0f32)];
                for fi in 0..nf {
                    let mut next_beam: Vec<(Vec<u8>, f32)> = Vec::new();
                    // Never prune any role for nf <= 4 (8 roles total); prune gently only for nf >= 5!
                    let top_k_roles = if nf <= 4 { 8 } else { 6 };
                    let fstr = &pure_bflags[fi];
                    // Pre-check single-flag observations for this flag to prune impossible roles EARLY!
                    let single_f_obs: Vec<&(Input, Output)> = obs
                        .iter()
                        .filter(|(i, o)| {
                            if o.exit_code != 0 { return false; }
                            let (bs, vs, _) = parse_flags_general(&i.argv, &base_vflags, true);
                            bs.len() == 1
                                && bs.contains(fstr)
                                && vs.keys().all(|k| out_file_flag.as_deref() == Some(k.as_str()))
                        })
                        .collect();
                    let mut allowed_roles_for_fi: Vec<bool> = vec![true; 8];
                    if !single_f_obs.is_empty() {
                        for r in 0..8u8 {
                            let mut tp = LinePipeProg::default_plain();
                            tp.source_file_pos = has_file_pos;
                            tp.missing_file_err = missing_file_err.clone();
                            tp.out_file_flag = out_file_flag.clone();
                            tp.trim_lines = trim;
                            tp.drop_empty = drop_e;
                            tp.base_case = bcase;
                            tp.sort_mode = bsort;
                            tp.uniq_mode = buniq;
                            tp.rev_mode = brev;
                            tp.head_flag = hf.clone();
                            tp.tail_flag = tf.clone();
                            tp.num_sep = num_sep.clone();
                            match r {
                                1 => { tp.sort_mode = 2; tp.sort_flag = Some(fstr.clone()); }
                                2 => { tp.uniq_mode = 2; tp.uniq_flag = Some(fstr.clone()); }
                                3 => { tp.rev_mode = 2; tp.rev_flag = Some(fstr.clone()); }
                                4 => { tp.num_mode = 2; tp.num_flag = Some(fstr.clone()); }
                                5 => { tp.count_mode = 2; tp.count_flag = Some(fstr.clone()); }
                                6 => { tp.upper_flag = Some(fstr.clone()); }
                                7 => { tp.lower_flag = Some(fstr.clone()); }
                                _ => {}
                            }
                            allowed_roles_for_fi[r as usize] = single_f_obs.iter().all(|(i, o)| eval_line_pipe(&tp, i) == *o);
                        }
                    }

                    for (assign, sc) in &beam {
                        for &(r, prob) in flag_role_orders[fi].iter().take(top_k_roles) {
                            if !allowed_roles_for_fi[r as usize] {
                                continue;
                            }
                            if r != 0 && assign.contains(&r) {
                                continue;
                            }
                            if (r == 1 && bsort > 0) || (r == 2 && buniq > 0) || (r == 3 && brev > 0) {
                                continue;
                            }
                            if (r == 6 && bcase == 2) || (r == 7 && bcase == 1) {
                                continue;
                            }
                            let mut na = assign.clone();
                            na.push(r);
                            let nsc = sc + (prob.max(1e-4)).ln();
                            next_beam.push((na, nsc));
                        }
                    }
                    next_beam.sort_by(|a, b| b.1.total_cmp(&a.1));
                    if next_beam.len() > 1600 {
                        next_beam.truncate(1600);
                    }
                    beam = next_beam;
                }

                // Evaluate beam assignments against ALL observations!
                let mut found_for_base = 0usize;
                for (assign, _) in beam {
                    let mut lp = LinePipeProg::default_plain();
                    lp.source_file_pos = has_file_pos;
                    lp.missing_file_err = missing_file_err.clone();
                    lp.unknown_flag_err = unknown_flag_err.clone();
                    lp.out_file_flag = out_file_flag.clone();
                    lp.trim_lines = trim;
                    lp.drop_empty = drop_e;
                    lp.base_case = bcase;
                    lp.sort_mode = bsort;
                    lp.uniq_mode = buniq;
                    lp.rev_mode = brev;
                    lp.head_flag = hf.clone();
                    lp.tail_flag = tf.clone();
                    lp.num_sep = num_sep.clone();

                    for fi in 0..assign.len() {
                        let fstr = Some(pure_bflags[fi].clone());
                        match assign[fi] {
                            1 => { lp.sort_mode = 2; lp.sort_flag = fstr; }
                            2 => { lp.uniq_mode = 2; lp.uniq_flag = fstr; }
                            3 => { lp.rev_mode = 2; lp.rev_flag = fstr; }
                            4 => { lp.num_mode = 2; lp.num_flag = fstr; }
                            5 => { lp.count_mode = 2; lp.count_flag = fstr; }
                            6 => { lp.upper_flag = fstr; }
                            7 => { lp.lower_flag = fstr; }
                            _ => {}
                        }
                    }
                    let prog = Prog::LinePipe(lp);
                    if obs.is_empty() || count_exact_matches(&prog, obs) == obs.len() {
                        if !cands.contains(&prog) {
                            cands.push(prog);
                            found_for_base += 1;
                            if found_for_base >= 18 || cands.len() >= 48 {
                                break;
                            }
                        }
                    }
                }
                if cands.len() >= 48 {
                    break;
                }
            }
            if cands.len() >= 48 {
                break;
            }
        }
    }

    // --- SUB-FAMILY 2: Group-By Rollup Pipeline (key<d_in>val -> sorted key<d_out>agg) ---
    {
        let delims: &[&[u8]] = &[b":", b",", b"\t", b"|", b";", b"="];
        // Check if input lines have 2+ cols on some in_delim and output lines have key<d_out>int
        let mut saw_group_shape = false;
        let mut cand_in_delims: Vec<Vec<u8>> = Vec::new();
        let mut cand_out_delims: Vec<Vec<u8>> = Vec::new();

        for (inp, out) in obs {
            if out.exit_code != 0 { continue; }
            if let Some((ib, ob)) = get_pipe_io_bytes(inp, out, &vfs_all, has_file_pos, &out_file_flag) {
                let il = split_lines_lossless(&ib);
                let ol = split_lines_lossless(&ob);
                if !il.is_empty() && !ol.is_empty() {
                    for &d in delims {
                        if il.iter().filter(|l| split_on_bytes(l, d).len() >= 2).count() * 2 >= il.len() {
                            if !cand_in_delims.iter().any(|x| x.as_slice() == d) {
                                cand_in_delims.push(d.to_vec());
                            }
                        }
                        if ol.iter().all(|l| {
                            if let Some((_, v)) = split_once_bytes(l, d) {
                                parse_i64_bytes(&v).is_some()
                            } else {
                                false
                            }
                        }) {
                            saw_group_shape = true;
                            if !cand_out_delims.iter().any(|x| x.as_slice() == d) {
                                cand_out_delims.push(d.to_vec());
                            }
                        }
                    }
                }
            }
        }
        if saw_group_shape {
            for d_in in &cand_in_delims {
                for d_out in &cand_out_delims {
                    for def_agg in 0..=3u8 {
                        let mut lp = LinePipeProg::default_plain();
                        lp.source_file_pos = has_file_pos;
                        lp.missing_file_err = missing_file_err.clone();
                        lp.out_file_flag = out_file_flag.clone();
                        lp.rec_mode = 2;
                        lp.in_delim = d_in.clone();
                        lp.out_delim = d_out.clone();
                        lp.trim_cols = true;
                        lp.group_key_col = 0;
                        lp.group_val_col = 1;
                        lp.group_default_agg = def_agg;

                        // Check flag-free obs first
                        let ff_ok = obs.iter().all(|(i, o)| {
                            let (b, _, _) = parse_flags_general(&i.argv, &vfs_all, true);
                            if !b.is_empty() || o.exit_code != 0 { return true; }
                            eval_line_pipe(&lp, i) == *o
                        });
                        if !ff_ok {
                            continue;
                        }
                        // Now assign bool flags (rev_flag or group_agg_flags)
                        let mut rev_f: Option<String> = None;
                        let mut agg_fs: Vec<(String, u8)> = Vec::new();
                        let bflags_clean: Vec<String> = bool_flags
                            .iter()
                            .filter(|f| out_file_flag.as_deref() != Some(f.as_str()))
                            .cloned()
                            .collect();
                        // Try single-flag or small combos
                        let mut tried_rev: Vec<Option<String>> = vec![None];
                        for bf in &bflags_clean {
                            tried_rev.push(Some(bf.clone()));
                        }
                        for rf in tried_rev {
                            let rem: Vec<String> = bflags_clean
                                .iter()
                                .filter(|f| rf.as_deref() != Some(f.as_str()))
                                .cloned()
                                .collect();
                            // Assign each remaining flag to agg 0..3 (or keep competing hypotheses if unobserved so EIG probes it!)
                            let mut agg_combos: Vec<Vec<(String, u8)>> = vec![Vec::new()];
                            let mut all_matched = true;
                            for f in &rem {
                                let f_obs: Vec<&(Input, Output)> = obs
                                    .iter()
                                    .filter(|(i, o)| o.exit_code == 0 && parse_flags_general(&i.argv, &vfs_all, true).0.contains(f))
                                    .collect();
                                let mut opts_for_f: Vec<Option<u8>> = Vec::new();
                                if f_obs.is_empty() {
                                    // Unobserved flag: propose competing roles (Count=1, Max=2, Min=3, None) for EIG!
                                    opts_for_f.push(Some(1));
                                    opts_for_f.push(Some(2));
                                    opts_for_f.push(Some(3));
                                    opts_for_f.push(None);
                                } else {
                                    for a in 0..=3u8 {
                                        let mut tp = lp.clone();
                                        tp.rev_mode = if rf.is_some() { 2 } else { 0 };
                                        tp.rev_flag = rf.clone();
                                        tp.group_agg_flags = vec![(f.clone(), a)];
                                        if f_obs.iter().all(|(i, o)| eval_line_pipe(&tp, i) == *o) {
                                            opts_for_f.push(Some(a));
                                            break;
                                        }
                                    }
                                }
                                if opts_for_f.is_empty() {
                                    all_matched = false;
                                    break;
                                }
                                let mut next_ac = Vec::new();
                                for cur in &agg_combos {
                                    for opt_a in &opts_for_f {
                                        let mut nc = cur.clone();
                                        if let Some(a) = opt_a {
                                            nc.push((f.clone(), *a));
                                        }
                                        next_ac.push(nc);
                                        if next_ac.len() >= 12 { break; }
                                    }
                                    if next_ac.len() >= 12 { break; }
                                }
                                agg_combos = next_ac;
                            }
                            if all_matched {
                                rev_f = rf;
                                for cur_aggs in agg_combos {
                                    agg_fs = cur_aggs;
                                    let mut fin = lp.clone();
                                    fin.rev_mode = if rev_f.is_some() { 2 } else { 0 };
                                    fin.rev_flag = rev_f.clone();
                                    fin.group_agg_flags = agg_fs.clone();
                                    let prog = Prog::LinePipe(fin);
                                    if count_exact_matches(&prog, obs) == obs.len() && !cands.contains(&prog) {
                                        cands.push(prog);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // --- SUB-FAMILY 3: Delimited Record Filter & Projection Pipeline ---
    {
        let delims: &[&[u8]] = &[b",", b":", b";", b"|", b"\t", b"="];
        // Detect candidate input delimiters from examples/obs stdin/files
        let mut in_delims: Vec<Vec<u8>> = Vec::new();
        for x in examples.iter().chain(obs.iter().map(|(i, _)| i)) {
            let il = split_lines_lossless(&x.stdin);
            for &d in delims {
                if !il.is_empty() && il.iter().filter(|l| split_on_bytes(l, d).len() >= 2).count() * 2 >= il.len() {
                    if !in_delims.iter().any(|v| v.as_slice() == d) {
                        in_delims.push(d.to_vec());
                    }
                }
            }
            for data in x.files.values() {
                let il = split_lines_lossless(data);
                for &d in delims {
                    if !il.is_empty() && il.iter().filter(|l| split_on_bytes(l, d).len() >= 2).count() * 2 >= il.len() {
                        if !in_delims.iter().any(|v| v.as_slice() == d) {
                            in_delims.push(d.to_vec());
                        }
                    }
                }
            }
        }

        if !in_delims.is_empty() && !obs.is_empty() {
            // Classify value flags by inspecting their observed values across examples & obs!
            let mut delim_vflag: Option<String> = None;
            let mut col_vflag: Option<String> = None;
            let mut num_vflag: Option<String> = None;
            let mut str_vflags: Vec<String> = Vec::new();

            for vf in &val_flags {
                if out_file_flag.as_deref() == Some(vf.as_str()) {
                    continue;
                }
                let mut vlist: Vec<String> = Vec::new();
                for x in examples.iter().chain(obs.iter().map(|(i, _)| i)) {
                    let (_, vals, _) = parse_flags_general(&x.argv, &[vf.as_str()], true);
                    if let Some(v) = vals.get(vf) {
                        vlist.push(v.clone());
                    }
                }
                if vlist.is_empty() { continue; }
                if vlist.iter().all(|v| v.len() == 1 && !v.as_bytes()[0].is_ascii_alphanumeric()) {
                    delim_vflag = Some(vf.clone());
                } else if vlist.iter().all(|v| parse_i64_str(v).is_some()) {
                    // Could be col_flag (1..5) OR num_filt_flag (threshold)!
                    // Disambiguate later by testing BOTH roles!
                    let rprobs = net.predict_flag_roles(&pred.z, vf, pred.confidence);
                    if rprobs[18] > rprobs[19] && col_vflag.is_none() {
                        col_vflag = Some(vf.clone());
                    } else if num_vflag.is_none() {
                        num_vflag = Some(vf.clone());
                    }
                } else {
                    str_vflags.push(vf.clone());
                }
            }

            // Collect all integer value flags so we can test both col_flag and num_filt_flag roles
            let int_vflags_rec: Vec<String> = val_flags
                .iter()
                .filter(|vf| {
                    out_file_flag.as_deref() != Some(vf.as_str())
                        && delim_vflag.as_deref() != Some(vf.as_str())
                        && examples.iter().chain(obs.iter().map(|(i, _)| i)).any(|x| {
                            let (_, vals, _) = parse_flags_general(&x.argv, &[vf.as_str()], true);
                            vals.get(*vf).and_then(|s| parse_i64_str(s)).is_some()
                        })
                })
                .cloned()
                .collect();

            // Analytic column projection & output delimiter discovery from exit-0 obs!
            for d_in in &in_delims {
                let mut proj_cands: Vec<(Vec<usize>, Vec<u8>)> = Vec::new();
                // Inspect first non-empty exit-0 observation
                for (inp, out) in obs {
                    if out.exit_code != 0 { continue; }
                    let Some((ib, ob)) = get_pipe_io_bytes(inp, out, &vfs_all, has_file_pos, &out_file_flag) else { continue; };
                    let il = split_lines_lossless(&ib);
                    let ol = split_lines_lossless(&ob);
                    if il.is_empty() || ol.is_empty() { continue; }
                    let (_, vals, _) = parse_flags_general(&inp.argv, &vfs_all, true);
                    let cur_d = flag_val(&vals, &delim_vflag)
                        .map(|s| s.as_bytes().to_vec())
                        .unwrap_or_else(|| d_in.clone());
                    // Try matching ol[0] against single column or 2-column join with out_delim!
                    let first_o = &ol[0];
                    for l in &il {
                        let cols: Vec<Vec<u8>> = split_on_bytes(l, &cur_d)
                            .into_iter()
                            .map(|c| trim_ascii_bytes(&c).to_vec())
                            .collect();
                        if cols.len() < 2 { continue; }
                        // Single column match
                        for ci in 0..cols.len() {
                            if cols[ci] == *first_o {
                                let pair = (vec![ci], Vec::new());
                                if !proj_cands.contains(&pair) {
                                    proj_cands.push(pair);
                                }
                            }
                        }
                        // Two-column join match across output delims
                        for &od in delims {
                            if let Some((oa, ob_part)) = split_once_bytes(first_o, od) {
                                for c0 in 0..cols.len() {
                                    for c1 in 0..cols.len() {
                                        if cols[c0] == oa && cols[c1] == ob_part {
                                            let pair = (vec![c0, c1], od.to_vec());
                                            if !proj_cands.contains(&pair) {
                                                proj_cands.push(pair);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if proj_cands.is_empty() {
                    proj_cands.push((vec![0], Vec::new()));
                }

                // Determine numeric column indices in input (candidates for num_filt_col / sort_key_col)
                let mut num_cols: Vec<usize> = Vec::new();
                for (inp, _) in obs {
                    let il = split_lines_lossless(&inp.stdin);
                    if let Some(l0) = il.first() {
                        let cols = split_on_bytes(l0, d_in);
                        for (ci, c) in cols.iter().enumerate() {
                            if parse_i64_bytes(c).is_some() && !num_cols.contains(&ci) {
                                num_cols.push(ci);
                            }
                        }
                    }
                }

                let rec_bflags: Vec<String> = bool_flags
                    .iter()
                    .filter(|f| !val_flags.contains(*f) || (out_file_flag.as_deref() != Some(f.as_str()) && delim_vflag.as_deref() != Some(f.as_str()) && !int_vflags_rec.contains(*f) && !str_vflags.contains(*f)))
                    .cloned()
                    .collect();

                // Build candidate record pipelines and verify against ALL obs!
                for (pcols, od) in proj_cands.iter().take(6) {
                    // Case A: Field-cut style (single col with col_flag, optional delim_flag, substr_flag, invert_flag, count_flag)
                    if pcols.len() == 1 {
                        let mut cf_opts: Vec<Option<String>> = vec![None];
                        for iv in &int_vflags_rec { cf_opts.push(Some(iv.clone())); }
                        let mut sf_opts: Vec<Option<String>> = vec![None];
                        for sv in &str_vflags { sf_opts.push(Some(sv.clone())); }

                        for cf in &cf_opts {
                            for sf in &sf_opts {
                                let mut lp = LinePipeProg::default_plain();
                                lp.source_file_pos = has_file_pos;
                                lp.missing_file_err = missing_file_err.clone();
                                lp.out_file_flag = out_file_flag.clone();
                                lp.rec_mode = 1;
                                lp.in_delim = d_in.clone();
                                lp.in_delim_flag = delim_vflag.clone();
                                lp.proj_cols = pcols.clone();
                                lp.col_flag = cf.clone();
                                lp.substr_flag = sf.clone();

                                // Try assigning invert_flag and count_flag from rec_bflags
                                let mut inv_opts: Vec<Option<String>> = vec![None];
                                let mut cnt_opts: Vec<Option<String>> = vec![None];
                                for bf in &rec_bflags {
                                    inv_opts.push(Some(bf.clone()));
                                    cnt_opts.push(Some(bf.clone()));
                                }
                                for invf in &inv_opts {
                                    for cntf in &cnt_opts {
                                        if invf.is_some() && invf == cntf { continue; }
                                        let mut tp = lp.clone();
                                        tp.invert_flag = invf.clone();
                                        if cntf.is_some() {
                                            tp.count_mode = 2;
                                            tp.count_flag = cntf.clone();
                                        }
                                        let prog = Prog::LinePipe(tp);
                                        if count_exact_matches(&prog, obs) == obs.len() && !cands.contains(&prog) {
                                            cands.push(prog);
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Case B: Filter + Project style (num_filt_col >= thresh, optional prefix_col, sort_num_col, uniq, rev, out_file)
                    if pcols.len() >= 2 {
                        let mut nf_col_opts: Vec<Option<usize>> = vec![None];
                        for &nc in &num_cols { nf_col_opts.push(Some(nc)); }
                        let mut nf_flag_opts: Vec<Option<String>> = vec![None];
                        for iv in &int_vflags_rec { nf_flag_opts.push(Some(iv.clone())); }
                        let mut pf_opts: Vec<(Option<usize>, Option<String>)> = vec![(None, None)];
                        for sv in &str_vflags {
                            for pc in 0..3usize {
                                pf_opts.push((Some(pc), Some(sv.clone())));
                            }
                        }

                        for &nfc in &nf_col_opts {
                            let def_thresh_opts: &[Option<i64>] = if nfc.is_some() {
                                &[None, Some(0)]
                            } else {
                                &[None]
                            };
                            for &def_th in def_thresh_opts {
                                for nff in &nf_flag_opts {
                                    if nfc.is_none() && nff.is_some() { continue; }
                                    for (pcol, pflg) in &pf_opts {
                                        // Try assigning sort_flag (num_col or lex), uniq_flag, rev_flag from rec_bflags
                                        let mut sort_opts: Vec<(u8, Option<String>)> = vec![(0, None)];
                                        let mut uniq_opts: Vec<(u8, Option<String>)> = vec![(0, None)];
                                        let mut rev_opts: Vec<(u8, Option<String>)> = vec![(0, None)];
                                        for bf in &rec_bflags {
                                            if nfc.is_some() {
                                                sort_opts.push((4, Some(bf.clone())));
                                            }
                                            sort_opts.push((2, Some(bf.clone())));
                                            uniq_opts.push((2, Some(bf.clone())));
                                            rev_opts.push((2, Some(bf.clone())));
                                        }
                                        for (sm, sf) in &sort_opts {
                                            for (um, uf) in &uniq_opts {
                                                if sf.is_some() && sf == uf { continue; }
                                                for (rm, rf) in &rev_opts {
                                                    if rf.is_some() && (rf == sf || rf == uf) { continue; }
                                                    let mut lp = LinePipeProg::default_plain();
                                                    lp.source_file_pos = has_file_pos;
                                                    lp.missing_file_err = missing_file_err.clone();
                                                    lp.out_file_flag = out_file_flag.clone();
                                                    lp.drop_empty = true;
                                                    lp.rec_mode = 1;
                                                    lp.in_delim = d_in.clone();
                                                    lp.trim_cols = true;
                                                    lp.out_delim = od.clone();
                                                    lp.proj_cols = pcols.clone();
                                                    lp.num_filt_col = nfc;
                                                    lp.num_filt_default = def_th;
                                                    lp.num_filt_flag = nff.clone();
                                                    lp.prefix_col = *pcol;
                                                    lp.prefix_flag = pflg.clone();
                                                    lp.sort_mode = *sm;
                                                    lp.sort_flag = sf.clone();
                                                    lp.sort_key_col = nfc.unwrap_or(0);
                                                    lp.uniq_mode = *um;
                                                    lp.uniq_flag = uf.clone();
                                                    lp.rev_mode = *rm;
                                                    lp.rev_flag = rf.clone();
                                                    let prog = Prog::LinePipe(lp);
                                                    if count_exact_matches(&prog, obs) == obs.len() && !cands.contains(&prog) {
                                                        cands.push(prog);
                                                        if cands.len() >= 36 {
                                                            return cands;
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
            }
        }
    }

    cands
}

// ---------- STATEFUL FILE-BACKED SYNTHESIZERS ----------

fn infer_state_file_and_flag(
    examples: &[Input],
    obs: &[(Input, Output)],
    all_flags: &[String],
) -> (Option<String>, Option<String>) {
    let mut path_flag: Option<String> = None;
    let mut path_counts: BTreeMap<String, usize> = BTreeMap::new();

    // Scan every flag token in obs to detect path override flags like "-f alt.kv"
    let mut cand_flags: BTreeSet<String> = BTreeSet::new();
    for f in all_flags {
        cand_flags.insert(f.clone());
    }
    for (inp, _) in obs {
        for a in inp.argv.iter().skip(1) {
            if looks_like_flag(a) {
                cand_flags.insert(a.clone());
            }
        }
    }
    for vf in &cand_flags {
        for (inp, out) in obs {
            let (_, vals, _) = parse_flags_general(&inp.argv, &[vf.as_str()], false);
            if let Some(p) = vals.get(vf) {
                if out.files.contains_key(p) || inp.files.contains_key(p) {
                    path_flag = Some(vf.clone());
                }
            }
        }
    }
    let vfs: Vec<&str> = path_flag.iter().map(|s| s.as_str()).collect();
    for (inp, out) in obs {
        let (_, vals, _) = parse_flags_general(&inp.argv, &vfs, false);
        let override_p = flag_val(&vals, &path_flag);
        for (k, v) in &out.files {
            if Some(k.as_str()) != override_p && inp.files.get(k) != Some(v) {
                *path_counts.entry(k.clone()).or_insert(0) += 3;
            }
        }
        for k in inp.files.keys() {
            if Some(k.as_str()) != override_p {
                *path_counts.entry(k.clone()).or_insert(0) += 1;
            }
        }
    }
    for ex in examples {
        for k in ex.files.keys() {
            *path_counts.entry(k.clone()).or_insert(0) += 1;
        }
    }
    let best = path_counts.into_iter().max_by_key(|(_, c)| *c).map(|(k, _)| k);
    (best, path_flag)
}

fn synth_state_kv_candidates(
    examples: &[Input],
    obs: &[(Input, Output)],
    pred: &NeuralPred,
    mem: &MemoryStore,
) -> Vec<Prog> {
    let net = &mem.net;
    let mut cands = Vec::new();
    let (_, val_flags, mut subcmds) = discover_cli_vocab(examples, obs);
    let (Some(path_default), path_flag) = infer_state_file_and_flag(examples, obs, &val_flags) else {
        return cands;
    };
    let vfs: Vec<&str> = path_flag.iter().map(|s| s.as_str()).collect();

    // Detect delimiter & whether values are integers from file contents
    let delims: &[&[u8]] = &[b"=", b":", b"\t", b",", b"|"];
    let mut delim_hits: BTreeMap<Vec<u8>, usize> = BTreeMap::new();
    let mut int_val_hits = 0usize;
    let mut str_val_hits = 0usize;
    let mut all_sorted = true;

    let mut scan_file = |data: &[u8]| {
        let ls = split_lines_lossless(data);
        if ls.is_empty() { return; }
        for &d in delims {
            let matched: Vec<(Vec<u8>, Vec<u8>)> = ls.iter().filter_map(|l| split_once_bytes(l, d)).collect();
            if !matched.is_empty() && matched.len() == ls.len() {
                *delim_hits.entry(d.to_vec()).or_insert(0) += matched.len();
                if matched.len() >= 2 && !matched.windows(2).all(|w| w[0].0 <= w[1].0) {
                    all_sorted = false;
                }
                for (_, v) in &matched {
                    if parse_i64_bytes(v).is_some() {
                        int_val_hits += 1;
                    } else {
                        str_val_hits += 1;
                    }
                }
            }
        }
    };
    for ex in examples {
        if let Some(d) = ex.files.get(&path_default) { scan_file(d); }
    }
    for (inp, out) in obs {
        let (_, vals, _) = parse_flags_general(&inp.argv, &vfs, false);
        let p = flag_val(&vals, &path_flag).unwrap_or(path_default.as_str());
        if let Some(d) = inp.files.get(p) { scan_file(d); }
        if let Some(d) = out.files.get(p) { scan_file(d); }
    }
    let Some((delim, _)) = delim_hits.into_iter().max_by_key(|(_, c)| *c) else {
        return cands;
    };
    let val_is_int = int_val_hits > 0 && str_val_hits == 0;

    // Determine subcmd_dispatch vs single direct action (like rec_add / rec_get)
    // If all examples/obs have distinct arg1 values that appear as keys in the KV file, it's direct action!
    let mut arg1_as_key = 0usize;
    for ex in examples {
        let (_, _, pos) = parse_flags_general(&ex.argv, &vfs, false);
        if let Some(a0) = pos.first() {
            if let Some(d) = ex.files.get(&path_default) {
                for l in split_lines_lossless(d) {
                    if let Some((k, _)) = split_once_bytes(&l, &delim) {
                        if k == a0.as_bytes() {
                            arg1_as_key += 1;
                        }
                    }
                }
            }
        }
    }
    let subcmd_dispatch = subcmds.len() >= 2 && arg1_as_key == 0;
    if !subcmd_dispatch {
        subcmds = vec![String::new()];
    }

    // Group obs by subcommand
    let mut by_cmd: BTreeMap<String, Vec<(Input, Output)>> = BTreeMap::new();
    for s in &subcmds {
        by_cmd.insert(s.clone(), Vec::new());
    }
    let mut bad_cmd_errs = Vec::new();
    for (inp, out) in obs {
        let (_, _, pos) = parse_flags_general(&inp.argv, &vfs, false);
        let key = if subcmd_dispatch {
            pos.first().cloned().unwrap_or_default()
        } else {
            String::new()
        };
        if by_cmd.contains_key(&key) {
            by_cmd.get_mut(&key).unwrap().push((inp.clone(), out.clone()));
        } else if out.exit_code > 0 {
            bad_cmd_errs.push((key.into_bytes(), out.exit_code, out.stderr.clone()));
        }
    }
    let bad_cmd_err = induce_err_template(&bad_cmd_errs);

    // Intra-executable missing-key error sharing across 1-arg commands (e.g. get & del/rm share the same template!)
    let mut shared_miss_errs = Vec::new();
    for (inp, out) in obs {
        if out.exit_code > 0 {
            let (_, _, pos) = parse_flags_general(&inp.argv, &vfs, false);
            let args = if subcmd_dispatch { pos.get(1..).unwrap_or(&[]) } else { &pos[..] };
            if args.len() == 1 {
                shared_miss_errs.push((args[0].as_bytes().to_vec(), out.exit_code, out.stderr.clone()));
            }
        }
    }
    let shared_m_err = induce_err_template(&shared_miss_errs)
        .or_else(|| learned_err_prior(mem, pred, 6, 3));

    // For each command, synthesize exact matching KvCmd candidates!
    let mut cmd_choices: Vec<(String, Vec<KvCmd>)> = Vec::new();
    for cmd_name in &subcmds {
        let cobs = by_cmd.get(cmd_name).unwrap();
        let mut opts: Vec<KvCmd> = Vec::new();

        // Collect command-specific error observations
        let mut miss_errs = Vec::new();
        let mut under_errs = Vec::new();
        let mut bad_val_errs = Vec::new();
        let mut bad_int_errs = Vec::new();
        let mut arity_errs = Vec::new();
        for (inp, out) in cobs {
            if out.exit_code <= 0 { continue; }
            let (_, _, pos) = parse_flags_general(&inp.argv, &vfs, false);
            let args = if subcmd_dispatch { pos.get(1..).unwrap_or(&[]) } else { &pos[..] };
            if args.len() == 1 {
                miss_errs.push((args[0].as_bytes().to_vec(), out.exit_code, out.stderr.clone()));
            } else if args.len() == 2 {
                if let Some(v) = parse_i64_str(&args[1]) {
                    if v <= 0 {
                        bad_val_errs.push((args[1].as_bytes().to_vec(), out.exit_code, out.stderr.clone()));
                    } else {
                        under_errs.push((args[0].as_bytes().to_vec(), out.exit_code, out.stderr.clone()));
                    }
                } else {
                    bad_int_errs.push((args[1].as_bytes().to_vec(), out.exit_code, out.stderr.clone()));
                }
            } else {
                arity_errs.push((Vec::new(), out.exit_code, out.stderr.clone()));
            }
        }
        let m_err = induce_err_template(&miss_errs).or_else(|| shared_m_err.clone());
        let u_err = induce_err_template(&under_errs);
        let bv_err = induce_err_template(&bad_val_errs);
        let bi_err = induce_err_template(&bad_int_errs);
        let a_err = induce_err_template(&arity_errs);

        // Candidate KvCmd variants to test (only propose default_zero Get when values are integers!)
        let mut all_variants = vec![
            KvCmd::InitEmpty,
            KvCmd::Put(a_err.clone()),
            KvCmd::Get(m_err.clone(), false, a_err.clone()),
            KvCmd::Del(m_err.clone(), a_err.clone()),
            KvCmd::ListPairs(delim.clone()),
            KvCmd::ListKeys,
            KvCmd::Count,
        ];
        if val_is_int {
            all_variants.push(KvCmd::Get(m_err.clone(), true, a_err.clone()));
            all_variants.push(KvCmd::SumVals);
            all_variants.push(KvCmd::AddInt(true, false, bv_err.clone(), bi_err.clone()));
            all_variants.push(KvCmd::AddInt(true, true, bv_err.clone(), bi_err.clone()));
            all_variants.push(KvCmd::AddInt(false, false, bv_err.clone(), bi_err.clone()));
            all_variants.push(KvCmd::SubInt(true, false, false, bv_err.clone(), u_err.clone(), bi_err.clone()));
            all_variants.push(KvCmd::SubInt(true, true, true, bv_err.clone(), u_err.clone(), bi_err.clone()));
            all_variants.push(KvCmd::SubInt(true, false, true, bv_err.clone(), u_err.clone(), bi_err.clone()));
        }

        if cobs.is_empty() {
            // Unobserved command! Use example arity + neural flag_head to prioritize!
            let ex_arity: Option<usize> = examples.iter().find_map(|ex| {
                let (_, _, pos) = parse_flags_general(&ex.argv, &vfs, false);
                if subcmd_dispatch {
                    if pos.first().map(|s| s.as_str()) == Some(cmd_name.as_str()) {
                        Some(pos.len() - 1)
                    } else {
                        None
                    }
                } else {
                    Some(pos.len())
                }
            });
            let rprobs = net.predict_flag_roles(&pred.z, cmd_name, pred.confidence);
            let mut scored: Vec<(f32, KvCmd)> = Vec::new();
            for v in all_variants {
                let expected_a = match &v {
                    KvCmd::InitEmpty | KvCmd::ListPairs(_) | KvCmd::ListKeys | KvCmd::Count | KvCmd::SumVals => 0,
                    KvCmd::Get(..) | KvCmd::Del(..) => 1,
                    KvCmd::Put(_) | KvCmd::AddInt(..) | KvCmd::SubInt(..) => 2,
                };
                if let Some(ea) = ex_arity {
                    if ea != expected_a { continue; }
                }
                if !val_is_int && matches!(v, KvCmd::AddInt(..) | KvCmd::SubInt(..) | KvCmd::SumVals) {
                    continue;
                }
                let role = match &v {
                    KvCmd::InitEmpty => 27,
                    KvCmd::Put(_) => 28,
                    KvCmd::Get(..) => 29,
                    KvCmd::Del(..) => 30,
                    KvCmd::ListPairs(_) => 31,
                    KvCmd::ListKeys => 32,
                    KvCmd::Count => 33,
                    KvCmd::AddInt(..) => 34,
                    KvCmd::SubInt(..) => 35,
                    KvCmd::SumVals => 36,
                };
                scored.push((rprobs[role], v));
            }
            scored.sort_by(|a, b| b.0.total_cmp(&a.0));
            for (_, v) in scored.into_iter().take(2) {
                opts.push(v);
            }
        } else {
            for v in all_variants {
                let tp = StateKvProg {
                    path_default: path_default.clone(),
                    path_flag: path_flag.clone(),
                    delim: delim.clone(),
                    sorted: all_sorted,
                    val_is_int,
                    subcmd_dispatch,
                    cmds: vec![(cmd_name.clone(), v.clone())],
                    bad_cmd_err: bad_cmd_err.clone(),
                };
                if cobs.iter().all(|(i, o)| eval_state_kv(&tp, i) == *o) {
                    opts.push(v);
                }
            }
        }
        if opts.is_empty() {
            return cands;
        }
        cmd_choices.push((cmd_name.clone(), opts));
    }

    // Build top joint combinations (including sorted=true and sorted=false if undecided!)
    let mut combos: Vec<Vec<(String, KvCmd)>> = vec![Vec::new()];
    for (cname, opts) in &cmd_choices {
        let mut next = Vec::new();
        for c in &combos {
            for o in opts.iter().take(2) {
                let mut nc = c.clone();
                nc.push((cname.clone(), o.clone()));
                next.push(nc);
                if next.len() >= 12 { break; }
            }
            if next.len() >= 12 { break; }
        }
        combos = next;
    }

    for cmds in combos {
        for &sorted in if all_sorted { &[true, false][..] } else { &[false][..] } {
            let p = Prog::StateKv(StateKvProg {
                path_default: path_default.clone(),
                path_flag: path_flag.clone(),
                delim: delim.clone(),
                sorted,
                val_is_int,
                subcmd_dispatch,
                cmds: cmds.clone(),
                bad_cmd_err: bad_cmd_err.clone(),
            });
            if obs.is_empty() || count_exact_matches(&p, obs) == obs.len() {
                if !cands.contains(&p) {
                    cands.push(p);
                }
            }
        }
    }
    cands
}

fn synth_state_seq_candidates(
    examples: &[Input],
    obs: &[(Input, Output)],
    pred: &NeuralPred,
    net: &TesseraNet,
) -> Vec<Prog> {
    let mut cands = Vec::new();
    let (_, val_flags, mut subcmds) = discover_cli_vocab(examples, obs);
    let (Some(path_default), path_flag) = infer_state_file_and_flag(examples, obs, &val_flags) else {
        return cands;
    };
    let vfs: Vec<&str> = path_flag.iter().map(|s| s.as_str()).collect();

    // Detect if lines inside state file have a pair delimiter (for event-log append/sum/prune!)
    let mut pair_delim: Option<Vec<u8>> = None;
    let mut lines_are_ints = false;
    let delims: &[&[u8]] = &[b"|", b":", b",", b"\t", b"="];
    for x in examples.iter().chain(obs.iter().map(|(i, _)| i)) {
        if let Some(d) = x.files.get(&path_default) {
            let ls = split_lines_lossless(d);
            if !ls.is_empty() {
                if ls.iter().all(|l| parse_i64_bytes(l).is_some()) {
                    lines_are_ints = true;
                }
                for &dl in delims {
                    if ls.iter().all(|l| split_once_bytes(l, dl).is_some()) {
                        pair_delim = Some(dl.to_vec());
                        break;
                    }
                }
            }
        }
    }
    for (_, out) in obs {
        if let Some(d) = out.files.get(&path_default) {
            let ls = split_lines_lossless(d);
            if !ls.is_empty() {
                if ls.iter().all(|l| parse_i64_bytes(l).is_some()) {
                    lines_are_ints = true;
                }
                for &dl in delims {
                    if ls.iter().all(|l| split_once_bytes(l, dl).is_some()) {
                        pair_delim = Some(dl.to_vec());
                        break;
                    }
                }
            }
        }
    }

    // Subcommand dispatch vs direct multi-exe action
    let mut arg1_in_file_key = false;
    if let Some(ref dl) = pair_delim {
        for ex in examples {
            let (_, _, pos) = parse_flags_general(&ex.argv, &vfs, false);
            if let Some(a0) = pos.first() {
                if let Some(d) = ex.files.get(&path_default) {
                    for l in split_lines_lossless(d) {
                        if let Some((k, _)) = split_once_bytes(&l, dl) {
                            if k == a0.as_bytes() {
                                arg1_in_file_key = true;
                            }
                        }
                    }
                }
            }
        }
    }
    let subcmd_dispatch = subcmds.len() >= 2 && !arg1_in_file_key;
    if !subcmd_dispatch {
        subcmds = vec![String::new()];
    }

    let mut by_cmd: BTreeMap<String, Vec<(Input, Output)>> = BTreeMap::new();
    for s in &subcmds {
        by_cmd.insert(s.clone(), Vec::new());
    }
    let mut bad_cmd_errs = Vec::new();
    for (inp, out) in obs {
        let (_, _, pos) = parse_flags_general(&inp.argv, &vfs, false);
        let key = if subcmd_dispatch {
            pos.first().cloned().unwrap_or_default()
        } else {
            String::new()
        };
        if by_cmd.contains_key(&key) {
            by_cmd.get_mut(&key).unwrap().push((inp.clone(), out.clone()));
        } else if out.exit_code > 0 {
            bad_cmd_errs.push((key.into_bytes(), out.exit_code, out.stderr.clone()));
        }
    }
    let bad_cmd_err = induce_err_template(&bad_cmd_errs);

    // Share empty-sequence error template across 0-arg commands within the same executable!
    let mut shared_empty_errs = Vec::new();
    for (inp, out) in obs {
        if out.exit_code > 0 {
            let (_, _, pos) = parse_flags_general(&inp.argv, &vfs, false);
            let args = if subcmd_dispatch { pos.get(1..).unwrap_or(&[]) } else { &pos[..] };
            if args.is_empty() {
                shared_empty_errs.push((Vec::new(), out.exit_code, out.stderr.clone()));
            }
        }
    }
    let shared_e_err = induce_err_template(&shared_empty_errs);

    let mut cmd_choices: Vec<(String, Vec<SeqCmd>)> = Vec::new();
    for cmd_name in &subcmds {
        let cobs = by_cmd.get(cmd_name).unwrap();
        let mut empty_errs = Vec::new();
        let mut bad_int_errs = Vec::new();
        for (inp, out) in cobs {
            if out.exit_code <= 0 { continue; }
            let (_, _, pos) = parse_flags_general(&inp.argv, &vfs, false);
            let args = if subcmd_dispatch { pos.get(1..).unwrap_or(&[]) } else { &pos[..] };
            if args.is_empty() {
                empty_errs.push((Vec::new(), out.exit_code, out.stderr.clone()));
            } else {
                bad_int_errs.push((args[0].as_bytes().to_vec(), out.exit_code, out.stderr.clone()));
            }
        }
        let e_err = induce_err_template(&empty_errs).or_else(|| shared_e_err.clone());
        let bi_err = induce_err_template(&bad_int_errs);

        let mut variants = vec![
            SeqCmd::PushBack(lines_are_ints, bi_err.clone()),
            SeqCmd::PushBack(false, bi_err.clone()),
            SeqCmd::PopBack(e_err.clone()),
            SeqCmd::PopFront(e_err.clone()),
            SeqCmd::PeekBack(e_err.clone()),
            SeqCmd::PeekFront(e_err.clone()),
            SeqCmd::DupBack(e_err.clone()),
            SeqCmd::BinOpBack(0, e_err.clone()),
            SeqCmd::BinOpBack(1, e_err.clone()),
            SeqCmd::BinOpBack(2, e_err.clone()),
            SeqCmd::Dump,
            SeqCmd::Len,
            SeqCmd::Clear,
        ];
        if let Some(ref dl) = pair_delim {
            variants.push(SeqCmd::PushPair(dl.clone(), true, bi_err.clone()));
            variants.push(SeqCmd::PushPair(dl.clone(), false, bi_err.clone()));
            variants.push(SeqCmd::FilterSumByKey(dl.clone()));
            variants.push(SeqCmd::PruneByKey(dl.clone()));
        }

        let mut opts = Vec::new();
        if cobs.is_empty() {
            let ex_arity: Option<usize> = examples.iter().find_map(|ex| {
                let (_, _, pos) = parse_flags_general(&ex.argv, &vfs, false);
                if subcmd_dispatch {
                    if pos.first().map(|s| s.as_str()) == Some(cmd_name.as_str()) {
                        Some(pos.len() - 1)
                    } else { None }
                } else { Some(pos.len()) }
            });
            let rprobs = net.predict_flag_roles(&pred.z, cmd_name, pred.confidence);
            let mut scored: Vec<(f32, SeqCmd)> = Vec::new();
            for v in variants {
                let ea = match &v {
                    SeqCmd::PushBack(..) | SeqCmd::FilterSumByKey(_) | SeqCmd::PruneByKey(_) => 1,
                    SeqCmd::PushPair(..) => 2,
                    _ => 0,
                };
                if let Some(a) = ex_arity {
                    if a != ea { continue; }
                }
                let role = match &v {
                    SeqCmd::Clear => 27,
                    SeqCmd::PushBack(..) | SeqCmd::PushPair(..) => 37,
                    SeqCmd::PopBack(_) | SeqCmd::PopFront(_) | SeqCmd::PruneByKey(_) => 38,
                    SeqCmd::PeekBack(_) | SeqCmd::PeekFront(_) => 39,
                    SeqCmd::Dump => 31,
                    SeqCmd::Len => 33,
                    SeqCmd::FilterSumByKey(_) => 36,
                    SeqCmd::DupBack(_) | SeqCmd::BinOpBack(..) => 34,
                };
                scored.push((rprobs[role], v));
            }
            scored.sort_by(|a, b| b.0.total_cmp(&a.0));
            for (_, v) in scored.into_iter().take(2) {
                opts.push(v);
            }
        } else {
            for v in variants {
                let tp = StateSeqProg {
                    path_default: path_default.clone(),
                    path_flag: path_flag.clone(),
                    subcmd_dispatch,
                    cmds: vec![(cmd_name.clone(), v.clone())],
                    bad_cmd_err: bad_cmd_err.clone(),
                };
                if cobs.iter().all(|(i, o)| eval_state_seq(&tp, i) == *o) {
                    opts.push(v);
                }
            }
        }
        if opts.is_empty() {
            return cands;
        }
        cmd_choices.push((cmd_name.clone(), opts));
    }

    let mut combos: Vec<Vec<(String, SeqCmd)>> = vec![Vec::new()];
    for (cname, opts) in &cmd_choices {
        let mut next = Vec::new();
        for c in &combos {
            for o in opts.iter().take(2) {
                let mut nc = c.clone();
                nc.push((cname.clone(), o.clone()));
                next.push(nc);
                if next.len() >= 12 { break; }
            }
            if next.len() >= 12 { break; }
        }
        combos = next;
    }
    for cmds in combos {
        let p = Prog::StateSeq(StateSeqProg {
            path_default: path_default.clone(),
            path_flag: path_flag.clone(),
            subcmd_dispatch,
            cmds,
            bad_cmd_err: bad_cmd_err.clone(),
        });
        if obs.is_empty() || count_exact_matches(&p, obs) == obs.len() {
            if !cands.contains(&p) {
                cands.push(p);
            }
        }
    }
    cands
}

fn synth_state_vault_candidates(examples: &[Input], obs: &[(Input, Output)]) -> Vec<Prog> {
    let mut cands = Vec::new();
    // Detect prefix/suffix pattern from files containing '/' whose suffix matches an argv token!
    let mut prefix_opt: Option<String> = None;
    let mut suffix_opt: Option<String> = None;
    let mut subcmd_set: BTreeSet<String> = BTreeSet::new();

    for x in examples.iter().chain(obs.iter().map(|(i, _)| i)) {
        if let Some(a1) = x.argv.get(1) {
            if !looks_like_flag(a1) { subcmd_set.insert(a1.clone()); }
        }
        if let Some(a2) = x.argv.get(2) {
            for k in x.files.keys() {
                if let Some(pos) = k.find(a2.as_str()) {
                    if pos > 0 && k.as_bytes()[pos - 1] == b'/' {
                        prefix_opt = Some(k[..pos].to_string());
                        suffix_opt = Some(k[pos + a2.len()..].to_string());
                    }
                }
            }
        }
    }
    for (inp, out) in obs {
        if let Some(a2) = inp.argv.get(2) {
            for k in out.files.keys() {
                if !inp.files.contains_key(k) {
                    if let Some(pos) = k.find(a2.as_str()) {
                        if pos > 0 && k.as_bytes()[pos - 1] == b'/' {
                            prefix_opt = Some(k[..pos].to_string());
                            suffix_opt = Some(k[pos + a2.len()..].to_string());
                        }
                    }
                }
            }
        }
    }
    let (Some(prefix), Some(suffix)) = (prefix_opt, suffix_opt) else {
        return cands;
    };
    let subcmds: Vec<String> = subcmd_set.into_iter().collect();
    if subcmds.is_empty() {
        return cands;
    }

    let mut by_cmd: BTreeMap<String, Vec<(Input, Output)>> = BTreeMap::new();
    for s in &subcmds { by_cmd.insert(s.clone(), Vec::new()); }
    let mut bad_errs = Vec::new();
    for (inp, out) in obs {
        let c = inp.argv.get(1).cloned().unwrap_or_default();
        if let Some(v) = by_cmd.get_mut(&c) {
            v.push((inp.clone(), out.clone()));
        } else if out.exit_code > 0 {
            bad_errs.push((c.into_bytes(), out.exit_code, out.stderr.clone()));
        }
    }
    let bad_cmd_err = induce_err_template(&bad_errs);

    let mut cmds: Vec<(String, VaultCmd)> = Vec::new();
    for cname in &subcmds {
        let cobs = by_cmd.get(cname).unwrap();
        let mut miss_errs = Vec::new();
        let mut yes_b = b"yes\n".to_vec();
        let mut no_b = b"no\n".to_vec();
        for (inp, out) in cobs {
            if out.exit_code > 0 {
                let k = inp.argv.get(2).map(|s| s.as_bytes().to_vec()).unwrap_or_default();
                miss_errs.push((k, out.exit_code, out.stderr.clone()));
            } else if let Some(k) = inp.argv.get(2) {
                let fk = format!("{}{}{}", prefix, k, suffix);
                if inp.files.contains_key(&fk) && out.files == inp.files && Some(&out.stdout) != inp.files.get(&fk) {
                    yes_b = out.stdout.clone();
                } else if !inp.files.contains_key(&fk) && out.files == inp.files && !out.stdout.is_empty() {
                    no_b = out.stdout.clone();
                }
            }
        }
        let m_err = induce_err_template(&miss_errs);
        let variants = vec![
            VaultCmd::WriteStdin,
            VaultCmd::Read(m_err.clone()),
            VaultCmd::Remove(m_err.clone()),
            VaultCmd::ListKeys,
            VaultCmd::Exists(yes_b, no_b),
        ];
        let mut picked = None;
        for v in variants {
            let tp = StateVaultProg {
                prefix: prefix.clone(),
                suffix: suffix.clone(),
                subcmd_dispatch: true,
                cmds: vec![(cname.clone(), v.clone())],
                bad_cmd_err: bad_cmd_err.clone(),
            };
            if cobs.iter().all(|(i, o)| eval_state_vault(&tp, i) == *o) {
                picked = Some(v);
                break;
            }
        }
        if let Some(v) = picked {
            cmds.push((cname.clone(), v));
        } else {
            return cands;
        }
    }
    let p = Prog::StateVault(StateVaultProg {
        prefix,
        suffix,
        subcmd_dispatch: true,
        cmds,
        bad_cmd_err,
    });
    if obs.is_empty() || count_exact_matches(&p, obs) == obs.len() {
        cands.push(p);
    }
    cands
}

fn synth_state_fsm_candidates(examples: &[Input], obs: &[(Input, Output)]) -> Vec<Prog> {
    let mut cands = Vec::new();
    let (_, val_flags, subcmds) = discover_cli_vocab(examples, obs);
    if subcmds.len() < 2 {
        return cands;
    }
    // Check if all examples take 0 extra args after subcmd
    if !examples.iter().all(|ex| ex.argv.len() <= 2) {
        return cands;
    }
    let (Some(path_default), _) = infer_state_file_and_flag(examples, obs, &val_flags) else {
        return cands;
    };

    // Inspect state file: expects 2 lines k1<d>str and k2<d>int
    let mut state_key = String::new();
    let mut count_key = String::new();
    let mut delim = b"=".to_vec();
    let mut found_schema = false;
    let mut scan_fsm = |d: &[u8]| {
        if found_schema { return; }
        let ls = split_lines_lossless(d);
        if ls.len() == 2 {
            for &dl in &[b"=".as_slice(), b":".as_slice()] {
                if let (Some((k0, v0)), Some((k1, v1))) = (split_once_bytes(&ls[0], dl), split_once_bytes(&ls[1], dl)) {
                    if parse_i64_bytes(&v0).is_none() && parse_i64_bytes(&v1).is_some() {
                        state_key = bytes_to_lossy_str(&k0);
                        count_key = bytes_to_lossy_str(&k1);
                        delim = dl.to_vec();
                        found_schema = true;
                        break;
                    }
                }
            }
        }
    };
    for ex in examples {
        if let Some(d) = ex.files.get(&path_default) { scan_fsm(d); }
    }
    for (_, out) in obs {
        if let Some(d) = out.files.get(&path_default) { scan_fsm(d); }
    }
    if !found_schema {
        return cands;
    }

    let parse_state_pair = |fs: &Files, def_s: &str, def_c: i64| -> (String, i64) {
        let mut st = def_s.to_string();
        let mut ct = def_c;
        if let Some(d) = fs.get(&path_default) {
            for l in split_lines_lossless(d) {
                if let Some((k, v)) = split_once_bytes(&l, &delim) {
                    if k == state_key.as_bytes() { st = bytes_to_lossy_str(&v); }
                    if k == count_key.as_bytes() {
                        if let Some(n) = parse_i64_bytes(&v) { ct = n; }
                    }
                }
            }
        }
        (st, ct)
    };

    // Infer init_state and init_count from a status call on empty files (if observed)
    let mut init_state = "idle".to_string();
    let mut init_count = 0i64;
    let mut status_sep = b":".to_vec();
    for (inp, out) in obs {
        if out.exit_code == 0 && !out.stdout.is_empty() && !inp.files.contains_key(&path_default) {
            let trimmed = trim_ascii_bytes(&out.stdout);
            for &sp in &[b":".as_slice(), b"=".as_slice(), b" ".as_slice(), b"\t".as_slice()] {
                if let Some((s0, c0)) = split_once_bytes(trimmed, sp) {
                    if let Some(n) = parse_i64_bytes(&c0) {
                        init_state = bytes_to_lossy_str(&s0);
                        init_count = n;
                        status_sep = sp.to_vec();
                        break;
                    }
                }
            }
        }
    }

    let mut by_cmd: BTreeMap<String, Vec<(Input, Output)>> = BTreeMap::new();
    for s in &subcmds { by_cmd.insert(s.clone(), Vec::new()); }
    for (inp, out) in obs {
        let c = inp.argv.get(1).cloned().unwrap_or_default();
        if let Some(v) = by_cmd.get_mut(&c) { v.push((inp.clone(), out.clone())); }
    }

    let mut rules: Vec<(String, FsmCmd)> = Vec::new();
    for cname in &subcmds {
        let cobs = by_cmd.get(cname).unwrap();
        if cobs.is_empty() {
            rules.push((cname.clone(), FsmCmd::Transition(Vec::new(), None, 0, None, None)));
            continue;
        }
        // Check if Status command
        let is_status = cobs.iter().all(|(i, o)| o.exit_code == 0 && !o.stdout.is_empty() && o.files == i.files);
        if is_status {
            rules.push((cname.clone(), FsmCmd::Status(status_sep.clone())));
            continue;
        }
        // Induce transition rule from ok & rejected obs!
        let mut allowed_from: Vec<String> = Vec::new();
        let mut rejected_from: Vec<String> = Vec::new();
        let mut next_st: Option<String> = None;
        let mut delta = 0i64;
        let mut reset_c: Option<i64> = None;
        let mut rej_errs = Vec::new();
        let mut same_state_changed = false;

        for (inp, out) in cobs {
            let (bs, bc) = parse_state_pair(&inp.files, &init_state, init_count);
            if out.exit_code == 0 {
                if !allowed_from.contains(&bs) { allowed_from.push(bs.clone()); }
                let (as_, ac) = parse_state_pair(&out.files, &init_state, init_count);
                if as_ != bs {
                    next_st = Some(as_);
                    same_state_changed = true;
                } else if next_st.is_none() {
                    next_st = Some(as_);
                }
                if ac == 0 && bc != 0 {
                    reset_c = Some(0);
                } else if ac != bc {
                    delta = ac - bc;
                }
            } else {
                if !rejected_from.contains(&bs) { rejected_from.push(bs.clone()); }
                rej_errs.push((Vec::new(), out.exit_code, out.stderr.clone()));
            }
        }
        // If no rejections observed and it looks like a reset (sets count=0), allow from any state!
        let guard_states = if rejected_from.is_empty() && reset_c.is_some() {
            Vec::new()
        } else {
            allowed_from
        };
        let _ = same_state_changed;
        let rej_err = induce_err_template(&rej_errs);
        rules.push((
            cname.clone(),
            FsmCmd::Transition(guard_states, next_st, delta, reset_c, rej_err),
        ));
    }

    let p = Prog::StateFsm(StateFsmProg {
        path_default,
        state_key,
        count_key,
        delim,
        init_state,
        init_count,
        cmds: rules,
        bad_cmd_err: None,
    });
    if obs.is_empty() || count_exact_matches(&p, obs) == obs.len() {
        cands.push(p);
    }
    cands
}

// =========================================================================
// SECTION 6: CONTINUAL MEMORY STORE & WAKE-SLEEP CONSOLIDATION
// =========================================================================

struct EpisodicProto {
    exe_name: String,
    family: u8,
    op_mask: u32,
    x_static: Vec<f32>,
    embed: Vec<f32>,
    prog: Prog,
}
impl Clone for EpisodicProto {
    fn clone(&self) -> Self {
        Self {
            exe_name: self.exe_name.clone(),
            family: self.family,
            op_mask: self.op_mask,
            x_static: self.x_static.clone(),
            embed: self.embed.clone(),
            prog: self.prog.clone(),
        }
    }
}
impl EpisodicProto {
    fn write(&self, w: &mut BinWriter) {
        w.str(&self.exe_name);
        w.u8(self.family);
        w.u32(self.op_mask);
        w.u32(self.x_static.len() as u32);
        for &v in &self.x_static {
            let q = (v.max(-4.0).min(4.0) * 8000.0) as i16;
            w.u8((q & 0xff) as u8);
            w.u8(((q >> 8) & 0xff) as u8);
        }
        w.u32(self.embed.len() as u32);
        for &v in &self.embed {
            let q = (v.max(-4.0).min(4.0) * 8000.0) as i16;
            w.u8((q & 0xff) as u8);
            w.u8(((q >> 8) & 0xff) as u8);
        }
        write_prog(&self.prog, w);
    }
    fn read(r: &mut BinReader) -> Option<Self> {
        let exe_name = r.str()?;
        let family = r.u8()?;
        let op_mask = r.u32()?;
        let ns = r.u32()? as usize;
        if ns != STATIC_DIM { return None; }
        let mut x_static = Vec::with_capacity(ns);
        for _ in 0..ns {
            let lo = r.u8()? as u16;
            let hi = r.u8()? as u16;
            x_static.push(((lo | (hi << 8)) as i16 as f32) / 8000.0);
        }
        let ne = r.u32()? as usize;
        if ne != HIDDEN_DIM { return None; }
        let mut embed = Vec::with_capacity(ne);
        for _ in 0..ne {
            let lo = r.u8()? as u16;
            let hi = r.u8()? as u16;
            embed.push(((lo | (hi << 8)) as i16 as f32) / 8000.0);
        }
        let prog = read_prog(r)?;
        Some(Self { exe_name, family, op_mask, x_static, embed, prog })
    }
}

// Learned compositional macro: records recurring (flag/subcmd -> role) and pipeline stage patterns acquired from experience
struct LearnedMacro {
    family: u8,
    op_mask: u32,
    support: u32,
    flag_roles: Vec<(String, u8)>,
}
impl LearnedMacro {
    fn write(&self, w: &mut BinWriter) {
        w.u8(self.family);
        w.u32(self.op_mask);
        w.u32(self.support);
        w.u32(self.flag_roles.len() as u32);
        for (s, r) in &self.flag_roles {
            w.str(s);
            w.u8(*r);
        }
    }
    fn read(r: &mut BinReader) -> Option<Self> {
        let family = r.u8()?;
        let op_mask = r.u32()?;
        let support = r.u32()?;
        let n = r.u32()? as usize;
        if n > 64 { return None; }
        let mut flag_roles = Vec::with_capacity(n);
        for _ in 0..n {
            flag_roles.push((r.str()?, r.u8()?));
        }
        Some(Self { family, op_mask, support, flag_roles })
    }
}

struct MemoryStore {
    net: TesseraNet,
    protos: Vec<EpisodicProto>,
    macros: Vec<LearnedMacro>,
    replay: Vec<ReplaySample>,
    runs_seen: u32,
}

impl MemoryStore {
    fn empty(seed: u64) -> Self {
        Self {
            net: TesseraNet::new(seed),
            protos: Vec::new(),
            macros: Vec::new(),
            replay: Vec::new(),
            runs_seen: 0,
        }
    }

    fn load(raw: &[u8], seed: u64) -> Self {
        if raw.len() < 8 || &raw[0..4] != MEM_MAGIC {
            return Self::empty(seed);
        }
        let mut r = BinReader::new(&raw[4..]);
        let Some(runs_seen) = r.u32() else { return Self::empty(seed); };
        let Some(net) = TesseraNet::read(&mut r) else { return Self::empty(seed); };
        let Some(np) = r.u32() else { return Self::empty(seed); };
        if (np as usize) > MAX_PROTOS * 2 { return Self::empty(seed); }
        let mut protos = Vec::with_capacity(np as usize);
        for _ in 0..np {
            let Some(p) = EpisodicProto::read(&mut r) else { return Self::empty(seed); };
            protos.push(p);
        }
        let Some(nm) = r.u32() else { return Self::empty(seed); };
        if (nm as usize) > MAX_MACROS * 2 { return Self::empty(seed); }
        let mut macros = Vec::with_capacity(nm as usize);
        for _ in 0..nm {
            let Some(m) = LearnedMacro::read(&mut r) else { return Self::empty(seed); };
            macros.push(m);
        }
        let Some(nr) = r.u32() else { return Self::empty(seed); };
        if (nr as usize) > MAX_REPLAY * 2 { return Self::empty(seed); }
        let mut replay = Vec::with_capacity(nr as usize);
        for _ in 0..nr {
            let Some(s) = ReplaySample::read(&mut r) else { return Self::empty(seed); };
            replay.push(s);
        }
        Self { net, protos, macros, replay, runs_seen }
    }

    fn save(&self) -> Vec<u8> {
        let mut w = BinWriter::new();
        w.buf.extend_from_slice(MEM_MAGIC);
        w.u32(self.runs_seen);
        self.net.write(&mut w);
        w.u32(self.protos.len() as u32);
        for p in &self.protos { p.write(&mut w); }
        w.u32(self.macros.len() as u32);
        for m in &self.macros { m.write(&mut w); }
        w.u32(self.replay.len() as u32);
        for s in &self.replay { s.write(&mut w); }
        // Hard safety guard under 1 MiB (960 KiB cap)
        if w.buf.len() <= 960 * 1024 {
            return w.buf;
        }
        // Trim oldest replay samples if ever near limit
        let mut trimmed = BinWriter::new();
        trimmed.buf.extend_from_slice(MEM_MAGIC);
        trimmed.u32(self.runs_seen);
        self.net.write(&mut trimmed);
        let p_keep = self.protos.len().min(48);
        trimmed.u32(p_keep as u32);
        for p in &self.protos[self.protos.len() - p_keep..] { p.write(&mut trimmed); }
        trimmed.u32(self.macros.len().min(32) as u32);
        for m in self.macros.iter().take(32) { m.write(&mut trimmed); }
        let r_keep = self.replay.len().min(96);
        trimmed.u32(r_keep as u32);
        for s in &self.replay[self.replay.len() - r_keep..] { s.write(&mut trimmed); }
        trimmed.buf
    }

    fn max_similarity(&self, x_static: &[f32], _z: &[f32], _has_obs: bool) -> f32 {
        // Pure input-space structural similarity on [48..STATIC_DIM] (cannot suffer penultimate embedding collapse!)
        // Combine cosine similarity, L1 proximity, and CLI-token overlap [24..48].
        let mut best = 0.0f32;
        for p in &self.protos {
            let s_struct_cos = cosine_sim(&x_static[48..], &p.x_static[48..]).max(0.0);
            let mut l1 = 0.0f32;
            for i in 48..STATIC_DIM {
                l1 += (x_static[i] - p.x_static[i]).abs();
            }
            let s_l1 = (1.0 - l1 / 8.0).max(0.0);
            let s_tok = cosine_sim(&x_static[24..48], &p.x_static[24..48]).max(0.0);
            let s = (0.75 * s_struct_cos * s_l1 + 0.25 * s_tok * s_struct_cos).min(1.0);
            if s > best {
                best = s;
            }
        }
        best
    }

    fn record_solved_exe(
        &mut self,
        exe_name: &str,
        examples: &[Input],
        obs: &[(Input, Output)],
        prog: &Prog,
        queries_used: usize,
        n_exes_in_run: usize,
    ) {
        if matches!(prog, Prog::Fallback(_)) {
            return;
        }
        let x_static = extract_static_features(exe_name, examples, n_exes_in_run);
        let fam = prog_family(prog);
        let op_mask = prog_op_mask(prog);
        let flag_labels = prog_flag_labels(prog);
        let diff = (((1.0 + queries_used as f32).ln()) / 3.5).min(1.0);

        // Add multi-prefix replay samples (k = 0, k = 1, k = 2, k = all) so TesseraNet learns 0-shot and few-shot recognition!
        let mut prefixes: Vec<usize> = vec![0];
        if obs.len() >= 1 { prefixes.push(1); }
        if obs.len() >= 2 { prefixes.push(2); }
        if obs.len() >= 4 { prefixes.push(obs.len()); }
        for k in prefixes {
            let x_dyn = extract_dynamic_features(&obs[..k]);
            self.replay.push(ReplaySample {
                x_static: x_static.clone(),
                x_dyn,
                family: fam,
                op_mask,
                difficulty: diff,
                flag_labels: flag_labels.clone(),
            });
        }
        while self.replay.len() > MAX_REPLAY {
            self.replay.remove(0);
        }

        // Update learned symbolic macros (library compression)
        if let Some(m) = self.macros.iter_mut().find(|m| m.family == fam && m.op_mask == op_mask) {
            m.support += 1;
            for (tok, role) in &flag_labels {
                if !m.flag_roles.iter().any(|(t, r)| t == tok && r == role) && m.flag_roles.len() < 24 {
                    m.flag_roles.push((tok.clone(), *role));
                }
            }
        } else {
            self.macros.push(LearnedMacro {
                family: fam,
                op_mask,
                support: 1,
                flag_roles: flag_labels.clone(),
            });
            if self.macros.len() > MAX_MACROS {
                self.macros.sort_by(|a, b| b.support.cmp(&a.support));
                self.macros.truncate(MAX_MACROS);
            }
        }

        // Store or update episodic prototype
        let x_dyn_full = extract_dynamic_features(obs);
        let embed = self.net.embed_only(&x_static, &x_dyn_full);
        let proto = EpisodicProto {
            exe_name: exe_name.to_string(),
            family: fam,
            op_mask,
            x_static,
            embed,
            prog: prog.clone(),
        };
        if let Some(ex) = self.protos.iter_mut().find(|p| p.exe_name == exe_name) {
            *ex = proto;
        } else {
            self.protos.push(proto);
            while self.protos.len() > MAX_PROTOS {
                self.protos.remove(0);
            }
        }
    }

    fn sleep_consolidate(&mut self, seed: u64) {
        self.runs_seen = self.runs_seen.saturating_add(1);
        if ENABLE_NEURAL_GUIDANCE && !self.replay.is_empty() {
            self.net.train_on_replay(&self.replay, seed ^ (self.runs_seen as u64));
            // Refresh prototype embeddings under newly consolidated weights!
            let zero_dyn = vec![0.0f32; DYN_DIM];
            for p in &mut self.protos {
                p.embed = self.net.embed_only(&p.x_static, &zero_dyn);
            }
        }
    }
}

fn adapt_prototype_to_task(
    proto: &EpisodicProto,
    exe_name: &str,
    examples: &[Input],
    obs: &[(Input, Output)],
    pred: &NeuralPred,
    net: &TesseraNet,
) -> Vec<Prog> {
    let mut out = Vec::new();
    let (bool_flags, val_flags, subcmds) = discover_cli_vocab(examples, obs);

    // Only emit unadapted prototype directly on exact executable-name recall (never pollute foreign exes with mismatched commands/keys!)
    if proto.exe_name == exe_name {
        if obs.is_empty() || count_exact_matches(&proto.prog, obs) == obs.len() {
            out.push(proto.prog.clone());
        }
    }

    // Structural analogical adaptation for StateKv (rebind path, delim, val_is_int, and subcommands cleanly!)
    if let Prog::StateKv(ref kv) = proto.prog {
        let (path_opt, pflag) = infer_state_file_and_flag(examples, obs, &val_flags);
        if let Some(new_path) = path_opt {
            let mut new_delim = kv.delim.clone();
            let mut int_hits = 0usize;
            let mut str_hits = 0usize;
            let delims: &[&[u8]] = &[b"=", b":", b"\t", b",", b"|"];
            for x in examples.iter().chain(obs.iter().map(|(i, _)| i)) {
                if let Some(d) = x.files.get(&new_path) {
                    let ls = split_lines_lossless(d);
                    for &dl in delims {
                        if !ls.is_empty() && ls.iter().all(|l| split_once_bytes(l, dl).is_some()) {
                            new_delim = dl.to_vec();
                            for l in &ls {
                                if let Some((_, v)) = split_once_bytes(l, dl) {
                                    if parse_i64_bytes(&v).is_some() { int_hits += 1; } else { str_hits += 1; }
                                }
                            }
                            break;
                        }
                    }
                }
            }
            let new_val_is_int = if int_hits + str_hits > 0 {
                int_hits > 0 && str_hits == 0
            } else {
                kv.val_is_int
            };
            if kv.subcmd_dispatch && !subcmds.is_empty() {
                let mut adapted_cmds: Vec<(String, KvCmd)> = Vec::new();
                for sc in &subcmds {
                    let ex_arity: Option<usize> = examples.iter().find_map(|ex| {
                        let (_, _, pos) = parse_flags_general(&ex.argv, &[], false);
                        if pos.first().map(|s| s.as_str()) == Some(sc.as_str()) {
                            Some(pos.len() - 1)
                        } else { None }
                    });
                    // Exact command name match in prototype (only if compatible with new_val_is_int and arity!)
                    if let Some((_, c)) = kv.cmds.iter().find(|(n, _)| n == sc) {
                        let compat = new_val_is_int || !matches!(c, KvCmd::AddInt(..) | KvCmd::SubInt(..) | KvCmd::SumVals);
                        if compat {
                            let c2 = match c {
                                KvCmd::ListPairs(_) => KvCmd::ListPairs(new_delim.clone()),
                                KvCmd::Get(e, _, a) => KvCmd::Get(e.clone(), new_val_is_int && matches!(c, KvCmd::Get(_, true, _)), a.clone()),
                                other => other.clone(),
                            };
                            adapted_cmds.push((sc.clone(), c2));
                            continue;
                        }
                    }
                    if ENABLE_NEURAL_GUIDANCE && pred.confidence > 0.2 {
                        let rprobs = net.predict_flag_roles(&pred.z, sc, pred.confidence);
                        let mut best_r = 28usize;
                        let mut best_p = -1.0f32;
                        for r in 27..=36usize {
                            if !new_val_is_int && (r == 34 || r == 35 || r == 36) {
                                continue;
                            }
                            let ra = match r {
                                27 | 31 | 32 | 33 | 36 => 0,
                                29 | 30 => 1,
                                _ => 2,
                            };
                            if let Some(ea) = ex_arity {
                                if ea != ra { continue; }
                            }
                            if rprobs[r] > best_p {
                                best_p = rprobs[r];
                                best_r = r;
                            }
                        }
                        let mapped = match best_r {
                            27 => KvCmd::InitEmpty,
                            28 => KvCmd::Put(None),
                            29 => KvCmd::Get(None, false, None),
                            30 => KvCmd::Del(None, None),
                            31 => KvCmd::ListPairs(new_delim.clone()),
                            32 => KvCmd::ListKeys,
                            33 => KvCmd::Count,
                            34 => KvCmd::AddInt(true, false, None, None),
                            35 => KvCmd::SubInt(true, false, false, None, None, None),
                            _ => KvCmd::SumVals,
                        };
                        adapted_cmds.push((sc.clone(), mapped));
                    }
                }
                if adapted_cmds.len() == subcmds.len() {
                    let adapted = Prog::StateKv(StateKvProg {
                        path_default: new_path,
                        path_flag: pflag,
                        delim: new_delim,
                        sorted: kv.sorted,
                        val_is_int: new_val_is_int,
                        subcmd_dispatch: true,
                        cmds: adapted_cmds,
                        bad_cmd_err: kv.bad_cmd_err.clone(),
                    });
                    if obs.is_empty() || count_exact_matches(&adapted, obs) == obs.len() {
                        if !out.contains(&adapted) {
                            out.push(adapted);
                        }
                    }
                }
            }
        }
    }

    // Structural adaptation for LinePipe (strip foreign flags & unknown_flag_err, keep matching flags, adapt base_case!)
    if let Prog::LinePipe(ref lp) = proto.prog {
        let has_file = examples
            .iter()
            .any(|ex| ex.argv.iter().skip(1).any(|a| !looks_like_flag(a) && (ex.files.contains_key(a) || looks_like_path(a))));
        let mut base = lp.clone();
        base.source_file_pos = has_file;
        base.unknown_flag_err = None;
        // Strip flags from the foreign prototype that do NOT appear in the current executable's vocabulary!
        let keep_f = |f: &Option<String>| -> Option<String> {
            match f {
                Some(s) if bool_flags.contains(s) => Some(s.clone()),
                _ => None,
            }
        };
        if base.sort_mode == 2 { base.sort_flag = keep_f(&base.sort_flag); if base.sort_flag.is_none() { base.sort_mode = 0; } }
        if base.uniq_mode == 2 { base.uniq_flag = keep_f(&base.uniq_flag); if base.uniq_flag.is_none() { base.uniq_mode = 0; } }
        if base.rev_mode == 2 { base.rev_flag = keep_f(&base.rev_flag); if base.rev_flag.is_none() { base.rev_mode = 0; } }
        if base.num_mode == 2 { base.num_flag = keep_f(&base.num_flag); if base.num_flag.is_none() { base.num_mode = 0; } }
        if base.count_mode == 2 { base.count_flag = keep_f(&base.count_flag); if base.count_flag.is_none() { base.count_mode = 0; } }
        base.upper_flag = keep_f(&base.upper_flag);
        base.lower_flag = keep_f(&base.lower_flag);

        for &bcase in &[base.base_case, 0u8] {
            let mut adapted = base.clone();
            adapted.base_case = bcase;
            let p = Prog::LinePipe(adapted);
            if obs.is_empty() || count_exact_matches(&p, obs) == obs.len() {
                if !out.contains(&p) {
                    out.push(p);
                }
            }
        }
    }

    out
}

fn score_hypothesis(
    prog: &Prog,
    exe_name: &str,
    pred: &NeuralPred,
    mem: &MemoryStore,
) -> f32 {
    let mut s = -0.35 * prog_mdl(prog);

    // Exact executable name bonus if memory has an identical solved executable (symbolic recall!)
    if let Some(ep) = mem.protos.iter().find(|p| p.exe_name == exe_name) {
        if ep.prog == *prog {
            s += 4.5;
        }
    }

    if ENABLE_NEURAL_GUIDANCE && pred.confidence > 0.01 {
        let fam = prog_family(prog) as usize;
        let op_mask = prog_op_mask(prog);
        let flabels = prog_flag_labels(prog);

        // 1. Family log-likelihood ratio vs uniform (positive when neural net favors this family!)
        let fam_llr = (pred.family_probs[fam].max(1e-3) * (NUM_FAMILIES as f32)).ln();
        // 2. Op mask log-likelihood ratio vs 0.5
        let mut op_llr = 0.0f32;
        for k in 0..NUM_OPS {
            let p = pred.op_probs[k].max(0.02).min(0.98);
            if ((op_mask >> k) & 1) == 1 {
                op_llr += (p * 2.0).ln();
            } else {
                op_llr += ((1.0 - p) * 2.0).ln();
            }
        }
        op_llr /= 8.0;
        // 3. Flag / subcommand role log-likelihood ratio vs uniform (REWARDS binding neural-predicted flags!)
        let mut fl_llr = 0.0f32;
        for (tok, role) in &flabels {
            let rp = mem.net.predict_flag_roles(&pred.z, tok, pred.confidence);
            let lr = (rp[*role as usize].max(1e-3) * (NUM_FLAG_ROLES as f32)).ln();
            fl_llr += lr.max(-2.5).min(3.5);
        }
        if !flabels.is_empty() {
            fl_llr = fl_llr / (flabels.len() as f32).sqrt();
        }
        // 4. Prototype similarity bonus for matching structural family
        let mut proto_sim = 0.0f32;
        for ep in &mem.protos {
            if ep.family as usize == fam {
                let sim = cosine_sim(&pred.z, &ep.embed).max(0.0);
                if sim > proto_sim {
                    proto_sim = sim;
                }
            }
        }
        s += pred.confidence * (2.2 * fam_llr + 0.8 * op_llr + 1.1 * fl_llr + 1.0 * proto_sim);
    }
    s
}

fn synthesize_version_space(
    exe_name: &str,
    examples: &[Input],
    obs: &[(Input, Output)],
    mem: &MemoryStore,
    n_exes_in_run: usize,
) -> (Vec<(Prog, f32)>, NeuralPred) {
    let x_static = extract_static_features(exe_name, examples, n_exes_in_run);
    let x_dyn = extract_dynamic_features(obs);
    let raw_z = mem.net.embed_only(&x_static, &x_dyn);
    let max_sim = mem.max_similarity(&x_static, &raw_z, !obs.is_empty());
    let pred = mem.net.predict(&x_static, &x_dyn, max_sim);

    let mut raw_cands: Vec<Prog> = Vec::new();
    let mut push_uniq = |p: Prog, vec: &mut Vec<Prog>| {
        if !vec.contains(&p) {
            vec.push(p);
        }
    };

    // 1. Exact executable recall from memory (highest priority at 0-shot & 1-shot!)
    if let Some(ep) = mem.protos.iter().find(|p| p.exe_name == exe_name) {
        for ap in adapt_prototype_to_task(ep, exe_name, examples, obs, &pred, &mem.net) {
            push_uniq(ap, &mut raw_cands);
        }
    }

    // 2. Neural-retrieved top-K analogical prototypes (when neural guidance is ON and memory non-empty!)
    if ENABLE_NEURAL_GUIDANCE && !mem.protos.is_empty() && pred.confidence > 0.15 {
        let mut ranked_p: Vec<(f32, usize)> = mem
            .protos
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let sim = 0.55 * cosine_sim(&pred.z, &p.embed) + 0.45 * cosine_sim(&x_static, &p.x_static);
                (sim, i)
            })
            .collect();
        ranked_p.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (sim, idx) in ranked_p.into_iter().take(4) {
            if sim > 0.35 {
                for ap in adapt_prototype_to_task(&mem.protos[idx], exe_name, examples, obs, &pred, &mem.net) {
                    push_uniq(ap, &mut raw_cands);
                }
            }
        }
    }

    // 3. Run all general symbolic family synthesizers (ordered by neural family prior, ALWAYS keeping full diversity!)
    let mut fam_order: Vec<(usize, f32)> = (0..NUM_FAMILIES)
        .map(|i| (i, pred.family_probs[i]))
        .collect();
    fam_order.sort_by(|a, b| b.1.total_cmp(&a.1));

    let mut ran_pipe = false;
    for (fam, _) in fam_order {
        match fam {
            0 => {
                for p in synth_codec_candidates(examples, obs, &pred, mem) {
                    push_uniq(p, &mut raw_cands);
                }
            }
            1 | 2 | 3 => {
                if !ran_pipe {
                    ran_pipe = true;
                    for p in synth_line_pipe_candidates(examples, obs, &pred, &mem.net) {
                        push_uniq(p, &mut raw_cands);
                    }
                }
            }
            4 => {
                for p in synth_int_stream_candidates(examples, obs, &pred, &mem.net) {
                    push_uniq(p, &mut raw_cands);
                }
            }
            5 => {
                for p in synth_argv_math_candidates(examples, obs, &pred, mem) {
                    push_uniq(p, &mut raw_cands);
                }
            }
            6 => {
                for p in synth_state_kv_candidates(examples, obs, &pred, mem) {
                    push_uniq(p, &mut raw_cands);
                }
            }
            7 => {
                for p in synth_state_seq_candidates(examples, obs, &pred, &mem.net) {
                    push_uniq(p, &mut raw_cands);
                }
            }
            8 => {
                for p in synth_state_vault_candidates(examples, obs) {
                    push_uniq(p, &mut raw_cands);
                }
            }
            9 => {
                for p in synth_state_fsm_candidates(examples, obs) {
                    push_uniq(p, &mut raw_cands);
                }
            }
            _ => {}
        }
    }

    // Online Bayesian Falsification Gate: if observations eliminated all families predicted by TesseraNet,
    // attenuate confidence immediately to prevent negative transfer on unrelated experience!
    let mut pred = pred;
    if ENABLE_NEURAL_GUIDANCE && !obs.is_empty() && !raw_cands.is_empty() && pred.confidence > 0.05 {
        let mut consistent_fams = [false; NUM_FAMILIES];
        for p in &raw_cands {
            consistent_fams[prog_family(p) as usize] = true;
        }
        let mut mass = 0.0f32;
        for f in 0..NUM_FAMILIES {
            if consistent_fams[f] {
                mass += pred.family_probs[f];
            }
        }
        if mass < 0.35 {
            let ratio = (mass / 0.35).max(0.0);
            pred.confidence *= ratio * ratio;
        }
    }

    // Score & rank every consistent hypothesis
    let mut scored: Vec<(Prog, f32)> = raw_cands
        .into_iter()
        .map(|p| {
            let sc = score_hypothesis(&p, exe_name, &pred, mem);
            (p, sc)
        })
        .collect();
    scored.sort_by(|a, b| b.1.total_cmp(&a.1));
    if scored.len() > 48 {
        scored.truncate(48);
    }

    // If no 100%-consistent structured hypothesis found yet, build a clean fallback
    if scored.is_empty() {
        let def_out = obs
            .iter()
            .find(|(_, o)| o.exit_code == 0)
            .map(|(_, o)| o.clone())
            .unwrap_or_default();
        let fb = Prog::Fallback(FallbackProg {
            default_out: def_out,
            echo_stdin: obs.is_empty(),
            table: obs.to_vec(),
        });
        scored.push((fb, -50.0));
    }

    (scored, pred)
}

// =========================================================================
// SECTION 7: ACTIVE EXPERIMENTATION & NEURAL-WEIGHTED EIG PROBE SELECTION
// =========================================================================

fn generate_probe_pool(
    exe_name: &str,
    examples: &[Input],
    obs: &[(Input, Output)],
    shared_files_pool: &[Files],
    pred: &NeuralPred,
) -> Vec<Input> {
    let mut pool: Vec<Input> = Vec::new();
    let mut seen: BTreeSet<u64> = BTreeSet::new();

    let mut add_probe = |req: Input| {
        if let Some(clean) = sanitize_request(&req) {
            let mut h = fnv1a_bytes(clean.argv.join("\x1f").as_bytes());
            h ^= fnv1a_bytes(&clean.stdin).rotate_left(17);
            for (k, v) in &clean.files {
                h ^= fnv1a_bytes(k.as_bytes()).rotate_left(7);
                h ^= fnv1a_bytes(v).rotate_left(29);
            }
            // Skip already-observed exact inputs!
            if obs.iter().any(|(oi, _)| oi == &clean) {
                return;
            }
            if seen.insert(h) {
                pool.push(clean);
            }
        }
    };

    // 1. All provided examples
    for ex in examples {
        add_probe(ex.clone());
    }

    let (bool_flags, val_flags, subcmds) = discover_cli_vocab(examples, obs);
    let mut vfs_s: Vec<&str> = val_flags.iter().map(|s| s.as_str()).collect();
    vfs_s.sort();
    vfs_s.dedup();

    // 2. High-entropy compact diagnostic probes for stdin / pipeline / codec tools
    let has_stdin = examples.iter().any(|e| !e.stdin.is_empty());
    if has_stdin {
        let stdin_looks_int = examples.iter().any(|e| {
            let s = bytes_to_lossy_str(&e.stdin);
            let ts: Vec<&str> = s.split_whitespace().collect();
            !ts.is_empty() && ts.iter().all(|t| t.parse::<i64>().is_ok())
        });
        let diag_lines = if stdin_looks_int {
            b"7\n-2\n15\n4\n".to_vec()
        } else {
            b"  Beta \n\n alpha \nBeta\n alpha\n".to_vec()
        };
        add_probe(Input {
            argv: vec![exe_name.to_string()],
            stdin: diag_lines.clone(),
            files: Files::new(),
        });
        // Combined bool flags probe (skip when stdin_looks_int since flags are mutually exclusive modes!)
        let pure_bf: Vec<String> = bool_flags
            .iter()
            .filter(|f| !val_flags.contains(*f))
            .cloned()
            .collect();
        if pure_bf.len() >= 2 && !stdin_looks_int {
            let mut argv = vec![exe_name.to_string()];
            for bf in pure_bf.iter().take(5) {
                argv.push(bf.clone());
            }
            add_probe(Input {
                argv,
                stdin: diag_lines.clone(),
                files: Files::new(),
            });
        }
        // Single-flag isolation probes on rich diagnostic stdin!
        // Skip sending raw text diag_lines to decode-like flags (flags whose example stdin is hex/RLE!)
        for bf in pure_bf.iter().take(6) {
            let bf_looks_hex_or_rle = examples.iter().any(|e| {
                e.argv.contains(bf)
                    && !e.stdin.is_empty()
                    && (decode_hex_bytes(&e.stdin).is_some()
                        || (e.stdin.len() >= 2 && e.stdin[0].is_ascii_digit() && !e.stdin.contains(&b'\n')))
            });
            if !bf_looks_hex_or_rle {
                add_probe(Input {
                    argv: vec![exe_name.to_string(), bf.clone()],
                    stdin: diag_lines.clone(),
                    files: Files::new(),
                });
                if let Some(ex0) = examples.iter().find(|e| !e.stdin.is_empty()) {
                    add_probe(Input {
                        argv: vec![exe_name.to_string(), bf.clone()],
                        stdin: ex0.stdin.clone(),
                        files: Files::new(),
                    });
                }
            }
        }
        // Flag-ablation probes: take multi-flag examples and drop one flag at a time
        for ex in examples {
            if ex.argv.len() >= 3 && !ex.stdin.is_empty() {
                add_probe(Input {
                    argv: vec![exe_name.to_string()],
                    stdin: ex.stdin.clone(),
                    files: ex.files.clone(),
                });
            }
        }
        // Rich byte-codec diagnostic probe (7 distinct bytes -> recovers repeating XOR up to period 6, add-shift, Caesar in 1 call!)
        let codec_probe = b"aAzZ19!".to_vec();
        add_probe(Input {
            argv: vec![exe_name.to_string()],
            stdin: codec_probe.clone(),
            files: Files::new(),
        });
        // RLE diagnostic probe
        add_probe(Input {
            argv: vec![exe_name.to_string()],
            stdin: b"aaabbc".to_vec(),
            files: Files::new(),
        });
        // Integer stream diagnostic probe (includes negative, duplicates, unsorted)
        let int_probe = b"7\n-2\n15\n4\n".to_vec();
        let stdin_looks_int = examples.iter().any(|e| {
            let s = bytes_to_lossy_str(&e.stdin);
            let ts: Vec<&str> = s.split_whitespace().collect();
            !ts.is_empty() && ts.iter().all(|t| t.parse::<i64>().is_ok())
        });
        if stdin_looks_int {
            add_probe(Input {
                argv: vec![exe_name.to_string()],
                stdin: int_probe.clone(),
                files: Files::new(),
            });
            for bf in pure_bf.iter().take(6) {
                add_probe(Input {
                    argv: vec![exe_name.to_string(), bf.clone()],
                    stdin: int_probe.clone(),
                    files: Files::new(),
                });
                // Empty stdin error probe for numeric stats
                add_probe(Input {
                    argv: vec![exe_name.to_string(), bf.clone()],
                    stdin: Vec::new(),
                    files: Files::new(),
                });
            }
        }
        // Bad-decode error probe for codec tools (if we have a decode-like flag)
        for bf in &pure_bf {
            if bf == "-d" || examples.iter().any(|e| e.argv.contains(bf) && decode_hex_bytes(&e.stdin).is_some()) {
                add_probe(Input {
                    argv: vec![exe_name.to_string(), bf.clone()],
                    stdin: b"zz1\n".to_vec(),
                    files: Files::new(),
                });
            }
        }
        // Delimited-record variation probes (varying threshold/column/delim)
        if let Some(ex_d) = examples.iter().find(|e| e.stdin.contains(&b',') || e.stdin.contains(&b';') || e.stdin.contains(&b':')) {
            add_probe(Input {
                argv: vec![exe_name.to_string()],
                stdin: ex_d.stdin.clone(),
                files: Files::new(),
            });
            // Also probe with negative values in CSV if applicable
            if ex_d.stdin.contains(&b',') {
                add_probe(Input {
                    argv: vec![exe_name.to_string()],
                    stdin: b"a,-3,x\nb,0,y\nc,14,z\nd,6,w\n".to_vec(),
                    files: Files::new(),
                });
            }
        }
    }

    // 3. Missing-file & unknown-flag probes (when examples show file args or flags)
    let uses_files = examples
        .iter()
        .any(|e| e.argv.iter().skip(1).any(|a| !looks_like_flag(a) && (e.files.contains_key(a) || looks_like_path(a))));
    if uses_files {
        add_probe(Input {
            argv: vec![exe_name.to_string(), "missing_probe_file.dat".to_string()],
            stdin: Vec::new(),
            files: Files::new(),
        });
    }
    if !bool_flags.is_empty() && has_stdin {
        add_probe(Input {
            argv: vec![exe_name.to_string(), "-Z".to_string()],
            stdin: b"a\n".to_vec(),
            files: Files::new(),
        });
    }

    // 4. Argv integer probes (linearly independent points + quadratic/modular points + arity/parse/guard errors!)
    let int_arities: Vec<usize> = examples
        .iter()
        .filter_map(|e| {
            let (_, _, pos) = parse_flags_general(&e.argv, &[], false);
            if !pos.is_empty() && pos.iter().all(|s| parse_i64_str(s).is_some()) {
                Some(pos.len())
            } else {
                None
            }
        })
        .collect();
    if let Some(&arity) = int_arities.first() {
        if arity == 2 {
            let pts: &[(&str, &str)] = &[
                ("0", "0"),
                ("1", "0"),
                ("0", "1"),
                ("3", "2"),
                ("7", "5"),
                ("11", "4"),
                ("-3", "6"),
                ("13", "9"),
                ("19", "3"),
            ];
            for &(a, b) in pts {
                add_probe(Input {
                    argv: vec![exe_name.to_string(), a.to_string(), b.to_string()],
                    stdin: Vec::new(),
                    files: Files::new(),
                });
                for bf in bool_flags.iter().take(2) {
                    add_probe(Input {
                        argv: vec![exe_name.to_string(), bf.clone(), a.to_string(), b.to_string()],
                        stdin: Vec::new(),
                        files: Files::new(),
                    });
                }
            }
            // Arity & parse error probes
            add_probe(Input {
                argv: vec![exe_name.to_string(), "1".to_string()],
                stdin: Vec::new(),
                files: Files::new(),
            });
            add_probe(Input {
                argv: vec![exe_name.to_string(), "bad".to_string(), "2".to_string()],
                stdin: Vec::new(),
                files: Files::new(),
            });
        } else if arity == 3 {
            let pts: &[(&str, &str, &str)] = &[
                ("3", "-50", "50"),
                ("8", "-50", "50"),
                ("-20", "0", "10"),
                ("40", "0", "10"),
                ("5", "10", "2"),
            ];
            for &(a, b, c) in pts {
                add_probe(Input {
                    argv: vec![exe_name.to_string(), a.to_string(), b.to_string(), c.to_string()],
                    stdin: Vec::new(),
                    files: Files::new(),
                });
            }
            add_probe(Input {
                argv: vec![exe_name.to_string(), "1".to_string(), "2".to_string()],
                stdin: Vec::new(),
                files: Files::new(),
            });
            add_probe(Input {
                argv: vec![exe_name.to_string(), "x".to_string(), "1".to_string(), "2".to_string()],
                stdin: Vec::new(),
                files: Files::new(),
            });
        }
    }

    // 5. Stateful & Chained-Sequence Probes!
    // Collect latest non-empty file states produced by observations (and shared across multi-exe runs!)
    let mut state_snapshots: Vec<Files> = Vec::new();
    for (_, out) in obs.iter().rev() {
        if !out.files.is_empty() && state_snapshots.len() < 4 {
            if !state_snapshots.contains(&out.files) {
                state_snapshots.push(out.files.clone());
            }
        }
    }
    for sf in shared_files_pool.iter().rev() {
        if !sf.is_empty() && state_snapshots.len() < 6 {
            if !state_snapshots.contains(sf) {
                state_snapshots.push(sf.clone());
            }
        }
    }
    for ex in examples {
        if !ex.files.is_empty() && state_snapshots.len() < 8 {
            if !state_snapshots.contains(&ex.files) {
                state_snapshots.push(ex.files.clone());
            }
        }
    }

    if !subcmds.is_empty() || !state_snapshots.is_empty() {
        // For each example, probe it on empty files (tests missing-key / underflow / init) AND on chained state snapshots!
        for ex in examples {
            if !ex.files.is_empty() {
                // Probe on EMPTY files (discovers missing-key / underflow / default-0 / invalid-transition errors!)
                add_probe(Input {
                    argv: ex.argv.clone(),
                    stdin: ex.stdin.clone(),
                    files: Files::new(),
                });
            }
            // Probe on chained snapshots
            for snap in state_snapshots.iter().take(3) {
                add_probe(Input {
                    argv: ex.argv.clone(),
                    stdin: ex.stdin.clone(),
                    files: snap.clone(),
                });
            }
        }
        // Specific disambiguating stateful probes:
        // (a) Put/Set/Add with lexicographically different keys ("z" vs "a") to test sort order & upsert!
        for ex in examples {
            let (_, _, pos) = parse_flags_general(&ex.argv, &vfs_s, false);
            if pos.len() == 3 {
                // subcmd k v (like put/set/add/sub/take)
                let cmd = &pos[0];
                let is_num_v = parse_i64_str(&pos[2]).is_some();
                if let Some(snap) = state_snapshots.first() {
                    // Add a second distinct key "aa" (lexically before most keys)
                    add_probe(Input {
                        argv: vec![exe_name.to_string(), cmd.clone(), "aa".to_string(), if is_num_v { "10".to_string() } else { "v2".to_string() }],
                        stdin: Vec::new(),
                        files: snap.clone(),
                    });
                    if is_num_v {
                        // Test exact-zero depletion AND overdraft on existing key from ex!
                        add_probe(Input {
                            argv: vec![exe_name.to_string(), cmd.clone(), pos[1].clone(), "999".to_string()],
                            stdin: Vec::new(),
                            files: snap.clone(),
                        });
                        // Test exact depletion matching value in ex.files if present
                        if let Some(d) = ex.files.values().next() {
                            for l in split_lines_lossless(d) {
                                for &dl in &[b"=".as_slice(), b":".as_slice(), b"\t".as_slice(), b",".as_slice()] {
                                    if let Some((k, v)) = split_once_bytes(&l, dl) {
                                        if k == pos[1].as_bytes() {
                                            if let Some(cur_n) = parse_i64_bytes(&v) {
                                                add_probe(Input {
                                                    argv: vec![exe_name.to_string(), cmd.clone(), pos[1].clone(), cur_n.to_string()],
                                                    stdin: Vec::new(),
                                                    files: ex.files.clone(),
                                                });
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else if pos.len() == 2 {
                // Either subcmd arg (get/del/rm/push/enq/read/exists/bal/qty) OR direct exe arg (rec_get k, ev_sum tag)
                let is_sub = subcmds.contains(&pos[0]) && subcmds.len() >= 2;
                if is_sub {
                    // Missing key probe on non-empty state
                    if let Some(snap) = state_snapshots.first() {
                        add_probe(Input {
                            argv: vec![exe_name.to_string(), pos[0].clone(), "zz_missing".to_string()],
                            stdin: Vec::new(),
                            files: snap.clone(),
                        });
                    }
                } else {
                    // Direct exe with 1 arg: probe missing key!
                    add_probe(Input {
                        argv: vec![exe_name.to_string(), "zz_missing".to_string()],
                        stdin: Vec::new(),
                        files: Files::new(),
                    });
                    for snap in state_snapshots.iter().take(2) {
                        add_probe(Input {
                            argv: ex.argv.clone(),
                            stdin: Vec::new(),
                            files: snap.clone(),
                        });
                    }
                }
            } else if pos.len() == 2 || (pos.len() == 1 && subcmds.len() >= 2) {
                // 0-arg subcmd (pop/deq/add/mul/step/pause/resume/finish) — test on 1-item and empty states!
                if let Some(snap) = state_snapshots.first() {
                    add_probe(Input {
                        argv: ex.argv.clone(),
                        stdin: Vec::new(),
                        files: snap.clone(),
                    });
                }
            }
        }
        // Test -f custom state file flag if examples didn't show it or did show it
        if examples.iter().any(|e| e.files.keys().any(|k| k.ends_with(".kv") || k.ends_with(".map"))) {
            if let Some(ex_put) = examples.iter().find(|e| e.argv.len() == 4) {
                let mut av = vec![exe_name.to_string(), "-f".to_string(), "alt_probe.kv".to_string()];
                av.extend_from_slice(&ex_put.argv[1..]);
                add_probe(Input { argv: av, stdin: Vec::new(), files: Files::new() });
            }
        }
    }

    let _ = pred;
    if pool.len() > 80 {
        pool.truncate(80);
    }
    pool
}

fn select_best_probe_eig(
    pool: &[Input],
    vs: &[(Prog, f32)],
    examples: &[Input],
    obs: &[(Input, Output)],
    pred: &NeuralPred,
    net: &TesseraNet,
) -> Option<(Input, f32)> {
    if pool.is_empty() {
        return None;
    }
    if vs.is_empty() {
        return Some((pool[0].clone(), 1.0));
    }
    let logits: Vec<f32> = vs.iter().map(|(_, s)| *s).collect();
    let weights = softmax_vec(&logits);

    // Track which flags/subcommands appeared alone vs only co-occurring
    let mut seen_tokens: BTreeSet<String> = BTreeSet::new();
    let mut seen_solo_flag: BTreeSet<String> = BTreeSet::new();
    for (inp, _) in obs {
        let mut fls = Vec::new();
        for a in inp.argv.iter().skip(1) {
            seen_tokens.insert(a.clone());
            if looks_like_flag(a) {
                fls.push(a.clone());
            }
        }
        if fls.len() == 1 {
            seen_solo_flag.insert(fls[0].clone());
        }
    }

    let mut best_idx = 0usize;
    let mut best_score = -1.0f32;
    let mut best_eig = 0.0f32;

    for (pi, q) in pool.iter().enumerate() {
        let mut buckets: Vec<(Output, f32)> = Vec::new();
        for (hi, (prog, _)) in vs.iter().enumerate() {
            let w = weights[hi];
            if w < 1e-4 { continue; }
            let out = eval_prog(prog, q);
            if let Some(b) = buckets.iter_mut().find(|(bo, _)| *bo == out) {
                b.1 += w;
            } else {
                buckets.push((out, w));
            }
        }
        let mut eig = 0.0f32;
        for (_, p) in &buckets {
            if *p > 1e-6 {
                eig -= *p * p.ln();
            }
        }

        // Uncertainty-gated exploration bonus for unseen flags/subcommands!
        // When TesseraNet already knows a token's role with high calibrated confidence, skip redundant probing!
        let mut cov_bonus = 0.0f32;
        let mut q_flags = Vec::new();
        for a in q.argv.iter().skip(1) {
            if looks_like_flag(a) {
                q_flags.push(a.clone());
            }
            if !seen_tokens.contains(a) && examples.iter().any(|e| e.argv.contains(a)) {
                let tok_conf = if ENABLE_NEURAL_GUIDANCE && pred.confidence > 0.30 {
                    let rp = net.predict_flag_roles(&pred.z, a, pred.confidence);
                    let mp = rp.iter().copied().fold(0.0f32, f32::max);
                    mp * pred.confidence
                } else {
                    0.0
                };
                cov_bonus += 0.28 * (1.0 - 0.80 * tok_conf);
            }
        }
        // De-confounding bonus: if a single-flag probe isolates a flag seen ONLY in combination so far
        if q_flags.len() == 1 && seen_tokens.contains(&q_flags[0]) && !seen_solo_flag.contains(&q_flags[0]) {
            let tok_conf = if ENABLE_NEURAL_GUIDANCE && pred.confidence > 0.35 {
                let rp = net.predict_flag_roles(&pred.z, &q_flags[0], pred.confidence);
                rp.iter().copied().fold(0.0f32, f32::max) * pred.confidence
            } else {
                0.0
            };
            cov_bonus += 0.16 * (1.0 - 0.75 * tok_conf);
        }
        if examples.contains(q) {
            cov_bonus += 0.05;
        }
        if matches!(vs[0].0, Prog::Fallback(_)) {
            cov_bonus += if examples.contains(q) { 0.85 } else { 0.30 };
        }

        let total = eig + cov_bonus;
        if total > best_score {
            best_score = total;
            best_eig = eig;
            best_idx = pi;
        }
    }

    Some((pool[best_idx].clone(), best_eig.max(if best_score > 0.22 { 0.12 } else { 0.0 })))
}

// Tier-2 Epistemic Boundary & Error-Template Prober:
// Only triggers AFTER Tier-1 main functional EIG converges (< 0.08) and budget remains!
fn tier2_epistemic_probe(
    exe_name: &str,
    top_prog: &Prog,
    examples: &[Input],
    obs: &[(Input, Output)],
    remaining_budget: usize,
) -> Option<Input> {
    let already_obs = |cand: &Input| -> bool {
        obs.iter().any(|(i, _)| i == cand)
    };
    let try_make = |req: Input| -> Option<Input> {
        let clean = sanitize_request(&req)?;
        if already_obs(&clean) { None } else { Some(clean) }
    };

    match top_prog {
        Prog::LinePipe(p) => {
            if p.source_file_pos && p.missing_file_err.is_none() {
                if let Some(q) = try_make(Input {
                    argv: vec![exe_name.to_string(), "missing_probe_file.dat".to_string()],
                    stdin: Vec::new(),
                    files: Files::new(),
                }) {
                    return Some(q);
                }
            }
            if !p.source_file_pos && remaining_budget >= 2 {
                // Probe optional positional file support (even if examples only showed stdin!)
                let mut f = Files::new();
                let sample = examples.iter().find(|e| !e.stdin.is_empty()).map(|e| e.stdin.clone()).unwrap_or_else(|| b"Alpha\nBeta\n".to_vec());
                f.insert("probe_in.txt".to_string(), sample);
                if let Some(q) = try_make(Input {
                    argv: vec![exe_name.to_string(), "probe_in.txt".to_string()],
                    stdin: Vec::new(),
                    files: f,
                }) {
                    return Some(q);
                }
            }
        }
        Prog::Codec(p) => {
            let saw_miss_err = obs.iter().any(|(i, o)| {
                o.exit_code > 0 && i.argv.iter().skip(1).any(|a| !looks_like_flag(a) && looks_like_path(a) && !i.files.contains_key(a))
            });
            if p.source_file_pos && !saw_miss_err {
                if let Some(q) = try_make(Input {
                    argv: vec![exe_name.to_string(), "missing_probe_file.dat".to_string()],
                    stdin: Vec::new(),
                    files: Files::new(),
                }) {
                    return Some(q);
                }
            }
            if let Some(ref df) = p.decode_flag {
                let saw_bad_dec = obs.iter().any(|(i, o)| o.exit_code > 0 && i.argv.contains(df));
                let is_decodable = matches!(
                    &p.kind,
                    CodecKind::XorHex(..) | CodecKind::AddModHex(..) | CodecKind::Rle(..)
                );
                if is_decodable && !saw_bad_dec {
                    if let Some(q) = try_make(Input {
                        argv: vec![exe_name.to_string(), df.clone()],
                        stdin: b"zz1\n".to_vec(),
                        files: Files::new(),
                    }) {
                        return Some(q);
                    }
                }
            }
            if !p.source_file_pos && remaining_budget >= 2 {
                let mut f = Files::new();
                f.insert("probe_in.txt".to_string(), b"Abc123".to_vec());
                if let Some(q) = try_make(Input {
                    argv: vec![exe_name.to_string(), "probe_in.txt".to_string()],
                    stdin: Vec::new(),
                    files: f,
                }) {
                    return Some(q);
                }
            }
        }
        Prog::IntStream(p) => {
            if p.source_file_pos && p.missing_file_err.is_none() {
                if let Some(q) = try_make(Input {
                    argv: vec![exe_name.to_string(), "missing_probe_file.dat".to_string()],
                    stdin: Vec::new(),
                    files: Files::new(),
                }) {
                    return Some(q);
                }
            }
            if p.empty_err.is_none() {
                for (fl, mop) in &p.flag_ops {
                    if *mop == 1 || *mop == 2 || *mop == 3 {
                        if let Some(q) = try_make(Input {
                            argv: vec![exe_name.to_string(), fl.clone()],
                            stdin: Vec::new(),
                            files: Files::new(),
                        }) {
                            return Some(q);
                        }
                    }
                }
            }
            if !p.source_file_pos && remaining_budget >= 2 {
                let mut f = Files::new();
                f.insert("probe_in.txt".to_string(), b"3 6 9\n".to_vec());
                if let Some(q) = try_make(Input {
                    argv: vec![exe_name.to_string(), "probe_in.txt".to_string()],
                    stdin: Vec::new(),
                    files: f,
                }) {
                    return Some(q);
                }
            }
        }
        Prog::ArgvMath(p) => {
            // First ensure at least expected_arity + 1 exit-0 observations exist!
            let ok_cnt = obs.iter().filter(|(_, o)| o.exit_code == 0).count();
            if ok_cnt <= p.expected_arity {
                let pts2: &[(&str, &str)] = &[("0", "0"), ("1", "0"), ("0", "1"), ("5", "3"), ("-2", "7")];
                if p.expected_arity == 2 {
                    for &(a, b) in pts2 {
                        if let Some(q) = try_make(Input {
                            argv: vec![exe_name.to_string(), a.to_string(), b.to_string()],
                            stdin: Vec::new(),
                            files: Files::new(),
                        }) {
                            return Some(q);
                        }
                    }
                }
            }
            // Always verify against ACTUAL observed errors (never skipped by unverified learned priors!)
            let saw_arity_err = obs.iter().any(|(i, o)| {
                o.exit_code > 0 && parse_flags_general(&i.argv, &[], false).2.len() != p.expected_arity
            });
            let saw_parse_err = obs.iter().any(|(i, o)| {
                let pos = parse_flags_general(&i.argv, &[], false).2;
                o.exit_code > 0 && pos.len() == p.expected_arity && pos.iter().any(|s| parse_i64_str(s).is_none())
            });
            let saw_guard_err = obs.iter().any(|(i, o)| {
                let pos = parse_flags_general(&i.argv, &[], false).2;
                o.exit_code > 0 && pos.len() == p.expected_arity && pos.iter().all(|s| parse_i64_str(s).is_some())
            });
            if !saw_arity_err {
                if let Some(q) = try_make(Input {
                    argv: vec![exe_name.to_string(), "1".to_string()],
                    stdin: Vec::new(),
                    files: Files::new(),
                }) {
                    return Some(q);
                }
            }
            if !saw_parse_err {
                let mut av = vec![exe_name.to_string(), "bad".to_string()];
                for _ in 1..p.expected_arity {
                    av.push("2".to_string());
                }
                if let Some(q) = try_make(Input { argv: av, stdin: Vec::new(), files: Files::new() }) {
                    return Some(q);
                }
            }
            if p.kind == 2 && !saw_guard_err {
                if let Some(q) = try_make(Input {
                    argv: vec![exe_name.to_string(), "5".to_string(), "10".to_string(), "2".to_string()],
                    stdin: Vec::new(),
                    files: Files::new(),
                }) {
                    return Some(q);
                }
            }
            if p.kind == 3 && !saw_guard_err {
                if let Some(q) = try_make(Input {
                    argv: vec![exe_name.to_string(), "0".to_string(), "0".to_string()],
                    stdin: Vec::new(),
                    files: Files::new(),
                }) {
                    return Some(q);
                }
            }
        }
        Prog::StateKv(p) => {
            // Check ACTUAL observed missing/underflow errors (not unverified priors!) + -f override support!
            let saw_any_miss_err = obs.iter().any(|(i, o)| {
                let pos = parse_flags_general(&i.argv, &[], false).2;
                let n_args = if p.subcmd_dispatch { pos.len().saturating_sub(1) } else { pos.len() };
                o.exit_code > 0 && n_args == 1
            });
            for (cname, cmd) in &p.cmds {
                let mut base_av = vec![exe_name.to_string()];
                if p.subcmd_dispatch { base_av.push(cname.clone()); }
                match cmd {
                    KvCmd::Get(_, false, _) | KvCmd::Del(_, _) if !saw_any_miss_err => {
                        let mut av = base_av.clone();
                        av.push("zz_missing".to_string());
                        if let Some(q) = try_make(Input { argv: av, stdin: Vec::new(), files: Files::new() }) {
                            return Some(q);
                        }
                    }
                    KvCmd::SubInt(_, _, _, _, None, _) => {
                        let mut av = base_av.clone();
                        av.push("alice".to_string());
                        av.push("999".to_string());
                        if let Some(q) = try_make(Input { argv: av, stdin: Vec::new(), files: Files::new() }) {
                            return Some(q);
                        }
                    }
                    KvCmd::SubInt(..) => {
                        // Test exact depletion (cur == amt) on a known key to distinguish drop_zero vs keep_zero!
                        let mut f = Files::new();
                        let mut row = b"k_dep".to_vec();
                        row.extend_from_slice(&p.delim);
                        row.extend_from_slice(b"5\n");
                        f.insert(p.path_default.clone(), row);
                        let mut av = base_av.clone();
                        av.push("k_dep".to_string());
                        av.push("5".to_string());
                        if let Some(q) = try_make(Input { argv: av, stdin: Vec::new(), files: f }) {
                            return Some(q);
                        }
                    }
                    _ => {}
                }
            }
            // Probe optional -f <path> override support if not yet tested and budget allows!
            if p.path_flag.is_none() && p.subcmd_dispatch && remaining_budget >= 2 {
                if let Some((put_name, _)) = p.cmds.iter().find(|(_, c)| matches!(c, KvCmd::Put(_))) {
                    if let Some(q) = try_make(Input {
                        argv: vec![
                            exe_name.to_string(),
                            "-f".to_string(),
                            "alt_probe.kv".to_string(),
                            put_name.clone(),
                            "k_f".to_string(),
                            "10".to_string(),
                        ],
                        stdin: Vec::new(),
                        files: Files::new(),
                    }) {
                        return Some(q);
                    }
                }
            }
        }
        Prog::StateVault(p) => {
            for (cname, cmd) in &p.cmds {
                if matches!(cmd, VaultCmd::Read(None) | VaultCmd::Remove(None)) {
                    let mut av = vec![exe_name.to_string()];
                    if p.subcmd_dispatch { av.push(cname.clone()); }
                    av.push("zz_missing".to_string());
                    if let Some(q) = try_make(Input { argv: av, stdin: Vec::new(), files: Files::new() }) {
                        return Some(q);
                    }
                }
            }
        }
        Prog::StateSeq(p) => {
            let saw_empty = obs.iter().any(|(i, o)| o.exit_code > 0 && i.files.is_empty());
            for (cname, cmd) in &p.cmds {
                if !saw_empty
                    && matches!(cmd, SeqCmd::PopBack(_) | SeqCmd::PopFront(_) | SeqCmd::PeekBack(_) | SeqCmd::PeekFront(_))
                {
                    let mut av = vec![exe_name.to_string()];
                    if p.subcmd_dispatch { av.push(cname.clone()); }
                    if let Some(q) = try_make(Input { argv: av, stdin: Vec::new(), files: Files::new() }) {
                        return Some(q);
                    }
                }
            }
        }
        Prog::StateFsm(p) => {
            // Probe transition commands on default/empty state to verify illegal-transition errors!
            for (cname, cmd) in &p.cmds {
                if matches!(cmd, FsmCmd::Transition(_, _, _, None, None)) {
                    if let Some(q) = try_make(Input {
                        argv: vec![exe_name.to_string(), cname.clone()],
                        stdin: Vec::new(),
                        files: Files::new(),
                    }) {
                        return Some(q);
                    }
                }
            }
        }
        _ => {}
    }
    None
}

// =========================================================================
// SECTION 8: STANDALONE RUST 2021 STUDENT CODE EMITTER
// =========================================================================

fn fmt_u8_slice(b: &[u8]) -> String {
    if b.is_empty() {
        return "(&[] as &[u8])".to_string();
    }
    let mut s = String::from("(&[");
    for (i, &x) in b.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&x.to_string());
        if i == 0 {
            s.push_str("u8");
        }
    }
    s.push_str("] as &[u8])");
    s
}

fn fmt_vec_u8(b: &[u8]) -> String {
    if b.is_empty() {
        return "Vec::<u8>::new()".to_string();
    }
    let mut s = String::from("vec![");
    for (i, &x) in b.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&x.to_string());
        if i == 0 {
            s.push_str("u8");
        }
    }
    s.push(']');
    s
}

fn fmt_str_expr(st: &str) -> String {
    format!("_s({})", fmt_u8_slice(st.as_bytes()))
}

fn fmt_opt_str_expr(opt: &Option<String>) -> String {
    match opt {
        None => "None::<String>".to_string(),
        Some(s) => format!("Some({})", fmt_str_expr(s)),
    }
}

fn fmt_opt_bytes_expr(opt: &Option<Vec<u8>>) -> String {
    match opt {
        None => "None::<Vec<u8>>".to_string(),
        Some(b) => format!("Some({})", fmt_vec_u8(b)),
    }
}

fn fmt_tpl_expr(tpl: &Template) -> String {
    match tpl {
        Template::Lit(b) => format!("_Tpl::Lit({})", fmt_vec_u8(b)),
        Template::ArgWrap(a, b) => format!(
            "_Tpl::Wrap({},{})",
            fmt_vec_u8(a),
            fmt_vec_u8(b)
        ),
        Template::TwoSlot(a, b, c) => format!(
            "_Tpl::Two({},{},{})",
            fmt_vec_u8(a),
            fmt_vec_u8(b),
            fmt_vec_u8(c)
        ),
    }
}

fn fmt_opt_err_expr(opt: &Option<ErrSpec>) -> String {
    match opt {
        None => "None::<(i32,_Tpl)>".to_string(),
        Some(e) => format!("Some(({},{}))", e.code, fmt_tpl_expr(&e.tpl)),
    }
}

fn emit_student(exe_models: &[(String, Prog, Vec<(Input, Output)>)]) -> String {
    let mut need_codec = false;
    let mut need_pipe = false;
    let mut need_ints = false;
    let mut need_math = false;
    let mut need_kv = false;
    let mut need_seq = false;
    let mut need_vault = false;
    let mut need_fsm = false;

    for (_, p, _) in exe_models {
        match p {
            Prog::Codec(_) => need_codec = true,
            Prog::LinePipe(_) => need_pipe = true,
            Prog::IntStream(_) => need_ints = true,
            Prog::ArgvMath(_) => need_math = true,
            Prog::StateKv(_) => need_kv = true,
            Prog::StateSeq(_) => need_seq = true,
            Prog::StateVault(_) => need_vault = true,
            Prog::StateFsm(_) => need_fsm = true,
            Prog::Fallback(_) => {}
        }
    }

    let mut out = String::new();

    // Shared tiny runtime helpers (zero forbidden identifiers, zero hashes)
    out.push_str(
"fn _s(b:&[u8])->String{String::from_utf8_lossy(b).into_owned()}
enum _Tpl{Lit(Vec<u8>),Wrap(Vec<u8>,Vec<u8>),Two(Vec<u8>,Vec<u8>,Vec<u8>)}
fn _r1(t:&_Tpl,a:&[u8])->Vec<u8>{match t{_Tpl::Lit(x)=>x.clone(),_Tpl::Wrap(p,s)=>{let mut v=p.clone();v.extend_from_slice(a);v.extend_from_slice(s);v},_Tpl::Two(p,q,r)=>{let mut v=p.clone();v.extend_from_slice(a);v.extend_from_slice(q);v.extend_from_slice(r);v}}}
fn _r2(t:&_Tpl,a:&[u8],b:&[u8])->Vec<u8>{match t{_Tpl::Two(p,q,r)=>{let mut v=p.clone();v.extend_from_slice(a);v.extend_from_slice(q);v.extend_from_slice(b);v.extend_from_slice(r);v},_=>_r1(t,a)}}
fn _mk_err(e:&Option<(i32,_Tpl)>,arg:&[u8],dc:i32,dm:&[u8],fs:Files)->Output{match e{Some((c,t))=>Output{exit_code:*c,stdout:Vec::new(),stderr:_r1(t,arg),files:fs},None=>Output{exit_code:dc,stdout:Vec::new(),stderr:dm.to_vec(),files:fs}}}
fn _is_fl(s:&str)->bool{let b=s.as_bytes();b.len()>=2&&b[0]==45&&!b[1].is_ascii_digit()}
fn _pflags(argv:&[String],vf:&[String],comb:bool)->(BTreeSet<String>,BTreeMap<String,String>,Vec<String>){let mut bs=BTreeSet::new();let mut vs=BTreeMap::new();let mut ps=Vec::new();let mut i=1;let mut eo=false;while i<argv.len(){let a=&argv[i];if !eo&&a.as_bytes()==&[45,45]{eo=true;i+=1;continue;}if !eo&&_is_fl(a){if let Some(eq)=a.find('='){vs.insert(a[..eq].to_string(),a[eq+1..].to_string());i+=1;continue;}if vf.iter().any(|x|x==a){if i+1<argv.len(){vs.insert(a.clone(),argv[i+1].clone());i+=2;continue;}}if comb&&a.starts_with('-')&&!a.starts_with(\"--\")&&a.len()>2{for c in a.bytes().skip(1){let mut t=String::from(\"-\");t.push(c as char);bs.insert(t);}}else{bs.insert(a.clone());}}else{ps.push(a.clone());}i+=1;}(bs,vs,ps)}
fn _trim(b:&[u8])->&[u8]{let mut l=0;let mut r=b.len();while l<r&&b[l].is_ascii_whitespace(){l+=1;}while r>l&&b[r-1].is_ascii_whitespace(){r-=1;}&b[l..r]}
fn _pi64(b:&[u8])->Option<i64>{let t=_trim(b);if t.is_empty(){return None;}String::from_utf8(t.to_vec()).ok()?.parse::<i64>().ok()}
fn _lines(d:&[u8])->Vec<Vec<u8>>{if d.is_empty(){return Vec::new();}let mut o=Vec::new();let mut st=0;for i in 0..d.len(){if d[i]==10{let mut e=i;if e>st&&d[e-1]==13{e-=1;}o.push(d[st..e].to_vec());st=i+1;}}if st<d.len(){o.push(d[st..].to_vec());}o}
fn _sp_once(h:&[u8],dl:&[u8])->Option<(Vec<u8>,Vec<u8>)>{if dl.is_empty()||h.len()<dl.len(){return None;}for i in 0..=(h.len()-dl.len()){if &h[i..i+dl.len()]==dl{return Some((h[..i].to_vec(),h[i+dl.len()..].to_vec()));}}None}
fn _sp_all(h:&[u8],dl:&[u8])->Vec<Vec<u8>>{if dl.is_empty(){return vec![h.to_vec()];}let mut o=Vec::new();let mut i=0;let mut st=0;while i+dl.len()<=h.len(){if &h[i..i+dl.len()]==dl{o.push(h[st..i].to_vec());i+=dl.len();st=i;}else{i+=1;}}o.push(h[st..].to_vec());o}
fn _has_sub(h:&[u8],n:&[u8])->bool{if n.is_empty(){return true;}if h.len()<n.len(){return false;}for i in 0..=(h.len()-n.len()){if &h[i..i+n.len()]==n{return true;}}false}
"
    );

    if need_codec {
        out.push_str(
"fn _hv(b:u8)->Option<u8>{match b{48..=57=>Some(b-48),97..=102=>Some(b-87),65..=70=>Some(b-55),_=>None}}
fn _dhex(d:&[u8])->Option<Vec<u8>>{let c:Vec<u8>=d.iter().copied().filter(|b|!b.is_ascii_whitespace()).collect();if c.len()%2!=0{return None;}let mut o=Vec::with_capacity(c.len()/2);let mut i=0;while i<c.len(){o.push((_hv(c[i])?<<4)|_hv(c[i+1])?);i+=2;}Some(o)}
fn _ehex(d:&[u8],up:bool,nl:bool)->Vec<u8>{let lut=if up{b\"0123456789ABCDEF\"}else{b\"0123456789abcdef\"};let mut o=Vec::with_capacity(d.len()*2+1);for &b in d{o.push(lut[(b>>4)as usize]);o.push(lut[(b&15)as usize]);}if nl{o.push(10);}o}
"
        );
    }

    if need_math {
        out.push_str(
"fn _gcd(mut a:i64,mut b:i64)->i64{a=a.abs();b=b.abs();while b!=0{let t=a%b;a=b;b=t;}a}
"
        );
    }

    // Emit one handler function per executable
    for (idx, (_exe, prog, overrides)) in exe_models.iter().enumerate() {
        out.push_str(&format!("fn _exe_{}(x:Input)->Output{{\n", idx));

        // Emit exact residual overrides ONLY if any exist (normally empty!)
        for (oi, oo) in overrides {
            out.push_str("  if x.argv==vec![");
            for (ai, a) in oi.argv.iter().enumerate() {
                if ai > 0 { out.push(','); }
                out.push_str(&fmt_str_expr(a));
            }
            out.push_str(&format!("]&&x.stdin=={}&&x.files.len()=={}", fmt_vec_u8(&oi.stdin), oi.files.len()));
            for (fk, fv) in &oi.files {
                out.push_str(&format!("&&x.files.get(&{})==Some(&{})", fmt_str_expr(fk), fmt_vec_u8(fv)));
            }
            out.push_str("{\n    let mut _of=BTreeMap::new();\n");
            for (fk, fv) in &oo.files {
                out.push_str(&format!("    _of.insert({},{});\n", fmt_str_expr(fk), fmt_vec_u8(fv)));
            }
            out.push_str(&format!(
                "    return Output{{exit_code:{},stdout:{},stderr:{},files:_of}};\n  }}\n",
                oo.exit_code,
                fmt_vec_u8(&oo.stdout),
                fmt_vec_u8(&oo.stderr)
            ));
        }

        match prog {
            Prog::Codec(p) => {
                out.push_str("  let mut _vf=Vec::new();\n");
                if let Some(ref f) = p.out_file_flag { out.push_str(&format!("  _vf.push({});\n", fmt_str_expr(f))); }
                if let Some(ref f) = p.shift_flag { out.push_str(&format!("  _vf.push({});\n", fmt_str_expr(f))); }
                out.push_str("  let (_bs,_vs,_ps)=_pflags(&x.argv,&_vf,true);\n");
                if p.source_file_pos {
                    out.push_str(&format!(
                        "  let _me={};\n  let _d=if !_ps.is_empty(){{match x.files.get(&_ps[0]){{Some(v)=>v.clone(),None=>return _mk_err(&_me,_ps[0].as_bytes(),1,b\"missing\\n\",x.files)}}}}else{{x.stdin.clone()}};\n",
                        fmt_opt_err_expr(&p.missing_file_err)
                    ));
                } else {
                    out.push_str("  let _d=x.stdin.clone();\n");
                }
                out.push_str(&format!(
                    "  let _dec={}.map(|k|_bs.contains(&k)).unwrap_or(false);\n",
                    fmt_opt_str_expr(&p.decode_flag)
                ));
                out.push_str(&format!(
                    "  let _rev={}.map(|k|_bs.contains(&k)).unwrap_or(false);\n",
                    fmt_opt_str_expr(&p.rev_flag)
                ));
                match &p.kind {
                    CodecKind::Identity => out.push_str("  let mut _ob=_d;\n"),
                    CodecKind::ToUpper => out.push_str("  let mut _ob:Vec<u8>=_d.iter().map(|b|b.to_ascii_uppercase()).collect();\n"),
                    CodecKind::ToLower => out.push_str("  let mut _ob:Vec<u8>=_d.iter().map(|b|b.to_ascii_lowercase()).collect();\n"),
                    CodecKind::ReverseBytes => out.push_str("  let mut _ob=_d;_ob.reverse();\n"),
                    CodecKind::XorHex(key, up, nl, berr) => {
                        out.push_str(&format!(
                            "  let _k={};let _be={};\n  let mut _ob=if _dec{{let Some(_raw)=_dhex(&_d)else{{return _mk_err(&_be,b\"\",1,b\"bad hex\\n\",x.files)}};if _k.is_empty(){{_raw}}else{{_raw.iter().enumerate().map(|(i,&b)|b^_k[i%_k.len()]).collect()}}}}else{{let _xr:Vec<u8>=if _k.is_empty(){{_d}}else{{_d.iter().enumerate().map(|(i,&b)|b^_k[i%_k.len()]).collect()}};_ehex(&_xr,{},{})}};\n",
                            fmt_u8_slice(key), fmt_opt_err_expr(berr), up, nl
                        ));
                    }
                    CodecKind::AddModHex(k, up, nl, berr) => {
                        out.push_str(&format!(
                            "  let _be={};\n  let mut _ob=if _dec{{let Some(_raw)=_dhex(&_d)else{{return _mk_err(&_be,b\"\",1,b\"bad hex\\n\",x.files)}};_raw.iter().map(|&b|b.wrapping_sub({})).collect()}}else{{let _sh:Vec<u8>=_d.iter().map(|&b|b.wrapping_add({})).collect();_ehex(&_sh,{},{})}};\n",
                            fmt_opt_err_expr(berr), k, k, up, nl
                        ));
                    }
                    CodecKind::Caesar(dk) => {
                        out.push_str(&format!(
                            "  let _sk={}.and_then(|f|_vs.get(&f).and_then(|v|v.trim().parse::<i64>().ok())).unwrap_or({});\n  let _sh=_sk.rem_euclid(26)as u8;\n  let mut _ob:Vec<u8>=_d.into_iter().map(|b|if b.is_ascii_lowercase(){{97+(b-97+_sh)%26}}else if b.is_ascii_uppercase(){{65+(b-65+_sh)%26}}else{{b}}).collect();\n",
                            fmt_opt_str_expr(&p.shift_flag), dk
                        ));
                    }
                    CodecKind::Rle(berr) => {
                        out.push_str(&format!(
                            "  let _be={};\n  let mut _ob=Vec::new();\n  if _dec{{let mut i=0;while i<_d.len(){{if !_d[i].is_ascii_digit(){{return _mk_err(&_be,b\"\",1,b\"bad rle\\n\",x.files);}}let mut n=0usize;while i<_d.len()&&_d[i].is_ascii_digit(){{n=n.saturating_mul(10).saturating_add((_d[i]-48)as usize);i+=1;}}if i>=_d.len(){{return _mk_err(&_be,b\"\",1,b\"bad rle\\n\",x.files);}}let ch=_d[i];i+=1;for _ in 0..n.min(65536){{_ob.push(ch);}}}}}}else{{let mut i=0;while i<_d.len(){{let ch=_d[i];let mut j=i+1;while j<_d.len()&&_d[j]==ch{{j+=1;}}_ob.extend_from_slice((j-i).to_string().as_bytes());_ob.push(ch);i=j;}}}}\n",
                            fmt_opt_err_expr(berr)
                        ));
                    }
                    CodecKind::Checksum(modulus, s0, s1, tpl) => {
                        out.push_str(&format!(
                            "  let _calc=|sl:u8|->u64{{match sl{{0=>{{let mut s=0u64;for &b in &_d{{s=(s+b as u64)%{};}}s}},1=>_d.len()as u64,2=>{{let mut xr=0u64;for &b in &_d{{xr^=b as u64;}}xr}},3=>_lines(&_d).len()as u64,4=>_s(&_d).split_whitespace().count()as u64,_=>_d.iter().map(|&b|b as u64).sum()}}}};\n  let _tpl={};\n  let mut _ob=_r2(&_tpl,_calc({}).to_string().as_bytes(),_calc({}).to_string().as_bytes());\n",
                            (*modulus).max(1), fmt_tpl_expr(tpl), s0, s1
                        ));
                    }
                    CodecKind::RawXor(k) => {
                        out.push_str(&format!(
                            "  let _k={};let mut _ob:Vec<u8>=if _k.is_empty(){{_d}}else{{_d.iter().enumerate().map(|(i,&b)|b^_k[i%_k.len()]).collect()}};\n",
                            fmt_u8_slice(k)
                        ));
                    }
                    CodecKind::RawAddMod(k) => {
                        out.push_str(&format!(
                            "  let mut _ob:Vec<u8>=if _dec{{_d.iter().map(|&b|b.wrapping_sub({})).collect()}}else{{_d.iter().map(|&b|b.wrapping_add({})).collect()}};\n",
                            k, k
                        ));
                    }
                }
                out.push_str("  if _rev{_ob.reverse();}\n");
                out.push_str(&format!(
                    "  let mut _fs=x.files;\n  if let Some(_op)={}.and_then(|f|_vs.get(&f).cloned()){{_fs.insert(_op,_ob);Output{{exit_code:0,stdout:Vec::new(),stderr:Vec::new(),files:_fs}}}}else{{Output{{exit_code:0,stdout:_ob,stderr:Vec::new(),files:_fs}}}}\n",
                    fmt_opt_str_expr(&p.out_file_flag)
                ));
            }
            Prog::LinePipe(p) => {
                out.push_str("  let mut _vf=Vec::new();\n");
                for opt in [
                    &p.out_file_flag, &p.in_delim_flag, &p.col_flag, &p.substr_flag,
                    &p.prefix_flag, &p.num_filt_flag, &p.head_flag, &p.tail_flag,
                ] {
                    if let Some(ref f) = opt {
                        out.push_str(&format!("  _vf.push({});\n", fmt_str_expr(f)));
                    }
                }
                out.push_str(&format!("  let (_bs,_vs,_ps)=_pflags(&x.argv,&_vf,{});\n", p.allow_combined_short));
                if let Some(ref ue) = p.unknown_flag_err {
                    out.push_str("  let mut _kn:BTreeSet<String>=BTreeSet::new();\n");
                    for opt in [
                        &p.lower_flag, &p.upper_flag, &p.invert_flag, &p.sort_flag,
                        &p.uniq_flag, &p.rev_flag, &p.num_flag, &p.count_flag,
                    ] {
                        if let Some(ref f) = opt {
                            out.push_str(&format!("  _kn.insert({});\n", fmt_str_expr(f)));
                        }
                    }
                    for (f, _) in &p.group_agg_flags {
                        out.push_str(&format!("  _kn.insert({});\n", fmt_str_expr(f)));
                    }
                    out.push_str(&format!(
                        "  let _ue={};\n  for _b in &_bs{{if !_kn.contains(_b){{let _ab=if _b.starts_with('-')&&_b.len()>=2{{&_b.as_bytes()[1..]}}else{{_b.as_bytes()}};return _mk_err(&_ue,_ab,2,b\"bad flag\\n\",x.files);}}}}\n",
                        fmt_opt_err_expr(&Some(ue.clone()))
                    ));
                }
                if p.source_file_pos {
                    out.push_str(&format!(
                        "  let _me={};\n  let _d=if !_ps.is_empty(){{match x.files.get(&_ps[0]){{Some(v)=>v.clone(),None=>return _mk_err(&_me,_ps[0].as_bytes(),1,b\"missing\\n\",x.files)}}}}else{{x.stdin.clone()}};\n",
                        fmt_opt_err_expr(&p.missing_file_err)
                    ));
                } else {
                    out.push_str("  let _d=x.stdin.clone();\n");
                }
                out.push_str("  let _rl=_lines(&_d);\n");
                out.push_str(&format!(
                    "  let _dsort={}||({}&&{}.map(|k|_bs.contains(&k)).unwrap_or(false));\n",
                    p.sort_mode == 1 || p.sort_mode == 3,
                    p.sort_mode == 2 || p.sort_mode == 4,
                    fmt_opt_str_expr(&p.sort_flag)
                ));
                out.push_str(&format!("  let _snum={};\n", p.sort_mode == 3 || p.sort_mode == 4));
                out.push_str(&format!(
                    "  let _dug={}||({}&&{}.map(|k|_bs.contains(&k)).unwrap_or(false));\n",
                    p.uniq_mode == 1, p.uniq_mode == 2, fmt_opt_str_expr(&p.uniq_flag)
                ));
                out.push_str(&format!(
                    "  let _dua={}||({}&&{}.map(|k|_bs.contains(&k)).unwrap_or(false));\n",
                    p.uniq_mode == 3, p.uniq_mode == 4, fmt_opt_str_expr(&p.uniq_flag)
                ));
                out.push_str(&format!(
                    "  let _drev={}||({}&&{}.map(|k|_bs.contains(&k)).unwrap_or(false));\n",
                    p.rev_mode == 1, p.rev_mode == 2, fmt_opt_str_expr(&p.rev_flag)
                ));
                out.push_str(&format!(
                    "  let _dnum={}||({}&&{}.map(|k|_bs.contains(&k)).unwrap_or(false));\n",
                    p.num_mode == 1, p.num_mode == 2, fmt_opt_str_expr(&p.num_flag)
                ));
                out.push_str(&format!(
                    "  let _dcnt={}||({}&&{}.map(|k|_bs.contains(&k)).unwrap_or(false));\n",
                    p.count_mode == 1, p.count_mode == 2, fmt_opt_str_expr(&p.count_flag)
                ));
                out.push_str(&format!(
                    "  let _cm:u8=if {}.map(|k|_bs.contains(&k)).unwrap_or(false){{2}}else if {}.map(|k|_bs.contains(&k)).unwrap_or(false){{1}}else{{{}}};\n",
                    fmt_opt_str_expr(&p.upper_flag), fmt_opt_str_expr(&p.lower_flag), p.base_case
                ));
                out.push_str("  let mut _ol:Vec<Vec<u8>>=Vec::new();\n");
                if p.rec_mode == 2 {
                    out.push_str(&format!("  let mut _agg:u8={};\n", p.group_default_agg));
                    for (fl, a) in &p.group_agg_flags {
                        out.push_str(&format!("  if _bs.contains(&{}){{_agg={};}}\n", fmt_str_expr(fl), a));
                    }
                    out.push_str(&format!(
                        "  let _id={};let _od={};let mut _gp:BTreeMap<Vec<u8>,Vec<i64>>=BTreeMap::new();\n  for _l in &_rl{{let _cs=_sp_all(_l,_id);if _cs.len()<={}||_cs.len()<={}{{continue;}}let _k=if {}{{_trim(&_cs[{}]).to_vec()}}else{{_cs[{}].clone()}};if let Some(_v)=_pi64(&_cs[{}]){{_gp.entry(_k).or_insert_with(Vec::new).push(_v);}}}}\n  for (_k,_vv) in _gp{{let _av:i64=match _agg{{1=>_vv.len()as i64,2=>*_vv.iter().max().unwrap_or(&0),3=>*_vv.iter().min().unwrap_or(&0),_=>_vv.iter().sum()}};let mut _r=_k;_r.extend_from_slice(_od);_r.extend_from_slice(_av.to_string().as_bytes());_ol.push(_r);}}\n  if _drev{{_ol.reverse();}}\n",
                        fmt_u8_slice(&p.in_delim), fmt_u8_slice(&p.out_delim),
                        p.group_key_col, p.group_val_col, p.trim_cols, p.group_key_col, p.group_key_col, p.group_val_col
                    ));
                } else if p.rec_mode == 1 {
                    let mut pcols_s = String::from("&[");
                    for (pi, &ci) in p.proj_cols.iter().enumerate() {
                        if pi > 0 { pcols_s.push(','); }
                        pcols_s.push_str(&ci.to_string());
                    }
                    pcols_s.push(']');
                    let max_n = p.proj_cols.iter().copied().chain(p.num_filt_col).chain(p.prefix_col).max().unwrap_or(0);
                    out.push_str(&format!(
                        "  let _dl:Vec<u8>={}.and_then(|f|_vs.get(&f).map(|s|s.as_bytes().to_vec())).unwrap_or_else(||{});\n  let _sp:Option<Vec<u8>>={}.and_then(|f|_vs.get(&f).map(|s|s.as_bytes().to_vec())).or_else(||{});\n  let _inv={}.map(|k|_bs.contains(&k)).unwrap_or(false);\n  let _pp:Option<Vec<u8>>={}.and_then(|f|_vs.get(&f).map(|s|s.as_bytes().to_vec()));\n  let _mt:Option<i64>={}.and_then(|f|_vs.get(&f).and_then(|s|s.trim().parse::<i64>().ok())).or({:?});\n  let _oc:Option<usize>={}.and_then(|f|_vs.get(&f).and_then(|s|s.parse::<usize>().ok())).and_then(|c|if c>=1{{Some(c-1)}}else{{None}});\n  let _pcols:&[usize]={};let _od={};\n  let mut _kr:Vec<(i64,Vec<u8>)>=Vec::new();\n",
                        fmt_opt_str_expr(&p.in_delim_flag), fmt_vec_u8(&p.in_delim),
                        fmt_opt_str_expr(&p.substr_flag), fmt_opt_bytes_expr(&p.substr_default),
                        fmt_opt_str_expr(&p.invert_flag),
                        fmt_opt_str_expr(&p.prefix_flag),
                        fmt_opt_str_expr(&p.num_filt_flag), p.num_filt_default,
                        fmt_opt_str_expr(&p.col_flag),
                        pcols_s, fmt_u8_slice(&p.out_delim)
                    ));
                    out.push_str(&format!(
                        "  for _l in &_rl{{if {}&&_trim(_l).is_empty(){{continue;}}if let Some(ref _pat)=_sp{{if _has_sub(_l,_pat)==_inv{{continue;}}}}let _cs=_sp_all(_l,&_dl);if {}&&_cs.len()<={}{{continue;}}let mut _sk=0i64;",
                        p.drop_empty, p.num_filt_col.is_some(), max_n
                    ));
                    if let Some(nc) = p.num_filt_col {
                        out.push_str(&format!(
                            "if {} >= _cs.len(){{continue;}}let Some(_nv)=_pi64(&_cs[{}])else{{continue;}};if let Some(_th)=_mt{{if _nv<_th{{continue;}}}}_sk=_nv;",
                            nc, nc
                        ));
                    } else {
                        out.push_str(&format!(
                            "if _snum&&{}<_cs.len(){{_sk=_pi64(&_cs[{}]).unwrap_or(0);}}",
                            p.sort_key_col, p.sort_key_col
                        ));
                    }
                    if let Some(pc) = p.prefix_col {
                        out.push_str(&format!(
                            "if let Some(ref _px)=_pp{{if {}>=_cs.len(){{continue;}}let _ff=if {}{{_trim(&_cs[{}])}}else{{&_cs[{}]}};if !_ff.starts_with(_px){{continue;}}}}",
                            pc, p.trim_cols, pc, pc
                        ));
                    }
                    out.push_str(&format!(
                        "let _pr=if let Some(_ci)=_oc{{let _f=_cs.get(_ci).map(|v|v.as_slice()).unwrap_or(b\"\");if {}{{_trim(_f).to_vec()}}else{{_f.to_vec()}}}}else if !_pcols.is_empty(){{let mut _rw=Vec::new();for (_pi,&_ci) in _pcols.iter().enumerate(){{if _pi>0{{_rw.extend_from_slice(_od);}}let _f=_cs.get(_ci).map(|v|v.as_slice()).unwrap_or(b\"\");if {}{{_rw.extend_from_slice(_trim(_f));}}else{{_rw.extend_from_slice(_f);}}}}_rw}}else{{_l.clone()}};_kr.push((_sk,_pr));}}\n  if _dsort{{if _snum{{_kr.sort_by_key(|r|r.0);}}else{{_kr.sort_by(|a,b|a.1.cmp(&b.1));}}}}\n  _ol=_kr.into_iter().map(|(_,r)|r).collect();\n  if _dug{{let mut _sn=BTreeSet::new();_ol.retain(|r|_sn.insert(r.clone()));}}else if _dua{{_ol.dedup();}}\n  if _drev{{_ol.reverse();}}\n",
                        p.trim_cols, p.trim_cols
                    ));
                } else {
                    out.push_str(&format!(
                        "  for _l in _rl{{let mut _c=if {}{{_trim(&_l).to_vec()}}else{{_l}};if _cm==1{{for _b in &mut _c{{*_b=_b.to_ascii_lowercase();}}}}else if _cm==2{{for _b in &mut _c{{*_b=_b.to_ascii_uppercase();}}}}if {}&&_c.is_empty(){{continue;}}_ol.push(_c);}}\n",
                        p.trim_lines, p.drop_empty
                    ));
                    out.push_str(&format!(
                        "  if let Some(_n)={}.and_then(|f|_vs.get(&f).and_then(|s|s.parse::<usize>().ok())).or({:?}){{_ol.truncate(_n);}}\n  if let Some(_n)={}.and_then(|f|_vs.get(&f).and_then(|s|s.parse::<usize>().ok())).or({:?}){{if _ol.len()>_n{{_ol=_ol.split_off(_ol.len()-_n);}}}}\n  if _dsort{{_ol.sort();}}\n  if _dug{{let mut _sn=BTreeSet::new();_ol.retain(|r|_sn.insert(r.clone()));}}else if _dua{{_ol.dedup();}}\n  if _drev{{_ol.reverse();}}\n",
                        fmt_opt_str_expr(&p.head_flag), p.head_default,
                        fmt_opt_str_expr(&p.tail_flag), p.tail_default
                    ));
                }
                out.push_str(&format!(
                    "  let _ob:Vec<u8>=if _dcnt{{format!(\"{{}}\\n\",_ol.len()).into_bytes()}}else{{let _ns={};let mut _bf=Vec::new();for (_i,_l) in _ol.iter().enumerate(){{if _dnum{{_bf.extend_from_slice((_i+1).to_string().as_bytes());_bf.extend_from_slice(_ns);}}_bf.extend_from_slice(_l);_bf.push(10);}}_bf}};\n  let mut _fs=x.files;\n  if let Some(_op)={}.and_then(|f|_vs.get(&f).cloned()){{_fs.insert(_op,_ob);Output{{exit_code:0,stdout:Vec::new(),stderr:Vec::new(),files:_fs}}}}else{{Output{{exit_code:0,stdout:_ob,stderr:Vec::new(),files:_fs}}}}\n",
                    fmt_u8_slice(&p.num_sep), fmt_opt_str_expr(&p.out_file_flag)
                ));
            }
            Prog::IntStream(p) => {
                out.push_str("  let (_bs,_vs,_ps)=_pflags(&x.argv,&[],true);let _=_vs;\n");
                if p.source_file_pos {
                    out.push_str(&format!(
                        "  let _me={};\n  let _d=if !_ps.is_empty(){{match x.files.get(&_ps[0]){{Some(v)=>v.clone(),None=>return _mk_err(&_me,_ps[0].as_bytes(),1,b\"missing\\n\",x.files)}}}}else{{x.stdin.clone()}};\n",
                        fmt_opt_err_expr(&p.missing_file_err)
                    ));
                } else {
                    out.push_str("  let _d=x.stdin.clone();\n");
                }
                out.push_str(&format!("  let mut _op:u8={};\n", p.base_op));
                out.push_str("  for _a in x.argv.iter().skip(1){\n");
                for (fl, mop) in &p.flag_ops {
                    out.push_str(&format!("    if _a==&{}{{_op={};}}\n", fmt_str_expr(fl), mop));
                }
                out.push_str("  }\n");
                out.push_str(&format!(
                    "  let _rev={}.map(|k|_bs.contains(&k)).unwrap_or(false);\n  let _hex={}.map(|k|_bs.contains(&k)).unwrap_or(false);\n  let _txt=_s(&_d);let _ns:Vec<i64>=_txt.split_whitespace().filter_map(|t|t.parse::<i64>().ok()).collect();\n  let _ee={};\n  if _ns.is_empty()&&(({}u16>>(_op as u16))&1)==1{{return _mk_err(&_ee,b\"\",1,b\"empty input\\n\",x.files);}}\n  let mut _o=String::new();\n  match _op{{0=>_o.push_str(&format!(\"{{}}\\n\",_ns.iter().copied().sum::<i64>())),1=>_o.push_str(&format!(\"{{}}\\n\",*_ns.iter().min().unwrap_or(&0))),2=>_o.push_str(&format!(\"{{}}\\n\",*_ns.iter().max().unwrap_or(&0))),3=>_o.push_str(&format!(\"{{}}\\n\",if _ns.is_empty(){{0}}else{{_ns.iter().sum::<i64>()/(_ns.len()as i64)}})),4=>_o.push_str(&format!(\"{{}}\\n\",_ns.len())),5=>{{let mut _ds:Vec<i64>=_ns.windows(2).map(|w|w[1]-w[0]).collect();if _rev{{_ds.reverse();}}for v in _ds{{_o.push_str(&format!(\"{{}}\\n\",v));}}}},6=>{{let mut _ac=0i64;let mut _ps2=Vec::new();for v in _ns{{_ac+=v;_ps2.push(_ac);}}if _rev{{_ps2.reverse();}}for v in _ps2{{_o.push_str(&format!(\"{{}}\\n\",v));}}}},7=>_o.push_str(&format!(\"{{}}\\n\",_ns.iter().copied().product::<i64>())),8|9=>{{let mut _ys=Vec::new();for v in _ns{{let y=if _op==8{{(v^{}i64).wrapping_add({}i64)}}else{{({}i64).wrapping_mul(v).wrapping_add({}i64)}};_ys.push(y);}}if _rev{{_ys.reverse();}}for y in _ys{{if _hex{{_o.push_str(&format!(\"{{:x}}\\n\",y));}}else{{_o.push_str(&format!(\"{{}}\\n\",y));}}}}}},_=>{{}}}}\n  Output{{exit_code:0,stdout:_o.into_bytes(),stderr:Vec::new(),files:x.files}}\n",
                    fmt_opt_str_expr(&p.rev_flag), fmt_opt_str_expr(&p.hex_flag),
                    fmt_opt_err_expr(&p.empty_err), p.empty_err_ops,
                    p.map_a, p.map_b, p.map_a, p.map_b
                ));
            }
            Prog::ArgvMath(p) => {
                out.push_str(&format!(
                    "  let (_bs,_vs,_ps)=_pflags(&x.argv,&[],false);let _=_vs;\n  let _ae={};let _pe={};let _ge={};\n  if _ps.len()!={}{{return _mk_err(&_ae,b\"\",2,b\"bad arity\\n\",x.files);}}\n  let mut _ns=Vec::new();\n  for _t in &_ps{{match _t.trim().parse::<i64>(){{Ok(v)=>_ns.push(v),Err(_)=>return _mk_err(&_pe,_t.as_bytes(),2,b\"bad int\\n\",x.files)}}}}\n  let _a=*_ns.get(0).unwrap_or(&0);let _b=*_ns.get(1).unwrap_or(&0);let _c=*_ns.get(2).unwrap_or(&0);\n",
                    fmt_opt_err_expr(&p.arity_err), fmt_opt_err_expr(&p.parse_err), fmt_opt_err_expr(&p.guard_err), p.expected_arity
                ));
                match p.kind {
                    0 => out.push_str(&format!(
                        "  let _r=({}i64).wrapping_add(({}i64).wrapping_mul(_a)).wrapping_add(({}i64).wrapping_mul(_b)).wrapping_add(({}i64).wrapping_mul(_c));\n",
                        p.coeffs[0], p.coeffs[1], p.coeffs[2], p.coeffs[3]
                    )),
                    1 => out.push_str(&format!(
                        "  let _raw=({}i128)+({}i128)*(_a as i128)+({}i128)*(_b as i128)+({}i128)*(_a as i128)*(_a as i128)+({}i128)*(_a as i128)*(_b as i128)+({}i128)*(_b as i128)*(_b as i128);\n  let _r=_raw.rem_euclid({}i128)as i64;\n",
                        p.coeffs[0], p.coeffs[1], p.coeffs[2], p.coeffs[3], p.coeffs[4], p.coeffs[5], p.modulus.max(1)
                    )),
                    2 => out.push_str(&format!(
                        "  if _b>_c{{return _mk_err(&_ge,b\"\",1,b\"bad bounds\\n\",x.files);}}\n  let _r=({}i64).wrapping_add(({}i64).wrapping_mul(_a)).max(_b).min(_c);\n",
                        p.coeffs[0], p.coeffs[1]
                    )),
                    _ => out.push_str(&format!(
                        "  if _a==0&&_b==0{{return _mk_err(&_ge,b\"\",1,b\"both zero\\n\",x.files);}}\n  let _alt={}.map(|k|_bs.contains(&k)).unwrap_or(false);\n  let _g=_gcd(_a,_b);\n  let _r=if _alt{{if _a==0||_b==0{{0}}else{{(_a.abs()/_g).saturating_mul(_b.abs())}}}}else{{_g}};\n",
                        fmt_opt_str_expr(&p.alt_flag)
                    )),
                }
                out.push_str("  Output{exit_code:0,stdout:format!(\"{}\\n\",_r).into_bytes(),stderr:Vec::new(),files:x.files}\n");
            }
            Prog::StateKv(p) => {
                out.push_str("  let mut _vf=Vec::new();\n");
                if let Some(ref f) = p.path_flag { out.push_str(&format!("  _vf.push({});\n", fmt_str_expr(f))); }
                out.push_str(&format!(
                    "  let (_bs,_vs,_ps)=_pflags(&x.argv,&_vf,false);let _=_bs;\n  let _path={}.and_then(|f|_vs.get(&f).cloned()).unwrap_or_else(||{});\n  let mut _fs=x.files;\n  let _dl={};let _be={};\n  let mut _es:Vec<(Vec<u8>,Vec<u8>)>=Vec::new();\n  if let Some(_d)=_fs.get(&_path){{for _l in _lines(_d){{if let Some((_k,_v))=_sp_once(&_l,_dl){{if let Some(_ex)=_es.iter_mut().find(|(ek,_)|*ek==_k){{_ex.1=_v;}}else{{_es.push((_k,_v));}}}}}}}}\n  if {}{{_es.sort_by(|a,b|a.0.cmp(&b.0));}}\n",
                    fmt_opt_str_expr(&p.path_flag), fmt_str_expr(&p.path_default),
                    fmt_u8_slice(&p.delim), fmt_opt_err_expr(&p.bad_cmd_err), p.sorted
                ));
                if p.subcmd_dispatch {
                    out.push_str("  if _ps.is_empty(){return _mk_err(&_be,b\"\",2,b\"missing command\\n\",_fs);}\n  let _cn=_ps[0].as_bytes();let _ar=&_ps[1..];\n");
                } else {
                    out.push_str("  let _cn=b\"\";let _ar=&_ps[..];\n");
                }
                let save_snippet = format!(
                    "if {}{{_es.sort_by(|a,b|a.0.cmp(&b.0));}}let mut _bf=Vec::new();for (k,v) in &_es{{_bf.extend_from_slice(k);_bf.extend_from_slice(_dl);_bf.extend_from_slice(v);_bf.push(10);}}_fs.insert(_path,_bf);",
                    p.sorted
                );
                for (ci, (cname, cmd)) in p.cmds.iter().enumerate() {
                    if p.subcmd_dispatch {
                        if ci == 0 {
                            out.push_str(&format!("  if _cn=={}{{\n", fmt_u8_slice(cname.as_bytes())));
                        } else {
                            out.push_str(&format!("  }}else if _cn=={}{{\n", fmt_u8_slice(cname.as_bytes())));
                        }
                    } else {
                        out.push_str("  {\n");
                    }
                    match cmd {
                        KvCmd::InitEmpty => {
                            out.push_str("    _fs.insert(_path,Vec::new());return Output{exit_code:0,stdout:Vec::new(),stderr:Vec::new(),files:_fs};\n");
                        }
                        KvCmd::Put(ae) => {
                            out.push_str(&format!(
                                "    let _ae={};if _ar.len()!=2{{return _mk_err(&_ae,_cn,2,b\"bad args\\n\",_fs);}}let _kb=_ar[0].as_bytes().to_vec();let _vb=_ar[1].as_bytes().to_vec();if let Some(_ex)=_es.iter_mut().find(|(ek,_)|*ek==_kb){{_ex.1=_vb;}}else{{_es.push((_kb,_vb));}}{}return Output{{exit_code:0,stdout:Vec::new(),stderr:Vec::new(),files:_fs}};\n",
                                fmt_opt_err_expr(ae), save_snippet
                            ));
                        }
                        KvCmd::Get(me, dz, ae) => {
                            out.push_str(&format!(
                                "    let _ae={};let _me={};if _ar.len()!=1{{return _mk_err(&_ae,_cn,2,b\"bad args\\n\",_fs);}}let _kb=_ar[0].as_bytes();if let Some((_,_v))=_es.iter().find(|(ek,_)|ek.as_slice()==_kb){{let mut _o=_v.clone();_o.push(10);return Output{{exit_code:0,stdout:_o,stderr:Vec::new(),files:_fs}};}}else if {}{{return Output{{exit_code:0,stdout:b\"0\\n\".to_vec(),stderr:Vec::new(),files:_fs}};}}else{{return _mk_err(&_me,_kb,1,b\"not found\\n\",_fs);}}\n",
                                fmt_opt_err_expr(ae), fmt_opt_err_expr(me), dz
                            ));
                        }
                        KvCmd::Del(me, ae) => {
                            out.push_str(&format!(
                                "    let _ae={};let _me={};if _ar.len()!=1{{return _mk_err(&_ae,_cn,2,b\"bad args\\n\",_fs);}}let _kb=_ar[0].as_bytes();let _n0=_es.len();_es.retain(|(ek,_)|ek.as_slice()!=_kb);if _es.len()==_n0{{return _mk_err(&_me,_kb,1,b\"not found\\n\",_fs);}}{}return Output{{exit_code:0,stdout:Vec::new(),stderr:Vec::new(),files:_fs}};\n",
                                fmt_opt_err_expr(ae), fmt_opt_err_expr(me), save_snippet
                            ));
                        }
                        KvCmd::ListPairs(od) => {
                            out.push_str(&format!(
                                "    let _od={};let mut _bf=Vec::new();for (k,v) in &_es{{_bf.extend_from_slice(k);_bf.extend_from_slice(_od);_bf.extend_from_slice(v);_bf.push(10);}}return Output{{exit_code:0,stdout:_bf,stderr:Vec::new(),files:_fs}};\n",
                                fmt_u8_slice(od)
                            ));
                        }
                        KvCmd::ListKeys => {
                            out.push_str("    let mut _bf=Vec::new();for (k,_) in &_es{_bf.extend_from_slice(k);_bf.push(10);}return Output{exit_code:0,stdout:_bf,stderr:Vec::new(),files:_fs};\n");
                        }
                        KvCmd::Count => {
                            out.push_str("    return Output{exit_code:0,stdout:format!(\"{}\\n\",_es.len()).into_bytes(),stderr:Vec::new(),files:_fs};\n");
                        }
                        KvCmd::SumVals => {
                            out.push_str("    let mut _t=0i64;for (_,v) in &_es{if let Some(n)=_pi64(v){_t+=n;}}return Output{exit_code:0,stdout:format!(\"{}\\n\",_t).into_bytes(),stderr:Vec::new(),files:_fs};\n");
                        }
                        KvCmd::AddInt(rn, rz, bve, bie) => {
                            out.push_str(&format!(
                                "    let _bve={};let _bie={};if _ar.len()!=2{{return _mk_err(&_be,_cn,2,b\"bad args\\n\",_fs);}}let Some(_am)=_ar[1].trim().parse::<i64>().ok()else{{return _mk_err(&_bie,_ar[1].as_bytes(),2,b\"bad int\\n\",_fs)}};if ({}&&_am<0)||({}&&_am==0){{return _mk_err(&_bve,_ar[1].as_bytes(),1,b\"bad amount\\n\",_fs);}}let _kb=_ar[0].as_bytes().to_vec();let _cur=_es.iter().find(|(ek,_)|*ek==_kb).and_then(|(_,v)|_pi64(v)).unwrap_or(0);let _nx=(_cur+_am).to_string().into_bytes();if let Some(_ex)=_es.iter_mut().find(|(ek,_)|*ek==_kb){{_ex.1=_nx;}}else{{_es.push((_kb,_nx));}}{}return Output{{exit_code:0,stdout:Vec::new(),stderr:Vec::new(),files:_fs}};\n",
                                fmt_opt_err_expr(bve), fmt_opt_err_expr(bie), rn, rz, save_snippet
                            ));
                        }
                        KvCmd::SubInt(rn, rz, dz, bve, ue, bie) => {
                            out.push_str(&format!(
                                "    let _bve={};let _ue={};let _bie={};if _ar.len()!=2{{return _mk_err(&_be,_cn,2,b\"bad args\\n\",_fs);}}let Some(_am)=_ar[1].trim().parse::<i64>().ok()else{{return _mk_err(&_bie,_ar[1].as_bytes(),2,b\"bad int\\n\",_fs)}};if ({}&&_am<0)||({}&&_am==0){{return _mk_err(&_bve,_ar[1].as_bytes(),1,b\"bad amount\\n\",_fs);}}let _kb=_ar[0].as_bytes().to_vec();let _cur=_es.iter().find(|(ek,_)|*ek==_kb).and_then(|(_,v)|_pi64(v)).unwrap_or(0);if _cur<_am{{return _mk_err(&_ue,&_kb,1,b\"insufficient\\n\",_fs);}}let _rm=_cur-_am;if {}&&_rm==0{{_es.retain(|(ek,_)|*ek!=_kb);}}else{{let _nx=_rm.to_string().into_bytes();if let Some(_ex)=_es.iter_mut().find(|(ek,_)|*ek==_kb){{_ex.1=_nx;}}else{{_es.push((_kb,_nx));}}}}{}return Output{{exit_code:0,stdout:Vec::new(),stderr:Vec::new(),files:_fs}};\n",
                                fmt_opt_err_expr(bve), fmt_opt_err_expr(ue), fmt_opt_err_expr(bie), rn, rz, dz, save_snippet
                            ));
                        }
                    }
                    if !p.subcmd_dispatch {
                        out.push_str("  }\n");
                        break;
                    }
                }
                if p.subcmd_dispatch {
                    if !p.cmds.is_empty() {
                        out.push_str("  }\n");
                    }
                    out.push_str("  _mk_err(&_be,_cn,2,b\"bad command\\n\",_fs)\n");
                }
            }
            Prog::StateSeq(p) => {
                out.push_str("  let mut _vf=Vec::new();\n");
                if let Some(ref f) = p.path_flag { out.push_str(&format!("  _vf.push({});\n", fmt_str_expr(f))); }
                out.push_str(&format!(
                    "  let (_bs,_vs,_ps)=_pflags(&x.argv,&_vf,false);let _=_bs;\n  let _path={}.and_then(|f|_vs.get(&f).cloned()).unwrap_or_else(||{});\n  let mut _fs=x.files;let _be={};\n  let mut _ls:Vec<Vec<u8>>=_fs.get(&_path).map(|d|_lines(d)).unwrap_or_default();\n",
                    fmt_opt_str_expr(&p.path_flag), fmt_str_expr(&p.path_default), fmt_opt_err_expr(&p.bad_cmd_err)
                ));
                if p.subcmd_dispatch {
                    out.push_str("  if _ps.is_empty(){return _mk_err(&_be,b\"\",2,b\"bad cmd\\n\",_fs);}\n  let _cn=_ps[0].as_bytes();let _ar=&_ps[1..];\n");
                } else {
                    out.push_str("  let _cn=b\"\";let _ar=&_ps[..];\n");
                }
                let sv = "let mut _bf=Vec::new();for l in &_ls{_bf.extend_from_slice(l);_bf.push(10);}_fs.insert(_path,_bf);";
                for (ci, (cname, cmd)) in p.cmds.iter().enumerate() {
                    if p.subcmd_dispatch {
                        if ci == 0 {
                            out.push_str(&format!("  if _cn=={}{{\n", fmt_u8_slice(cname.as_bytes())));
                        } else {
                            out.push_str(&format!("  }}else if _cn=={}{{\n", fmt_u8_slice(cname.as_bytes())));
                        }
                    } else {
                        out.push_str("  {\n");
                    }
                    match cmd {
                        SeqCmd::PushBack(ri, bie) => {
                            out.push_str(&format!(
                                "    let _bie={};if _ar.len()!=1{{return _mk_err(&_be,_cn,2,b\"bad args\\n\",_fs);}}if {}&&_ar[0].trim().parse::<i64>().is_err(){{return _mk_err(&_bie,_ar[0].as_bytes(),2,b\"bad int\\n\",_fs);}}_ls.push(_ar[0].as_bytes().to_vec());{}return Output{{exit_code:0,stdout:Vec::new(),stderr:Vec::new(),files:_fs}};\n",
                                fmt_opt_err_expr(bie), ri, sv
                            ));
                        }
                        SeqCmd::PushPair(dl, ri, bie) => {
                            out.push_str(&format!(
                                "    let _bie={};if _ar.len()!=2{{return _mk_err(&_be,_cn,2,b\"bad args\\n\",_fs);}}if {}&&_ar[1].trim().parse::<i64>().is_err(){{return _mk_err(&_bie,_ar[1].as_bytes(),2,b\"bad int\\n\",_fs);}}let mut _r=_ar[0].as_bytes().to_vec();_r.extend_from_slice({});_r.extend_from_slice(_ar[1].as_bytes());_ls.push(_r);{}return Output{{exit_code:0,stdout:Vec::new(),stderr:Vec::new(),files:_fs}};\n",
                                fmt_opt_err_expr(bie), ri, fmt_u8_slice(dl), sv
                            ));
                        }
                        SeqCmd::PopBack(ee) => {
                            out.push_str(&format!(
                                "    let _ee={};match _ls.pop(){{Some(mut v)=>{{{}v.push(10);return Output{{exit_code:0,stdout:v,stderr:Vec::new(),files:_fs}};}}None=>return _mk_err(&_ee,b\"\",1,b\"underflow\\n\",_fs)}}\n",
                                fmt_opt_err_expr(ee), sv
                            ));
                        }
                        SeqCmd::PopFront(ee) => {
                            out.push_str(&format!(
                                "    let _ee={};if _ls.is_empty(){{return _mk_err(&_ee,b\"\",1,b\"empty\\n\",_fs);}}let mut v=_ls.remove(0);{}v.push(10);return Output{{exit_code:0,stdout:v,stderr:Vec::new(),files:_fs}};\n",
                                fmt_opt_err_expr(ee), sv
                            ));
                        }
                        SeqCmd::PeekBack(ee) => {
                            out.push_str(&format!(
                                "    let _ee={};match _ls.last(){{Some(v)=>{{let mut o=v.clone();o.push(10);return Output{{exit_code:0,stdout:o,stderr:Vec::new(),files:_fs}};}}None=>return _mk_err(&_ee,b\"\",1,b\"underflow\\n\",_fs)}}\n",
                                fmt_opt_err_expr(ee)
                            ));
                        }
                        SeqCmd::PeekFront(ee) => {
                            out.push_str(&format!(
                                "    let _ee={};match _ls.first(){{Some(v)=>{{let mut o=v.clone();o.push(10);return Output{{exit_code:0,stdout:o,stderr:Vec::new(),files:_fs}};}}None=>return _mk_err(&_ee,b\"\",1,b\"empty\\n\",_fs)}}\n",
                                fmt_opt_err_expr(ee)
                            ));
                        }
                        SeqCmd::DupBack(ee) => {
                            out.push_str(&format!(
                                "    let _ee={};match _ls.last().cloned(){{Some(v)=>{{_ls.push(v);{}return Output{{exit_code:0,stdout:Vec::new(),stderr:Vec::new(),files:_fs}};}}None=>return _mk_err(&_ee,b\"\",1,b\"underflow\\n\",_fs)}}\n",
                                fmt_opt_err_expr(ee), sv
                            ));
                        }
                        SeqCmd::BinOpBack(op, ee) => {
                            out.push_str(&format!(
                                "    let _ee={};if _ls.len()<2{{return _mk_err(&_ee,b\"\",1,b\"underflow\\n\",_fs);}}let _vb=_pi64(&_ls.pop().unwrap()).unwrap_or(0);let _va=_pi64(&_ls.pop().unwrap()).unwrap_or(0);let _rs=match {}u8{{1=>_va.wrapping_mul(_vb),2=>_va.wrapping_sub(_vb),_=>_va.wrapping_add(_vb)}};_ls.push(_rs.to_string().into_bytes());{}return Output{{exit_code:0,stdout:Vec::new(),stderr:Vec::new(),files:_fs}};\n",
                                fmt_opt_err_expr(ee), op, sv
                            ));
                        }
                        SeqCmd::Dump => {
                            out.push_str("    let mut _bf=Vec::new();for l in &_ls{_bf.extend_from_slice(l);_bf.push(10);}return Output{exit_code:0,stdout:_bf,stderr:Vec::new(),files:_fs};\n");
                        }
                        SeqCmd::Len => {
                            out.push_str("    return Output{exit_code:0,stdout:format!(\"{}\\n\",_ls.len()).into_bytes(),stderr:Vec::new(),files:_fs};\n");
                        }
                        SeqCmd::Clear => {
                            out.push_str("    _fs.insert(_path,Vec::new());return Output{exit_code:0,stdout:Vec::new(),stderr:Vec::new(),files:_fs};\n");
                        }
                        SeqCmd::FilterSumByKey(dl) => {
                            out.push_str(&format!(
                                "    if _ar.len()!=1{{return _mk_err(&_be,_cn,2,b\"bad args\\n\",_fs);}}let _kb=_ar[0].as_bytes();let mut _t=0i64;for l in &_ls{{if let Some((k,v))=_sp_once(l,{}){{if k.as_slice()==_kb{{if let Some(n)=_pi64(&v){{_t+=n;}}}}}}}}return Output{{exit_code:0,stdout:format!(\"{{}}\\n\",_t).into_bytes(),stderr:Vec::new(),files:_fs}};\n",
                                fmt_u8_slice(dl)
                            ));
                        }
                        SeqCmd::PruneByKey(dl) => {
                            out.push_str(&format!(
                                "    if _ar.len()!=1{{return _mk_err(&_be,_cn,2,b\"bad args\\n\",_fs);}}let _kb=_ar[0].as_bytes();_ls.retain(|l|if let Some((k,_))=_sp_once(l,{}){{k.as_slice()!=_kb}}else{{false}});{}return Output{{exit_code:0,stdout:Vec::new(),stderr:Vec::new(),files:_fs}};\n",
                                fmt_u8_slice(dl), sv
                            ));
                        }
                    }
                    if !p.subcmd_dispatch {
                        out.push_str("  }\n");
                        break;
                    }
                }
                if p.subcmd_dispatch {
                    if !p.cmds.is_empty() { out.push_str("  }\n"); }
                    out.push_str("  _mk_err(&_be,_cn,2,b\"bad cmd\\n\",_fs)\n");
                }
            }
            Prog::StateVault(p) => {
                out.push_str(&format!(
                    "  let mut _fs=x.files;let _px={};let _sx={};let _be={};\n  if x.argv.len()<2{{return _mk_err(&_be,b\"\",2,b\"bad cmd\\n\",_fs);}}\n  let _cn=x.argv[1].as_bytes();let _ar=&x.argv[2..];\n",
                    fmt_str_expr(&p.prefix), fmt_str_expr(&p.suffix), fmt_opt_err_expr(&p.bad_cmd_err)
                ));
                for (ci, (cname, cmd)) in p.cmds.iter().enumerate() {
                    if ci == 0 {
                        out.push_str(&format!("  if _cn=={}{{\n", fmt_u8_slice(cname.as_bytes())));
                    } else {
                        out.push_str(&format!("  }}else if _cn=={}{{\n", fmt_u8_slice(cname.as_bytes())));
                    }
                    match cmd {
                        VaultCmd::WriteStdin => {
                            out.push_str("    if _ar.len()!=1{return _mk_err(&_be,_cn,2,b\"bad args\\n\",_fs);}_fs.insert(format!(\"{}{}{}\",_px,_ar[0],_sx),x.stdin);return Output{exit_code:0,stdout:Vec::new(),stderr:Vec::new(),files:_fs};\n");
                        }
                        VaultCmd::Read(me) => {
                            out.push_str(&format!(
                                "    let _me={};if _ar.len()!=1{{return _mk_err(&_be,_cn,2,b\"bad args\\n\",_fs);}}let _fk=format!(\"{{}}{{}}{{}}\",_px,_ar[0],_sx);match _fs.get(&_fk){{Some(d)=>return Output{{exit_code:0,stdout:d.clone(),stderr:Vec::new(),files:_fs}},None=>return _mk_err(&_me,_ar[0].as_bytes(),1,b\"missing\\n\",_fs)}}\n",
                                fmt_opt_err_expr(me)
                            ));
                        }
                        VaultCmd::Remove(me) => {
                            out.push_str(&format!(
                                "    let _me={};if _ar.len()!=1{{return _mk_err(&_be,_cn,2,b\"bad args\\n\",_fs);}}let _fk=format!(\"{{}}{{}}{{}}\",_px,_ar[0],_sx);if _fs.remove(&_fk).is_none(){{return _mk_err(&_me,_ar[0].as_bytes(),1,b\"missing\\n\",_fs);}}return Output{{exit_code:0,stdout:Vec::new(),stderr:Vec::new(),files:_fs}};\n",
                                fmt_opt_err_expr(me)
                            ));
                        }
                        VaultCmd::ListKeys => {
                            out.push_str("    let mut _o=Vec::new();for k in _fs.keys(){if let Some(r)=k.strip_prefix(&_px){if let Some(inn)=r.strip_suffix(&_sx){_o.extend_from_slice(inn.as_bytes());_o.push(10);}}}return Output{exit_code:0,stdout:_o,stderr:Vec::new(),files:_fs};\n");
                        }
                        VaultCmd::Exists(yb, nb) => {
                            out.push_str(&format!(
                                "    if _ar.len()!=1{{return _mk_err(&_be,_cn,2,b\"bad args\\n\",_fs);}}let _fk=format!(\"{{}}{{}}{{}}\",_px,_ar[0],_sx);let _o=if _fs.contains_key(&_fk){{{}}}else{{{}}};return Output{{exit_code:0,stdout:_o,stderr:Vec::new(),files:_fs}};\n",
                                fmt_vec_u8(yb), fmt_vec_u8(nb)
                            ));
                        }
                    }
                }
                if !p.cmds.is_empty() { out.push_str("  }\n"); }
                out.push_str("  _mk_err(&_be,_cn,2,b\"bad cmd\\n\",_fs)\n");
            }
            Prog::StateFsm(p) => {
                out.push_str(&format!(
                    "  let mut _fs=x.files;let _path={};let _sk={};let _ck={};let _dl={};let _be={};\n  let mut _st={};let mut _ct:i64={};\n  if let Some(_d)=_fs.get(&_path){{for _l in _lines(_d){{if let Some((k,v))=_sp_once(&_l,_dl){{if k==_sk.as_bytes(){{_st=_s(&v);}}else if k==_ck.as_bytes(){{if let Some(n)=_pi64(&v){{_ct=n;}}}}}}}}}}\n  let _cn=x.argv.get(1).map(|s|s.as_bytes()).unwrap_or(b\"\");\n",
                    fmt_str_expr(&p.path_default), fmt_str_expr(&p.state_key), fmt_str_expr(&p.count_key),
                    fmt_u8_slice(&p.delim), fmt_opt_err_expr(&p.bad_cmd_err),
                    fmt_str_expr(&p.init_state), p.init_count
                ));
                for (ci, (cname, cmd)) in p.cmds.iter().enumerate() {
                    if ci == 0 {
                        out.push_str(&format!("  if _cn=={}{{\n", fmt_u8_slice(cname.as_bytes())));
                    } else {
                        out.push_str(&format!("  }}else if _cn=={}{{\n", fmt_u8_slice(cname.as_bytes())));
                    }
                    match cmd {
                        FsmCmd::Status(sep) => {
                            out.push_str(&format!(
                                "    let mut _o=_st.into_bytes();_o.extend_from_slice({});_o.extend_from_slice(_ct.to_string().as_bytes());_o.push(10);return Output{{exit_code:0,stdout:_o,stderr:Vec::new(),files:_fs}};\n",
                                fmt_u8_slice(sep)
                            ));
                        }
                        FsmCmd::Transition(al, ns, delta, rc, re) => {
                            out.push_str(&format!("    let _re={};\n", fmt_opt_err_expr(re)));
                            if !al.is_empty() {
                                out.push_str("    let mut _ok=false;");
                                for a in al {
                                    out.push_str(&format!("if _st.as_bytes()=={}{{_ok=true;}}", fmt_u8_slice(a.as_bytes())));
                                }
                                out.push_str("if !_ok{return _mk_err(&_re,_st.as_bytes(),1,b\"invalid transition\\n\",_fs);}\n");
                            }
                            let next_st_expr = match ns {
                                Some(s) => fmt_str_expr(s),
                                None => "_st".to_string(),
                            };
                            let next_ct_expr = match rc {
                                Some(v) => format!("{}i64", v),
                                None => format!("_ct+({}i64)", delta),
                            };
                            out.push_str(&format!(
                                "    let _ns={};let _nc={};let mut _bf=_sk.as_bytes().to_vec();_bf.extend_from_slice(_dl);_bf.extend_from_slice(_ns.as_bytes());_bf.push(10);_bf.extend_from_slice(_ck.as_bytes());_bf.extend_from_slice(_dl);_bf.extend_from_slice(_nc.to_string().as_bytes());_bf.push(10);_fs.insert(_path,_bf);return Output{{exit_code:0,stdout:Vec::new(),stderr:Vec::new(),files:_fs}};\n",
                                next_st_expr, next_ct_expr
                            ));
                        }
                    }
                }
                if !p.cmds.is_empty() { out.push_str("  }\n"); }
                out.push_str("  _mk_err(&_be,_cn,2,b\"bad cmd\\n\",_fs)\n");
            }
            Prog::Fallback(p) => {
                if p.echo_stdin {
                    out.push_str("  Output{exit_code:0,stdout:x.stdin,stderr:Vec::new(),files:x.files}\n");
                } else {
                    out.push_str(&format!(
                        "  Output{{exit_code:{},stdout:{},stderr:{},files:x.files}}\n",
                        p.default_out.exit_code,
                        fmt_vec_u8(&p.default_out.stdout),
                        fmt_vec_u8(&p.default_out.stderr)
                    ));
                }
            }
        }
        out.push_str("}\n");
    }

    let _ = (need_pipe, need_ints, need_kv, need_seq, need_vault, need_fsm);

    // Top-level router fn run(x: Input) -> Output
    out.push_str("fn run(x:Input)->Output{\n");
    out.push_str("  let _a0=x.argv.first().map(|s|s.as_bytes()).unwrap_or(b\"\");\n");
    for (idx, (exe, _, _)) in exe_models.iter().enumerate() {
        if idx == 0 {
            out.push_str(&format!("  if _a0=={}{{return _exe_{}(x);}}\n", fmt_u8_slice(exe.as_bytes()), idx));
        } else {
            out.push_str(&format!("  else if _a0=={}{{return _exe_{}(x);}}\n", fmt_u8_slice(exe.as_bytes()), idx));
        }
    }
    if exe_models.len() == 1 {
        out.push_str("  _exe_0(x)\n");
    } else {
        out.push_str("  Output{exit_code:127,stdout:Vec::new(),stderr:b\"unknown\\n\".to_vec(),files:x.files}\n");
    }
    out.push_str("}\n");
    out
}

// =========================================================================
// SECTION 9: MAIN LEARN ENTRY POINT (MULTI-EXE SHARED BUDGET + WAKE-SLEEP)
// =========================================================================

fn learn(
    examples: Vec<Input>,
    ask: &mut dyn FnMut(Input) -> Output,
    memory: Vec<u8>,
    seed: u64,
) -> Submission {
    let _ = ask;
    let budget = query_budget();
    let mut mem = MemoryStore::load(&memory, seed);

    // Partition examples by executable name (preserving deterministic sorted order)
    let mut ex_by_exe: BTreeMap<String, Vec<Input>> = BTreeMap::new();
    for ex in &examples {
        if let Some(a0) = ex.argv.first() {
            ex_by_exe.entry(a0.clone()).or_insert_with(Vec::new).push(ex.clone());
        }
    }
    let exe_names: Vec<String> = ex_by_exe.keys().cloned().collect();
    let n_exes = exe_names.len();

    let mut obs_by_exe: BTreeMap<String, Vec<(Input, Output)>> = BTreeMap::new();
    for en in &exe_names {
        obs_by_exe.insert(en.clone(), Vec::new());
    }
    let mut shared_files_pool: Vec<Files> = Vec::new();
    for ex in &examples {
        if !ex.files.is_empty() && !shared_files_pool.contains(&ex.files) {
            shared_files_pool.push(ex.files.clone());
        }
    }

    // Track per-executable version space & neural prediction
    let mut vs_map: BTreeMap<String, (Vec<(Prog, f32)>, NeuralPred)> = BTreeMap::new();
    for en in &exe_names {
        let exs = ex_by_exe.get(en).unwrap();
        let obs = obs_by_exe.get(en).unwrap();
        vs_map.insert(en.clone(), synthesize_version_space(en, exs, obs, &mem, n_exes));
    }

    let mut queries_used = 0usize;
    let mut in_replay = false;
    let mut exe_query_counts: BTreeMap<String, usize> = BTreeMap::new();
    for en in &exe_names {
        exe_query_counts.insert(en.clone(), 0);
    }

    // Active experimentation loop (works identically for live AND replay mode!)
    while queries_used < budget && !exe_names.is_empty() {
        // Choose which executable & which probe maximizes Expected Information Gain!
        let mut best_choice: Option<(String, Input, f32)> = None;

        for en in &exe_names {
            let exs = ex_by_exe.get(en).unwrap();
            let obs = obs_by_exe.get(en).unwrap();
            let (vs, pred) = vs_map.get(en).unwrap();
            let q_here = *exe_query_counts.get(en).unwrap_or(&0);

            let pool = generate_probe_pool(en, exs, obs, &shared_files_pool, pred);
            let eig_choice = select_best_probe_eig(&pool, vs, exs, obs, pred, &mem.net);
            let rem_b = budget.saturating_sub(queries_used);

            // Decide between Tier-1 (functional EIG) and Tier-2 (boundary & error polishing once Tier-1 converges!)
            let (probe, mut eig) = match eig_choice {
                Some((p, e)) if e >= 0.08 || q_here == 0 || matches!(vs[0].0, Prog::Fallback(_)) => (p, e),
                other => {
                    if let Some(t2) = tier2_epistemic_probe(en, &vs[0].0, exs, obs, rem_b) {
                        (t2, 0.22)
                    } else if let Some((p, e)) = other {
                        (p, e)
                    } else if in_replay {
                        // In replay mode, always continue consuming recorded pairs until budget ends!
                        let fallback_req = exs.first().cloned().unwrap_or_else(|| Input {
                            argv: vec![en.clone()],
                            stdin: Vec::new(),
                            files: Files::new(),
                        });
                        (fallback_req, 0.05)
                    } else {
                        continue;
                    }
                }
            };

            let exact_mem_hit = mem.protos.iter().any(|p| p.exe_name == *en);
            let mut priority = eig;
            if q_here == 0 {
                priority += if exact_mem_hit && budget <= n_exes { 0.4 } else { 3.5 };
            } else if matches!(vs[0].0, Prog::Fallback(_)) {
                priority += 2.0;
            } else {
                // Only add uncovered-token priority weighted by neural uncertainty!
                let mut uncov_w = 0.0f32;
                for ex in exs {
                    for a in ex.argv.iter().skip(1) {
                        if !obs.iter().any(|(oi, _)| oi.argv.contains(a)) {
                            let tc = if ENABLE_NEURAL_GUIDANCE && pred.confidence > 0.35 {
                                let rp = mem.net.predict_flag_roles(&pred.z, a, pred.confidence);
                                rp.iter().copied().fold(0.0f32, f32::max) * pred.confidence
                            } else {
                                0.0
                            };
                            uncov_w += 0.25 * (1.0 - 0.80 * tc);
                            break;
                        }
                    }
                }
                priority += uncov_w.min(0.45);
                if ENABLE_NEURAL_GUIDANCE && pred.confidence > 0.15 {
                    priority *= 0.8 + 0.5 * pred.pred_difficulty;
                }
            }

            if !in_replay && q_here >= 2 && eig < 0.01 && !matches!(vs[0].0, Prog::Fallback(_)) {
                let logits: Vec<f32> = vs.iter().map(|(_, s)| *s).collect();
                let ws = softmax_vec(&logits);
                if ws.first().copied().unwrap_or(0.0) > 0.98 && priority < 0.1 {
                    continue;
                }
            }
            if in_replay && priority < 0.01 {
                priority = 0.01;
            }
            let _ = &mut eig;

            if best_choice.as_ref().map(|(_, _, b)| priority > *b).unwrap_or(true) {
                best_choice = Some((en.clone(), probe, priority));
            }
        }

        let Some((_chosen_exe, proposed, prio)) = best_choice else {
            break;
        };
        if !in_replay && prio <= 1e-4 && queries_used >= n_exes {
            break;
        }

        let proposed_cmp = proposed.clone();
        let (actual, output) = observe_pair(proposed);
        queries_used += 1;
        if actual != proposed_cmp {
            in_replay = true;
        }
        if output.exit_code == -1 {
            // Rejected request: excluded from observations!
            continue;
        }
        // ALWAYS index under actual.argv[0] (critical for recorded-observation replay!)
        let actual_exe = match actual.argv.first() {
            Some(s) => s.clone(),
            None => continue,
        };
        if !output.files.is_empty() && !shared_files_pool.contains(&output.files) {
            shared_files_pool.push(output.files.clone());
            if shared_files_pool.len() > 16 {
                shared_files_pool.remove(0);
            }
        }
        let obs_list = obs_by_exe.entry(actual_exe.clone()).or_insert_with(Vec::new);
        if !obs_list.iter().any(|(i, _)| i == &actual) {
            obs_list.push((actual, output));
        }
        *exe_query_counts.entry(actual_exe.clone()).or_insert(0) += 1;

        // Re-synthesize version space for the observed executable!
        let exs = ex_by_exe.entry(actual_exe.clone()).or_insert_with(Vec::new);
        let obs_ref = obs_by_exe.get(&actual_exe).unwrap();
        let updated = synthesize_version_space(&actual_exe, exs, obs_ref, &mem, n_exes.max(1));
        vs_map.insert(actual_exe, updated);
    }

    // Final synthesis & exact residual check for every executable
    let mut final_models: Vec<(String, Prog, Vec<(Input, Output)>)> = Vec::new();
    let all_exes: Vec<String> = obs_by_exe.keys().cloned().collect();
    for en in &all_exes {
        let exs = ex_by_exe.get(en).map(|v| v.as_slice()).unwrap_or(&[]);
        let obs = obs_by_exe.get(en).unwrap();
        let (vs, _) = synthesize_version_space(en, exs, obs, &mem, all_exes.len().max(1));
        let best_prog = vs
            .first()
            .map(|(p, _)| p.clone())
            .unwrap_or_else(|| {
                Prog::Fallback(FallbackProg {
                    default_out: Output::default(),
                    echo_stdin: true,
                    table: Vec::new(),
                })
            });

        // Verify exact match on every observation; collect any unmatched residuals ONLY as safety net
        let mut overrides = Vec::new();
        for (inp, out) in obs {
            if eval_prog(&best_prog, inp) != *out {
                overrides.push((inp.clone(), out.clone()));
            }
        }

        // Record solved skill into MemoryStore (only if exact on all observations and non-empty obs!)
        if !obs.is_empty() && overrides.is_empty() && !matches!(best_prog, Prog::Fallback(_)) {
            let q_u = *exe_query_counts.get(en).unwrap_or(&0);
            mem.record_solved_exe(en, exs, obs, &best_prog, q_u, all_exes.len().max(1));
        }

        final_models.push((en.clone(), best_prog, overrides));
    }

    // Sleep phase: consolidate TesseraNet on experience replay buffer!
    mem.sleep_consolidate(seed);

    let source = emit_student(&final_models);
    let saved_mem = mem.save();
    Submission {
        source,
        memory: saved_mem,
    }
}
