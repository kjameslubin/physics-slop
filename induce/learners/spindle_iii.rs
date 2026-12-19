// Spindle: Neural-Symbolic Causal Learner for Unknown Executables (Rust 2021)

// Single compile-time boolean flag to freeze neural updates for ablation.
// Set to true to disable weight training for executable neural circuits and
// the transferable neural search guide.
const FREEZE_NEURAL: bool = false;

// ============================================================================
// Deterministic PRNG and Request Validation
// ============================================================================

struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        let s = seed ^ 0x9E37_79B9_7F4A_7C15u64;
        Self { state: if s == 0 { 0xA076_1D64_78BD_642Fu64 } else { s } }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15u64);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9u64);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EBu64);
        z ^ (z >> 31)
    }

    fn next_usize(&mut self, bound: usize) -> usize {
        if bound <= 1 {
            0
        } else {
            (self.next_u64() as usize) % bound
        }
    }

    fn next_f64_unit(&mut self) -> f64 {
        let bits = self.next_u64() >> 11;
        (bits as f64) * (1.0 / ((1u64 << 53) as f64))
    }

    fn next_f64_signed(&mut self) -> f64 {
        self.next_f64_unit() * 2.0 - 1.0
    }
}

fn is_valid_rel_path(path: &str) -> bool {
    let bytes = path.as_bytes();
    if bytes.is_empty() || bytes.len() > 1024 {
        return false;
    }
    for &b in bytes {
        if b < 32 || b == 127 {
            return false;
        }
    }
    let mut count = 0usize;
    for comp in path.split('/') {
        if comp.is_empty() || comp == "." || comp == ".." {
            return false;
        }
        count += 1;
        if count > 32 {
            return false;
        }
    }
    count > 0
}

fn is_valid_request(req: &Input) -> bool {
    if req.argv.is_empty() || req.argv.len() > 256 {
        return false;
    }
    let mut argv_bytes = 0usize;
    for a in &req.argv {
        let ab = a.as_bytes();
        if ab.contains(&0) {
            return false;
        }
        argv_bytes += ab.len();
        if argv_bytes > 65536 {
            return false;
        }
    }
    if req.stdin.len() > 65536 {
        return false;
    }
    if req.files.len() > 512 {
        return false;
    }
    let mut total_file_bytes = 0usize;
    for (p, data) in &req.files {
        if !is_valid_rel_path(p) {
            return false;
        }
        total_file_bytes += data.len();
        if total_file_bytes > 4 * 1024 * 1024 {
            return false;
        }
    }
    true
}

// ============================================================================
// Safe Elementary Arithmetic Helpers
// ============================================================================

fn safe_div_euclid(a: i64, b: i64) -> i64 {
    if b == 0 {
        0
    } else if a == i64::MIN && b == -1 {
        i64::MAX
    } else {
        a.div_euclid(b)
    }
}

fn safe_rem_euclid(a: i64, b: i64) -> i64 {
    if b == 0 {
        0
    } else if a == i64::MIN && b == -1 {
        0
    } else {
        a.rem_euclid(b)
    }
}

fn eval_binop(op: BinOp, a: i64, b: i64) -> i64 {
    match op {
        BinOp::Add => a.wrapping_add(b),
        BinOp::Sub => a.wrapping_sub(b),
        BinOp::Mul => a.wrapping_mul(b),
        BinOp::DivEuclid => safe_div_euclid(a, b),
        BinOp::RemEuclid => safe_rem_euclid(a, b),
        BinOp::Min => if a < b { a } else { b },
        BinOp::Max => if a > b { a } else { b },
        BinOp::BitXor => a ^ b,
        BinOp::BitAnd => a & b,
        BinOp::BitOr => a | b,
        BinOp::Shl => a.wrapping_shl((b & 63) as u32),
        BinOp::Shr => a.wrapping_shr((b & 63) as u32),
        BinOp::Eq01 => if a == b { 1 } else { 0 },
        BinOp::Lt01 => if a < b { 1 } else { 0 },
        BinOp::Gt01 => if a > b { 1 } else { 0 },
    }
}

fn eval_cmp(op: CmpOp, a: i64, b: i64) -> bool {
    match op {
        CmpOp::Eq => a == b,
        CmpOp::Ne => a != b,
        CmpOp::Lt => a < b,
        CmpOp::Le => a <= b,
        CmpOp::Gt => a > b,
        CmpOp::Ge => a >= b,
    }
}

fn parse_i64_bytes(b: &[u8]) -> Option<i64> {
    if b.is_empty() {
        return None;
    }
    let mut i = 0usize;
    let neg = if b[0] == b'-' {
        i = 1;
        true
    } else if b[0] == b'+' {
        i = 1;
        false
    } else {
        false
    };
    if i >= b.len() {
        return None;
    }
    let mut acc: i128 = 0;
    while i < b.len() {
        let c = b[i];
        if c < b'0' || c > b'9' {
            return None;
        }
        acc = acc * 10 + (c - b'0') as i128;
        if acc > (i64::MAX as i128) + 1 {
            return None;
        }
        i += 1;
    }
    let val = if neg { -acc } else { acc };
    if val < i64::MIN as i128 || val > i64::MAX as i128 {
        None
    } else {
        Some(val as i64)
    }
}

fn parse_i64_str(s: &str) -> Option<i64> {
    parse_i64_bytes(s.trim().as_bytes())
}

fn push_i64_decimal(out: &mut Vec<u8>, v: i64) {
    if v == 0 {
        out.push(b'0');
        return;
    }
    let mut n: u128 = if v < 0 {
        out.push(b'-');
        (-(v as i128)) as u128
    } else {
        v as u128
    };
    let mut buf = [0u8; 24];
    let mut len = 0usize;
    while n > 0 {
        buf[len] = b'0' + (n % 10) as u8;
        n /= 10;
        len += 1;
    }
    while len > 0 {
        len -= 1;
        out.push(buf[len]);
    }
}

// ============================================================================
// Base Program IR: Elementary, Stateful, Compositional + Neural Circuits
// ============================================================================

enum BinOp {
    Add,
    Sub,
    Mul,
    DivEuclid,
    RemEuclid,
    Min,
    Max,
    BitXor,
    BitAnd,
    BitOr,
    Shl,
    Shr,
    Eq01,
    Lt01,
    Gt01,
}

impl Copy for BinOp {}
impl Clone for BinOp {
    fn clone(&self) -> Self { *self }
}
impl PartialEq for BinOp {
    fn eq(&self, o: &Self) -> bool { self.tag() == o.tag() }
}
impl Eq for BinOp {}
impl BinOp {
    fn tag(self) -> u8 {
        match self {
            BinOp::Add => 0, BinOp::Sub => 1, BinOp::Mul => 2,
            BinOp::DivEuclid => 3, BinOp::RemEuclid => 4,
            BinOp::Min => 5, BinOp::Max => 6,
            BinOp::BitXor => 7, BinOp::BitAnd => 8, BinOp::BitOr => 9,
            BinOp::Shl => 10, BinOp::Shr => 11,
            BinOp::Eq01 => 12, BinOp::Lt01 => 13, BinOp::Gt01 => 14,
        }
    }
    fn from_tag(t: u8) -> Option<Self> {
        match t {
            0 => Some(BinOp::Add), 1 => Some(BinOp::Sub), 2 => Some(BinOp::Mul),
            3 => Some(BinOp::DivEuclid), 4 => Some(BinOp::RemEuclid),
            5 => Some(BinOp::Min), 6 => Some(BinOp::Max),
            7 => Some(BinOp::BitXor), 8 => Some(BinOp::BitAnd), 9 => Some(BinOp::BitOr),
            10 => Some(BinOp::Shl), 11 => Some(BinOp::Shr),
            12 => Some(BinOp::Eq01), 13 => Some(BinOp::Lt01), 14 => Some(BinOp::Gt01),
            _ => None,
        }
    }
}

enum CmpOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl Copy for CmpOp {}
impl Clone for CmpOp {
    fn clone(&self) -> Self { *self }
}
impl PartialEq for CmpOp {
    fn eq(&self, o: &Self) -> bool { self.tag() == o.tag() }
}
impl Eq for CmpOp {}
impl CmpOp {
    fn tag(self) -> u8 {
        match self {
            CmpOp::Eq => 0, CmpOp::Ne => 1, CmpOp::Lt => 2,
            CmpOp::Le => 3, CmpOp::Gt => 4, CmpOp::Ge => 5,
        }
    }
}

enum ScanDir {
    L2R,
    R2LKeepOrder,
    R2LRevOrder,
}

impl Copy for ScanDir {}
impl Clone for ScanDir {
    fn clone(&self) -> Self { *self }
}
impl PartialEq for ScanDir {
    fn eq(&self, o: &Self) -> bool { self.tag() == o.tag() }
}
impl Eq for ScanDir {}
impl ScanDir {
    fn tag(self) -> u8 {
        match self {
            ScanDir::L2R => 0,
            ScanDir::R2LKeepOrder => 1,
            ScanDir::R2LRevOrder => 2,
        }
    }
    fn from_tag(t: u8) -> Option<Self> {
        match t {
            0 => Some(ScanDir::L2R),
            1 => Some(ScanDir::R2LKeepOrder),
            2 => Some(ScanDir::R2LRevOrder),
            _ => None,
        }
    }
}

enum ScalarVal {
    Const(i64),
    ArgInt(usize),
    SeqLen,
    SeqFirst,
    SeqLast,
    SeqSum,
    SeqMin,
    SeqMax,
}

impl Clone for ScalarVal {
    fn clone(&self) -> Self {
        match self {
            ScalarVal::Const(v) => ScalarVal::Const(*v),
            ScalarVal::ArgInt(i) => ScalarVal::ArgInt(*i),
            ScalarVal::SeqLen => ScalarVal::SeqLen,
            ScalarVal::SeqFirst => ScalarVal::SeqFirst,
            ScalarVal::SeqLast => ScalarVal::SeqLast,
            ScalarVal::SeqSum => ScalarVal::SeqSum,
            ScalarVal::SeqMin => ScalarVal::SeqMin,
            ScalarVal::SeqMax => ScalarVal::SeqMax,
        }
    }
}
impl PartialEq for ScalarVal {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (ScalarVal::Const(a), ScalarVal::Const(b)) => a == b,
            (ScalarVal::ArgInt(a), ScalarVal::ArgInt(b)) => a == b,
            (ScalarVal::SeqLen, ScalarVal::SeqLen) => true,
            (ScalarVal::SeqFirst, ScalarVal::SeqFirst) => true,
            (ScalarVal::SeqLast, ScalarVal::SeqLast) => true,
            (ScalarVal::SeqSum, ScalarVal::SeqSum) => true,
            (ScalarVal::SeqMin, ScalarVal::SeqMin) => true,
            (ScalarVal::SeqMax, ScalarVal::SeqMax) => true,
            _ => false,
        }
    }
}

enum PadMode {
    Const(i64),
    ClampEdge,
    Cyclic,
}

impl Copy for PadMode {}
impl Clone for PadMode {
    fn clone(&self) -> Self { *self }
}
impl PartialEq for PadMode {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (PadMode::Const(a), PadMode::Const(b)) => a == b,
            (PadMode::ClampEdge, PadMode::ClampEdge) => true,
            (PadMode::Cyclic, PadMode::Cyclic) => true,
            _ => false,
        }
    }
}
impl Eq for PadMode {}
impl PadMode {
    fn tag(self) -> u8 {
        match self {
            PadMode::Const(_) => 0,
            PadMode::ClampEdge => 1,
            PadMode::Cyclic => 2,
        }
    }
    fn val(self) -> i64 {
        match self {
            PadMode::Const(c) => c,
            _ => 0,
        }
    }
}

enum StepExpr {
    Item,
    Idx,
    Len,
    S0,
    S1,
    SeqRel { offset: i32, pad_mode: PadMode },
    ArgInt(usize),
    Const(i64),
    Neg(Box<StepExpr>),
    Abs(Box<StepExpr>),
    Not01(Box<StepExpr>),
    Bin(BinOp, Box<StepExpr>, Box<StepExpr>),
    Cmp(CmpOp, Box<StepExpr>, Box<StepExpr>),
    If(Box<StepExpr>, Box<StepExpr>, Box<StepExpr>),
}

impl Clone for StepExpr {
    fn clone(&self) -> Self {
        match self {
            StepExpr::Item => StepExpr::Item,
            StepExpr::Idx => StepExpr::Idx,
            StepExpr::Len => StepExpr::Len,
            StepExpr::S0 => StepExpr::S0,
            StepExpr::S1 => StepExpr::S1,
            StepExpr::SeqRel { offset, pad_mode } => StepExpr::SeqRel { offset: *offset, pad_mode: *pad_mode },
            StepExpr::ArgInt(i) => StepExpr::ArgInt(*i),
            StepExpr::Const(c) => StepExpr::Const(*c),
            StepExpr::Neg(a) => StepExpr::Neg(Box::new((**a).clone())),
            StepExpr::Abs(a) => StepExpr::Abs(Box::new((**a).clone())),
            StepExpr::Not01(a) => StepExpr::Not01(Box::new((**a).clone())),
            StepExpr::Bin(op, a, b) => StepExpr::Bin(*op, Box::new((**a).clone()), Box::new((**b).clone())),
            StepExpr::Cmp(op, a, b) => StepExpr::Cmp(*op, Box::new((**a).clone()), Box::new((**b).clone())),
            StepExpr::If(c, t, e) => StepExpr::If(Box::new((**c).clone()), Box::new((**t).clone()), Box::new((**e).clone())),
        }
    }
}
impl PartialEq for StepExpr {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (StepExpr::Item, StepExpr::Item) => true,
            (StepExpr::Idx, StepExpr::Idx) => true,
            (StepExpr::Len, StepExpr::Len) => true,
            (StepExpr::S0, StepExpr::S0) => true,
            (StepExpr::S1, StepExpr::S1) => true,
            (StepExpr::SeqRel { offset: o1, pad_mode: p1 }, StepExpr::SeqRel { offset: o2, pad_mode: p2 }) => o1 == o2 && p1 == p2,
            (StepExpr::ArgInt(a), StepExpr::ArgInt(b)) => a == b,
            (StepExpr::Const(a), StepExpr::Const(b)) => a == b,
            (StepExpr::Neg(a), StepExpr::Neg(b)) => a == b,
            (StepExpr::Abs(a), StepExpr::Abs(b)) => a == b,
            (StepExpr::Not01(a), StepExpr::Not01(b)) => a == b,
            (StepExpr::Bin(o1, a1, b1), StepExpr::Bin(o2, a2, b2)) => o1 == o2 && a1 == a2 && b1 == b2,
            (StepExpr::Cmp(o1, a1, b1), StepExpr::Cmp(o2, a2, b2)) => o1 == o2 && a1 == a2 && b1 == b2,
            (StepExpr::If(c1, t1, e1), StepExpr::If(c2, t2, e2)) => c1 == c2 && t1 == t2 && e1 == e2,
            _ => false,
        }
    }
}

enum EmitRule {
    None,
    One(StepExpr),
    IfOne { cond: StepExpr, val: StepExpr },
    IfTwo { cond: StepExpr, v1: StepExpr, v2: StepExpr },
    Pair(StepExpr, StepExpr),
    CondList { cond: StepExpr, then_vals: Vec<StepExpr>, else_vals: Vec<StepExpr> },
    Repeat { count: StepExpr, val: StepExpr },
}

impl Clone for EmitRule {
    fn clone(&self) -> Self {
        match self {
            EmitRule::None => EmitRule::None,
            EmitRule::One(e) => EmitRule::One(e.clone()),
            EmitRule::IfOne { cond, val } => EmitRule::IfOne { cond: cond.clone(), val: val.clone() },
            EmitRule::IfTwo { cond, v1, v2 } => EmitRule::IfTwo { cond: cond.clone(), v1: v1.clone(), v2: v2.clone() },
            EmitRule::Pair(a, b) => EmitRule::Pair(a.clone(), b.clone()),
            EmitRule::CondList { cond, then_vals, else_vals } => EmitRule::CondList {
                cond: cond.clone(),
                then_vals: then_vals.clone(),
                else_vals: else_vals.clone(),
            },
            EmitRule::Repeat { count, val } => EmitRule::Repeat { count: count.clone(), val: val.clone() },
        }
    }
}
impl PartialEq for EmitRule {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (EmitRule::None, EmitRule::None) => true,
            (EmitRule::One(a), EmitRule::One(b)) => a == b,
            (EmitRule::IfOne { cond: c1, val: v1 }, EmitRule::IfOne { cond: c2, val: v2 }) => c1 == c2 && v1 == v2,
            (EmitRule::IfTwo { cond: c1, v1: a1, v2: b1 }, EmitRule::IfTwo { cond: c2, v1: a2, v2: b2 }) => c1 == c2 && a1 == a2 && b1 == b2,
            (EmitRule::Pair(a1, b1), EmitRule::Pair(a2, b2)) => a1 == a2 && b1 == b2,
            (EmitRule::CondList { cond: c1, then_vals: t1, else_vals: e1 }, EmitRule::CondList { cond: c2, then_vals: t2, else_vals: e2 }) => c1 == c2 && t1 == t2 && e1 == e2,
            (EmitRule::Repeat { count: c1, val: v1 }, EmitRule::Repeat { count: c2, val: v2 }) => c1 == c2 && v1 == v2,
            _ => false,
        }
    }
}

enum FlushRule {
    None,
    One(StepExpr),
    IfNonEmpty(Vec<StepExpr>),
    If { cond: StepExpr, vals: Vec<StepExpr> },
}

impl Clone for FlushRule {
    fn clone(&self) -> Self {
        match self {
            FlushRule::None => FlushRule::None,
            FlushRule::One(e) => FlushRule::One(e.clone()),
            FlushRule::IfNonEmpty(v) => FlushRule::IfNonEmpty(v.clone()),
            FlushRule::If { cond, vals } => FlushRule::If { cond: cond.clone(), vals: vals.clone() },
        }
    }
}
impl PartialEq for FlushRule {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (FlushRule::None, FlushRule::None) => true,
            (FlushRule::One(a), FlushRule::One(b)) => a == b,
            (FlushRule::IfNonEmpty(a), FlushRule::IfNonEmpty(b)) => a == b,
            (FlushRule::If { cond: c1, vals: v1 }, FlushRule::If { cond: c2, vals: v2 }) => c1 == c2 && v1 == v2,
            _ => false,
        }
    }
}

struct Transducer {
    dir: ScanDir,
    init_s0: ScalarVal,
    init_s1: ScalarVal,
    step_emit: EmitRule,
    next_s0: StepExpr,
    next_s1: StepExpr,
    flush: FlushRule,
}

impl Clone for Transducer {
    fn clone(&self) -> Self {
        Self {
            dir: self.dir,
            init_s0: self.init_s0.clone(),
            init_s1: self.init_s1.clone(),
            step_emit: self.step_emit.clone(),
            next_s0: self.next_s0.clone(),
            next_s1: self.next_s1.clone(),
            flush: self.flush.clone(),
        }
    }
}
impl PartialEq for Transducer {
    fn eq(&self, o: &Self) -> bool {
        self.dir == o.dir
            && self.init_s0 == o.init_s0
            && self.init_s1 == o.init_s1
            && self.step_emit == o.step_emit
            && self.next_s0 == o.next_s0
            && self.next_s1 == o.next_s1
            && self.flush == o.flush
    }
}

enum Activation {
    Linear,
    Relu,
    Tanh,
    Clip01,
}

impl Copy for Activation {}
impl Clone for Activation {
    fn clone(&self) -> Self { *self }
}
impl PartialEq for Activation {
    fn eq(&self, o: &Self) -> bool { self.tag() == o.tag() }
}
impl Eq for Activation {}
impl Activation {
    fn tag(self) -> u8 {
        match self {
            Activation::Linear => 0,
            Activation::Relu => 1,
            Activation::Tanh => 2,
            Activation::Clip01 => 3,
        }
    }
    fn from_tag(t: u8) -> Option<Self> {
        match t {
            0 => Some(Activation::Linear),
            1 => Some(Activation::Relu),
            2 => Some(Activation::Tanh),
            3 => Some(Activation::Clip01),
            _ => None,
        }
    }
    fn apply(self, x: f64) -> f64 {
        match self {
            Activation::Linear => x,
            Activation::Relu => if x > 0.0 { x } else { 0.0 },
            Activation::Tanh => x.tanh(),
            Activation::Clip01 => x.clamp(0.0, 1.0),
        }
    }
    fn deriv_from_pre(self, pre: f64, post: f64) -> f64 {
        match self {
            Activation::Linear => 1.0,
            Activation::Relu => if pre > 0.0 { 1.0 } else { 0.0 },
            Activation::Tanh => 1.0 - post * post,
            Activation::Clip01 => if pre > 0.0 && pre < 1.0 { 1.0 } else { 0.0 },
        }
    }
}

struct MealyMachine {
    dir: ScanDir,
    n_states: usize,
    init_state: usize,
    sym_offset: i64,
    alpha_size: usize,
    next_state: Vec<u8>,
    out_val: Vec<i64>,
}

impl Clone for MealyMachine {
    fn clone(&self) -> Self {
        Self {
            dir: self.dir,
            n_states: self.n_states,
            init_state: self.init_state,
            sym_offset: self.sym_offset,
            alpha_size: self.alpha_size,
            next_state: self.next_state.clone(),
            out_val: self.out_val.clone(),
        }
    }
}
impl PartialEq for MealyMachine {
    fn eq(&self, o: &Self) -> bool {
        self.dir == o.dir
            && self.n_states == o.n_states
            && self.init_state == o.init_state
            && self.sym_offset == o.sym_offset
            && self.alpha_size == o.alpha_size
            && self.next_state == o.next_state
            && self.out_val == o.out_val
    }
}

struct NeuralRnnCircuit {
    dir: ScanDir,
    hidden_dim: usize,
    act: Activation,
    input_lags: usize,
    cyclic_pad: bool,
    emit_stride: usize,
    flush_partial: bool,
    input_scale: f64,
    output_scale: f64,
    h0: Vec<f64>,
    w_hh: Vec<f64>,
    w_hx: Vec<f64>,
    b_h: Vec<f64>,
    w_yh: Vec<f64>,
    w_yx: Vec<f64>,
    b_y: f64,
    has_emit_gate: bool,
    w_gh: Vec<f64>,
    w_gx: Vec<f64>,
    b_g: f64,
    emit_final_only: bool,
    post_rem: Option<i64>,
    post_clamp: Option<(i64, i64)>,
}

impl Clone for NeuralRnnCircuit {
    fn clone(&self) -> Self {
        Self {
            dir: self.dir,
            hidden_dim: self.hidden_dim,
            act: self.act,
            input_lags: self.input_lags,
            cyclic_pad: self.cyclic_pad,
            emit_stride: self.emit_stride,
            flush_partial: self.flush_partial,
            input_scale: self.input_scale,
            output_scale: self.output_scale,
            h0: self.h0.clone(),
            w_hh: self.w_hh.clone(),
            w_hx: self.w_hx.clone(),
            b_h: self.b_h.clone(),
            w_yh: self.w_yh.clone(),
            w_yx: self.w_yx.clone(),
            b_y: self.b_y,
            has_emit_gate: self.has_emit_gate,
            w_gh: self.w_gh.clone(),
            w_gx: self.w_gx.clone(),
            b_g: self.b_g,
            emit_final_only: self.emit_final_only,
            post_rem: self.post_rem,
            post_clamp: self.post_clamp,
        }
    }
}

struct NeuralMlpCircuit {
    radius: usize,
    causal_only: bool,
    cyclic_pad: bool,
    pad_val: f64,
    hidden_dim: usize,
    act: Activation,
    input_scale: f64,
    output_scale: f64,
    w1: Vec<f64>,
    b1: Vec<f64>,
    w2: Vec<f64>,
    w_skip: Vec<f64>,
    b2: f64,
    has_emit_gate: bool,
    w_g1: Vec<f64>,
    b_g: f64,
    post_rem: Option<i64>,
    post_clamp: Option<(i64, i64)>,
}

impl Clone for NeuralMlpCircuit {
    fn clone(&self) -> Self {
        Self {
            radius: self.radius,
            causal_only: self.causal_only,
            cyclic_pad: self.cyclic_pad,
            pad_val: self.pad_val,
            hidden_dim: self.hidden_dim,
            act: self.act,
            input_scale: self.input_scale,
            output_scale: self.output_scale,
            w1: self.w1.clone(),
            b1: self.b1.clone(),
            w2: self.w2.clone(),
            w_skip: self.w_skip.clone(),
            b2: self.b2,
            has_emit_gate: self.has_emit_gate,
            w_g1: self.w_g1.clone(),
            b_g: self.b_g,
            post_rem: self.post_rem,
            post_clamp: self.post_clamp,
        }
    }
}

enum AuxSeqSource {
    SecondInput,
    ReversedSelf,
    Indices,
    ShiftedLeft(usize),
    ShiftedRight(usize),
    HalfSplit,
}

impl Copy for AuxSeqSource {}
impl Clone for AuxSeqSource {
    fn clone(&self) -> Self { *self }
}
impl PartialEq for AuxSeqSource {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (AuxSeqSource::SecondInput, AuxSeqSource::SecondInput) => true,
            (AuxSeqSource::ReversedSelf, AuxSeqSource::ReversedSelf) => true,
            (AuxSeqSource::Indices, AuxSeqSource::Indices) => true,
            (AuxSeqSource::ShiftedLeft(a), AuxSeqSource::ShiftedLeft(b)) => a == b,
            (AuxSeqSource::ShiftedRight(a), AuxSeqSource::ShiftedRight(b)) => a == b,
            (AuxSeqSource::HalfSplit, AuxSeqSource::HalfSplit) => true,
            _ => false,
        }
    }
}

enum ZipMode {
    TruncMin,
    ExactOrEmpty,
}

impl Copy for ZipMode {}
impl Clone for ZipMode {
    fn clone(&self) -> Self { *self }
}
impl PartialEq for ZipMode {
    fn eq(&self, o: &Self) -> bool {
        matches!((self, o), (ZipMode::TruncMin, ZipMode::TruncMin) | (ZipMode::ExactOrEmpty, ZipMode::ExactOrEmpty))
    }
}

enum ReduceOp {
    Sum,
    Prod,
    Min,
    Max,
    Len,
    XorSum,
    CountGt(i64),
    CountEq(i64),
    CountLt(i64),
    ArgMax,
    ArgMin,
}

impl Clone for ReduceOp {
    fn clone(&self) -> Self {
        match self {
            ReduceOp::Sum => ReduceOp::Sum,
            ReduceOp::Prod => ReduceOp::Prod,
            ReduceOp::Min => ReduceOp::Min,
            ReduceOp::Max => ReduceOp::Max,
            ReduceOp::Len => ReduceOp::Len,
            ReduceOp::XorSum => ReduceOp::XorSum,
            ReduceOp::CountGt(c) => ReduceOp::CountGt(*c),
            ReduceOp::CountEq(c) => ReduceOp::CountEq(*c),
            ReduceOp::CountLt(c) => ReduceOp::CountLt(*c),
            ReduceOp::ArgMax => ReduceOp::ArgMax,
            ReduceOp::ArgMin => ReduceOp::ArgMin,
        }
    }
}
impl PartialEq for ReduceOp {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (ReduceOp::Sum, ReduceOp::Sum) => true,
            (ReduceOp::Prod, ReduceOp::Prod) => true,
            (ReduceOp::Min, ReduceOp::Min) => true,
            (ReduceOp::Max, ReduceOp::Max) => true,
            (ReduceOp::Len, ReduceOp::Len) => true,
            (ReduceOp::XorSum, ReduceOp::XorSum) => true,
            (ReduceOp::CountGt(a), ReduceOp::CountGt(b)) => a == b,
            (ReduceOp::CountEq(a), ReduceOp::CountEq(b)) => a == b,
            (ReduceOp::CountLt(a), ReduceOp::CountLt(b)) => a == b,
            (ReduceOp::ArgMax, ReduceOp::ArgMax) => true,
            (ReduceOp::ArgMin, ReduceOp::ArgMin) => true,
            _ => false,
        }
    }
}

enum SeqOp {
    BroadcastScalar { op: BinOp, rhs: ScalarVal, swap: bool },
    ZipStrict { op: BinOp, rhs: AuxSeqSource, mode: ZipMode },
    Reverse,
    SortAsc,
    SortDesc,
    UniqueGlobal,
    Take(ScalarVal),
    Drop(ScalarVal),
    TakeRight(ScalarVal),
    DropRight(ScalarVal),
    Stride { step: usize, offset: usize },
    RotateLeft(ScalarVal),
    RotateRight(ScalarVal),
    RepeatEach(ScalarVal),
    Reduce(ReduceOp),
    Transduce(Transducer),
    Mealy(MealyMachine),
    NeuralRnn(NeuralRnnCircuit),
    NeuralMlp(NeuralMlpCircuit),
}

impl Clone for SeqOp {
    fn clone(&self) -> Self {
        match self {
            SeqOp::BroadcastScalar { op, rhs, swap } => SeqOp::BroadcastScalar { op: *op, rhs: rhs.clone(), swap: *swap },
            SeqOp::ZipStrict { op, rhs, mode } => SeqOp::ZipStrict { op: *op, rhs: *rhs, mode: *mode },
            SeqOp::Reverse => SeqOp::Reverse,
            SeqOp::SortAsc => SeqOp::SortAsc,
            SeqOp::SortDesc => SeqOp::SortDesc,
            SeqOp::UniqueGlobal => SeqOp::UniqueGlobal,
            SeqOp::Take(s) => SeqOp::Take(s.clone()),
            SeqOp::Drop(s) => SeqOp::Drop(s.clone()),
            SeqOp::TakeRight(s) => SeqOp::TakeRight(s.clone()),
            SeqOp::DropRight(s) => SeqOp::DropRight(s.clone()),
            SeqOp::Stride { step, offset } => SeqOp::Stride { step: *step, offset: *offset },
            SeqOp::RotateLeft(s) => SeqOp::RotateLeft(s.clone()),
            SeqOp::RotateRight(s) => SeqOp::RotateRight(s.clone()),
            SeqOp::RepeatEach(s) => SeqOp::RepeatEach(s.clone()),
            SeqOp::Reduce(r) => SeqOp::Reduce(r.clone()),
            SeqOp::Transduce(t) => SeqOp::Transduce(t.clone()),
            SeqOp::Mealy(m) => SeqOp::Mealy(m.clone()),
            SeqOp::NeuralRnn(n) => SeqOp::NeuralRnn(n.clone()),
            SeqOp::NeuralMlp(n) => SeqOp::NeuralMlp(n.clone()),
        }
    }
}

enum TrailingNl {
    Always,
    WhenNonEmpty,
    MatchInput,
    Never,
}

impl Copy for TrailingNl {}
impl Clone for TrailingNl {
    fn clone(&self) -> Self { *self }
}
impl PartialEq for TrailingNl {
    fn eq(&self, o: &Self) -> bool {
        matches!(
            (self, o),
            (TrailingNl::Always, TrailingNl::Always)
                | (TrailingNl::WhenNonEmpty, TrailingNl::WhenNonEmpty)
                | (TrailingNl::MatchInput, TrailingNl::MatchInput)
                | (TrailingNl::Never, TrailingNl::Never)
        )
    }
}

struct IntSeqCodec {
    sep: Vec<u8>,
    trailing_nl: TrailingNl,
}

impl Clone for IntSeqCodec {
    fn clone(&self) -> Self {
        Self { sep: self.sep.clone(), trailing_nl: self.trailing_nl }
    }
}
impl PartialEq for IntSeqCodec {
    fn eq(&self, o: &Self) -> bool {
        self.sep == o.sep && self.trailing_nl == o.trailing_nl
    }
}

enum ByteOutMode {
    Clamp,
    Wrap256,
}

impl Copy for ByteOutMode {}
impl Clone for ByteOutMode {
    fn clone(&self) -> Self { *self }
}
impl PartialEq for ByteOutMode {
    fn eq(&self, o: &Self) -> bool {
        matches!((self, o), (ByteOutMode::Clamp, ByteOutMode::Clamp) | (ByteOutMode::Wrap256, ByteOutMode::Wrap256))
    }
}

enum PathExpr {
    Const(String),
    Arg(usize),
    LastArg,
    PrefixArg(String, usize),
    SuffixArg(usize, String),
}

impl Clone for PathExpr {
    fn clone(&self) -> Self {
        match self {
            PathExpr::Const(s) => PathExpr::Const(s.clone()),
            PathExpr::Arg(i) => PathExpr::Arg(*i),
            PathExpr::LastArg => PathExpr::LastArg,
            PathExpr::PrefixArg(p, i) => PathExpr::PrefixArg(p.clone(), *i),
            PathExpr::SuffixArg(i, s) => PathExpr::SuffixArg(*i, s.clone()),
        }
    }
}
impl PartialEq for PathExpr {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (PathExpr::Const(a), PathExpr::Const(b)) => a == b,
            (PathExpr::Arg(a), PathExpr::Arg(b)) => a == b,
            (PathExpr::LastArg, PathExpr::LastArg) => true,
            (PathExpr::PrefixArg(p1, i1), PathExpr::PrefixArg(p2, i2)) => p1 == p2 && i1 == i2,
            (PathExpr::SuffixArg(i1, s1), PathExpr::SuffixArg(i2, s2)) => i1 == i2 && s1 == s2,
            _ => false,
        }
    }
}

enum SourceExpr {
    Stdin,
    File(PathExpr),
    ArgBytes(usize),
    ArgJoin(usize, Vec<u8>),
    FileNamesJoined(Vec<u8>, bool),
    CurrentFile,
}

impl Clone for SourceExpr {
    fn clone(&self) -> Self {
        match self {
            SourceExpr::Stdin => SourceExpr::Stdin,
            SourceExpr::File(p) => SourceExpr::File(p.clone()),
            SourceExpr::ArgBytes(i) => SourceExpr::ArgBytes(*i),
            SourceExpr::ArgJoin(i, s) => SourceExpr::ArgJoin(*i, s.clone()),
            SourceExpr::FileNamesJoined(s, nl) => SourceExpr::FileNamesJoined(s.clone(), *nl),
            SourceExpr::CurrentFile => SourceExpr::CurrentFile,
        }
    }
}
impl PartialEq for SourceExpr {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (SourceExpr::Stdin, SourceExpr::Stdin) => true,
            (SourceExpr::File(a), SourceExpr::File(b)) => a == b,
            (SourceExpr::ArgBytes(a), SourceExpr::ArgBytes(b)) => a == b,
            (SourceExpr::ArgJoin(i1, s1), SourceExpr::ArgJoin(i2, s2)) => i1 == i2 && s1 == s2,
            (SourceExpr::FileNamesJoined(s1, n1), SourceExpr::FileNamesJoined(s2, n2)) => s1 == s2 && n1 == n2,
            (SourceExpr::CurrentFile, SourceExpr::CurrentFile) => true,
            _ => false,
        }
    }
}

enum LinePred {
    NonEmpty,
    ContainsArg(usize),
    StartsArg(usize),
    Not(Box<LinePred>),
}

impl Clone for LinePred {
    fn clone(&self) -> Self {
        match self {
            LinePred::NonEmpty => LinePred::NonEmpty,
            LinePred::ContainsArg(i) => LinePred::ContainsArg(*i),
            LinePred::StartsArg(i) => LinePred::StartsArg(*i),
            LinePred::Not(p) => LinePred::Not(Box::new((**p).clone())),
        }
    }
}

enum LineOp {
    Reverse,
    Sort { desc: bool, unique: bool },
    DedupAdj,
    DedupGlobal,
    Take(ScalarVal),
    Drop(ScalarVal),
    TakeLast(ScalarVal),
    DropLast(ScalarVal),
    Filter(LinePred),
    MapBytes { ops: Vec<SeqOp>, out_mode: ByteOutMode },
    MapInts { in_codec: IntSeqCodec, out_codec: IntSeqCodec, ops: Vec<SeqOp> },
    Join(Vec<u8>, bool),
    Decorate { prefix: Vec<u8>, suffix: Vec<u8>, numbered: bool, start: i64, num_sep: Vec<u8> },
    SelectField { delim: u8, field: ScalarVal },
}

impl Clone for LineOp {
    fn clone(&self) -> Self {
        match self {
            LineOp::Reverse => LineOp::Reverse,
            LineOp::Sort { desc, unique } => LineOp::Sort { desc: *desc, unique: *unique },
            LineOp::DedupAdj => LineOp::DedupAdj,
            LineOp::DedupGlobal => LineOp::DedupGlobal,
            LineOp::Take(s) => LineOp::Take(s.clone()),
            LineOp::Drop(s) => LineOp::Drop(s.clone()),
            LineOp::TakeLast(s) => LineOp::TakeLast(s.clone()),
            LineOp::DropLast(s) => LineOp::DropLast(s.clone()),
            LineOp::Filter(p) => LineOp::Filter(p.clone()),
            LineOp::MapBytes { ops, out_mode } => LineOp::MapBytes { ops: ops.clone(), out_mode: *out_mode },
            LineOp::MapInts { in_codec, out_codec, ops } => LineOp::MapInts {
                in_codec: in_codec.clone(),
                out_codec: out_codec.clone(),
                ops: ops.clone(),
            },
            LineOp::Join(s, nl) => LineOp::Join(s.clone(), *nl),
            LineOp::Decorate { prefix, suffix, numbered, start, num_sep } => LineOp::Decorate {
                prefix: prefix.clone(),
                suffix: suffix.clone(),
                numbered: *numbered,
                start: *start,
                num_sep: num_sep.clone(),
            },
            LineOp::SelectField { delim, field } => LineOp::SelectField { delim: *delim, field: field.clone() },
        }
    }
}

enum ScalarExpr {
    Argc,
    ArgInt(usize),
    ByteLen(SourceExpr),
    LineCount(SourceExpr),
    WordCount(SourceExpr),
    FileCount,
}

impl Clone for ScalarExpr {
    fn clone(&self) -> Self {
        match self {
            ScalarExpr::Argc => ScalarExpr::Argc,
            ScalarExpr::ArgInt(i) => ScalarExpr::ArgInt(*i),
            ScalarExpr::ByteLen(s) => ScalarExpr::ByteLen(s.clone()),
            ScalarExpr::LineCount(s) => ScalarExpr::LineCount(s.clone()),
            ScalarExpr::WordCount(s) => ScalarExpr::WordCount(s.clone()),
            ScalarExpr::FileCount => ScalarExpr::FileCount,
        }
    }
}

enum TemplatePart {
    Lit(Vec<u8>),
    Arg(usize),
}

impl Clone for TemplatePart {
    fn clone(&self) -> Self {
        match self {
            TemplatePart::Lit(b) => TemplatePart::Lit(b.clone()),
            TemplatePart::Arg(i) => TemplatePart::Arg(*i),
        }
    }
}

struct ByteSeqCodec {
    strip_in_nl: bool,
    trailing_nl: TrailingNl,
    in_offset: u8,
    out_offset: u8,
    out_mode: ByteOutMode,
}

impl Copy for ByteSeqCodec {}
impl Clone for ByteSeqCodec {
    fn clone(&self) -> Self { *self }
}
impl PartialEq for ByteSeqCodec {
    fn eq(&self, o: &Self) -> bool {
        self.strip_in_nl == o.strip_in_nl
            && self.trailing_nl == o.trailing_nl
            && self.in_offset == o.in_offset
            && self.out_offset == o.out_offset
            && self.out_mode == o.out_mode
    }
}
impl Eq for ByteSeqCodec {}

enum ByteExpr {
    Empty,
    Const(Vec<u8>),
    Source(SourceExpr),
    Template(Vec<TemplatePart>),
    IntSeqPipe {
        src: SourceExpr,
        src2: Option<SourceExpr>,
        in_codec: IntSeqCodec,
        out_codec: IntSeqCodec,
        ops: Vec<SeqOp>,
    },
    ByteSeqPipe {
        src: SourceExpr,
        src2: Option<SourceExpr>,
        codec: ByteSeqCodec,
        ops: Vec<SeqOp>,
    },
    LinePipe {
        src: SourceExpr,
        op: LineOp,
    },
    ScalarText {
        expr: ScalarExpr,
        suffix: Vec<u8>,
    },
}

impl Clone for ByteExpr {
    fn clone(&self) -> Self {
        match self {
            ByteExpr::Empty => ByteExpr::Empty,
            ByteExpr::Const(b) => ByteExpr::Const(b.clone()),
            ByteExpr::Source(s) => ByteExpr::Source(s.clone()),
            ByteExpr::Template(p) => ByteExpr::Template(p.clone()),
            ByteExpr::IntSeqPipe { src, src2, in_codec, out_codec, ops } => ByteExpr::IntSeqPipe {
                src: src.clone(),
                src2: src2.clone(),
                in_codec: in_codec.clone(),
                out_codec: out_codec.clone(),
                ops: ops.clone(),
            },
            ByteExpr::ByteSeqPipe { src, src2, codec, ops } => ByteExpr::ByteSeqPipe {
                src: src.clone(),
                src2: src2.clone(),
                codec: *codec,
                ops: ops.clone(),
            },
            ByteExpr::LinePipe { src, op } => ByteExpr::LinePipe { src: src.clone(), op: op.clone() },
            ByteExpr::ScalarText { expr, suffix } => ByteExpr::ScalarText { expr: expr.clone(), suffix: suffix.clone() },
        }
    }
}

enum FileOp {
    Write { path: PathExpr, content: ByteExpr },
    Append { path: PathExpr, content: ByteExpr },
    Delete { path: PathExpr },
    Copy { src: PathExpr, dst: PathExpr },
    Rename { src: PathExpr, dst: PathExpr },
    TransformAll { content: ByteExpr },
}

impl Clone for FileOp {
    fn clone(&self) -> Self {
        match self {
            FileOp::Write { path, content } => FileOp::Write { path: path.clone(), content: content.clone() },
            FileOp::Append { path, content } => FileOp::Append { path: path.clone(), content: content.clone() },
            FileOp::Delete { path } => FileOp::Delete { path: path.clone() },
            FileOp::Copy { src, dst } => FileOp::Copy { src: src.clone(), dst: dst.clone() },
            FileOp::Rename { src, dst } => FileOp::Rename { src: src.clone(), dst: dst.clone() },
            FileOp::TransformAll { content } => FileOp::TransformAll { content: content.clone() },
        }
    }
}

enum FilePlan {
    Unchanged,
    Clear,
    Ops(Vec<FileOp>),
}

impl Clone for FilePlan {
    fn clone(&self) -> Self {
        match self {
            FilePlan::Unchanged => FilePlan::Unchanged,
            FilePlan::Clear => FilePlan::Clear,
            FilePlan::Ops(v) => FilePlan::Ops(v.clone()),
        }
    }
}

enum ExitExpr {
    Const(i32),
}

impl Clone for ExitExpr {
    fn clone(&self) -> Self {
        match self {
            ExitExpr::Const(c) => ExitExpr::Const(*c),
        }
    }
}

struct ActionPlan {
    exit_code: ExitExpr,
    stdout: ByteExpr,
    stderr: ByteExpr,
    files: FilePlan,
}

impl Clone for ActionPlan {
    fn clone(&self) -> Self {
        Self {
            exit_code: self.exit_code.clone(),
            stdout: self.stdout.clone(),
            stderr: self.stderr.clone(),
            files: self.files.clone(),
        }
    }
}

enum GuardPred {
    ArgcCmp(CmpOp, usize),
    ArgEq(usize, Vec<u8>),
    ArgIsInt(usize),
    ArgIntCmp(usize, CmpOp, i64),
    FileExists(PathExpr),
    FileEmpty(PathExpr),
    StdinEmpty,
    IntSeqParseOk(SourceExpr, IntSeqCodec),
    BytesInRange { src: SourceExpr, strip_nl: bool, lo: u8, hi: u8 },
    SeqLenCmp(SourceExpr, Option<IntSeqCodec>, CmpOp, usize),
    TwoSeqLenNeq(SourceExpr, SourceExpr, Option<IntSeqCodec>),
    Not(Box<GuardPred>),
    And(Box<GuardPred>, Box<GuardPred>),
    Or(Box<GuardPred>, Box<GuardPred>),
}

impl Clone for GuardPred {
    fn clone(&self) -> Self {
        match self {
            GuardPred::ArgcCmp(op, v) => GuardPred::ArgcCmp(*op, *v),
            GuardPred::ArgEq(i, b) => GuardPred::ArgEq(*i, b.clone()),
            GuardPred::ArgIsInt(i) => GuardPred::ArgIsInt(*i),
            GuardPred::ArgIntCmp(i, op, v) => GuardPred::ArgIntCmp(*i, *op, *v),
            GuardPred::FileExists(p) => GuardPred::FileExists(p.clone()),
            GuardPred::FileEmpty(p) => GuardPred::FileEmpty(p.clone()),
            GuardPred::StdinEmpty => GuardPred::StdinEmpty,
            GuardPred::IntSeqParseOk(s, c) => GuardPred::IntSeqParseOk(s.clone(), c.clone()),
            GuardPred::BytesInRange { src, strip_nl, lo, hi } => GuardPred::BytesInRange { src: src.clone(), strip_nl: *strip_nl, lo: *lo, hi: *hi },
            GuardPred::SeqLenCmp(s, c, op, v) => GuardPred::SeqLenCmp(s.clone(), c.clone(), *op, *v),
            GuardPred::TwoSeqLenNeq(a, b, c) => GuardPred::TwoSeqLenNeq(a.clone(), b.clone(), c.clone()),
            GuardPred::Not(p) => GuardPred::Not(Box::new((**p).clone())),
            GuardPred::And(a, b) => GuardPred::And(Box::new((**a).clone()), Box::new((**b).clone())),
            GuardPred::Or(a, b) => GuardPred::Or(Box::new((**a).clone()), Box::new((**b).clone())),
        }
    }
}

enum ExecProgram {
    Leaf(ActionPlan),
    Branch {
        cond: GuardPred,
        then_b: Box<ExecProgram>,
        else_b: Box<ExecProgram>,
    },
}

impl Clone for ExecProgram {
    fn clone(&self) -> Self {
        match self {
            ExecProgram::Leaf(a) => ExecProgram::Leaf(a.clone()),
            ExecProgram::Branch { cond, then_b, else_b } => ExecProgram::Branch {
                cond: cond.clone(),
                then_b: Box::new((**then_b).clone()),
                else_b: Box::new((**else_b).clone()),
            },
        }
    }
}

// ============================================================================
// Exact Codecs (IntSeq, Line, Byte)
// ============================================================================

fn parse_int_seq(data: &[u8], codec: &IntSeqCodec) -> Option<Vec<i64>> {
    if data.is_empty() {
        return Some(Vec::new());
    }
    let body = if data.last() == Some(&b'\n') {
        &data[..data.len() - 1]
    } else {
        data
    };
    if body.is_empty() {
        return Some(Vec::new());
    }
    let sep = &codec.sep;
    if sep.is_empty() {
        return None;
    }
    let mut out = Vec::new();
    let mut start = 0usize;
    let slen = sep.len();
    while start <= body.len() {
        let mut found = None;
        if slen == 1 {
            let sb = sep[0];
            let mut k = start;
            while k < body.len() {
                if body[k] == sb {
                    found = Some(k);
                    break;
                }
                k += 1;
            }
        } else if body.len() >= start + slen {
            let mut k = start;
            while k + slen <= body.len() {
                if &body[k..k + slen] == sep.as_slice() {
                    found = Some(k);
                    break;
                }
                k += 1;
            }
        }
        let end = match found {
            Some(pos) => pos,
            None => body.len(),
        };
        let tok = &body[start..end];
        let v = parse_i64_bytes(tok)?;
        out.push(v);
        match found {
            Some(pos) => start = pos + slen,
            None => break,
        }
    }
    Some(out)
}

fn format_int_seq(vals: &[i64], codec: &IntSeqCodec, input_had_nl: bool) -> Vec<u8> {
    let mut out = Vec::new();
    for (i, &v) in vals.iter().enumerate() {
        if i > 0 {
            out.extend_from_slice(&codec.sep);
        }
        push_i64_decimal(&mut out, v);
    }
    let add_nl = match codec.trailing_nl {
        TrailingNl::Always => true,
        TrailingNl::WhenNonEmpty => !vals.is_empty(),
        TrailingNl::MatchInput => input_had_nl && !vals.is_empty(),
        TrailingNl::Never => false,
    };
    if add_nl {
        out.push(b'\n');
    }
    out
}

fn split_lines_exact(data: &[u8]) -> (Vec<Vec<u8>>, bool) {
    if data.is_empty() {
        return (Vec::new(), false);
    }
    let had_nl = data.last() == Some(&b'\n');
    let body = if had_nl { &data[..data.len() - 1] } else { data };
    let mut lines = Vec::new();
    let mut start = 0usize;
    for i in 0..body.len() {
        if body[i] == b'\n' {
            lines.push(body[start..i].to_vec());
            start = i + 1;
        }
    }
    lines.push(body[start..].to_vec());
    (lines, had_nl)
}

fn join_lines_exact(lines: &[Vec<u8>], had_nl: bool) -> Vec<u8> {
    if lines.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (i, ln) in lines.iter().enumerate() {
        if i > 0 {
            out.push(b'\n');
        }
        out.extend_from_slice(ln);
    }
    if had_nl {
        out.push(b'\n');
    }
    out
}

fn count_words_bytes(data: &[u8]) -> i64 {
    let mut in_word = false;
    let mut cnt = 0i64;
    for &b in data {
        let ws = b == b' ' || b == b'\n' || b == b'\t' || b == b'\r';
        if ws {
            in_word = false;
        } else if !in_word {
            in_word = true;
            cnt += 1;
        }
    }
    cnt
}

fn slice_contains(hay: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    if needle.len() > hay.len() {
        return false;
    }
    let end = hay.len() - needle.len();
    for i in 0..=end {
        if &hay[i..i + needle.len()] == needle {
            return true;
        }
    }
    false
}

// ============================================================================
// Evaluator for Programs, Transducers, and Executable Neural Circuits
// ============================================================================

struct EvalCtx<'a> {
    input: &'a Input,
    current_file: Option<&'a [u8]>,
}

fn eval_path(p: &PathExpr, input: &Input) -> String {
    match p {
        PathExpr::Const(s) => s.clone(),
        PathExpr::Arg(i) => input.argv.get(*i).cloned().unwrap_or_default(),
        PathExpr::LastArg => {
            if input.argv.len() > 1 {
                input.argv[input.argv.len() - 1].clone()
            } else {
                String::new()
            }
        }
        PathExpr::PrefixArg(pref, i) => {
            let mut s = pref.clone();
            if let Some(a) = input.argv.get(*i) {
                s.push_str(a);
            }
            s
        }
        PathExpr::SuffixArg(i, suf) => {
            let mut s = input.argv.get(*i).cloned().unwrap_or_default();
            s.push_str(suf);
            s
        }
    }
}

fn eval_source(src: &SourceExpr, ctx: &EvalCtx<'_>) -> Vec<u8> {
    match src {
        SourceExpr::Stdin => ctx.input.stdin.clone(),
        SourceExpr::File(p) => {
            let path = eval_path(p, ctx.input);
            ctx.input.files.get(&path).cloned().unwrap_or_default()
        }
        SourceExpr::ArgBytes(i) => ctx.input.argv.get(*i).map(|s| s.as_bytes().to_vec()).unwrap_or_default(),
        SourceExpr::ArgJoin(start, sep) => {
            let mut out = Vec::new();
            if *start < ctx.input.argv.len() {
                for (k, a) in ctx.input.argv[*start..].iter().enumerate() {
                    if k > 0 {
                        out.extend_from_slice(sep);
                    }
                    out.extend_from_slice(a.as_bytes());
                }
            }
            out
        }
        SourceExpr::FileNamesJoined(sep, nl) => {
            let mut out = Vec::new();
            for (k, name) in ctx.input.files.keys().enumerate() {
                if k > 0 {
                    out.extend_from_slice(sep);
                }
                out.extend_from_slice(name.as_bytes());
            }
            if *nl && !ctx.input.files.is_empty() {
                out.push(b'\n');
            }
            out
        }
        SourceExpr::CurrentFile => ctx.current_file.map(|s| s.to_vec()).unwrap_or_default(),
    }
}

fn eval_scalar_val(sv: &ScalarVal, seq: &[i64], input: &Input) -> i64 {
    match sv {
        ScalarVal::Const(c) => *c,
        ScalarVal::ArgInt(i) => input.argv.get(*i).and_then(|s| parse_i64_str(s)).unwrap_or(0),
        ScalarVal::SeqLen => seq.len() as i64,
        ScalarVal::SeqFirst => seq.first().copied().unwrap_or(0),
        ScalarVal::SeqLast => seq.last().copied().unwrap_or(0),
        ScalarVal::SeqSum => {
            let mut s = 0i64;
            for &v in seq {
                s = s.wrapping_add(v);
            }
            s
        }
        ScalarVal::SeqMin => seq.iter().copied().min().unwrap_or(0),
        ScalarVal::SeqMax => seq.iter().copied().max().unwrap_or(0),
    }
}

fn eval_reduce(op: &ReduceOp, seq: &[i64]) -> i64 {
    match op {
        ReduceOp::Sum => {
            let mut s = 0i64;
            for &v in seq {
                s = s.wrapping_add(v);
            }
            s
        }
        ReduceOp::Prod => {
            if seq.is_empty() {
                return 1;
            }
            let mut p = 1i64;
            for &v in seq {
                p = p.wrapping_mul(v);
            }
            p
        }
        ReduceOp::Min => seq.iter().copied().min().unwrap_or(0),
        ReduceOp::Max => seq.iter().copied().max().unwrap_or(0),
        ReduceOp::Len => seq.len() as i64,
        ReduceOp::XorSum => {
            let mut x = 0i64;
            for &v in seq {
                x ^= v;
            }
            x
        }
        ReduceOp::CountGt(c) => seq.iter().filter(|&&v| v > *c).count() as i64,
        ReduceOp::CountEq(c) => seq.iter().filter(|&&v| v == *c).count() as i64,
        ReduceOp::CountLt(c) => seq.iter().filter(|&&v| v < *c).count() as i64,
        ReduceOp::ArgMax => {
            if seq.is_empty() {
                return 0;
            }
            let mut bi = 0usize;
            let mut bv = seq[0];
            for (i, &v) in seq.iter().enumerate() {
                if v > bv {
                    bv = v;
                    bi = i;
                }
            }
            bi as i64
        }
        ReduceOp::ArgMin => {
            if seq.is_empty() {
                return 0;
            }
            let mut bi = 0usize;
            let mut bv = seq[0];
            for (i, &v) in seq.iter().enumerate() {
                if v < bv {
                    bv = v;
                    bi = i;
                }
            }
            bi as i64
        }
    }
}

fn eval_seq_rel(seq: &[i64], dir: ScanDir, idx: i64, offset: i32, pad_mode: PadMode) -> i64 {
    let n = seq.len() as i64;
    if n == 0 {
        return match pad_mode {
            PadMode::Const(c) => c,
            _ => 0,
        };
    }
    let t = idx.wrapping_add(offset as i64);
    let pos = if t >= 0 && t < n {
        t as usize
    } else {
        match pad_mode {
            PadMode::Const(c) => return c,
            PadMode::ClampEdge => t.clamp(0, n - 1) as usize,
            PadMode::Cyclic => safe_rem_euclid(t, n) as usize,
        }
    };
    match dir {
        ScanDir::L2R => seq[pos],
        ScanDir::R2LKeepOrder | ScanDir::R2LRevOrder => seq[(n as usize) - 1 - pos],
    }
}

fn eval_step_expr(
    e: &StepExpr,
    item: i64,
    idx: i64,
    len: i64,
    s0: i64,
    s1: i64,
    seq: &[i64],
    dir: ScanDir,
    input: &Input,
) -> i64 {
    match e {
        StepExpr::Item => item,
        StepExpr::Idx => idx,
        StepExpr::Len => len,
        StepExpr::S0 => s0,
        StepExpr::S1 => s1,
        StepExpr::SeqRel { offset, pad_mode } => eval_seq_rel(seq, dir, idx, *offset, *pad_mode),
        StepExpr::ArgInt(i) => input.argv.get(*i).and_then(|s| parse_i64_str(s)).unwrap_or(0),
        StepExpr::Const(c) => *c,
        StepExpr::Neg(a) => eval_step_expr(a, item, idx, len, s0, s1, seq, dir, input).wrapping_neg(),
        StepExpr::Abs(a) => eval_step_expr(a, item, idx, len, s0, s1, seq, dir, input).wrapping_abs(),
        StepExpr::Not01(a) => if eval_step_expr(a, item, idx, len, s0, s1, seq, dir, input) == 0 { 1 } else { 0 },
        StepExpr::Bin(op, a, b) => {
            let va = eval_step_expr(a, item, idx, len, s0, s1, seq, dir, input);
            let vb = eval_step_expr(b, item, idx, len, s0, s1, seq, dir, input);
            eval_binop(*op, va, vb)
        }
        StepExpr::Cmp(op, a, b) => {
            let va = eval_step_expr(a, item, idx, len, s0, s1, seq, dir, input);
            let vb = eval_step_expr(b, item, idx, len, s0, s1, seq, dir, input);
            if eval_cmp(*op, va, vb) { 1 } else { 0 }
        }
        StepExpr::If(c, t, f) => {
            if eval_step_expr(c, item, idx, len, s0, s1, seq, dir, input) != 0 {
                eval_step_expr(t, item, idx, len, s0, s1, seq, dir, input)
            } else {
                eval_step_expr(f, item, idx, len, s0, s1, seq, dir, input)
            }
        }
    }
}

fn eval_transducer(t: &Transducer, seq: &[i64], input: &Input) -> Vec<i64> {
    let n = seq.len();
    let len_i = n as i64;
    let mut s0 = eval_scalar_val(&t.init_s0, seq, input);
    let mut s1 = eval_scalar_val(&t.init_s1, seq, input);
    let mut out = Vec::new();
    const MAX_OUT: usize = 65536;

    for step_idx in 0..n {
        let item = match t.dir {
            ScanDir::L2R => seq[step_idx],
            ScanDir::R2LKeepOrder | ScanDir::R2LRevOrder => seq[n - 1 - step_idx],
        };
        let idx_i = step_idx as i64;
        match &t.step_emit {
            EmitRule::None => {}
            EmitRule::One(e) => {
                if out.len() < MAX_OUT {
                    out.push(eval_step_expr(e, item, idx_i, len_i, s0, s1, seq, t.dir, input));
                }
            }
            EmitRule::IfOne { cond, val } => {
                if eval_step_expr(cond, item, idx_i, len_i, s0, s1, seq, t.dir, input) != 0 && out.len() < MAX_OUT {
                    out.push(eval_step_expr(val, item, idx_i, len_i, s0, s1, seq, t.dir, input));
                }
            }
            EmitRule::IfTwo { cond, v1, v2 } => {
                if eval_step_expr(cond, item, idx_i, len_i, s0, s1, seq, t.dir, input) != 0 && out.len() + 2 <= MAX_OUT {
                    out.push(eval_step_expr(v1, item, idx_i, len_i, s0, s1, seq, t.dir, input));
                    out.push(eval_step_expr(v2, item, idx_i, len_i, s0, s1, seq, t.dir, input));
                }
            }
            EmitRule::Pair(a, b) => {
                if out.len() + 2 <= MAX_OUT {
                    out.push(eval_step_expr(a, item, idx_i, len_i, s0, s1, seq, t.dir, input));
                    out.push(eval_step_expr(b, item, idx_i, len_i, s0, s1, seq, t.dir, input));
                }
            }
            EmitRule::CondList { cond, then_vals, else_vals } => {
                let list = if eval_step_expr(cond, item, idx_i, len_i, s0, s1, seq, t.dir, input) != 0 {
                    then_vals
                } else {
                    else_vals
                };
                for e in list {
                    if out.len() < MAX_OUT {
                        out.push(eval_step_expr(e, item, idx_i, len_i, s0, s1, seq, t.dir, input));
                    }
                }
            }
            EmitRule::Repeat { count, val } => {
                let c = eval_step_expr(count, item, idx_i, len_i, s0, s1, seq, t.dir, input).clamp(0, 4096) as usize;
                let v = eval_step_expr(val, item, idx_i, len_i, s0, s1, seq, t.dir, input);
                for _ in 0..c {
                    if out.len() >= MAX_OUT {
                        break;
                    }
                    out.push(v);
                }
            }
        }
        let ns0 = eval_step_expr(&t.next_s0, item, idx_i, len_i, s0, s1, seq, t.dir, input);
        let ns1 = eval_step_expr(&t.next_s1, item, idx_i, len_i, s0, s1, seq, t.dir, input);
        s0 = ns0;
        s1 = ns1;
    }

    match &t.flush {
        FlushRule::None => {}
        FlushRule::One(e) => {
            if out.len() < MAX_OUT {
                out.push(eval_step_expr(e, 0, len_i, len_i, s0, s1, seq, t.dir, input));
            }
        }
        FlushRule::IfNonEmpty(vals) => {
            if n > 0 {
                for e in vals {
                    if out.len() < MAX_OUT {
                        out.push(eval_step_expr(e, 0, len_i, len_i, s0, s1, seq, t.dir, input));
                    }
                }
            }
        }
        FlushRule::If { cond, vals } => {
            if eval_step_expr(cond, 0, len_i, len_i, s0, s1, seq, t.dir, input) != 0 {
                for e in vals {
                    if out.len() < MAX_OUT {
                        out.push(eval_step_expr(e, 0, len_i, len_i, s0, s1, seq, t.dir, input));
                    }
                }
            }
        }
    }

    if t.dir == ScanDir::R2LKeepOrder {
        out.reverse();
    }
    out
}

fn eval_mealy(m: &MealyMachine, seq: &[i64]) -> Vec<i64> {
    let n = seq.len();
    if m.n_states == 0 || m.alpha_size == 0 || m.next_state.len() < m.n_states * m.alpha_size || m.out_val.len() < m.n_states * m.alpha_size {
        return Vec::new();
    }
    let mut st = m.init_state % m.n_states;
    let mut out = Vec::with_capacity(n);
    let max_sym = (m.alpha_size - 1) as i64;
    for si in 0..n {
        let raw = match m.dir {
            ScanDir::L2R => seq[si],
            ScanDir::R2LKeepOrder | ScanDir::R2LRevOrder => seq[n - 1 - si],
        };
        let sym = (raw.wrapping_sub(m.sym_offset)).clamp(0, max_sym) as usize;
        let idx = st * m.alpha_size + sym;
        out.push(m.out_val[idx]);
        st = (m.next_state[idx] as usize) % m.n_states;
    }
    if m.dir == ScanDir::R2LKeepOrder {
        out.reverse();
    }
    out
}

fn post_quantize_neural(y: f64, post_rem: Option<i64>, post_clamp: Option<(i64, i64)>) -> i64 {
    let mut q = if y.is_finite() {
        y.clamp(-1e15, 1e15).round() as i64
    } else {
        0
    };
    if let Some(m) = post_rem {
        if m > 0 {
            q = safe_rem_euclid(q, m);
        }
    }
    if let Some((lo, hi)) = post_clamp {
        q = q.clamp(lo, hi);
    }
    q
}

fn rnn_step_input_vec(seq: &[i64], dir: ScanDir, si: usize, input_lags: usize, cyclic_pad: bool, inv_in: f64) -> [f64; 4] {
    let n = seq.len();
    let lags = input_lags.min(3);
    let mut xv = [0.0f64; 4];
    for d in 0..=lags {
        let raw = if si >= d {
            let p = si - d;
            if dir == ScanDir::L2R { seq[p] } else { seq[n - 1 - p] }
        } else if cyclic_pad && n > 0 {
            let p = safe_rem_euclid((si as i64) - (d as i64), n as i64) as usize;
            if dir == ScanDir::L2R { seq[p] } else { seq[n - 1 - p] }
        } else {
            0
        };
        xv[d] = (raw as f64) * inv_in;
    }
    xv
}

fn rnn_emits_at(si: usize, n: usize, stride: usize, flush_partial: bool, final_only: bool) -> bool {
    if final_only {
        return false;
    }
    let st = stride.max(1);
    if st == 1 {
        true
    } else if (si + 1) % st == 0 {
        true
    } else {
        flush_partial && si + 1 == n
    }
}

fn eval_neural_rnn(net: &NeuralRnnCircuit, seq: &[i64]) -> Vec<i64> {
    let n = seq.len();
    let hdim = net.hidden_dim;
    let lags = net.input_lags.min(3);
    let in_dim = 1 + lags;
    let mut h = net.h0.clone();
    if h.len() != hdim {
        h.resize(hdim, 0.0);
    }
    let mut out = Vec::new();
    let inv_in = if net.input_scale.abs() > 1e-12 { 1.0 / net.input_scale } else { 1.0 };

    let mut last_y = 0i64;
    for step_idx in 0..n {
        let x_vec = rnn_step_input_vec(seq, net.dir, step_idx, lags, net.cyclic_pad, inv_in);

        let mut next_h = vec![0.0f64; hdim];
        for j in 0..hdim {
            let mut acc = net.b_h[j];
            for k in 0..hdim {
                acc += net.w_hh[j * hdim + k] * h[k];
            }
            for d in 0..in_dim {
                acc += net.w_hx[j * in_dim + d] * x_vec[d];
            }
            let v = net.act.apply(acc);
            next_h[j] = if v.is_finite() { v.clamp(-1e12, 1e12) } else { 0.0 };
        }
        h = next_h;

        let mut y = net.b_y;
        for j in 0..hdim {
            y += net.w_yh[j] * h[j];
        }
        for d in 0..in_dim {
            y += net.w_yx[d] * x_vec[d];
        }
        let q = post_quantize_neural(y * net.output_scale, net.post_rem, net.post_clamp);
        last_y = q;

        if rnn_emits_at(step_idx, n, net.emit_stride, net.flush_partial, net.emit_final_only) {
            let do_emit = if net.has_emit_gate {
                let mut g = net.b_g;
                for j in 0..hdim {
                    g += net.w_gh[j] * h[j];
                }
                for d in 0..in_dim {
                    g += net.w_gx[d] * x_vec[d];
                }
                g > 0.0
            } else {
                true
            };
            if do_emit {
                out.push(q);
            }
        }
    }

    if net.emit_final_only {
        if n > 0 {
            out.push(last_y);
        } else {
            let mut y = net.b_y;
            for j in 0..hdim {
                y += net.w_yh[j] * h[j];
            }
            out.push(post_quantize_neural(y * net.output_scale, net.post_rem, net.post_clamp));
        }
    } else if net.dir == ScanDir::R2LKeepOrder {
        out.reverse();
    }
    out
}

fn mlp_in_dim(radius: usize, causal_only: bool) -> usize {
    if causal_only { radius + 1 } else { 2 * radius + 1 }
}

fn mlp_window_feats(
    seq: &[i64],
    i: usize,
    radius: usize,
    causal_only: bool,
    cyclic_pad: bool,
    pad_val: f64,
    inv_in: f64,
    feats: &mut [f64],
) {
    let n = seq.len();
    let in_dim = mlp_in_dim(radius, causal_only);
    for off in 0..in_dim {
        let pos = (i as isize) + (off as isize) - (radius as isize);
        feats[off] = if pos >= 0 && (pos as usize) < n {
            (seq[pos as usize] as f64) * inv_in
        } else if cyclic_pad && n > 0 {
            let cp = safe_rem_euclid(pos as i64, n as i64) as usize;
            (seq[cp] as f64) * inv_in
        } else {
            pad_val * inv_in
        };
    }
}

fn eval_neural_mlp(net: &NeuralMlpCircuit, seq: &[i64]) -> Vec<i64> {
    let n = seq.len();
    let r = net.radius;
    let in_dim = mlp_in_dim(r, net.causal_only);
    let hdim = net.hidden_dim;
    let inv_in = if net.input_scale.abs() > 1e-12 { 1.0 / net.input_scale } else { 1.0 };
    let mut out = Vec::with_capacity(n);
    let mut feats = vec![0.0f64; in_dim];
    let mut h = vec![0.0f64; hdim];

    for i in 0..n {
        mlp_window_feats(seq, i, r, net.causal_only, net.cyclic_pad, net.pad_val, inv_in, &mut feats);
        for j in 0..hdim {
            let mut acc = net.b1[j];
            for d in 0..in_dim {
                acc += net.w1[j * in_dim + d] * feats[d];
            }
            let v = net.act.apply(acc);
            h[j] = if v.is_finite() { v.clamp(-1e12, 1e12) } else { 0.0 };
        }
        let mut y = net.b2;
        for j in 0..hdim {
            y += net.w2[j] * h[j];
        }
        for d in 0..in_dim {
            y += net.w_skip[d] * feats[d];
        }
        let do_emit = if net.has_emit_gate {
            let mut g = net.b_g;
            for j in 0..hdim {
                g += net.w_g1[j] * h[j];
            }
            g > 0.0
        } else {
            true
        };
        if do_emit {
            out.push(post_quantize_neural(y * net.output_scale, net.post_rem, net.post_clamp));
        }
    }
    out
}

fn eval_seq_op(op: &SeqOp, seq: &[i64], aux: &[i64], input: &Input) -> Vec<i64> {
    match op {
        SeqOp::BroadcastScalar { op, rhs, swap } => {
            let s = eval_scalar_val(rhs, seq, input);
            let mut out = Vec::with_capacity(seq.len());
            for &v in seq {
                let res = if *swap { eval_binop(*op, s, v) } else { eval_binop(*op, v, s) };
                out.push(res);
            }
            out
        }
        SeqOp::ZipStrict { op, rhs, mode } => {
            let mut out = Vec::new();
            match rhs {
                AuxSeqSource::SecondInput => {
                    if *mode == ZipMode::ExactOrEmpty && seq.len() != aux.len() {
                        return out;
                    }
                    let m = if seq.len() < aux.len() { seq.len() } else { aux.len() };
                    out.reserve(m);
                    for i in 0..m {
                        out.push(eval_binop(*op, seq[i], aux[i]));
                    }
                }
                AuxSeqSource::ReversedSelf => {
                    let n = seq.len();
                    out.reserve(n);
                    for i in 0..n {
                        out.push(eval_binop(*op, seq[i], seq[n - 1 - i]));
                    }
                }
                AuxSeqSource::Indices => {
                    out.reserve(seq.len());
                    for (i, &v) in seq.iter().enumerate() {
                        out.push(eval_binop(*op, v, i as i64));
                    }
                }
                AuxSeqSource::ShiftedLeft(k) => {
                    if seq.len() > *k {
                        let m = seq.len() - *k;
                        out.reserve(m);
                        for i in 0..m {
                            out.push(eval_binop(*op, seq[i + *k], seq[i]));
                        }
                    }
                }
                AuxSeqSource::ShiftedRight(k) => {
                    if seq.len() > *k {
                        let m = seq.len() - *k;
                        out.reserve(m);
                        for i in 0..m {
                            out.push(eval_binop(*op, seq[i], seq[i + *k]));
                        }
                    }
                }
                AuxSeqSource::HalfSplit => {
                    let h = seq.len() / 2;
                    if *mode == ZipMode::ExactOrEmpty && seq.len() % 2 != 0 {
                        return out;
                    }
                    out.reserve(h);
                    for i in 0..h {
                        out.push(eval_binop(*op, seq[i], seq[i + h]));
                    }
                }
            }
            out
        }
        SeqOp::Reverse => {
            let mut out = seq.to_vec();
            out.reverse();
            out
        }
        SeqOp::SortAsc => {
            let mut out = seq.to_vec();
            out.sort();
            out
        }
        SeqOp::SortDesc => {
            let mut out = seq.to_vec();
            out.sort();
            out.reverse();
            out
        }
        SeqOp::UniqueGlobal => {
            let mut seen = BTreeSet::new();
            let mut out = Vec::new();
            for &v in seq {
                if seen.insert(v) {
                    out.push(v);
                }
            }
            out
        }
        SeqOp::Take(sv) => {
            let k = eval_scalar_val(sv, seq, input).max(0) as usize;
            let m = if k < seq.len() { k } else { seq.len() };
            seq[..m].to_vec()
        }
        SeqOp::Drop(sv) => {
            let k = eval_scalar_val(sv, seq, input).max(0) as usize;
            if k >= seq.len() { Vec::new() } else { seq[k..].to_vec() }
        }
        SeqOp::TakeRight(sv) => {
            let k = eval_scalar_val(sv, seq, input).max(0) as usize;
            let start = seq.len().saturating_sub(k);
            seq[start..].to_vec()
        }
        SeqOp::DropRight(sv) => {
            let k = eval_scalar_val(sv, seq, input).max(0) as usize;
            let end = seq.len().saturating_sub(k);
            seq[..end].to_vec()
        }
        SeqOp::Stride { step, offset } => {
            let st = (*step).max(1);
            let mut out = Vec::new();
            let mut i = *offset;
            while i < seq.len() {
                out.push(seq[i]);
                i += st;
            }
            out
        }
        SeqOp::RotateLeft(sv) => {
            let n = seq.len();
            if n <= 1 {
                return seq.to_vec();
            }
            let k = safe_rem_euclid(eval_scalar_val(sv, seq, input), n as i64) as usize;
            let mut out = Vec::with_capacity(n);
            out.extend_from_slice(&seq[k..]);
            out.extend_from_slice(&seq[..k]);
            out
        }
        SeqOp::RotateRight(sv) => {
            let n = seq.len();
            if n <= 1 {
                return seq.to_vec();
            }
            let k = safe_rem_euclid(eval_scalar_val(sv, seq, input), n as i64) as usize;
            let split = n - k;
            let mut out = Vec::with_capacity(n);
            out.extend_from_slice(&seq[split..]);
            out.extend_from_slice(&seq[..split]);
            out
        }
        SeqOp::RepeatEach(sv) => {
            let k = eval_scalar_val(sv, seq, input).clamp(0, 64) as usize;
            let mut out = Vec::new();
            for &v in seq {
                for _ in 0..k {
                    if out.len() >= 65536 {
                        return out;
                    }
                    out.push(v);
                }
            }
            out
        }
        SeqOp::Reduce(r) => vec![eval_reduce(r, seq)],
        SeqOp::Transduce(t) => eval_transducer(t, seq, input),
        SeqOp::Mealy(m) => eval_mealy(m, seq),
        SeqOp::NeuralRnn(net) => eval_neural_rnn(net, seq),
        SeqOp::NeuralMlp(net) => eval_neural_mlp(net, seq),
    }
}

fn eval_seq_ops(ops: &[SeqOp], init: Vec<i64>, aux: &[i64], input: &Input) -> Vec<i64> {
    let mut cur = init;
    for op in ops {
        cur = eval_seq_op(op, &cur, aux, input);
    }
    cur
}

fn eval_line_pred(p: &LinePred, line: &[u8], input: &Input) -> bool {
    match p {
        LinePred::NonEmpty => !line.is_empty(),
        LinePred::ContainsArg(i) => {
            let pat = input.argv.get(*i).map(|s| s.as_bytes()).unwrap_or(&[]);
            slice_contains(line, pat)
        }
        LinePred::StartsArg(i) => {
            let pat = input.argv.get(*i).map(|s| s.as_bytes()).unwrap_or(&[]);
            line.starts_with(pat)
        }
        LinePred::Not(inner) => !eval_line_pred(inner, line, input),
    }
}

fn seq_to_bytes_off(vals: &[i64], out_off: u8, mode: ByteOutMode) -> Vec<u8> {
    let off = out_off as i64;
    let mut out = Vec::with_capacity(vals.len());
    for &v in vals {
        let shifted = v.wrapping_add(off);
        let b = match mode {
            ByteOutMode::Clamp => shifted.clamp(0, 255) as u8,
            ByteOutMode::Wrap256 => safe_rem_euclid(shifted, 256) as u8,
        };
        out.push(b);
    }
    out
}

fn seq_to_bytes(vals: &[i64], mode: ByteOutMode) -> Vec<u8> {
    seq_to_bytes_off(vals, 0, mode)
}

fn eval_line_op(op: &LineOp, data: &[u8], input: &Input) -> Vec<u8> {
    let (lines, had_nl) = split_lines_exact(data);
    let len_seq = [lines.len() as i64];
    match op {
        LineOp::Reverse => {
            let mut out = lines;
            out.reverse();
            join_lines_exact(&out, had_nl)
        }
        LineOp::Sort { desc, unique } => {
            let mut out = lines;
            out.sort();
            if *desc {
                out.reverse();
            }
            if *unique {
                out.dedup();
            }
            join_lines_exact(&out, had_nl)
        }
        LineOp::DedupAdj => {
            let mut out = Vec::new();
            for ln in lines {
                if out.last().map(|p: &Vec<u8>| p.as_slice() != ln.as_slice()).unwrap_or(true) {
                    out.push(ln);
                }
            }
            join_lines_exact(&out, had_nl)
        }
        LineOp::DedupGlobal => {
            let mut seen = BTreeSet::new();
            let mut out = Vec::new();
            for ln in lines {
                if seen.insert(ln.clone()) {
                    out.push(ln);
                }
            }
            join_lines_exact(&out, had_nl)
        }
        LineOp::Take(sv) => {
            let k = eval_scalar_val(sv, &len_seq, input).max(0) as usize;
            let m = if k < lines.len() { k } else { lines.len() };
            join_lines_exact(&lines[..m], had_nl)
        }
        LineOp::Drop(sv) => {
            let k = eval_scalar_val(sv, &len_seq, input).max(0) as usize;
            let slice = if k >= lines.len() { &[][..] } else { &lines[k..] };
            join_lines_exact(slice, had_nl)
        }
        LineOp::TakeLast(sv) => {
            let k = eval_scalar_val(sv, &len_seq, input).max(0) as usize;
            let st = lines.len().saturating_sub(k);
            join_lines_exact(&lines[st..], had_nl)
        }
        LineOp::DropLast(sv) => {
            let k = eval_scalar_val(sv, &len_seq, input).max(0) as usize;
            let en = lines.len().saturating_sub(k);
            join_lines_exact(&lines[..en], had_nl)
        }
        LineOp::Filter(pred) => {
            let out: Vec<Vec<u8>> = lines.into_iter().filter(|ln| eval_line_pred(pred, ln, input)).collect();
            join_lines_exact(&out, had_nl)
        }
        LineOp::MapBytes { ops, out_mode } => {
            let mut out = Vec::with_capacity(lines.len());
            for ln in &lines {
                let seq: Vec<i64> = ln.iter().map(|&b| b as i64).collect();
                let res = eval_seq_ops(ops, seq, &[], input);
                out.push(seq_to_bytes(&res, *out_mode));
            }
            join_lines_exact(&out, had_nl)
        }
        LineOp::MapInts { in_codec, out_codec, ops } => {
            let mut out = Vec::with_capacity(lines.len());
            for ln in &lines {
                let seq = parse_int_seq(ln, in_codec).unwrap_or_default();
                let res = eval_seq_ops(ops, seq, &[], input);
                let mut fmt_codec = out_codec.clone();
                fmt_codec.trailing_nl = TrailingNl::Never;
                out.push(format_int_seq(&res, &fmt_codec, false));
            }
            join_lines_exact(&out, had_nl)
        }
        LineOp::Join(sep, trail_nl) => {
            let mut out = Vec::new();
            for (i, ln) in lines.iter().enumerate() {
                if i > 0 {
                    out.extend_from_slice(sep);
                }
                out.extend_from_slice(ln);
            }
            if *trail_nl && !lines.is_empty() {
                out.push(b'\n');
            }
            out
        }
        LineOp::Decorate { prefix, suffix, numbered, start, num_sep } => {
            let mut out = Vec::with_capacity(lines.len());
            for (i, ln) in lines.iter().enumerate() {
                let mut row = Vec::new();
                row.extend_from_slice(prefix);
                if *numbered {
                    push_i64_decimal(&mut row, start.wrapping_add(i as i64));
                    row.extend_from_slice(num_sep);
                }
                row.extend_from_slice(ln);
                row.extend_from_slice(suffix);
                out.push(row);
            }
            join_lines_exact(&out, had_nl)
        }
        LineOp::SelectField { delim, field } => {
            let fidx = eval_scalar_val(field, &len_seq, input).max(0) as usize;
            let mut out = Vec::with_capacity(lines.len());
            for ln in &lines {
                let mut cur = 0usize;
                let mut start = 0usize;
                let mut picked: Option<&[u8]> = None;
                for i in 0..=ln.len() {
                    if i == ln.len() || ln[i] == *delim {
                        if cur == fidx {
                            picked = Some(&ln[start..i]);
                            break;
                        }
                        cur += 1;
                        start = i + 1;
                    }
                }
                out.push(picked.unwrap_or(&[]).to_vec());
            }
            join_lines_exact(&out, had_nl)
        }
    }
}

fn eval_scalar_expr(e: &ScalarExpr, ctx: &EvalCtx<'_>) -> i64 {
    match e {
        ScalarExpr::Argc => ctx.input.argv.len() as i64,
        ScalarExpr::ArgInt(i) => ctx.input.argv.get(*i).and_then(|s| parse_i64_str(s)).unwrap_or(0),
        ScalarExpr::ByteLen(src) => eval_source(src, ctx).len() as i64,
        ScalarExpr::LineCount(src) => {
            let data = eval_source(src, ctx);
            split_lines_exact(&data).0.len() as i64
        }
        ScalarExpr::WordCount(src) => count_words_bytes(&eval_source(src, ctx)),
        ScalarExpr::FileCount => ctx.input.files.len() as i64,
    }
}

fn eval_byte_expr(e: &ByteExpr, ctx: &EvalCtx<'_>) -> Vec<u8> {
    match e {
        ByteExpr::Empty => Vec::new(),
        ByteExpr::Const(b) => b.clone(),
        ByteExpr::Source(s) => eval_source(s, ctx),
        ByteExpr::Template(parts) => {
            let mut out = Vec::new();
            for p in parts {
                match p {
                    TemplatePart::Lit(b) => out.extend_from_slice(b),
                    TemplatePart::Arg(i) => {
                        if let Some(a) = ctx.input.argv.get(*i) {
                            out.extend_from_slice(a.as_bytes());
                        }
                    }
                }
            }
            out
        }
        ByteExpr::IntSeqPipe { src, src2, in_codec, out_codec, ops } => {
            let raw = eval_source(src, ctx);
            let had_nl = raw.last() == Some(&b'\n');
            let seq = parse_int_seq(&raw, in_codec).unwrap_or_default();
            let aux = match src2 {
                Some(s2) => {
                    let raw2 = eval_source(s2, ctx);
                    parse_int_seq(&raw2, in_codec).unwrap_or_default()
                }
                None => Vec::new(),
            };
            let res = eval_seq_ops(ops, seq, &aux, ctx.input);
            format_int_seq(&res, out_codec, had_nl)
        }
        ByteExpr::ByteSeqPipe { src, src2, codec, ops } => {
            let raw = eval_source(src, ctx);
            let had_nl = raw.last() == Some(&b'\n');
            let body = if codec.strip_in_nl && had_nl {
                &raw[..raw.len() - 1]
            } else {
                raw.as_slice()
            };
            let in_off = codec.in_offset as i64;
            let seq: Vec<i64> = body.iter().map(|&b| (b as i64) - in_off).collect();
            let aux: Vec<i64> = match src2 {
                Some(s2) => {
                    let raw2 = eval_source(s2, ctx);
                    let b2 = if codec.strip_in_nl && raw2.last() == Some(&b'\n') {
                        &raw2[..raw2.len() - 1]
                    } else {
                        raw2.as_slice()
                    };
                    b2.iter().map(|&b| (b as i64) - in_off).collect()
                }
                None => Vec::new(),
            };
            let res = eval_seq_ops(ops, seq, &aux, ctx.input);
            let mut out = seq_to_bytes_off(&res, codec.out_offset, codec.out_mode);
            let add_nl = match codec.trailing_nl {
                TrailingNl::Always => true,
                TrailingNl::WhenNonEmpty => !out.is_empty(),
                TrailingNl::MatchInput => had_nl && !out.is_empty(),
                TrailingNl::Never => false,
            };
            if add_nl {
                out.push(b'\n');
            }
            out
        }
        ByteExpr::LinePipe { src, op } => {
            let raw = eval_source(src, ctx);
            eval_line_op(op, &raw, ctx.input)
        }
        ByteExpr::ScalarText { expr, suffix } => {
            let mut out = Vec::new();
            push_i64_decimal(&mut out, eval_scalar_expr(expr, ctx));
            out.extend_from_slice(suffix);
            out
        }
    }
}

fn eval_guard(g: &GuardPred, input: &Input) -> bool {
    let ctx = EvalCtx { input, current_file: None };
    match g {
        GuardPred::ArgcCmp(op, v) => eval_cmp(*op, input.argv.len() as i64, *v as i64),
        GuardPred::ArgEq(i, b) => input.argv.get(*i).map(|s| s.as_bytes() == b.as_slice()).unwrap_or(false),
        GuardPred::ArgIsInt(i) => input.argv.get(*i).and_then(|s| parse_i64_str(s)).is_some(),
        GuardPred::ArgIntCmp(i, op, v) => {
            match input.argv.get(*i).and_then(|s| parse_i64_str(s)) {
                Some(iv) => eval_cmp(*op, iv, *v),
                None => false,
            }
        }
        GuardPred::FileExists(p) => {
            let path = eval_path(p, input);
            !path.is_empty() && input.files.contains_key(&path)
        }
        GuardPred::FileEmpty(p) => {
            let path = eval_path(p, input);
            input.files.get(&path).map(|d| d.is_empty()).unwrap_or(true)
        }
        GuardPred::StdinEmpty => input.stdin.is_empty(),
        GuardPred::IntSeqParseOk(src, codec) => {
            let raw = eval_source(src, &ctx);
            parse_int_seq(&raw, codec).is_some()
        }
        GuardPred::BytesInRange { src, strip_nl, lo, hi } => {
            let raw = eval_source(src, &ctx);
            let body = if *strip_nl && raw.last() == Some(&b'\n') {
                &raw[..raw.len() - 1]
            } else {
                raw.as_slice()
            };
            body.iter().all(|&b| b >= *lo && b <= *hi)
        }
        GuardPred::SeqLenCmp(src, codec, op, v) => {
            let raw = eval_source(src, &ctx);
            let len = match codec {
                Some(c) => parse_int_seq(&raw, c).map(|s| s.len()).unwrap_or(0),
                None => raw.len(),
            };
            eval_cmp(*op, len as i64, *v as i64)
        }
        GuardPred::TwoSeqLenNeq(s1, s2, codec) => {
            let r1 = eval_source(s1, &ctx);
            let r2 = eval_source(s2, &ctx);
            let (l1, l2) = match codec {
                Some(c) => (
                    parse_int_seq(&r1, c).map(|s| s.len()).unwrap_or(0),
                    parse_int_seq(&r2, c).map(|s| s.len()).unwrap_or(0),
                ),
                None => (r1.len(), r2.len()),
            };
            l1 != l2
        }
        GuardPred::Not(a) => !eval_guard(a, input),
        GuardPred::And(a, b) => eval_guard(a, input) && eval_guard(b, input),
        GuardPred::Or(a, b) => eval_guard(a, input) || eval_guard(b, input),
    }
}

fn eval_file_plan(fp: &FilePlan, input: &Input) -> Files {
    match fp {
        FilePlan::Unchanged => input.files.clone(),
        FilePlan::Clear => BTreeMap::new(),
        FilePlan::Ops(ops) => {
            let mut out = input.files.clone();
            let ctx = EvalCtx { input, current_file: None };
            for op in ops {
                match op {
                    FileOp::Write { path, content } => {
                        let p = eval_path(path, input);
                        if !p.is_empty() {
                            out.insert(p, eval_byte_expr(content, &ctx));
                        }
                    }
                    FileOp::Append { path, content } => {
                        let p = eval_path(path, input);
                        if !p.is_empty() {
                            let add = eval_byte_expr(content, &ctx);
                            let entry = out.entry(p).or_insert_with(Vec::new);
                            entry.extend_from_slice(&add);
                        }
                    }
                    FileOp::Delete { path } => {
                        let p = eval_path(path, input);
                        out.remove(&p);
                    }
                    FileOp::Copy { src, dst } => {
                        let sp = eval_path(src, input);
                        let dp = eval_path(dst, input);
                        if !dp.is_empty() {
                            if let Some(d) = out.get(&sp).cloned() {
                                out.insert(dp, d);
                            }
                        }
                    }
                    FileOp::Rename { src, dst } => {
                        let sp = eval_path(src, input);
                        let dp = eval_path(dst, input);
                        if !dp.is_empty() {
                            if let Some(d) = out.remove(&sp) {
                                out.insert(dp, d);
                            }
                        }
                    }
                    FileOp::TransformAll { content } => {
                        let keys: Vec<String> = out.keys().cloned().collect();
                        for k in keys {
                            if let Some(cur) = out.get(&k).cloned() {
                                let fctx = EvalCtx { input, current_file: Some(&cur) };
                                let new_bytes = eval_byte_expr(content, &fctx);
                                out.insert(k, new_bytes);
                            }
                        }
                    }
                }
            }
            out
        }
    }
}

fn eval_action(a: &ActionPlan, input: &Input) -> Output {
    let ctx = EvalCtx { input, current_file: None };
    let exit_code = match &a.exit_code {
        ExitExpr::Const(c) => *c,
    };
    let stdout = eval_byte_expr(&a.stdout, &ctx);
    let stderr = eval_byte_expr(&a.stderr, &ctx);
    let files = eval_file_plan(&a.files, input);
    Output { exit_code, stdout, stderr, files }
}

fn eval_exec(prog: &ExecProgram, input: &Input) -> Output {
    match prog {
        ExecProgram::Leaf(a) => eval_action(a, input),
        ExecProgram::Branch { cond, then_b, else_b } => {
            if eval_guard(cond, input) {
                eval_exec(then_b, input)
            } else {
                eval_exec(else_b, input)
            }
        }
    }
}

// ============================================================================
// Prediction-Aligned Symmetric Scoring and Complexity (MDL)
// ============================================================================

const LOSS_WEIGHT: f64 = 2.5;

fn symmetric_byte_distance(a: &[u8], b: &[u8]) -> f64 {
    if a == b {
        return 0.0;
    }
    let la = a.len();
    let lb = b.len();
    // Bounded Levenshtein for short slices so insertions/deletions give smooth search signal;
    // aligned mismatch + length diff for long slices.
    if la <= 64 && lb <= 64 {
        let mut prev: Vec<usize> = (0..=lb).collect();
        let mut curr = vec![0usize; lb + 1];
        for i in 1..=la {
            curr[0] = i;
            let ai = a[i - 1];
            for j in 1..=lb {
                let cost = if ai == b[j - 1] { 0 } else { 1 };
                let del = prev[j] + 1;
                let ins = curr[j - 1] + 1;
                let sub = prev[j - 1] + cost;
                let mut m = if del < ins { del } else { ins };
                if sub < m {
                    m = sub;
                }
                curr[j] = m;
            }
            for j in 0..=lb {
                prev[j] = curr[j];
            }
        }
        prev[lb] as f64
    } else {
        let m = if la < lb { la } else { lb };
        let mut diff = if la > lb { la - lb } else { lb - la };
        for i in 0..m {
            if a[i] != b[i] {
                diff += 1;
            }
        }
        diff as f64
    }
}

fn loss_port_bytes(pred: &[u8], actual: &[u8]) -> f64 {
    if pred == actual {
        return 0.0;
    }
    if actual.is_empty() && !pred.is_empty() {
        // Explicit penalty against emitting spurious non-empty output when true port is empty.
        return 16.0 + 32.0 + 8.0 * (pred.len() as f64);
    }
    if !actual.is_empty() && pred.is_empty() {
        return 16.0 + 8.0 * (actual.len() as f64);
    }
    16.0 + 8.0 * symmetric_byte_distance(pred, actual)
}

fn loss_files(pred: &Files, actual: &Files) -> f64 {
    if pred == actual {
        return 0.0;
    }
    let mut loss = 0.0;
    for (k, v) in actual {
        match pred.get(k) {
            None => loss += 24.0 + 8.0 * ((k.len() + v.len()) as f64),
            Some(pv) => {
                if pv != v {
                    loss += loss_port_bytes(pv, v);
                }
            }
        }
    }
    for (k, pv) in pred {
        if !actual.contains_key(k) {
            loss += 32.0 + 8.0 * ((k.len() + pv.len()) as f64);
        }
    }
    loss
}

fn loss_output(pred: &Output, actual: &Output) -> f64 {
    let mut loss = 0.0;
    if pred.exit_code != actual.exit_code {
        let diff = (pred.exit_code as i64 - actual.exit_code as i64).abs() as f64;
        loss += 24.0 + 0.5 * (1.0 + diff).ln() / 2.0f64.ln();
    }
    loss += loss_port_bytes(&pred.stdout, &actual.stdout);
    loss += loss_port_bytes(&pred.stderr, &actual.stderr);
    loss += loss_files(&pred.files, &actual.files);
    loss
}

fn int_bits(v: i64) -> f64 {
    2.0 + 2.0 * (1.0 + (v as f64).abs()).ln() / 2.0f64.ln()
}

fn weight_bits(w: f64) -> f64 {
    if w.abs() < 1e-9 {
        return 0.0;
    }
    let r1 = w.round();
    if (w - r1).abs() < 1e-6 && r1.abs() <= 8.0 {
        return 2.0 + 4.0;
    }
    let r4 = (w * 4.0).round() / 4.0;
    if (w - r4).abs() < 1e-6 && r4.abs() <= 16.0 {
        return 2.0 + 6.5;
    }
    2.0 + 12.0
}

fn complexity_scalar_val(s: &ScalarVal) -> f64 {
    match s {
        ScalarVal::Const(c) => int_bits(*c),
        ScalarVal::ArgInt(i) => 4.5 + 0.5 * (*i as f64),
        _ => 4.0,
    }
}

fn complexity_step_expr(e: &StepExpr) -> f64 {
    match e {
        StepExpr::Item | StepExpr::Idx | StepExpr::Len | StepExpr::S0 | StepExpr::S1 => 2.5,
        StepExpr::SeqRel { offset, pad_mode } => {
            3.5 + 0.5 * (offset.abs() as f64) + match pad_mode {
                PadMode::Const(0) => 0.5,
                PadMode::Const(c) => int_bits(*c),
                PadMode::ClampEdge | PadMode::Cyclic => 1.5,
            }
        }
        StepExpr::ArgInt(i) => 4.0 + 0.5 * (*i as f64),
        StepExpr::Const(c) => int_bits(*c),
        StepExpr::Neg(a) | StepExpr::Abs(a) | StepExpr::Not01(a) => 3.0 + complexity_step_expr(a),
        StepExpr::Bin(_, a, b) | StepExpr::Cmp(_, a, b) => 3.5 + complexity_step_expr(a) + complexity_step_expr(b),
        StepExpr::If(c, t, f) => 5.0 + complexity_step_expr(c) + complexity_step_expr(t) + complexity_step_expr(f),
    }
}

fn complexity_seq_op(op: &SeqOp) -> f64 {
    match op {
        SeqOp::BroadcastScalar { rhs, .. } => 4.0 + complexity_scalar_val(rhs),
        SeqOp::ZipStrict { .. } => 6.0,
        SeqOp::Reverse | SeqOp::SortAsc | SeqOp::SortDesc | SeqOp::UniqueGlobal => 4.0,
        SeqOp::Take(s) | SeqOp::Drop(s) | SeqOp::TakeRight(s) | SeqOp::DropRight(s)
        | SeqOp::RotateLeft(s) | SeqOp::RotateRight(s) | SeqOp::RepeatEach(s) => 4.5 + complexity_scalar_val(s),
        SeqOp::Stride { .. } => 6.5,
        SeqOp::Reduce(_) => 5.0,
        SeqOp::Transduce(t) => {
            let mut c = 6.0 + complexity_scalar_val(&t.init_s0) + complexity_scalar_val(&t.init_s1);
            c += match &t.step_emit {
                EmitRule::None => 1.5,
                EmitRule::One(e) => 2.0 + complexity_step_expr(e),
                EmitRule::IfOne { cond, val } => 4.0 + complexity_step_expr(cond) + complexity_step_expr(val),
                EmitRule::IfTwo { cond, v1, v2 } => 5.5 + complexity_step_expr(cond) + complexity_step_expr(v1) + complexity_step_expr(v2),
                EmitRule::Pair(a, b) => 4.0 + complexity_step_expr(a) + complexity_step_expr(b),
                EmitRule::CondList { cond, then_vals, else_vals } => {
                    let mut s = 6.0 + complexity_step_expr(cond);
                    for e in then_vals { s += complexity_step_expr(e); }
                    for e in else_vals { s += complexity_step_expr(e); }
                    s
                }
                EmitRule::Repeat { count, val } => 5.0 + complexity_step_expr(count) + complexity_step_expr(val),
            };
            c += complexity_step_expr(&t.next_s0) + complexity_step_expr(&t.next_s1);
            c += match &t.flush {
                FlushRule::None => 1.0,
                FlushRule::One(e) => 3.0 + complexity_step_expr(e),
                FlushRule::IfNonEmpty(v) => 3.5 + v.iter().map(complexity_step_expr).sum::<f64>(),
                FlushRule::If { cond, vals } => 5.0 + complexity_step_expr(cond) + vals.iter().map(complexity_step_expr).sum::<f64>(),
            };
            c
        }
        SeqOp::Mealy(m) => {
            14.0 + 2.2 * ((m.n_states * m.alpha_size) as f64)
        }
        SeqOp::NeuralRnn(net) => {
            let mut c = 8.0 + 4.0 * (net.hidden_dim as f64);
            for &w in &net.h0 { c += weight_bits(w); }
            for &w in &net.w_hh { c += weight_bits(w); }
            for &w in &net.w_hx { c += weight_bits(w); }
            for &w in &net.b_h { c += weight_bits(w); }
            for &w in &net.w_yh { c += weight_bits(w); }
            for &w in &net.w_yx { c += weight_bits(w); }
            c += weight_bits(net.b_y);
            if net.has_emit_gate {
                c += 4.0 + weight_bits(net.b_g);
                for &w in &net.w_gh { c += weight_bits(w); }
                for &w in &net.w_gx { c += weight_bits(w); }
            }
            if let Some(m) = net.post_rem { c += int_bits(m); }
            if let Some((lo, hi)) = net.post_clamp { c += int_bits(lo) + int_bits(hi); }
            c
        }
        SeqOp::NeuralMlp(net) => {
            let mut c = 7.0 + 3.0 * (net.hidden_dim as f64);
            for &w in &net.w1 { c += weight_bits(w); }
            for &w in &net.b1 { c += weight_bits(w); }
            for &w in &net.w2 { c += weight_bits(w); }
            for &w in &net.w_skip { c += weight_bits(w); }
            c += weight_bits(net.b2);
            if net.has_emit_gate {
                c += 4.0 + weight_bits(net.b_g);
                for &w in &net.w_g1 { c += weight_bits(w); }
            }
            if let Some(m) = net.post_rem { c += int_bits(m); }
            if let Some((lo, hi)) = net.post_clamp { c += int_bits(lo) + int_bits(hi); }
            c
        }
    }
}

fn complexity_path(p: &PathExpr) -> f64 {
    match p {
        PathExpr::Const(s) => 6.0 + 8.0 * (s.len() as f64),
        PathExpr::Arg(i) => 4.0 + 0.5 * (*i as f64),
        PathExpr::LastArg => 4.5,
        PathExpr::PrefixArg(s, _) | PathExpr::SuffixArg(_, s) => 6.0 + 8.0 * (s.len() as f64),
    }
}

fn complexity_source(s: &SourceExpr) -> f64 {
    match s {
        SourceExpr::Stdin | SourceExpr::CurrentFile => 2.5,
        SourceExpr::File(p) => 3.5 + complexity_path(p),
        SourceExpr::ArgBytes(i) => 4.0 + 0.5 * (*i as f64),
        SourceExpr::ArgJoin(_, sep) => 6.0 + 4.0 * (sep.len() as f64),
        SourceExpr::FileNamesJoined(sep, _) => 6.0 + 4.0 * (sep.len() as f64),
    }
}

fn complexity_scalar_expr(e: &ScalarExpr) -> f64 {
    match e {
        ScalarExpr::Argc | ScalarExpr::FileCount => 3.5,
        ScalarExpr::ArgInt(i) => 4.0 + 0.5 * (*i as f64),
        ScalarExpr::ByteLen(s) | ScalarExpr::LineCount(s) | ScalarExpr::WordCount(s) => 4.0 + complexity_source(s),
    }
}

fn complexity_byte_expr(e: &ByteExpr) -> f64 {
    match e {
        ByteExpr::Empty => 2.0,
        ByteExpr::Const(b) => 8.0 + 8.0 * (b.len() as f64),
        ByteExpr::Source(s) => 2.0 + complexity_source(s),
        ByteExpr::Template(parts) => {
            let mut c = 4.0;
            for p in parts {
                c += match p {
                    TemplatePart::Lit(b) => 4.0 + 8.0 * (b.len() as f64),
                    TemplatePart::Arg(i) => 4.5 + 0.5 * (*i as f64),
                };
            }
            c
        }
        ByteExpr::IntSeqPipe { src, src2, ops, .. } => {
            let mut c = 6.0 + complexity_source(src);
            if let Some(s2) = src2 { c += 2.0 + complexity_source(s2); }
            for op in ops { c += complexity_seq_op(op); }
            c
        }
        ByteExpr::ByteSeqPipe { src, src2, codec, ops } => {
            let off_cost = if codec.in_offset == 0 && codec.out_offset == 0 {
                0.0
            } else if codec.in_offset == codec.out_offset {
                4.0
            } else {
                8.0
            };
            let mut c = 5.0 + off_cost + complexity_source(src);
            if let Some(s2) = src2 { c += 2.0 + complexity_source(s2); }
            for op in ops { c += complexity_seq_op(op); }
            c
        }
        ByteExpr::LinePipe { src, op } => {
            let mut c = 5.5 + complexity_source(src);
            c += match op {
                LineOp::MapBytes { ops, .. } | LineOp::MapInts { ops, .. } => {
                    4.0 + ops.iter().map(complexity_seq_op).sum::<f64>()
                }
                LineOp::Decorate { prefix, suffix, num_sep, .. } => {
                    6.0 + 8.0 * ((prefix.len() + suffix.len() + num_sep.len()) as f64)
                }
                _ => 5.0,
            };
            c
        }
        ByteExpr::ScalarText { expr, suffix } => 4.0 + complexity_scalar_expr(expr) + 4.0 * (suffix.len() as f64),
    }
}

fn complexity_file_plan(fp: &FilePlan) -> f64 {
    match fp {
        FilePlan::Unchanged => 1.5,
        FilePlan::Clear => 4.0,
        FilePlan::Ops(ops) => {
            let mut c = 3.0;
            for op in ops {
                c += match op {
                    FileOp::Write { path, content } | FileOp::Append { path, content } => {
                        5.0 + complexity_path(path) + complexity_byte_expr(content)
                    }
                    FileOp::Delete { path } => 4.5 + complexity_path(path),
                    FileOp::Copy { src, dst } | FileOp::Rename { src, dst } => {
                        5.5 + complexity_path(src) + complexity_path(dst)
                    }
                    FileOp::TransformAll { content } => 6.0 + complexity_byte_expr(content),
                };
            }
            c
        }
    }
}

fn complexity_guard(g: &GuardPred) -> f64 {
    match g {
        GuardPred::ArgcCmp(_, _) | GuardPred::ArgIsInt(_) | GuardPred::StdinEmpty => 5.0,
        GuardPred::ArgEq(_, b) => 6.0 + 8.0 * (b.len() as f64),
        GuardPred::ArgIntCmp(_, _, v) => 5.0 + int_bits(*v),
        GuardPred::FileExists(p) | GuardPred::FileEmpty(p) => 4.5 + complexity_path(p),
        GuardPred::BytesInRange { src, .. } => 5.2 + complexity_source(src),
        GuardPred::IntSeqParseOk(s, _) => 6.5 + complexity_source(s),
        GuardPred::SeqLenCmp(s, _, _, _) => 6.5 + complexity_source(s),
        GuardPred::TwoSeqLenNeq(a, b, _) => 7.0 + complexity_source(a) + complexity_source(b),
        GuardPred::Not(a) => 2.0 + complexity_guard(a),
        GuardPred::And(a, b) | GuardPred::Or(a, b) => 3.5 + complexity_guard(a) + complexity_guard(b),
    }
}

fn complexity_exec(p: &ExecProgram) -> f64 {
    match p {
        ExecProgram::Leaf(a) => {
            let ec = match &a.exit_code {
                ExitExpr::Const(0) => 1.5,
                ExitExpr::Const(c) => int_bits(*c as i64),
            };
            ec + complexity_byte_expr(&a.stdout)
                + complexity_byte_expr(&a.stderr)
                + complexity_file_plan(&a.files)
        }
        ExecProgram::Branch { cond, then_b, else_b } => {
            6.0 + complexity_guard(cond) + complexity_exec(then_b) + complexity_exec(else_b)
        }
    }
}

struct ScoreReport {
    total: f64,
    exact: usize,
    total_obs: usize,
}

fn score_exec(prog: &ExecProgram, obs: &[(Input, Output)]) -> ScoreReport {
    let mut loss = 0.0;
    let mut exact = 0usize;
    for (inp, out) in obs {
        let pred = eval_exec(prog, inp);
        if pred == *out {
            exact += 1;
        } else {
            loss += loss_output(&pred, out);
        }
    }
    let comp = complexity_exec(prog);
    ScoreReport {
        total: LOSS_WEIGHT * loss + comp,
        exact,
        total_obs: obs.len(),
    }
}

fn score_byte_expr_targets(expr: &ByteExpr, pairs: &[(Input, Option<Vec<u8>>, Vec<u8>)]) -> (f64, f64, usize) {
    let mut loss = 0.0;
    let mut exact = 0usize;
    for (inp, cf, target) in pairs {
        let ctx = EvalCtx { input: inp, current_file: cf.as_deref() };
        let pred = eval_byte_expr(expr, &ctx);
        if pred == *target {
            exact += 1;
        } else {
            loss += loss_port_bytes(&pred, target);
        }
    }
    let comp = complexity_byte_expr(expr);
    (LOSS_WEIGHT * loss + comp, loss, exact)
}

// ============================================================================
// Standalone Rust Code Generator (Zero Forbidden Tokens, Exact Parity)
// ============================================================================

struct CodegenNeeds {
    div_rem: bool,
    parse_i64: bool,
    push_i64: bool,
    int_codec: bool,
    line_codec: bool,
    word_count: bool,
    slice_contains: bool,
    seq_rel: bool,
    mealy: bool,
    rnn: bool,
    mlp: bool,
    seq_to_bytes: bool,
    reduce: bool,
}

impl CodegenNeeds {
    fn new() -> Self {
        Self {
            div_rem: false,
            parse_i64: false,
            push_i64: false,
            int_codec: false,
            line_codec: false,
            word_count: false,
            slice_contains: false,
            seq_rel: false,
            mealy: false,
            rnn: false,
            mlp: false,
            seq_to_bytes: false,
            reduce: false,
        }
    }
}

fn scan_needs_step(e: &StepExpr, n: &mut CodegenNeeds) {
    match e {
        StepExpr::ArgInt(_) => n.parse_i64 = true,
        StepExpr::SeqRel { .. } => {
            n.seq_rel = true;
            n.div_rem = true;
        }
        StepExpr::Neg(a) | StepExpr::Abs(a) | StepExpr::Not01(a) => scan_needs_step(a, n),
        StepExpr::Bin(op, a, b) => {
            if matches!(op, BinOp::DivEuclid | BinOp::RemEuclid) {
                n.div_rem = true;
            }
            scan_needs_step(a, n);
            scan_needs_step(b, n);
        }
        StepExpr::Cmp(_, a, b) => {
            scan_needs_step(a, n);
            scan_needs_step(b, n);
        }
        StepExpr::If(c, t, f) => {
            scan_needs_step(c, n);
            scan_needs_step(t, n);
            scan_needs_step(f, n);
        }
        _ => {}
    }
}

fn scan_needs_scalar_val(sv: &ScalarVal, n: &mut CodegenNeeds) {
    if matches!(sv, ScalarVal::ArgInt(_)) {
        n.parse_i64 = true;
    }
}

fn scan_needs_seq_ops(ops: &[SeqOp], n: &mut CodegenNeeds) {
    for op in ops {
        match op {
            SeqOp::BroadcastScalar { op, rhs, .. } => {
                if matches!(op, BinOp::DivEuclid | BinOp::RemEuclid) {
                    n.div_rem = true;
                }
                scan_needs_scalar_val(rhs, n);
            }
            SeqOp::ZipStrict { op, .. } => {
                if matches!(op, BinOp::DivEuclid | BinOp::RemEuclid) {
                    n.div_rem = true;
                }
            }
            SeqOp::Take(s) | SeqOp::Drop(s) | SeqOp::TakeRight(s) | SeqOp::DropRight(s)
            | SeqOp::RepeatEach(s) => scan_needs_scalar_val(s, n),
            SeqOp::RotateLeft(s) | SeqOp::RotateRight(s) => {
                n.div_rem = true;
                scan_needs_scalar_val(s, n);
            }
            SeqOp::Reduce(_) => n.reduce = true,
            SeqOp::Transduce(t) => {
                scan_needs_scalar_val(&t.init_s0, n);
                scan_needs_scalar_val(&t.init_s1, n);
                match &t.step_emit {
                    EmitRule::None => {}
                    EmitRule::One(e) => scan_needs_step(e, n),
                    EmitRule::IfOne { cond, val } => { scan_needs_step(cond, n); scan_needs_step(val, n); }
                    EmitRule::IfTwo { cond, v1, v2 } => { scan_needs_step(cond, n); scan_needs_step(v1, n); scan_needs_step(v2, n); }
                    EmitRule::Pair(a, b) => { scan_needs_step(a, n); scan_needs_step(b, n); }
                    EmitRule::CondList { cond, then_vals, else_vals } => {
                        scan_needs_step(cond, n);
                        for e in then_vals { scan_needs_step(e, n); }
                        for e in else_vals { scan_needs_step(e, n); }
                    }
                    EmitRule::Repeat { count, val } => { scan_needs_step(count, n); scan_needs_step(val, n); }
                }
                scan_needs_step(&t.next_s0, n);
                scan_needs_step(&t.next_s1, n);
                match &t.flush {
                    FlushRule::None => {}
                    FlushRule::One(e) => scan_needs_step(e, n),
                    FlushRule::IfNonEmpty(v) => for e in v { scan_needs_step(e, n); },
                    FlushRule::If { cond, vals } => {
                        scan_needs_step(cond, n);
                        for e in vals { scan_needs_step(e, n); }
                    }
                }
            }
            SeqOp::Mealy(_) => {
                n.mealy = true;
            }
            SeqOp::NeuralRnn(_) => {
                n.rnn = true;
                n.div_rem = true;
            }
            SeqOp::NeuralMlp(_) => {
                n.mlp = true;
                n.div_rem = true;
            }
            _ => {}
        }
    }
}

fn scan_needs_scalar_expr(e: &ScalarExpr, n: &mut CodegenNeeds) {
    match e {
        ScalarExpr::ArgInt(_) => n.parse_i64 = true,
        ScalarExpr::LineCount(_) => n.line_codec = true,
        ScalarExpr::WordCount(_) => n.word_count = true,
        _ => {}
    }
}

fn scan_needs_line_pred(p: &LinePred, n: &mut CodegenNeeds) {
    match p {
        LinePred::ContainsArg(_) => n.slice_contains = true,
        LinePred::Not(inner) => scan_needs_line_pred(inner, n),
        _ => {}
    }
}

fn scan_needs_byte_expr(e: &ByteExpr, n: &mut CodegenNeeds) {
    match e {
        ByteExpr::Template(_) => {}
        ByteExpr::IntSeqPipe { ops, .. } => {
            n.int_codec = true;
            n.parse_i64 = true;
            n.push_i64 = true;
            scan_needs_seq_ops(ops, n);
        }
        ByteExpr::ByteSeqPipe { ops, .. } => {
            n.seq_to_bytes = true;
            n.div_rem = true;
            scan_needs_seq_ops(ops, n);
        }
        ByteExpr::LinePipe { op, .. } => {
            n.line_codec = true;
            match op {
                LineOp::Take(s) | LineOp::Drop(s) | LineOp::TakeLast(s) | LineOp::DropLast(s) => scan_needs_scalar_val(s, n),
                LineOp::Filter(p) => scan_needs_line_pred(p, n),
                LineOp::MapBytes { ops, .. } => {
                    n.seq_to_bytes = true;
                    n.div_rem = true;
                    scan_needs_seq_ops(ops, n);
                }
                LineOp::MapInts { ops, .. } => {
                    n.int_codec = true;
                    n.parse_i64 = true;
                    n.push_i64 = true;
                    scan_needs_seq_ops(ops, n);
                }
                LineOp::Decorate { numbered, .. } => {
                    if *numbered {
                        n.push_i64 = true;
                    }
                }
                LineOp::SelectField { field, .. } => scan_needs_scalar_val(field, n),
                _ => {}
            }
        }
        ByteExpr::ScalarText { expr, .. } => {
            n.push_i64 = true;
            scan_needs_scalar_expr(expr, n);
        }
        _ => {}
    }
}

fn scan_needs_guard(g: &GuardPred, n: &mut CodegenNeeds) {
    match g {
        GuardPred::ArgIsInt(_) | GuardPred::ArgIntCmp(_, _, _) => n.parse_i64 = true,
        GuardPred::IntSeqParseOk(_, _) => { n.int_codec = true; n.parse_i64 = true; }
        GuardPred::SeqLenCmp(_, c, _, _) | GuardPred::TwoSeqLenNeq(_, _, c) => {
            if c.is_some() {
                n.int_codec = true;
                n.parse_i64 = true;
            }
        }
        GuardPred::Not(a) => scan_needs_guard(a, n),
        GuardPred::And(a, b) | GuardPred::Or(a, b) => {
            scan_needs_guard(a, n);
            scan_needs_guard(b, n);
        }
        _ => {}
    }
}

fn scan_needs_exec(p: &ExecProgram, n: &mut CodegenNeeds) {
    match p {
        ExecProgram::Leaf(a) => {
            scan_needs_byte_expr(&a.stdout, n);
            scan_needs_byte_expr(&a.stderr, n);
            if let FilePlan::Ops(ops) = &a.files {
                for op in ops {
                    match op {
                        FileOp::Write { content, .. } | FileOp::Append { content, .. } | FileOp::TransformAll { content } => {
                            scan_needs_byte_expr(content, n);
                        }
                        _ => {}
                    }
                }
            }
        }
        ExecProgram::Branch { cond, then_b, else_b } => {
            scan_needs_guard(cond, n);
            scan_needs_exec(then_b, n);
            scan_needs_exec(else_b, n);
        }
    }
}

fn fmt_u8_slice(b: &[u8]) -> String {
    let mut s = String::from("&[");
    for (i, &v) in b.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&v.to_string());
    }
    s.push(']');
    s
}

fn fmt_u8_vec(b: &[u8]) -> String {
    if b.is_empty() {
        return String::from("Vec::new()");
    }
    let mut s = String::from("vec![");
    for (i, &v) in b.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&v.to_string());
        if i == 0 {
            s.push_str("u8");
        }
    }
    s.push(']');
    s
}

fn fmt_string_expr(st: &str) -> String {
    if st.is_empty() {
        return String::from("String::new()");
    }
    format!("String::from_utf8({}).unwrap_or_default()", fmt_u8_vec(st.as_bytes()))
}

fn fmt_f64(v: f64) -> String {
    if !v.is_finite() {
        return String::from("0.0f64");
    }
    if v == 0.0 {
        return String::from("0.0f64");
    }
    let r = v.round();
    if (v - r).abs() == 0.0 && r.abs() < 1e12 {
        format!("{}.0f64", r as i64)
    } else {
        format!("{:.17e}f64", v)
    }
}

fn fmt_f64_slice(vs: &[f64]) -> String {
    let mut s = String::from("&[");
    for (i, &v) in vs.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&fmt_f64(v));
    }
    s.push(']');
    s
}

fn fmt_i64_slice(vs: &[i64]) -> String {
    let mut s = String::from("&[");
    for (i, &v) in vs.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!("{}i64", v));
    }
    s.push(']');
    s
}

fn emit_cmp_expr(op: CmpOp, a: &str, b: &str) -> String {
    let sym = match op {
        CmpOp::Eq => "==",
        CmpOp::Ne => "!=",
        CmpOp::Lt => "<",
        CmpOp::Le => "<=",
        CmpOp::Gt => ">",
        CmpOp::Ge => ">=",
    };
    format!("(({}) {} ({}))", a, sym, b)
}

fn emit_binop_expr(op: BinOp, a: &str, b: &str) -> String {
    match op {
        BinOp::Add => format!("({}).wrapping_add({})", a, b),
        BinOp::Sub => format!("({}).wrapping_sub({})", a, b),
        BinOp::Mul => format!("({}).wrapping_mul({})", a, b),
        BinOp::DivEuclid => format!("rt_div_e({}, {})", a, b),
        BinOp::RemEuclid => format!("rt_rem_e({}, {})", a, b),
        BinOp::Min => format!("{{let _a={};let _b={};if _a<_b{{_a}}else{{_b}}}}", a, b),
        BinOp::Max => format!("{{let _a={};let _b={};if _a>_b{{_a}}else{{_b}}}}", a, b),
        BinOp::BitXor => format!("(({}) ^ ({}))", a, b),
        BinOp::BitAnd => format!("(({}) & ({}))", a, b),
        BinOp::BitOr => format!("(({}) | ({}))", a, b),
        BinOp::Shl => format!("({}).wrapping_shl((({}) & 63) as u32)", a, b),
        BinOp::Shr => format!("({}).wrapping_shr((({}) & 63) as u32)", a, b),
        BinOp::Eq01 => format!("(if ({}) == ({}) {{1i64}} else {{0i64}})", a, b),
        BinOp::Lt01 => format!("(if ({}) < ({}) {{1i64}} else {{0i64}})", a, b),
        BinOp::Gt01 => format!("(if ({}) > ({}) {{1i64}} else {{0i64}})", a, b),
    }
}

fn emit_path_expr(p: &PathExpr) -> String {
    match p {
        PathExpr::Const(s) => fmt_string_expr(s),
        PathExpr::Arg(i) => format!("x.argv.get({}).cloned().unwrap_or_default()", i),
        PathExpr::LastArg => String::from("(if x.argv.len() > 1 { x.argv[x.argv.len() - 1].clone() } else { String::new() })"),
        PathExpr::PrefixArg(pref, i) => format!("{{let mut _s={};if let Some(_a)=x.argv.get({}){{_s.push_str(_a);}}_s}}", fmt_string_expr(pref), i),
        PathExpr::SuffixArg(i, suf) => format!("{{let mut _s=x.argv.get({}).cloned().unwrap_or_default();_s.push_str(&{});_s}}", i, fmt_string_expr(suf)),
    }
}

fn emit_source_expr(src: &SourceExpr, cur_file_var: Option<&str>) -> String {
    match src {
        SourceExpr::Stdin => String::from("x.stdin.clone()"),
        SourceExpr::File(p) => format!("x.files.get(&{}).cloned().unwrap_or_default()", emit_path_expr(p)),
        SourceExpr::ArgBytes(i) => format!("x.argv.get({}).map(|s| s.as_bytes().to_vec()).unwrap_or_default()", i),
        SourceExpr::ArgJoin(st, sep) => format!(
            "{{let mut _o=Vec::new();if {}<x.argv.len(){{for (_k,_a) in x.argv[{}..].iter().enumerate(){{if _k>0{{_o.extend_from_slice({});}}_o.extend_from_slice(_a.as_bytes());}}}}_o}}",
            st, st, fmt_u8_slice(sep)
        ),
        SourceExpr::FileNamesJoined(sep, nl) => format!(
            "{{let mut _o=Vec::new();for (_k,_nm) in x.files.keys().enumerate(){{if _k>0{{_o.extend_from_slice({});}}_o.extend_from_slice(_nm.as_bytes());}}if {} && !x.files.is_empty(){{_o.push(10u8);}}_o}}",
            fmt_u8_slice(sep), nl
        ),
        SourceExpr::CurrentFile => match cur_file_var {
            Some(v) => format!("{}.to_vec()", v),
            None => String::from("Vec::new()"),
        },
    }
}

fn emit_scalar_val_expr(sv: &ScalarVal, seq_var: &str) -> String {
    match sv {
        ScalarVal::Const(c) => format!("{}i64", c),
        ScalarVal::ArgInt(i) => format!("x.argv.get({}).and_then(|s| rt_parse_i64(s.trim().as_bytes())).unwrap_or(0i64)", i),
        ScalarVal::SeqLen => format!("({}.len() as i64)", seq_var),
        ScalarVal::SeqFirst => format!("{}.first().copied().unwrap_or(0i64)", seq_var),
        ScalarVal::SeqLast => format!("{}.last().copied().unwrap_or(0i64)", seq_var),
        ScalarVal::SeqSum => format!("{}.iter().fold(0i64,|a,&v|a.wrapping_add(v))", seq_var),
        ScalarVal::SeqMin => format!("{}.iter().copied().min().unwrap_or(0i64)", seq_var),
        ScalarVal::SeqMax => format!("{}.iter().copied().max().unwrap_or(0i64)", seq_var),
    }
}

fn emit_step_expr(e: &StepExpr, seq_var: &str, dir_tag: u8) -> String {
    match e {
        StepExpr::Item => String::from("_item"),
        StepExpr::Idx => String::from("_idx"),
        StepExpr::Len => String::from("_len"),
        StepExpr::S0 => String::from("_s0"),
        StepExpr::S1 => String::from("_s1"),
        StepExpr::SeqRel { offset, pad_mode } => format!(
            "rt_seq_rel(&{}, {}u8, _idx, {}i64, {}u8, {}i64)",
            seq_var, dir_tag, *offset as i64, pad_mode.tag(), pad_mode.val()
        ),
        StepExpr::ArgInt(i) => format!("x.argv.get({}).and_then(|s| rt_parse_i64(s.trim().as_bytes())).unwrap_or(0i64)", i),
        StepExpr::Const(c) => format!("{}i64", c),
        StepExpr::Neg(a) => format!("({}).wrapping_neg()", emit_step_expr(a, seq_var, dir_tag)),
        StepExpr::Abs(a) => format!("({}).wrapping_abs()", emit_step_expr(a, seq_var, dir_tag)),
        StepExpr::Not01(a) => format!("(if ({}) == 0i64 {{1i64}} else {{0i64}})", emit_step_expr(a, seq_var, dir_tag)),
        StepExpr::Bin(op, a, b) => emit_binop_expr(*op, &emit_step_expr(a, seq_var, dir_tag), &emit_step_expr(b, seq_var, dir_tag)),
        StepExpr::Cmp(op, a, b) => format!("(if {} {{1i64}} else {{0i64}})", emit_cmp_expr(*op, &emit_step_expr(a, seq_var, dir_tag), &emit_step_expr(b, seq_var, dir_tag))),
        StepExpr::If(c, t, f) => format!("(if ({}) != 0i64 {{ {} }} else {{ {} }})", emit_step_expr(c, seq_var, dir_tag), emit_step_expr(t, seq_var, dir_tag), emit_step_expr(f, seq_var, dir_tag)),
    }
}

fn emit_reduce_code(op: &ReduceOp, seq_expr: &str) -> String {
    match op {
        ReduceOp::Sum => format!("rt_reduce(0, 0, {})", seq_expr),
        ReduceOp::Prod => format!("rt_reduce(1, 0, {})", seq_expr),
        ReduceOp::Min => format!("rt_reduce(2, 0, {})", seq_expr),
        ReduceOp::Max => format!("rt_reduce(3, 0, {})", seq_expr),
        ReduceOp::Len => format!("rt_reduce(4, 0, {})", seq_expr),
        ReduceOp::XorSum => format!("rt_reduce(5, 0, {})", seq_expr),
        ReduceOp::CountGt(c) => format!("rt_reduce(6, {}i64, {})", c, seq_expr),
        ReduceOp::CountEq(c) => format!("rt_reduce(7, {}i64, {})", c, seq_expr),
        ReduceOp::CountLt(c) => format!("rt_reduce(8, {}i64, {})", c, seq_expr),
        ReduceOp::ArgMax => format!("rt_reduce(9, 0, {})", seq_expr),
        ReduceOp::ArgMin => format!("rt_reduce(10, 0, {})", seq_expr),
    }
}

fn emit_seq_op_block(op: &SeqOp, cur_var: &str, aux_var: &str) -> String {
    match op {
        SeqOp::BroadcastScalar { op, rhs, swap } => {
            let sval = emit_scalar_val_expr(rhs, cur_var);
            let expr = if *swap {
                emit_binop_expr(*op, "_sc", "_v")
            } else {
                emit_binop_expr(*op, "_v", "_sc")
            };
            format!("{{let _sc={};let mut _o=Vec::with_capacity({}.len());for &_v in &{}{{_o.push({});}}_o}}", sval, cur_var, cur_var, expr)
        }
        SeqOp::ZipStrict { op, rhs, mode } => {
            let exact = *mode == ZipMode::ExactOrEmpty;
            let body = emit_binop_expr(*op, "_a", "_b");
            match rhs {
                AuxSeqSource::SecondInput => format!(
                    "{{let mut _o=Vec::new();if !{} || {}.len()=={}.len(){{let _m=if {}.len()<{}.len(){{{}.len()}}else{{{}.len()}};for _i in 0.._m{{let _a={}[_i];let _b={}[_i];_o.push({});}}}}_o}}",
                    exact, cur_var, aux_var, cur_var, aux_var, cur_var, aux_var, cur_var, aux_var, body
                ),
                AuxSeqSource::ReversedSelf => format!(
                    "{{let _n={}.len();let mut _o=Vec::with_capacity(_n);for _i in 0.._n{{let _a={}[_i];let _b={}[_n-1-_i];_o.push({});}}_o}}",
                    cur_var, cur_var, cur_var, body
                ),
                AuxSeqSource::Indices => format!(
                    "{{let mut _o=Vec::with_capacity({}.len());for (_i,&_a) in {}.iter().enumerate(){{let _b=_i as i64;_o.push({});}}_o}}",
                    cur_var, cur_var, body
                ),
                AuxSeqSource::ShiftedLeft(k) => format!(
                    "{{let mut _o=Vec::new();if {}.len()>{}{{for _i in 0..({}.len()-{}){{let _a={}[_i+{}];let _b={}[_i];_o.push({});}}}}_o}}",
                    cur_var, k, cur_var, k, cur_var, k, cur_var, body
                ),
                AuxSeqSource::ShiftedRight(k) => format!(
                    "{{let mut _o=Vec::new();if {}.len()>{}{{for _i in 0..({}.len()-{}){{let _a={}[_i];let _b={}[_i+{}];_o.push({});}}}}_o}}",
                    cur_var, k, cur_var, k, cur_var, cur_var, k, body
                ),
                AuxSeqSource::HalfSplit => format!(
                    "{{let mut _o=Vec::new();if !{} || {}.len()%2==0{{let _h={}.len()/2;for _i in 0.._h{{let _a={}[_i];let _b={}[_i+_h];_o.push({});}}}}_o}}",
                    exact, cur_var, cur_var, cur_var, cur_var, body
                ),
            }
        }
        SeqOp::Reverse => format!("{{let mut _o={}.clone();_o.reverse();_o}}", cur_var),
        SeqOp::SortAsc => format!("{{let mut _o={}.clone();_o.sort();_o}}", cur_var),
        SeqOp::SortDesc => format!("{{let mut _o={}.clone();_o.sort();_o.reverse();_o}}", cur_var),
        SeqOp::UniqueGlobal => format!("{{let mut _s=BTreeSet::new();let mut _o=Vec::new();for &_v in &{}{{if _s.insert(_v){{_o.push(_v);}}}}_o}}", cur_var),
        SeqOp::Take(s) => format!("{{let _k=({}).max(0) as usize;let _m=if _k<{}.len(){{_k}}else{{{}.len()}};{}[.._m].to_vec()}}", emit_scalar_val_expr(s, cur_var), cur_var, cur_var, cur_var),
        SeqOp::Drop(s) => format!("{{let _k=({}).max(0) as usize;if _k>={}.len(){{Vec::new()}}else{{{}[_k..].to_vec()}}}}", emit_scalar_val_expr(s, cur_var), cur_var, cur_var),
        SeqOp::TakeRight(s) => format!("{{let _k=({}).max(0) as usize;let _st={}.len().saturating_sub(_k);{}[_st..].to_vec()}}", emit_scalar_val_expr(s, cur_var), cur_var, cur_var),
        SeqOp::DropRight(s) => format!("{{let _k=({}).max(0) as usize;let _en={}.len().saturating_sub(_k);{}[.._en].to_vec()}}", emit_scalar_val_expr(s, cur_var), cur_var, cur_var),
        SeqOp::Stride { step, offset } => format!("{{let mut _o=Vec::new();let mut _i={};while _i<{}.len(){{_o.push({}[_i]);_i+={};}}_o}}", offset, cur_var, cur_var, (*step).max(1)),
        SeqOp::RotateLeft(s) => format!("{{let _n={}.len();if _n<=1{{{}.clone()}}else{{let _k=rt_rem_e({},_n as i64) as usize;let mut _o=Vec::with_capacity(_n);_o.extend_from_slice(&{}[_k..]);_o.extend_from_slice(&{}[.._k]);_o}}}}", cur_var, cur_var, emit_scalar_val_expr(s, cur_var), cur_var, cur_var),
        SeqOp::RotateRight(s) => format!("{{let _n={}.len();if _n<=1{{{}.clone()}}else{{let _k=rt_rem_e({},_n as i64) as usize;let _sp=_n-_k;let mut _o=Vec::with_capacity(_n);_o.extend_from_slice(&{}[_sp..]);_o.extend_from_slice(&{}[.._sp]);_o}}}}", cur_var, cur_var, emit_scalar_val_expr(s, cur_var), cur_var, cur_var),
        SeqOp::RepeatEach(s) => format!("{{let _k=({}).clamp(0,64) as usize;let mut _o=Vec::new();for &_v in &{}{{for _ in 0.._k{{if _o.len()>=65536{{break;}}_o.push(_v);}}}}_o}}", emit_scalar_val_expr(s, cur_var), cur_var),
        SeqOp::Reduce(r) => format!("vec![{}]", emit_reduce_code(r, &format!("&{}", cur_var))),
        SeqOp::Transduce(t) => {
            let dt = t.dir.tag();
            let mut s = String::new();
            s.push_str(&format!("{{let _n={}.len();let _len=_n as i64;let mut _s0={};let mut _s1={};let mut _o=Vec::new();", cur_var, emit_scalar_val_expr(&t.init_s0, cur_var), emit_scalar_val_expr(&t.init_s1, cur_var)));
            s.push_str("for _si in 0.._n{");
            match t.dir {
                ScanDir::L2R => s.push_str(&format!("let _item={}[_si];", cur_var)),
                ScanDir::R2LKeepOrder | ScanDir::R2LRevOrder => s.push_str(&format!("let _item={}[_n-1-_si];", cur_var)),
            }
            s.push_str("let _idx=_si as i64;");
            match &t.step_emit {
                EmitRule::None => {}
                EmitRule::One(e) => s.push_str(&format!("if _o.len()<65536{{_o.push({});}}", emit_step_expr(e, cur_var, dt))),
                EmitRule::IfOne { cond, val } => s.push_str(&format!("if ({})!=0i64 && _o.len()<65536{{_o.push({});}}", emit_step_expr(cond, cur_var, dt), emit_step_expr(val, cur_var, dt))),
                EmitRule::IfTwo { cond, v1, v2 } => s.push_str(&format!("if ({})!=0i64 && _o.len()+2<=65536{{_o.push({});_o.push({});}}", emit_step_expr(cond, cur_var, dt), emit_step_expr(v1, cur_var, dt), emit_step_expr(v2, cur_var, dt))),
                EmitRule::Pair(a, b) => s.push_str(&format!("if _o.len()+2<=65536{{_o.push({});_o.push({});}}", emit_step_expr(a, cur_var, dt), emit_step_expr(b, cur_var, dt))),
                EmitRule::CondList { cond, then_vals, else_vals } => {
                    s.push_str(&format!("if ({})!=0i64{{", emit_step_expr(cond, cur_var, dt)));
                    for e in then_vals { s.push_str(&format!("if _o.len()<65536{{_o.push({});}}", emit_step_expr(e, cur_var, dt))); }
                    s.push_str("}else{");
                    for e in else_vals { s.push_str(&format!("if _o.len()<65536{{_o.push({});}}", emit_step_expr(e, cur_var, dt))); }
                    s.push('}');
                }
                EmitRule::Repeat { count, val } => {
                    s.push_str(&format!("let _rc=({}).clamp(0,4096) as usize;let _rv={};for _ in 0.._rc{{if _o.len()>=65536{{break;}}_o.push(_rv);}}", emit_step_expr(count, cur_var, dt), emit_step_expr(val, cur_var, dt)));
                }
            }
            s.push_str(&format!("let _ns0={};let _ns1={};_s0=_ns0;_s1=_ns1;}}", emit_step_expr(&t.next_s0, cur_var, dt), emit_step_expr(&t.next_s1, cur_var, dt)));
            match &t.flush {
                FlushRule::None => {}
                FlushRule::One(e) => {
                    s.push_str(&format!("let _item=0i64;let _idx=_len;if _o.len()<65536{{_o.push({});}}", emit_step_expr(e, cur_var, dt)));
                }
                FlushRule::IfNonEmpty(vals) => {
                    s.push_str("if _n>0{let _item=0i64;let _idx=_len;");
                    for e in vals { s.push_str(&format!("if _o.len()<65536{{_o.push({});}}", emit_step_expr(e, cur_var, dt))); }
                    s.push('}');
                }
                FlushRule::If { cond, vals } => {
                    s.push_str(&format!("let _item=0i64;let _idx=_len;if ({})!=0i64{{", emit_step_expr(cond, cur_var, dt)));
                    for e in vals { s.push_str(&format!("if _o.len()<65536{{_o.push({});}}", emit_step_expr(e, cur_var, dt))); }
                    s.push('}');
                }
            }
            if t.dir == ScanDir::R2LKeepOrder {
                s.push_str("_o.reverse();");
            }
            s.push_str("_o}");
            s
        }
        SeqOp::Mealy(m) => {
            format!(
                "rt_mealy(&{}, {}u8, {}, {}, {}i64, {}, {}, {})",
                cur_var,
                m.dir.tag(),
                m.n_states,
                m.init_state,
                m.sym_offset,
                m.alpha_size,
                fmt_u8_slice(&m.next_state),
                fmt_i64_slice(&m.out_val),
            )
        }
        SeqOp::NeuralRnn(net) => {
            let pr = match net.post_rem { Some(m) => format!("Some({}i64)", m), None => String::from("None") };
            let pc = match net.post_clamp { Some((a, b)) => format!("Some(({}i64,{}i64))", a, b), None => String::from("None") };
            format!(
                "rt_neural_rnn(&{}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})",
                cur_var,
                net.dir.tag(),
                net.hidden_dim,
                net.act.tag(),
                net.input_lags.min(3),
                net.cyclic_pad,
                net.emit_stride.max(1),
                net.flush_partial,
                fmt_f64(net.input_scale),
                fmt_f64(net.output_scale),
                fmt_f64_slice(&net.h0),
                fmt_f64_slice(&net.w_hh),
                fmt_f64_slice(&net.w_hx),
                fmt_f64_slice(&net.b_h),
                fmt_f64_slice(&net.w_yh),
                fmt_f64_slice(&net.w_yx),
                fmt_f64(net.b_y),
                net.has_emit_gate,
                fmt_f64_slice(&net.w_gh),
                fmt_f64_slice(&net.w_gx),
                fmt_f64(net.b_g),
                net.emit_final_only,
                pr,
                pc
            )
        }
        SeqOp::NeuralMlp(net) => {
            let pr = match net.post_rem { Some(m) => format!("Some({}i64)", m), None => String::from("None") };
            let pc = match net.post_clamp { Some((a, b)) => format!("Some(({}i64,{}i64))", a, b), None => String::from("None") };
            format!(
                "rt_neural_mlp(&{}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})",
                cur_var,
                net.radius,
                net.causal_only,
                net.cyclic_pad,
                fmt_f64(net.pad_val),
                net.hidden_dim,
                net.act.tag(),
                fmt_f64(net.input_scale),
                fmt_f64(net.output_scale),
                fmt_f64_slice(&net.w1),
                fmt_f64_slice(&net.b1),
                fmt_f64_slice(&net.w2),
                fmt_f64_slice(&net.w_skip),
                fmt_f64(net.b2),
                net.has_emit_gate,
                fmt_f64_slice(&net.w_g1),
                fmt_f64(net.b_g),
                pr,
                pc
            )
        }
    }
}

fn emit_scalar_expr(e: &ScalarExpr, cur_file_var: Option<&str>) -> String {
    match e {
        ScalarExpr::Argc => String::from("(x.argv.len() as i64)"),
        ScalarExpr::ArgInt(i) => format!("x.argv.get({}).and_then(|s| rt_parse_i64(s.trim().as_bytes())).unwrap_or(0i64)", i),
        ScalarExpr::ByteLen(s) => format!("(({}).len() as i64)", emit_source_expr(s, cur_file_var)),
        ScalarExpr::LineCount(s) => format!("(rt_split_lines(&{}).0.len() as i64)", emit_source_expr(s, cur_file_var)),
        ScalarExpr::WordCount(s) => format!("rt_word_count(&{})", emit_source_expr(s, cur_file_var)),
        ScalarExpr::FileCount => String::from("(x.files.len() as i64)"),
    }
}

fn emit_line_pred(p: &LinePred, line_var: &str) -> String {
    match p {
        LinePred::NonEmpty => format!("!{}.is_empty()", line_var),
        LinePred::ContainsArg(i) => format!("rt_contains({}, x.argv.get({}).map(|s| s.as_bytes()).unwrap_or(&[]))", line_var, i),
        LinePred::StartsArg(i) => format!("{}.starts_with(x.argv.get({}).map(|s| s.as_bytes()).unwrap_or(&[]))", line_var, i),
        LinePred::Not(inner) => format!("!({})", emit_line_pred(inner, line_var)),
    }
}

fn trailing_nl_tag(t: TrailingNl) -> u8 {
    match t {
        TrailingNl::Always => 0,
        TrailingNl::WhenNonEmpty => 1,
        TrailingNl::MatchInput => 2,
        TrailingNl::Never => 3,
    }
}

fn emit_byte_expr(e: &ByteExpr, cur_file_var: Option<&str>) -> String {
    match e {
        ByteExpr::Empty => String::from("Vec::new()"),
        ByteExpr::Const(b) => fmt_u8_vec(b),
        ByteExpr::Source(s) => emit_source_expr(s, cur_file_var),
        ByteExpr::Template(parts) => {
            let mut s = String::from("{let mut _out=Vec::new();");
            for p in parts {
                match p {
                    TemplatePart::Lit(b) => s.push_str(&format!("_out.extend_from_slice({});", fmt_u8_slice(b))),
                    TemplatePart::Arg(i) => s.push_str(&format!("if let Some(_a)=x.argv.get({}){{_out.extend_from_slice(_a.as_bytes());}}", i)),
                }
            }
            s.push_str("_out}");
            s
        }
        ByteExpr::IntSeqPipe { src, src2, in_codec, out_codec, ops } => {
            let mut s = format!("{{let _raw={};let _hnl=_raw.last()==Some(&10u8);let mut _seq=rt_parse_ints(&_raw,{}).unwrap_or_default();", emit_source_expr(src, cur_file_var), fmt_u8_slice(&in_codec.sep));
            match src2 {
                Some(s2) => s.push_str(&format!("let _raw2={};let _aux=rt_parse_ints(&_raw2,{}).unwrap_or_default();", emit_source_expr(s2, cur_file_var), fmt_u8_slice(&in_codec.sep))),
                None => s.push_str("let _aux: Vec<i64> = Vec::new();"),
            }
            for op in ops {
                s.push_str(&format!("_seq={};", emit_seq_op_block(op, "_seq", "_aux")));
            }
            s.push_str(&format!("rt_fmt_ints(&_seq, {}, {}, _hnl)}}", fmt_u8_slice(&out_codec.sep), trailing_nl_tag(out_codec.trailing_nl)));
            s
        }
        ByteExpr::ByteSeqPipe { src, src2, codec, ops } => {
            let wrap = codec.out_mode == ByteOutMode::Wrap256;
            let in_off = codec.in_offset as i64;
            let out_off = codec.out_offset as i64;
            let nl_tag = trailing_nl_tag(codec.trailing_nl);
            let mut s = format!(
                "{{let _raw={};let _hnl=_raw.last()==Some(&10u8);let _body=if {} && _hnl{{&_raw[.._raw.len()-1]}}else{{_raw.as_slice()}};let mut _seq:Vec<i64>=_body.iter().map(|&b|(b as i64)-{}i64).collect();",
                emit_source_expr(src, cur_file_var), codec.strip_in_nl, in_off
            );
            match src2 {
                Some(s2) => s.push_str(&format!(
                    "let _raw2={};let _b2=if {} && _raw2.last()==Some(&10u8){{&_raw2[.._raw2.len()-1]}}else{{_raw2.as_slice()}};let _aux:Vec<i64>=_b2.iter().map(|&b|(b as i64)-{}i64).collect();",
                    emit_source_expr(s2, cur_file_var), codec.strip_in_nl, in_off
                )),
                None => s.push_str("let _aux: Vec<i64> = Vec::new();"),
            }
            for op in ops {
                s.push_str(&format!("_seq={};", emit_seq_op_block(op, "_seq", "_aux")));
            }
            s.push_str(&format!(
                "let mut _out=rt_seq_to_bytes(&_seq, {}i64, {});let _anl=match {}u8{{0=>true,1=>!_out.is_empty(),2=>_hnl && !_out.is_empty(),_=>false}};if _anl{{_out.push(10u8);}}_out}}",
                out_off, wrap, nl_tag
            ));
            s
        }
        ByteExpr::LinePipe { src, op } => {
            let mut s = format!("{{let _raw={};let (mut _lines,_hnl)=rt_split_lines(&_raw);let _lseq=[_lines.len() as i64];", emit_source_expr(src, cur_file_var));
            match op {
                LineOp::Reverse => s.push_str("_lines.reverse();rt_join_lines(&_lines,_hnl)"),
                LineOp::Sort { desc, unique } => {
                    s.push_str("_lines.sort();");
                    if *desc { s.push_str("_lines.reverse();"); }
                    if *unique { s.push_str("_lines.dedup();"); }
                    s.push_str("rt_join_lines(&_lines,_hnl)");
                }
                LineOp::DedupAdj => s.push_str("let mut _out:Vec<Vec<u8>>=Vec::new();for _l in _lines{if _out.last().map(|p|p.as_slice()!=_l.as_slice()).unwrap_or(true){_out.push(_l);}}rt_join_lines(&_out,_hnl)"),
                LineOp::DedupGlobal => s.push_str("let mut _seen=BTreeSet::new();let mut _out=Vec::new();for _l in _lines{if _seen.insert(_l.clone()){_out.push(_l);}}rt_join_lines(&_out,_hnl)"),
                LineOp::Take(sv) => s.push_str(&format!("let _k=({}).max(0) as usize;let _m=if _k<_lines.len(){{_k}}else{{_lines.len()}};rt_join_lines(&_lines[.._m],_hnl)", emit_scalar_val_expr(sv, "_lseq"))),
                LineOp::Drop(sv) => s.push_str(&format!("let _k=({}).max(0) as usize;let _sl=if _k>=_lines.len(){{&[][..]}}else{{&_lines[_k..]}};rt_join_lines(_sl,_hnl)", emit_scalar_val_expr(sv, "_lseq"))),
                LineOp::TakeLast(sv) => s.push_str(&format!("let _k=({}).max(0) as usize;let _st=_lines.len().saturating_sub(_k);rt_join_lines(&_lines[_st..],_hnl)", emit_scalar_val_expr(sv, "_lseq"))),
                LineOp::DropLast(sv) => s.push_str(&format!("let _k=({}).max(0) as usize;let _en=_lines.len().saturating_sub(_k);rt_join_lines(&_lines[.._en],_hnl)", emit_scalar_val_expr(sv, "_lseq"))),
                LineOp::Filter(p) => s.push_str(&format!("let _out:Vec<Vec<u8>>=_lines.into_iter().filter(|_ln| {}).collect();rt_join_lines(&_out,_hnl)", emit_line_pred(p, "_ln"))),
                LineOp::MapBytes { ops, out_mode } => {
                    let wrap = *out_mode == ByteOutMode::Wrap256;
                    s.push_str("let mut _out=Vec::with_capacity(_lines.len());let _aux:Vec<i64>=Vec::new();for _ln in &_lines{let mut _seq:Vec<i64>=_ln.iter().map(|&b|b as i64).collect();");
                    for o in ops { s.push_str(&format!("_seq={};", emit_seq_op_block(o, "_seq", "_aux"))); }
                    s.push_str(&format!("_out.push(rt_seq_to_bytes(&_seq, 0i64, {}));}}rt_join_lines(&_out,_hnl)", wrap));
                }
                LineOp::MapInts { in_codec, out_codec, ops } => {
                    s.push_str(&format!("let mut _out=Vec::with_capacity(_lines.len());let _aux:Vec<i64>=Vec::new();for _ln in &_lines{{let mut _seq=rt_parse_ints(_ln,{}).unwrap_or_default();", fmt_u8_slice(&in_codec.sep)));
                    for o in ops { s.push_str(&format!("_seq={};", emit_seq_op_block(o, "_seq", "_aux"))); }
                    s.push_str(&format!("_out.push(rt_fmt_ints(&_seq,{},3,false));}}rt_join_lines(&_out,_hnl)", fmt_u8_slice(&out_codec.sep)));
                }
                LineOp::Join(sep, nl) => s.push_str(&format!("let mut _o=Vec::new();for (_i,_l) in _lines.iter().enumerate(){{if _i>0{{_o.extend_from_slice({});}}_o.extend_from_slice(_l);}}if {} && !_lines.is_empty(){{_o.push(10u8);}}_o", fmt_u8_slice(sep), nl)),
                LineOp::Decorate { prefix, suffix, numbered, start, num_sep } => {
                    s.push_str("let mut _out=Vec::with_capacity(_lines.len());for (_i,_l) in _lines.iter().enumerate(){let mut _r=Vec::new();");
                    if !prefix.is_empty() { s.push_str(&format!("_r.extend_from_slice({});", fmt_u8_slice(prefix))); }
                    if *numbered {
                        s.push_str(&format!("rt_push_i64(&mut _r, ({}i64).wrapping_add(_i as i64));", start));
                        if !num_sep.is_empty() { s.push_str(&format!("_r.extend_from_slice({});", fmt_u8_slice(num_sep))); }
                    }
                    s.push_str("_r.extend_from_slice(_l);");
                    if !suffix.is_empty() { s.push_str(&format!("_r.extend_from_slice({});", fmt_u8_slice(suffix))); }
                    s.push_str("_out.push(_r);}rt_join_lines(&_out,_hnl)");
                }
                LineOp::SelectField { delim, field } => {
                    s.push_str(&format!("let _fi=({}).max(0) as usize;let mut _out=Vec::with_capacity(_lines.len());for _ln in &_lines{{let mut _cur=0usize;let mut _st=0usize;let mut _pk:&[u8]=&[];for _i in 0..=_ln.len(){{if _i==_ln.len()||_ln[_i]=={}u8{{if _cur==_fi{{_pk=&_ln[_st.._i];break;}}_cur+=1;_st=_i+1;}}}}_out.push(_pk.to_vec());}}rt_join_lines(&_out,_hnl)", emit_scalar_val_expr(field, "_lseq"), delim));
                }
            }
            s.push('}');
            s
        }
        ByteExpr::ScalarText { expr, suffix } => {
            format!("{{let mut _out=Vec::new();rt_push_i64(&mut _out, {});_out.extend_from_slice({});_out}}", emit_scalar_expr(expr, cur_file_var), fmt_u8_slice(suffix))
        }
    }
}

fn emit_guard_expr(g: &GuardPred) -> String {
    match g {
        GuardPred::ArgcCmp(op, v) => emit_cmp_expr(*op, "(x.argv.len() as i64)", &format!("{}i64", v)),
        GuardPred::ArgEq(i, b) => format!("x.argv.get({}).map(|s| s.as_bytes() == {}).unwrap_or(false)", i, fmt_u8_slice(b)),
        GuardPred::ArgIsInt(i) => format!("x.argv.get({}).and_then(|s| rt_parse_i64(s.trim().as_bytes())).is_some()", i),
        GuardPred::ArgIntCmp(i, op, v) => format!("x.argv.get({}).and_then(|s| rt_parse_i64(s.trim().as_bytes())).map(|_iv| {}).unwrap_or(false)", i, emit_cmp_expr(*op, "_iv", &format!("{}i64", v))),
        GuardPred::FileExists(p) => format!("{{let _p={};!_p.is_empty() && x.files.contains_key(&_p)}}", emit_path_expr(p)),
        GuardPred::FileEmpty(p) => format!("x.files.get(&{}).map(|d| d.is_empty()).unwrap_or(true)", emit_path_expr(p)),
        GuardPred::StdinEmpty => String::from("x.stdin.is_empty()"),
        GuardPred::IntSeqParseOk(src, c) => format!("rt_parse_ints(&{}, {}).is_some()", emit_source_expr(src, None), fmt_u8_slice(&c.sep)),
        GuardPred::BytesInRange { src, strip_nl, lo, hi } => format!(
            "{{let _r={};let _b=if {} && _r.last()==Some(&10u8){{&_r[.._r.len()-1]}}else{{_r.as_slice()}};_b.iter().all(|&b| b>={}u8 && b<={}u8)}}",
            emit_source_expr(src, None), strip_nl, lo, hi
        ),
        GuardPred::SeqLenCmp(src, codec, op, v) => match codec {
            Some(c) => format!("{{let _ln=rt_parse_ints(&{}, {}).map(|s| s.len() as i64).unwrap_or(0);{}}}", emit_source_expr(src, None), fmt_u8_slice(&c.sep), emit_cmp_expr(*op, "_ln", &format!("{}i64", v))),
            None => emit_cmp_expr(*op, &format!("(({}).len() as i64)", emit_source_expr(src, None)), &format!("{}i64", v)),
        },
        GuardPred::TwoSeqLenNeq(s1, s2, codec) => match codec {
            Some(c) => format!(
                "{{let _l1=rt_parse_ints(&{},{}).map(|s|s.len()).unwrap_or(0);let _l2=rt_parse_ints(&{},{}).map(|s|s.len()).unwrap_or(0);_l1!=_l2}}",
                emit_source_expr(s1, None), fmt_u8_slice(&c.sep), emit_source_expr(s2, None), fmt_u8_slice(&c.sep)
            ),
            None => format!("(({}).len() != ({}).len())", emit_source_expr(s1, None), emit_source_expr(s2, None)),
        },
        GuardPred::Not(a) => format!("!({})", emit_guard_expr(a)),
        GuardPred::And(a, b) => format!("(({}) && ({}))", emit_guard_expr(a), emit_guard_expr(b)),
        GuardPred::Or(a, b) => format!("(({}) || ({}))", emit_guard_expr(a), emit_guard_expr(b)),
    }
}

fn emit_action_expr(a: &ActionPlan) -> String {
    let ec = match &a.exit_code {
        ExitExpr::Const(c) => format!("{}i32", c),
    };
    let so = emit_byte_expr(&a.stdout, None);
    let se = emit_byte_expr(&a.stderr, None);
    let fl = match &a.files {
        FilePlan::Unchanged => String::from("x.files.clone()"),
        FilePlan::Clear => String::from("BTreeMap::new()"),
        FilePlan::Ops(ops) => {
            let mut s = String::from("{let mut _f=x.files.clone();");
            for op in ops {
                match op {
                    FileOp::Write { path, content } => s.push_str(&format!("let _p={};if !_p.is_empty(){{_f.insert(_p, {});}}", emit_path_expr(path), emit_byte_expr(content, None))),
                    FileOp::Append { path, content } => s.push_str(&format!("let _p={};if !_p.is_empty(){{let _add={};_f.entry(_p).or_insert_with(Vec::new).extend_from_slice(&_add);}}", emit_path_expr(path), emit_byte_expr(content, None))),
                    FileOp::Delete { path } => s.push_str(&format!("let _p={};_f.remove(&_p);", emit_path_expr(path))),
                    FileOp::Copy { src, dst } => s.push_str(&format!("let _sp={};let _dp={};if !_dp.is_empty(){{if let Some(_d)=_f.get(&_sp).cloned(){{_f.insert(_dp,_d);}}}}", emit_path_expr(src), emit_path_expr(dst))),
                    FileOp::Rename { src, dst } => s.push_str(&format!("let _sp={};let _dp={};if !_dp.is_empty(){{if let Some(_d)=_f.remove(&_sp){{_f.insert(_dp,_d);}}}}", emit_path_expr(src), emit_path_expr(dst))),
                    FileOp::TransformAll { content } => s.push_str(&format!("let _ks:Vec<String>=_f.keys().cloned().collect();for _k in _ks{{if let Some(_cf)=_f.get(&_k).cloned(){{let _nb={};_f.insert(_k,_nb);}}}}", emit_byte_expr(content, Some("_cf.as_slice()")))),
                }
            }
            s.push_str("_f}");
            s
        }
    };
    format!("Output {{ exit_code: {}, stdout: {}, stderr: {}, files: {} }}", ec, so, se, fl)
}

fn emit_exec_expr(p: &ExecProgram) -> String {
    match p {
        ExecProgram::Leaf(a) => emit_action_expr(a),
        ExecProgram::Branch { cond, then_b, else_b } => {
            format!("if {} {{ {} }} else {{ {} }}", emit_guard_expr(cond), emit_exec_expr(then_b), emit_exec_expr(else_b))
        }
    }
}

fn emit_student_source(programs: &BTreeMap<String, ExecProgram>) -> String {
    let mut needs = CodegenNeeds::new();
    for p in programs.values() {
        scan_needs_exec(p, &mut needs);
    }
    if needs.int_codec {
        needs.parse_i64 = true;
        needs.push_i64 = true;
    }
    if needs.seq_to_bytes || needs.seq_rel || needs.rnn || needs.mlp {
        needs.div_rem = true;
    }

    let mut src = String::new();
    src.push_str("// Generated standalone student program\n");

    if needs.div_rem {
        src.push_str("fn rt_div_e(a: i64, b: i64) -> i64 { if b == 0 { 0 } else if a == i64::MIN && b == -1 { i64::MAX } else { a.div_euclid(b) } }\n");
        src.push_str("fn rt_rem_e(a: i64, b: i64) -> i64 { if b == 0 { 0 } else if a == i64::MIN && b == -1 { 0 } else { a.rem_euclid(b) } }\n");
    }
    if needs.parse_i64 {
        src.push_str("fn rt_parse_i64(b: &[u8]) -> Option<i64> { if b.is_empty() { return None; } let mut i=0usize; let neg=if b[0]==45{i=1;true}else if b[0]==43{i=1;false}else{false}; if i>=b.len(){return None;} let mut acc:i128=0; while i<b.len(){ let c=b[i]; if c<48||c>57{return None;} acc=acc*10+(c-48) as i128; if acc>(i64::MAX as i128)+1{return None;} i+=1; } let v=if neg{-acc}else{acc}; if v<i64::MIN as i128||v>i64::MAX as i128{None}else{Some(v as i64)} }\n");
    }
    if needs.push_i64 {
        src.push_str("fn rt_push_i64(out: &mut Vec<u8>, v: i64) { if v==0{out.push(48u8);return;} let mut n:u128=if v<0{out.push(45u8);(-(v as i128)) as u128}else{v as u128}; let mut buf=[0u8;24]; let mut l=0usize; while n>0{buf[l]=48u8+(n%10) as u8;n/=10;l+=1;} while l>0{l-=1;out.push(buf[l]);} }\n");
    }
    if needs.int_codec {
        src.push_str("fn rt_parse_ints(data: &[u8], sep: &[u8]) -> Option<Vec<i64>> { if data.is_empty(){return Some(Vec::new());} let body=if data.last()==Some(&10u8){&data[..data.len()-1]}else{data}; if body.is_empty(){return Some(Vec::new());} if sep.is_empty(){return None;} let mut out=Vec::new(); let mut st=0usize; let sl=sep.len(); while st<=body.len(){ let mut fd=None; if sl==1{ let sb=sep[0]; let mut k=st; while k<body.len(){ if body[k]==sb{fd=Some(k);break;} k+=1; } } else if body.len()>=st+sl{ let mut k=st; while k+sl<=body.len(){ if &body[k..k+sl]==sep{fd=Some(k);break;} k+=1; } } let en=match fd{Some(p)=>p,None=>body.len()}; out.push(rt_parse_i64(&body[st..en])?); match fd{Some(p)=>st=p+sl,None=>break} } Some(out) }\n");
        src.push_str("fn rt_fmt_ints(vals: &[i64], sep: &[u8], nl_mode: u8, in_nl: bool) -> Vec<u8> { let mut out=Vec::new(); for (i,&v) in vals.iter().enumerate(){ if i>0{out.extend_from_slice(sep);} rt_push_i64(&mut out,v); } let add=match nl_mode{0=>true,1=>!vals.is_empty(),2=>in_nl && !vals.is_empty(),_=>false}; if add{out.push(10u8);} out }\n");
    }
    if needs.line_codec {
        src.push_str("fn rt_split_lines(data: &[u8]) -> (Vec<Vec<u8>>, bool) { if data.is_empty(){return (Vec::new(),false);} let hnl=data.last()==Some(&10u8); let body=if hnl{&data[..data.len()-1]}else{data}; let mut ls=Vec::new(); let mut st=0usize; for i in 0..body.len(){ if body[i]==10u8{ls.push(body[st..i].to_vec());st=i+1;} } ls.push(body[st..].to_vec()); (ls,hnl) }\n");
        src.push_str("fn rt_join_lines(ls: &[Vec<u8>], hnl: bool) -> Vec<u8> { if ls.is_empty(){return Vec::new();} let mut out=Vec::new(); for (i,l) in ls.iter().enumerate(){ if i>0{out.push(10u8);} out.extend_from_slice(l); } if hnl{out.push(10u8);} out }\n");
    }
    if needs.word_count {
        src.push_str("fn rt_word_count(d: &[u8]) -> i64 { let mut iw=false; let mut c=0i64; for &b in d{ let w=b==32||b==10||b==9||b==13; if w{iw=false;}else if !iw{iw=true;c+=1;} } c }\n");
    }
    if needs.slice_contains {
        src.push_str("fn rt_contains(h: &[u8], n: &[u8]) -> bool { if n.is_empty(){return true;} if n.len()>h.len(){return false;} for i in 0..=(h.len()-n.len()){ if &h[i..i+n.len()]==n{return true;} } false }\n");
    }
    if needs.seq_to_bytes {
        src.push_str("fn rt_seq_to_bytes(vals: &[i64], out_off: i64, wrap: bool) -> Vec<u8> { let mut out=Vec::with_capacity(vals.len()); for &v in vals{ let s=v.wrapping_add(out_off); out.push(if wrap{rt_rem_e(s,256) as u8}else{s.clamp(0,255) as u8}); } out }\n");
    }
    if needs.reduce {
        src.push_str("fn rt_reduce(k: u8, c: i64, seq: &[i64]) -> i64 { match k { 0=>seq.iter().fold(0i64,|a,&v|a.wrapping_add(v)), 1=>if seq.is_empty(){1}else{seq.iter().fold(1i64,|a,&v|a.wrapping_mul(v))}, 2=>seq.iter().copied().min().unwrap_or(0), 3=>seq.iter().copied().max().unwrap_or(0), 4=>seq.len() as i64, 5=>seq.iter().fold(0i64,|a,&v|a^v), 6=>seq.iter().filter(|&&v|v>c).count() as i64, 7=>seq.iter().filter(|&&v|v==c).count() as i64, 8=>seq.iter().filter(|&&v|v<c).count() as i64, 9=>{if seq.is_empty(){0}else{let mut bi=0;let mut bv=seq[0];for (i,&v) in seq.iter().enumerate(){if v>bv{bv=v;bi=i;}}bi as i64}}, _=>{if seq.is_empty(){0}else{let mut bi=0;let mut bv=seq[0];for (i,&v) in seq.iter().enumerate(){if v<bv{bv=v;bi=i;}}bi as i64}} } }\n");
    }
    if needs.seq_rel {
        src.push_str("fn rt_seq_rel(seq: &[i64], dir: u8, idx: i64, off: i64, pm: u8, pv: i64) -> i64 { let n=seq.len() as i64; if n==0{return if pm==0{pv}else{0};} let t=idx.wrapping_add(off); let p=if t>=0 && t<n{t as usize}else if pm==0{return pv;}else if pm==1{t.clamp(0,n-1) as usize}else{rt_rem_e(t,n) as usize}; if dir==0{seq[p]}else{seq[(n as usize)-1-p]} }\n");
    }
    if needs.mealy {
        src.push_str("fn rt_mealy(seq: &[i64], dir: u8, nst: usize, init: usize, off: i64, asz: usize, ns: &[u8], ov: &[i64]) -> Vec<i64> { let n=seq.len(); if nst==0||asz==0||ns.len()<nst*asz||ov.len()<nst*asz{return Vec::new();} let mut st=init%nst; let mut out=Vec::with_capacity(n); let ms=(asz-1) as i64; for si in 0..n{ let r=if dir==0{seq[si]}else{seq[n-1-si]}; let sym=r.wrapping_sub(off).clamp(0,ms) as usize; let k=st*asz+sym; out.push(ov[k]); st=(ns[k] as usize)%nst; } if dir==1{out.reverse();} out }\n");
    }
    if needs.rnn || needs.mlp {
        src.push_str("fn rt_act(tag: u8, x: f64) -> f64 { match tag { 0=>x, 1=>if x>0.0{x}else{0.0}, 2=>x.tanh(), _=>x.clamp(0.0,1.0) } }\n");
        src.push_str("fn rt_quant(y: f64, pr: Option<i64>, pc: Option<(i64,i64)>) -> i64 { let mut q=if y.is_finite(){y.clamp(-1e15,1e15).round() as i64}else{0}; if let Some(m)=pr{if m>0{q=rt_rem_e(q,m);}} if let Some((lo,hi))=pc{q=q.clamp(lo,hi);} q }\n");
    }
    if needs.rnn {
        src.push_str("fn rt_neural_rnn(seq: &[i64], dir: u8, hdim: usize, act: u8, lags: usize, cyc: bool, stride: usize, flp: bool, in_s: f64, out_s: f64, h0: &[f64], whh: &[f64], whx: &[f64], bh: &[f64], wyh: &[f64], wyx: &[f64], by: f64, has_g: bool, wgh: &[f64], wgx: &[f64], bg: f64, fin: bool, pr: Option<i64>, pc: Option<(i64,i64)>) -> Vec<i64> { let n=seq.len(); let lg=lags.min(3); let idim=1+lg; let mut h=h0.to_vec(); if h.len()!=hdim{h.resize(hdim,0.0);} let mut out=Vec::new(); let inv=if in_s.abs()>1e-12{1.0/in_s}else{1.0}; let st=stride.max(1); let mut ly=0i64; for si in 0..n{ let mut xv=[0.0f64;4]; for d in 0..=lg{ let raw=if si>=d{let p=si-d; if dir==0{seq[p]}else{seq[n-1-p]}}else if cyc && n>0{let p=rt_rem_e((si as i64)-(d as i64),n as i64) as usize; if dir==0{seq[p]}else{seq[n-1-p]}}else{0}; xv[d]=(raw as f64)*inv; } let mut nh=vec![0.0f64;hdim]; for j in 0..hdim{ let mut a=bh[j]; for k in 0..hdim{a+=whh[j*hdim+k]*h[k];} for d in 0..idim{a+=whx[j*idim+d]*xv[d];} let v=rt_act(act,a); nh[j]=if v.is_finite(){v.clamp(-1e12,1e12)}else{0.0}; } h=nh; let mut y=by; for j in 0..hdim{y+=wyh[j]*h[j];} for d in 0..idim{y+=wyx[d]*xv[d];} let q=rt_quant(y*out_s,pr,pc); ly=q; let emit_now=!fin && (st==1 || (si+1)%st==0 || (flp && si+1==n)); if emit_now{ let em=if has_g{let mut g=bg;for j in 0..hdim{g+=wgh[j]*h[j];}for d in 0..idim{g+=wgx[d]*xv[d];}g>0.0}else{true}; if em{out.push(q);} } } if fin{ if n>0{out.push(ly);}else{let mut y=by;for j in 0..hdim{y+=wyh[j]*h[j];}out.push(rt_quant(y*out_s,pr,pc));} } else if dir==1{ out.reverse(); } out }\n");
    }
    if needs.mlp {
        src.push_str("fn rt_neural_mlp(seq: &[i64], r: usize, causal: bool, cyc: bool, pad: f64, hdim: usize, act: u8, in_s: f64, out_s: f64, w1: &[f64], b1: &[f64], w2: &[f64], wsk: &[f64], b2: f64, has_g: bool, wg1: &[f64], bg: f64, pr: Option<i64>, pc: Option<(i64,i64)>) -> Vec<i64> { let n=seq.len(); let idim=if causal{r+1}else{2*r+1}; let inv=if in_s.abs()>1e-12{1.0/in_s}else{1.0}; let mut out=Vec::with_capacity(n); let mut f=vec![0.0f64;idim]; let mut h=vec![0.0f64;hdim]; for i in 0..n{ for o in 0..idim{ let pos=(i as isize)+(o as isize)-(r as isize); f[o]=if pos>=0 && (pos as usize)<n{(seq[pos as usize] as f64)*inv}else if cyc && n>0{let cp=rt_rem_e(pos as i64,n as i64) as usize;(seq[cp] as f64)*inv}else{pad*inv}; } for j in 0..hdim{ let mut a=b1[j]; for d in 0..idim{a+=w1[j*idim+d]*f[d];} let v=rt_act(act,a); h[j]=if v.is_finite(){v.clamp(-1e12,1e12)}else{0.0}; } let mut y=b2; for j in 0..hdim{y+=w2[j]*h[j];} for d in 0..idim{y+=wsk[d]*f[d];} let em=if has_g{let mut g=bg;for j in 0..hdim{g+=wg1[j]*h[j];}g>0.0}else{true}; if em{out.push(rt_quant(y*out_s,pr,pc));} } out }\n");
    }

    let mut idx = 0usize;
    let mut entries: Vec<(Vec<u8>, usize)> = Vec::new();
    for (name, prog) in programs {
        src.push_str(&format!("fn exec_{}(x: &Input) -> Output {{\n    {}\n}}\n", idx, emit_exec_expr(prog)));
        entries.push((name.as_bytes().to_vec(), idx));
        idx += 1;
    }

    src.push_str("pub fn run(x: Input) -> Output {\n");
    src.push_str("    let cmd = x.argv.first().map(|s| s.as_bytes()).unwrap_or(&[]);\n");
    for (name_bytes, fn_idx) in &entries {
        src.push_str(&format!("    if cmd == {} {{ return exec_{}(&x); }}\n", fmt_u8_slice(name_bytes), fn_idx));
    }
    src.push_str("    Output { exit_code: 0, stdout: Vec::new(), stderr: Vec::new(), files: x.files }\n");
    src.push_str("}\n");
    src
}

// ============================================================================
// Executable Neural Circuit Trainers (BPTT, Backprop, Closed-Form Readout, Snapping)
// ============================================================================

fn solve_linear_system(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    if n == 0 || a.len() != n {
        return None;
    }
    for col in 0..n {
        let mut pivot = col;
        let mut max_v = a[col][col].abs();
        for r in (col + 1)..n {
            let v = a[r][col].abs();
            if v > max_v {
                max_v = v;
                pivot = r;
            }
        }
        if max_v < 1e-12 || !max_v.is_finite() {
            return None;
        }
        if pivot != col {
            a.swap(col, pivot);
            b.swap(col, pivot);
        }
        let diag = a[col][col];
        for c in col..n {
            a[col][c] /= diag;
        }
        b[col] /= diag;
        for r in 0..n {
            if r == col {
                continue;
            }
            let f = a[r][col];
            if f.abs() < 1e-15 {
                continue;
            }
            for c in col..n {
                a[r][c] -= f * a[col][c];
            }
            b[r] -= f * b[col];
        }
    }
    for &v in &b {
        if !v.is_finite() {
            return None;
        }
    }
    Some(b)
}

fn choose_neural_scale(vals: &[&[i64]]) -> f64 {
    let mut mx = 0i64;
    for s in vals {
        for &v in *s {
            let a = v.saturating_abs();
            if a > mx {
                mx = a;
            }
        }
    }
    if mx <= 32 {
        1.0
    } else if mx <= 128 {
        16.0
    } else if mx <= 512 {
        64.0
    } else if mx <= 4096 {
        256.0
    } else {
        let mut p = 1.0f64;
        while p * 16.0 < mx as f64 && p < 1e9 {
            p *= 4.0;
        }
        p
    }
}

fn rnn_expected_out_len(n: usize, stride: usize, flush_partial: bool, final_only: bool) -> usize {
    if final_only {
        1
    } else {
        let st = stride.max(1);
        if st == 1 {
            n
        } else if flush_partial {
            (n + st - 1) / st
        } else {
            n / st
        }
    }
}

fn eval_rnn_mse_and_exact(net: &NeuralRnnCircuit, pairs: &[(Vec<i64>, Vec<i64>)]) -> (f64, usize, usize) {
    let mut mse = 0.0f64;
    let mut tot_steps = 0usize;
    let mut exact_items = 0usize;
    let mut tot_items = 0usize;
    let hdim = net.hidden_dim;
    let lags = net.input_lags.min(3);
    let in_dim = 1 + lags;
    let inv_in = if net.input_scale.abs() > 1e-12 { 1.0 / net.input_scale } else { 1.0 };
    let inv_out = if net.output_scale.abs() > 1e-12 { 1.0 / net.output_scale } else { 1.0 };

    for (xs, ys) in pairs {
        let n = xs.len();
        let exp_len = rnn_expected_out_len(n, net.emit_stride, net.flush_partial, net.emit_final_only);
        if ys.len() != exp_len {
            return (1e9, 0, exp_len.max(1));
        }
        let mut h = net.h0.clone();
        let mut last_y = 0.0f64;
        let mut emit_k = 0usize;
        for si in 0..n {
            let xv = rnn_step_input_vec(xs, net.dir, si, lags, net.cyclic_pad, inv_in);
            let mut nh = vec![0.0f64; hdim];
            for j in 0..hdim {
                let mut acc = net.b_h[j];
                for k in 0..hdim { acc += net.w_hh[j * hdim + k] * h[k]; }
                for d in 0..in_dim { acc += net.w_hx[j * in_dim + d] * xv[d]; }
                nh[j] = net.act.apply(acc).clamp(-1e9, 1e9);
            }
            h = nh;
            let mut y = net.b_y;
            for j in 0..hdim { y += net.w_yh[j] * h[j]; }
            for d in 0..in_dim { y += net.w_yx[d] * xv[d]; }
            last_y = y;
            if rnn_emits_at(si, n, net.emit_stride, net.flush_partial, net.emit_final_only) {
                let idx_out = match net.dir {
                    ScanDir::L2R | ScanDir::R2LRevOrder => emit_k,
                    ScanDir::R2LKeepOrder => exp_len - 1 - emit_k,
                };
                emit_k += 1;
                let target = ys[idx_out];
                let q = post_quantize_neural(y * net.output_scale, net.post_rem, net.post_clamp);
                if q == target {
                    exact_items += 1;
                }
                let err = y - (target as f64) * inv_out;
                mse += err * err;
                tot_steps += 1;
                tot_items += 1;
            }
        }
        if net.emit_final_only {
            let y_fin = if n > 0 {
                last_y
            } else {
                let mut y = net.b_y;
                for j in 0..hdim { y += net.w_yh[j] * h[j]; }
                y
            };
            let target = ys[0];
            let q = post_quantize_neural(y_fin * net.output_scale, net.post_rem, net.post_clamp);
            if q == target {
                exact_items += 1;
            }
            let err = y_fin - (target as f64) * inv_out;
            mse += err * err;
            tot_steps += 1;
            tot_items += 1;
        }
    }
    let avg_mse = if tot_steps > 0 { mse / (tot_steps as f64) } else { 0.0 };
    if !avg_mse.is_finite() {
        (1e9, exact_items, tot_items)
    } else {
        (avg_mse, exact_items, tot_items)
    }
}

fn solve_rnn_readout(net: &mut NeuralRnnCircuit, pairs: &[(Vec<i64>, Vec<i64>)]) {
    let hdim = net.hidden_dim;
    let lags = net.input_lags.min(3);
    let in_dim = 1 + lags;
    let p = hdim + in_dim + 1;
    let inv_in = if net.input_scale.abs() > 1e-12 { 1.0 / net.input_scale } else { 1.0 };
    let inv_out = if net.output_scale.abs() > 1e-12 { 1.0 / net.output_scale } else { 1.0 };

    let mut ata = vec![vec![0.0f64; p]; p];
    let mut aty = vec![0.0f64; p];
    let mut feat = vec![0.0f64; p];

    for (xs, ys) in pairs {
        let n = xs.len();
        let exp_len = rnn_expected_out_len(n, net.emit_stride, net.flush_partial, net.emit_final_only);
        if ys.len() != exp_len {
            continue;
        }
        let mut h = net.h0.clone();
        let mut emit_k = 0usize;
        for si in 0..n {
            let xv = rnn_step_input_vec(xs, net.dir, si, lags, net.cyclic_pad, inv_in);
            let mut nh = vec![0.0f64; hdim];
            for j in 0..hdim {
                let mut acc = net.b_h[j];
                for k in 0..hdim { acc += net.w_hh[j * hdim + k] * h[k]; }
                for d in 0..in_dim { acc += net.w_hx[j * in_dim + d] * xv[d]; }
                nh[j] = net.act.apply(acc).clamp(-1e9, 1e9);
            }
            h = nh;
            let emit_now = if net.emit_final_only {
                si + 1 == n
            } else {
                rnn_emits_at(si, n, net.emit_stride, net.flush_partial, false)
            };
            if emit_now {
                let y_t = if net.emit_final_only {
                    (ys[0] as f64) * inv_out
                } else {
                    let idx_out = match net.dir {
                        ScanDir::L2R | ScanDir::R2LRevOrder => emit_k,
                        ScanDir::R2LKeepOrder => exp_len - 1 - emit_k,
                    };
                    emit_k += 1;
                    (ys[idx_out] as f64) * inv_out
                };
                for j in 0..hdim { feat[j] = h[j]; }
                for d in 0..in_dim { feat[hdim + d] = xv[d]; }
                feat[hdim + in_dim] = 1.0;
                for r in 0..p {
                    aty[r] += feat[r] * y_t;
                    for c in 0..p {
                        ata[r][c] += feat[r] * feat[c];
                    }
                }
            }
        }
    }
    for i in 0..p {
        ata[i][i] += 1e-6;
    }
    if let Some(w) = solve_linear_system(ata, aty) {
        for j in 0..hdim { net.w_yh[j] = w[j]; }
        for d in 0..in_dim { net.w_yx[d] = w[hdim + d]; }
        net.b_y = w[hdim + in_dim];
    }
}

fn snap_rnn_weights(net: &mut NeuralRnnCircuit, pairs: &[(Vec<i64>, Vec<i64>)]) {
    let (mut best_mse, mut best_ex, tot) = eval_rnn_mse_and_exact(net, pairs);
    if tot == 0 {
        return;
    }

    // Helper closure-style index access across all mutable parameters.
    let hdim = net.hidden_dim;
    let in_dim = 1 + net.input_lags.min(3);
    let n_rec = hdim + hdim * hdim + hdim * in_dim + hdim;
    let n_all = n_rec + hdim + in_dim + 1;

    let get_p = |n: &NeuralRnnCircuit, idx: usize| -> f64 {
        let mut k = idx;
        if k < n.h0.len() { return n.h0[k]; }
        k -= n.h0.len();
        if k < n.w_hh.len() { return n.w_hh[k]; }
        k -= n.w_hh.len();
        if k < n.w_hx.len() { return n.w_hx[k]; }
        k -= n.w_hx.len();
        if k < n.b_h.len() { return n.b_h[k]; }
        k -= n.b_h.len();
        if k < n.w_yh.len() { return n.w_yh[k]; }
        k -= n.w_yh.len();
        if k < n.w_yx.len() { return n.w_yx[k]; }
        n.b_y
    };
    let set_p = |n: &mut NeuralRnnCircuit, idx: usize, val: f64| {
        let mut k = idx;
        if k < n.h0.len() { n.h0[k] = val; return; }
        k -= n.h0.len();
        if k < n.w_hh.len() { n.w_hh[k] = val; return; }
        k -= n.w_hh.len();
        if k < n.w_hx.len() { n.w_hx[k] = val; return; }
        k -= n.w_hx.len();
        if k < n.b_h.len() { n.b_h[k] = val; return; }
        k -= n.b_h.len();
        if k < n.w_yh.len() { n.w_yh[k] = val; return; }
        k -= n.w_yh.len();
        if k < n.w_yx.len() { n.w_yx[k] = val; return; }
        n.b_y = val;
    };

    // Pass 1: prune near-zero weights and try zeroing h0 cleanly (quantization-aware: keep exactness!).
    for idx in 0..n_all {
        let cur = get_p(net, idx);
        let thresh = if idx < hdim { 0.5 } else { 0.18 };
        if cur.abs() > 0.0 && cur.abs() < thresh {
            let saved = net.clone();
            set_p(net, idx, 0.0);
            if idx < n_rec {
                solve_rnn_readout(net, pairs);
            }
            let (m, ex, _) = eval_rnn_mse_and_exact(net, pairs);
            if ex >= best_ex && (m <= best_mse * 1.2 + 1e-4 || (ex == tot && m < 0.08)) {
                best_mse = m;
                best_ex = ex;
            } else {
                *net = saved;
            }
        }
    }

    // Pass 2: rational snapping for recurrent weights (with readout re-solve), then readout weights.
    // Try exact 0.0 first, then clean integers/halves/quarters, preferring simpler exact weights.
    let denoms = [1.0f64, 2.0, 4.0, 8.0, 10.0];
    for pass in 0..2 {
        let range = if pass == 0 { 0..n_rec } else { n_rec..n_all };
        for idx in range {
            let cur = get_p(net, idx);
            if cur.abs() < 1e-9 {
                continue;
            }
            // First try exact 0.0 if exactness is preserved!
            if cur.abs() < 0.35 {
                let saved = net.clone();
                set_p(net, idx, 0.0);
                if pass == 0 { solve_rnn_readout(net, pairs); }
                let (m, ex, _) = eval_rnn_mse_and_exact(net, pairs);
                if ex > best_ex || (ex == best_ex && ((ex == tot && m < 0.08) || m <= best_mse * 1.15 + 1e-5)) {
                    best_mse = m;
                    best_ex = ex;
                    continue;
                } else {
                    *net = saved;
                }
            }
            for &den in &denoms {
                let snapped = (cur * den).round() / den;
                if (snapped - cur).abs() > 0.25 / den + 0.12 {
                    continue;
                }
                let saved = net.clone();
                set_p(net, idx, snapped);
                if pass == 0 {
                    solve_rnn_readout(net, pairs);
                }
                let (m, ex, _) = eval_rnn_mse_and_exact(net, pairs);
                let ok = (ex > best_ex)
                    || (ex == best_ex && ((ex == tot && m < 0.08) || m <= best_mse * 1.15 + 1e-5));
                if ok {
                    best_mse = m;
                    best_ex = ex;
                    break;
                } else {
                    *net = saved;
                }
            }
        }
    }

    // Pass 3: try simultaneous clean rational snap (Z, Z/2, Z/4) across all recurrent weights + readout re-solve!
    for &den in &[1.0f64, 2.0, 4.0] {
        let mut cand = net.clone();
        for v in &mut cand.h0 { *v = (*v * den).round() / den; if v.abs() < 0.26 { *v = 0.0; } }
        for v in &mut cand.w_hh { *v = (*v * den).round() / den; }
        for v in &mut cand.w_hx { *v = (*v * den).round() / den; }
        for v in &mut cand.b_h { *v = (*v * den).round() / den; }
        solve_rnn_readout(&mut cand, pairs);
        // Also try snapping the re-solved readout weights!
        let mut cand_r = cand.clone();
        for v in &mut cand_r.w_yh { *v = (*v * den).round() / den; }
        for v in &mut cand_r.w_yx { *v = (*v * den).round() / den; }
        cand_r.b_y = (cand_r.b_y * den).round() / den;

        for trial in [cand_r, cand] {
            let (m, ex, _) = eval_rnn_mse_and_exact(&trial, pairs);
            if ex > best_ex || (ex == best_ex && ((ex == tot && m < 0.12) || m <= best_mse * 1.1 + 1e-5)) {
                *net = trial;
                best_mse = m;
                best_ex = ex;
                break;
            }
        }
    }
}

fn train_neural_rnn(
    pairs: &[(Vec<i64>, Vec<i64>)],
    dir: ScanDir,
    hidden_dim: usize,
    act: Activation,
    input_lags: usize,
    cyclic_pad: bool,
    emit_stride: usize,
    flush_partial: bool,
    emit_final_only: bool,
    post_rem: Option<i64>,
    post_clamp: Option<(i64, i64)>,
    restarts: usize,
    epochs: usize,
    rng: &mut Rng,
) -> Option<NeuralRnnCircuit> {
    if FREEZE_NEURAL || pairs.is_empty() {
        return None;
    }
    let lags = input_lags.min(3);
    let st_eff = emit_stride.max(1);
    for (x, y) in pairs {
        if y.len() != rnn_expected_out_len(x.len(), st_eff, flush_partial, emit_final_only) {
            return None;
        }
    }
    let in_slices: Vec<&[i64]> = pairs.iter().map(|(x, _)| x.as_slice()).collect();
    let out_slices: Vec<&[i64]> = pairs.iter().map(|(_, y)| y.as_slice()).collect();
    let input_scale = choose_neural_scale(&in_slices);
    let output_scale = choose_neural_scale(&out_slices);
    let inv_in = 1.0 / input_scale;
    let inv_out = 1.0 / output_scale;
    let hdim = hidden_dim;
    let in_dim = 1 + lags;

    let total_steps: usize = pairs.iter().map(|(_, y)| y.len()).sum();
    if total_steps == 0 {
        return None;
    }
    let n_params = hdim + hdim * hdim + hdim * in_dim + hdim + hdim + in_dim + 1;

    let mut best_net: Option<NeuralRnnCircuit> = None;
    let mut best_mse = f64::INFINITY;
    let mut best_ex = 0usize;
    let tot_targets = total_steps;

    for restart in 0..restarts {
        let mut p = vec![0.0f64; n_params];
        // Parameter layout: [h0(H), w_hh(H*H), w_hx(H*I), b_h(H), w_yh(H), w_yx(I), b_y(1)]
        let off_whh = hdim;
        let off_whx = off_whh + hdim * hdim;
        let off_bh = off_whx + hdim * in_dim;
        let off_wyh = off_bh + hdim;
        let off_wyx = off_wyh + hdim;
        let off_by = off_wyx + in_dim;

        for j in 0..hdim {
            p[j] = 0.0; // start hidden state at 0
            for k in 0..hdim {
                let v = if j == k {
                    match restart % 3 {
                        0 => 0.5 + 0.2 * rng.next_f64_signed(),
                        1 => 0.9 + 0.1 * rng.next_f64_signed(),
                        _ => 0.35 * rng.next_f64_signed(),
                    }
                } else {
                    0.25 * rng.next_f64_signed()
                };
                p[off_whh + j * hdim + k] = v;
            }
            for d in 0..in_dim {
                p[off_whx + j * in_dim + d] = if d == 0 {
                    (if j % 2 == 0 { 0.8 } else { -0.8 }) + 0.3 * rng.next_f64_signed()
                } else {
                    0.3 * rng.next_f64_signed()
                };
            }
            p[off_bh + j] = 0.5 * rng.next_f64_signed();
            p[off_wyh + j] = 0.5 * rng.next_f64_signed();
        }
        for d in 0..in_dim {
            p[off_wyx + d] = 0.2 * rng.next_f64_signed();
        }
        p[off_by] = 0.0;

        let mut m1 = vec![0.0f64; n_params];
        let mut m2 = vec![0.0f64; n_params];
        let mut grad = vec![0.0f64; n_params];

        let mut step_t = 0u32;
        for ep in 0..epochs {
            for g in &mut grad { *g = 0.0; }
            let leaky_relu = act == Activation::Relu && ep * 2 < epochs;
            let mut ep_mse = 0.0f64;

            for (xs, ys) in pairs {
                let n = xs.len();
                if n == 0 { continue; }
                let mut h_hist = Vec::with_capacity(n + 1);
                let mut pre_hist = Vec::with_capacity(n);
                let mut x_hist = Vec::with_capacity(n);
                let mut y_hist = Vec::with_capacity(n);
                let mut out_idx_hist: Vec<Option<usize>> = Vec::with_capacity(n);

                let mut h = p[0..hdim].to_vec();
                h_hist.push(h.clone());
                let exp_len = ys.len();
                let mut emit_k = 0usize;

                for si in 0..n {
                    let xv = rnn_step_input_vec(xs, dir, si, lags, cyclic_pad, inv_in);
                    x_hist.push(xv);

                    let mut pre = vec![0.0f64; hdim];
                    let mut nh = vec![0.0f64; hdim];
                    for j in 0..hdim {
                        let mut acc = p[off_bh + j];
                        for k in 0..hdim { acc += p[off_whh + j * hdim + k] * h[k]; }
                        for d in 0..in_dim { acc += p[off_whx + j * in_dim + d] * xv[d]; }
                        pre[j] = acc.clamp(-1e6, 1e6);
                        nh[j] = act.apply(pre[j]).clamp(-1e6, 1e6);
                    }
                    pre_hist.push(pre);
                    h = nh;
                    h_hist.push(h.clone());

                    let mut y = p[off_by];
                    for j in 0..hdim { y += p[off_wyh + j] * h[j]; }
                    for d in 0..in_dim { y += p[off_wyx + d] * xv[d]; }
                    y_hist.push(y);

                    let emit_now = if emit_final_only {
                        si + 1 == n
                    } else {
                        rnn_emits_at(si, n, st_eff, flush_partial, false)
                    };
                    if emit_now {
                        let oidx = if emit_final_only {
                            0
                        } else {
                            let idx_o = match dir {
                                ScanDir::L2R | ScanDir::R2LRevOrder => emit_k,
                                ScanDir::R2LKeepOrder => exp_len - 1 - emit_k,
                            };
                            emit_k += 1;
                            idx_o
                        };
                        out_idx_hist.push(Some(oidx));
                    } else {
                        out_idx_hist.push(None);
                    }
                }

                let mut dh_next = vec![0.0f64; hdim];
                let scale_step = 2.0 / (total_steps as f64);

                for si in (0..n).rev() {
                    let has_loss = out_idx_hist[si].is_some();
                    let dy = if let Some(oidx) = out_idx_hist[si] {
                        let target = (ys[oidx] as f64) * inv_out;
                        let err = y_hist[si] - target;
                        ep_mse += err * err;
                        let clipped_err = if err.abs() > 4.0 {
                            4.0 * err.signum()
                        } else {
                            err
                        };
                        clipped_err * scale_step
                    } else {
                        0.0
                    };

                    let h_cur = &h_hist[si + 1];
                    let h_prev = &h_hist[si];
                    let xv = x_hist[si];
                    let pre = &pre_hist[si];

                    if has_loss {
                        grad[off_by] += dy;
                        for j in 0..hdim { grad[off_wyh + j] += dy * h_cur[j]; }
                        for d in 0..in_dim { grad[off_wyx + d] += dy * xv[d]; }
                    }

                    let mut dpre = vec![0.0f64; hdim];
                    for j in 0..hdim {
                        let dh = dh_next[j] + if has_loss { dy * p[off_wyh + j] } else { 0.0 };
                        let deriv = if leaky_relu {
                            if pre[j] > 0.0 { 1.0 } else { 0.02 }
                        } else {
                            act.deriv_from_pre(pre[j], h_cur[j])
                        };
                        dpre[j] = (dh * deriv).clamp(-50.0, 50.0);
                        grad[off_bh + j] += dpre[j];
                        for k in 0..hdim {
                            grad[off_whh + j * hdim + k] += dpre[j] * h_prev[k];
                        }
                        for d in 0..in_dim {
                            grad[off_whx + j * in_dim + d] += dpre[j] * xv[d];
                        }
                    }

                    for k in 0..hdim {
                        let mut acc = 0.0f64;
                        for j in 0..hdim {
                            acc += dpre[j] * p[off_whh + j * hdim + k];
                        }
                        dh_next[k] = acc.clamp(-50.0, 50.0);
                    }
                }
                // Hold h0 fixed at 0 on even restarts (zero-init RNNs); allow free h0 on odd restarts.
                if restart % 2 != 0 {
                    for j in 0..hdim {
                        grad[j] += dh_next[j] * 0.2;
                    }
                }
            }

            // Light L1 sparsity in early phase only (0 in final 40% so weights converge without shrinkage bias).
            let mut gnorm2 = 0.0f64;
            let in_finetune = ep * 10 >= epochs * 6;
            for idx in 0..n_params {
                if !in_finetune {
                    let l1 = if idx < hdim { 2e-3 } else { 5e-5 };
                    if p[idx] > 0.0 { grad[idx] += l1; } else if p[idx] < 0.0 { grad[idx] -= l1; }
                }
                gnorm2 += grad[idx] * grad[idx];
            }
            let gnorm = gnorm2.sqrt();
            if gnorm > 5.0 {
                let sc = 5.0 / gnorm;
                for g in &mut grad { *g *= sc; }
            }

            step_t += 1;
            let lr_base = 0.06f64;
            let progress = (ep as f64) / (epochs.max(1) as f64);
            let lr = if in_finetune {
                0.015 * (1.0 - 0.85 * ((progress - 0.6) / 0.4).clamp(0.0, 1.0))
            } else {
                lr_base * (1.0 - 0.75 * (progress / 0.6).clamp(0.0, 1.0))
            };
            let b1 = 0.9f64;
            let b2 = 0.999f64;
            let c1 = 1.0 - b1.powi(step_t as i32);
            let c2 = 1.0 - b2.powi(step_t as i32);

            for idx in 0..n_params {
                m1[idx] = b1 * m1[idx] + (1.0 - b1) * grad[idx];
                m2[idx] = b2 * m2[idx] + (1.0 - b2) * grad[idx] * grad[idx];
                let mh = m1[idx] / c1;
                let vh = m2[idx] / c2;
                let delta = lr * mh / (vh.sqrt() + 1e-8);
                if delta.is_finite() {
                    p[idx] = (p[idx] - delta).clamp(-20.0, 20.0);
                }
            }

            // Periodic closed-form readout refresh & early exact-fit check.
            if (ep + 1) % 50 == 0 || ep + 1 == epochs || ep_mse / (total_steps as f64) < 1e-4 {
                let mut cand = NeuralRnnCircuit {
                    dir,
                    hidden_dim: hdim,
                    act,
                    input_lags: lags,
                    cyclic_pad,
                    emit_stride: st_eff,
                    flush_partial,
                    input_scale,
                    output_scale,
                    h0: p[0..hdim].to_vec(),
                    w_hh: p[off_whh..off_whx].to_vec(),
                    w_hx: p[off_whx..off_bh].to_vec(),
                    b_h: p[off_bh..off_wyh].to_vec(),
                    w_yh: p[off_wyh..off_wyx].to_vec(),
                    w_yx: p[off_wyx..off_by].to_vec(),
                    b_y: p[off_by],
                    has_emit_gate: false,
                    w_gh: Vec::new(),
                    w_gx: Vec::new(),
                    b_g: 0.0,
                    emit_final_only,
                    post_rem,
                    post_clamp,
                };
                solve_rnn_readout(&mut cand, pairs);
                for j in 0..hdim { p[off_wyh + j] = cand.w_yh[j]; m1[off_wyh + j] = 0.0; }
                for d in 0..in_dim { p[off_wyx + d] = cand.w_yx[d]; m1[off_wyx + d] = 0.0; }
                p[off_by] = cand.b_y; m1[off_by] = 0.0;

                let (mse, ex, _) = eval_rnn_mse_and_exact(&cand, pairs);
                if ex > best_ex || (ex == best_ex && mse < best_mse) {
                    best_ex = ex;
                    best_mse = mse;
                    best_net = Some(cand);
                }
                if best_ex == tot_targets && best_mse < 1e-5 {
                    break;
                }
            }
        }
        if best_ex == tot_targets && best_mse < 1e-5 {
            break;
        }
    }

    if let Some(mut net) = best_net {
        // Canonicalize positively-homogeneous ReLU/Linear hidden unit scales before rational snapping!
        if matches!(net.act, Activation::Relu | Activation::Linear) {
            let hd = net.hidden_dim;
            let id = 1 + net.input_lags.min(3);
            for j in 0..hd {
                let s = net.w_hx[j * id].abs();
                if s > 0.05 && s.is_finite() {
                    net.h0[j] /= s;
                    net.b_h[j] /= s;
                    for d in 0..id { net.w_hx[j * id + d] /= s; }
                    for k in 0..hd { net.w_hh[j * hd + k] /= s; }
                    for k in 0..hd { net.w_hh[k * hd + j] *= s; }
                    net.w_yh[j] *= s;
                }
            }
        }
        snap_rnn_weights(&mut net, pairs);
        snap_rnn_weights(&mut net, pairs);
        Some(net)
    } else {
        None
    }
}

fn align_subsequence_mask(inp: &[i64], out: &[i64]) -> Option<Vec<f64>> {
    if out.len() > inp.len() {
        return None;
    }
    let mut mask = vec![0.0f64; inp.len()];
    let mut j = 0usize;
    for (i, &v) in inp.iter().enumerate() {
        if j < out.len() && v == out[j] {
            mask[i] = 1.0;
            j += 1;
        }
    }
    if j == out.len() {
        Some(mask)
    } else {
        None
    }
}

fn train_neural_rnn_filter(
    pairs: &[(Vec<i64>, Vec<i64>)],
    dir: ScanDir,
    hidden_dim: usize,
    act: Activation,
    restarts: usize,
    epochs: usize,
    rng: &mut Rng,
) -> Option<NeuralRnnCircuit> {
    if FREEZE_NEURAL || pairs.is_empty() {
        return None;
    }
    let mut masks = Vec::with_capacity(pairs.len());
    for (xs, ys) in pairs {
        masks.push(align_subsequence_mask(xs, ys)?);
    }
    let in_slices: Vec<&[i64]> = pairs.iter().map(|(x, _)| x.as_slice()).collect();
    let input_scale = choose_neural_scale(&in_slices);
    let inv_in = 1.0 / input_scale;
    let hdim = hidden_dim;
    let in_dim = 2usize; // x_t and prev_x
    let total_steps: usize = pairs.iter().map(|(x, _)| x.len()).sum();
    if total_steps == 0 {
        return None;
    }

    // Layout: [w_hh(H*H), w_hx(H*I), b_h(H), w_gh(H), w_gx(I), b_g(1)]
    let off_whx = hdim * hdim;
    let off_bh = off_whx + hdim * in_dim;
    let off_wgh = off_bh + hdim;
    let off_wgx = off_wgh + hdim;
    let off_bg = off_wgx + in_dim;
    let n_params = off_bg + 1;

    let mut best_net: Option<NeuralRnnCircuit> = None;
    let mut best_exact = 0usize;

    for _ in 0..restarts {
        let mut p = vec![0.0f64; n_params];
        for i in 0..n_params {
            p[i] = 0.5 * rng.next_f64_signed();
        }
        let mut m1 = vec![0.0f64; n_params];
        let mut m2 = vec![0.0f64; n_params];
        let mut grad = vec![0.0f64; n_params];

        for ep in 0..epochs {
            for g in &mut grad { *g = 0.0; }
            for ((xs, _), mask) in pairs.iter().zip(masks.iter()) {
                let n = xs.len();
                if n == 0 { continue; }
                let mut h_hist = Vec::with_capacity(n + 1);
                let mut pre_hist = Vec::with_capacity(n);
                let mut x_hist = Vec::with_capacity(n);
                let mut g_prob = Vec::with_capacity(n);
                let mut h = vec![0.0f64; hdim];
                h_hist.push(h.clone());
                let mut prev_x = 0.0f64;

                for si in 0..n {
                    let idx_in = if dir == ScanDir::L2R { si } else { n - 1 - si };
                    let x0 = (xs[idx_in] as f64) * inv_in;
                    let xv = [x0, if si == 0 { 0.0 } else { prev_x }];
                    x_hist.push(xv);
                    let mut pre = vec![0.0f64; hdim];
                    let mut nh = vec![0.0f64; hdim];
                    for j in 0..hdim {
                        let mut acc = p[off_bh + j];
                        for k in 0..hdim { acc += p[j * hdim + k] * h[k]; }
                        for d in 0..in_dim { acc += p[off_whx + j * in_dim + d] * xv[d]; }
                        pre[j] = acc.clamp(-1e4, 1e4);
                        nh[j] = act.apply(pre[j]).clamp(-1e4, 1e4);
                    }
                    pre_hist.push(pre);
                    h = nh;
                    h_hist.push(h.clone());

                    let mut logit = p[off_bg];
                    for j in 0..hdim { logit += p[off_wgh + j] * h[j]; }
                    for d in 0..in_dim { logit += p[off_wgx + d] * xv[d]; }
                    let prob = 1.0 / (1.0 + (-logit.clamp(-30.0, 30.0)).exp());
                    g_prob.push(prob);
                    prev_x = x0;
                }

                let mut dh_next = vec![0.0f64; hdim];
                let inv_tot = 1.0 / (total_steps as f64);
                for si in (0..n).rev() {
                    let idx_in = if dir == ScanDir::L2R { si } else { n - 1 - si };
                    let t = mask[idx_in];
                    let dg = (g_prob[si] - t) * inv_tot;
                    let h_cur = &h_hist[si + 1];
                    let h_prev = &h_hist[si];
                    let xv = x_hist[si];
                    let pre = &pre_hist[si];

                    grad[off_bg] += dg;
                    for j in 0..hdim { grad[off_wgh + j] += dg * h_cur[j]; }
                    for d in 0..in_dim { grad[off_wgx + d] += dg * xv[d]; }

                    let mut dpre = vec![0.0f64; hdim];
                    for j in 0..hdim {
                        let dh = dh_next[j] + dg * p[off_wgh + j];
                        let deriv = if act == Activation::Relu && ep * 4 < epochs * 3 {
                            if pre[j] > 0.0 { 1.0 } else { 0.02 }
                        } else {
                            act.deriv_from_pre(pre[j], h_cur[j])
                        };
                        dpre[j] = (dh * deriv).clamp(-50.0, 50.0);
                        grad[off_bh + j] += dpre[j];
                        for k in 0..hdim { grad[j * hdim + k] += dpre[j] * h_prev[k]; }
                        for d in 0..in_dim { grad[off_whx + j * in_dim + d] += dpre[j] * xv[d]; }
                    }
                    for k in 0..hdim {
                        let mut acc = 0.0f64;
                        for j in 0..hdim { acc += dpre[j] * p[j * hdim + k]; }
                        dh_next[k] = acc.clamp(-50.0, 50.0);
                    }
                }
            }
            let lr = 0.08 * (1.0 - 0.7 * (ep as f64) / (epochs.max(1) as f64));
            let st = (ep + 1) as i32;
            let c1 = 1.0 - 0.9f64.powi(st);
            let c2 = 1.0 - 0.999f64.powi(st);
            for i in 0..n_params {
                m1[i] = 0.9 * m1[i] + 0.1 * grad[i];
                m2[i] = 0.999 * m2[i] + 0.001 * grad[i] * grad[i];
                let d = lr * (m1[i] / c1) / ((m2[i] / c2).sqrt() + 1e-8);
                if d.is_finite() {
                    p[i] = (p[i] - d).clamp(-20.0, 20.0);
                }
            }
        }

        let cand = NeuralRnnCircuit {
            dir,
            hidden_dim: hdim,
            act,
            input_lags: 1,
            cyclic_pad: false,
            emit_stride: 1,
            flush_partial: false,
            input_scale,
            output_scale: input_scale,
            h0: vec![0.0; hdim],
            w_hh: p[0..off_whx].to_vec(),
            w_hx: p[off_whx..off_bh].to_vec(),
            b_h: p[off_bh..off_wgh].to_vec(),
            w_yh: vec![0.0; hdim],
            w_yx: vec![1.0, 0.0], // identity passthrough of x_t
            b_y: 0.0,
            has_emit_gate: true,
            w_gh: p[off_wgh..off_wgx].to_vec(),
            w_gx: p[off_wgx..off_bg].to_vec(),
            b_g: p[off_bg],
            emit_final_only: false,
            post_rem: None,
            post_clamp: None,
        };
        let exact_seqs = pairs.iter().filter(|(x, y)| eval_neural_rnn(&cand, x) == *y).count();
        if exact_seqs > best_exact {
            best_exact = exact_seqs;
            best_net = Some(cand);
            if best_exact == pairs.len() {
                break;
            }
        }
    }
    if best_exact > 0 { best_net } else { None }
}

fn eval_mlp_mse_and_exact(net: &NeuralMlpCircuit, pairs: &[(Vec<i64>, Vec<i64>)]) -> (f64, usize, usize) {
    let r = net.radius;
    let in_dim = mlp_in_dim(r, net.causal_only);
    let hdim = net.hidden_dim;
    let inv_in = if net.input_scale.abs() > 1e-12 { 1.0 / net.input_scale } else { 1.0 };
    let inv_out = if net.output_scale.abs() > 1e-12 { 1.0 / net.output_scale } else { 1.0 };
    let mut mse = 0.0f64;
    let mut exact = 0usize;
    let mut tot = 0usize;
    let mut f = vec![0.0f64; in_dim];
    let mut h = vec![0.0f64; hdim];

    for (xs, ys) in pairs {
        if xs.len() != ys.len() {
            return (1e9, 0, xs.len().max(1));
        }
        let n = xs.len();
        for i in 0..n {
            mlp_window_feats(xs, i, r, net.causal_only, net.cyclic_pad, net.pad_val, inv_in, &mut f);
            for j in 0..hdim {
                let mut acc = net.b1[j];
                for d in 0..in_dim { acc += net.w1[j * in_dim + d] * f[d]; }
                h[j] = net.act.apply(acc).clamp(-1e9, 1e9);
            }
            let mut y = net.b2;
            for j in 0..hdim { y += net.w2[j] * h[j]; }
            for d in 0..in_dim { y += net.w_skip[d] * f[d]; }
            let q = post_quantize_neural(y * net.output_scale, net.post_rem, net.post_clamp);
            if q == ys[i] {
                exact += 1;
            }
            let err = y - (ys[i] as f64) * inv_out;
            mse += err * err;
            tot += 1;
        }
    }
    if tot == 0 { (0.0, 0, 0) } else { (mse / (tot as f64), exact, tot) }
}

fn solve_mlp_readout(net: &mut NeuralMlpCircuit, pairs: &[(Vec<i64>, Vec<i64>)]) {
    let r = net.radius;
    let in_dim = mlp_in_dim(r, net.causal_only);
    let hdim = net.hidden_dim;
    let p = hdim + in_dim + 1;
    let inv_in = if net.input_scale.abs() > 1e-12 { 1.0 / net.input_scale } else { 1.0 };
    let inv_out = if net.output_scale.abs() > 1e-12 { 1.0 / net.output_scale } else { 1.0 };
    let mut ata = vec![vec![0.0f64; p]; p];
    let mut aty = vec![0.0f64; p];
    let mut f = vec![0.0f64; in_dim];
    let mut row = vec![0.0f64; p];

    for (xs, ys) in pairs {
        if xs.len() != ys.len() { continue; }
        let n = xs.len();
        for i in 0..n {
            mlp_window_feats(xs, i, r, net.causal_only, net.cyclic_pad, net.pad_val, inv_in, &mut f);
            for j in 0..hdim {
                let mut acc = net.b1[j];
                for d in 0..in_dim { acc += net.w1[j * in_dim + d] * f[d]; }
                row[j] = net.act.apply(acc).clamp(-1e9, 1e9);
            }
            for d in 0..in_dim { row[hdim + d] = f[d]; }
            row[hdim + in_dim] = 1.0;
            let yt = (ys[i] as f64) * inv_out;
            for a in 0..p {
                aty[a] += row[a] * yt;
                for b in 0..p { ata[a][b] += row[a] * row[b]; }
            }
        }
    }
    for i in 0..p { ata[i][i] += 1e-6; }
    if let Some(w) = solve_linear_system(ata, aty) {
        for j in 0..hdim { net.w2[j] = w[j]; }
        for d in 0..in_dim { net.w_skip[d] = w[hdim + d]; }
        net.b2 = w[hdim + in_dim];
    }
}

fn train_neural_mlp(
    pairs: &[(Vec<i64>, Vec<i64>)],
    radius: usize,
    causal_only: bool,
    cyclic_pad: bool,
    hidden_dim: usize,
    act: Activation,
    post_rem: Option<i64>,
    post_clamp: Option<(i64, i64)>,
    restarts: usize,
    epochs: usize,
    rng: &mut Rng,
) -> Option<NeuralMlpCircuit> {
    if FREEZE_NEURAL || pairs.is_empty() {
        return None;
    }
    for (x, y) in pairs {
        if x.len() != y.len() {
            return None;
        }
    }
    let in_slices: Vec<&[i64]> = pairs.iter().map(|(x, _)| x.as_slice()).collect();
    let out_slices: Vec<&[i64]> = pairs.iter().map(|(_, y)| y.as_slice()).collect();
    let input_scale = choose_neural_scale(&in_slices);
    let output_scale = choose_neural_scale(&out_slices);
    let inv_in = 1.0 / input_scale;
    let inv_out = 1.0 / output_scale;
    let in_dim = mlp_in_dim(radius, causal_only);
    let hdim = hidden_dim;

    // Precompute sample windows.
    let mut xs_flat: Vec<Vec<f64>> = Vec::new();
    let mut ys_flat: Vec<f64> = Vec::new();
    for (xs, ys) in pairs {
        let n = xs.len();
        for i in 0..n {
            let mut row = vec![0.0f64; in_dim];
            mlp_window_feats(xs, i, radius, causal_only, cyclic_pad, 0.0, inv_in, &mut row);
            xs_flat.push(row);
            ys_flat.push((ys[i] as f64) * inv_out);
        }
    }
    if xs_flat.is_empty() {
        return None;
    }
    let nsamp = xs_flat.len();
    let off_b1 = hdim * in_dim;
    let off_w2 = off_b1 + hdim;
    let off_wsk = off_w2 + hdim;
    let off_b2 = off_wsk + in_dim;
    let n_params = off_b2 + 1;

    let mut best_net: Option<NeuralMlpCircuit> = None;
    let mut best_ex = 0usize;
    let mut best_mse = f64::INFINITY;

    for _ in 0..restarts {
        let mut p = vec![0.0f64; n_params];
        for i in 0..n_params { p[i] = 0.8 * rng.next_f64_signed(); }
        let mut m1 = vec![0.0f64; n_params];
        let mut m2 = vec![0.0f64; n_params];
        let mut grad = vec![0.0f64; n_params];
        let mut pre = vec![0.0f64; hdim];
        let mut h = vec![0.0f64; hdim];

        for ep in 0..epochs {
            for g in &mut grad { *g = 0.0; }
            let leaky = act == Activation::Relu && ep * 4 < epochs * 3;
            let sc = 2.0 / (nsamp as f64);

            for s in 0..nsamp {
                let f = &xs_flat[s];
                for j in 0..hdim {
                    let mut a = p[off_b1 + j];
                    for d in 0..in_dim { a += p[j * in_dim + d] * f[d]; }
                    pre[j] = a;
                    h[j] = act.apply(a);
                }
                let mut y = p[off_b2];
                for j in 0..hdim { y += p[off_w2 + j] * h[j]; }
                for d in 0..in_dim { y += p[off_wsk + d] * f[d]; }
                let err = (y - ys_flat[s]).clamp(-4.0, 4.0);
                let dy = err * sc;
                grad[off_b2] += dy;
                for d in 0..in_dim { grad[off_wsk + d] += dy * f[d]; }
                for j in 0..hdim {
                    grad[off_w2 + j] += dy * h[j];
                    let deriv = if leaky { if pre[j] > 0.0 { 1.0 } else { 0.02 } } else { act.deriv_from_pre(pre[j], h[j]) };
                    let dp = dy * p[off_w2 + j] * deriv;
                    grad[off_b1 + j] += dp;
                    for d in 0..in_dim { grad[j * in_dim + d] += dp * f[d]; }
                }
            }
            for i in 0..n_params {
                if p[i] > 0.0 { grad[i] += 1e-4; } else if p[i] < 0.0 { grad[i] -= 1e-4; }
            }
            let lr = 0.08 * (1.0 - 0.8 * (ep as f64) / (epochs.max(1) as f64));
            let st = (ep + 1) as i32;
            let c1 = 1.0 - 0.9f64.powi(st);
            let c2 = 1.0 - 0.999f64.powi(st);
            for i in 0..n_params {
                m1[i] = 0.9 * m1[i] + 0.1 * grad[i];
                m2[i] = 0.999 * m2[i] + 0.001 * grad[i] * grad[i];
                let d = lr * (m1[i] / c1) / ((m2[i] / c2).sqrt() + 1e-8);
                if d.is_finite() { p[i] = (p[i] - d).clamp(-25.0, 25.0); }
            }

            if (ep + 1) % 60 == 0 || ep + 1 == epochs {
                let mut cand = NeuralMlpCircuit {
                    radius,
                    causal_only,
                    cyclic_pad,
                    pad_val: 0.0,
                    hidden_dim: hdim,
                    act,
                    input_scale,
                    output_scale,
                    w1: p[0..off_b1].to_vec(),
                    b1: p[off_b1..off_w2].to_vec(),
                    w2: p[off_w2..off_wsk].to_vec(),
                    w_skip: p[off_wsk..off_b2].to_vec(),
                    b2: p[off_b2],
                    has_emit_gate: false,
                    w_g1: Vec::new(),
                    b_g: 0.0,
                    post_rem,
                    post_clamp,
                };
                solve_mlp_readout(&mut cand, pairs);
                for j in 0..hdim { p[off_w2 + j] = cand.w2[j]; }
                for d in 0..in_dim { p[off_wsk + d] = cand.w_skip[d]; }
                p[off_b2] = cand.b2;

                let (mse, ex, _) = eval_mlp_mse_and_exact(&cand, pairs);
                if ex > best_ex || (ex == best_ex && mse < best_mse) {
                    best_ex = ex;
                    best_mse = mse;
                    best_net = Some(cand);
                }
                if best_ex == nsamp && best_mse < 1e-4 {
                    break;
                }
            }
        }
        if best_ex == nsamp && best_mse < 1e-4 {
            break;
        }
    }

    if let Some(mut net) = best_net {
        // Snap MLP weights cleanly to rationals when exactness is preserved.
        let (mut bm, mut be, tot) = eval_mlp_mse_and_exact(&net, pairs);
        let denoms = [1.0f64, 2.0, 4.0, 8.0];
        for idx in 0..net.w1.len() {
            let cur = net.w1[idx];
            for &den in &denoms {
                let sn = (cur * den).round() / den;
                if (sn - cur).abs() > 0.25 / den + 0.08 { continue; }
                let saved = net.clone();
                net.w1[idx] = sn;
                solve_mlp_readout(&mut net, pairs);
                let (m, ex, _) = eval_mlp_mse_and_exact(&net, pairs);
                if ex >= be && (m <= bm * 1.1 + 1e-5 || (ex == tot && m < 1e-3)) {
                    bm = m; be = ex; break;
                } else {
                    net = saved;
                }
            }
        }
        for idx in 0..net.b1.len() {
            let cur = net.b1[idx];
            for &den in &denoms {
                let sn = (cur * den).round() / den;
                if (sn - cur).abs() > 0.25 / den + 0.08 { continue; }
                let saved = net.clone();
                net.b1[idx] = sn;
                solve_mlp_readout(&mut net, pairs);
                let (m, ex, _) = eval_mlp_mse_and_exact(&net, pairs);
                if ex >= be && (m <= bm * 1.1 + 1e-5 || (ex == tot && m < 1e-3)) {
                    bm = m; be = ex; break;
                } else {
                    net = saved;
                }
            }
        }
        Some(net)
    } else {
        None
    }
}

// ============================================================================
// Causal Signature and Transferable Memory (NeuralGuide + Multi-Hole Abstractions)
// ============================================================================

struct CausalSig {
    probed: bool,
    extra_args_unused: Option<bool>,
    extra_files_unused: Option<bool>,
    locality_radius: i32,     // -1 unknown, 0 pointwise, 1..2 local, >=3 global
    dir_l2r: bool,
    dir_r2l: bool,
    state_persistence: bool,
    length_sensitive: bool,
    var_length_on_val: bool,
    nonlinearity: f64,        // 0.0 linear/unknown, >0 nonlinear
}

impl Clone for CausalSig {
    fn clone(&self) -> Self {
        Self {
            probed: self.probed,
            extra_args_unused: self.extra_args_unused,
            extra_files_unused: self.extra_files_unused,
            locality_radius: self.locality_radius,
            dir_l2r: self.dir_l2r,
            dir_r2l: self.dir_r2l,
            state_persistence: self.state_persistence,
            length_sensitive: self.length_sensitive,
            var_length_on_val: self.var_length_on_val,
            nonlinearity: self.nonlinearity,
        }
    }
}

impl CausalSig {
    fn new() -> Self {
        Self {
            probed: false,
            extra_args_unused: None,
            extra_files_unused: None,
            locality_radius: -1,
            dir_l2r: false,
            dir_r2l: false,
            state_persistence: false,
            length_sensitive: false,
            var_length_on_val: false,
            nonlinearity: 0.0,
        }
    }
}

const GUIDE_IN: usize = 20;
const GUIDE_HID: usize = 16;
const GUIDE_OUT: usize = 20;

// Guide output channel indices:
const CH_INT_SEQ: usize = 0;
const CH_BYTE_SEQ: usize = 1;
const CH_LINE_SEQ: usize = 2;
const CH_BROADCAST: usize = 3;
const CH_ZIP: usize = 4;
const CH_STRUCTURAL: usize = 5;
const CH_REDUCE: usize = 6;
const CH_TRANS_L2R: usize = 7;
const CH_TRANS_R2L: usize = 8;
const CH_TRANS_FILTER: usize = 9;
const CH_TRANS_MULTI: usize = 10;
const CH_TRANS_LINREC: usize = 11;
const CH_TRANS_EUCLID: usize = 12;
const CH_TRANS_CLAMP: usize = 13;
const CH_NEURAL_RNN: usize = 14;
const CH_NEURAL_MLP: usize = 15;
const CH_NEURAL_FILTER: usize = 16;
const CH_COMPOSE: usize = 17;
const CH_FILE_MUT: usize = 18;
const CH_GUARD: usize = 19;

struct NeuralGuide {
    w1: Vec<f64>, // GUIDE_HID * GUIDE_IN
    b1: Vec<f64>, // GUIDE_HID
    w2: Vec<f64>, // GUIDE_OUT * GUIDE_HID
    b2: Vec<f64>, // GUIDE_OUT
    steps: u32,
}

impl Clone for NeuralGuide {
    fn clone(&self) -> Self {
        Self {
            w1: self.w1.clone(),
            b1: self.b1.clone(),
            w2: self.w2.clone(),
            b2: self.b2.clone(),
            steps: self.steps,
        }
    }
}

impl NeuralGuide {
    fn fresh() -> Self {
        let mut rng = Rng::new(0x517C_C1B7_2722_0A95u64);
        let mut w1 = vec![0.0; GUIDE_HID * GUIDE_IN];
        let mut w2 = vec![0.0; GUIDE_OUT * GUIDE_HID];
        for v in &mut w1 { *v = 0.15 * rng.next_f64_signed(); }
        for v in &mut w2 { *v = 0.15 * rng.next_f64_signed(); }
        Self {
            w1,
            b1: vec![0.0; GUIDE_HID],
            w2,
            b2: vec![0.0; GUIDE_OUT],
            steps: 0,
        }
    }

    fn predict(&self, feat: &[f64; GUIDE_IN]) -> [f64; GUIDE_OUT] {
        let mut h = [0.0f64; GUIDE_HID];
        for j in 0..GUIDE_HID {
            let mut acc = self.b1[j];
            for d in 0..GUIDE_IN {
                acc += self.w1[j * GUIDE_IN + d] * feat[d];
            }
            h[j] = acc.tanh();
        }
        let mut out = [0.0f64; GUIDE_OUT];
        for o in 0..GUIDE_OUT {
            let mut acc = self.b2[o];
            for j in 0..GUIDE_HID {
                acc += self.w2[o * GUIDE_HID + j] * h[j];
            }
            out[o] = 1.0 / (1.0 + (-acc.clamp(-20.0, 20.0)).exp());
        }
        out
    }

    fn train_batch(&mut self, samples: &[(Vec<f64>, u32)], epochs: usize) {
        if FREEZE_NEURAL || samples.is_empty() {
            return;
        }
        let lr = 0.08f64;
        let l2 = 1e-3f64;
        let inv_n = 1.0 / (samples.len() as f64);

        for _ in 0..epochs {
            let mut gw1 = vec![0.0f64; GUIDE_HID * GUIDE_IN];
            let mut gb1 = vec![0.0f64; GUIDE_HID];
            let mut gw2 = vec![0.0f64; GUIDE_OUT * GUIDE_HID];
            let mut gb2 = vec![0.0f64; GUIDE_OUT];

            for (feat, mask) in samples {
                if feat.len() != GUIDE_IN { continue; }
                let mut h = [0.0f64; GUIDE_HID];
                for j in 0..GUIDE_HID {
                    let mut acc = self.b1[j];
                    for d in 0..GUIDE_IN { acc += self.w1[j * GUIDE_IN + d] * feat[d]; }
                    h[j] = acc.tanh();
                }
                let mut dh = [0.0f64; GUIDE_HID];
                for o in 0..GUIDE_OUT {
                    let mut acc = self.b2[o];
                    for j in 0..GUIDE_HID { acc += self.w2[o * GUIDE_HID + j] * h[j]; }
                    let p = 1.0 / (1.0 + (-acc.clamp(-20.0, 20.0)).exp());
                    let y = if (mask >> o) & 1 != 0 { 1.0 } else { 0.0 };
                    let dz = (p - y) * inv_n;
                    gb2[o] += dz;
                    for j in 0..GUIDE_HID {
                        gw2[o * GUIDE_HID + j] += dz * h[j];
                        dh[j] += dz * self.w2[o * GUIDE_HID + j];
                    }
                }
                for j in 0..GUIDE_HID {
                    let dp = dh[j] * (1.0 - h[j] * h[j]);
                    gb1[j] += dp;
                    for d in 0..GUIDE_IN {
                        gw1[j * GUIDE_IN + d] += dp * feat[d];
                    }
                }
            }

            for i in 0..self.w1.len() {
                self.w1[i] = (self.w1[i] - lr * (gw1[i] + l2 * self.w1[i])).clamp(-8.0, 8.0);
            }
            for i in 0..self.b1.len() {
                self.b1[i] = (self.b1[i] - lr * gb1[i]).clamp(-8.0, 8.0);
            }
            for i in 0..self.w2.len() {
                self.w2[i] = (self.w2[i] - lr * (gw2[i] + l2 * self.w2[i])).clamp(-8.0, 8.0);
            }
            for i in 0..self.b2.len() {
                self.b2[i] = (self.b2[i] - lr * gb2[i]).clamp(-8.0, 8.0);
            }
            self.steps = self.steps.saturating_add(1);
        }
    }
}

// Parametric multi-hole abstraction stage (constants, args, weights are holes filled per task).
enum AbsStage {
    Broadcast { op_tag: u8 }, // 255 = any BinOp
    Zip { aux_tag: u8, op_tag: u8 },
    Structural { kind: u8 },
    LinearRec { dir_tag: u8 },
    EuclidRec { dir_tag: u8 },
    ClampRec { dir_tag: u8 },
    AdjDiff { zero_based: bool },
    Filter { stateful: bool, kind: u8 },
    Rle { count_first: bool },
    Rld { count_first: bool },
    PairEuclid,
    Escape,
    DelimFold,
    NeuralRnnSpec { dir_tag: u8, hdim: u8, act_tag: u8, input_lags: u8, final_only: bool },
    NeuralMlpSpec { radius: u8, hdim: u8, act_tag: u8, causal_only: bool, cyclic_pad: bool },
    ModeSwitch { dir_tag: u8 },
    MealySpec { dir_tag: u8, n_states: u8 },
    MultiLagWindow { lag: u8 },
    PhaseFold { stride: u8, flush_partial: bool },
    PredFold,
}

impl Clone for AbsStage {
    fn clone(&self) -> Self {
        match self {
            AbsStage::Broadcast { op_tag } => AbsStage::Broadcast { op_tag: *op_tag },
            AbsStage::Zip { aux_tag, op_tag } => AbsStage::Zip { aux_tag: *aux_tag, op_tag: *op_tag },
            AbsStage::Structural { kind } => AbsStage::Structural { kind: *kind },
            AbsStage::LinearRec { dir_tag } => AbsStage::LinearRec { dir_tag: *dir_tag },
            AbsStage::EuclidRec { dir_tag } => AbsStage::EuclidRec { dir_tag: *dir_tag },
            AbsStage::ClampRec { dir_tag } => AbsStage::ClampRec { dir_tag: *dir_tag },
            AbsStage::AdjDiff { zero_based } => AbsStage::AdjDiff { zero_based: *zero_based },
            AbsStage::Filter { stateful, kind } => AbsStage::Filter { stateful: *stateful, kind: *kind },
            AbsStage::Rle { count_first } => AbsStage::Rle { count_first: *count_first },
            AbsStage::Rld { count_first } => AbsStage::Rld { count_first: *count_first },
            AbsStage::PairEuclid => AbsStage::PairEuclid,
            AbsStage::Escape => AbsStage::Escape,
            AbsStage::DelimFold => AbsStage::DelimFold,
            AbsStage::NeuralRnnSpec { dir_tag, hdim, act_tag, input_lags, final_only } => AbsStage::NeuralRnnSpec {
                dir_tag: *dir_tag, hdim: *hdim, act_tag: *act_tag, input_lags: *input_lags, final_only: *final_only,
            },
            AbsStage::NeuralMlpSpec { radius, hdim, act_tag, causal_only, cyclic_pad } => AbsStage::NeuralMlpSpec {
                radius: *radius, hdim: *hdim, act_tag: *act_tag, causal_only: *causal_only, cyclic_pad: *cyclic_pad,
            },
            AbsStage::ModeSwitch { dir_tag } => AbsStage::ModeSwitch { dir_tag: *dir_tag },
            AbsStage::MealySpec { dir_tag, n_states } => AbsStage::MealySpec { dir_tag: *dir_tag, n_states: *n_states },
            AbsStage::MultiLagWindow { lag } => AbsStage::MultiLagWindow { lag: *lag },
            AbsStage::PhaseFold { stride, flush_partial } => AbsStage::PhaseFold { stride: *stride, flush_partial: *flush_partial },
            AbsStage::PredFold => AbsStage::PredFold,
        }
    }
}
impl PartialEq for AbsStage {
    fn eq(&self, o: &Self) -> bool {
        self.encode() == o.encode()
    }
}
impl AbsStage {
    fn encode(&self) -> [u8; 6] {
        match self {
            AbsStage::Broadcast { op_tag } => [0, *op_tag, 0, 0, 0, 0],
            AbsStage::Zip { aux_tag, op_tag } => [1, *aux_tag, *op_tag, 0, 0, 0],
            AbsStage::Structural { kind } => [2, *kind, 0, 0, 0, 0],
            AbsStage::LinearRec { dir_tag } => [3, *dir_tag, 0, 0, 0, 0],
            AbsStage::EuclidRec { dir_tag } => [4, *dir_tag, 0, 0, 0, 0],
            AbsStage::ClampRec { dir_tag } => [5, *dir_tag, 0, 0, 0, 0],
            AbsStage::AdjDiff { zero_based } => [6, if *zero_based { 1 } else { 0 }, 0, 0, 0, 0],
            AbsStage::Filter { stateful, kind } => [7, if *stateful { 1 } else { 0 }, *kind, 0, 0, 0],
            AbsStage::Rle { count_first } => [8, if *count_first { 1 } else { 0 }, 0, 0, 0, 0],
            AbsStage::Rld { count_first } => [9, if *count_first { 1 } else { 0 }, 0, 0, 0, 0],
            AbsStage::PairEuclid => [10, 0, 0, 0, 0, 0],
            AbsStage::Escape => [11, 0, 0, 0, 0, 0],
            AbsStage::DelimFold => [12, 0, 0, 0, 0, 0],
            AbsStage::NeuralRnnSpec { dir_tag, hdim, act_tag, input_lags, final_only } => [
                13, *dir_tag, *hdim, *act_tag, *input_lags, if *final_only { 1 } else { 0 },
            ],
            AbsStage::NeuralMlpSpec { radius, hdim, act_tag, causal_only, cyclic_pad } => [
                14, *radius, *hdim, *act_tag, if *causal_only { 1 } else { 0 }, if *cyclic_pad { 1 } else { 0 },
            ],
            AbsStage::ModeSwitch { dir_tag } => [15, *dir_tag, 0, 0, 0, 0],
            AbsStage::MealySpec { dir_tag, n_states } => [16, *dir_tag, *n_states, 0, 0, 0],
            AbsStage::MultiLagWindow { lag } => [17, *lag, 0, 0, 0, 0],
            AbsStage::PhaseFold { stride, flush_partial } => [18, *stride, if *flush_partial { 1 } else { 0 }, 0, 0, 0],
            AbsStage::PredFold => [19, 0, 0, 0, 0, 0],
        }
    }
    fn decode(b: &[u8]) -> Option<Self> {
        if b.len() < 6 { return None; }
        match b[0] {
            0 => Some(AbsStage::Broadcast { op_tag: b[1] }),
            1 => Some(AbsStage::Zip { aux_tag: b[1], op_tag: b[2] }),
            2 => Some(AbsStage::Structural { kind: b[1] }),
            3 => Some(AbsStage::LinearRec { dir_tag: b[1] }),
            4 => Some(AbsStage::EuclidRec { dir_tag: b[1] }),
            5 => Some(AbsStage::ClampRec { dir_tag: b[1] }),
            6 => Some(AbsStage::AdjDiff { zero_based: b[1] != 0 }),
            7 => Some(AbsStage::Filter { stateful: b[1] != 0, kind: b[2] }),
            8 => Some(AbsStage::Rle { count_first: b[1] != 0 }),
            9 => Some(AbsStage::Rld { count_first: b[1] != 0 }),
            10 => Some(AbsStage::PairEuclid),
            11 => Some(AbsStage::Escape),
            12 => Some(AbsStage::DelimFold),
            13 => Some(AbsStage::NeuralRnnSpec {
                dir_tag: b[1], hdim: b[2].clamp(1, 4), act_tag: b[3], input_lags: b[4].min(3), final_only: b[5] != 0,
            }),
            14 => Some(AbsStage::NeuralMlpSpec {
                radius: b[1].min(3), hdim: b[2].clamp(1, 6), act_tag: b[3], causal_only: b[4] != 0, cyclic_pad: b[5] != 0,
            }),
            15 => Some(AbsStage::ModeSwitch { dir_tag: b[1] }),
            16 => Some(AbsStage::MealySpec { dir_tag: b[1], n_states: b[2].clamp(2, 6) }),
            17 => Some(AbsStage::MultiLagWindow { lag: b[1].clamp(1, 3) }),
            18 => Some(AbsStage::PhaseFold { stride: b[1].clamp(2, 8), flush_partial: b[2] != 0 }),
            19 => Some(AbsStage::PredFold),
            _ => None,
        }
    }
}

struct ParamAbstraction {
    is_int_seq: bool,
    stages: Vec<AbsStage>,
    uses: u16,
}

impl Clone for ParamAbstraction {
    fn clone(&self) -> Self {
        Self { is_int_seq: self.is_int_seq, stages: self.stages.clone(), uses: self.uses }
    }
}

struct MemoryState {
    guide: NeuralGuide,
    replay: Vec<(Vec<f64>, u32)>,
    abstractions: Vec<ParamAbstraction>,
}

impl MemoryState {
    fn empty() -> Self {
        Self {
            guide: NeuralGuide::fresh(),
            replay: Vec::new(),
            abstractions: Vec::new(),
        }
    }

    fn add_abstraction(&mut self, abs: ParamAbstraction) {
        if abs.stages.is_empty() || abs.stages.len() > 3 {
            return;
        }
        for existing in &mut self.abstractions {
            if existing.is_int_seq == abs.is_int_seq && existing.stages == abs.stages {
                existing.uses = existing.uses.saturating_add(1);
                return;
            }
        }
        if self.abstractions.len() >= 48 {
            // Drop least-used oldest entry.
            let mut min_i = 0usize;
            for i in 1..self.abstractions.len() {
                if self.abstractions[i].uses < self.abstractions[min_i].uses {
                    min_i = i;
                }
            }
            self.abstractions.remove(min_i);
        }
        self.abstractions.push(abs);
    }

    fn record_guide_sample(&mut self, feat: [f64; GUIDE_IN], mask: u32) {
        if FREEZE_NEURAL {
            return;
        }
        if self.replay.len() >= 32 {
            self.replay.remove(0);
        }
        self.replay.push((feat.to_vec(), mask));
        self.guide.train_batch(&self.replay, 20);
    }

    fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"SPND");
        out.push(2u8); // version
        out.extend_from_slice(&self.guide.steps.to_le_bytes());
        let push_f32s = |dst: &mut Vec<u8>, vs: &[f64]| {
            for &v in vs {
                dst.extend_from_slice(&(v as f32).to_le_bytes());
            }
        };
        push_f32s(&mut out, &self.guide.w1);
        push_f32s(&mut out, &self.guide.b1);
        push_f32s(&mut out, &self.guide.w2);
        push_f32s(&mut out, &self.guide.b2);

        let rlen = self.replay.len().min(32) as u16;
        out.extend_from_slice(&rlen.to_le_bytes());
        for i in 0..(rlen as usize) {
            let (ref f, mask) = self.replay[i];
            for d in 0..GUIDE_IN {
                let v = f.get(d).copied().unwrap_or(0.0) as f32;
                out.extend_from_slice(&v.to_le_bytes());
            }
            out.extend_from_slice(&mask.to_le_bytes());
        }

        let alen = self.abstractions.len().min(48) as u16;
        out.extend_from_slice(&alen.to_le_bytes());
        for i in 0..(alen as usize) {
            let a = &self.abstractions[i];
            out.push(if a.is_int_seq { 1 } else { 0 });
            out.extend_from_slice(&a.uses.to_le_bytes());
            let slen = a.stages.len().min(3) as u8;
            out.push(slen);
            for s in a.stages.iter().take(slen as usize) {
                out.extend_from_slice(&s.encode());
            }
        }
        out
    }

    fn decode(data: &[u8]) -> Self {
        if data.len() < 9 || &data[0..4] != b"SPND" || (data[4] != 1u8 && data[4] != 2u8) {
            return Self::empty();
        }
        let mut pos = 5usize;
        let read_u32 = |p: &mut usize| -> Option<u32> {
            if *p + 4 > data.len() { return None; }
            let v = u32::from_le_bytes([data[*p], data[*p + 1], data[*p + 2], data[*p + 3]]);
            *p += 4;
            Some(v)
        };
        let read_u16 = |p: &mut usize| -> Option<u16> {
            if *p + 2 > data.len() { return None; }
            let v = u16::from_le_bytes([data[*p], data[*p + 1]]);
            *p += 2;
            Some(v)
        };
        let read_f32s = |p: &mut usize, count: usize| -> Option<Vec<f64>> {
            if *p + 4 * count > data.len() { return None; }
            let mut v = Vec::with_capacity(count);
            for _ in 0..count {
                let f = f32::from_le_bytes([data[*p], data[*p + 1], data[*p + 2], data[*p + 3]]) as f64;
                v.push(if f.is_finite() { f } else { 0.0 });
                *p += 4;
            }
            Some(v)
        };

        let steps = match read_u32(&mut pos) { Some(v) => v, None => return Self::empty() };
        let w1 = match read_f32s(&mut pos, GUIDE_HID * GUIDE_IN) { Some(v) => v, None => return Self::empty() };
        let b1 = match read_f32s(&mut pos, GUIDE_HID) { Some(v) => v, None => return Self::empty() };
        let w2 = match read_f32s(&mut pos, GUIDE_OUT * GUIDE_HID) { Some(v) => v, None => return Self::empty() };
        let b2 = match read_f32s(&mut pos, GUIDE_OUT) { Some(v) => v, None => return Self::empty() };

        let rlen = match read_u16(&mut pos) { Some(v) => (v as usize).min(32), None => return Self::empty() };
        let mut replay = Vec::with_capacity(rlen);
        for _ in 0..rlen {
            let feat = match read_f32s(&mut pos, GUIDE_IN) { Some(v) => v, None => return Self::empty() };
            let mask = match read_u32(&mut pos) { Some(v) => v, None => return Self::empty() };
            replay.push((feat, mask));
        }

        let alen = match read_u16(&mut pos) { Some(v) => (v as usize).min(48), None => return Self::empty() };
        let mut abstractions = Vec::with_capacity(alen);
        for _ in 0..alen {
            if pos + 4 > data.len() { return Self::empty(); }
            let is_int_seq = data[pos] != 0;
            pos += 1;
            let uses = u16::from_le_bytes([data[pos], data[pos + 1]]);
            pos += 2;
            let slen = (data[pos] as usize).min(3);
            pos += 1;
            let mut stages = Vec::with_capacity(slen);
            for _ in 0..slen {
                if pos + 6 > data.len() { return Self::empty(); }
                if let Some(st) = AbsStage::decode(&data[pos..pos + 6]) {
                    stages.push(st);
                }
                pos += 6;
            }
            if !stages.is_empty() {
                abstractions.push(ParamAbstraction { is_int_seq, stages, uses });
            }
        }

        Self {
            guide: NeuralGuide { w1, b1, w2, b2, steps },
            replay,
            abstractions,
        }
    }
}

fn extract_guide_features(obs: &[(Input, Output)], sig: &CausalSig) -> [f64; GUIDE_IN] {
    let mut f = [0.0f64; GUIDE_IN];
    if obs.is_empty() {
        return f;
    }
    let n = obs.len() as f64;
    let mut id_cnt = 0.0;
    let mut empty_so = 0.0;
    let mut empty_se = 0.0;
    let mut nonzero_ec = 0.0;
    let mut same_len = 0.0;
    let mut shorter = 0.0;
    let mut longer = 0.0;
    let mut int_fmt = 0.0;
    let mut multi_line = 0.0;
    let mut file_mut = 0.0;
    let mut has_args = 0.0;
    let mut has_files = 0.0;

    let all_in_sl: Vec<&[u8]> = obs.iter().filter(|(_, o)| o.exit_code == 0).map(|(i, _)| i.stdin.as_slice()).collect();
    let all_out_sl: Vec<&[u8]> = obs.iter().filter(|(_, o)| o.exit_code == 0).map(|(_, o)| o.stdout.as_slice()).collect();
    let has_multi_int = !detect_int_codecs(&all_in_sl).is_empty() || !detect_int_codecs(&all_out_sl).is_empty();

    for (inp, out) in obs {
        if out.stdout == inp.stdin && out.files == inp.files && out.exit_code == 0 {
            id_cnt += 1.0;
        }
        if out.stdout.is_empty() { empty_so += 1.0; }
        if out.stderr.is_empty() { empty_se += 1.0; }
        if out.exit_code != 0 { nonzero_ec += 1.0; }
        if out.stdout.len() == inp.stdin.len() { same_len += 1.0; }
        else if out.stdout.len() < inp.stdin.len() { shorter += 1.0; }
        else { longer += 1.0; }
        if has_multi_int {
            int_fmt += 1.0;
        }
        if inp.stdin.iter().filter(|&&b| b == b'\n').count() >= 2 { multi_line += 1.0; }
        if out.files != inp.files { file_mut += 1.0; }
        if inp.argv.len() > 1 { has_args += 1.0; }
        if !inp.files.is_empty() { has_files += 1.0; }
    }

    f[0] = id_cnt / n;
    f[1] = empty_so / n;
    f[2] = empty_se / n;
    f[3] = nonzero_ec / n;
    f[4] = same_len / n;
    f[5] = shorter / n;
    f[6] = longer / n;
    f[7] = int_fmt / n;
    f[8] = multi_line / n;
    f[9] = file_mut / n;
    f[10] = has_args / n;
    f[11] = has_files / n;
    f[12] = if sig.probed { 1.0 } else { 0.0 };
    f[13] = if sig.locality_radius == 0 { 1.0 } else if sig.locality_radius == 1 { 0.5 } else { 0.0 };
    f[14] = if sig.dir_l2r { 1.0 } else { 0.0 };
    f[15] = if sig.dir_r2l { 1.0 } else { 0.0 };
    f[16] = if sig.state_persistence { 1.0 } else { 0.0 };
    f[17] = if sig.length_sensitive { 1.0 } else { 0.0 };
    f[18] = if sig.var_length_on_val { 1.0 } else { 0.0 };
    f[19] = sig.nonlinearity.clamp(0.0, 1.0);
    f
}

fn step_uses_seq_rel(e: &StepExpr) -> bool {
    match e {
        StepExpr::SeqRel { .. } => true,
        StepExpr::Neg(a) | StepExpr::Abs(a) | StepExpr::Not01(a) => step_uses_seq_rel(a),
        StepExpr::Bin(_, a, b) | StepExpr::Cmp(_, a, b) => step_uses_seq_rel(a) || step_uses_seq_rel(b),
        StepExpr::If(c, t, f) => step_uses_seq_rel(c) || step_uses_seq_rel(t) || step_uses_seq_rel(f),
        _ => false,
    }
}

fn step_uses_if(e: &StepExpr) -> bool {
    match e {
        StepExpr::If(_, _, _) => true,
        StepExpr::Neg(a) | StepExpr::Abs(a) | StepExpr::Not01(a) => step_uses_if(a),
        StepExpr::Bin(_, a, b) | StepExpr::Cmp(_, a, b) => step_uses_if(a) || step_uses_if(b),
        _ => false,
    }
}

fn step_uses_idx(e: &StepExpr) -> bool {
    match e {
        StepExpr::Idx => true,
        StepExpr::Neg(a) | StepExpr::Abs(a) | StepExpr::Not01(a) => step_uses_idx(a),
        StepExpr::Bin(_, a, b) | StepExpr::Cmp(_, a, b) => step_uses_idx(a) || step_uses_idx(b),
        StepExpr::If(c, t, f) => step_uses_idx(c) || step_uses_idx(t) || step_uses_idx(f),
        _ => false,
    }
}

fn abstract_seq_op(op: &SeqOp) -> Option<AbsStage> {
    match op {
        SeqOp::BroadcastScalar { op, .. } => Some(AbsStage::Broadcast { op_tag: op.tag() }),
        SeqOp::ZipStrict { op, rhs, .. } => {
            let aux_tag = match rhs {
                AuxSeqSource::SecondInput => 0,
                AuxSeqSource::ReversedSelf => 1,
                AuxSeqSource::Indices => 2,
                AuxSeqSource::ShiftedLeft(_) => 3,
                AuxSeqSource::ShiftedRight(_) => 4,
                AuxSeqSource::HalfSplit => 5,
            };
            Some(AbsStage::Zip { aux_tag, op_tag: op.tag() })
        }
        SeqOp::Reverse => Some(AbsStage::Structural { kind: 0 }),
        SeqOp::SortAsc => Some(AbsStage::Structural { kind: 1 }),
        SeqOp::SortDesc => Some(AbsStage::Structural { kind: 2 }),
        SeqOp::UniqueGlobal => Some(AbsStage::Structural { kind: 3 }),
        SeqOp::Stride { .. } => Some(AbsStage::Structural { kind: 4 }),
        SeqOp::Drop(_) => Some(AbsStage::Structural { kind: 5 }),
        SeqOp::TakeRight(_) => Some(AbsStage::Structural { kind: 6 }),
        SeqOp::Mealy(m) => Some(AbsStage::MealySpec { dir_tag: m.dir.tag(), n_states: m.n_states.clamp(2, 6) as u8 }),
        SeqOp::Transduce(t) => {
            match (&t.step_emit, &t.flush) {
                (EmitRule::IfTwo { .. }, FlushRule::IfNonEmpty(_)) => {
                    let cf = matches!(&t.step_emit, EmitRule::IfTwo { v1: StepExpr::S1, .. });
                    Some(AbsStage::Rle { count_first: cf })
                }
                (EmitRule::Repeat { .. }, _) => Some(AbsStage::Rld { count_first: true }),
                (EmitRule::Pair(StepExpr::Bin(BinOp::DivEuclid, _, _), _), _) => Some(AbsStage::PairEuclid),
                (EmitRule::CondList { cond, .. }, _) => {
                    if step_uses_idx(cond) {
                        Some(AbsStage::PhaseFold { stride: 2, flush_partial: !matches!(&t.flush, FlushRule::None) })
                    } else {
                        Some(AbsStage::Escape)
                    }
                }
                (EmitRule::IfOne { cond, val }, FlushRule::If { .. }) => {
                    if step_uses_idx(cond) {
                        Some(AbsStage::PhaseFold { stride: 2, flush_partial: true })
                    } else {
                        let _ = val;
                        Some(AbsStage::PredFold)
                    }
                }
                (EmitRule::IfOne { .. }, FlushRule::IfNonEmpty(_) | FlushRule::One(_)) => Some(AbsStage::DelimFold),
                (EmitRule::IfOne { cond, val }, FlushRule::None) => {
                    if step_uses_idx(cond) && step_uses_binop(cond, BinOp::RemEuclid) {
                        Some(AbsStage::PhaseFold { stride: 2, flush_partial: false })
                    } else if step_uses_seq_rel(val) {
                        Some(AbsStage::MultiLagWindow { lag: 2 })
                    } else if step_uses_if(&t.next_s0) {
                        Some(AbsStage::PredFold)
                    } else {
                        let stateful = step_uses_state(cond);
                        Some(AbsStage::Filter { stateful, kind: 0 })
                    }
                }
                (EmitRule::One(val), _) => {
                    if step_uses_if(val) || step_uses_if(&t.next_s0) || step_uses_if(&t.next_s1) {
                        Some(AbsStage::ModeSwitch { dir_tag: t.dir.tag() })
                    } else if step_uses_seq_rel(val) || matches!(&t.next_s1, StepExpr::S0) {
                        Some(AbsStage::MultiLagWindow { lag: 2 })
                    } else if step_uses_binop(&t.next_s0, BinOp::RemEuclid) {
                        Some(AbsStage::EuclidRec { dir_tag: t.dir.tag() })
                    } else if step_uses_binop(&t.next_s0, BinOp::Min) && step_uses_binop(&t.next_s0, BinOp::Max) {
                        Some(AbsStage::ClampRec { dir_tag: t.dir.tag() })
                    } else if matches!(&t.next_s0, StepExpr::Item) {
                        Some(AbsStage::AdjDiff { zero_based: true })
                    } else {
                        Some(AbsStage::LinearRec { dir_tag: t.dir.tag() })
                    }
                }
                _ => {
                    if step_uses_binop(&t.next_s0, BinOp::RemEuclid) {
                        Some(AbsStage::EuclidRec { dir_tag: t.dir.tag() })
                    } else if step_uses_binop(&t.next_s0, BinOp::Min) && step_uses_binop(&t.next_s0, BinOp::Max) {
                        Some(AbsStage::ClampRec { dir_tag: t.dir.tag() })
                    } else if matches!(&t.next_s0, StepExpr::Item) {
                        Some(AbsStage::AdjDiff { zero_based: false })
                    } else {
                        Some(AbsStage::LinearRec { dir_tag: t.dir.tag() })
                    }
                }
            }
        }
        SeqOp::NeuralRnn(net) => Some(AbsStage::NeuralRnnSpec {
            dir_tag: net.dir.tag(),
            hdim: net.hidden_dim as u8,
            act_tag: net.act.tag(),
            input_lags: net.input_lags.min(3) as u8,
            final_only: net.emit_final_only,
        }),
        SeqOp::NeuralMlp(net) => Some(AbsStage::NeuralMlpSpec {
            radius: net.radius.min(3) as u8,
            hdim: net.hidden_dim as u8,
            act_tag: net.act.tag(),
            causal_only: net.causal_only,
            cyclic_pad: net.cyclic_pad,
        }),
        _ => None,
    }
}

fn step_uses_state(e: &StepExpr) -> bool {
    match e {
        StepExpr::S0 | StepExpr::S1 => true,
        StepExpr::Neg(a) | StepExpr::Abs(a) | StepExpr::Not01(a) => step_uses_state(a),
        StepExpr::Bin(_, a, b) | StepExpr::Cmp(_, a, b) => step_uses_state(a) || step_uses_state(b),
        StepExpr::If(c, t, f) => step_uses_state(c) || step_uses_state(t) || step_uses_state(f),
        _ => false,
    }
}

fn step_uses_binop(e: &StepExpr, target: BinOp) -> bool {
    match e {
        StepExpr::Neg(a) | StepExpr::Abs(a) | StepExpr::Not01(a) => step_uses_binop(a, target),
        StepExpr::Bin(op, a, b) => *op == target || step_uses_binop(a, target) || step_uses_binop(b, target),
        StepExpr::Cmp(_, a, b) => step_uses_binop(a, target) || step_uses_binop(b, target),
        StepExpr::If(c, t, f) => step_uses_binop(c, target) || step_uses_binop(t, target) || step_uses_binop(f, target),
        _ => false,
    }
}

fn extract_program_channels_and_abstractions(
    prog: &ExecProgram,
    mask: &mut u32,
    abs_out: &mut Vec<ParamAbstraction>,
) {
    let scan_seq = |ops: &[SeqOp], is_int: bool, m: &mut u32, ao: &mut Vec<ParamAbstraction>| {
        if ops.len() >= 2 { *m |= 1 << CH_COMPOSE; }
        let mut stages = Vec::new();
        for op in ops {
            match op {
                SeqOp::BroadcastScalar { op: bop, .. } => {
                    *m |= 1 << CH_BROADCAST;
                    if matches!(bop, BinOp::DivEuclid | BinOp::RemEuclid) { *m |= 1 << CH_TRANS_EUCLID; }
                }
                SeqOp::ZipStrict { .. } => *m |= 1 << CH_ZIP,
                SeqOp::Reverse | SeqOp::SortAsc | SeqOp::SortDesc | SeqOp::UniqueGlobal
                | SeqOp::Take(_) | SeqOp::Drop(_) | SeqOp::TakeRight(_) | SeqOp::DropRight(_)
                | SeqOp::Stride { .. } | SeqOp::RotateLeft(_) | SeqOp::RotateRight(_) | SeqOp::RepeatEach(_) => *m |= 1 << CH_STRUCTURAL,
                SeqOp::Reduce(_) => *m |= 1 << CH_REDUCE,
                SeqOp::Transduce(t) => {
                    if t.dir == ScanDir::L2R { *m |= 1 << CH_TRANS_L2R; } else { *m |= 1 << CH_TRANS_R2L; }
                    match &t.step_emit {
                        EmitRule::IfOne { .. } => *m |= 1 << CH_TRANS_FILTER,
                        EmitRule::IfTwo { .. } | EmitRule::Pair(_, _) | EmitRule::CondList { .. } | EmitRule::Repeat { .. } => *m |= 1 << CH_TRANS_MULTI,
                        _ => {}
                    }
                    if step_uses_binop(&t.next_s0, BinOp::RemEuclid) || step_uses_binop(&t.next_s0, BinOp::DivEuclid) {
                        *m |= 1 << CH_TRANS_EUCLID;
                    }
                    if step_uses_binop(&t.next_s0, BinOp::Min) && step_uses_binop(&t.next_s0, BinOp::Max) {
                        *m |= 1 << CH_TRANS_CLAMP;
                    } else if step_uses_binop(&t.next_s0, BinOp::Add) || step_uses_binop(&t.next_s0, BinOp::Mul) {
                        *m |= 1 << CH_TRANS_LINREC;
                    }
                }
                SeqOp::Mealy(m_op) => {
                    if m_op.dir == ScanDir::L2R { *m |= 1 << CH_TRANS_L2R; } else { *m |= 1 << CH_TRANS_R2L; }
                }
                SeqOp::NeuralRnn(net) => {
                    *m |= 1 << CH_NEURAL_RNN;
                    if net.has_emit_gate { *m |= 1 << CH_NEURAL_FILTER; }
                }
                SeqOp::NeuralMlp(_) => *m |= 1 << CH_NEURAL_MLP,
            }
            if let Some(st) = abstract_seq_op(op) {
                stages.push(st);
            }
        }
        if !stages.is_empty() && stages.len() <= 3 {
            ao.push(ParamAbstraction { is_int_seq: is_int, stages, uses: 1 });
        }
    };
    let scan_byte = |be: &ByteExpr, m: &mut u32, ao: &mut Vec<ParamAbstraction>| {
        match be {
            ByteExpr::IntSeqPipe { ops, .. } => {
                *m |= 1 << CH_INT_SEQ;
                scan_seq(ops, true, m, ao);
            }
            ByteExpr::ByteSeqPipe { ops, .. } => {
                *m |= 1 << CH_BYTE_SEQ;
                scan_seq(ops, false, m, ao);
            }
            ByteExpr::LinePipe { op, .. } => {
                *m |= 1 << CH_LINE_SEQ;
                match op {
                    LineOp::MapBytes { ops, .. } => scan_seq(ops, false, m, ao),
                    LineOp::MapInts { ops, .. } => scan_seq(ops, true, m, ao),
                    _ => {}
                }
            }
            _ => {}
        }
    };

    match prog {
        ExecProgram::Leaf(a) => {
            scan_byte(&a.stdout, mask, abs_out);
            scan_byte(&a.stderr, mask, abs_out);
            if let FilePlan::Ops(ops) = &a.files {
                *mask |= 1 << CH_FILE_MUT;
                for op in ops {
                    match op {
                        FileOp::Write { content, .. } | FileOp::Append { content, .. } | FileOp::TransformAll { content } => {
                            scan_byte(content, mask, abs_out);
                        }
                        _ => {}
                    }
                }
            }
        }
        ExecProgram::Branch { then_b, else_b, .. } => {
            *mask |= 1 << CH_GUARD;
            extract_program_channels_and_abstractions(then_b, mask, abs_out);
            extract_program_channels_and_abstractions(else_b, mask, abs_out);
        }
    }
}

// ============================================================================
// Compositional Neural-Symbolic Synthesizer
// ============================================================================

struct SynthStats {
    candidates_evaluated: usize,
    abstraction_hits: usize,
}

impl SynthStats {
    fn new() -> Self {
        Self { candidates_evaluated: 0, abstraction_hits: 0 }
    }
}

struct SeqCand {
    ops: Vec<SeqOp>,
    loss: f64,
    comp: f64,
    total: f64,
    exact: usize,
}

fn eval_seq_cand(
    ops: Vec<SeqOp>,
    data: &[(Vec<i64>, Vec<i64>, Input, Vec<i64>)],
    stats: &mut SynthStats,
) -> SeqCand {
    stats.candidates_evaluated += 1;
    let mut loss = 0.0f64;
    let mut exact = 0usize;
    for (inp_seq, aux_seq, inp, target) in data {
        let pred = eval_seq_ops(&ops, inp_seq.clone(), aux_seq, inp);
        if pred == *target {
            exact += 1;
        } else {
            let la = pred.len();
            let lb = target.len();
            if lb == 0 && la > 0 {
                loss += 32.0 + 8.0 * (la as f64);
            } else if la == 0 && lb > 0 {
                loss += 16.0 + 8.0 * (lb as f64);
            } else {
                let m = if la < lb { la } else { lb };
                let mut diff = if la > lb { la - lb } else { lb - la } as f64 * 12.0;
                for i in 0..m {
                    if pred[i] != target[i] {
                        let d = (pred[i] as f64 - target[i] as f64).abs();
                        diff += 6.0 + (1.0 + d).ln();
                    }
                }
                loss += 12.0 + diff;
            }
        }
    }
    let comp: f64 = ops.iter().map(complexity_seq_op).sum();
    SeqCand {
        ops,
        loss,
        comp,
        total: LOSS_WEIGHT * loss + comp,
        exact,
    }
}

// Helper constructors for elementary stateful transducers.

fn make_linear_rec(dir: ScanDir, a: i64, b: i64, c: i64, init: i64) -> Transducer {
    let mut term = if a == 0 {
        StepExpr::Const(0)
    } else if a == 1 {
        StepExpr::S0
    } else if a == -1 {
        StepExpr::Neg(Box::new(StepExpr::S0))
    } else {
        StepExpr::Bin(BinOp::Mul, Box::new(StepExpr::Const(a)), Box::new(StepExpr::S0))
    };
    if b != 0 {
        let bx = if b == 1 {
            StepExpr::Item
        } else if b == -1 {
            StepExpr::Neg(Box::new(StepExpr::Item))
        } else {
            StepExpr::Bin(BinOp::Mul, Box::new(StepExpr::Const(b)), Box::new(StepExpr::Item))
        };
        term = if a == 0 {
            bx
        } else {
            StepExpr::Bin(BinOp::Add, Box::new(term), Box::new(bx))
        };
    }
    if c != 0 {
        term = StepExpr::Bin(BinOp::Add, Box::new(term), Box::new(StepExpr::Const(c)));
    }
    Transducer {
        dir,
        init_s0: ScalarVal::Const(init),
        init_s1: ScalarVal::Const(0),
        step_emit: EmitRule::One(term.clone()),
        next_s0: term,
        next_s1: StepExpr::Const(0),
        flush: FlushRule::None,
    }
}

fn make_euclid_rec(dir: ScanDir, a: i64, b: i64, c: i64, m: i64, init: i64) -> Transducer {
    let base = make_linear_rec(dir, a, b, c, init);
    let wrapped = StepExpr::Bin(BinOp::RemEuclid, Box::new(base.next_s0), Box::new(StepExpr::Const(m)));
    Transducer {
        dir,
        init_s0: ScalarVal::Const(init),
        init_s1: ScalarVal::Const(0),
        step_emit: EmitRule::One(wrapped.clone()),
        next_s0: wrapped,
        next_s1: StepExpr::Const(0),
        flush: FlushRule::None,
    }
}

fn make_carry_euclid(dir: ScanDir, base: i64, flush_carry: bool) -> Transducer {
    let sum = StepExpr::Bin(BinOp::Add, Box::new(StepExpr::S0), Box::new(StepExpr::Item));
    let digit = StepExpr::Bin(BinOp::RemEuclid, Box::new(sum.clone()), Box::new(StepExpr::Const(base)));
    let carry = StepExpr::Bin(BinOp::DivEuclid, Box::new(sum), Box::new(StepExpr::Const(base)));
    let flush = if flush_carry {
        FlushRule::If {
            cond: StepExpr::Cmp(CmpOp::Ne, Box::new(StepExpr::S0), Box::new(StepExpr::Const(0))),
            vals: vec![StepExpr::S0],
        }
    } else {
        FlushRule::None
    };
    Transducer {
        dir,
        init_s0: ScalarVal::Const(0),
        init_s1: ScalarVal::Const(0),
        step_emit: EmitRule::One(digit),
        next_s0: carry,
        next_s1: StepExpr::Const(0),
        flush,
    }
}

fn make_clamp_rec(dir: ScanDir, delta: i64, lo: i64, hi: Option<i64>, init: i64) -> Transducer {
    let mut sum = StepExpr::Bin(BinOp::Add, Box::new(StepExpr::S0), Box::new(StepExpr::Item));
    if delta != 0 {
        sum = StepExpr::Bin(BinOp::Add, Box::new(sum), Box::new(StepExpr::Const(delta)));
    }
    let lo_clamped = StepExpr::Bin(BinOp::Max, Box::new(sum), Box::new(StepExpr::Const(lo)));
    let clamped = match hi {
        Some(h) => StepExpr::Bin(BinOp::Min, Box::new(lo_clamped), Box::new(StepExpr::Const(h))),
        None => lo_clamped,
    };
    Transducer {
        dir,
        init_s0: ScalarVal::Const(init),
        init_s1: ScalarVal::Const(0),
        step_emit: EmitRule::One(clamped.clone()),
        next_s0: clamped,
        next_s1: StepExpr::Const(0),
        flush: FlushRule::None,
    }
}

fn make_running_binop(dir: ScanDir, op: BinOp) -> Transducer {
    let upd = StepExpr::If(
        Box::new(StepExpr::Cmp(CmpOp::Eq, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(0)))),
        Box::new(StepExpr::Item),
        Box::new(StepExpr::Bin(op, Box::new(StepExpr::S0), Box::new(StepExpr::Item))),
    );
    Transducer {
        dir,
        init_s0: ScalarVal::Const(0),
        init_s1: ScalarVal::Const(0),
        step_emit: EmitRule::One(upd.clone()),
        next_s0: upd,
        next_s1: StepExpr::Const(0),
        flush: FlushRule::None,
    }
}

fn make_lag1_transducer(op: BinOp, zero_based: bool) -> Transducer {
    let expr = StepExpr::Bin(op, Box::new(StepExpr::Item), Box::new(StepExpr::S0));
    let emit = if zero_based {
        EmitRule::One(expr)
    } else {
        EmitRule::IfOne {
            cond: StepExpr::Cmp(CmpOp::Gt, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(0))),
            val: expr,
        }
    };
    Transducer {
        dir: ScanDir::L2R,
        init_s0: ScalarVal::Const(0),
        init_s1: ScalarVal::Const(0),
        step_emit: emit,
        next_s0: StepExpr::Item,
        next_s1: StepExpr::S0,
        flush: FlushRule::None,
    }
}

fn make_rle(count_first: bool) -> Transducer {
    let diff = StepExpr::Cmp(CmpOp::Ne, Box::new(StepExpr::Item), Box::new(StepExpr::S0));
    let gt0 = StepExpr::Cmp(CmpOp::Gt, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(0)));
    let cond_emit = StepExpr::Bin(BinOp::BitAnd, Box::new(gt0), Box::new(diff.clone()));
    let eq0 = StepExpr::Cmp(CmpOp::Eq, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(0)));
    let reset = StepExpr::Bin(BinOp::BitOr, Box::new(eq0), Box::new(diff));
    let next_s1 = StepExpr::If(
        Box::new(reset),
        Box::new(StepExpr::Const(1)),
        Box::new(StepExpr::Bin(BinOp::Add, Box::new(StepExpr::S1), Box::new(StepExpr::Const(1)))),
    );
    let (v1, v2) = if count_first {
        (StepExpr::S1, StepExpr::S0)
    } else {
        (StepExpr::S0, StepExpr::S1)
    };
    Transducer {
        dir: ScanDir::L2R,
        init_s0: ScalarVal::Const(0),
        init_s1: ScalarVal::Const(0),
        step_emit: EmitRule::IfTwo { cond: cond_emit, v1: v1.clone(), v2: v2.clone() },
        next_s0: StepExpr::Item,
        next_s1,
        flush: FlushRule::IfNonEmpty(vec![v1, v2]),
    }
}

fn make_rld(count_first: bool) -> Transducer {
    let odd = StepExpr::Cmp(
        CmpOp::Eq,
        Box::new(StepExpr::Bin(BinOp::RemEuclid, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(2)))),
        Box::new(StepExpr::Const(1)),
    );
    let (count_e, val_e) = if count_first {
        (StepExpr::S0, StepExpr::Item)
    } else {
        (StepExpr::Item, StepExpr::S0)
    };
    Transducer {
        dir: ScanDir::L2R,
        init_s0: ScalarVal::Const(0),
        init_s1: ScalarVal::Const(0),
        step_emit: EmitRule::Repeat {
            count: StepExpr::If(Box::new(odd), Box::new(count_e), Box::new(StepExpr::Const(0))),
            val: val_e,
        },
        next_s0: StepExpr::Item,
        next_s1: StepExpr::Const(0),
        flush: FlushRule::None,
    }
}

fn make_dedup_adj() -> Transducer {
    let eq0 = StepExpr::Cmp(CmpOp::Eq, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(0)));
    let ne = StepExpr::Cmp(CmpOp::Ne, Box::new(StepExpr::Item), Box::new(StepExpr::S0));
    Transducer {
        dir: ScanDir::L2R,
        init_s0: ScalarVal::Const(0),
        init_s1: ScalarVal::Const(0),
        step_emit: EmitRule::IfOne {
            cond: StepExpr::Bin(BinOp::BitOr, Box::new(eq0), Box::new(ne)),
            val: StepExpr::Item,
        },
        next_s0: StepExpr::Item,
        next_s1: StepExpr::Const(0),
        flush: FlushRule::None,
    }
}

fn make_running_record_filter(cmp: CmpOp) -> Transducer {
    let eq0 = StepExpr::Cmp(CmpOp::Eq, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(0)));
    let better = StepExpr::Cmp(cmp, Box::new(StepExpr::Item), Box::new(StepExpr::S0));
    let keep = StepExpr::Bin(BinOp::BitOr, Box::new(eq0), Box::new(better));
    Transducer {
        dir: ScanDir::L2R,
        init_s0: ScalarVal::Const(0),
        init_s1: ScalarVal::Const(0),
        step_emit: EmitRule::IfOne { cond: keep.clone(), val: StepExpr::Item },
        next_s0: StepExpr::If(Box::new(keep), Box::new(StepExpr::Item), Box::new(StepExpr::S0)),
        next_s1: StepExpr::Const(0),
        flush: FlushRule::None,
    }
}

fn make_stateless_filter(cmp: CmpOp, thresh: i64) -> Transducer {
    Transducer {
        dir: ScanDir::L2R,
        init_s0: ScalarVal::Const(0),
        init_s1: ScalarVal::Const(0),
        step_emit: EmitRule::IfOne {
            cond: StepExpr::Cmp(cmp, Box::new(StepExpr::Item), Box::new(StepExpr::Const(thresh))),
            val: StepExpr::Item,
        },
        next_s0: StepExpr::Const(0),
        next_s1: StepExpr::Const(0),
        flush: FlushRule::None,
    }
}

fn make_rem_filter(m: i64, r: i64, eq: bool) -> Transducer {
    let rem_e = StepExpr::Bin(BinOp::RemEuclid, Box::new(StepExpr::Item), Box::new(StepExpr::Const(m)));
    let cmp = if eq { CmpOp::Eq } else { CmpOp::Ne };
    Transducer {
        dir: ScanDir::L2R,
        init_s0: ScalarVal::Const(0),
        init_s1: ScalarVal::Const(0),
        step_emit: EmitRule::IfOne {
            cond: StepExpr::Cmp(cmp, Box::new(rem_e), Box::new(StepExpr::Const(r))),
            val: StepExpr::Item,
        },
        next_s0: StepExpr::Const(0),
        next_s1: StepExpr::Const(0),
        flush: FlushRule::None,
    }
}

fn make_pair_euclid(k: i64) -> Transducer {
    Transducer {
        dir: ScanDir::L2R,
        init_s0: ScalarVal::Const(0),
        init_s1: ScalarVal::Const(0),
        step_emit: EmitRule::Pair(
            StepExpr::Bin(BinOp::DivEuclid, Box::new(StepExpr::Item), Box::new(StepExpr::Const(k))),
            StepExpr::Bin(BinOp::RemEuclid, Box::new(StepExpr::Item), Box::new(StepExpr::Const(k))),
        ),
        next_s0: StepExpr::Const(0),
        next_s1: StepExpr::Const(0),
        flush: FlushRule::None,
    }
}

fn make_escape_double(esc: i64) -> Transducer {
    Transducer {
        dir: ScanDir::L2R,
        init_s0: ScalarVal::Const(0),
        init_s1: ScalarVal::Const(0),
        step_emit: EmitRule::CondList {
            cond: StepExpr::Cmp(CmpOp::Eq, Box::new(StepExpr::Item), Box::new(StepExpr::Const(esc))),
            then_vals: vec![StepExpr::Const(esc), StepExpr::Item],
            else_vals: vec![StepExpr::Item],
        },
        next_s0: StepExpr::Const(0),
        next_s1: StepExpr::Const(0),
        flush: FlushRule::None,
    }
}

fn make_delim_fold(delim: i64, op: BinOp) -> Transducer {
    let is_d = StepExpr::Cmp(CmpOp::Eq, Box::new(StepExpr::Item), Box::new(StepExpr::Const(delim)));
    let next_s0 = StepExpr::If(
        Box::new(is_d.clone()),
        Box::new(StepExpr::Const(0)),
        Box::new(StepExpr::Bin(op, Box::new(StepExpr::S0), Box::new(StepExpr::Item))),
    );
    Transducer {
        dir: ScanDir::L2R,
        init_s0: ScalarVal::Const(0),
        init_s1: ScalarVal::Const(0),
        step_emit: EmitRule::IfOne { cond: is_d, val: StepExpr::S0 },
        next_s0,
        next_s1: StepExpr::Const(0),
        flush: FlushRule::IfNonEmpty(vec![StepExpr::S0]),
    }
}

fn make_range_shift_transducer(lo: i64, hi: i64, delta: i64, wrap: bool) -> Transducer {
    let ge_lo = StepExpr::Cmp(CmpOp::Ge, Box::new(StepExpr::Item), Box::new(StepExpr::Const(lo)));
    let le_hi = StepExpr::Cmp(CmpOp::Le, Box::new(StepExpr::Item), Box::new(StepExpr::Const(hi)));
    let in_rng = StepExpr::Bin(BinOp::BitAnd, Box::new(ge_lo), Box::new(le_hi));
    let shifted = if wrap {
        let span = hi - lo + 1;
        let off = StepExpr::Bin(BinOp::Add, Box::new(StepExpr::Bin(BinOp::Sub, Box::new(StepExpr::Item), Box::new(StepExpr::Const(lo)))), Box::new(StepExpr::Const(delta)));
        let rem = StepExpr::Bin(BinOp::RemEuclid, Box::new(off), Box::new(StepExpr::Const(span)));
        StepExpr::Bin(BinOp::Add, Box::new(rem), Box::new(StepExpr::Const(lo)))
    } else {
        StepExpr::Bin(BinOp::Add, Box::new(StepExpr::Item), Box::new(StepExpr::Const(delta)))
    };
    Transducer {
        dir: ScanDir::L2R,
        init_s0: ScalarVal::Const(0),
        init_s1: ScalarVal::Const(0),
        step_emit: EmitRule::One(StepExpr::If(Box::new(in_rng), Box::new(shifted), Box::new(StepExpr::Item))),
        next_s0: StepExpr::Const(0),
        next_s1: StepExpr::Const(0),
        flush: FlushRule::None,
    }
}

// Algebraic and data-driven single-stage generators.

fn gen_broadcast_ops(data: &[(Vec<i64>, Vec<i64>, Input, Vec<i64>)], filter_op: Option<BinOp>, extra_mods: &[i64]) -> Vec<SeqOp> {
    let mut ops = Vec::new();
    let mut add_c = BTreeSet::new();
    let mut sub_l_c = BTreeSet::new();
    let mut mul_c = BTreeSet::new();
    let mut xor_c = BTreeSet::new();
    let mut max_out = 0i64;
    let mut min_out = i64::MAX;

    for (xs, _, _, ys) in data {
        for &y in ys {
            if y > max_out { max_out = y; }
            if y < min_out { min_out = y; }
        }
        if xs.len() == ys.len() {
            for (&x, &y) in xs.iter().zip(ys.iter()) {
                if add_c.len() < 4 { add_c.insert(y.wrapping_sub(x)); }
                if sub_l_c.len() < 4 { sub_l_c.insert(x.wrapping_add(y)); }
                if xor_c.len() < 4 { xor_c.insert(x ^ y); }
                if x != 0 && y % x == 0 && mul_c.len() < 4 { mul_c.insert(y / x); }
            }
        }
    }

    let allow = |b: BinOp| -> bool { filter_op.map(|f| f == b).unwrap_or(true) };

    if allow(BinOp::Add) {
        for &c in &add_c {
            if c != 0 {
                ops.push(SeqOp::BroadcastScalar { op: BinOp::Add, rhs: ScalarVal::Const(c), swap: false });
            }
        }
    }
    if allow(BinOp::Sub) {
        for &c in &sub_l_c {
            ops.push(SeqOp::BroadcastScalar { op: BinOp::Sub, rhs: ScalarVal::Const(c), swap: true });
        }
        if min_out >= 0 {
            ops.push(SeqOp::BroadcastScalar { op: BinOp::Sub, rhs: ScalarVal::SeqMin, swap: false });
        }
    }
    if allow(BinOp::Mul) {
        for &c in &mul_c {
            if c != 1 {
                ops.push(SeqOp::BroadcastScalar { op: BinOp::Mul, rhs: ScalarVal::Const(c), swap: false });
            }
        }
    }
    if allow(BinOp::BitXor) {
        for &c in &xor_c {
            if c != 0 {
                ops.push(SeqOp::BroadcastScalar { op: BinOp::BitXor, rhs: ScalarVal::Const(c), swap: false });
            }
        }
    }
    let mut div_cands: Vec<i64> = Vec::new();
    for &em in extra_mods {
        if em >= 2 && em <= 1024 && !div_cands.contains(&em) {
            div_cands.push(em);
        }
    }
    if max_out >= 1 && max_out <= 1024 && !div_cands.contains(&(max_out + 1)) {
        div_cands.push(max_out + 1);
    }
    for d in [2i64, 3, 4, 5, 6, 7, 8, 9, 10, 12, 16, 26, 32, 64, 100, 256] {
        if !div_cands.contains(&d) {
            div_cands.push(d);
        }
    }
    for &d in &div_cands {
        if allow(BinOp::DivEuclid) {
            ops.push(SeqOp::BroadcastScalar { op: BinOp::DivEuclid, rhs: ScalarVal::Const(d), swap: false });
        }
        if allow(BinOp::RemEuclid) {
            ops.push(SeqOp::BroadcastScalar { op: BinOp::RemEuclid, rhs: ScalarVal::Const(d), swap: false });
        }
    }
    if min_out != i64::MAX && allow(BinOp::Max) {
        ops.push(SeqOp::BroadcastScalar { op: BinOp::Max, rhs: ScalarVal::Const(min_out), swap: false });
        if min_out != 0 {
            ops.push(SeqOp::BroadcastScalar { op: BinOp::Max, rhs: ScalarVal::Const(0), swap: false });
        }
    }
    if max_out > 0 && allow(BinOp::Min) {
        ops.push(SeqOp::BroadcastScalar { op: BinOp::Min, rhs: ScalarVal::Const(max_out), swap: false });
    }

    // Argument-driven & sequence-summary scalar broadcasts.
    let mut int_arg_indices = Vec::new();
    for (_, _, inp, _) in data {
        for i in 1..inp.argv.len().min(5) {
            if parse_i64_str(&inp.argv[i]).is_some() && !int_arg_indices.contains(&i) {
                int_arg_indices.push(i);
            }
        }
    }
    let all_bops = [BinOp::Add, BinOp::Sub, BinOp::Mul, BinOp::DivEuclid, BinOp::RemEuclid, BinOp::BitXor, BinOp::Min, BinOp::Max];
    for &ai in &int_arg_indices {
        for &bop in &all_bops {
            if allow(bop) {
                ops.push(SeqOp::BroadcastScalar { op: bop, rhs: ScalarVal::ArgInt(ai), swap: false });
                if matches!(bop, BinOp::Sub) {
                    ops.push(SeqOp::BroadcastScalar { op: bop, rhs: ScalarVal::ArgInt(ai), swap: true });
                }
            }
        }
    }
    for sv in [ScalarVal::SeqLen, ScalarVal::SeqFirst, ScalarVal::SeqLast, ScalarVal::SeqMin, ScalarVal::SeqMax, ScalarVal::SeqSum] {
        for &bop in &[BinOp::Add, BinOp::Sub, BinOp::Mul, BinOp::RemEuclid] {
            if allow(bop) {
                ops.push(SeqOp::BroadcastScalar { op: bop, rhs: sv.clone(), swap: false });
            }
        }
    }
    ops
}

fn gen_zip_ops(data: &[(Vec<i64>, Vec<i64>, Input, Vec<i64>)], has_aux: bool) -> Vec<SeqOp> {
    let mut ops = Vec::new();
    let bops = [BinOp::Add, BinOp::Sub, BinOp::Mul, BinOp::DivEuclid, BinOp::RemEuclid, BinOp::Min, BinOp::Max, BinOp::BitXor];
    if has_aux {
        let same_len_all = data.iter().all(|(x, a, _, _)| x.len() == a.len());
        let mode = if same_len_all { ZipMode::ExactOrEmpty } else { ZipMode::TruncMin };
        for &bop in &bops {
            ops.push(SeqOp::ZipStrict { op: bop, rhs: AuxSeqSource::SecondInput, mode });
            if mode == ZipMode::ExactOrEmpty {
                ops.push(SeqOp::ZipStrict { op: bop, rhs: AuxSeqSource::SecondInput, mode: ZipMode::TruncMin });
            }
        }
    }
    for &rhs in &[
        AuxSeqSource::Indices,
        AuxSeqSource::ReversedSelf,
        AuxSeqSource::ShiftedLeft(1),
        AuxSeqSource::ShiftedRight(1),
        AuxSeqSource::HalfSplit,
    ] {
        for &bop in &[BinOp::Add, BinOp::Sub, BinOp::Mul, BinOp::BitXor, BinOp::Min, BinOp::Max] {
            ops.push(SeqOp::ZipStrict { op: bop, rhs, mode: ZipMode::TruncMin });
        }
    }
    ops
}

fn gen_structural_ops(data: &[(Vec<i64>, Vec<i64>, Input, Vec<i64>)]) -> Vec<SeqOp> {
    let mut ops = vec![
        SeqOp::Reverse,
        SeqOp::SortAsc,
        SeqOp::SortDesc,
        SeqOp::UniqueGlobal,
        SeqOp::Stride { step: 2, offset: 0 },
        SeqOp::Stride { step: 2, offset: 1 },
        SeqOp::Stride { step: 3, offset: 0 },
    ];
    for k in 1..=3 {
        ops.push(SeqOp::Take(ScalarVal::Const(k)));
        ops.push(SeqOp::Drop(ScalarVal::Const(k)));
        ops.push(SeqOp::TakeRight(ScalarVal::Const(k)));
        ops.push(SeqOp::DropRight(ScalarVal::Const(k)));
        ops.push(SeqOp::RotateLeft(ScalarVal::Const(k)));
        ops.push(SeqOp::RotateRight(ScalarVal::Const(k)));
        ops.push(SeqOp::RepeatEach(ScalarVal::Const(k + 1)));
    }
    for (_, _, inp, _) in data {
        for i in 1..inp.argv.len().min(4) {
            if parse_i64_str(&inp.argv[i]).is_some() {
                ops.push(SeqOp::Take(ScalarVal::ArgInt(i)));
                ops.push(SeqOp::Drop(ScalarVal::ArgInt(i)));
                ops.push(SeqOp::TakeRight(ScalarVal::ArgInt(i)));
                ops.push(SeqOp::DropRight(ScalarVal::ArgInt(i)));
                ops.push(SeqOp::RotateLeft(ScalarVal::ArgInt(i)));
                ops.push(SeqOp::RotateRight(ScalarVal::ArgInt(i)));
                ops.push(SeqOp::RepeatEach(ScalarVal::ArgInt(i)));
                break;
            }
        }
    }
    if data.iter().all(|(_, _, _, y)| y.len() == 1) {
        for r in [
            ReduceOp::Sum, ReduceOp::Prod, ReduceOp::Min, ReduceOp::Max, ReduceOp::Len,
            ReduceOp::XorSum, ReduceOp::CountGt(0), ReduceOp::CountEq(0), ReduceOp::CountLt(0),
            ReduceOp::ArgMax, ReduceOp::ArgMin,
        ] {
            ops.push(SeqOp::Reduce(r));
        }
    }
    ops
}

fn solve_linear_rec_for_dir(data: &[(Vec<i64>, Vec<i64>, Input, Vec<i64>)], dir: ScanDir) -> Vec<SeqOp> {
    let mut ops = Vec::new();
    // Standard running ops.
    ops.push(SeqOp::Transduce(make_linear_rec(dir, 1, 1, 0, 0))); // running sum
    ops.push(SeqOp::Transduce(make_linear_rec(dir, -1, 1, 0, 0))); // alternating sum
    ops.push(SeqOp::Transduce(make_running_binop(dir, BinOp::Max)));
    ops.push(SeqOp::Transduce(make_running_binop(dir, BinOp::Min)));
    ops.push(SeqOp::Transduce(make_running_binop(dir, BinOp::BitXor)));
    ops.push(SeqOp::Transduce(make_running_binop(dir, BinOp::Mul)));

    // Closed-form 3x3 linear solve for y_t = a * y_{t-1} + b * x_t + c.
    let mut ata = vec![vec![0.0f64; 3]; 3];
    let mut aty = vec![0.0f64; 3];
    let mut sample_cnt = 0usize;
    let mut first_xy: Option<(i64, i64)> = None;

    for (xs, _, _, ys) in data {
        if xs.len() != ys.len() || xs.is_empty() {
            continue;
        }
        let n = xs.len();
        let x_at = |t: usize| -> i64 { if dir == ScanDir::L2R { xs[t] } else { xs[n - 1 - t] } };
        let y_at = |t: usize| -> i64 {
            match dir {
                ScanDir::L2R | ScanDir::R2LRevOrder => ys[t],
                ScanDir::R2LKeepOrder => ys[n - 1 - t],
            }
        };
        if first_xy.is_none() {
            first_xy = Some((x_at(0), y_at(0)));
        }
        for t in 1..n {
            let f = [y_at(t - 1) as f64, x_at(t) as f64, 1.0];
            let yt = y_at(t) as f64;
            for r in 0..3 {
                aty[r] += f[r] * yt;
                for c in 0..3 { ata[r][c] += f[r] * f[c]; }
            }
            sample_cnt += 1;
        }
    }
    if sample_cnt >= 3 {
        for i in 0..3 { ata[i][i] += 1e-9; }
        if let Some(sol) = solve_linear_system(ata, aty) {
            let a = sol[0].round() as i64;
            let b = sol[1].round() as i64;
            let c = sol[2].round() as i64;
            if (sol[0] - a as f64).abs() < 0.05 && (sol[1] - b as f64).abs() < 0.05 && (sol[2] - c as f64).abs() < 0.05 {
                let mut init = 0i64;
                if let Some((x0, y0)) = first_xy {
                    if a != 0 {
                        let rem = y0.wrapping_sub(b.wrapping_mul(x0)).wrapping_sub(c);
                        if rem % a == 0 {
                            init = rem / a;
                        }
                    }
                }
                ops.push(SeqOp::Transduce(make_linear_rec(dir, a, b, c, init)));
                if init != 0 {
                    ops.push(SeqOp::Transduce(make_linear_rec(dir, a, b, c, 0)));
                }
            }
        }
    }
    ops
}

fn solve_euclid_rec_for_dir(data: &[(Vec<i64>, Vec<i64>, Input, Vec<i64>)], dir: ScanDir, extra_mods: &[i64]) -> Vec<SeqOp> {
    let mut ops = Vec::new();
    let mut mods = BTreeSet::new();
    let mut max_y = 0i64;
    let mut min_y = i64::MAX;
    for &em in extra_mods {
        if em >= 2 && em <= 1024 {
            mods.insert(em);
        }
    }
    for (_, _, inp, ys) in data {
        for &y in ys {
            if y > max_y { max_y = y; }
            if y < min_y { min_y = y; }
        }
        for i in 1..inp.argv.len().min(4) {
            if let Some(v) = parse_i64_str(&inp.argv[i]) {
                if v >= 2 && v <= 1024 { mods.insert(v); }
            }
        }
    }
    if min_y >= 0 && max_y >= 1 && max_y <= 512 {
        mods.insert(max_y + 1);
        mods.insert(max_y + 2);
    }
    for m in [2, 3, 4, 5, 7, 8, 10, 11, 13, 16, 26, 256] {
        if m > max_y { mods.insert(m); }
    }
    for &m in &mods {
        for &(a, b) in &[(1, 1), (2, 1), (3, 1), (1, -1), (-1, 1), (1, 2)] {
            ops.push(SeqOp::Transduce(make_euclid_rec(dir, a, b, 0, m, 0)));
            // Also try non-zero constant shift c inferred from first step y_0 - b*x_0 (rem m).
            if let Some((xs, _, _, ys)) = data.iter().find(|(x, _, _, y)| !x.is_empty() && x.len() == y.len()) {
                let n = xs.len();
                let x0 = if dir == ScanDir::L2R { xs[0] } else { xs[n - 1] };
                let y0 = match dir {
                    ScanDir::L2R | ScanDir::R2LRevOrder => ys[0],
                    ScanDir::R2LKeepOrder => ys[n - 1],
                };
                let c = safe_rem_euclid(y0.wrapping_sub(b.wrapping_mul(x0)), m);
                if c != 0 {
                    ops.push(SeqOp::Transduce(make_euclid_rec(dir, a, b, c, m, 0)));
                    ops.push(SeqOp::Transduce(make_euclid_rec(dir, a, b, 0, m, c)));
                }
            }
        }
        ops.push(SeqOp::Transduce(make_carry_euclid(dir, m, false)));
        ops.push(SeqOp::Transduce(make_carry_euclid(dir, m, true)));
    }
    // Rolling stateful modular fold emitting a single final checksum via EmitRule::None + FlushRule::One!
    if data.iter().all(|(_, _, _, y)| y.len() == 1) {
        for &m in &mods {
            for &a in &[1i64, 2, 3, 5, 7, 31] {
                let next = StepExpr::Bin(
                    BinOp::RemEuclid,
                    Box::new(StepExpr::Bin(
                        BinOp::Add,
                        Box::new(StepExpr::Bin(BinOp::Mul, Box::new(StepExpr::Const(a)), Box::new(StepExpr::S0))),
                        Box::new(StepExpr::Item),
                    )),
                    Box::new(StepExpr::Const(m)),
                );
                ops.push(SeqOp::Transduce(Transducer {
                    dir,
                    init_s0: ScalarVal::Const(0),
                    init_s1: ScalarVal::Const(0),
                    step_emit: EmitRule::None,
                    next_s0: next,
                    next_s1: StepExpr::Const(0),
                    flush: FlushRule::One(StepExpr::S0),
                }));
            }
        }
    }
    // Arg-parameterized modular rolling scan: (s0 + item).rem_euclid(argv[i])!
    if let Some((_, _, inp, _)) = data.first() {
        for ai in 1..inp.argv.len().min(4) {
            if parse_i64_str(&inp.argv[ai]).is_some() {
                let next = StepExpr::Bin(
                    BinOp::RemEuclid,
                    Box::new(StepExpr::Bin(BinOp::Add, Box::new(StepExpr::S0), Box::new(StepExpr::Item))),
                    Box::new(StepExpr::ArgInt(ai)),
                );
                ops.push(SeqOp::Transduce(Transducer {
                    dir,
                    init_s0: ScalarVal::Const(0),
                    init_s1: ScalarVal::Const(0),
                    step_emit: EmitRule::One(next.clone()),
                    next_s0: next,
                    next_s1: StepExpr::Const(0),
                    flush: FlushRule::None,
                }));
            }
        }
    }
    ops
}

fn solve_clamp_rec_for_dir(data: &[(Vec<i64>, Vec<i64>, Input, Vec<i64>)], dir: ScanDir) -> Vec<SeqOp> {
    let mut ops = Vec::new();
    let mut min_y = i64::MAX;
    let mut max_y = i64::MIN;
    let mut deltas = BTreeSet::new();
    deltas.insert(0i64);

    for (xs, _, _, ys) in data {
        for &y in ys {
            if y < min_y { min_y = y; }
            if y > max_y { max_y = y; }
        }
        if xs.len() == ys.len() && xs.len() >= 2 {
            let n = xs.len();
            let x_at = |t: usize| -> i64 { if dir == ScanDir::L2R { xs[t] } else { xs[n - 1 - t] } };
            let y_at = |t: usize| -> i64 {
                match dir {
                    ScanDir::L2R | ScanDir::R2LRevOrder => ys[t],
                    ScanDir::R2LKeepOrder => ys[n - 1 - t],
                }
            };
            for t in 1..n {
                let d = y_at(t).wrapping_sub(y_at(t - 1)).wrapping_sub(x_at(t));
                if d.abs() <= 32 && deltas.len() < 8 {
                    deltas.insert(d);
                }
            }
        }
    }
    if min_y <= max_y {
        let mut los = vec![0i64];
        if min_y != 0 && min_y.abs() <= 256 { los.push(min_y); }
        let mut his: Vec<Option<i64>> = vec![None];
        if max_y > 0 && max_y <= 1024 { his.push(Some(max_y)); }
        for &d in &deltas {
            for &lo in &los {
                for &hi in &his {
                    if let Some(h) = hi {
                        if h < lo { continue; }
                    }
                    ops.push(SeqOp::Transduce(make_clamp_rec(dir, d, lo, hi, lo.max(0))));
                }
            }
        }
    }
    ops
}

fn gen_lag_and_window_ops(data: &[(Vec<i64>, Vec<i64>, Input, Vec<i64>)], extra_mods: &[i64]) -> Vec<SeqOp> {
    let mut ops = Vec::new();
    for &bop in &[BinOp::Sub, BinOp::Add, BinOp::BitXor, BinOp::Min, BinOp::Max] {
        ops.push(SeqOp::Transduce(make_lag1_transducer(bop, false)));
        ops.push(SeqOp::Transduce(make_lag1_transducer(bop, true)));
    }
    // Modular adjacent-element transducers (both length n-1 and zero-based length n) using data-derived moduli!
    let mut mods = BTreeSet::new();
    for &em in extra_mods {
        if em >= 2 && em <= 512 { mods.insert(em); }
    }
    let mut max_y = 0i64;
    let mut min_y = i64::MAX;
    for (_, _, _, ys) in data {
        for &y in ys {
            if y > max_y { max_y = y; }
            if y < min_y { min_y = y; }
        }
    }
    if min_y >= 0 && max_y >= 1 && max_y <= 128 {
        mods.insert(max_y + 1);
    }
    for &m in &mods {
        for &bop in &[BinOp::Add, BinOp::Sub] {
            let fwd = StepExpr::Bin(
                BinOp::RemEuclid,
                Box::new(StepExpr::Bin(bop, Box::new(StepExpr::Item), Box::new(StepExpr::S0))),
                Box::new(StepExpr::Const(m)),
            );
            for zb in [false, true] {
                let emit = if zb {
                    EmitRule::One(fwd.clone())
                } else {
                    EmitRule::IfOne {
                        cond: StepExpr::Cmp(CmpOp::Gt, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(0))),
                        val: fwd.clone(),
                    }
                };
                ops.push(SeqOp::Transduce(Transducer {
                    dir: ScanDir::L2R,
                    init_s0: ScalarVal::Const(0),
                    init_s1: ScalarVal::Const(0),
                    step_emit: emit,
                    next_s0: StepExpr::Item,
                    next_s1: StepExpr::S0,
                    flush: FlushRule::None,
                }));
            }
        }
        // Also reversed order (prev - item) rem m
        let rev_sub = StepExpr::Bin(
            BinOp::RemEuclid,
            Box::new(StepExpr::Bin(BinOp::Sub, Box::new(StepExpr::S0), Box::new(StepExpr::Item))),
            Box::new(StepExpr::Const(m)),
        );
        ops.push(SeqOp::Transduce(Transducer {
            dir: ScanDir::L2R,
            init_s0: ScalarVal::Const(0),
            init_s1: ScalarVal::Const(0),
            step_emit: EmitRule::IfOne {
                cond: StepExpr::Cmp(CmpOp::Gt, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(0))),
                val: rev_sub,
            },
            next_s0: StepExpr::Item,
            next_s1: StepExpr::S0,
            flush: FlushRule::None,
        }));
    }
    // Adjacent comparison transducers (0/1 for ==, !=, >, < on adjacent pairs)
    for &cmp in &[CmpOp::Eq, CmpOp::Ne, CmpOp::Gt, CmpOp::Lt] {
        let ce = StepExpr::Cmp(cmp, Box::new(StepExpr::Item), Box::new(StepExpr::S0));
        ops.push(SeqOp::Transduce(Transducer {
            dir: ScanDir::L2R,
            init_s0: ScalarVal::Const(0),
            init_s1: ScalarVal::Const(0),
            step_emit: EmitRule::IfOne {
                cond: StepExpr::Cmp(CmpOp::Gt, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(0))),
                val: ce,
            },
            next_s0: StepExpr::Item,
            next_s1: StepExpr::S0,
            flush: FlushRule::None,
        }));
    }
    // Moving average of 2: (item + prev) div_euclid 2, and adjacent abs-diff |item - prev|
    let avg2 = StepExpr::Bin(
        BinOp::DivEuclid,
        Box::new(StepExpr::Bin(BinOp::Add, Box::new(StepExpr::Item), Box::new(StepExpr::S0))),
        Box::new(StepExpr::Const(2)),
    );
    ops.push(SeqOp::Transduce(Transducer {
        dir: ScanDir::L2R,
        init_s0: ScalarVal::Const(0),
        init_s1: ScalarVal::Const(0),
        step_emit: EmitRule::IfOne {
            cond: StepExpr::Cmp(CmpOp::Gt, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(0))),
            val: avg2,
        },
        next_s0: StepExpr::Item,
        next_s1: StepExpr::Const(0),
        flush: FlushRule::None,
    }));
    let abs_diff = StepExpr::Abs(Box::new(StepExpr::Bin(BinOp::Sub, Box::new(StepExpr::Item), Box::new(StepExpr::S0))));
    ops.push(SeqOp::Transduce(Transducer {
        dir: ScanDir::L2R,
        init_s0: ScalarVal::Const(0),
        init_s1: ScalarVal::Const(0),
        step_emit: EmitRule::IfOne {
            cond: StepExpr::Cmp(CmpOp::Gt, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(0))),
            val: abs_diff,
        },
        next_s0: StepExpr::Item,
        next_s1: StepExpr::Const(0),
        flush: FlushRule::None,
    }));
    // Alternating sign (+/- item)
    ops.push(SeqOp::Transduce(Transducer {
        dir: ScanDir::L2R,
        init_s0: ScalarVal::Const(0),
        init_s1: ScalarVal::Const(0),
        step_emit: EmitRule::One(StepExpr::If(
            Box::new(StepExpr::S0),
            Box::new(StepExpr::Neg(Box::new(StepExpr::Item))),
            Box::new(StepExpr::Item),
        )),
        next_s0: StepExpr::Not01(Box::new(StepExpr::S0)),
        next_s1: StepExpr::Const(0),
        flush: FlushRule::None,
    }));
    ops
}

fn gen_filter_ops(data: &[(Vec<i64>, Vec<i64>, Input, Vec<i64>)]) -> Vec<SeqOp> {
    let mut ops = vec![
        SeqOp::Transduce(make_dedup_adj()),
        SeqOp::Transduce(make_running_record_filter(CmpOp::Gt)),
        SeqOp::Transduce(make_running_record_filter(CmpOp::Ge)),
        SeqOp::Transduce(make_running_record_filter(CmpOp::Lt)),
        SeqOp::Transduce(make_running_record_filter(CmpOp::Le)),
    ];

    let mut kept = BTreeSet::new();
    let mut dropped = BTreeSet::new();
    for (xs, _, _, ys) in data {
        if let Some(mask) = align_subsequence_mask(xs, ys) {
            for (&x, &m) in xs.iter().zip(mask.iter()) {
                if m > 0.5 { kept.insert(x); } else { dropped.insert(x); }
            }
        }
    }
    let mut thresh = BTreeSet::new();
    thresh.insert(0i64);
    if let Some(&v) = kept.iter().next() { thresh.insert(v); }
    if let Some(&v) = kept.iter().next_back() { thresh.insert(v); }
    if let Some(&v) = dropped.iter().next() { thresh.insert(v); }
    if let Some(&v) = dropped.iter().next_back() { thresh.insert(v); }
    for &t in &thresh {
        for &cmp in &[CmpOp::Gt, CmpOp::Ge, CmpOp::Lt, CmpOp::Le, CmpOp::Ne, CmpOp::Eq] {
            ops.push(SeqOp::Transduce(make_stateless_filter(cmp, t)));
        }
    }
    for m in [2i64, 3, 4, 5] {
        for r in 0..m {
            ops.push(SeqOp::Transduce(make_rem_filter(m, r, true)));
            ops.push(SeqOp::Transduce(make_rem_filter(m, r, false)));
        }
    }
    ops
}

fn gen_multi_emit_ops(data: &[(Vec<i64>, Vec<i64>, Input, Vec<i64>)]) -> Vec<SeqOp> {
    let mut ops = vec![
        SeqOp::Transduce(make_rle(true)),
        SeqOp::Transduce(make_rle(false)),
        SeqOp::Transduce(make_rld(true)),
        SeqOp::Transduce(make_rld(false)),
    ];

    // Check PairEuclid(k): out.len() == 2 * in.len(), x = q * k + r
    let mut pair_ks = BTreeSet::new();
    for (xs, _, _, ys) in data {
        if ys.len() == xs.len() * 2 {
            for i in 0..xs.len() {
                let q = ys[2 * i];
                let r = ys[2 * i + 1];
                if q != 0 {
                    let num = xs[i].wrapping_sub(r);
                    if num % q == 0 {
                        let k = num / q;
                        if k >= 2 && k <= 1024 {
                            pair_ks.insert(k);
                        }
                    }
                }
            }
        }
    }
    for &k in &pair_ks {
        ops.push(SeqOp::Transduce(make_pair_euclid(k)));
    }

    // Check escape doubling and delimiter-triggered fold.
    let mut cand_delims = BTreeSet::new();
    cand_delims.insert(0i64);
    for (xs, _, _, ys) in data {
        if ys.len() > xs.len() {
            for w in ys.windows(2) {
                if w[0] == w[1] && cand_delims.len() < 8 {
                    cand_delims.insert(w[0]);
                }
            }
        } else if ys.len() < xs.len() {
            for &x in xs {
                if cand_delims.len() < 8 {
                    cand_delims.insert(x);
                }
            }
        }
    }
    for &d in &cand_delims {
        ops.push(SeqOp::Transduce(make_escape_double(d)));
        ops.push(SeqOp::Transduce(make_delim_fold(d, BinOp::Add)));
        ops.push(SeqOp::Transduce(make_delim_fold(d, BinOp::Max)));
    }
    ops
}

fn gen_byte_range_ops(data: &[(Vec<i64>, Vec<i64>, Input, Vec<i64>)]) -> Vec<SeqOp> {
    let mut ops = Vec::new();
    let mut changed: Vec<(i64, i64)> = Vec::new();
    let mut unchanged = BTreeSet::new();
    for (xs, _, _, ys) in data {
        if xs.len() == ys.len() {
            for (&x, &y) in xs.iter().zip(ys.iter()) {
                if x != y {
                    changed.push((x, y));
                } else {
                    unchanged.insert(x);
                }
            }
        }
    }
    if changed.is_empty() {
        return ops;
    }
    let min_x = changed.iter().map(|&(x, _)| x).min().unwrap_or(0);
    let max_x = changed.iter().map(|&(x, _)| x).max().unwrap_or(0);
    // Try both observed bounds and standard contiguous ASCII bounds if they enclose changed bytes cleanly.
    let mut ranges = vec![(min_x, max_x)];
    if min_x >= 97 && max_x <= 122 && !unchanged.iter().any(|&u| u >= 97 && u <= 122) {
        ranges.push((97, 122));
    }
    if min_x >= 65 && max_x <= 90 && !unchanged.iter().any(|&u| u >= 65 && u <= 90) {
        ranges.push((65, 90));
    }
    if min_x >= 48 && max_x <= 57 && !unchanged.iter().any(|&u| u >= 48 && u <= 57) {
        ranges.push((48, 57));
    }
    let d0 = changed[0].1.wrapping_sub(changed[0].0);
    for &(lo, hi) in &ranges {
        if hi < lo { continue; }
        let span = hi - lo + 1;
        let d_wrap = safe_rem_euclid(d0, span);
        ops.push(SeqOp::Transduce(make_range_shift_transducer(lo, hi, d0, false)));
        if span >= 2 && d_wrap != 0 {
            ops.push(SeqOp::Transduce(make_range_shift_transducer(lo, hi, d_wrap, true)));
        }
    }
    ops
}

fn infer_data_moduli(data: &[(Vec<i64>, Vec<i64>, Input, Vec<i64>)], extra_mods: &[i64]) -> Vec<i64> {
    let mut mods = BTreeSet::new();
    for &em in extra_mods {
        if em >= 2 && em <= 128 {
            mods.insert(em);
        }
    }
    let mut min_y = i64::MAX;
    let mut max_y = i64::MIN;
    let mut min_x = i64::MAX;
    let mut max_x = i64::MIN;
    for (xs, _, _, ys) in data {
        for &y in ys {
            if y < min_y { min_y = y; }
            if y > max_y { max_y = y; }
        }
        for &x in xs {
            if x < min_x { min_x = x; }
            if x > max_x { max_x = x; }
        }
    }
    if min_y >= 0 && max_y >= 1 && max_y <= 64 {
        mods.insert(max_y + 1);
    }
    if min_x >= 0 && max_x >= 1 && max_x <= 64 && min_y >= 0 && max_y <= max_x {
        mods.insert(max_x + 1);
    }
    mods.into_iter().take(4).collect()
}

fn make_rem_expr(e: StepExpr, m: i64) -> StepExpr {
    StepExpr::Bin(BinOp::RemEuclid, Box::new(e), Box::new(StepExpr::Const(m)))
}

fn make_seq_rel_expr(offset: i32, pad_mode: PadMode) -> StepExpr {
    if offset == 0 {
        StepExpr::Item
    } else {
        StepExpr::SeqRel { offset, pad_mode }
    }
}

fn build_linear_step_expr(taps: &[(i32, i64)], bias: i64, pad_mode: PadMode, div_opt: Option<i64>, rem_opt: Option<i64>) -> StepExpr {
    let mut acc: Option<StepExpr> = None;
    for &(off, w) in taps {
        if w == 0 { continue; }
        let base = make_seq_rel_expr(off, pad_mode);
        let term = if w == 1 {
            base
        } else if w == -1 {
            StepExpr::Neg(Box::new(base))
        } else {
            StepExpr::Bin(BinOp::Mul, Box::new(StepExpr::Const(w)), Box::new(base))
        };
        acc = Some(match acc {
            None => term,
            Some(prev) => {
                if w == -1 {
                    StepExpr::Bin(BinOp::Sub, Box::new(prev), Box::new(make_seq_rel_expr(off, pad_mode)))
                } else {
                    StepExpr::Bin(BinOp::Add, Box::new(prev), Box::new(term))
                }
            }
        });
    }
    let mut expr = match acc {
        None => StepExpr::Const(bias),
        Some(a) => {
            if bias == 0 {
                a
            } else if bias > 0 {
                StepExpr::Bin(BinOp::Add, Box::new(a), Box::new(StepExpr::Const(bias)))
            } else {
                StepExpr::Bin(BinOp::Sub, Box::new(a), Box::new(StepExpr::Const(-bias)))
            }
        }
    };
    if let Some(d) = div_opt {
        if d > 1 {
            expr = StepExpr::Bin(BinOp::DivEuclid, Box::new(expr), Box::new(StepExpr::Const(d)));
        }
    }
    if let Some(m) = rem_opt {
        if m >= 2 {
            expr = make_rem_expr(expr, m);
        }
    }
    expr
}

// ============================================================================
// Capability 1: Conditional Branching State Machines & Mealy State-Merging
// ============================================================================

fn collect_candidate_step_preds(seqs: &[&[i64]], dir: ScanDir) -> Vec<StepExpr> {
    let mut uniq_x = BTreeSet::new();
    for s in seqs {
        for &v in *s {
            uniq_x.insert(v);
        }
    }
    let uvec: Vec<i64> = uniq_x.into_iter().collect();
    let thresholds: Vec<i64> = if uvec.len() <= 18 {
        uvec.clone()
    } else {
        let mut t = Vec::new();
        let step = (uvec.len() - 1) as f64 / 15.0;
        for k in 0..16 {
            let idx = ((k as f64) * step).round() as usize;
            let v = uvec[idx.min(uvec.len() - 1)];
            if !t.contains(&v) { t.push(v); }
        }
        t
    };

    let mut preds = Vec::new();
    let _ = dir;
    for &t in &thresholds {
        preds.push(StepExpr::Cmp(CmpOp::Ge, Box::new(StepExpr::Item), Box::new(StepExpr::Const(t))));
        preds.push(StepExpr::Cmp(CmpOp::Le, Box::new(StepExpr::Item), Box::new(StepExpr::Const(t))));
        preds.push(StepExpr::Cmp(CmpOp::Eq, Box::new(StepExpr::Item), Box::new(StepExpr::Const(t))));
        preds.push(StepExpr::Cmp(CmpOp::Ne, Box::new(StepExpr::Item), Box::new(StepExpr::Const(t))));
    }
    let prev1 = StepExpr::SeqRel { offset: -1, pad_mode: PadMode::Const(0) };
    let idx_gt0 = StepExpr::Cmp(CmpOp::Gt, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(0)));
    for &cmp in &[CmpOp::Gt, CmpOp::Ge, CmpOp::Lt, CmpOp::Le, CmpOp::Eq, CmpOp::Ne] {
        let c_raw = StepExpr::Cmp(cmp, Box::new(StepExpr::Item), Box::new(prev1.clone()));
        preds.push(c_raw.clone());
        preds.push(StepExpr::Bin(BinOp::Mul, Box::new(idx_gt0.clone()), Box::new(c_raw)));
    }
    for m in [2i64, 3] {
        for r in 0..m {
            preds.push(StepExpr::Cmp(CmpOp::Eq, Box::new(make_rem_expr(StepExpr::Item, m)), Box::new(StepExpr::Const(r))));
        }
    }
    for k in [2i64, 3, 4] {
        for r in 0..k {
            preds.push(StepExpr::Cmp(CmpOp::Eq, Box::new(make_rem_expr(StepExpr::Idx, k)), Box::new(StepExpr::Const(r))));
        }
    }
    preds
}

fn collect_elementary_output_rules(
    seqs: &[(&[i64], &[i64])],
    dir: ScanDir,
    mods: &[i64],
) -> Vec<StepExpr> {
    let mut rules: Vec<StepExpr> = vec![
        StepExpr::Item,
        StepExpr::Neg(Box::new(StepExpr::Item)),
    ];
    let push_u = |e: StepExpr, dst: &mut Vec<StepExpr>| {
        if !dst.contains(&e) {
            dst.push(e);
        }
    };

    let mut freq_y: BTreeMap<i64, usize> = BTreeMap::new();
    let mut freq_diff: BTreeMap<i64, usize> = BTreeMap::new();
    let mut freq_sum: BTreeMap<i64, usize> = BTreeMap::new();
    let mut freq_xor: BTreeMap<i64, usize> = BTreeMap::new();
    let mut freq_aff: BTreeMap<(i64, i64), usize> = BTreeMap::new();
    let mut freq_mod_d: BTreeMap<(i64, i64), usize> = BTreeMap::new();
    let mut freq_mod_ref: BTreeMap<(i64, i64), usize> = BTreeMap::new();
    let mut freq_mod_aff: BTreeMap<(i64, i64, i64), usize> = BTreeMap::new();

    for &(xs, ys) in seqs {
        let n = xs.len();
        for si in 0..n {
            let p = if dir == ScanDir::L2R { si } else { n - 1 - si };
            let x = xs[p];
            let y = ys[p];
            *freq_y.entry(y).or_insert(0) += 1;
            let d = y.wrapping_sub(x);
            if d != 0 { *freq_diff.entry(d).or_insert(0) += 1; }
            *freq_sum.entry(x.wrapping_add(y)).or_insert(0) += 1;
            let xr = x ^ y;
            if xr != 0 { *freq_xor.entry(xr).or_insert(0) += 1; }
            for &a in &[-2i64, 2, 3] {
                let b = y.wrapping_sub(a.wrapping_mul(x));
                if b.abs() <= 64 {
                    *freq_aff.entry((a, b)).or_insert(0) += 1;
                }
            }
            for &m in mods {
                if y >= 0 && y < m {
                    let md = safe_rem_euclid(y.wrapping_sub(x), m);
                    if md != 0 { *freq_mod_d.entry((m, md)).or_insert(0) += 1; }
                    let mr = safe_rem_euclid(x.wrapping_add(y), m);
                    *freq_mod_ref.entry((m, mr)).or_insert(0) += 1;
                    for &a in &[2i64, 3] {
                        let mb = safe_rem_euclid(y.wrapping_sub(a.wrapping_mul(x)), m);
                        *freq_mod_aff.entry((m, a, mb)).or_insert(0) += 1;
                    }
                }
            }
        }
    }

    let top_k = |m: BTreeMap<i64, usize>, k: usize| -> Vec<i64> {
        let mut v: Vec<(i64, usize)> = m.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        v.into_iter().take(k).map(|(val, _)| val).collect()
    };

    for c in top_k(freq_y, 4) {
        push_u(StepExpr::Const(c), &mut rules);
    }
    for d in top_k(freq_diff, 6) {
        push_u(StepExpr::Bin(BinOp::Add, Box::new(StepExpr::Item), Box::new(StepExpr::Const(d))), &mut rules);
    }
    for s in top_k(freq_sum, 4) {
        push_u(StepExpr::Bin(BinOp::Sub, Box::new(StepExpr::Const(s)), Box::new(StepExpr::Item)), &mut rules);
    }
    for xr in top_k(freq_xor, 3) {
        push_u(StepExpr::Bin(BinOp::BitXor, Box::new(StepExpr::Item), Box::new(StepExpr::Const(xr))), &mut rules);
    }
    {
        let mut v: Vec<((i64, i64), usize)> = freq_aff.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        for ((a, b), _) in v.into_iter().take(5) {
            let ax = StepExpr::Bin(BinOp::Mul, Box::new(StepExpr::Const(a)), Box::new(StepExpr::Item));
            let e = if b == 0 { ax } else { StepExpr::Bin(BinOp::Add, Box::new(ax), Box::new(StepExpr::Const(b))) };
            push_u(e, &mut rules);
        }
    }
    {
        let mut v: Vec<((i64, i64), usize)> = freq_mod_d.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        for ((m, d), _) in v.into_iter().take(8) {
            let e = make_rem_expr(StepExpr::Bin(BinOp::Add, Box::new(StepExpr::Item), Box::new(StepExpr::Const(d))), m);
            push_u(e, &mut rules);
        }
    }
    {
        let mut v: Vec<((i64, i64), usize)> = freq_mod_ref.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        for ((m, r), _) in v.into_iter().take(6) {
            let e = make_rem_expr(StepExpr::Bin(BinOp::Sub, Box::new(StepExpr::Const(r)), Box::new(StepExpr::Item)), m);
            push_u(e, &mut rules);
        }
    }
    {
        let mut v: Vec<((i64, i64, i64), usize)> = freq_mod_aff.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        for ((m, a, b), _) in v.into_iter().take(6) {
            let ax = StepExpr::Bin(BinOp::Mul, Box::new(StepExpr::Const(a)), Box::new(StepExpr::Item));
            let inner = if b == 0 { ax } else { StepExpr::Bin(BinOp::Add, Box::new(ax), Box::new(StepExpr::Const(b))) };
            push_u(make_rem_expr(inner, m), &mut rules);
        }
    }
    // Lag-1 rules for state-switched local transforms.
    let prev1 = StepExpr::SeqRel { offset: -1, pad_mode: PadMode::Const(0) };
    push_u(prev1.clone(), &mut rules);
    for &bop in &[BinOp::Add, BinOp::Sub, BinOp::BitXor, BinOp::Max, BinOp::Min] {
        push_u(StepExpr::Bin(bop, Box::new(StepExpr::Item), Box::new(prev1.clone())), &mut rules);
    }
    for &m in mods.iter().take(2) {
        push_u(make_rem_expr(StepExpr::Bin(BinOp::Add, Box::new(StepExpr::Item), Box::new(prev1.clone())), m), &mut rules);
        push_u(make_rem_expr(StepExpr::Bin(BinOp::Sub, Box::new(StepExpr::Item), Box::new(prev1.clone())), m), &mut rules);
    }
    rules
}

fn synth_mealy_state_merging(
    data: &[(Vec<i64>, Vec<i64>, Input, Vec<i64>)],
    dir: ScanDir,
) -> Option<MealyMachine> {
    let mut min_x = i64::MAX;
    let mut max_x = i64::MIN;
    let mut tot_steps = 0usize;
    for (xs, _, _, ys) in data {
        if xs.len() != ys.len() { return None; }
        tot_steps += xs.len();
        for &x in xs {
            if x < min_x { min_x = x; }
            if x > max_x { max_x = x; }
        }
    }
    if tot_steps < 8 || min_x > max_x {
        return None;
    }
    let span_i = max_x - min_x + 1;
    if span_i < 2 || span_i > 12 {
        return None;
    }
    let alpha_size = span_i as usize;

    // Build deterministic Prefix Tree Acceptor (PTA).
    let mut pta_next: Vec<Vec<Option<(usize, i64)>>> = vec![vec![None; alpha_size]];
    let mut pta_visits: Vec<usize> = vec![0];
    for (xs, _, _, ys) in data {
        let n = xs.len();
        let mut cur = 0usize;
        pta_visits[0] += 1;
        for si in 0..n {
            let p = if dir == ScanDir::L2R { si } else { n - 1 - si };
            let sym = (xs[p] - min_x) as usize;
            let y = ys[p];
            if let Some((nxt, old_y)) = pta_next[cur][sym] {
                if old_y != y {
                    return None; // Non-deterministic on exact prefix!
                }
                cur = nxt;
                pta_visits[cur] += 1;
            } else {
                let nid = pta_next.len();
                if nid >= 512 {
                    return None;
                }
                pta_next.push(vec![None; alpha_size]);
                pta_visits.push(1);
                pta_next[cur][sym] = Some((nid, y));
                cur = nid;
            }
        }
    }
    let n_nodes = pta_next.len();
    if n_nodes <= 2 {
        return None;
    }

    // Union-Find helpers for deterministic Mealy compatibility merge (RPNI / Blue-Fringe).
    let find_rep = |par: &[usize], mut x: usize| -> usize {
        while par[x] != x {
            x = par[x];
        }
        x
    };

    let try_merge = |par_in: &[usize],
                     trans_in: &[Vec<Option<(usize, i64)>>],
                     a: usize,
                     b: usize| -> Option<(Vec<usize>, Vec<Vec<Option<(usize, i64)>>>, usize)> {
        let mut par = par_in.to_vec();
        let mut trans = trans_in.to_vec();
        let mut queue = VecDeque::new();
        queue.push_back((a, b));
        let mut shared_hits = 0usize;

        while let Some((u0, v0)) = queue.pop_front() {
            let ru = find_rep(&par, u0);
            let rv = find_rep(&par, v0);
            if ru == rv {
                continue;
            }
            // Keep lower-index canonical state as representative.
            let (keep, drop) = if ru < rv { (ru, rv) } else { (rv, ru) };
            par[drop] = keep;
            for sym in 0..alpha_size {
                match (trans[keep][sym], trans[drop][sym]) {
                    (Some((nk, yk)), Some((nd, yd))) => {
                        if yk != yd {
                            return None; // Output conflict!
                        }
                        shared_hits += 1;
                        queue.push_back((nk, nd));
                    }
                    (None, Some((nd, yd))) => {
                        trans[keep][sym] = Some((nd, yd));
                    }
                    _ => {}
                }
            }
        }
        Some((par, trans, shared_hits))
    };

    let mut par: Vec<usize> = (0..n_nodes).collect();
    let mut trans = pta_next.clone();
    let mut red: Vec<usize> = vec![0];

    // Process nodes in BFS order (sorted by descending support at each level).
    let mut bfs_order = Vec::with_capacity(n_nodes);
    let mut seen = vec![false; n_nodes];
    let mut q = VecDeque::new();
    q.push_back(0usize);
    seen[0] = true;
    while let Some(u) = q.pop_front() {
        bfs_order.push(u);
        let mut kids: Vec<usize> = pta_next[u].iter().filter_map(|e| e.map(|(k, _)| k)).collect();
        kids.sort_by(|a, b| pta_visits[*b].cmp(&pta_visits[*a]));
        for k in kids {
            if !seen[k] {
                seen[k] = true;
                q.push_back(k);
            }
        }
    }

    for &node in &bfs_order {
        let rnode = find_rep(&par, node);
        if red.iter().any(|&r| find_rep(&par, r) == rnode) {
            continue;
        }
        let mut best_merge: Option<(Vec<usize>, Vec<Vec<Option<(usize, i64)>>>, usize)> = None;
        for &rc in &red {
            let rc_rep = find_rep(&par, rc);
            if let Some(res) = try_merge(&par, &trans, rc_rep, rnode) {
                let take = match &best_merge {
                    None => true,
                    Some((_, _, bh)) => res.2 > *bh,
                };
                if take {
                    best_merge = Some(res);
                }
            }
        }
        if let Some((np, nt, _)) = best_merge {
            par = np;
            trans = nt;
        } else {
            red.push(rnode);
            if red.len() > 6 {
                return None;
            }
        }
    }

    // Deduplicate final canonical state representatives.
    let mut canon: Vec<usize> = Vec::new();
    for &r in &red {
        let rep = find_rep(&par, r);
        if !canon.contains(&rep) {
            canon.push(rep);
        }
    }
    let n_states = canon.len();
    if n_states < 2 || n_states > 6 {
        return None;
    }

    let state_idx_of = |node: usize| -> usize {
        let rep = find_rep(&par, node);
        canon.iter().position(|&c| c == rep).unwrap_or(0)
    };

    let mut next_state = vec![0u8; n_states * alpha_size];
    let mut out_val = vec![0i64; n_states * alpha_size];
    let mut observed = 0usize;
    for (si, &rep) in canon.iter().enumerate() {
        let mut default_y = 0i64;
        for sym in 0..alpha_size {
            if let Some((_, y)) = trans[rep][sym] {
                default_y = y;
                break;
            }
        }
        for sym in 0..alpha_size {
            let k = si * alpha_size + sym;
            if let Some((nxt, y)) = trans[rep][sym] {
                next_state[k] = state_idx_of(nxt) as u8;
                out_val[k] = y;
                observed += 1;
            } else {
                next_state[k] = si as u8;
                out_val[k] = default_y;
            }
        }
    }
    // Require strong transition table coverage so sparse sets are not memorized.
    if observed * 3 < n_states * alpha_size * 2 || observed < 8 {
        return None;
    }

    let m = MealyMachine {
        dir,
        n_states,
        init_state: state_idx_of(0),
        sym_offset: min_x,
        alpha_size,
        next_state,
        out_val,
    };
    if data.iter().all(|(xs, _, _, ys)| eval_mealy(&m, xs) == *ys) {
        Some(m)
    } else {
        None
    }
}

fn synth_mode_switch_and_mealy(
    data: &[(Vec<i64>, Vec<i64>, Input, Vec<i64>)],
    extra_mods: &[i64],
    dir_r2l_hint: bool,
    fast_mode: bool,
) -> Vec<SeqOp> {
    let mut out_ops = Vec::new();
    if data.is_empty() || !data.iter().all(|(x, _, _, y)| x.len() == y.len()) {
        return out_ops;
    }
    let total_pos: usize = data.iter().map(|(x, _, _, _)| x.len()).sum();
    if total_pos < 4 {
        return out_ops;
    }

    let mods = infer_data_moduli(data, extra_mods);
    let dirs: Vec<ScanDir> = if !fast_mode || dir_r2l_hint {
        vec![ScanDir::L2R, ScanDir::R2LKeepOrder]
    } else {
        vec![ScanDir::L2R]
    };

    let seq_pairs: Vec<(&[i64], &[i64])> = data.iter().map(|(x, _, _, y)| (x.as_slice(), y.as_slice())).collect();
    let in_only: Vec<&[i64]> = data.iter().map(|(x, _, _, _)| x.as_slice()).collect();
    let dummy_inp = Input::default();

    for &dir in &dirs {
        let raw_rules = collect_elementary_output_rules(&seq_pairs, dir, &mods);
        // Evaluate each rule across all positions once and rank by match count.
        let mut rule_evals: Vec<(StepExpr, Vec<Vec<i64>>, usize, f64)> = Vec::new();
        for r in raw_rules {
            let mut per_seq = Vec::with_capacity(data.len());
            let mut matches = 0usize;
            for (xs, _, inp, ys) in data {
                let n = xs.len();
                let mut v = Vec::with_capacity(n);
                for si in 0..n {
                    let p = if dir == ScanDir::L2R { si } else { n - 1 - si };
                    let val = eval_step_expr(&r, xs[p], si as i64, n as i64, 0, 0, xs, dir, inp);
                    if val == ys[p] {
                        matches += 1;
                    }
                    v.push(val);
                }
                per_seq.push(v);
            }
            if matches > 0 {
                let c = complexity_step_expr(&r);
                rule_evals.push((r, per_seq, matches, c));
            }
        }
        rule_evals.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.3.total_cmp(&b.3)));
        rule_evals.truncate(22);

        // Find rule pairs covering 100% of positions.
        let mut covering_pairs: Vec<(usize, usize, f64)> = Vec::new();
        let nr = rule_evals.len();
        for i in 0..nr {
            if rule_evals[i].2 == total_pos {
                // Single rule already covers 100%, skip mode-switch for this rule alone.
                continue;
            }
            for j in (i + 1)..nr {
                if rule_evals[i].2 + rule_evals[j].2 < total_pos {
                    continue;
                }
                let mut ok = true;
                'chk_p: for (sidx, (xs, _, _, ys)) in data.iter().enumerate() {
                    let n = xs.len();
                    for si in 0..n {
                        let p = if dir == ScanDir::L2R { si } else { n - 1 - si };
                        let y = ys[p];
                        if rule_evals[i].1[sidx][si] != y && rule_evals[j].1[sidx][si] != y {
                            ok = false;
                            break 'chk_p;
                        }
                    }
                }
                if ok {
                    covering_pairs.push((i, j, rule_evals[i].3 + rule_evals[j].3));
                }
            }
        }
        covering_pairs.sort_by(|a, b| a.2.total_cmp(&b.2));
        covering_pairs.truncate(12);

        let preds = collect_candidate_step_preds(&in_only, dir);
        let mut pred_tabs: Vec<Vec<Vec<bool>>> = Vec::with_capacity(preds.len());
        for pr in &preds {
            let mut per_seq = Vec::with_capacity(data.len());
            for (xs, _, _, _) in data {
                let n = xs.len();
                let mut v = Vec::with_capacity(n);
                for si in 0..n {
                    let p = if dir == ScanDir::L2R { si } else { n - 1 - si };
                    let b = eval_step_expr(pr, xs[p], si as i64, n as i64, 0, 0, xs, dir, &dummy_inp) != 0;
                    v.push(b);
                }
                per_seq.push(v);
            }
            pred_tabs.push(per_seq);
        }

        // Check 2-mode branching transducers over covering rule pairs!
        for &(i0, i1, _) in &covering_pairs {
            let orderings = [(i0, i1), (i1, i0)];
            for &(ra, rb) in &orderings {
                // Build unambiguous mode trace per sequence: None = both match, Some(0) = only ra, Some(1) = only rb.
                let mut trace: Vec<Vec<Option<u8>>> = Vec::with_capacity(data.len());
                for (sidx, (xs, _, _, ys)) in data.iter().enumerate() {
                    let n = xs.len();
                    let mut tr = Vec::with_capacity(n);
                    for si in 0..n {
                        let p = if dir == ScanDir::L2R { si } else { n - 1 - si };
                        let y = ys[p];
                        let ma = rule_evals[ra].1[sidx][si] == y;
                        let mb = rule_evals[rb].1[sidx][si] == y;
                        tr.push(if ma && mb { None } else if ma { Some(0) } else { Some(1) });
                    }
                    trace.push(tr);
                }

                // 1) Stateless conditional: y_i = if P { rB } else { rA }
                for (pi, ptab) in pred_tabs.iter().enumerate() {
                    let mut ok = true;
                    'stateless: for (sidx, tr) in trace.iter().enumerate() {
                        for (si, &mb) in tr.iter().enumerate() {
                            if let Some(m) = mb {
                                if (ptab[sidx][si] as u8) != m {
                                    ok = false;
                                    break 'stateless;
                                }
                            }
                        }
                    }
                    if ok {
                        out_ops.push(SeqOp::Transduce(Transducer {
                            dir,
                            init_s0: ScalarVal::Const(0),
                            init_s1: ScalarVal::Const(0),
                            step_emit: EmitRule::One(StepExpr::If(
                                Box::new(preds[pi].clone()),
                                Box::new(rule_evals[rb].0.clone()),
                                Box::new(rule_evals[ra].0.clone()),
                            )),
                            next_s0: StepExpr::Const(0),
                            next_s1: StepExpr::Const(0),
                            flush: FlushRule::None,
                        }));
                        break;
                    }
                }

                // 2) Pre-update & post-update Toggle on P, plus Direct Flag (next_s0 = P).
                for post_update in [false, true] {
                    // Quick check: for pre-update, step 0 must allow mode 0.
                    if !post_update && trace.iter().any(|tr| tr.first().copied().flatten() == Some(1)) {
                        continue;
                    }
                    for (pi, ptab) in pred_tabs.iter().enumerate() {
                        // Toggle: next_s0 = if P { 1 - s0 } else { s0 }
                        let mut ok_tog = true;
                        'tog: for (sidx, tr) in trace.iter().enumerate() {
                            let mut s = 0u8;
                            for (si, &mb) in tr.iter().enumerate() {
                                let ns = if ptab[sidx][si] { 1 - s } else { s };
                                let used = if post_update { ns } else { s };
                                if let Some(m) = mb {
                                    if used != m {
                                        ok_tog = false;
                                        break 'tog;
                                    }
                                }
                                s = ns;
                            }
                        }
                        if ok_tog {
                            let upd = StepExpr::If(
                                Box::new(preds[pi].clone()),
                                Box::new(StepExpr::Not01(Box::new(StepExpr::S0))),
                                Box::new(StepExpr::S0),
                            );
                            let cond_out = if post_update { upd.clone() } else { StepExpr::S0 };
                            out_ops.push(SeqOp::Transduce(Transducer {
                                dir,
                                init_s0: ScalarVal::Const(0),
                                init_s1: ScalarVal::Const(0),
                                step_emit: EmitRule::One(StepExpr::If(
                                    Box::new(cond_out),
                                    Box::new(rule_evals[rb].0.clone()),
                                    Box::new(rule_evals[ra].0.clone()),
                                )),
                                next_s0: upd,
                                next_s1: StepExpr::Const(0),
                                flush: FlushRule::None,
                            }));
                            break;
                        }

                        // Pre-update direct flag: s0 carries previous P (e.g. 1-step flag/carry)!
                        if !post_update {
                            let mut ok_flag = true;
                            'flg: for (sidx, tr) in trace.iter().enumerate() {
                                let mut s = 0u8;
                                for (si, &mb) in tr.iter().enumerate() {
                                    if let Some(m) = mb {
                                        if s != m {
                                            ok_flag = false;
                                            break 'flg;
                                        }
                                    }
                                    s = if ptab[sidx][si] { 1 } else { 0 };
                                }
                            }
                            if ok_flag {
                                out_ops.push(SeqOp::Transduce(Transducer {
                                    dir,
                                    init_s0: ScalarVal::Const(0),
                                    init_s1: ScalarVal::Const(0),
                                    step_emit: EmitRule::One(StepExpr::If(
                                        Box::new(StepExpr::S0),
                                        Box::new(rule_evals[rb].0.clone()),
                                        Box::new(rule_evals[ra].0.clone()),
                                    )),
                                    next_s0: preds[pi].clone(),
                                    next_s1: StepExpr::Const(0),
                                    flush: FlushRule::None,
                                }));
                                break;
                            }
                        }
                    }
                    if !out_ops.is_empty() {
                        break;
                    }
                }

                // 3) Set-Reset Hysteresis & One-Way Latch: next_s0 = if s0 == 0 { P_set } else { !P_rst }
                if out_ops.is_empty() {
                    for post_update in [false, true] {
                        if !post_update && trace.iter().any(|tr| tr.first().copied().flatten() == Some(1)) {
                            continue;
                        }
                        // Pre-filter P_set candidates using unambiguous 0->1 and 0->0 transitions.
                        let mut set_cands = Vec::new();
                        let mut rst_cands: Vec<Option<usize>> = vec![None]; // None = never reset (one-way latch!)
                        for pi in 0..preds.len() {
                            let ptab = &pred_tabs[pi];
                            let mut set_ok = true;
                            let mut rst_ok = true;
                            for (sidx, tr) in trace.iter().enumerate() {
                                for si in 0..tr.len() {
                                    if !post_update {
                                        if si + 1 < tr.len() {
                                            if let (Some(a), Some(b)) = (tr[si], tr[si + 1]) {
                                                if a == 0 && b == 1 && !ptab[sidx][si] { set_ok = false; }
                                                if a == 0 && b == 0 && ptab[sidx][si] { set_ok = false; }
                                                if a == 1 && b == 0 && !ptab[sidx][si] { rst_ok = false; }
                                                if a == 1 && b == 1 && ptab[sidx][si] { rst_ok = false; }
                                            }
                                        }
                                    } else {
                                        let prev_m = if si == 0 { Some(0) } else { tr[si - 1] };
                                        if let (Some(a), Some(b)) = (prev_m, tr[si]) {
                                            if a == 0 && b == 1 && !ptab[sidx][si] { set_ok = false; }
                                            if a == 0 && b == 0 && ptab[sidx][si] { set_ok = false; }
                                            if a == 1 && b == 0 && !ptab[sidx][si] { rst_ok = false; }
                                            if a == 1 && b == 1 && ptab[sidx][si] { rst_ok = false; }
                                        }
                                    }
                                }
                            }
                            if set_ok && set_cands.len() < 10 { set_cands.push(pi); }
                            if rst_ok && rst_cands.len() < 10 { rst_cands.push(Some(pi)); }
                        }
                        'sr: for &ps in &set_cands {
                            for &pr_opt in &rst_cands {
                                let mut ok = true;
                                'sim: for (sidx, tr) in trace.iter().enumerate() {
                                    let mut s = 0u8;
                                    for (si, &mb) in tr.iter().enumerate() {
                                        let ns = if s == 0 {
                                            if pred_tabs[ps][sidx][si] { 1 } else { 0 }
                                        } else {
                                            match pr_opt {
                                                None => 1,
                                                Some(pr) => if pred_tabs[pr][sidx][si] { 0 } else { 1 },
                                            }
                                        };
                                        let used = if post_update { ns } else { s };
                                        if let Some(m) = mb {
                                            if used != m {
                                                ok = false;
                                                break 'sim;
                                            }
                                        }
                                        s = ns;
                                    }
                                }
                                if ok {
                                    let rst_e = match pr_opt {
                                        None => StepExpr::Const(1),
                                        Some(pr) => StepExpr::Not01(Box::new(preds[pr].clone())),
                                    };
                                    let upd = StepExpr::If(
                                        Box::new(StepExpr::S0),
                                        Box::new(rst_e),
                                        Box::new(preds[ps].clone()),
                                    );
                                    let cond_out = if post_update { upd.clone() } else { StepExpr::S0 };
                                    out_ops.push(SeqOp::Transduce(Transducer {
                                        dir,
                                        init_s0: ScalarVal::Const(0),
                                        init_s1: ScalarVal::Const(0),
                                        step_emit: EmitRule::One(StepExpr::If(
                                            Box::new(cond_out),
                                            Box::new(rule_evals[rb].0.clone()),
                                            Box::new(rule_evals[ra].0.clone()),
                                        )),
                                        next_s0: upd,
                                        next_s1: StepExpr::Const(0),
                                        flush: FlushRule::None,
                                    }));
                                    break 'sr;
                                }
                            }
                        }
                        if !out_ops.is_empty() { break; }
                    }
                }
                if !out_ops.is_empty() { break; }
            }
            if !out_ops.is_empty() { break; }
        }

        // 4) 3-mode cyclic state machine: next_s0 = if P { (s0 + 1) rem 3 } else { s0 }
        if out_ops.is_empty() && covering_pairs.is_empty() && nr >= 3 {
            let cap = nr.min(8);
            'tri: for i in 0..cap {
                for j in (i + 1)..cap {
                    for k in (j + 1)..cap {
                        let mut ok3 = true;
                        'chk3: for (sidx, (xs, _, _, ys)) in data.iter().enumerate() {
                            let n = xs.len();
                            for si in 0..n {
                                let p = if dir == ScanDir::L2R { si } else { n - 1 - si };
                                let y = ys[p];
                                if rule_evals[i].1[sidx][si] != y
                                    && rule_evals[j].1[sidx][si] != y
                                    && rule_evals[k].1[sidx][si] != y
                                {
                                    ok3 = false;
                                    break 'chk3;
                                }
                            }
                        }
                        if !ok3 { continue; }
                        let perms = [[i, j, k], [i, k, j], [j, i, k], [j, k, i], [k, i, j], [k, j, i]];
                        for perm in &perms {
                            for post_update in [false, true] {
                                for (pi, ptab) in pred_tabs.iter().enumerate() {
                                    let mut ok = true;
                                    'sim3: for (sidx, (xs, _, _, ys)) in data.iter().enumerate() {
                                        let n = xs.len();
                                        let mut s = 0usize;
                                        for si in 0..n {
                                            let p = if dir == ScanDir::L2R { si } else { n - 1 - si };
                                            let ns = if ptab[sidx][si] { (s + 1) % 3 } else { s };
                                            let u = if post_update { ns } else { s };
                                            if rule_evals[perm[u]].1[sidx][si] != ys[p] {
                                                ok = false;
                                                break 'sim3;
                                            }
                                            s = ns;
                                        }
                                    }
                                    if ok {
                                        let inc3 = make_rem_expr(StepExpr::Bin(BinOp::Add, Box::new(StepExpr::S0), Box::new(StepExpr::Const(1))), 3);
                                        let upd = StepExpr::If(Box::new(preds[pi].clone()), Box::new(inc3), Box::new(StepExpr::S0));
                                        let st_e = if post_update { upd.clone() } else { StepExpr::S0 };
                                        let emit_e = StepExpr::If(
                                            Box::new(StepExpr::Cmp(CmpOp::Eq, Box::new(st_e.clone()), Box::new(StepExpr::Const(0)))),
                                            Box::new(rule_evals[perm[0]].0.clone()),
                                            Box::new(StepExpr::If(
                                                Box::new(StepExpr::Cmp(CmpOp::Eq, Box::new(st_e), Box::new(StepExpr::Const(1)))),
                                                Box::new(rule_evals[perm[1]].0.clone()),
                                                Box::new(rule_evals[perm[2]].0.clone()),
                                            )),
                                        );
                                        out_ops.push(SeqOp::Transduce(Transducer {
                                            dir,
                                            init_s0: ScalarVal::Const(0),
                                            init_s1: ScalarVal::Const(0),
                                            step_emit: EmitRule::One(emit_e),
                                            next_s0: upd,
                                            next_s1: StepExpr::Const(0),
                                            flush: FlushRule::None,
                                        }));
                                        break 'tri;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // 5) Mode-switched & resetting stateful accumulators (s0 = mode 0/1, s1 = running accumulator)!
        if out_ops.is_empty() {
            let mut mod_opts: Vec<Option<i64>> = vec![None];
            for &m in &mods { mod_opts.push(Some(m)); }
            let cap_p = preds.len().min(36);
            'acc: for &m_opt in &mod_opts {
                let wrap = |v: i64| -> i64 { match m_opt { Some(m) => safe_rem_euclid(v, m), None => v } };
                for pi in 0..cap_p {
                    let ptab = &pred_tabs[pi];
                    // 5a: Resetting accumulator: if P { reset_val } else { s1 + item }
                    for reset_to_item in [false, true] {
                        let mut ok = true;
                        'sim_r: for (sidx, (xs, _, _, ys)) in data.iter().enumerate() {
                            let n = xs.len();
                            let mut s1 = 0i64;
                            for si in 0..n {
                                let p = if dir == ScanDir::L2R { si } else { n - 1 - si };
                                s1 = if ptab[sidx][si] {
                                    if reset_to_item { wrap(xs[p]) } else { 0 }
                                } else {
                                    wrap(s1.wrapping_add(xs[p]))
                                };
                                if s1 != ys[p] { ok = false; break 'sim_r; }
                            }
                        }
                        if ok {
                            let add_e = StepExpr::Bin(BinOp::Add, Box::new(StepExpr::S1), Box::new(StepExpr::Item));
                            let add_w = match m_opt { Some(m) => make_rem_expr(add_e, m), None => add_e };
                            let rst_e = if reset_to_item {
                                match m_opt { Some(m) => make_rem_expr(StepExpr::Item, m), None => StepExpr::Item }
                            } else {
                                StepExpr::Const(0)
                            };
                            let ns1 = StepExpr::If(Box::new(preds[pi].clone()), Box::new(rst_e), Box::new(add_w));
                            out_ops.push(SeqOp::Transduce(Transducer {
                                dir,
                                init_s0: ScalarVal::Const(0),
                                init_s1: ScalarVal::Const(0),
                                step_emit: EmitRule::One(ns1.clone()),
                                next_s0: StepExpr::Const(0),
                                next_s1: ns1,
                                flush: FlushRule::None,
                            }));
                            break 'acc;
                        }
                    }
                    // 5b: Mode-switched add/sub or add/hold accumulator (s0 toggles on P)
                    for mode_kind in 0..2u8 {
                        for post_tog in [false, true] {
                            let mut ok = true;
                            'sim_m: for (sidx, (xs, _, _, ys)) in data.iter().enumerate() {
                                let n = xs.len();
                                let mut s0 = 0u8;
                                let mut s1 = 0i64;
                                for si in 0..n {
                                    let p = if dir == ScanDir::L2R { si } else { n - 1 - si };
                                    let ns0 = if ptab[sidx][si] { 1 - s0 } else { s0 };
                                    let u = if post_tog { ns0 } else { s0 };
                                    s1 = if u == 0 {
                                        wrap(s1.wrapping_add(xs[p]))
                                    } else if mode_kind == 0 {
                                        wrap(s1.wrapping_sub(xs[p]))
                                    } else {
                                        s1
                                    };
                                    if s1 != ys[p] { ok = false; break 'sim_m; }
                                    s0 = ns0;
                                }
                            }
                            if ok {
                                let upd_s0 = StepExpr::If(
                                    Box::new(preds[pi].clone()),
                                    Box::new(StepExpr::Not01(Box::new(StepExpr::S0))),
                                    Box::new(StepExpr::S0),
                                );
                                let cond_m = if post_tog { upd_s0.clone() } else { StepExpr::S0 };
                                let br0 = match m_opt {
                                    Some(m) => make_rem_expr(StepExpr::Bin(BinOp::Add, Box::new(StepExpr::S1), Box::new(StepExpr::Item)), m),
                                    None => StepExpr::Bin(BinOp::Add, Box::new(StepExpr::S1), Box::new(StepExpr::Item)),
                                };
                                let br1 = if mode_kind == 0 {
                                    match m_opt {
                                        Some(m) => make_rem_expr(StepExpr::Bin(BinOp::Sub, Box::new(StepExpr::S1), Box::new(StepExpr::Item)), m),
                                        None => StepExpr::Bin(BinOp::Sub, Box::new(StepExpr::S1), Box::new(StepExpr::Item)),
                                    }
                                } else {
                                    StepExpr::S1
                                };
                                let ns1 = StepExpr::If(Box::new(cond_m), Box::new(br1), Box::new(br0));
                                out_ops.push(SeqOp::Transduce(Transducer {
                                    dir,
                                    init_s0: ScalarVal::Const(0),
                                    init_s1: ScalarVal::Const(0),
                                    step_emit: EmitRule::One(ns1.clone()),
                                    next_s0: upd_s0,
                                    next_s1: ns1,
                                    flush: FlushRule::None,
                                }));
                                break 'acc;
                            }
                        }
                    }
                }
            }
        }

        // 6) General Discrete Mealy State-Merging (2..=6 states) when no simple symbolic switch matched!
        if out_ops.is_empty() {
            if let Some(m) = synth_mealy_state_merging(data, dir) {
                out_ops.push(SeqOp::Mealy(m));
            }
        }
        if !out_ops.is_empty() {
            break;
        }
    }

    out_ops
}

// ============================================================================
// Capability 2A: Multi-Step Lag/Lookahead Windows & 2nd-Order Recurrences
// ============================================================================

fn synth_multi_lag_windows(
    data: &[(Vec<i64>, Vec<i64>, Input, Vec<i64>)],
    extra_mods: &[i64],
    fast_mode: bool,
) -> Vec<SeqOp> {
    let mut ops = Vec::new();
    if data.is_empty() {
        return ops;
    }
    let mods = infer_data_moduli(data, extra_mods);
    let same_len_all = data.iter().all(|(x, _, _, y)| x.len() == y.len());

    // Helper: fit exact linear/affine window y_i = (bias + sum w_k * x_{i + off_k}) [div d]
    let try_linear_window = |offsets: &[i32],
                             pad_mode: PadMode,
                             start_idx: usize,
                             end_trim: usize,
                             div_opt: Option<i64>| -> Option<SeqOp> {
        let d = offsets.len();
        let p = d + 1;
        let mut ata = vec![vec![0.0f64; p]; p];
        let mut aty = vec![0.0f64; p];
        let mut row = vec![0.0f64; p];
        let mut n_eq = 0usize;
        let mult = div_opt.unwrap_or(1) as f64;

        for (xs, _, _, ys) in data {
            let n = xs.len();
            let exp_len = n.saturating_sub(start_idx + end_trim);
            if ys.len() != exp_len {
                return None;
            }
            for oidx in 0..exp_len {
                let si = start_idx + oidx;
                for (k, &off) in offsets.iter().enumerate() {
                    row[k] = eval_seq_rel(xs, ScanDir::L2R, si as i64, off, pad_mode) as f64;
                }
                row[d] = 1.0;
                let yt = (ys[oidx] as f64) * mult;
                for r in 0..p {
                    aty[r] += row[r] * yt;
                    for c in 0..p {
                        ata[r][c] += row[r] * row[c];
                    }
                }
                n_eq += 1;
            }
        }
        if n_eq < p {
            return None;
        }
        for i in 0..p { ata[i][i] += 1e-9; }
        let sol = solve_linear_system(ata, aty)?;
        let mut taps = Vec::with_capacity(d);
        let mut any_multi = false;
        for (k, &off) in offsets.iter().enumerate() {
            let w = sol[k].round() as i64;
            if div_opt.is_none() && (sol[k] - (w as f64)).abs() > 0.05 {
                return None;
            }
            if w.abs() > 64 { return None; }
            if w != 0 && off.abs() >= 1 { any_multi = true; }
            taps.push((off, w));
        }
        let bias = sol[d].round() as i64;
        if div_opt.is_none() && (sol[d] - (bias as f64)).abs() > 0.05 {
            return None;
        }
        if !any_multi && start_idx == 0 && end_trim == 0 {
            return None;
        }

        let val_e = build_linear_step_expr(&taps, bias, pad_mode, div_opt, None);
        let step_emit = if start_idx == 0 && end_trim == 0 {
            EmitRule::One(val_e)
        } else if end_trim == 0 {
            EmitRule::IfOne {
                cond: StepExpr::Cmp(CmpOp::Ge, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(start_idx as i64))),
                val: val_e,
            }
        } else {
            let c1 = StepExpr::Cmp(CmpOp::Ge, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(start_idx as i64)));
            let c2 = StepExpr::Cmp(
                CmpOp::Lt,
                Box::new(StepExpr::Bin(BinOp::Add, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(end_trim as i64)))),
                Box::new(StepExpr::Len),
            );
            EmitRule::IfOne {
                cond: StepExpr::Bin(BinOp::Mul, Box::new(c1), Box::new(c2)),
                val: val_e,
            }
        };
        let tr = Transducer {
            dir: ScanDir::L2R,
            init_s0: ScalarVal::Const(0),
            init_s1: ScalarVal::Const(0),
            step_emit,
            next_s0: StepExpr::Const(0),
            next_s1: StepExpr::Const(0),
            flush: FlushRule::None,
        };
        let op = SeqOp::Transduce(tr);
        if data.iter().all(|(xs, aux, inp, ys)| eval_seq_op(&op, xs, aux, inp) == *ys) {
            Some(op)
        } else {
            None
        }
    };

    // 1. Exact linear/affine multi-lag & symmetric windows (full-length across Const(0)/ClampEdge/Cyclic).
    if same_len_all {
        let tap_sets: [&[i32]; 5] = [
            &[0, -1, -2],
            &[0, -1, -2, -3],
            &[-1, 0, 1],
            &[-2, -1, 0, 1, 2],
            &[0, 1, 2],
        ];
        let pmodes = [PadMode::Const(0), PadMode::ClampEdge, PadMode::Cyclic];
        'lin_full: for &pm in &pmodes {
            for &taps in &tap_sets {
                if let Some(op) = try_linear_window(taps, pm, 0, 0, None) {
                    ops.push(op);
                    break 'lin_full;
                }
            }
        }
        // Moving averages of 3 or 4 items (div_euclid 3 or 4).
        if ops.is_empty() && !fast_mode {
            for &pm in &pmodes {
                for &(taps, dv) in &[(&[0i32, -1, -2][..], 3i64), (&[-1, 0, 1][..], 3), (&[0, -1, -2, -3][..], 4)] {
                    let ones: Vec<(i32, i64)> = taps.iter().map(|&o| (o, 1)).collect();
                    let op = SeqOp::Transduce(Transducer {
                        dir: ScanDir::L2R,
                        init_s0: ScalarVal::Const(0),
                        init_s1: ScalarVal::Const(0),
                        step_emit: EmitRule::One(build_linear_step_expr(&ones, 0, pm, Some(dv), None)),
                        next_s0: StepExpr::Const(0),
                        next_s1: StepExpr::Const(0),
                        flush: FlushRule::None,
                    });
                    if data.iter().all(|(xs, aux, inp, ys)| eval_seq_op(&op, xs, aux, inp) == *ys) {
                        ops.push(op);
                        break;
                    }
                }
            }
        }
    } else {
        // Valid-interior multi-lag / symmetric windows (n - 2, n - 3, n - 4).
        let trim_cfgs: [(&[i32], usize, usize); 4] = [
            (&[0, -1, -2], 2, 0),
            (&[-1, 0, 1], 1, 1),
            (&[0, -1, -2, -3], 3, 0),
            (&[-2, -1, 0, 1, 2], 2, 2),
        ];
        for &(taps, st, et) in &trim_cfgs {
            if let Some(op) = try_linear_window(taps, PadMode::Const(0), st, et, None) {
                ops.push(op);
                break;
            }
            let ones: Vec<(i32, i64)> = taps.iter().map(|&o| (o, 1)).collect();
            let dv = taps.len() as i64;
            let val_e = build_linear_step_expr(&ones, 0, PadMode::Const(0), Some(dv), None);
            let cond = if et == 0 {
                StepExpr::Cmp(CmpOp::Ge, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(st as i64)))
            } else {
                StepExpr::Bin(
                    BinOp::Mul,
                    Box::new(StepExpr::Cmp(CmpOp::Ge, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(st as i64)))),
                    Box::new(StepExpr::Cmp(
                        CmpOp::Lt,
                        Box::new(StepExpr::Bin(BinOp::Add, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(et as i64)))),
                        Box::new(StepExpr::Len),
                    )),
                )
            };
            let op = SeqOp::Transduce(Transducer {
                dir: ScanDir::L2R,
                init_s0: ScalarVal::Const(0),
                init_s1: ScalarVal::Const(0),
                step_emit: EmitRule::IfOne { cond, val: val_e },
                next_s0: StepExpr::Const(0),
                next_s1: StepExpr::Const(0),
                flush: FlushRule::None,
            });
            if data.iter().all(|(xs, aux, inp, ys)| eval_seq_op(&op, xs, aux, inp) == *ys) {
                ops.push(op);
                break;
            }
        }
    }

    // 2. Modular multi-lag / symmetric linear combinations (data-derived moduli!).
    if ops.is_empty() && !mods.is_empty() {
        let check_mod_taps = |offsets: &[i32], pm: PadMode, st: usize, et: usize, m: i64| -> Option<SeqOp> {
            // Collect first 8 sample equations for fast pruning.
            let mut eqs: Vec<(Vec<i64>, i64)> = Vec::new();
            for (xs, _, _, ys) in data {
                let n = xs.len();
                let exp_len = n.saturating_sub(st + et);
                if ys.len() != exp_len { return None; }
                for oidx in 0..exp_len {
                    let si = st + oidx;
                    let mut row = Vec::with_capacity(offsets.len());
                    for &off in offsets {
                        row.push(eval_seq_rel(xs, ScanDir::L2R, si as i64, off, pm));
                    }
                    eqs.push((row, ys[oidx]));
                }
            }
            if eqs.is_empty() { return None; }
            let d = offsets.len();
            let ws: [i64; 4] = [0, 1, -1, 2];
            let mut cur_w = vec![0i64; d];
            // Enumerate 4^d <= 256 weight tuples (for d <= 4), solve bias c0 directly from eqs[0]!
            let total_combos = 1usize << (2 * d);
            for mask in 1..total_combos {
                let mut any_lag = false;
                for k in 0..d {
                    let w = ws[(mask >> (2 * k)) & 3];
                    cur_w[k] = w;
                    if w != 0 && offsets[k].abs() >= 1 { any_lag = true; }
                }
                if !any_lag && st == 0 && et == 0 { continue; }
                let mut s0 = 0i64;
                for k in 0..d { s0 = s0.wrapping_add(cur_w[k].wrapping_mul(eqs[0].0[k])); }
                let bias = safe_rem_euclid(eqs[0].1.wrapping_sub(s0), m);
                let mut ok = true;
                for (row, y) in eqs.iter().skip(1) {
                    let mut acc = bias;
                    for k in 0..d { acc = acc.wrapping_add(cur_w[k].wrapping_mul(row[k])); }
                    if safe_rem_euclid(acc, m) != *y {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    let taps: Vec<(i32, i64)> = offsets.iter().copied().zip(cur_w.iter().copied()).collect();
                    let val_e = build_linear_step_expr(&taps, bias, pm, None, Some(m));
                    let step_emit = if st == 0 && et == 0 {
                        EmitRule::One(val_e)
                    } else if et == 0 {
                        EmitRule::IfOne {
                            cond: StepExpr::Cmp(CmpOp::Ge, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(st as i64))),
                            val: val_e,
                        }
                    } else {
                        EmitRule::IfOne {
                            cond: StepExpr::Bin(
                                BinOp::Mul,
                                Box::new(StepExpr::Cmp(CmpOp::Ge, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(st as i64)))),
                                Box::new(StepExpr::Cmp(
                                    CmpOp::Lt,
                                    Box::new(StepExpr::Bin(BinOp::Add, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(et as i64)))),
                                    Box::new(StepExpr::Len),
                                )),
                            ),
                            val: val_e,
                        }
                    };
                    return Some(SeqOp::Transduce(Transducer {
                        dir: ScanDir::L2R,
                        init_s0: ScalarVal::Const(0),
                        init_s1: ScalarVal::Const(0),
                        step_emit,
                        next_s0: StepExpr::Const(0),
                        next_s1: StepExpr::Const(0),
                        flush: FlushRule::None,
                    }));
                }
            }
            None
        };

        'mod_win: for &m in &mods {
            if same_len_all {
                for &pm in &[PadMode::Const(0), PadMode::Cyclic, PadMode::ClampEdge] {
                    for &taps in &[&[0i32, -1, -2][..], &[0, -1, -2, -3][..], &[-1, 0, 1][..], &[0, 1, 2][..]] {
                        if let Some(op) = check_mod_taps(taps, pm, 0, 0, m) {
                            ops.push(op);
                            break 'mod_win;
                        }
                    }
                }
            } else {
                for &(taps, st, et) in &[
                    (&[0i32, -1, -2][..], 2usize, 0usize),
                    (&[-1, 0, 1][..], 1, 1),
                    (&[0, -1, -2, -3][..], 3, 0),
                ] {
                    if let Some(op) = check_mod_taps(taps, PadMode::Const(0), st, et, m) {
                        ops.push(op);
                        break 'mod_win;
                    }
                }
            }
        }
    }

    // 3. Nonlinear lag-2 / lag-3 / 3-tap window ops (XOR, max/min, median-of-3, abs-diff, comparisons).
    if ops.is_empty() {
        let pmodes: &[PadMode] = if same_len_all {
            &[PadMode::Const(0), PadMode::ClampEdge, PadMode::Cyclic]
        } else {
            &[PadMode::Const(0)]
        };
        let wrap_emit = |val: StepExpr, st: usize, et: usize| -> SeqOp {
            let step_emit = if st == 0 && et == 0 {
                EmitRule::One(val)
            } else if et == 0 {
                EmitRule::IfOne {
                    cond: StepExpr::Cmp(CmpOp::Ge, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(st as i64))),
                    val,
                }
            } else {
                EmitRule::IfOne {
                    cond: StepExpr::Bin(
                        BinOp::Mul,
                        Box::new(StepExpr::Cmp(CmpOp::Ge, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(st as i64)))),
                        Box::new(StepExpr::Cmp(
                            CmpOp::Lt,
                            Box::new(StepExpr::Bin(BinOp::Add, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(et as i64)))),
                            Box::new(StepExpr::Len),
                        )),
                    ),
                    val,
                }
            };
            SeqOp::Transduce(Transducer {
                dir: ScanDir::L2R,
                init_s0: ScalarVal::Const(0),
                init_s1: ScalarVal::Const(0),
                step_emit,
                next_s0: StepExpr::Const(0),
                next_s1: StepExpr::Const(0),
                flush: FlushRule::None,
            })
        };

        'nl_win: for &pm in pmodes {
            let l1 = StepExpr::SeqRel { offset: -1, pad_mode: pm };
            let l2 = StepExpr::SeqRel { offset: -2, pad_mode: pm };
            let l3 = StepExpr::SeqRel { offset: -3, pad_mode: pm };
            let r1 = StepExpr::SeqRel { offset: 1, pad_mode: pm };
            let mut cands: Vec<(StepExpr, usize, usize)> = Vec::new();
            for (lag_e, lag_k) in [(l2.clone(), 2usize), (l3.clone(), 3usize)] {
                let st = if same_len_all { 0 } else { lag_k };
                for &bop in &[BinOp::BitXor, BinOp::Max, BinOp::Min] {
                    cands.push((StepExpr::Bin(bop, Box::new(StepExpr::Item), Box::new(lag_e.clone())), st, 0));
                }
                cands.push((StepExpr::Abs(Box::new(StepExpr::Bin(BinOp::Sub, Box::new(StepExpr::Item), Box::new(lag_e.clone())))), st, 0));
                for &cmp in &[CmpOp::Eq, CmpOp::Ne, CmpOp::Gt, CmpOp::Lt] {
                    cands.push((StepExpr::Cmp(cmp, Box::new(StepExpr::Item), Box::new(lag_e.clone())), st, 0));
                }
            }
            // 3-tap causal (0, -1, -2) and symmetric (-1, 0, +1): XOR3, Max3, Min3, Median3
            for (a, b, c, st, et) in [
                (StepExpr::Item, l1.clone(), l2.clone(), if same_len_all { 0 } else { 2 }, 0),
                (l1.clone(), StepExpr::Item, r1.clone(), if same_len_all { 0 } else { 1 }, if same_len_all { 0 } else { 1 }),
            ] {
                cands.push((StepExpr::Bin(BinOp::BitXor, Box::new(StepExpr::Bin(BinOp::BitXor, Box::new(a.clone()), Box::new(b.clone()))), Box::new(c.clone())), st, et));
                let mx3 = StepExpr::Bin(BinOp::Max, Box::new(StepExpr::Bin(BinOp::Max, Box::new(a.clone()), Box::new(b.clone()))), Box::new(c.clone()));
                let mn3 = StepExpr::Bin(BinOp::Min, Box::new(StepExpr::Bin(BinOp::Min, Box::new(a.clone()), Box::new(b.clone()))), Box::new(c.clone()));
                cands.push((mx3.clone(), st, et));
                cands.push((mn3.clone(), st, et));
                let sum3 = StepExpr::Bin(BinOp::Add, Box::new(StepExpr::Bin(BinOp::Add, Box::new(a), Box::new(b))), Box::new(c));
                let med3 = StepExpr::Bin(BinOp::Sub, Box::new(StepExpr::Bin(BinOp::Sub, Box::new(sum3), Box::new(mx3))), Box::new(mn3));
                cands.push((med3, st, et));
            }
            for (expr, st, et) in cands {
                let op = wrap_emit(expr, st, et);
                if data.iter().all(|(xs, aux, inp, ys)| eval_seq_op(&op, xs, aux, inp) == *ys) {
                    ops.push(op);
                    break 'nl_win;
                }
            }
        }
    }

    // 4. 2nd-order linear & modular auto-regressive scans: y_i = (a*y_{i-1} + b*y_{i-2} + c*x_i + d) [rem m]
    if ops.is_empty() && same_len_all {
        let mut ata = vec![vec![0.0f64; 4]; 4];
        let mut aty = vec![0.0f64; 4];
        let mut n_eq = 0usize;
        for (xs, _, _, ys) in data {
            let n = xs.len();
            let mut y1 = 0.0f64;
            let mut y2 = 0.0f64;
            for si in 0..n {
                let row = [y1, y2, xs[si] as f64, 1.0];
                let yt = ys[si] as f64;
                for r in 0..4 {
                    aty[r] += row[r] * yt;
                    for c in 0..4 { ata[r][c] += row[r] * row[c]; }
                }
                y2 = y1;
                y1 = yt;
                n_eq += 1;
            }
        }
        if n_eq >= 5 {
            for i in 0..4 { ata[i][i] += 1e-9; }
            if let Some(sol) = solve_linear_system(ata, aty) {
                let a = sol[0].round() as i64;
                let b = sol[1].round() as i64;
                let c = sol[2].round() as i64;
                let d = sol[3].round() as i64;
                let exact_r = (sol[0] - a as f64).abs() < 0.05 && (sol[1] - b as f64).abs() < 0.05
                    && (sol[2] - c as f64).abs() < 0.05 && (sol[3] - d as f64).abs() < 0.05;
                if exact_r && b != 0 && a.abs() <= 16 && b.abs() <= 16 && c.abs() <= 16 && d.abs() <= 64 {
                    let e_a = StepExpr::Bin(BinOp::Mul, Box::new(StepExpr::Const(a)), Box::new(StepExpr::S0));
                    let e_b = StepExpr::Bin(BinOp::Mul, Box::new(StepExpr::Const(b)), Box::new(StepExpr::S1));
                    let e_c = StepExpr::Bin(BinOp::Mul, Box::new(StepExpr::Const(c)), Box::new(StepExpr::Item));
                    let mut sum_e = StepExpr::Bin(BinOp::Add, Box::new(StepExpr::Bin(BinOp::Add, Box::new(e_a), Box::new(e_b))), Box::new(e_c));
                    if d != 0 { sum_e = StepExpr::Bin(BinOp::Add, Box::new(sum_e), Box::new(StepExpr::Const(d))); }
                    let op = SeqOp::Transduce(Transducer {
                        dir: ScanDir::L2R,
                        init_s0: ScalarVal::Const(0),
                        init_s1: ScalarVal::Const(0),
                        step_emit: EmitRule::One(sum_e.clone()),
                        next_s0: sum_e,
                        next_s1: StepExpr::S0,
                        flush: FlushRule::None,
                    });
                    if data.iter().all(|(xs, aux, inp, ys)| eval_seq_op(&op, xs, aux, inp) == *ys) {
                        ops.push(op);
                    }
                }
            }
        }
        // Modular 2nd-order AR: y_i = (a*s0 + b*s1 + c*item + d) rem m
        if ops.is_empty() && !mods.is_empty() {
            let ws = [0i64, 1, -1, 2];
            'ar2m: for &m in &mods {
                for &a in &ws {
                    for &b in &[1i64, -1, 2] {
                        for &c in &ws {
                            let (xs0, _, _, ys0) = &data[0];
                            if xs0.is_empty() { continue; }
                            let d = safe_rem_euclid(ys0[0].wrapping_sub(c.wrapping_mul(xs0[0])), m);
                            let mut ok = true;
                            'chk_ar2: for (xs, _, _, ys) in data {
                                let mut s0 = 0i64;
                                let mut s1 = 0i64;
                                for si in 0..xs.len() {
                                    let ny = safe_rem_euclid(
                                        a.wrapping_mul(s0).wrapping_add(b.wrapping_mul(s1)).wrapping_add(c.wrapping_mul(xs[si])).wrapping_add(d),
                                        m,
                                    );
                                    if ny != ys[si] { ok = false; break 'chk_ar2; }
                                    s1 = s0;
                                    s0 = ny;
                                }
                            }
                            if ok {
                                let mut acc = StepExpr::Bin(BinOp::Mul, Box::new(StepExpr::Const(b)), Box::new(StepExpr::S1));
                                if a != 0 {
                                    acc = StepExpr::Bin(BinOp::Add, Box::new(StepExpr::Bin(BinOp::Mul, Box::new(StepExpr::Const(a)), Box::new(StepExpr::S0))), Box::new(acc));
                                }
                                if c != 0 {
                                    acc = StepExpr::Bin(BinOp::Add, Box::new(acc), Box::new(StepExpr::Bin(BinOp::Mul, Box::new(StepExpr::Const(c)), Box::new(StepExpr::Item))));
                                }
                                if d != 0 {
                                    acc = StepExpr::Bin(BinOp::Add, Box::new(acc), Box::new(StepExpr::Const(d)));
                                }
                                let ny_e = make_rem_expr(acc, m);
                                ops.push(SeqOp::Transduce(Transducer {
                                    dir: ScanDir::L2R,
                                    init_s0: ScalarVal::Const(0),
                                    init_s1: ScalarVal::Const(0),
                                    step_emit: EmitRule::One(ny_e.clone()),
                                    next_s0: ny_e,
                                    next_s1: StepExpr::S0,
                                    flush: FlushRule::None,
                                }));
                                break 'ar2m;
                            }
                        }
                    }
                }
            }
        }
    }

    ops
}

// ============================================================================
// Capability 2B: Strided / Phase-Gated Chunk Folds & Predicate-Gated Folds
// ============================================================================

fn synth_phase_and_chunk_folds(
    data: &[(Vec<i64>, Vec<i64>, Input, Vec<i64>)],
    extra_mods: &[i64],
    fast_mode: bool,
) -> Vec<SeqOp> {
    let mut ops = Vec::new();
    if data.is_empty() {
        return ops;
    }
    let shorter_any = data.iter().any(|(x, _, _, y)| y.len() < x.len());
    let longer_any = data.iter().any(|(x, _, _, y)| y.len() > x.len());
    if !shorter_any && !longer_any {
        return ops;
    }
    let mods = infer_data_moduli(data, extra_mods);

    // Part A: Fixed-stride chunk folds (shrinking: floor(n/k) or ceil(n/k)) & periodic expanding checksums!
    for k in 2usize..=8 {
        if !data.iter().any(|(x, _, _, _)| x.len() >= k) {
            continue;
        }
        let k_i = k as i64;
        let is_floor = data.iter().all(|(x, _, _, y)| y.len() == x.len() / k);
        let is_ceil = data.iter().all(|(x, _, _, y)| y.len() == (x.len() + k - 1) / k);
        let is_exp_floor = data.iter().all(|(x, _, _, y)| y.len() == x.len() + x.len() / k);
        let is_exp_ceil = data.iter().all(|(x, _, _, y)| y.len() == x.len() + (x.len() + k - 1) / k);

        // Emit gate condition: (idx + 1) % k == 0
        let emit_cond = StepExpr::Cmp(
            CmpOp::Eq,
            Box::new(make_rem_expr(StepExpr::Bin(BinOp::Add, Box::new(StepExpr::Idx), Box::new(StepExpr::Const(1))), k_i)),
            Box::new(StepExpr::Const(0)),
        );
        // Chunk-start condition: idx % k == 0
        let chunk_start = StepExpr::Cmp(
            CmpOp::Eq,
            Box::new(make_rem_expr(StepExpr::Idx, k_i)),
            Box::new(StepExpr::Const(0)),
        );
        // Partial-end flush condition: len % k != 0
        let partial_cond = StepExpr::Cmp(
            CmpOp::Ne,
            Box::new(make_rem_expr(StepExpr::Len, k_i)),
            Box::new(StepExpr::Const(0)),
        );
        let next_cnt = StepExpr::If(
            Box::new(chunk_start.clone()),
            Box::new(StepExpr::Const(1)),
            Box::new(StepExpr::Bin(BinOp::Add, Box::new(StepExpr::S1), Box::new(StepExpr::Const(1)))),
        );

        if is_floor || is_ceil {
            let flush_modes: Vec<bool> = match (is_floor, is_ceil) {
                (true, true) => vec![false, true], // All lengths observed happen to be multiples of k: try both!
                (true, false) => vec![false],
                (false, true) => vec![true],
                _ => Vec::new(),
            };
            let mut reducers: Vec<(StepExpr, StepExpr, Option<StepExpr>, Option<StepExpr>)> = Vec::new();
            // Tuple: (chunk_init_val, step_combine_with_s0, optional_emit_post, optional_flush_post)
            for &bop in &[BinOp::Add, BinOp::Sub, BinOp::Mul, BinOp::Min, BinOp::Max, BinOp::BitXor, BinOp::BitOr, BinOp::BitAnd] {
                reducers.push((StepExpr::Item, StepExpr::Bin(bop, Box::new(StepExpr::S0), Box::new(StepExpr::Item)), None, None));
            }
            // Integer chunk mean: s0 / s1 (exact partial divisor) and s0 / k (fixed divisor)
            reducers.push((
                StepExpr::Item,
                StepExpr::Bin(BinOp::Add, Box::new(StepExpr::S0), Box::new(StepExpr::Item)),
                Some(StepExpr::Bin(BinOp::DivEuclid, Box::new(StepExpr::Const(0)), Box::new(StepExpr::Const(k_i)))), // sentinel for div_k
                Some(StepExpr::Bin(BinOp::DivEuclid, Box::new(StepExpr::S0), Box::new(StepExpr::S1))),
            ));
            reducers.push((
                StepExpr::Item,
                StepExpr::Bin(BinOp::Add, Box::new(StepExpr::S0), Box::new(StepExpr::Item)),
                Some(StepExpr::Bin(BinOp::DivEuclid, Box::new(StepExpr::Const(0)), Box::new(StepExpr::Const(k_i)))),
                Some(StepExpr::Bin(BinOp::DivEuclid, Box::new(StepExpr::S0), Box::new(StepExpr::Const(k_i)))),
            ));
            // Modular chunk folds & polynomial/base-a folds (e.g. base-2/4/10 packing & rolling chunk hash)
            for &m in &mods {
                for &bop in &[BinOp::Add, BinOp::Sub, BinOp::Mul] {
                    reducers.push((
                        make_rem_expr(StepExpr::Item, m),
                        make_rem_expr(StepExpr::Bin(bop, Box::new(StepExpr::S0), Box::new(StepExpr::Item)), m),
                        None,
                        None,
                    ));
                }
                for &base in &[2i64, 3, 4, 5, 8, 10] {
                    let comb = make_rem_expr(
                        StepExpr::Bin(BinOp::Add, Box::new(StepExpr::Bin(BinOp::Mul, Box::new(StepExpr::Const(base)), Box::new(StepExpr::S0))), Box::new(StepExpr::Item)),
                        m,
                    );
                    reducers.push((make_rem_expr(StepExpr::Item, m), comb, None, None));
                }
            }
            for &base in &[2i64, 4, 8, 10] {
                let comb = StepExpr::Bin(BinOp::Add, Box::new(StepExpr::Bin(BinOp::Mul, Box::new(StepExpr::Const(base)), Box::new(StepExpr::S0))), Box::new(StepExpr::Item));
                reducers.push((StepExpr::Item, comb, None, None));
            }

            'chunk_try: for &reset_chunk in &[true, false] {
                for (init_e, comb_e, post_e, flush_e) in &reducers {
                    let cur_acc = if reset_chunk {
                        StepExpr::If(Box::new(chunk_start.clone()), Box::new(init_e.clone()), Box::new(comb_e.clone()))
                    } else {
                        comb_e.clone()
                    };
                    let emit_val = match post_e {
                        Some(_) => StepExpr::Bin(BinOp::DivEuclid, Box::new(cur_acc.clone()), Box::new(StepExpr::Const(k_i))),
                        None => cur_acc.clone(),
                    };
                    for &do_flush in &flush_modes {
                        let flush = if do_flush {
                            let fv = match flush_e {
                                Some(fe) => fe.clone(),
                                None => StepExpr::S0,
                            };
                            FlushRule::If { cond: partial_cond.clone(), vals: vec![fv] }
                        } else {
                            FlushRule::None
                        };
                        let op = SeqOp::Transduce(Transducer {
                            dir: ScanDir::L2R,
                            init_s0: ScalarVal::Const(0),
                            init_s1: ScalarVal::Const(0),
                            step_emit: EmitRule::IfOne { cond: emit_cond.clone(), val: emit_val.clone() },
                            next_s0: cur_acc.clone(),
                            next_s1: if flush_e.is_some() { next_cnt.clone() } else { StepExpr::Const(0) },
                            flush,
                        });
                        if data.iter().all(|(xs, aux, inp, ys)| eval_seq_op(&op, xs, aux, inp) == *ys) {
                            ops.push(op);
                            if !is_floor || !is_ceil {
                                break 'chunk_try;
                            }
                        }
                    }
                }
            }

            // General Linear Chunk-Tuple Solver: y_j = bias + sum_{t=0..k} w_t * x_{j*k + t}
            if ops.is_empty() && k <= 5 {
                let p = k + 1;
                let mut ata = vec![vec![0.0f64; p]; p];
                let mut aty = vec![0.0f64; p];
                let mut n_full = 0usize;
                for (xs, _, _, ys) in data {
                    let nf = xs.len() / k;
                    for j in 0..nf {
                        let mut row = vec![0.0f64; p];
                        for t in 0..k { row[t] = xs[j * k + t] as f64; }
                        row[k] = 1.0;
                        let yt = ys[j] as f64;
                        for r in 0..p {
                            aty[r] += row[r] * yt;
                            for c in 0..p { ata[r][c] += row[r] * row[c]; }
                        }
                        n_full += 1;
                    }
                }
                if n_full >= p {
                    for i in 0..p { ata[i][i] += 1e-9; }
                    if let Some(sol) = solve_linear_system(ata, aty) {
                        let mut taps = Vec::with_capacity(k);
                        let mut exact_w = true;
                        for t in 0..k {
                            let w = sol[t].round() as i64;
                            if (sol[t] - w as f64).abs() > 0.05 || w.abs() > 64 { exact_w = false; break; }
                            let off = (t as i32) - ((k - 1) as i32);
                            taps.push((off, w));
                        }
                        let bias = sol[k].round() as i64;
                        if exact_w && (sol[k] - bias as f64).abs() <= 0.05 && bias.abs() <= 64 {
                            let val_e = build_linear_step_expr(&taps, bias, PadMode::Const(0), None, None);
                            let flush_cands: Vec<FlushRule> = if is_floor && !is_ceil {
                                vec![FlushRule::None]
                            } else {
                                // For partial final chunk (len % k != 0), try common partial flush projections (s0 = sum, last item, w0*s0 + bias).
                                let mut fc = vec![
                                    FlushRule::If { cond: partial_cond.clone(), vals: vec![StepExpr::S0] },
                                    FlushRule::If { cond: partial_cond.clone(), vals: vec![StepExpr::SeqRel { offset: -1, pad_mode: PadMode::Const(0) }] },
                                ];
                                let w0 = taps[0].1;
                                let w0_s0 = StepExpr::Bin(BinOp::Add, Box::new(StepExpr::Bin(BinOp::Mul, Box::new(StepExpr::Const(w0)), Box::new(StepExpr::S0))), Box::new(StepExpr::Const(bias)));
                                fc.push(FlushRule::If { cond: partial_cond.clone(), vals: vec![w0_s0] });
                                if is_floor { fc.insert(0, FlushRule::None); }
                                fc
                            };
                            let sum_chunk = StepExpr::If(
                                Box::new(chunk_start.clone()),
                                Box::new(StepExpr::Item),
                                Box::new(StepExpr::Bin(BinOp::Add, Box::new(StepExpr::S0), Box::new(StepExpr::Item))),
                            );
                            for fl in flush_cands {
                                let op = SeqOp::Transduce(Transducer {
                                    dir: ScanDir::L2R,
                                    init_s0: ScalarVal::Const(0),
                                    init_s1: ScalarVal::Const(0),
                                    step_emit: EmitRule::IfOne { cond: emit_cond.clone(), val: val_e.clone() },
                                    next_s0: sum_chunk.clone(),
                                    next_s1: StepExpr::Const(0),
                                    flush: fl,
                                });
                                if data.iter().all(|(xs, aux, inp, ys)| eval_seq_op(&op, xs, aux, inp) == *ys) {
                                    ops.push(op);
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }

        // Expanding periodic-checksum folds: emit [Item, chunk_acc] at phase (idx+1)%k == 0 else [Item]
        if ops.is_empty() && (is_exp_floor || is_exp_ceil) {
            let mut exp_accs: Vec<(StepExpr, StepExpr)> = vec![
                (StepExpr::Item, StepExpr::Bin(BinOp::Add, Box::new(StepExpr::S0), Box::new(StepExpr::Item))),
                (StepExpr::Item, StepExpr::Bin(BinOp::BitXor, Box::new(StepExpr::S0), Box::new(StepExpr::Item))),
                (StepExpr::Item, StepExpr::Bin(BinOp::Max, Box::new(StepExpr::S0), Box::new(StepExpr::Item))),
                (StepExpr::Item, StepExpr::Bin(BinOp::Min, Box::new(StepExpr::S0), Box::new(StepExpr::Item))),
            ];
            for &m in &mods {
                exp_accs.push((
                    make_rem_expr(StepExpr::Item, m),
                    make_rem_expr(StepExpr::Bin(BinOp::Add, Box::new(StepExpr::S0), Box::new(StepExpr::Item)), m),
                ));
            }
            'exp_try: for (init_e, comb_e) in exp_accs {
                let cur_acc = StepExpr::If(Box::new(chunk_start.clone()), Box::new(init_e), Box::new(comb_e));
                let flush = if is_exp_ceil && !is_exp_floor {
                    FlushRule::If { cond: partial_cond.clone(), vals: vec![StepExpr::S0] }
                } else {
                    FlushRule::None
                };
                let op = SeqOp::Transduce(Transducer {
                    dir: ScanDir::L2R,
                    init_s0: ScalarVal::Const(0),
                    init_s1: ScalarVal::Const(0),
                    step_emit: EmitRule::CondList {
                        cond: emit_cond.clone(),
                        then_vals: vec![StepExpr::Item, cur_acc.clone()],
                        else_vals: vec![StepExpr::Item],
                    },
                    next_s0: cur_acc,
                    next_s1: StepExpr::Const(0),
                    flush,
                });
                if data.iter().all(|(xs, aux, inp, ys)| eval_seq_op(&op, xs, aux, inp) == *ys) {
                    ops.push(op);
                    break 'exp_try;
                }
            }
        }
        if !ops.is_empty() {
            return ops;
        }
    }

    // Part B: Predicate-gated shrinking folds (accumulate until learned trigger predicate fires!)
    if shorter_any && !fast_mode {
        let mut uniq_x = BTreeSet::new();
        for (xs, _, _, _) in data {
            for &x in xs {
                if uniq_x.len() < 16 { uniq_x.insert(x); }
            }
        }
        let mut trig_preds = Vec::new();
        for &t in &uniq_x {
            trig_preds.push(StepExpr::Cmp(CmpOp::Eq, Box::new(StepExpr::Item), Box::new(StepExpr::Const(t))));
            trig_preds.push(StepExpr::Cmp(CmpOp::Ge, Box::new(StepExpr::Item), Box::new(StepExpr::Const(t))));
            trig_preds.push(StepExpr::Cmp(CmpOp::Le, Box::new(StepExpr::Item), Box::new(StepExpr::Const(t))));
        }
        for m in [2i64, 3] {
            trig_preds.push(StepExpr::Cmp(CmpOp::Eq, Box::new(make_rem_expr(StepExpr::Item, m)), Box::new(StepExpr::Const(0))));
        }

        let mut red_rules: Vec<(StepExpr, StepExpr)> = vec![
            (StepExpr::Item, StepExpr::Bin(BinOp::Add, Box::new(StepExpr::S0), Box::new(StepExpr::Item))),
            (StepExpr::Item, StepExpr::Bin(BinOp::BitXor, Box::new(StepExpr::S0), Box::new(StepExpr::Item))),
            (StepExpr::Item, StepExpr::Bin(BinOp::Max, Box::new(StepExpr::S0), Box::new(StepExpr::Item))),
            (StepExpr::Item, StepExpr::Bin(BinOp::Min, Box::new(StepExpr::S0), Box::new(StepExpr::Item))),
            (StepExpr::Const(1), StepExpr::Bin(BinOp::Add, Box::new(StepExpr::S0), Box::new(StepExpr::Const(1)))),
        ];
        for &m in mods.iter().take(2) {
            red_rules.push((
                make_rem_expr(StepExpr::Item, m),
                make_rem_expr(StepExpr::Bin(BinOp::Add, Box::new(StepExpr::S0), Box::new(StepExpr::Item)), m),
            ));
        }

        let s1_gt0 = StepExpr::Cmp(CmpOp::Gt, Box::new(StepExpr::S1), Box::new(StepExpr::Const(0)));
        'pred_fold: for trig in &trig_preds {
            // Fast length check before constructing reducers!
            let mut match_inc_no = true;
            let mut match_inc_fl = true;
            let mut match_exc_fl = true;
            let mut match_exc_no = true;
            let dummy = Input::default();
            for (xs, _, _, ys) in data {
                let n = xs.len();
                let mut trigs = 0usize;
                let mut seg_nonempty = false;
                let mut exc_emits = 0usize;
                let mut exc_trailing = false;
                for si in 0..n {
                    let f = eval_step_expr(trig, xs[si], si as i64, n as i64, 0, 0, xs, ScanDir::L2R, &dummy) != 0;
                    if f {
                        trigs += 1;
                        if seg_nonempty { exc_emits += 1; }
                        seg_nonempty = false;
                        exc_trailing = false;
                    } else {
                        seg_nonempty = true;
                        exc_trailing = true;
                    }
                }
                let inc_trailing = n > 0 && eval_step_expr(trig, xs[n - 1], (n - 1) as i64, n as i64, 0, 0, xs, ScanDir::L2R, &dummy) == 0;
                if ys.len() != trigs { match_inc_no = false; }
                if ys.len() != trigs + if inc_trailing { 1 } else { 0 } { match_inc_fl = false; }
                if ys.len() != exc_emits { match_exc_no = false; }
                if ys.len() != exc_emits + if exc_trailing { 1 } else { 0 } { match_exc_fl = false; }
                if !match_inc_no && !match_inc_fl && !match_exc_no && !match_exc_fl {
                    break;
                }
            }
            if !match_inc_no && !match_inc_fl && !match_exc_no && !match_exc_fl {
                continue;
            }
            for (init_e, comb_e) in &red_rules {
                let acc_if_cur = StepExpr::If(Box::new(s1_gt0.clone()), Box::new(comb_e.clone()), Box::new(init_e.clone()));
                // Trigger-included: combine item into cur, emit on trig and reset s0=0, s1=0
                if match_inc_no || match_inc_fl {
                    for &do_fl in &[false, true] {
                        if do_fl && !match_inc_fl { continue; }
                        if !do_fl && !match_inc_no { continue; }
                        let flush = if do_fl { FlushRule::If { cond: s1_gt0.clone(), vals: vec![StepExpr::S0] } } else { FlushRule::None };
                        let op = SeqOp::Transduce(Transducer {
                            dir: ScanDir::L2R,
                            init_s0: ScalarVal::Const(0),
                            init_s1: ScalarVal::Const(0),
                            step_emit: EmitRule::IfOne { cond: trig.clone(), val: acc_if_cur.clone() },
                            next_s0: StepExpr::If(Box::new(trig.clone()), Box::new(StepExpr::Const(0)), Box::new(acc_if_cur.clone())),
                            next_s1: StepExpr::If(
                                Box::new(trig.clone()),
                                Box::new(StepExpr::Const(0)),
                                Box::new(StepExpr::Bin(BinOp::Add, Box::new(StepExpr::S1), Box::new(StepExpr::Const(1)))),
                            ),
                            flush,
                        });
                        if data.iter().all(|(xs, aux, inp, ys)| eval_seq_op(&op, xs, aux, inp) == *ys) {
                            ops.push(op);
                            break 'pred_fold;
                        }
                    }
                }
                // Delimiter-excluded: emit s0 if trig && s1 > 0, reset on trig, else accumulate
                if match_exc_no || match_exc_fl {
                    for &do_fl in &[false, true] {
                        if do_fl && !match_exc_fl { continue; }
                        if !do_fl && !match_exc_no { continue; }
                        let flush = if do_fl { FlushRule::If { cond: s1_gt0.clone(), vals: vec![StepExpr::S0] } } else { FlushRule::None };
                        let op = SeqOp::Transduce(Transducer {
                            dir: ScanDir::L2R,
                            init_s0: ScalarVal::Const(0),
                            init_s1: ScalarVal::Const(0),
                            step_emit: EmitRule::IfOne {
                                cond: StepExpr::Bin(BinOp::Mul, Box::new(trig.clone()), Box::new(s1_gt0.clone())),
                                val: StepExpr::S0,
                            },
                            next_s0: StepExpr::If(Box::new(trig.clone()), Box::new(StepExpr::Const(0)), Box::new(acc_if_cur.clone())),
                            next_s1: StepExpr::If(
                                Box::new(trig.clone()),
                                Box::new(StepExpr::Const(0)),
                                Box::new(StepExpr::Bin(BinOp::Add, Box::new(StepExpr::S1), Box::new(StepExpr::Const(1)))),
                            ),
                            flush,
                        });
                        if data.iter().all(|(xs, aux, inp, ys)| eval_seq_op(&op, xs, aux, inp) == *ys) {
                            ops.push(op);
                            break 'pred_fold;
                        }
                    }
                }
            }
        }
    }

    ops
}

fn instantiate_abs_stage(
    st: &AbsStage,
    data: &[(Vec<i64>, Vec<i64>, Input, Vec<i64>)],
    has_aux: bool,
    extra_mods: &[i64],
    rng: &mut Rng,
) -> Vec<SeqOp> {
    match st {
        AbsStage::Broadcast { op_tag } => {
            let filter = if *op_tag == 255 { None } else { BinOp::from_tag(*op_tag) };
            let mut v = gen_broadcast_ops(data, filter, extra_mods);
            if v.is_empty() && filter.is_some() {
                v = gen_broadcast_ops(data, None, extra_mods);
            }
            v
        }
        AbsStage::Zip { aux_tag: _, op_tag: _ } => gen_zip_ops(data, has_aux),
        AbsStage::Structural { kind } => match kind {
            0 => vec![SeqOp::Reverse],
            1 => vec![SeqOp::SortAsc],
            2 => vec![SeqOp::SortDesc],
            3 => vec![SeqOp::UniqueGlobal],
            4 => vec![SeqOp::Stride { step: 2, offset: 0 }, SeqOp::Stride { step: 2, offset: 1 }],
            5 => vec![SeqOp::Drop(ScalarVal::Const(1))],
            6 => vec![SeqOp::TakeRight(ScalarVal::Const(1))],
            _ => gen_structural_ops(data),
        },
        AbsStage::LinearRec { dir_tag } => {
            let dir = ScanDir::from_tag(*dir_tag).unwrap_or(ScanDir::L2R);
            solve_linear_rec_for_dir(data, dir)
        }
        AbsStage::EuclidRec { dir_tag } => {
            let dir = ScanDir::from_tag(*dir_tag).unwrap_or(ScanDir::L2R);
            solve_euclid_rec_for_dir(data, dir, extra_mods)
        }
        AbsStage::ClampRec { dir_tag } => {
            let dir = ScanDir::from_tag(*dir_tag).unwrap_or(ScanDir::L2R);
            solve_clamp_rec_for_dir(data, dir)
        }
        AbsStage::AdjDiff { zero_based } => {
            let mut v = vec![
                SeqOp::Transduce(make_lag1_transducer(BinOp::Sub, *zero_based)),
                SeqOp::Transduce(make_lag1_transducer(BinOp::Add, *zero_based)),
            ];
            v.extend(gen_lag_and_window_ops(data, extra_mods));
            v
        }
        AbsStage::Filter { .. } => gen_filter_ops(data),
        AbsStage::Rle { count_first } => vec![SeqOp::Transduce(make_rle(*count_first)), SeqOp::Transduce(make_rle(!*count_first))],
        AbsStage::Rld { count_first } => vec![SeqOp::Transduce(make_rld(*count_first))],
        AbsStage::PairEuclid | AbsStage::Escape | AbsStage::DelimFold => gen_multi_emit_ops(data),
        AbsStage::NeuralRnnSpec { dir_tag, hdim, act_tag, input_lags, final_only } => {
            if FREEZE_NEURAL {
                return Vec::new();
            }
            let dir = ScanDir::from_tag(*dir_tag).unwrap_or(ScanDir::L2R);
            let act = Activation::from_tag(*act_tag).unwrap_or(Activation::Relu);
            let pairs: Vec<(Vec<i64>, Vec<i64>)> = data.iter().map(|(x, _, _, y)| (x.clone(), y.clone())).collect();
            if let Some(net) = train_neural_rnn(&pairs, dir, (*hdim as usize).clamp(1, 3), act, (*input_lags as usize).min(3), false, 1, false, *final_only, None, None, 6, 360, rng) {
                vec![SeqOp::NeuralRnn(net)]
            } else {
                Vec::new()
            }
        }
        AbsStage::NeuralMlpSpec { radius, hdim, act_tag, causal_only, cyclic_pad } => {
            if FREEZE_NEURAL {
                return Vec::new();
            }
            let act = Activation::from_tag(*act_tag).unwrap_or(Activation::Relu);
            let pairs: Vec<(Vec<i64>, Vec<i64>)> = data.iter().map(|(x, _, _, y)| (x.clone(), y.clone())).collect();
            if let Some(net) = train_neural_mlp(&pairs, (*radius as usize).min(3), *causal_only, *cyclic_pad, (*hdim as usize).clamp(2, 4), act, None, None, 4, 280, rng) {
                vec![SeqOp::NeuralMlp(net)]
            } else {
                Vec::new()
            }
        }
        AbsStage::ModeSwitch { dir_tag } => synth_mode_switch_and_mealy(data, extra_mods, *dir_tag != 0, false),
        AbsStage::MealySpec { dir_tag, .. } => {
            let dir = ScanDir::from_tag(*dir_tag).unwrap_or(ScanDir::L2R);
            let mut v = Vec::new();
            if let Some(m) = synth_mealy_state_merging(data, dir) {
                v.push(SeqOp::Mealy(m));
            }
            if v.is_empty() {
                v = synth_mode_switch_and_mealy(data, extra_mods, *dir_tag != 0, false);
            }
            v
        }
        AbsStage::MultiLagWindow { .. } => synth_multi_lag_windows(data, extra_mods, false),
        AbsStage::PhaseFold { .. } => synth_phase_and_chunk_folds(data, extra_mods, true),
        AbsStage::PredFold => synth_phase_and_chunk_folds(data, extra_mods, false),
    }
}

fn synth_seq_ops(
    data: &[(Vec<i64>, Vec<i64>, Input, Vec<i64>)],
    has_aux: bool,
    is_int_seq: bool,
    allow_neural: bool,
    extra_mods: &[i64],
    sig: &CausalSig,
    guide_probs: &[f64; GUIDE_OUT],
    mem: &MemoryState,
    fast_mode: bool,
    rng: &mut Rng,
    stats: &mut SynthStats,
) -> Vec<SeqCand> {
    if data.is_empty() {
        return Vec::new();
    }
    let n_obs = data.len();
    let mut best_list: Vec<SeqCand> = Vec::new();

    let push_cand = |c: SeqCand, list: &mut Vec<SeqCand>| {
        // Keep bounded top-12 distinct candidates sorted by total score.
        list.push(c);
        list.sort_by(|a, b| a.total.total_cmp(&b.total));
        if list.len() > 12 {
            list.truncate(12);
        }
    };

    // Baseline: identity (empty ops pipeline).
    push_cand(eval_seq_cand(Vec::new(), data, stats), &mut best_list);
    if best_list[0].exact == n_obs && best_list[0].comp <= 0.1 {
        return best_list;
    }

    // 1. Try stored parametric multi-hole abstractions from transferable memory FIRST!
    // Support cross-codec transfer (prefer matching is_int_seq, then cross-codec abstractions).
    let mut abs_sorted: Vec<&ParamAbstraction> = mem.abstractions.iter().collect();
    abs_sorted.sort_by(|a, b| {
        let ma = a.is_int_seq == is_int_seq;
        let mb = b.is_int_seq == is_int_seq;
        mb.cmp(&ma).then_with(|| b.uses.cmp(&a.uses))
    });

    for abs in abs_sorted.iter().take(12) {
        if !allow_neural && abs.stages.iter().any(|s| matches!(s, AbsStage::NeuralRnnSpec { .. } | AbsStage::NeuralMlpSpec { .. })) {
            continue;
        }
        if abs.stages.len() == 1 {
            let cands = instantiate_abs_stage(&abs.stages[0], data, has_aux, extra_mods, rng);
            for op in cands {
                let res = eval_seq_cand(vec![op], data, stats);
                let hit = res.exact == n_obs;
                push_cand(res, &mut best_list);
                if hit {
                    stats.abstraction_hits += 1;
                    // Return early if memory abstraction immediately solved the task cleanly!
                    if best_list[0].exact == n_obs && best_list[0].comp < 220.0 {
                        return best_list;
                    }
                }
            }
        } else if abs.stages.len() == 2 {
            // Multi-hole 2-stage instantiation: instantiate stage 1, transform inputs, then fill stage 2 holes!
            let s1_ops = instantiate_abs_stage_for_first(&abs.stages[0], data, has_aux, extra_mods, rng);
            for op1 in s1_ops.into_iter().take(16) {
                let mid_data: Vec<(Vec<i64>, Vec<i64>, Input, Vec<i64>)> = data.iter().map(|(x, a, inp, y)| {
                    let mid = eval_seq_op(&op1, x, a, inp);
                    (mid, a.clone(), inp.clone(), y.clone())
                }).collect();
                let s2_ops = instantiate_abs_stage(&abs.stages[1], &mid_data, has_aux, extra_mods, rng);
                for op2 in s2_ops {
                    let res = eval_seq_cand(vec![op1.clone(), op2], data, stats);
                    let hit = res.exact == n_obs;
                    push_cand(res, &mut best_list);
                    if hit {
                        stats.abstraction_hits += 1;
                        if best_list[0].exact == n_obs {
                            return best_list;
                        }
                    }
                }
            }
        }
    }

    // 2. Priority-ordered depth-1 families driven by NeuralGuide + CausalSig!
    let same_len_all = data.iter().all(|(x, _, _, y)| x.len() == y.len());
    let shorter_any = data.iter().any(|(x, _, _, y)| y.len() < x.len());
    let longer_any = data.iter().any(|(x, _, _, y)| y.len() > x.len());
    let final_only_all = data.iter().all(|(_, _, _, y)| y.len() == 1);

    // Family IDs:
    // 0: Broadcast, 1: Zip, 2: Structural, 3: Lag1/Window, 4: LinearRecL2R, 5: LinearRecR2L,
    // 6: EuclidRecL2R, 7: EuclidRecR2L, 8: ClampRecL2R, 9: ClampRecR2L,
    // 10: Filter, 11: MultiEmit, 12: ByteRange, 13: NeuralRnn, 14: NeuralMlp,
    // 15: MultiLagWindow, 16: ModeSwitch/Mealy, 17: Phase/Chunk/PredFolds
    let mut family_prio: Vec<(usize, f64)> = vec![
        (0, 0.70 + 0.5 * guide_probs[CH_BROADCAST] + if sig.probed && sig.locality_radius == 0 { 0.4 } else { 0.0 }),
        (1, 0.55 + 0.5 * guide_probs[CH_ZIP] + if has_aux { 0.45 } else { 0.0 }),
        (2, 0.55 + 0.5 * guide_probs[CH_STRUCTURAL] + if final_only_all { 0.4 } else { 0.0 }),
        (3, 0.50 + 0.4 * guide_probs[CH_TRANS_L2R] + if sig.probed && sig.locality_radius == 1 { 0.4 } else { 0.0 }),
        (15, 0.54 + 0.4 * guide_probs[CH_TRANS_L2R] + if sig.probed && sig.locality_radius >= 2 && sig.locality_radius <= 3 { 0.55 } else { 0.0 }),
        (4, 0.52 + 0.5 * guide_probs[CH_TRANS_LINREC] + 0.3 * guide_probs[CH_TRANS_L2R] + if sig.dir_l2r { 0.35 } else { 0.0 }),
        (5, 0.35 + 0.5 * guide_probs[CH_TRANS_R2L] + if sig.dir_r2l { 0.55 } else { 0.0 }),
        (6, 0.48 + 0.5 * guide_probs[CH_TRANS_EUCLID] + if sig.dir_l2r { 0.25 } else { 0.0 }),
        (7, 0.30 + 0.4 * guide_probs[CH_TRANS_R2L] + 0.3 * guide_probs[CH_TRANS_EUCLID] + if sig.dir_r2l { 0.45 } else { 0.0 }),
        (8, 0.46 + 0.5 * guide_probs[CH_TRANS_CLAMP] + if sig.dir_l2r && sig.nonlinearity > 0.1 { 0.35 } else { 0.0 }),
        (9, 0.28 + 0.4 * guide_probs[CH_TRANS_R2L] + 0.3 * guide_probs[CH_TRANS_CLAMP] + if sig.dir_r2l { 0.40 } else { 0.0 }),
        (16, if same_len_all { 0.53 + 0.4 * guide_probs[CH_TRANS_L2R] + if sig.state_persistence || sig.nonlinearity > 0.05 { 0.40 } else { 0.0 } } else { -1.0 }),
        (17, if shorter_any || longer_any { 0.72 + 0.4 * guide_probs[CH_TRANS_MULTI] + 0.3 * guide_probs[CH_TRANS_FILTER] } else { -1.0 }),
        (10, 0.45 + 0.5 * guide_probs[CH_TRANS_FILTER] + if shorter_any { 0.55 } else { -0.3 }),
        (11, 0.45 + 0.5 * guide_probs[CH_TRANS_MULTI] + if longer_any || sig.var_length_on_val { 0.55 } else { -0.2 }),
        (12, if !is_int_seq && same_len_all { 0.62 } else { -1.0 }),
        (13, if FREEZE_NEURAL || !allow_neural { -10.0 } else { 0.32 + 0.55 * guide_probs[CH_NEURAL_RNN] + if sig.state_persistence && sig.nonlinearity > 0.1 { 0.35 } else { 0.0 } }),
        (14, if FREEZE_NEURAL || !allow_neural { -10.0 } else { 0.30 + 0.55 * guide_probs[CH_NEURAL_MLP] + if sig.probed && sig.locality_radius >= 0 && sig.locality_radius <= 3 && sig.nonlinearity > 0.1 { 0.35 } else { 0.0 } }),
    ];
    family_prio.sort_by(|a, b| b.1.total_cmp(&a.1));

    let mut depth1_pool: Vec<SeqCand> = Vec::new();
    let max_cands_d1 = if fast_mode { 320usize } else { 960usize };

    for (fam, prio) in &family_prio {
        if *prio < 0.0 {
            continue;
        }
        // Once we have a clean exact symbolic fit, skip expensive neural training.
        if (*fam == 13 || *fam == 14) && !best_list.is_empty() && best_list[0].exact == n_obs && best_list[0].comp <= 75.0 {
            continue;
        }
        if stats.candidates_evaluated >= max_cands_d1 && !best_list.is_empty() && best_list[0].exact == n_obs {
            break;
        }

        let ops_batch: Vec<SeqOp> = match *fam {
            0 => gen_broadcast_ops(data, None, extra_mods),
            1 => gen_zip_ops(data, has_aux),
            2 => gen_structural_ops(data),
            3 => gen_lag_and_window_ops(data, extra_mods),
            4 => solve_linear_rec_for_dir(data, ScanDir::L2R),
            5 => {
                let mut v = solve_linear_rec_for_dir(data, ScanDir::R2LKeepOrder);
                v.extend(solve_linear_rec_for_dir(data, ScanDir::R2LRevOrder));
                v
            }
            6 => solve_euclid_rec_for_dir(data, ScanDir::L2R, extra_mods),
            7 => solve_euclid_rec_for_dir(data, ScanDir::R2LKeepOrder, extra_mods),
            8 => solve_clamp_rec_for_dir(data, ScanDir::L2R),
            9 => solve_clamp_rec_for_dir(data, ScanDir::R2LKeepOrder),
            10 => gen_filter_ops(data),
            11 => gen_multi_emit_ops(data),
            12 => gen_byte_range_ops(data),
            15 => synth_multi_lag_windows(data, extra_mods, fast_mode),
            16 => synth_mode_switch_and_mealy(data, extra_mods, sig.dir_r2l, fast_mode),
            17 => synth_phase_and_chunk_folds(data, extra_mods, fast_mode),
            13 => {
                let mut nets = Vec::new();
                let pairs: Vec<(Vec<i64>, Vec<i64>)> = data.iter().map(|(x, _, _, y)| (x.clone(), y.clone())).collect();
                let restarts = if fast_mode { 2 } else { 8 };
                let epochs = if fast_mode { 180 } else { 520 };
                let dirs: Vec<ScanDir> = if sig.dir_r2l && !sig.dir_l2r {
                    vec![ScanDir::R2LKeepOrder, ScanDir::L2R]
                } else if sig.dir_l2r && !sig.dir_r2l {
                    vec![ScanDir::L2R]
                } else {
                    vec![ScanDir::L2R, ScanDir::R2LKeepOrder]
                };

                if same_len_all || final_only_all {
                    let fin = !same_len_all && final_only_all;
                    let mut configs: Vec<(usize, Activation, usize)> = vec![
                        (2, Activation::Relu, 0),
                        (1, Activation::Relu, 0),
                        (2, Activation::Linear, 0),
                        (2, Activation::Tanh, 0),
                        (3, Activation::Relu, 0),
                        (2, Activation::Relu, 1),
                    ];
                    if sig.locality_radius >= 2 || !fast_mode {
                        configs.push((2, Activation::Relu, 2));
                        configs.push((2, Activation::Relu, 3));
                    }
                    let limit = if fast_mode { 2 } else { configs.len() };
                    'rnn_loop: for &dir in &dirs {
                        for &(hdim, act, lags) in &configs[..limit] {
                            if let Some(net) = train_neural_rnn(&pairs, dir, hdim, act, lags, false, 1, false, fin, None, None, restarts, epochs, rng) {
                                let (_, ex, tot) = eval_rnn_mse_and_exact(&net, &pairs);
                                nets.push(SeqOp::NeuralRnn(net));
                                if tot > 0 && ex == tot {
                                    break 'rnn_loop;
                                }
                            }
                        }
                    }
                } else if shorter_any {
                    // Check strided chunk-folding RNN first if lengths follow floor(n/k) or ceil(n/k).
                    let mut trained_strided = false;
                    for k in 2usize..=4 {
                        let is_fl = pairs.iter().all(|(x, y)| y.len() == x.len() / k);
                        let is_cl = pairs.iter().all(|(x, y)| y.len() == (x.len() + k - 1) / k);
                        if is_fl || is_cl {
                            let flp = is_cl && !is_fl;
                            if let Some(net) = train_neural_rnn(&pairs, ScanDir::L2R, 2, Activation::Relu, 0, false, k, flp, false, None, None, restarts, epochs, rng) {
                                nets.push(SeqOp::NeuralRnn(net));
                                trained_strided = true;
                            }
                            break;
                        }
                    }
                    if !trained_strided {
                        if let Some(net) = train_neural_rnn_filter(&pairs, ScanDir::L2R, 2, Activation::Relu, restarts, epochs, rng) {
                            nets.push(SeqOp::NeuralRnn(net));
                        }
                    }
                }
                nets
            }
            14 => {
                let mut nets = Vec::new();
                if same_len_all {
                    let pairs: Vec<(Vec<i64>, Vec<i64>)> = data.iter().map(|(x, _, _, y)| (x.clone(), y.clone())).collect();
                    let restarts = if fast_mode { 2 } else { 4 };
                    let epochs = if fast_mode { 200 } else { 320 };
                    let causal_hint = sig.dir_l2r && !sig.dir_r2l;
                    let mut cfgs: Vec<(usize, bool, bool, usize, Activation)> = Vec::new();
                    if sig.locality_radius >= 2 && sig.locality_radius <= 3 {
                        let r = sig.locality_radius as usize;
                        cfgs.push((r, causal_hint, false, 3, Activation::Relu));
                        cfgs.push((r, !causal_hint, false, 3, Activation::Relu));
                        cfgs.push((r, causal_hint, true, 3, Activation::Relu));
                    }
                    cfgs.push((0, false, false, 3, Activation::Relu));
                    cfgs.push((1, false, false, 3, Activation::Relu));
                    cfgs.push((2, true, false, 3, Activation::Relu));
                    cfgs.push((3, true, false, 3, Activation::Relu));
                    cfgs.push((1, false, false, 4, Activation::Tanh));
                    let limit = if fast_mode { 2 } else { cfgs.len().min(6) };
                    for &(rad, causal, cyc, hdim, act) in &cfgs[..limit] {
                        if let Some(net) = train_neural_mlp(&pairs, rad, causal, cyc, hdim, act, None, None, restarts, epochs, rng) {
                            let (_, ex, tot) = eval_mlp_mse_and_exact(&net, &pairs);
                            nets.push(SeqOp::NeuralMlp(net));
                            if tot > 0 && ex == tot {
                                break;
                            }
                        }
                    }
                }
                nets
            }
            _ => Vec::new(),
        };

        for op in ops_batch {
            let res = eval_seq_cand(vec![op], data, stats);
            let perfect = res.exact == n_obs;
            if depth1_pool.len() < 48 {
                depth1_pool.push(SeqCand { ops: res.ops.clone(), loss: res.loss, comp: res.comp, total: res.total, exact: res.exact });
            } else if res.total < depth1_pool[depth1_pool.len() - 1].total {
                depth1_pool.push(SeqCand { ops: res.ops.clone(), loss: res.loss, comp: res.comp, total: res.total, exact: res.exact });
                depth1_pool.sort_by(|a, b| a.total.total_cmp(&b.total));
                depth1_pool.truncate(48);
            }
            push_cand(res, &mut best_list);
            if perfect && best_list[0].comp <= 20.0 {
                return best_list;
            }
        }
    }

    // 3. Depth-2 Compositional Beam Search (when depth-1 did not achieve exact fit!)
    let need_d2 = best_list.is_empty() || best_list[0].exact < n_obs;
    if need_d2 {
        depth1_pool.sort_by(|a, b| a.total.total_cmp(&b.total));
        // Seed beam with canonical structural/elementary pre-stages FIRST, then top depth-1 partial fits.
        let mut pre_ops: Vec<SeqOp> = vec![
            SeqOp::Reverse,
            SeqOp::SortAsc,
            SeqOp::SortDesc,
            SeqOp::BroadcastScalar { op: BinOp::Mul, rhs: ScalarVal::Const(2), swap: false },
            SeqOp::BroadcastScalar { op: BinOp::Add, rhs: ScalarVal::Const(1), swap: false },
            SeqOp::BroadcastScalar { op: BinOp::Sub, rhs: ScalarVal::Const(1), swap: false },
            SeqOp::Transduce(make_linear_rec(ScanDir::L2R, 1, 1, 0, 0)),
            SeqOp::Transduce(make_lag1_transducer(BinOp::Sub, false)),
            SeqOp::Transduce(make_dedup_adj()),
        ];
        for c in depth1_pool.iter().take(if fast_mode { 4 } else { 9 }) {
            if let Some(op) = c.ops.first() {
                if pre_ops.len() < if fast_mode { 11 } else { 18 } {
                    pre_ops.push(op.clone());
                }
            }
        }
        // Also add arg-driven broadcasts as stage-1 prefixes.
        for (_, _, inp, _) in data.iter().take(1) {
            for i in 1..inp.argv.len().min(3) {
                if parse_i64_str(&inp.argv[i]).is_some() {
                    pre_ops.push(SeqOp::BroadcastScalar { op: BinOp::Add, rhs: ScalarVal::ArgInt(i), swap: false });
                    pre_ops.push(SeqOp::BroadcastScalar { op: BinOp::Mul, rhs: ScalarVal::ArgInt(i), swap: false });
                    pre_ops.push(SeqOp::BroadcastScalar { op: BinOp::RemEuclid, rhs: ScalarVal::ArgInt(i), swap: false });
                }
            }
        }

        for op1 in pre_ops {
            let mid_data: Vec<(Vec<i64>, Vec<i64>, Input, Vec<i64>)> = data.iter().map(|(x, a, inp, y)| {
                let mid = eval_seq_op(&op1, x, a, inp);
                (mid, a.clone(), inp.clone(), y.clone())
            }).collect();

            let mut s2_ops = gen_broadcast_ops(&mid_data, None, extra_mods);
            s2_ops.extend(gen_structural_ops(&mid_data));
            s2_ops.extend(solve_linear_rec_for_dir(&mid_data, ScanDir::L2R));
            s2_ops.extend(solve_euclid_rec_for_dir(&mid_data, ScanDir::L2R, extra_mods));
            s2_ops.extend(solve_clamp_rec_for_dir(&mid_data, ScanDir::L2R));
            s2_ops.extend(gen_filter_ops(&mid_data));
            if !fast_mode {
                s2_ops.extend(gen_multi_emit_ops(&mid_data));
            }
            for op2 in s2_ops {
                let res = eval_seq_cand(vec![op1.clone(), op2], data, stats);
                let hit = res.exact == n_obs;
                push_cand(res, &mut best_list);
                if hit {
                    return best_list;
                }
            }
        }
    }

    best_list
}

fn instantiate_abs_stage_for_first(
    st: &AbsStage,
    data: &[(Vec<i64>, Vec<i64>, Input, Vec<i64>)],
    has_aux: bool,
    extra_mods: &[i64],
    rng: &mut Rng,
) -> Vec<SeqOp> {
    let mut ops = instantiate_abs_stage(st, data, has_aux, extra_mods, rng);
    // When stage 1 is a Broadcast/Structural/Clamp/LinearRec before stage 2, also propose small common parameterizations!
    match st {
        AbsStage::Broadcast { op_tag } => {
            let bops: Vec<BinOp> = match BinOp::from_tag(*op_tag) {
                Some(b) => vec![b],
                None => vec![BinOp::Add, BinOp::Sub, BinOp::Mul, BinOp::DivEuclid, BinOp::RemEuclid],
            };
            for b in bops {
                for c in [1i64, 2, 3, -1, 4, 5] {
                    ops.push(SeqOp::BroadcastScalar { op: b, rhs: ScalarVal::Const(c), swap: false });
                }
                for (_, _, inp, _) in data.iter().take(1) {
                    for i in 1..inp.argv.len().min(3) {
                        if parse_i64_str(&inp.argv[i]).is_some() {
                            ops.push(SeqOp::BroadcastScalar { op: b, rhs: ScalarVal::ArgInt(i), swap: false });
                        }
                    }
                }
            }
        }
        AbsStage::LinearRec { dir_tag } => {
            let dir = ScanDir::from_tag(*dir_tag).unwrap_or(ScanDir::L2R);
            ops.push(SeqOp::Transduce(make_linear_rec(dir, 1, 1, 0, 0)));
        }
        _ => {}
    }
    ops
}

// ============================================================================
// Codec Detection, Template Synthesis, Line Synthesis, and Multi-Port Synthesis
// ============================================================================

fn tok_has_leading_zero(tok: &[u8]) -> bool {
    let b = if tok.first() == Some(&b'-') || tok.first() == Some(&b'+') {
        &tok[1..]
    } else {
        tok
    };
    b.len() > 1 && b[0] == b'0'
}

fn parse_int_seq_strict(data: &[u8], codec: &IntSeqCodec) -> Option<Vec<i64>> {
    if data.is_empty() {
        return Some(Vec::new());
    }
    let body = if data.last() == Some(&b'\n') {
        &data[..data.len() - 1]
    } else {
        data
    };
    if body.is_empty() {
        return Some(Vec::new());
    }
    let sep = &codec.sep;
    if sep.is_empty() {
        return None;
    }
    let mut out = Vec::new();
    let mut start = 0usize;
    let slen = sep.len();
    while start <= body.len() {
        let mut found = None;
        if slen == 1 {
            let sb = sep[0];
            let mut k = start;
            while k < body.len() {
                if body[k] == sb {
                    found = Some(k);
                    break;
                }
                k += 1;
            }
        } else if body.len() >= start + slen {
            let mut k = start;
            while k + slen <= body.len() {
                if &body[k..k + slen] == sep.as_slice() {
                    found = Some(k);
                    break;
                }
                k += 1;
            }
        }
        let end = match found {
            Some(pos) => pos,
            None => body.len(),
        };
        let tok = &body[start..end];
        if tok_has_leading_zero(tok) {
            return None;
        }
        let v = parse_i64_bytes(tok)?;
        out.push(v);
        match found {
            Some(pos) => start = pos + slen,
            None => break,
        }
    }
    Some(out)
}

fn infer_trailing_nl_from_samples(samples: &[&[u8]]) -> TrailingNl {
    let non_empty: Vec<&[u8]> = samples.iter().copied().filter(|s| !s.is_empty()).collect();
    if non_empty.is_empty() {
        return TrailingNl::WhenNonEmpty;
    }
    let all_nl = non_empty.iter().all(|s| s.last() == Some(&b'\n'));
    let none_nl = non_empty.iter().all(|s| s.last() != Some(&b'\n'));
    let empty_has_nl = samples.iter().any(|s| *s == b"\n");
    if empty_has_nl && all_nl {
        TrailingNl::Always
    } else if all_nl {
        TrailingNl::WhenNonEmpty
    } else if none_nl {
        TrailingNl::Never
    } else {
        TrailingNl::MatchInput
    }
}

fn detect_int_codecs(samples: &[&[u8]]) -> Vec<IntSeqCodec> {
    let mut out = Vec::new();
    let non_empty: Vec<&[u8]> = samples.iter().copied().filter(|s| !s.is_empty()).collect();
    if non_empty.is_empty() {
        return out;
    }
    let seps: [&[u8]; 5] = [b" ", b"\n", b",", b", ", b"\t"];
    for &sep in &seps {
        let probe = IntSeqCodec { sep: sep.to_vec(), trailing_nl: TrailingNl::WhenNonEmpty };
        let mut all_ok = true;
        let mut max_len = 0usize;
        for &s in &non_empty {
            match parse_int_seq_strict(s, &probe) {
                Some(v) => {
                    if v.len() > max_len { max_len = v.len(); }
                }
                None => {
                    all_ok = false;
                    break;
                }
            }
        }
        // Require at least one sample with len >= 2 so undelimited strings do not masquerade as 1-element IntSeq!
        if all_ok && max_len >= 2 {
            let tnl = infer_trailing_nl_from_samples(samples);
            let codec = IntSeqCodec { sep: sep.to_vec(), trailing_nl: tnl };
            if !out.contains(&codec) {
                out.push(codec);
            }
        }
    }
    out
}

fn detect_single_int_codec(samples: &[&[u8]]) -> Option<IntSeqCodec> {
    let non_empty: Vec<&[u8]> = samples.iter().copied().filter(|s| !s.is_empty()).collect();
    if non_empty.is_empty() {
        return None;
    }
    let probe = IntSeqCodec { sep: b" ".to_vec(), trailing_nl: TrailingNl::WhenNonEmpty };
    for &s in &non_empty {
        match parse_int_seq_strict(s, &probe) {
            Some(v) if v.len() == 1 => {}
            _ => return None,
        }
    }
    Some(IntSeqCodec { sep: b" ".to_vec(), trailing_nl: infer_trailing_nl_from_samples(samples) })
}

fn infer_trailing_nl_candidates(raw_inputs: &[Vec<u8>], targets: &[Vec<u8>], idxs: &[usize]) -> Vec<TrailingNl> {
    if idxs.is_empty() {
        return vec![TrailingNl::WhenNonEmpty, TrailingNl::Never];
    }
    let mut non_empty_body = 0usize;
    let mut non_empty_has_nl = 0usize;
    let mut empty_body_has_nl = false;
    let mut empty_body_no_nl = false;
    let mut all_match_input = true;

    for &k in idxs {
        let in_nl = raw_inputs[k].last() == Some(&b'\n');
        let tgt = &targets[k];
        let out_nl = tgt.last() == Some(&b'\n');
        let body = if out_nl { &tgt[..tgt.len() - 1] } else { tgt.as_slice() };
        if body.is_empty() {
            if out_nl { empty_body_has_nl = true; } else { empty_body_no_nl = true; }
            if out_nl { all_match_input = false; }
        } else {
            non_empty_body += 1;
            if out_nl { non_empty_has_nl += 1; }
            if out_nl != in_nl { all_match_input = false; }
        }
    }

    let mut cands = Vec::new();
    let push_u = |v: &mut Vec<TrailingNl>, t: TrailingNl| {
        if !v.contains(&t) { v.push(t); }
    };

    if non_empty_body > 0 && non_empty_has_nl == non_empty_body {
        if empty_body_has_nl && !empty_body_no_nl {
            push_u(&mut cands, TrailingNl::Always);
            push_u(&mut cands, TrailingNl::WhenNonEmpty);
        } else {
            push_u(&mut cands, TrailingNl::WhenNonEmpty);
            if !empty_body_no_nl {
                push_u(&mut cands, TrailingNl::Always);
            }
        }
    } else if non_empty_has_nl == 0 && !empty_body_has_nl {
        push_u(&mut cands, TrailingNl::Never);
    }
    if all_match_input {
        push_u(&mut cands, TrailingNl::MatchInput);
    }
    if cands.is_empty() {
        push_u(&mut cands, TrailingNl::WhenNonEmpty);
        push_u(&mut cands, TrailingNl::MatchInput);
        push_u(&mut cands, TrailingNl::Never);
    }
    cands
}

fn byte_range_of_samples(samples: &[&[u8]], strip_nl: bool) -> Option<(u8, u8)> {
    let mut lo = 255u8;
    let mut hi = 0u8;
    let mut count = 0usize;
    for &s in samples {
        let body = if strip_nl && s.last() == Some(&b'\n') {
            &s[..s.len() - 1]
        } else {
            s
        };
        for &b in body {
            if strip_nl && b == b'\n' {
                return None; // Multi-line body: let LinePipe or raw bytes handle it.
            }
            if b < lo { lo = b; }
            if b > hi { hi = b; }
            count += 1;
        }
    }
    if count == 0 || lo < 32 || hi > 126 {
        return None;
    }
    Some((lo, hi))
}

fn find_tight_alphabet_cluster(samples: &[&[u8]]) -> Option<(u8, u8, Vec<usize>)> {
    if samples.len() < 4 {
        return None;
    }
    let full_span: Option<i64> = byte_range_of_samples(samples, true)
        .map(|(lo, hi)| (hi as i64) - (lo as i64) + 1);
    let mut per_obs: Vec<(usize, u8, u8)> = Vec::new();
    for (idx, &s) in samples.iter().enumerate() {
        if let Some((lo, hi)) = byte_range_of_samples(&[s], true) {
            if (hi as i64) - (lo as i64) + 1 <= 32 {
                per_obs.push((idx, lo, hi));
            }
        }
    }
    if per_obs.len() * 5 < samples.len() * 3 {
        return None;
    }
    let mut best_members: Vec<usize> = Vec::new();
    let mut best_lo = 0u8;
    let mut best_hi = 0u8;
    let mut best_span = 255i64;
    for &cap in &[4i64, 8, 12, 16, 32] {
        for &(_, c_lo, c_hi) in &per_obs {
            if (c_hi as i64) - (c_lo as i64) + 1 > cap {
                continue;
            }
            let mut members = Vec::new();
            let mut m_lo = c_lo;
            let mut m_hi = c_hi;
            for &(idx, lo, hi) in &per_obs {
                let nlo = m_lo.min(lo);
                let nhi = m_hi.max(hi);
                if (nhi as i64) - (nlo as i64) + 1 <= cap {
                    members.push(idx);
                    m_lo = nlo;
                    m_hi = nhi;
                }
            }
            let sp = (m_hi as i64) - (m_lo as i64) + 1;
            if sp < 2 || members.len() >= samples.len() {
                continue;
            }
            let majority_ok = members.len() * 4 >= samples.len() * 3
                || (full_span.map(|fs| fs > 64).unwrap_or(true) && members.len() * 5 >= samples.len() * 3);
            if !majority_ok {
                continue;
            }
            if let Some(fs) = full_span {
                if fs <= 64 && sp * 2 > fs {
                    continue;
                }
            }
            let mut has_violation = false;
            for (idx, &s) in samples.iter().enumerate() {
                if members.contains(&idx) {
                    continue;
                }
                let body = if s.last() == Some(&b'\n') { &s[..s.len() - 1] } else { s };
                if body.iter().any(|&b| b < m_lo || b > m_hi) {
                    has_violation = true;
                    break;
                }
            }
            if !has_violation {
                continue;
            }
            if members.len() > best_members.len() || (members.len() == best_members.len() && sp < best_span) {
                best_members = members;
                best_lo = m_lo;
                best_hi = m_hi;
                best_span = sp;
            }
        }
    }
    if best_members.is_empty() {
        None
    } else {
        Some((best_lo, best_hi, best_members))
    }
}

fn detect_alphabet_offsets(in_samples: &[&[u8]], out_samples: &[&[u8]]) -> Vec<(u8, u8, i64)> {
    let mut out = Vec::new();
    let in_rng = match byte_range_of_samples(in_samples, true) {
        Some(r) => r,
        None => return out,
    };
    let out_rng = byte_range_of_samples(out_samples, true);
    let (u_lo, u_hi) = match out_rng {
        Some((olo, ohi)) => (in_rng.0.min(olo), in_rng.1.max(ohi)),
        None => in_rng,
    };
    let u_span = (u_hi as i64) - (u_lo as i64) + 1;
    if u_span >= 2 && u_span <= 64 {
        out.push((u_lo, u_lo, u_span));
    }
    if let Some((olo, ohi)) = out_rng {
        let in_span = (in_rng.1 as i64) - (in_rng.0 as i64) + 1;
        let out_span = (ohi as i64) - (olo as i64) + 1;
        if in_rng.0 != olo && in_span >= 2 && in_span <= 64 && out_span >= 1 && out_span <= 64 {
            let disjoint = in_rng.1 < olo || ohi < in_rng.0;
            if disjoint || u_span > 64 {
                let sp = in_span.max(out_span);
                let pair = (in_rng.0, olo, sp);
                if !out.contains(&pair) {
                    out.push(pair);
                }
            }
        }
    }
    out
}

fn synth_template_expr(pairs: &[(Input, Option<Vec<u8>>, Vec<u8>)]) -> Vec<ByteExpr> {
    let mut out = Vec::new();
    if pairs.is_empty() {
        return out;
    }
    let max_args = pairs.iter().map(|(inp, _, _)| inp.argv.len()).max().unwrap_or(0);
    for ai in 0..max_args.min(5) {
        let mut pref: Option<Vec<u8>> = None;
        let mut suf: Option<Vec<u8>> = None;
        let mut found_nonempty = false;
        let mut ok = true;
        for (inp, _, tgt) in pairs {
            let needle = inp.argv.get(ai).map(|s| s.as_bytes()).unwrap_or(&[]);
            if needle.is_empty() {
                continue;
            }
            found_nonempty = true;
            let mut pos = None;
            if tgt.len() >= needle.len() {
                for k in 0..=(tgt.len() - needle.len()) {
                    if &tgt[k..k + needle.len()] == needle {
                        pos = Some(k);
                        break;
                    }
                }
            }
            match pos {
                Some(p) => {
                    let cur_p = &tgt[..p];
                    let cur_s = &tgt[p + needle.len()..];
                    match (&pref, &suf) {
                        (None, None) => { pref = Some(cur_p.to_vec()); suf = Some(cur_s.to_vec()); }
                        (Some(pp), Some(ss)) => {
                            if pp.as_slice() != cur_p || ss.as_slice() != cur_s {
                                ok = false;
                                break;
                            }
                        }
                        _ => { ok = false; break; }
                    }
                }
                None => { ok = false; break; }
            }
        }
        if ok && found_nonempty {
            if let (Some(pp), Some(ss)) = (pref, suf) {
                // Verify all pairs including those where argv.get(ai) is missing/empty!
                let all_match = pairs.iter().all(|(inp, _, tgt)| {
                    let needle = inp.argv.get(ai).map(|s| s.as_bytes()).unwrap_or(&[]);
                    let mut exp = Vec::with_capacity(pp.len() + needle.len() + ss.len());
                    exp.extend_from_slice(&pp);
                    exp.extend_from_slice(needle);
                    exp.extend_from_slice(&ss);
                    exp == *tgt
                });
                if all_match {
                    let mut parts = Vec::new();
                    if !pp.is_empty() { parts.push(TemplatePart::Lit(pp)); }
                    parts.push(TemplatePart::Arg(ai));
                    if !ss.is_empty() { parts.push(TemplatePart::Lit(ss)); }
                    out.push(ByteExpr::Template(parts));
                }
            }
        }
    }
    out
}

fn candidate_sources(pairs: &[(Input, Option<Vec<u8>>, Vec<u8>)]) -> Vec<SourceExpr> {
    let mut srcs = vec![SourceExpr::Stdin];
    if pairs.iter().any(|(_, cf, _)| cf.is_some()) {
        srcs.insert(0, SourceExpr::CurrentFile);
    }
    let mut arg_paths = BTreeSet::new();
    let mut const_paths = BTreeSet::new();
    for (inp, _, _) in pairs {
        for i in 1..inp.argv.len().min(5) {
            if inp.files.contains_key(&inp.argv[i]) {
                arg_paths.insert(i);
            }
        }
        for k in inp.files.keys() {
            if const_paths.len() < 4 {
                const_paths.insert(k.clone());
            }
        }
    }
    for &i in &arg_paths {
        srcs.push(SourceExpr::File(PathExpr::Arg(i)));
    }
    for p in &const_paths {
        srcs.push(SourceExpr::File(PathExpr::Const(p.clone())));
    }
    for i in 1..=2 {
        if pairs.iter().any(|(inp, _, _)| inp.argv.len() > i) {
            srcs.push(SourceExpr::ArgBytes(i));
        }
    }
    if pairs.iter().any(|(inp, _, _)| inp.argv.len() > 2) {
        srcs.push(SourceExpr::ArgJoin(1, b" ".to_vec()));
    }
    srcs.push(SourceExpr::FileNamesJoined(b"\n".to_vec(), true));
    srcs.push(SourceExpr::FileNamesJoined(b"\n".to_vec(), false));
    srcs.push(SourceExpr::FileNamesJoined(b" ".to_vec(), true));
    srcs
}

fn synth_line_exprs(
    src: &SourceExpr,
    pairs: &[(Input, Option<Vec<u8>>, Vec<u8>)],
    sig: &CausalSig,
    guide_probs: &[f64; GUIDE_OUT],
    mem: &MemoryState,
    fast_mode: bool,
    rng: &mut Rng,
    stats: &mut SynthStats,
) -> Vec<ByteExpr> {
    let mut cands = Vec::new();
    let ops = [
        LineOp::Reverse,
        LineOp::Sort { desc: false, unique: false },
        LineOp::Sort { desc: true, unique: false },
        LineOp::Sort { desc: false, unique: true },
        LineOp::DedupAdj,
        LineOp::DedupGlobal,
        LineOp::Filter(LinePred::NonEmpty),
        LineOp::Take(ScalarVal::Const(1)),
        LineOp::Take(ScalarVal::Const(2)),
        LineOp::Take(ScalarVal::Const(3)),
        LineOp::Drop(ScalarVal::Const(1)),
        LineOp::TakeLast(ScalarVal::Const(1)),
        LineOp::TakeLast(ScalarVal::Const(2)),
        LineOp::DropLast(ScalarVal::Const(1)),
        LineOp::Join(b" ".to_vec(), true),
        LineOp::Join(b",".to_vec(), true),
        LineOp::Decorate { prefix: Vec::new(), suffix: Vec::new(), numbered: true, start: 1, num_sep: b" ".to_vec() },
        LineOp::Decorate { prefix: Vec::new(), suffix: Vec::new(), numbered: true, start: 1, num_sep: b":".to_vec() },
        LineOp::Decorate { prefix: Vec::new(), suffix: Vec::new(), numbered: true, start: 1, num_sep: b"\t".to_vec() },
    ];
    for op in ops {
        cands.push(ByteExpr::LinePipe { src: src.clone(), op });
    }
    // Arg-driven line filters & takes.
    for i in 1..=2 {
        if pairs.iter().any(|(inp, _, _)| inp.argv.len() > i) {
            cands.push(ByteExpr::LinePipe { src: src.clone(), op: LineOp::Filter(LinePred::ContainsArg(i)) });
            cands.push(ByteExpr::LinePipe { src: src.clone(), op: LineOp::Filter(LinePred::Not(Box::new(LinePred::ContainsArg(i)))) });
            cands.push(ByteExpr::LinePipe { src: src.clone(), op: LineOp::Filter(LinePred::StartsArg(i)) });
            cands.push(ByteExpr::LinePipe { src: src.clone(), op: LineOp::Take(ScalarVal::ArgInt(i)) });
            cands.push(ByteExpr::LinePipe { src: src.clone(), op: LineOp::TakeLast(ScalarVal::ArgInt(i)) });
            cands.push(ByteExpr::LinePipe { src: src.clone(), op: LineOp::Drop(ScalarVal::ArgInt(i)) });
        }
    }
    // Field selection on common delimiters.
    for &delim in &[b',', b':', b' ', b'\t'] {
        for fi in 0..3 {
            cands.push(ByteExpr::LinePipe { src: src.clone(), op: LineOp::SelectField { delim, field: ScalarVal::Const(fi) } });
        }
    }

    // Per-line byte or integer transform if line counts match across observations!
    let mut line_pairs_raw: Vec<(Vec<u8>, Vec<u8>, Input)> = Vec::new();
    let mut same_line_cnt = true;
    for (inp, cf, tgt) in pairs {
        let ctx = EvalCtx { input: inp, current_file: cf.as_deref() };
        let raw = eval_source(src, &ctx);
        let (in_ls, _) = split_lines_exact(&raw);
        let (out_ls, _) = split_lines_exact(tgt);
        if in_ls.len() != out_ls.len() {
            same_line_cnt = false;
            break;
        }
        for (il, ol) in in_ls.into_iter().zip(out_ls.into_iter()) {
            if line_pairs_raw.len() < 16 {
                line_pairs_raw.push((il, ol, inp.clone()));
            }
        }
    }
    if same_line_cnt && !line_pairs_raw.is_empty() && line_pairs_raw.iter().any(|(a, b, _)| a != b) {
        // Per-line integer transform?
        let in_sl: Vec<&[u8]> = line_pairs_raw.iter().map(|(a, _, _)| a.as_slice()).collect();
        let out_sl: Vec<&[u8]> = line_pairs_raw.iter().map(|(_, b, _)| b.as_slice()).collect();
        let in_codecs = detect_int_codecs(&in_sl);
        let mut out_codecs = detect_int_codecs(&out_sl);
        if out_codecs.is_empty() && !in_codecs.is_empty() {
            if let Some(sc) = detect_single_int_codec(&out_sl) {
                out_codecs.push(sc);
            }
        }
        if let (Some(ic), Some(oc)) = (in_codecs.first(), out_codecs.first()) {
            let mut seq_data = Vec::new();
            let mut ok = true;
            for (il, ol, inp) in &line_pairs_raw {
                if let (Some(xs), Some(ys)) = (parse_int_seq(il, ic), parse_int_seq(ol, oc)) {
                    seq_data.push((xs, Vec::new(), inp.clone(), ys));
                } else {
                    ok = false;
                    break;
                }
            }
            if ok && !seq_data.is_empty() {
                let res = synth_seq_ops(&seq_data, false, true, false, &[], sig, guide_probs, mem, true, rng, stats);
                for c in res.into_iter().take(2) {
                    cands.push(ByteExpr::LinePipe {
                        src: src.clone(),
                        op: LineOp::MapInts { in_codec: ic.clone(), out_codec: oc.clone(), ops: c.ops },
                    });
                }
            }
        }
        // Per-line byte transform?
        if !fast_mode {
            let seq_data: Vec<(Vec<i64>, Vec<i64>, Input, Vec<i64>)> = line_pairs_raw.iter().map(|(il, ol, inp)| {
                (il.iter().map(|&b| b as i64).collect(), Vec::new(), inp.clone(), ol.iter().map(|&b| b as i64).collect())
            }).collect();
            let res = synth_seq_ops(&seq_data, false, false, false, &[], sig, guide_probs, mem, true, rng, stats);
            for c in res.into_iter().take(2) {
                cands.push(ByteExpr::LinePipe { src: src.clone(), op: LineOp::MapBytes { ops: c.ops.clone(), out_mode: ByteOutMode::Clamp } });
                cands.push(ByteExpr::LinePipe { src: src.clone(), op: LineOp::MapBytes { ops: c.ops, out_mode: ByteOutMode::Wrap256 } });
            }
        }
    }
    cands
}

fn synth_byte_expr_ranked(
    pairs: &[(Input, Option<Vec<u8>>, Vec<u8>)],
    clean_mask: Option<&[bool]>,
    sig: &CausalSig,
    guide_probs: &[f64; GUIDE_OUT],
    mem: &MemoryState,
    fast_mode: bool,
    simple_port: bool,
    allow_neural: bool,
    rng: &mut Rng,
    stats: &mut SynthStats,
) -> Vec<(ByteExpr, f64, f64, usize)> {
    let mut ranked: Vec<(ByteExpr, f64, f64, usize)> = Vec::new();
    let n_obs = pairs.len();

    let eval_push = |expr: ByteExpr, list: &mut Vec<(ByteExpr, f64, f64, usize)>| {
        let (tot, loss, ex) = score_byte_expr_targets(&expr, pairs);
        list.push((expr, tot, loss, ex));
        list.sort_by(|a, b| a.1.total_cmp(&b.1));
        if list.len() > 8 {
            list.truncate(8);
        }
    };

    // Build clean index set so synthetic error or out-of-alphabet probes cannot poison codec detection!
    let clean_idxs: Vec<usize> = match clean_mask {
        Some(mask) if mask.len() == n_obs && mask.iter().any(|&b| b) => {
            (0..n_obs).filter(|&i| mask[i]).collect()
        }
        _ => (0..n_obs).collect(),
    };
    let nonempty_clean_idxs: Vec<usize> = {
        let v: Vec<usize> = clean_idxs.iter().copied().filter(|&i| !pairs[i].2.is_empty()).collect();
        if v.is_empty() { clean_idxs.clone() } else { v }
    };

    // Always evaluate Empty first (prevents spurious non-empty constants on mostly-empty ports!).
    eval_push(ByteExpr::Empty, &mut ranked);
    if ranked[0].3 == n_obs {
        return ranked;
    }

    // Check constant candidates (every distinct observed non-empty output up to 2 most frequent).
    let mut freq: BTreeMap<Vec<u8>, usize> = BTreeMap::new();
    for (_, _, tgt) in pairs {
        if !tgt.is_empty() {
            *freq.entry(tgt.clone()).or_insert(0) += 1;
        }
    }
    let mut freq_v: Vec<(Vec<u8>, usize)> = freq.into_iter().collect();
    freq_v.sort_by(|a, b| b.1.cmp(&a.1));
    for (bytes, _) in freq_v.into_iter().take(2) {
        eval_push(ByteExpr::Const(bytes), &mut ranked);
    }

    // Templates with argv[i].
    for t in synth_template_expr(pairs) {
        eval_push(t, &mut ranked);
    }

    // Direct sources & scalar text summaries.
    let srcs = candidate_sources(pairs);
    for s in &srcs {
        eval_push(ByteExpr::Source(s.clone()), &mut ranked);
    }
    if ranked[0].3 == n_obs && ranked[0].1 <= 12.0 {
        return ranked;
    }

    // Scalar text checks (e.g. byte len, line count, word count, file count, argc, arg_int).
    let suffix_nl = if clean_idxs.iter().all(|&i| pairs[i].2.last() == Some(&b'\n')) {
        b"\n".to_vec()
    } else {
        Vec::new()
    };
    let all_single_int = clean_idxs.iter().all(|&i| {
        let t = &pairs[i].2;
        let b = if t.last() == Some(&b'\n') { &t[..t.len() - 1] } else { t.as_slice() };
        !tok_has_leading_zero(b) && parse_i64_bytes(b).is_some()
    });
    if all_single_int {
        for s in srcs.iter().take(4) {
            eval_push(ByteExpr::ScalarText { expr: ScalarExpr::ByteLen(s.clone()), suffix: suffix_nl.clone() }, &mut ranked);
            eval_push(ByteExpr::ScalarText { expr: ScalarExpr::LineCount(s.clone()), suffix: suffix_nl.clone() }, &mut ranked);
            eval_push(ByteExpr::ScalarText { expr: ScalarExpr::WordCount(s.clone()), suffix: suffix_nl.clone() }, &mut ranked);
        }
        eval_push(ByteExpr::ScalarText { expr: ScalarExpr::Argc, suffix: suffix_nl.clone() }, &mut ranked);
        eval_push(ByteExpr::ScalarText { expr: ScalarExpr::FileCount, suffix: suffix_nl.clone() }, &mut ranked);
        for i in 1..=2 {
            eval_push(ByteExpr::ScalarText { expr: ScalarExpr::ArgInt(i), suffix: suffix_nl.clone() }, &mut ranked);
        }
    }

    // Check if already solved cleanly by simple source/const/template/scalar, or if simple_port (stderr).
    let simple_solved = ranked[0].3 == n_obs && ranked[0].1 <= 40.0;
    if simple_solved || simple_port {
        return ranked;
    }

    // Rank sources by non-empty data availability on clean observations.
    let mut active_srcs: Vec<SourceExpr> = Vec::new();
    for s in &srcs {
        let has_data = clean_idxs.iter().any(|&i| {
            let (ref inp, ref cf, _) = pairs[i];
            let ctx = EvalCtx { input: inp, current_file: cf.as_deref() };
            !eval_source(s, &ctx).is_empty()
        });
        if has_data {
            active_srcs.push(s.clone());
        }
    }
    if active_srcs.is_empty() {
        active_srcs.push(SourceExpr::Stdin);
    }

    let clean_tgt_slices: Vec<&[u8]> = clean_idxs.iter().map(|&i| pairs[i].2.as_slice()).collect();
    let ne_tgt_slices: Vec<&[u8]> = nonempty_clean_idxs.iter().map(|&i| pairs[i].2.as_slice()).collect();
    let mut out_int_codecs = detect_int_codecs(&clean_tgt_slices);
    if out_int_codecs.is_empty() && nonempty_clean_idxs.len() < clean_idxs.len() {
        out_int_codecs = detect_int_codecs(&ne_tgt_slices);
    }

    // Search IntSeqPipe, LinePipe, and ByteSeqPipe (offset-alphabet + raw) over top active sources.
    let max_srcs = if fast_mode { 2 } else { 4 };
    for si in 0..active_srcs.len().min(max_srcs) {
        let src = &active_srcs[si];
        let raw_inputs: Vec<Vec<u8>> = pairs.iter().map(|(inp, cf, _)| {
            let ctx = EvalCtx { input: inp, current_file: cf.as_deref() };
            eval_source(src, &ctx)
        }).collect();
        let all_targets: Vec<Vec<u8>> = pairs.iter().map(|(_, _, t)| t.clone()).collect();

        let clean_in_slices: Vec<&[u8]> = clean_idxs.iter().map(|&i| raw_inputs[i].as_slice()).collect();
        let ne_in_slices: Vec<&[u8]> = nonempty_clean_idxs.iter().map(|&i| raw_inputs[i].as_slice()).collect();

        // Detect genuine multi-element IntSeq codecs (requires len >= 2 on at least one clean sample!).
        let mut in_int_codecs = detect_int_codecs(&clean_in_slices);
        let mut int_fit_idxs = clean_idxs.clone();
        if in_int_codecs.is_empty() && nonempty_clean_idxs.len() < clean_idxs.len() {
            in_int_codecs = detect_int_codecs(&ne_in_slices);
            if !in_int_codecs.is_empty() {
                int_fit_idxs = nonempty_clean_idxs.clone();
            }
        }

        // Find optional second source for strict elementwise zipping!
        let mut src2_opt: Option<SourceExpr> = None;
        for sj in 0..active_srcs.len() {
            if sj != si {
                src2_opt = Some(active_srcs[sj].clone());
                break;
            }
        }

        // A) IntSeqPipe (multi-element delimited integer sequences; also allow single-int output for reductions!)
        let mut int_seq_multi_ok = false;
        let mut eff_out_int_codecs = out_int_codecs.clone();
        if eff_out_int_codecs.is_empty() && !in_int_codecs.is_empty() {
            if let Some(sc) = detect_single_int_codec(&clean_tgt_slices).or_else(|| detect_single_int_codec(&ne_tgt_slices)) {
                eff_out_int_codecs.push(sc);
            }
        }
        if !in_int_codecs.is_empty() && !eff_out_int_codecs.is_empty() {
            let ic = &in_int_codecs[0];
            let oc = &eff_out_int_codecs[0];
            let mut seq_data = Vec::new();
            let mut has_aux = false;
            let mut max_in_len = 0usize;
            for &k in &int_fit_idxs {
                let (ref inp, ref cf, ref tgt) = pairs[k];
                if let (Some(xs), Some(ys)) = (parse_int_seq_strict(&raw_inputs[k], ic), parse_int_seq_strict(tgt, oc)) {
                    if xs.len() > max_in_len { max_in_len = xs.len(); }
                    let aux = if let Some(ref s2) = src2_opt {
                        let ctx = EvalCtx { input: inp, current_file: cf.as_deref() };
                        let r2 = eval_source(s2, &ctx);
                        parse_int_seq(&r2, ic).unwrap_or_default()
                    } else {
                        Vec::new()
                    };
                    if !aux.is_empty() { has_aux = true; }
                    seq_data.push((xs, aux, inp.clone(), ys));
                }
            }
            if !seq_data.is_empty() && max_in_len >= 2 {
                int_seq_multi_ok = true;
                let cands = synth_seq_ops(&seq_data, has_aux, true, allow_neural && !fast_mode, &[], sig, guide_probs, mem, fast_mode, rng, stats);
                for c in cands.into_iter().take(4) {
                    let uses_aux = c.ops.iter().any(|op| matches!(op, SeqOp::ZipStrict { rhs: AuxSeqSource::SecondInput, .. }));
                    let expr = ByteExpr::IntSeqPipe {
                        src: src.clone(),
                        src2: if uses_aux { src2_opt.clone() } else { None },
                        in_codec: ic.clone(),
                        out_codec: oc.clone(),
                        ops: c.ops,
                    };
                    eval_push(expr, &mut ranked);
                }
            }
            if ranked[0].3 == n_obs {
                return ranked;
            }
        }

        // B) LinePipe (when inputs/outputs contain internal newlines and not already a multi-element int-seq)
        let has_nl_lines = clean_idxs.iter().any(|&i| {
            let r = &raw_inputs[i];
            let body = if r.last() == Some(&b'\n') { &r[..r.len() - 1] } else { r.as_slice() };
            body.contains(&b'\n')
        });
        if has_nl_lines && !int_seq_multi_ok {
            let line_cands = synth_line_exprs(src, pairs, sig, guide_probs, mem, fast_mode, rng, stats);
            for lc in line_cands {
                eval_push(lc, &mut ranked);
            }
            if ranked[0].3 == n_obs {
                return ranked;
            }
        }

        // C) ByteSeqPipe: inferred compact alphabet-offset codec(s) + raw byte codec with generalized TrailingNl!
        // Never suppress ByteSeqPipe for 1-element IntSeqs; only skip if a genuine multi-element IntSeq already fit well.
        if int_seq_multi_ok && ranked[0].2 < 120.0 {
            continue;
        }

        // Choose clean subset for alphabet & newline inference (prefer tighter non-empty or majority cluster if poisoned).
        let mut alpha_offsets = detect_alphabet_offsets(&clean_in_slices, &clean_tgt_slices);
        let mut byte_fit_idxs = clean_idxs.clone();
        if nonempty_clean_idxs.len() < clean_idxs.len() {
            let ne_alpha = detect_alphabet_offsets(&ne_in_slices, &ne_tgt_slices);
            let ne_tighter = !ne_alpha.is_empty()
                && (alpha_offsets.is_empty() || ne_alpha[0].2 < alpha_offsets[0].2);
            if ne_tighter {
                alpha_offsets = ne_alpha;
                byte_fit_idxs = nonempty_clean_idxs.clone();
            }
        }
        // Also detect a clean majority compact alphabet if 1-2 noisy/out-of-alphabet probes entered clean_idxs!
        if (alpha_offsets.is_empty() || alpha_offsets[0].2 > 12) && clean_idxs.len() >= 4 {
            if let Some((_, _, rel_members)) = find_tight_alphabet_cluster(&clean_in_slices) {
                let best_cluster: Vec<usize> = rel_members.into_iter().map(|r| clean_idxs[r]).collect();
                let cin: Vec<&[u8]> = best_cluster.iter().map(|&i| raw_inputs[i].as_slice()).collect();
                let cout: Vec<&[u8]> = best_cluster.iter().map(|&i| pairs[i].2.as_slice()).collect();
                let cand_alpha = detect_alphabet_offsets(&cin, &cout);
                if !cand_alpha.is_empty() && (alpha_offsets.is_empty() || cand_alpha[0].2 < alpha_offsets[0].2) {
                    alpha_offsets = cand_alpha;
                    byte_fit_idxs = best_cluster;
                }
            }
        }

        let tnl_cands = infer_trailing_nl_candidates(&raw_inputs, &all_targets, &byte_fit_idxs);
        let primary_tnl = tnl_cands[0];

        // Build codec schedule: (strip_in_nl, in_offset, out_offset, extra_mods)
        let mut byte_configs: Vec<(bool, u8, u8, Vec<i64>)> = Vec::new();
        for &(in_off, out_off, span) in &alpha_offsets {
            byte_configs.push((true, in_off, out_off, vec![span]));
        }
        // Always add raw byte mode with optional trailing-newline stripping, plus pure unstripped raw bytes if needed.
        byte_configs.push((true, 0, 0, Vec::new()));
        let any_nl = byte_fit_idxs.iter().any(|&i| raw_inputs[i].last() == Some(&b'\n') || all_targets[i].last() == Some(&b'\n'));
        if !any_nl || alpha_offsets.is_empty() {
            byte_configs.push((false, 0, 0, Vec::new()));
        }

        let mut tried_neural_bytes = false;
        for (strip_nl, in_off, out_off, extra_mods) in byte_configs {
            let mut seq_data = Vec::new();
            let mut has_aux = false;
            let in_off_i = in_off as i64;
            let out_off_i = out_off as i64;
            for &k in &byte_fit_idxs {
                let (ref inp, ref cf, ref tgt) = pairs[k];
                let ib = if strip_nl && raw_inputs[k].last() == Some(&b'\n') {
                    &raw_inputs[k][..raw_inputs[k].len() - 1]
                } else {
                    raw_inputs[k].as_slice()
                };
                let tb = if strip_nl && tgt.last() == Some(&b'\n') {
                    &tgt[..tgt.len() - 1]
                } else {
                    tgt.as_slice()
                };
                let aux: Vec<i64> = if let Some(ref s2) = src2_opt {
                    let ctx = EvalCtx { input: inp, current_file: cf.as_deref() };
                    let r2 = eval_source(s2, &ctx);
                    let b2 = if strip_nl && r2.last() == Some(&b'\n') { &r2[..r2.len() - 1] } else { r2.as_slice() };
                    if !b2.is_empty() { has_aux = true; }
                    b2.iter().map(|&b| (b as i64) - in_off_i).collect()
                } else {
                    Vec::new()
                };
                seq_data.push((
                    ib.iter().map(|&b| (b as i64) - in_off_i).collect(),
                    aux,
                    inp.clone(),
                    tb.iter().map(|&b| (b as i64) - out_off_i).collect(),
                ));
            }
            // Allow full neural sequence synthesis on the primary offset codec (or raw bytes when no offset codec).
            let run_neural = allow_neural && !fast_mode && !int_seq_multi_ok && !tried_neural_bytes;
            if run_neural {
                tried_neural_bytes = true;
            }
            let cands = synth_seq_ops(&seq_data, has_aux, false, run_neural, &extra_mods, sig, guide_probs, mem, fast_mode, rng, stats);
            let tnl_list: Vec<TrailingNl> = if strip_nl {
                tnl_cands.iter().copied().take(2).collect()
            } else {
                vec![TrailingNl::Never]
            };
            for c in cands.into_iter().take(3) {
                let uses_aux = c.ops.iter().any(|op| matches!(op, SeqOp::ZipStrict { rhs: AuxSeqSource::SecondInput, .. }));
                for &tnl in &tnl_list {
                    for mode in [ByteOutMode::Clamp, ByteOutMode::Wrap256] {
                        let codec = ByteSeqCodec {
                            strip_in_nl: strip_nl,
                            trailing_nl: tnl,
                            in_offset: in_off,
                            out_offset: out_off,
                            out_mode: mode,
                        };
                        eval_push(
                            ByteExpr::ByteSeqPipe {
                                src: src.clone(),
                                src2: if uses_aux { src2_opt.clone() } else { None },
                                codec,
                                ops: c.ops.clone(),
                            },
                            &mut ranked,
                        );
                    }
                }
            }
            let _ = primary_tnl;
            if ranked[0].3 == n_obs {
                return ranked;
            }
        }

        // D) Single-integer scalar fallback (runs ONLY after ByteSeqPipe so 1-element IntSeq never suppresses ByteSeqPipe or neural synthesis!).
        if !int_seq_multi_ok && ranked[0].3 < n_obs {
            if let (Some(ic1), Some(oc1)) = (
                detect_single_int_codec(&clean_in_slices),
                detect_single_int_codec(&clean_tgt_slices),
            ) {
                let mut seq_data = Vec::new();
                for &k in &clean_idxs {
                    let (ref inp, _, ref tgt) = pairs[k];
                    if let (Some(xs), Some(ys)) = (parse_int_seq_strict(&raw_inputs[k], &ic1), parse_int_seq_strict(tgt, &oc1)) {
                        seq_data.push((xs, Vec::new(), inp.clone(), ys));
                    }
                }
                if seq_data.len() >= 2 {
                    let cands = synth_seq_ops(&seq_data, false, true, false, &[], sig, guide_probs, mem, true, rng, stats);
                    for c in cands.into_iter().take(3) {
                        let expr = ByteExpr::IntSeqPipe {
                            src: src.clone(),
                            src2: None,
                            in_codec: ic1.clone(),
                            out_codec: oc1.clone(),
                            ops: c.ops,
                        };
                        eval_push(expr, &mut ranked);
                    }
                    if ranked[0].3 == n_obs {
                        return ranked;
                    }
                }
            }
        }
    }

    ranked
}

// FilePlan synthesizer for a regime's observations.
fn infer_path_expr(obs: &[(Input, Output)], paths: &[String]) -> Option<PathExpr> {
    if obs.len() != paths.len() || paths.is_empty() {
        return None;
    }
    // Check Arg(i) first (generalizes to unseen filenames!).
    let max_a = obs.iter().map(|(i, _)| i.argv.len()).min().unwrap_or(0);
    for ai in 1..max_a.min(6) {
        if obs.iter().zip(paths.iter()).all(|((inp, _), p)| inp.argv[ai] == *p) {
            return Some(PathExpr::Arg(ai));
        }
    }
    // Check LastArg.
    if obs.iter().zip(paths.iter()).all(|((inp, _), p)| inp.argv.len() > 1 && inp.argv[inp.argv.len() - 1] == *p) {
        return Some(PathExpr::LastArg);
    }
    // Check PrefixArg / SuffixArg.
    for ai in 1..max_a.min(4) {
        if let Some(suf0) = paths[0].strip_prefix(&obs[0].0.argv[ai]) {
            if !suf0.is_empty() && obs.iter().zip(paths.iter()).all(|((inp, _), p)| p.strip_prefix(&inp.argv[ai]) == Some(suf0)) {
                return Some(PathExpr::SuffixArg(ai, suf0.to_string()));
            }
        }
        if let Some(pref0) = paths[0].strip_suffix(&obs[0].0.argv[ai]) {
            if !pref0.is_empty() && obs.iter().zip(paths.iter()).all(|((inp, _), p)| p.strip_suffix(&inp.argv[ai]) == Some(pref0)) {
                return Some(PathExpr::PrefixArg(pref0.to_string(), ai));
            }
        }
    }
    // Constant path.
    if paths.iter().all(|p| *p == paths[0]) {
        return Some(PathExpr::Const(paths[0].clone()));
    }
    None
}

fn synth_file_plan(
    obs: &[(Input, Output)],
    sig: &CausalSig,
    guide_probs: &[f64; GUIDE_OUT],
    mem: &MemoryState,
    fast_mode: bool,
    rng: &mut Rng,
    stats: &mut SynthStats,
) -> FilePlan {
    if obs.is_empty() || obs.iter().all(|(i, o)| i.files == o.files) {
        return FilePlan::Unchanged;
    }
    if obs.iter().all(|(_, o)| o.files.is_empty()) {
        return FilePlan::Clear;
    }

    // Direct semantic check for exact Rename, Copy, and Delete by arg positions (handles overwrites cleanly!).
    let min_argc = obs.iter().map(|(i, _)| i.argv.len()).min().unwrap_or(0);
    if min_argc >= 3 {
        for si in 1..min_argc.min(5) {
            for di in 1..min_argc.min(5) {
                if si == di { continue; }
                let fp_ren = FilePlan::Ops(vec![FileOp::Rename { src: PathExpr::Arg(si), dst: PathExpr::Arg(di) }]);
                if obs.iter().all(|(inp, out)| eval_file_plan(&fp_ren, inp) == out.files) {
                    return fp_ren;
                }
                let fp_cp = FilePlan::Ops(vec![FileOp::Copy { src: PathExpr::Arg(si), dst: PathExpr::Arg(di) }]);
                if obs.iter().all(|(inp, out)| eval_file_plan(&fp_cp, inp) == out.files) {
                    return fp_cp;
                }
            }
        }
    }
    if min_argc >= 2 {
        for di in 1..min_argc.min(5) {
            let fp_del = FilePlan::Ops(vec![FileOp::Delete { path: PathExpr::Arg(di) }]);
            if obs.iter().all(|(inp, out)| eval_file_plan(&fp_del, inp) == out.files) {
                return fp_del;
            }
        }
    }

    let mut written_paths: Vec<Vec<String>> = Vec::new();
    let mut deleted_paths: Vec<Vec<String>> = Vec::new();
    for (inp, out) in obs {
        let mut wr = Vec::new();
        let mut dl = Vec::new();
        for (k, v) in &out.files {
            if inp.files.get(k) != Some(v) {
                wr.push(k.clone());
            }
        }
        for k in inp.files.keys() {
            if !out.files.contains_key(k) {
                dl.push(k.clone());
            }
        }
        written_paths.push(wr);
        deleted_paths.push(dl);
    }

    let mut ops: Vec<FileOp> = Vec::new();

    // Case 1: Single written path + optional single deleted path (Write, Append, Copy, Rename, Transform+Delete!).
    let all_1_write = written_paths.iter().all(|w| w.len() == 1);
    let all_1_del = deleted_paths.iter().all(|d| d.len() == 1);

    if all_1_write {
        let wpaths: Vec<String> = written_paths.iter().map(|w| w[0].clone()).collect();
        if let Some(dst_expr) = infer_path_expr(obs, &wpaths) {
            // Check exact Rename or Copy first.
            if all_1_del {
                let dpaths: Vec<String> = deleted_paths.iter().map(|d| d[0].clone()).collect();
                if let Some(src_expr) = infer_path_expr(obs, &dpaths) {
                    let is_exact_rename = obs.iter().zip(wpaths.iter().zip(dpaths.iter())).all(|((inp, out), (wp, dp))| {
                        inp.files.get(dp) == out.files.get(wp)
                    });
                    if is_exact_rename {
                        return FilePlan::Ops(vec![FileOp::Rename { src: src_expr, dst: dst_expr }]);
                    }
                    // Transform-and-move (write dst from transformed src, delete src)!
                    let clean_mask: Vec<bool> = obs.iter().map(|(_, o)| o.exit_code == 0).collect();
                    let pairs: Vec<(Input, Option<Vec<u8>>, Vec<u8>)> = obs.iter().zip(wpaths.iter()).map(|((inp, out), wp)| {
                        (inp.clone(), None, out.files.get(wp).cloned().unwrap_or_default())
                    }).collect();
                    let ranked = synth_byte_expr_ranked(&pairs, Some(&clean_mask), sig, guide_probs, mem, fast_mode, false, !fast_mode && obs.len() >= 3, rng, stats);
                    if let Some((be, _, _, _)) = ranked.into_iter().next() {
                        ops.push(FileOp::Write { path: dst_expr, content: be });
                        ops.push(FileOp::Delete { path: src_expr });
                        return FilePlan::Ops(ops);
                    }
                }
            }

            // Check if exact Copy from another existing file arg!
            if deleted_paths.iter().all(|d| d.is_empty()) {
                let max_a = obs.iter().map(|(i, _)| i.argv.len()).min().unwrap_or(0);
                for ai in 1..max_a.min(5) {
                    let is_copy = obs.iter().zip(wpaths.iter()).all(|((inp, out), wp)| {
                        inp.argv[ai] != *wp && inp.files.get(&inp.argv[ai]) == out.files.get(wp)
                    });
                    if is_copy {
                        return FilePlan::Ops(vec![FileOp::Copy { src: PathExpr::Arg(ai), dst: dst_expr }]);
                    }
                }
            }

            // Check if pure Append onto existing file!
            let clean_mask: Vec<bool> = obs.iter().map(|(_, o)| o.exit_code == 0).collect();
            let can_append = obs.iter().zip(wpaths.iter()).all(|((inp, out), wp)| {
                let old = inp.files.get(wp).map(|v| v.as_slice()).unwrap_or(&[]);
                let new = out.files.get(wp).map(|v| v.as_slice()).unwrap_or(&[]);
                !old.is_empty() && new.starts_with(old) && new.len() >= old.len()
            });
            let full_pairs: Vec<(Input, Option<Vec<u8>>, Vec<u8>)> = obs.iter().zip(wpaths.iter()).map(|((inp, out), wp)| {
                (inp.clone(), None, out.files.get(wp).cloned().unwrap_or_default())
            }).collect();
            let write_ranked = synth_byte_expr_ranked(&full_pairs, Some(&clean_mask), sig, guide_probs, mem, fast_mode, false, !fast_mode && obs.len() >= 3, rng, stats);
            let mut best_op = write_ranked.into_iter().next().map(|(be, sc, _, _)| (FileOp::Write { path: dst_expr.clone(), content: be }, sc));

            if can_append {
                let app_pairs: Vec<(Input, Option<Vec<u8>>, Vec<u8>)> = obs.iter().zip(wpaths.iter()).map(|((inp, out), wp)| {
                    let old_len = inp.files.get(wp).map(|v| v.len()).unwrap_or(0);
                    let new = out.files.get(wp).map(|v| v.as_slice()).unwrap_or(&[]);
                    (inp.clone(), None, new[old_len..].to_vec())
                }).collect();
                let app_ranked = synth_byte_expr_ranked(&app_pairs, Some(&clean_mask), sig, guide_probs, mem, fast_mode, false, false, rng, stats);
                if let Some((be, sc, _, _)) = app_ranked.into_iter().next() {
                    let take_app = match &best_op {
                        Some((_, wsc)) => sc < *wsc,
                        None => true,
                    };
                    if take_app {
                        best_op = Some((FileOp::Append { path: dst_expr.clone(), content: be }, sc));
                    }
                }
            }

            if let Some((op, _)) = best_op {
                ops.push(op);
            }
        }
    } else if all_1_del && written_paths.iter().all(|w| w.is_empty()) {
        let dpaths: Vec<String> = deleted_paths.iter().map(|d| d[0].clone()).collect();
        if let Some(del_expr) = infer_path_expr(obs, &dpaths) {
            return FilePlan::Ops(vec![FileOp::Delete { path: del_expr }]);
        }
    }

    if !ops.is_empty() {
        return FilePlan::Ops(ops);
    }

    // Fallback: check TransformAll (every existing file transformed by the same ByteExpr).
    let same_keys = obs.iter().all(|(i, o)| i.files.len() == o.files.len() && i.files.keys().all(|k| o.files.contains_key(k)));
    if same_keys {
        let mut f_pairs: Vec<(Input, Option<Vec<u8>>, Vec<u8>)> = Vec::new();
        for (inp, out) in obs {
            for (k, ov) in &out.files {
                if let Some(iv) = inp.files.get(k) {
                    if f_pairs.len() < 16 {
                        f_pairs.push((inp.clone(), Some(iv.clone()), ov.clone()));
                    }
                }
            }
        }
        if !f_pairs.is_empty() {
            let ranked = synth_byte_expr_ranked(&f_pairs, None, sig, guide_probs, mem, fast_mode, false, false, rng, stats);
            if let Some((be, _, loss, _)) = ranked.into_iter().next() {
                if loss < 1e-6 {
                    return FilePlan::Ops(vec![FileOp::TransformAll { content: be }]);
                }
            }
        }
    }

    FilePlan::Unchanged
}

fn synth_leaf_action(
    obs: &[(Input, Output)],
    sig: &CausalSig,
    guide_probs: &[f64; GUIDE_OUT],
    mem: &MemoryState,
    fast_mode: bool,
    allow_neural: bool,
    rng: &mut Rng,
    stats: &mut SynthStats,
) -> Vec<ActionPlan> {
    if obs.is_empty() {
        return vec![ActionPlan {
            exit_code: ExitExpr::Const(0),
            stdout: ByteExpr::Empty,
            stderr: ByteExpr::Empty,
            files: FilePlan::Unchanged,
        }];
    }
    // Majority exit_code.
    let mut ec_counts: BTreeMap<i32, usize> = BTreeMap::new();
    for (_, o) in obs {
        *ec_counts.entry(o.exit_code).or_insert(0) += 1;
    }
    let best_ec = ec_counts.into_iter().max_by_key(|&(_, c)| c).map(|(k, _)| k).unwrap_or(0);
    let exit_code = ExitExpr::Const(best_ec);

    let so_pairs: Vec<(Input, Option<Vec<u8>>, Vec<u8>)> = obs.iter().map(|(i, o)| (i.clone(), None, o.stdout.clone())).collect();
    let se_pairs: Vec<(Input, Option<Vec<u8>>, Vec<u8>)> = obs.iter().map(|(i, o)| (i.clone(), None, o.stderr.clone())).collect();
    let clean_mask: Vec<bool> = obs.iter().map(|(_, o)| o.exit_code == 0).collect();

    let use_neural = allow_neural && best_ec == 0 && obs.len() >= 3;
    let so_ranked = synth_byte_expr_ranked(&so_pairs, Some(&clean_mask), sig, guide_probs, mem, fast_mode, false, use_neural, rng, stats);
    let se_ranked = synth_byte_expr_ranked(&se_pairs, None, sig, guide_probs, mem, true, true, false, rng, stats);
    let files = synth_file_plan(obs, sig, guide_probs, mem, fast_mode, rng, stats);

    let best_se = se_ranked.into_iter().next().map(|x| x.0).unwrap_or(ByteExpr::Empty);
    let mut actions = Vec::new();
    for (so, _, _, _) in so_ranked.into_iter().take(4) {
        actions.push(ActionPlan {
            exit_code: exit_code.clone(),
            stdout: so,
            stderr: best_se.clone(),
            files: files.clone(),
        });
    }
    if actions.is_empty() {
        actions.push(ActionPlan {
            exit_code,
            stdout: ByteExpr::Empty,
            stderr: best_se,
            files,
        });
    }
    actions
}

// Candidate general guard predicates (never input-blob memorization!).
fn generate_candidate_guards(obs: &[(Input, Output)]) -> Vec<GuardPred> {
    let mut guards: Vec<GuardPred> = Vec::new();
    let mut argcs = BTreeSet::new();
    let mut arg_vals: BTreeMap<usize, BTreeSet<Vec<u8>>> = BTreeMap::new();
    let mut file_paths = BTreeSet::new();

    for (inp, _) in obs {
        argcs.insert(inp.argv.len());
        for i in 1..inp.argv.len().min(5) {
            arg_vals.entry(i).or_insert_with(BTreeSet::new).insert(inp.argv[i].as_bytes().to_vec());
        }
        for k in inp.files.keys() {
            if file_paths.len() < 4 { file_paths.insert(k.clone()); }
        }
    }

    for &c in &argcs {
        guards.push(GuardPred::ArgcCmp(CmpOp::Eq, c));
        guards.push(GuardPred::ArgcCmp(CmpOp::Ne, c));
        guards.push(GuardPred::ArgcCmp(CmpOp::Lt, c));
        guards.push(GuardPred::ArgcCmp(CmpOp::Ge, c));
    }
    for (ai, _) in &arg_vals {
        guards.push(GuardPred::FileExists(PathExpr::Arg(*ai)));
        guards.push(GuardPred::ArgIsInt(*ai));
        guards.push(GuardPred::ArgIntCmp(*ai, CmpOp::Eq, 0));
        guards.push(GuardPred::ArgIntCmp(*ai, CmpOp::Lt, 0));
        guards.push(GuardPred::ArgIntCmp(*ai, CmpOp::Le, 0));
        guards.push(GuardPred::FileEmpty(PathExpr::Arg(*ai)));
    }
    for p in &file_paths {
        guards.push(GuardPred::FileExists(PathExpr::Const(p.clone())));
    }
    guards.push(GuardPred::StdinEmpty);

    // Inferred BytesInRange guards from per-output-regime groups, non-empty-stdout, and clean subsets!
    let mut regime_groups: BTreeMap<(i32, bool, bool, bool, u8, u8), Vec<&[u8]>> = BTreeMap::new();
    for (inp, out) in obs {
        let (ob_lo, ob_hi) = match byte_range_of_samples(&[out.stdout.as_slice()], true) {
            Some((lo, hi)) => (lo / 32, hi / 32),
            None => (255u8, 255u8),
        };
        let key = (out.exit_code, out.stderr.is_empty(), out.stdout.is_empty(), out.files == inp.files, ob_lo, ob_hi);
        regime_groups.entry(key).or_insert_with(Vec::new).push(inp.stdin.as_slice());
    }
    for ((ec, _, so_empty, _, _, _), group) in &regime_groups {
        if *ec == 0 && !*so_empty && group.len() >= 2 {
            if let Some((lo, hi)) = byte_range_of_samples(group, true) {
                if (hi as i64) - (lo as i64) + 1 <= 64 {
                    guards.push(GuardPred::BytesInRange { src: SourceExpr::Stdin, strip_nl: true, lo, hi });
                }
            }
        }
    }
    let clean_stdins: Vec<&[u8]> = obs.iter()
        .filter(|(_, o)| o.exit_code == 0)
        .map(|(i, _)| i.stdin.as_slice())
        .collect();
    if let Some((lo, hi, _)) = find_tight_alphabet_cluster(&clean_stdins) {
        guards.push(GuardPred::BytesInRange { src: SourceExpr::Stdin, strip_nl: true, lo, hi });
    }
    let ne_stdins: Vec<&[u8]> = obs.iter()
        .filter(|(_, o)| o.exit_code == 0 && !o.stdout.is_empty())
        .map(|(i, _)| i.stdin.as_slice())
        .collect();
    if let Some((lo, hi)) = byte_range_of_samples(&ne_stdins, true) {
        if (hi as i64) - (lo as i64) + 1 <= 64 {
            guards.push(GuardPred::BytesInRange { src: SourceExpr::Stdin, strip_nl: true, lo, hi });
        }
    }
    if let Some((lo, hi)) = byte_range_of_samples(&clean_stdins, true) {
        if (hi as i64) - (lo as i64) + 1 <= 64 {
            guards.push(GuardPred::BytesInRange { src: SourceExpr::Stdin, strip_nl: true, lo, hi });
            guards.push(GuardPred::BytesInRange { src: SourceExpr::Stdin, strip_nl: false, lo, hi });
        }
    }
    for ai in 1..=2 {
        let clean_f: Vec<&[u8]> = obs.iter()
            .filter(|(i, o)| o.exit_code == 0 && i.argv.get(ai).and_then(|p| i.files.get(p)).is_some())
            .filter_map(|(i, _)| i.argv.get(ai).and_then(|p| i.files.get(p)).map(|v| v.as_slice()))
            .collect();
        if let Some((lo, hi)) = byte_range_of_samples(&clean_f, true) {
            if (hi as i64) - (lo as i64) + 1 <= 64 {
                guards.push(GuardPred::BytesInRange { src: SourceExpr::File(PathExpr::Arg(ai)), strip_nl: true, lo, hi });
            }
        }
    }

    // Length-mismatch and genuine multi-element int-parse guards (avoid 1-element IntSeq trap in guards!).
    let sp = IntSeqCodec { sep: b" ".to_vec(), trailing_nl: TrailingNl::WhenNonEmpty };
    let nl = IntSeqCodec { sep: b"\n".to_vec(), trailing_nl: TrailingNl::WhenNonEmpty };
    guards.push(GuardPred::TwoSeqLenNeq(SourceExpr::File(PathExpr::Arg(1)), SourceExpr::File(PathExpr::Arg(2)), Some(sp.clone())));
    guards.push(GuardPred::TwoSeqLenNeq(SourceExpr::File(PathExpr::Arg(1)), SourceExpr::File(PathExpr::Arg(2)), Some(nl.clone())));
    guards.push(GuardPred::TwoSeqLenNeq(SourceExpr::Stdin, SourceExpr::File(PathExpr::Arg(1)), Some(sp.clone())));
    guards.push(GuardPred::TwoSeqLenNeq(SourceExpr::File(PathExpr::Arg(1)), SourceExpr::File(PathExpr::Arg(2)), None));
    guards.push(GuardPred::SeqLenCmp(SourceExpr::Stdin, Some(sp.clone()), CmpOp::Eq, 0));
    guards.push(GuardPred::SeqLenCmp(SourceExpr::Stdin, None, CmpOp::Lt, 2));
    let any_multi_sp = obs.iter().any(|(i, _)| parse_int_seq_strict(&i.stdin, &sp).map(|v| v.len() >= 2).unwrap_or(false));
    let any_multi_nl = obs.iter().any(|(i, _)| parse_int_seq_strict(&i.stdin, &nl).map(|v| v.len() >= 2).unwrap_or(false));
    if any_multi_sp {
        guards.push(GuardPred::IntSeqParseOk(SourceExpr::Stdin, sp));
    }
    if any_multi_nl {
        guards.push(GuardPred::IntSeqParseOk(SourceExpr::Stdin, nl));
    }

    // Add string-equality guards AFTER structural guards so compounds prioritize FileExists & Argc!
    for (ai, vals) in &arg_vals {
        for v in vals.iter().take(6) {
            if v.len() <= 24 {
                guards.push(GuardPred::ArgEq(*ai, v.clone()));
            }
        }
    }

    // Keep only guards that produce a non-trivial split on obs.
    let mut useful: Vec<GuardPred> = Vec::new();
    for g in guards {
        let mut tr = 0usize;
        for (inp, _) in obs {
            if eval_guard(&g, inp) { tr += 1; }
        }
        if tr > 0 && tr < obs.len() {
            useful.push(g);
        }
    }

    // Add conjunctions & disjunctions of top structural guards (e.g. argc == 3 && file_exists(arg1) && file_exists(arg2)).
    let atomic_len = useful.len().min(12);
    let mut compound = Vec::new();
    for i in 0..atomic_len {
        for j in (i + 1)..atomic_len {
            for cand in [
                GuardPred::And(Box::new(useful[i].clone()), Box::new(useful[j].clone())),
                GuardPred::Or(Box::new(useful[i].clone()), Box::new(useful[j].clone())),
                GuardPred::Or(Box::new(useful[i].clone()), Box::new(GuardPred::Not(Box::new(useful[j].clone())))),
                GuardPred::And(Box::new(useful[i].clone()), Box::new(GuardPred::Not(Box::new(useful[j].clone())))),
            ] {
                let mut tr = 0usize;
                for (inp, _) in obs {
                    if eval_guard(&cand, inp) { tr += 1; }
                }
                if tr > 0 && tr < obs.len() {
                    compound.push(cand);
                }
            }
        }
    }
    useful.extend(compound);
    useful
}

fn regime_purity_gain(g: &GuardPred, obs: &[(Input, Output)]) -> f64 {
    let mut t_ec: BTreeMap<(i32, bool, bool, bool, u8, u8), usize> = BTreeMap::new();
    let mut f_ec: BTreeMap<(i32, bool, bool, bool, u8, u8), usize> = BTreeMap::new();
    let mut nt = 0usize;
    let mut nf = 0usize;
    for (inp, out) in obs {
        let (ob_lo, ob_hi) = match byte_range_of_samples(&[out.stdout.as_slice()], true) {
            Some((lo, hi)) => (lo / 32, hi / 32),
            None => (255u8, 255u8),
        };
        let sig = (out.exit_code, out.stderr.is_empty(), out.stdout.is_empty(), out.files == inp.files, ob_lo, ob_hi);
        if eval_guard(g, inp) {
            *t_ec.entry(sig).or_insert(0) += 1;
            nt += 1;
        } else {
            *f_ec.entry(sig).or_insert(0) += 1;
            nf += 1;
        }
    }
    if nt == 0 || nf == 0 {
        return -1.0;
    }
    let gini = |m: &BTreeMap<(i32, bool, bool, bool, u8, u8), usize>, n: usize| -> f64 {
        let nf = n as f64;
        let mut s = 0.0;
        for &c in m.values() {
            let p = (c as f64) / nf;
            s += p * p;
        }
        1.0 - s
    };
    let n = obs.len() as f64;
    let weighted = ((nt as f64) * gini(&t_ec, nt) + (nf as f64) * gini(&f_ec, nf)) / n;
    (1.0 - weighted) - 0.005 * complexity_guard(g)
}

fn synth_exec_tree(
    obs: &[(Input, Output)],
    sig: &CausalSig,
    guide_probs: &[f64; GUIDE_OUT],
    mem: &MemoryState,
    depth: usize,
    fast_mode: bool,
    rng: &mut Rng,
    stats: &mut SynthStats,
) -> Vec<(ExecProgram, ScoreReport)> {
    // Only train executable neural circuits when not in fast mid-loop probing and obs look like a single clean regime.
    let all_same_ec = obs.iter().all(|(_, o)| o.exit_code == obs[0].1.exit_code);
    let all_same_se_empty = obs.iter().all(|(_, o)| o.stderr.is_empty() == obs[0].1.stderr.is_empty());
    let allow_neural_here = !fast_mode && all_same_ec && all_same_se_empty && obs.len() >= 3;

    let leaf_actions = synth_leaf_action(obs, sig, guide_probs, mem, fast_mode, allow_neural_here, rng, stats);
    let mut results: Vec<(ExecProgram, ScoreReport)> = Vec::new();
    for a in leaf_actions {
        let p = ExecProgram::Leaf(a);
        let sc = score_exec(&p, obs);
        results.push((p, sc));
    }
    results.sort_by(|a, b| a.1.total.total_cmp(&b.1.total));

    // If leaf already achieves exact match across all observations, keep it as primary.
    if depth == 0 || obs.len() < 2 || results[0].1.exact == obs.len() {
        results.truncate(6);
        return results;
    }

    // Avoid pointless guard branching when there is only one homogeneous regime and no meaningful arg/file/output/alphabet split.
    let any_file_var = obs.iter().any(|(i, o)| (i.files == o.files) != (obs[0].0.files == obs[0].1.files));
    let any_argv_var = obs.iter().any(|(i, _)| i.argv != obs[0].0.argv);
    let any_so_empty_var = obs.iter().any(|(_, o)| o.stdout.is_empty() != obs[0].1.stdout.is_empty());
    let all_stdins: Vec<&[u8]> = obs.iter().map(|(i, _)| i.stdin.as_slice()).collect();
    let mut out_classes: BTreeSet<(u8, u8)> = BTreeSet::new();
    for (_, o) in obs {
        if !o.stdout.is_empty() {
            let cls = match byte_range_of_samples(&[o.stdout.as_slice()], true) {
                Some((lo, hi)) => (lo / 32, hi / 32),
                None => (255u8, 255u8),
            };
            out_classes.insert(cls);
        }
    }
    let has_alpha_outlier = out_classes.len() >= 2 || find_tight_alphabet_cluster(&all_stdins).is_some();
    if all_same_ec && all_same_se_empty && !any_file_var && !any_so_empty_var && !has_alpha_outlier
        && (!any_argv_var || sig.extra_args_unused == Some(true))
    {
        results.truncate(6);
        return results;
    }

    let mut guards = generate_candidate_guards(obs);
    guards.sort_by(|a, b| regime_purity_gain(b, obs).total_cmp(&regime_purity_gain(a, obs)));
    let max_guards = if fast_mode { 3 } else { 6 };

    // Deduplicate guards by their exact partition bitmask over obs.
    let mut seen_parts: BTreeSet<Vec<bool>> = BTreeSet::new();
    let mut tested = 0usize;

    for g in guards {
        if tested >= max_guards {
            break;
        }
        let part: Vec<bool> = obs.iter().map(|(inp, _)| eval_guard(&g, inp)).collect();
        let inv_part: Vec<bool> = part.iter().map(|&b| !b).collect();
        if !seen_parts.insert(part) {
            continue;
        }
        seen_parts.insert(inv_part);
        tested += 1;

        let mut t_obs = Vec::new();
        let mut f_obs = Vec::new();
        for (inp, out) in obs {
            if eval_guard(&g, inp) {
                t_obs.push((inp.clone(), out.clone()));
            } else {
                f_obs.push((inp.clone(), out.clone()));
            }
        }
        if t_obs.is_empty() || f_obs.is_empty() {
            continue;
        }

        let next_depth = if fast_mode && depth > 1 { 1 } else { depth - 1 };
        let t_sub = synth_exec_tree(&t_obs, sig, guide_probs, mem, next_depth, fast_mode, rng, stats);
        let f_sub = synth_exec_tree(&f_obs, sig, guide_probs, mem, next_depth, fast_mode, rng, stats);
        if let (Some((tp, _)), Some((fp, _))) = (t_sub.into_iter().next(), f_sub.into_iter().next()) {
            let branched = ExecProgram::Branch {
                cond: g,
                then_b: Box::new(tp),
                else_b: Box::new(fp),
            };
            let sc = score_exec(&branched, obs);
            let exact = sc.exact == obs.len();
            results.push((branched, sc));
            results.sort_by(|a, b| a.1.total.total_cmp(&b.1.total));
            if results.len() > 6 {
                results.truncate(6);
            }
            if exact && results[0].1.exact == obs.len() && tested >= 2 {
                break;
            }
        }
    }

    results
}

// ============================================================================
// Causal Active Prober and Main Entry Point
// ============================================================================

struct ExecState {
    examples: Vec<Input>,
    obs: Vec<(Input, Output)>,
    seen_inputs: Vec<Input>,
    sig: CausalSig,
    starter_queue: Vec<Input>,
    starter_idx: usize,
    channel_probed: bool,
    channel_split_queue: Vec<Input>,
    causal_stage: usize, // 0=need base, 1=early, 2=late, 3=len, 4=nonlin/edge, 5=done
    causal_base: Option<(Input, Output, Option<String>, Option<IntSeqCodec>, Vec<i64>, Vec<i64>)>,
    early_delta: Option<(usize, i64, Vec<i64>)>,
    rivals: Vec<(ExecProgram, ScoreReport)>,
    last_synth_obs: usize,
    falsifiers_tried: usize,
    mem_fast_track: bool,
}

impl ExecState {
    fn new(examples: Vec<Input>) -> Self {
        Self {
            examples,
            obs: Vec::new(),
            seen_inputs: Vec::new(),
            sig: CausalSig::new(),
            starter_queue: Vec::new(),
            starter_idx: 0,
            channel_probed: false,
            channel_split_queue: Vec::new(),
            causal_stage: 0,
            causal_base: None,
            early_delta: None,
            rivals: Vec::new(),
            last_synth_obs: 0,
            falsifiers_tried: 0,
            mem_fast_track: false,
        }
    }

    fn has_seen(&self, inp: &Input) -> bool {
        self.seen_inputs.iter().any(|x| x == inp)
    }

    fn record_obs(&mut self, inp: Input, out: Output) {
        if !self.has_seen(&inp) {
            self.seen_inputs.push(inp.clone());
        }
        // Avoid exact duplicate (inp, out) entries skewing loss weights.
        if !self.obs.iter().any(|(i, o)| i == &inp && o == &out) {
            self.obs.push((inp, out));
        }
    }
}

fn is_identity_obs(inp: &Input, out: &Output) -> bool {
    out.exit_code == 0 && out.stdout == inp.stdin && out.stderr.is_empty() && out.files == inp.files
}

fn input_payload_size(inp: &Input) -> usize {
    let fsum: usize = inp.files.values().map(|v| v.len()).sum();
    inp.stdin.len() + fsum
}

fn build_diverse_starter_queue(st: &mut ExecState) {
    if st.examples.is_empty() {
        return;
    }
    let mut picks: Vec<Input> = Vec::new();
    let push_uniq = |dst: &mut Vec<Input>, inp: Input| {
        if is_valid_request(&inp) && !dst.iter().any(|x| x == &inp) {
            dst.push(inp);
        }
    };

    // 1. Pick shortest non-empty example and longest example (screen short & long!).
    let mut idxs: Vec<usize> = (0..st.examples.len()).collect();
    idxs.sort_by_key(|&i| (input_payload_size(&st.examples[i]), st.examples[i].argv.len()));

    if let Some(&first) = idxs.first() {
        push_uniq(&mut picks, st.examples[first].clone());
    }
    if let Some(&last) = idxs.last() {
        push_uniq(&mut picks, st.examples[last].clone());
    }
    // 2. Pick examples with distinct argc, argv[1], or file presence.
    let mut seen_shapes: BTreeSet<(usize, Option<String>, bool)> = BTreeSet::new();
    for p in &picks {
        seen_shapes.insert((p.argv.len(), p.argv.get(1).cloned(), !p.files.is_empty()));
    }
    for ex in &st.examples {
        let shape = (ex.argv.len(), ex.argv.get(1).cloned(), !ex.files.is_empty());
        if seen_shapes.insert(shape) {
            push_uniq(&mut picks, ex.clone());
        }
    }
    // Add remaining examples (up to 6 total starters from examples).
    for ex in &st.examples {
        if picks.len() >= 6 { break; }
        push_uniq(&mut picks, ex.clone());
    }

    // If all examples have small or uniform payload size, synthesize one varied longer starter
    // matching the detected format (multi-element IntSeq, compact alphabet, or general bytes).
    let max_sz = picks.iter().map(input_payload_size).max().unwrap_or(0);
    if max_sz < 16 {
        if let Some(base) = st.examples.first().cloned() {
            let mut long_inp = base.clone();
            let ex_stdins: Vec<&[u8]> = st.examples.iter().map(|e| e.stdin.as_slice()).collect();
            let int_codecs = detect_int_codecs(&ex_stdins);
            if !long_inp.stdin.is_empty() {
                let hnl = long_inp.stdin.last() == Some(&b'\n');
                if let Some(mut c) = int_codecs.into_iter().next() {
                    c.trailing_nl = if hnl { TrailingNl::WhenNonEmpty } else { TrailingNl::Never };
                    long_inp.stdin = format_int_seq(&[3, 1, 4, 4, 2, 7, -2, 5, 5], &c, hnl);
                } else if let Some((lo, hi)) = byte_range_of_samples(&ex_stdins, true) {
                    let span = ((hi as usize) - (lo as usize) + 1).max(2);
                    let pat = [0usize, 1, 2, 2, 0, 3, 1, 0, 2, 1];
                    let mut buf: Vec<u8> = pat.iter().map(|&k| lo + (k % span) as u8).collect();
                    if hnl { buf.push(b'\n'); }
                    long_inp.stdin = buf;
                } else {
                    long_inp.stdin = if hnl { b"abccdeefgh\n".to_vec() } else { b"abccdeefgh".to_vec() };
                }
                push_uniq(&mut picks, long_inp);
            } else if let Some(first_key) = base.files.keys().next().cloned() {
                let f_slices: Vec<&[u8]> = st.examples.iter().filter_map(|e| e.files.get(&first_key).map(|v| v.as_slice())).collect();
                let f_codecs = detect_int_codecs(&f_slices);
                let data = base.files.get(&first_key).cloned().unwrap_or_default();
                let hnl = data.last() == Some(&b'\n');
                if let Some(mut c) = f_codecs.into_iter().next() {
                    c.trailing_nl = if hnl { TrailingNl::WhenNonEmpty } else { TrailingNl::Never };
                    long_inp.files.insert(first_key, format_int_seq(&[3, 1, 4, 4, 2, 7, -2, 5, 5], &c, hnl));
                    push_uniq(&mut picks, long_inp);
                } else if let Some((lo, hi)) = byte_range_of_samples(&f_slices, true) {
                    let span = ((hi as usize) - (lo as usize) + 1).max(2);
                    let pat = [0usize, 1, 2, 2, 0, 3, 1, 0, 2, 1];
                    let mut buf: Vec<u8> = pat.iter().map(|&k| lo + (k % span) as u8).collect();
                    if hnl { buf.push(b'\n'); }
                    long_inp.files.insert(first_key, buf);
                    push_uniq(&mut picks, long_inp);
                }
            }
        }
    }

    st.starter_queue = picks;
}

fn collect_clean_stream_samples<'a>(st: &'a ExecState, file_opt: &Option<String>) -> Vec<&'a [u8]> {
    let mut out = Vec::new();
    for (inp, o) in &st.obs {
        if o.exit_code != 0 { continue; }
        let s = match file_opt {
            Some(p) => inp.files.get(p).map(|v| v.as_slice()).unwrap_or(&[]),
            None => inp.stdin.as_slice(),
        };
        if !s.is_empty() { out.push(s); }
    }
    if out.is_empty() {
        for ex in &st.examples {
            let s = match file_opt {
                Some(p) => ex.files.get(p).map(|v| v.as_slice()).unwrap_or(&[]),
                None => ex.stdin.as_slice(),
            };
            if !s.is_empty() { out.push(s); }
        }
    }
    out
}

fn infer_clean_int_codec(st: &ExecState, file_opt: &Option<String>) -> Option<IntSeqCodec> {
    let samples = collect_clean_stream_samples(st, file_opt);
    detect_int_codecs(&samples).into_iter().next()
}

fn infer_clean_input_alphabet(st: &ExecState, file_opt: &Option<String>) -> Option<(u8, u8)> {
    // Group clean (exit_code == 0, non-empty stdout) observations by coarse output class so
    // constant error outputs (e.g. "ERR\n" with exit_code == 0) do not poison the probe alphabet!
    let mut by_cls: BTreeMap<(u8, u8), (Vec<&[u8]>, BTreeSet<&[u8]>)> = BTreeMap::new();
    for (inp, o) in &st.obs {
        if o.exit_code != 0 || o.stdout.is_empty() { continue; }
        let s = match file_opt {
            Some(p) => inp.files.get(p).map(|v| v.as_slice()).unwrap_or(&[]),
            None => inp.stdin.as_slice(),
        };
        if s.is_empty() { continue; }
        let cls = match byte_range_of_samples(&[o.stdout.as_slice()], true) {
            Some((lo, hi)) => (lo / 32, hi / 32),
            None => (255u8, 255u8),
        };
        let entry = by_cls.entry(cls).or_insert_with(|| (Vec::new(), BTreeSet::new()));
        entry.0.push(s);
        entry.1.insert(o.stdout.as_slice());
    }
    // Prefer the variable-output class (>= 2 distinct outputs) with the tightest valid compact alphabet.
    let mut best_var: Option<(u8, u8, i64, usize)> = None;
    for (_, (in_s, uniq_out)) in &by_cls {
        if uniq_out.len() >= 2 {
            if let Some((lo, hi)) = byte_range_of_samples(in_s, true) {
                let sp = (hi as i64) - (lo as i64) + 1;
                if sp >= 2 && sp <= 64 {
                    let take = match best_var {
                        None => true,
                        Some((_, _, bsp, bcnt)) => uniq_out.len() > bcnt || (uniq_out.len() == bcnt && sp < bsp),
                    };
                    if take { best_var = Some((lo, hi, sp, uniq_out.len())); }
                }
            }
        }
    }
    if let Some((lo, hi, _, _)) = best_var {
        return Some((lo, hi));
    }
    let samples = collect_clean_stream_samples(st, file_opt);
    if let Some((lo, hi, _)) = find_tight_alphabet_cluster(&samples) {
        return Some((lo, hi));
    }
    let (lo, hi) = byte_range_of_samples(&samples, true)?;
    let span = (hi as i64) - (lo as i64) + 1;
    if span >= 2 && span <= 64 {
        Some((lo, hi))
    } else {
        None
    }
}

fn best_nontrivial_starter(st: &ExecState) -> Option<(Input, Output)> {
    // Strongly prefer clean (exit_code == 0), NON-identity observation with meaningful length,
    // excluding synthetic channel-probe inputs carrying probe_unused_arg / probe_unused_f.tmp.
    let mut best: Option<(i64, usize)> = None;
    for (idx, (inp, out)) in st.obs.iter().enumerate() {
        let is_channel_probe = inp.files.contains_key("probe_unused_f.tmp")
            || inp.argv.iter().any(|a| a == "probe_unused_arg");
        if is_channel_probe {
            continue;
        }
        let is_id = is_identity_obs(inp, out);
        let is_clean = out.exit_code == 0;
        let payload = input_payload_size(inp) as i64;
        let score = if is_clean && !is_id {
            1000 + payload.min(80)
        } else if !is_id {
            400 + payload.min(80)
        } else if is_clean {
            100 + payload.min(80)
        } else {
            payload.min(80)
        };
        if best.map(|(bs, _)| score > bs).unwrap_or(true) {
            best = Some((score, idx));
        }
    }
    best.map(|(_, i)| st.obs[i].clone())
}

fn detect_active_stream_for_causal(inp: &Input, out: &Output) -> (Option<String>, Vec<u8>, Vec<u8>) {
    // Returns (optional_file_path, input_bytes, output_bytes)
    let out_bytes = if !out.stdout.is_empty() {
        out.stdout.clone()
    } else {
        // Check if a file was written/modified!
        let mut written = Vec::new();
        for (k, v) in &out.files {
            if inp.files.get(k) != Some(v) && !v.is_empty() {
                written = v.clone();
                break;
            }
        }
        written
    };
    if !inp.stdin.is_empty() {
        return (None, inp.stdin.clone(), out_bytes);
    }
    for i in 1..inp.argv.len() {
        if let Some(data) = inp.files.get(&inp.argv[i]) {
            if !data.is_empty() {
                return (Some(inp.argv[i].clone()), data.clone(), out_bytes);
            }
        }
    }
    if let Some((k, data)) = inp.files.iter().next() {
        return (Some(k.clone()), data.clone(), out_bytes);
    }
    (None, inp.stdin.clone(), out_bytes)
}

fn parse_stream_items(raw: &[u8], codec: &Option<IntSeqCodec>) -> Vec<i64> {
    match codec {
        Some(c) => parse_int_seq(raw, c).unwrap_or_default(),
        None => {
            let body = if raw.last() == Some(&b'\n') { &raw[..raw.len() - 1] } else { raw };
            body.iter().map(|&b| b as i64).collect()
        }
    }
}

fn format_stream_items(items: &[i64], codec: &Option<IntSeqCodec>, orig_raw: &[u8]) -> Vec<u8> {
    let hnl = orig_raw.last() == Some(&b'\n');
    match codec {
        Some(c) => format_int_seq(items, c, hnl),
        None => {
            let mut b: Vec<u8> = items.iter().map(|&v| v.clamp(32, 126) as u8).collect();
            if hnl { b.push(b'\n'); }
            b
        }
    }
}

fn with_stream_replaced(base: &Input, file_opt: &Option<String>, new_bytes: Vec<u8>) -> Input {
    let mut inp = base.clone();
    match file_opt {
        Some(p) => { inp.files.insert(p.clone(), new_bytes); }
        None => { inp.stdin = new_bytes; }
    }
    inp
}

fn extract_out_stream_for_causal(inp: &Input, out: &Output, codec: &Option<IntSeqCodec>) -> Vec<i64> {
    let raw = if !out.stdout.is_empty() {
        out.stdout.clone()
    } else {
        let mut written = Vec::new();
        for (k, v) in &out.files {
            if inp.files.get(k) != Some(v) {
                written = v.clone();
                break;
            }
        }
        written
    };
    parse_stream_items(&raw, codec)
}

fn prepare_causal_base(st: &mut ExecState) -> Option<Input> {
    // Pick the best clean non-identity starter with length >= 4, or expand a short one once.
    let (base_in, base_out) = best_nontrivial_starter(st)?;
    let (file_opt, in_raw, out_raw) = detect_active_stream_for_causal(&base_in, &base_out);
    if in_raw.is_empty() {
        st.causal_stage = 5;
        return None;
    }
    let codec = infer_clean_int_codec(st, &file_opt);
    let in_items = parse_stream_items(&in_raw, &codec);
    let out_items = parse_stream_items(&out_raw, &codec);

    if in_items.len() >= 5 {
        st.causal_base = Some((base_in, base_out, file_opt, codec, in_items, out_items));
        st.causal_stage = 1;
        return None;
    }

    // Synthesize a clean length-6 non-trivial base in the same format so single-site probes are crisp!
    let new_items = if codec.is_some() {
        vec![2, 5, 1, 6, 3, 4]
    } else if let Some((lo, hi)) = infer_clean_input_alphabet(st, &file_opt) {
        let span = ((hi as i64) - (lo as i64) + 1).max(2);
        [0i64, 1, 2, 1, 3, 0].iter().map(|&k| (lo as i64) + (k % span)).collect()
    } else {
        vec![98, 100, 102, 104, 106, 108]
    };
    let new_bytes = format_stream_items(&new_items, &codec, &in_raw);
    let req = with_stream_replaced(&base_in, &file_opt, new_bytes);
    if !st.has_seen(&req) && is_valid_request(&req) {
        Some(req)
    } else {
        st.causal_base = Some((base_in, base_out, file_opt, codec, in_items, out_items));
        st.causal_stage = 1;
        None
    }
}

fn next_causal_probe(st: &mut ExecState) -> Option<Input> {
    if st.causal_stage == 0 {
        if let Some(req) = prepare_causal_base(st) {
            return Some(req);
        }
    }
    let alpha_opt = {
        let fopt = st.causal_base.as_ref().map(|b| b.2.clone()).unwrap_or(None);
        infer_clean_input_alphabet(st, &fopt)
    };
    let (ref base_in, _, ref file_opt, ref codec, ref in_items, _) = match st.causal_base {
        Some(ref b) => b,
        None => { st.causal_stage = 5; return None; }
    };
    let orig_raw = match file_opt {
        Some(p) => base_in.files.get(p).map(|v| v.as_slice()).unwrap_or(&[]),
        None => base_in.stdin.as_slice(),
    };
    let n = in_items.len();
    if n < 3 {
        st.causal_stage = 5;
        return None;
    }

    let perturb_item = |cur: i64, step: i64| -> i64 {
        if codec.is_some() {
            cur.wrapping_add(step * 3)
        } else if let Some((lo, hi)) = alpha_opt {
            let span = ((hi as i64) - (lo as i64) + 1).max(2);
            let off = safe_rem_euclid(cur - (lo as i64), span);
            let adj = if step >= span { (span - 1).max(1) } else { step };
            (lo as i64) + safe_rem_euclid(off + adj, span)
        } else {
            cur.wrapping_add(step * 2)
        }
    };

    match st.causal_stage {
        1 => {
            // Early-site single-item perturbation (index 1, detects both backward->0 and forward->2..n-1).
            let mut p = in_items.clone();
            p[1] = perturb_item(p[1], 1);
            let req = with_stream_replaced(base_in, file_opt, format_stream_items(&p, codec, orig_raw));
            st.causal_stage = 2;
            if is_valid_request(&req) && !st.has_seen(&req) { Some(req) } else { next_causal_probe(st) }
        }
        2 => {
            // Late-site single-item perturbation (index n - 2).
            let mut p = in_items.clone();
            let idx = n - 2;
            p[idx] = perturb_item(p[idx], 1);
            let req = with_stream_replaced(base_in, file_opt, format_stream_items(&p, codec, orig_raw));
            st.causal_stage = 3;
            if is_valid_request(&req) && !st.has_seen(&req) { Some(req) } else { next_causal_probe(st) }
        }
        3 => {
            // Length perturbation: append 2 items at the end keeping prefix 0..n identical.
            let mut p = in_items.clone();
            if codec.is_some() {
                p.push(2);
                p.push(5);
            } else if let Some((lo, hi)) = alpha_opt {
                let span = ((hi as i64) - (lo as i64) + 1).max(2);
                p.push((lo as i64) + (1 % span));
                p.push((lo as i64) + (2 % span));
            } else {
                p.push(110);
                p.push(112);
            }
            let req = with_stream_replaced(base_in, file_opt, format_stream_items(&p, codec, orig_raw));
            st.causal_stage = 4;
            if is_valid_request(&req) && !st.has_seen(&req) { Some(req) } else { next_causal_probe(st) }
        }
        4 => {
            // Nonlinearity / double-delta probe at index 1.
            let mut p = in_items.clone();
            p[1] = perturb_item(p[1], 2);
            let req = with_stream_replaced(base_in, file_opt, format_stream_items(&p, codec, orig_raw));
            st.causal_stage = 5;
            if is_valid_request(&req) && !st.has_seen(&req) { Some(req) } else { None }
        }
        _ => None,
    }
}

fn update_causal_sig_from_probe(st: &mut ExecState, stage_ran: usize, inp: &Input, out: &Output) {
    let (_, _, ref _fopt, ref codec, ref in_items, ref base_out_items) = match st.causal_base {
        Some(ref b) => b,
        None => return,
    };
    let n = in_items.len();
    let pert_out = extract_out_stream_for_causal(inp, out, codec);
    st.sig.probed = true;

    match stage_ran {
        1 => {
            // Early-site perturbation at index 1.
            if pert_out.len() != base_out_items.len() {
                st.sig.var_length_on_val = true;
                st.sig.nonlinearity = st.sig.nonlinearity.max(0.8);
                st.sig.locality_radius = st.sig.locality_radius.max(2);
            } else {
                let mut changed_idxs = Vec::new();
                for i in 0..pert_out.len() {
                    if pert_out[i] != base_out_items[i] {
                        changed_idxs.push(i);
                    }
                }
                if !changed_idxs.is_empty() {
                    let min_c = changed_idxs[0];
                    let max_c = *changed_idxs.last().unwrap_or(&0);
                    if min_c < 1 {
                        st.sig.dir_r2l = true;
                    }
                    if max_c > 1 {
                        st.sig.dir_l2r = true;
                    }
                    let rad = ((max_c as i32 - 1).abs()).max((min_c as i32 - 1).abs());
                    if st.sig.locality_radius < 0 || rad > st.sig.locality_radius {
                        st.sig.locality_radius = rad;
                    }
                    if pert_out.len() >= 4 && max_c + 1 >= pert_out.len() {
                        st.sig.state_persistence = true;
                    }
                } else if st.sig.locality_radius < 0 {
                    st.sig.locality_radius = 0;
                }
                let diff: Vec<i64> = pert_out.iter().zip(base_out_items.iter()).map(|(a, b)| a.wrapping_sub(*b)).collect();
                st.early_delta = Some((1, if codec.is_some() { 3 } else { 2 }, diff));
            }
        }
        2 => {
            // Late-site perturbation at index n - 2.
            let site = n.saturating_sub(2);
            if pert_out.len() != base_out_items.len() {
                st.sig.var_length_on_val = true;
            } else {
                let mut min_c = usize::MAX;
                let mut max_c = 0usize;
                for i in 0..pert_out.len() {
                    if pert_out[i] != base_out_items[i] {
                        if i < min_c { min_c = i; }
                        if i > max_c { max_c = i; }
                    }
                }
                if min_c != usize::MAX {
                    if min_c < site {
                        st.sig.dir_r2l = true;
                    }
                    if max_c > site {
                        st.sig.dir_l2r = true;
                    }
                    let rad = ((max_c as i32 - site as i32).abs()).max((min_c as i32 - site as i32).abs());
                    if st.sig.locality_radius < 0 || rad > st.sig.locality_radius {
                        st.sig.locality_radius = rad;
                    }
                }
            }
        }
        3 => {
            // Length perturbation: check if prefix outputs 0..base_out_items.len() changed!
            let check_len = base_out_items.len().min(pert_out.len());
            let mut prefix_changed = false;
            for i in 0..check_len.saturating_sub(1) {
                if pert_out[i] != base_out_items[i] {
                    prefix_changed = true;
                    break;
                }
            }
            if prefix_changed {
                st.sig.length_sensitive = true;
            }
        }
        4 => {
            // Superposition check: compare delta(2d) vs 2 * delta(d)!
            if let Some((_, _, ref d1)) = st.early_delta {
                if pert_out.len() == base_out_items.len() && d1.len() == pert_out.len() {
                    let mut nonlin_cnt = 0usize;
                    for i in 0..pert_out.len() {
                        let d2 = pert_out[i].wrapping_sub(base_out_items[i]);
                        if d2 != d1[i].wrapping_mul(2) {
                            nonlin_cnt += 1;
                        }
                    }
                    if nonlin_cnt > 0 {
                        st.sig.nonlinearity = st.sig.nonlinearity.max((nonlin_cnt as f64) / (pert_out.len().max(1) as f64));
                    }
                } else {
                    st.sig.nonlinearity = st.sig.nonlinearity.max(0.8);
                }
            }
        }
        _ => {}
    }
}

fn generate_probe_candidates(
    st: &ExecState,
    shared_files_pool: &[Files],
    rng: &mut Rng,
) -> Vec<(Input, f64)> {
    let mut pool: Vec<(Input, f64)> = Vec::new();
    let mut push_p = |inp: Input, bonus: f64| {
        if is_valid_request(&inp) && !st.has_seen(&inp) && !pool.iter().any(|(x, _)| x == &inp) {
            pool.push((inp, bonus));
        }
    };

    let base = match best_nontrivial_starter(st) {
        Some((i, _)) => i,
        None => match st.examples.first() {
            Some(e) => e.clone(),
            None => return pool,
        },
    };
    let (file_opt, in_raw, _) = match best_nontrivial_starter(st) {
        Some((i, o)) => detect_active_stream_for_causal(&i, &o),
        None => (None, base.stdin.clone(), Vec::new()),
    };
    let codec = infer_clean_int_codec(st, &file_opt);
    let alpha_opt = if codec.is_none() { infer_clean_input_alphabet(st, &file_opt) } else { None };

    // 1. Length-stress and edge-value probes (empty, len 1, len 2, repeats, negatives/span-edges, longer len 12..16).
    let int_edges: [(&[i64], f64); 8] = [
        (&[], 0.9),
        (&[5], 1.1),
        (&[3, 3, 3, 1, 1, 5, 5], 1.3),
        (&[-4, 3, -1, 0, 5, -2], 1.2),
        (&[9, 7, 5, 3, 1, 2, 4, 6], 1.1),
        (&[0, 0, 1, 0, 2, 0, 3], 1.0),
        (&[2, 1, 4, 3, 6, 5, 8, 7, 2, 1, 4, 3, 5], 1.4),
        (&[1, 8, 2, 7, 3, 6, 4, 5, 1, 9, 0, 3, 7, 2], 1.3),
    ];
    let byte_edges: [(&[u8], f64); 6] = [
        (b"", 0.9),
        (b"a\n", 1.1),
        (b"aaabbccccd\n", 1.2),
        (b"zyxwvutsrqpo\n", 1.2),
        (b"hello world\nfoo bar\nhello world\n", 1.1),
        (b"A1b2C3d4E5f6G7\n", 1.1),
    ];

    if codec.is_some() {
        for (vals, bonus) in &int_edges {
            let bytes = format_stream_items(vals, &codec, &in_raw);
            push_p(with_stream_replaced(&base, &file_opt, bytes), *bonus);
        }
        let mut rvals = Vec::new();
        let len = 7 + rng.next_usize(6);
        for _ in 0..len {
            rvals.push((rng.next_usize(15) as i64) - 4);
        }
        let rbytes = format_stream_items(&rvals, &codec, &in_raw);
        push_p(with_stream_replaced(&base, &file_opt, rbytes), 1.0);
    } else if let Some((lo, hi)) = alpha_opt {
        let span = ((hi as usize) - (lo as usize) + 1).max(2);
        let hnl = in_raw.last() == Some(&b'\n');
        let fmt_alpha = |offs: &[usize], nl: bool| -> Vec<u8> {
            let mut b: Vec<u8> = offs.iter().map(|&k| lo + (k % span) as u8).collect();
            if nl && !offs.is_empty() { b.push(b'\n'); }
            b
        };
        let mid = span / 2;
        let top = span - 1;
        let full_ramp: Vec<usize> = (0..span).chain((0..span).rev()).take(15.max(span)).collect();
        let odd13: Vec<usize> = (0..13).map(|i| (i * 3 + 1) % span).collect();
        let even12: Vec<usize> = (0..12).map(|i| (i * 5 + top) % span).collect();
        let odd9: Vec<usize> = vec![0, top, mid, 1 % span, top, 0, mid, top.saturating_sub(1), 0];
        let even6: Vec<usize> = vec![0, mid, top, top, mid, 0];
        let alpha_pats: Vec<(Vec<usize>, f64)> = vec![
            (Vec::new(), 0.9),
            (vec![mid], 1.2),
            (vec![0, top], 1.3),
            (vec![0, 0, mid, top, top, mid, 0], 1.45),
            (even6, 1.55),
            (odd9, 1.65),
            (even12, 1.75),
            (odd13, 1.80),
            (full_ramp, 1.85),
        ];
        for (pat, bonus) in &alpha_pats {
            push_p(with_stream_replaced(&base, &file_opt, fmt_alpha(pat, hnl)), *bonus);
        }
        // Random in-alphabet sequence of length 8..15.
        let rlen = 8 + rng.next_usize(8);
        let mut roffs = Vec::with_capacity(rlen);
        for _ in 0..rlen { roffs.push(rng.next_usize(span)); }
        push_p(with_stream_replaced(&base, &file_opt, fmt_alpha(&roffs, hnl)), 1.2);

        // Trailing-newline toggle probe (disambiguates Always / WhenNonEmpty / MatchInput / Never!).
        if !in_raw.is_empty() {
            let mut toggled = in_raw.clone();
            if hnl { toggled.pop(); } else { toggled.push(b'\n'); }
            let clean_s = collect_clean_stream_samples(st, &file_opt);
            let all_same_nl = clean_s.iter().all(|s| (s.last() == Some(&b'\n')) == hnl);
            push_p(with_stream_replaced(&base, &file_opt, toggled), if all_same_nl { 4.2 } else { 1.1 });
        }
    } else {
        for (bytes, bonus) in &byte_edges {
            push_p(with_stream_replaced(&base, &file_opt, bytes.to_vec()), *bonus);
        }
        if !in_raw.is_empty() {
            let mut toggled = in_raw.clone();
            if toggled.last() == Some(&b'\n') { toggled.pop(); } else { toggled.push(b'\n'); }
            push_p(with_stream_replaced(&base, &file_opt, toggled), 1.6);
        }
    }

    // 2. Argument & Error-boundary probes (missing file, bad argc, existing dst, list-dir probes, unseen filename, mismatched 2-file lengths).
    // Give untested structural boundary probes high bonus so they are checked before random sequences!
    if !base.files.is_empty() && (base.argv.len() == 1 || st.sig.extra_files_unused == Some(false)) {
        // Test empty files map (important for file-listing tools!).
        let seen_empty_f = st.obs.iter().any(|(i, _)| i.files.is_empty());
        let mut ef = base.clone();
        ef.files.clear();
        push_p(ef, if seen_empty_f { 1.0 } else { 7.6 });

        // Test fresh multi-file map to falsify memorized constant listings!
        let mut mf = base.clone();
        mf.files.clear();
        mf.files.insert(String::from("alpha_p.txt"), b"p1\n".to_vec());
        mf.files.insert(String::from("zeta_p.txt"), b"p2\n".to_vec());
        push_p(mf, 7.2);

        if base.argv.len() == 1 && st.sig.extra_args_unused != Some(true) {
            let seen_argc2 = st.obs.iter().any(|(i, _)| i.argv.len() == 2);
            let mut more = base.clone();
            more.argv.push(String::from("extra_arg"));
            push_p(more, if seen_argc2 { 1.2 } else { 6.8 });
        }
    }

    if base.argv.len() >= 2 {
        // Fewer args (argc = 1, and argc = 2 when base has >= 3 args!)
        let seen_argc1 = st.obs.iter().any(|(i, _)| i.argv.len() == 1);
        let mut fewer = base.clone();
        fewer.argv.truncate(1);
        push_p(fewer, if seen_argc1 { 1.0 } else { 7.5 });

        if base.argv.len() >= 3 {
            let seen_argc2 = st.obs.iter().any(|(i, _)| i.argv.len() == 2);
            let mut fewer2 = base.clone();
            fewer2.argv.truncate(2);
            push_p(fewer2, if seen_argc2 { 1.0 } else { 7.8 });
        }

        // Extra arg
        if st.sig.extra_args_unused != Some(true) {
            let mut more = base.clone();
            more.argv.push(String::from("extra_probe_arg"));
            push_p(more, 1.2);
        }

        // Existing destination file probe for 2-arg copy/move commands (detects overwrite vs dst-exists error!).
        if base.argv.len() >= 3 && base.files.contains_key(&base.argv[1]) && !base.files.contains_key(&base.argv[2]) {
            let seen_dst_exists = st.obs.iter().any(|(i, _)| {
                i.argv.len() == base.argv.len()
                    && i.files.contains_key(&i.argv[1])
                    && i.files.contains_key(&i.argv[2])
                    && i.argv[1] != i.argv[2]
            });
            let mut ex_dst = base.clone();
            ex_dst.files.insert(ex_dst.argv[2].clone(), b"existing_dst\n".to_vec());
            push_p(ex_dst, if seen_dst_exists { 1.2 } else { 8.4 });
        }

        // Unseen filename / missing file probes!
        for ai in 1..base.argv.len().min(4) {
            let a = &base.argv[ai];
            if base.files.contains_key(a) {
                let missing_cnt = st.obs.iter().filter(|(i, _)| {
                    i.argv.len() == base.argv.len() && !i.files.contains_key(&i.argv[ai])
                }).count();
                // Missing file probe 1 (high priority if never tested yet!)
                let mut missing_a = base.clone();
                missing_a.argv[ai] = format!("missing_f{}_a.dat", ai);
                missing_a.files.remove(&missing_a.argv[ai]);
                push_p(missing_a, if missing_cnt == 0 { 9.0 } else { 1.2 });

                // Missing file probe 2 (needed when 1st missing file errored, to separate Template vs Const!)
                if missing_cnt == 1 {
                    let mut missing_b = base.clone();
                    missing_b.argv[ai] = format!("missing_f{}_b.dat", ai);
                    missing_b.files.remove(&missing_b.argv[ai]);
                    push_p(missing_b, 8.6);
                }

                // Rename file key to a fresh name (tests generalization to unseen filename!)
                let mut renamed = base.clone();
                let new_name = format!("alt_f{}.dat", ai);
                if let Some(d) = renamed.files.remove(a) {
                    renamed.files.insert(new_name.clone(), d);
                    renamed.argv[ai] = new_name;
                    push_p(renamed, 5.5);
                }
            } else if parse_i64_str(a).is_some() {
                for (nv, b) in [("0", 4.5), ("3", 2.0), ("-2", 2.0), ("notint", 3.5)] {
                    let mut m = base.clone();
                    m.argv[ai] = String::from(nv);
                    push_p(m, b);
                }
            } else {
                let mut alt = base.clone();
                alt.argv[ai] = format!("dest_f{}.dat", ai);
                push_p(alt, 4.5);
            }
        }

        // If 2 file args both exist, test mismatched lengths (strict zipping error path!)
        if base.argv.len() >= 3 && base.files.contains_key(&base.argv[1]) && base.files.contains_key(&base.argv[2]) {
            let mut mm = base.clone();
            let b1 = mm.files.get(&base.argv[1]).cloned().unwrap_or_default();
            let c1 = detect_int_codecs(&[b1.as_slice()]).into_iter().next();
            let short_b = if c1.is_some() {
                format_stream_items(&[1], &c1, &b1)
            } else {
                b"ab\n".to_vec()
            };
            mm.files.insert(base.argv[2].clone(), short_b);
            let seen_mm = st.obs.iter().any(|(i, _)| {
                i.argv.len() >= 3
                    && i.files.get(&i.argv[1]).map(|v| v.len()) != i.files.get(&i.argv[2]).map(|v| v.len())
            });
            push_p(mm, if seen_mm { 1.4 } else { 8.8 });
        }
    }

    // 3. Chained multi-executable file probes!
    for fset in shared_files_pool.iter().take(4) {
        if fset.is_empty() { continue; }
        let mut ch = base.clone();
        ch.files = fset.clone();
        if base.argv.len() >= 2 && base.files.contains_key(&base.argv[1]) {
            if let Some(first_k) = fset.keys().next() {
                ch.argv[1] = first_k.clone();
                // Avoid accidental src == dst self-overwrite on 2-arg move/copy commands.
                if base.argv.len() >= 3 && !base.files.contains_key(&base.argv[2]) && ch.argv[2] == ch.argv[1] {
                    ch.argv[2] = String::from("chain_dst.dat");
                }
            }
        }
        push_p(ch, 1.3);
    }

    pool
}

fn select_rival_splitting_or_falsifier_probe(
    st: &ExecState,
    shared_files_pool: &[Files],
    rng: &mut Rng,
) -> Option<(Input, f64)> {
    let pool = generate_probe_candidates(st, shared_files_pool, rng);
    if pool.is_empty() {
        return None;
    }
    let mut best: Option<(Input, f64)> = None;
    let rivals = &st.rivals;

    for (cand_in, novelty_bonus) in pool {
        let mut split_score = 0.0f64;
        if rivals.len() >= 2 {
            let p0 = eval_exec(&rivals[0].0, &cand_in);
            let mut distinct_outs: Vec<Output> = vec![p0.clone()];
            let best_tot = rivals[0].1.total;
            let best_ex = rivals[0].1.exact;
            let leader_exact = best_ex == rivals[0].1.total_obs && best_ex > 0;
            for (r_idx, (rp, rsc)) in rivals.iter().enumerate().skip(1).take(5) {
                // Ignore inconsistent fallbacks when the leader already explains 100% of observations.
                if leader_exact && rsc.exact < best_ex {
                    continue;
                }
                let pr = eval_exec(rp, &cand_in);
                if pr != p0 {
                    // Weight higher when rival score is close to leader!
                    let gap = (rsc.total - best_tot).max(0.0);
                    let w = 1.0 / (1.0 + 0.02 * gap + 0.3 * (r_idx as f64));
                    split_score += 5.0 * w;
                }
                if !distinct_outs.iter().any(|x| x == &pr) {
                    distinct_outs.push(pr);
                }
            }
            split_score += 1.5 * ((distinct_outs.len().saturating_sub(1)) as f64);
        }
        let total_utility = split_score + novelty_bonus;
        if best.as_ref().map(|(_, bs)| total_utility > *bs).unwrap_or(true) {
            best = Some((cand_in, total_utility));
        }
    }
    best
}

fn learn(
    examples: Vec<Input>,
    ask: &mut dyn FnMut(Input) -> Output,
    memory: Vec<u8>,
    seed: u64,
) -> Submission {
    let _ = ask; // Use observe_pair exclusively for live + recorded-replay compatibility.
    let budget = query_budget();
    let mut rng = Rng::new(seed);
    let mut mem = MemoryState::decode(&memory);

    // Group provided input-only examples deterministically by opaque argv[0].
    let mut grouped: BTreeMap<String, Vec<Input>> = BTreeMap::new();
    for ex in &examples {
        if let Some(cmd) = ex.argv.first() {
            grouped.entry(cmd.clone()).or_insert_with(Vec::new).push(ex.clone());
        }
    }

    let mut exec_names: Vec<String> = grouped.keys().cloned().collect();
    if exec_names.is_empty() {
        let progs: BTreeMap<String, ExecProgram> = BTreeMap::new();
        return Submission { source: emit_student_source(&progs), memory: mem.encode() };
    }

    let mut states: BTreeMap<String, ExecState> = BTreeMap::new();
    for name in &exec_names {
        let exs = grouped.remove(name).unwrap_or_default();
        let mut st = ExecState::new(exs);
        build_diverse_starter_queue(&mut st);
        states.insert(name.clone(), st);
    }

    // Handle budget == 0 cleanly with zero calls!
    if budget == 0 {
        let mut progs = BTreeMap::new();
        for name in &exec_names {
            progs.insert(
                name.clone(),
                ExecProgram::Leaf(ActionPlan {
                    exit_code: ExitExpr::Const(0),
                    stdout: ByteExpr::Empty,
                    stderr: ByteExpr::Empty,
                    files: FilePlan::Unchanged,
                }),
            );
        }
        return Submission { source: emit_student_source(&progs), memory: mem.encode() };
    }

    let mut queries_used = 0usize;
    let mut replay_mode = false;
    let mut shared_files_pool: Vec<Files> = Vec::new();
    let mut global_stats = SynthStats::new();

    // Helper closure-style query runner that strictly enforces query_budget() and replay recording.
    let do_query = |req: Input,
                    queries_used: &mut usize,
                    replay_mode: &mut bool,
                    states: &mut BTreeMap<String, ExecState>,
                    exec_names: &mut Vec<String>,
                    shared_files_pool: &mut Vec<Files>| -> Option<(Input, Output)> {
        if *queries_used >= budget || !is_valid_request(&req) {
            return None;
        }
        *queries_used += 1;
        let (actual_in, out) = observe_pair(req.clone());
        if actual_in != req {
            *replay_mode = true;
        }
        if out.exit_code == -1 {
            // Rejected request: consumes 1 query, excluded from observations.
            return None;
        }
        if !out.files.is_empty() && out.files != actual_in.files && shared_files_pool.len() < 12 {
            if !shared_files_pool.iter().any(|f| f == &out.files) {
                shared_files_pool.push(out.files.clone());
            }
        }
        if let Some(cmd) = actual_in.argv.first().cloned() {
            if !states.contains_key(&cmd) {
                states.insert(cmd.clone(), ExecState::new(vec![actual_in.clone()]));
                exec_names.push(cmd.clone());
            }
            if let Some(st) = states.get_mut(&cmd) {
                st.record_obs(actual_in.clone(), out.clone());
            }
        }
        Some((actual_in, out))
    };

    let n_execs = exec_names.len();
    // Phase 1: Interleaved diverse starter screening across ALL executables!
    let starters_per_exec = if budget <= n_execs {
        1
    } else if budget <= n_execs * 4 {
        2
    } else if budget <= n_execs * 10 {
        3
    } else {
        4
    };

    for round in 0..starters_per_exec {
        for ei in 0..exec_names.len() {
            if queries_used >= budget { break; }
            let name = exec_names[ei].clone();
            let req_opt = {
                let st = states.get_mut(&name).unwrap();
                let mut picked = None;
                while st.starter_idx < st.starter_queue.len() {
                    let cand = st.starter_queue[st.starter_idx].clone();
                    st.starter_idx += 1;
                    if !st.has_seen(&cand) {
                        picked = Some(cand);
                        break;
                    }
                }
                // After screening 2 starters, skip extra starters if we already found a clean non-identity starter and budget is tight!
                if round >= 2 && budget < n_execs * 8 {
                    if let Some((ref bi, ref bo)) = best_nontrivial_starter(st) {
                        if bo.exit_code == 0 && !is_identity_obs(bi, bo) {
                            picked = None;
                        }
                    }
                }
                picked
            };
            if let Some(req) = req_opt {
                let _ = do_query(req, &mut queries_used, &mut replay_mode, &mut states, &mut exec_names, &mut shared_files_pool);
            }
        }
    }

    // Phase 2: Bundled unused-channel probe (extra arg + extra file together in ONE query!)
    // Split into individual arg/file probes ONLY if bundled probe changes behavior.
    if queries_used < budget && budget >= n_execs * 3 {
        for ei in 0..exec_names.len() {
            if queries_used >= budget { break; }
            let name = exec_names[ei].clone();
            let bundle_info = {
                let st = states.get_mut(&name).unwrap();
                if st.channel_probed {
                    None
                } else {
                    st.channel_probed = true;
                    best_nontrivial_starter(st).map(|(bi, bo)| {
                        let mut bundled = bi.clone();
                        let extra_arg = String::from("probe_unused_arg");
                        let extra_file = String::from("probe_unused_f.tmp");
                        let extra_data = b"unused_f\n".to_vec();
                        bundled.argv.push(extra_arg.clone());
                        bundled.files.insert(extra_file.clone(), extra_data.clone());
                        (bi, bo, bundled, extra_arg, extra_file, extra_data)
                    })
                }
            };
            if let Some((bi, bo, bundled, extra_arg, extra_file, extra_data)) = bundle_info {
                if let Some((act_in, act_out)) = do_query(bundled.clone(), &mut queries_used, &mut replay_mode, &mut states, &mut exec_names, &mut shared_files_pool) {
                    if act_in == bundled {
                        let mut stripped = act_out.files.clone();
                        let file_intact = stripped.remove(&extra_file).as_ref() == Some(&extra_data);
                        let same_behavior = act_out.exit_code == bo.exit_code
                            && act_out.stdout == bo.stdout
                            && act_out.stderr == bo.stderr
                            && file_intact
                            && stripped == bo.files;
                        if let Some(st) = states.get_mut(&name) {
                            if same_behavior {
                                st.sig.extra_args_unused = Some(true);
                                st.sig.extra_files_unused = Some(true);
                            } else {
                                // Schedule individual split probes ONLY because bundled probe differed!
                                let mut p_arg = bi.clone();
                                p_arg.argv.push(extra_arg);
                                let mut p_file = bi.clone();
                                p_file.files.insert(extra_file, extra_data);
                                st.channel_split_queue.push(p_arg);
                                st.channel_split_queue.push(p_file);
                            }
                        }
                    }
                }
            }
        }
        // Run any scheduled split probes (when budget allows).
        for ei in 0..exec_names.len() {
            if queries_used >= budget { break; }
            let name = exec_names[ei].clone();
            let splits = {
                let st = states.get_mut(&name).unwrap();
                let mut v = Vec::new();
                while let Some(q) = st.channel_split_queue.pop() {
                    v.push(q);
                }
                v
            };
            let base_opt = states.get(&name).and_then(best_nontrivial_starter);
            for sp in splits {
                if queries_used >= budget { break; }
                let is_file_only = sp.files.contains_key("probe_unused_f.tmp");
                if let Some((act_in, act_out)) = do_query(sp.clone(), &mut queries_used, &mut replay_mode, &mut states, &mut exec_names, &mut shared_files_pool) {
                    if act_in == sp {
                        if let Some((_, ref bo)) = base_opt {
                            let st = states.get_mut(&name).unwrap();
                            if is_file_only {
                                let mut stripped = act_out.files.clone();
                                let intact = stripped.remove("probe_unused_f.tmp").as_deref() == Some(b"unused_f\n".as_slice());
                                let unchanged = act_out.exit_code == bo.exit_code && act_out.stdout == bo.stdout && act_out.stderr == bo.stderr && intact && stripped == bo.files;
                                st.sig.extra_files_unused = Some(unchanged);
                            } else {
                                let unchanged = act_out == *bo;
                                st.sig.extra_args_unused = Some(unchanged);
                            }
                        }
                    }
                }
            }
        }
    }

    // Phase 2.5: Transferable-Memory Early Fast-Track Check!
    // If persistent memory already contains an abstraction that solves an executable cleanly on screened starters,
    // skip redundant causal-perturbation queries and jump directly to targeted out-of-distribution falsification!
    if !mem.abstractions.is_empty() && !replay_mode && queries_used < budget && budget >= n_execs * 4 {
        for ei in 0..exec_names.len() {
            let name = exec_names[ei].clone();
            let st = states.get_mut(&name).unwrap();
            if st.obs.len() >= 3 && st.obs.iter().all(|(_, o)| o.exit_code == 0) {
                let hits_before = global_stats.abstraction_hits;
                let feat = extract_guide_features(&st.obs, &st.sig);
                let gprobs = mem.guide.predict(&feat);
                let rivals = synth_exec_tree(&st.obs, &st.sig, &gprobs, &mem, 1, true, &mut rng, &mut global_stats);
                let exact_hit = rivals.first().map(|(_, s)| s.exact == st.obs.len() && s.total <= 220.0).unwrap_or(false);
                if global_stats.abstraction_hits > hits_before && exact_hit {
                    st.rivals = rivals;
                    st.last_synth_obs = st.obs.len();
                    st.mem_fast_track = true;
                    st.causal_stage = 5;
                }
            }
        }
    }

    // Phase 3: Causal Single-Site Perturbation Probes (early, late, length, nonlinearity)
    // Interleaved across executables, never wasting perturbations on an identity input if non-identity exists!
    let max_causal_rounds = if budget <= n_execs * 5 { 2 } else { 4 };
    for _ in 0..max_causal_rounds {
        for ei in 0..exec_names.len() {
            if queries_used >= budget { break; }
            let name = exec_names[ei].clone();
            let (stage_before, probe_opt) = {
                let st = states.get_mut(&name).unwrap();
                if st.causal_stage >= 5 {
                    (5, None)
                } else {
                    // Do not mutate an identity input if all observed inputs are identity and unscreened starters remain!
                    let sb = st.causal_stage;
                    let p = next_causal_probe(st);
                    let sa = if sb == 0 && st.causal_stage == 0 { 0 } else { st.causal_stage.saturating_sub(1) };
                    (sa, p)
                }
            };
            if let Some(req) = probe_opt {
                if let Some((act_in, act_out)) = do_query(req.clone(), &mut queries_used, &mut replay_mode, &mut states, &mut exec_names, &mut shared_files_pool) {
                    if act_in == req {
                        if let Some(st) = states.get_mut(&name) {
                            if stage_before == 0 {
                                // We just queried the expanded non-trivial base; bind it cleanly!
                                let (fopt, iraw, oraw) = detect_active_stream_for_causal(&act_in, &act_out);
                                let codec = infer_clean_int_codec(st, &fopt);
                                let in_items = parse_stream_items(&iraw, &codec);
                                let out_items = parse_stream_items(&oraw, &codec);
                                st.causal_base = Some((act_in, act_out, fopt, codec, in_items, out_items));
                                st.causal_stage = 1;
                            } else {
                                update_causal_sig_from_probe(st, stage_before, &act_in, &act_out);
                            }
                        }
                    }
                }
            }
        }
    }

    // Phase 4: Iterative Hypothesis-Driven Falsification and Rival-Splitting Loop
    // Dynamically routes remaining budget to the executable with highest error or rival split.
    let mut idle_iters = 0usize;
    while queries_used < budget && idle_iters < exec_names.len() * 2 + 2 {
        // Refresh fast synthesis on executables with new observations (throttled for speed at high budgets).
        let synth_stride = if budget >= 128 { 6 } else if budget >= 48 { 3 } else { 1 };
        for ei in 0..exec_names.len() {
            let name = exec_names[ei].clone();
            let need_refresh = {
                let st = states.get(&name).unwrap();
                !st.obs.is_empty() && (st.rivals.is_empty() || st.obs.len() >= st.last_synth_obs + synth_stride)
            };
            if need_refresh {
                let st = states.get_mut(&name).unwrap();
                let feat = extract_guide_features(&st.obs, &st.sig);
                let gprobs = mem.guide.predict(&feat);
                st.rivals = synth_exec_tree(&st.obs, &st.sig, &gprobs, &mem, 2, true, &mut rng, &mut global_stats);
                st.last_synth_obs = st.obs.len();
                if st.mem_fast_track && st.rivals.first().map(|(_, s)| s.exact < s.total_obs).unwrap_or(true) {
                    st.mem_fast_track = false;
                }
            }
        }

        // Select executable + probe with highest active-learning priority.
        let mut best_choice: Option<(String, Input, f64)> = None;
        for ei in 0..exec_names.len() {
            let name = exec_names[ei].clone();
            let st = states.get(&name).unwrap();
            let unresolved_err = st.rivals.first().map(|(_, s)| s.exact < s.total_obs).unwrap_or(true);
            let min_fals = if st.mem_fast_track { 3 } else { 6 };
            let exec_priority = if unresolved_err {
                10.0
            } else if st.falsifiers_tried < min_fals {
                3.0
            } else {
                0.5
            };
            if let Some((probe_in, u_score)) = select_rival_splitting_or_falsifier_probe(st, &shared_files_pool, &mut rng) {
                let score = exec_priority + u_score;
                if best_choice.as_ref().map(|(_, _, bs)| score > *bs).unwrap_or(true) {
                    best_choice = Some((name, probe_in, score));
                }
            }
        }

        if let Some((chosen_name, probe_in, score)) = best_choice {
            // Stop early once all executables have exact fit, zero rival splits, and key falsifiers checked (unless replaying).
            let all_exact = states.values().all(|st| {
                let min_fals = if st.mem_fast_track { 3 } else { 6 };
                let min_obs = if st.mem_fast_track { 6 } else { 4 };
                st.rivals.first().map(|(_, s)| s.exact == s.total_obs).unwrap_or(false)
                    && st.falsifiers_tried >= min_fals
                    && st.obs.len() >= min_obs
            });
            if all_exact && score < 2.5 && !replay_mode {
                break;
            }
            if let Some(st) = states.get_mut(&chosen_name) {
                st.falsifiers_tried += 1;
            }
            let res = do_query(probe_in, &mut queries_used, &mut replay_mode, &mut states, &mut exec_names, &mut shared_files_pool);
            if res.is_some() {
                idle_iters = 0;
            } else {
                idle_iters += 1;
            }
        } else if replay_mode {
            // In replay mode, consume remaining recorded observations cleanly!
            let fallback = examples.first().cloned().unwrap_or_default();
            if do_query(fallback, &mut queries_used, &mut replay_mode, &mut states, &mut exec_names, &mut shared_files_pool).is_none() {
                break;
            }
        } else {
            break;
        }
    }

    // Final Deep Synthesis Pass for Every Executable + Transferable Memory Update
    let mut final_programs: BTreeMap<String, ExecProgram> = BTreeMap::new();
    for name in &exec_names {
        let st = states.get(name).unwrap();
        let best_prog = if st.obs.is_empty() {
            ExecProgram::Leaf(ActionPlan {
                exit_code: ExitExpr::Const(0),
                stdout: ByteExpr::Empty,
                stderr: ByteExpr::Empty,
                files: FilePlan::Unchanged,
            })
        } else {
            let feat = extract_guide_features(&st.obs, &st.sig);
            let gprobs = mem.guide.predict(&feat);
            let ranked = synth_exec_tree(&st.obs, &st.sig, &gprobs, &mem, 3, false, &mut rng, &mut global_stats);
            let (prog, sc) = ranked.into_iter().next().unwrap_or_else(|| {
                let p = ExecProgram::Leaf(ActionPlan {
                    exit_code: ExitExpr::Const(0),
                    stdout: ByteExpr::Empty,
                    stderr: ByteExpr::Empty,
                    files: FilePlan::Unchanged,
                });
                let s = score_exec(&p, &st.obs);
                (p, s)
            });

            // Update transferable neural guide + multi-hole abstraction library on strong verified fits!
            if sc.exact == sc.total_obs && sc.total_obs >= 2 {
                let mut mask = 0u32;
                let mut abs_list = Vec::new();
                extract_program_channels_and_abstractions(&prog, &mut mask, &mut abs_list);
                for a in abs_list {
                    mem.add_abstraction(a);
                }
                mem.record_guide_sample(feat, mask);
            }
            prog
        };
        final_programs.insert(name.clone(), best_prog);
    }

    let source = emit_student_source(&final_programs);
    let encoded_mem = mem.encode();
    Submission { source, memory: encoded_mem }
}
