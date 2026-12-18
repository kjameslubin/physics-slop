// Shared by the referee and standalone rustc submissions. No dependencies.
use std::collections::BTreeMap;
pub type Files = BTreeMap<String, Vec<u8>>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Input {
    pub argv: Vec<String>,
    pub stdin: Vec<u8>,
    pub files: Files,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Output {
    pub exit_code: i32,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub files: Files,
}
pub struct Submission {
    pub source: String,
    pub memory: Vec<u8>,
}

// ASCII frames. "-" is an empty byte string. File keys are UTF-8.
pub fn hex(data: &[u8]) -> String {
    if data.is_empty() {
        return "-".into();
    }
    let mut s = String::with_capacity(2 * data.len());
    for &b in data {
        const H: &[u8] = b"0123456789abcdef";
        s.push(H[(b >> 4) as usize] as char);
        s.push(H[(b & 15) as usize] as char);
    }
    s
}
pub fn bytes(s: &str) -> Option<Vec<u8>> {
    if s == "-" {
        return Some(vec![]);
    }
    if s.is_empty() || !s.is_ascii() || !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}
fn pack(f: &Files) -> String {
    let mut s = String::new();
    for (k, v) in f {
        s.push_str(&format!(" {} {}", hex(k.as_bytes()), hex(v)))
    }
    s
}
fn unpack(mut words: std::str::SplitWhitespace<'_>) -> Option<Files> {
    let mut f = Files::new();
    while let Some(k) = words.next() {
        let k = String::from_utf8(bytes(k)?).ok()?;
        if f.insert(k, bytes(words.next()?)?).is_some() {
            return None;
        }
    }
    Some(f)
}
impl Input {
    pub fn frame(&self) -> String {
        let mut frame = if self.argv.is_empty() {
            "input".to_string()
        } else {
            let mut f = format!("exec {}", self.argv.len());
            for word in &self.argv {
                f.push(' ');
                f.push_str(&hex(word.as_bytes()));
            }
            f
        };
        frame.push_str(&format!(" {}{}", hex(&self.stdin), pack(&self.files)));
        frame
    }
    pub fn parse(s: &str) -> Option<Self> {
        let mut w = s.split_whitespace();
        let mut argv = Vec::new();
        match w.next()? {
            "input" => {}
            "exec" => {
                let count = w.next()?.parse::<usize>().ok()?;
                if !(1..=256).contains(&count) {
                    return None;
                }
                for _ in 0..count {
                    argv.push(String::from_utf8(bytes(w.next()?)?).ok()?);
                }
            }
            _ => return None,
        }
        Some(Self {
            argv,
            stdin: bytes(w.next()?)?,
            files: unpack(w)?,
        })
    }
}
impl Output {
    pub fn frame(&self) -> String {
        format!(
            "output {} {} {}{}",
            self.exit_code,
            hex(&self.stdout),
            hex(&self.stderr),
            pack(&self.files)
        )
    }
    pub fn parse(s: &str) -> Option<Self> {
        let mut w = s.strip_prefix("output ")?.split_whitespace();
        Some(Self {
            exit_code: w.next()?.parse().ok()?,
            stdout: bytes(w.next()?)?,
            stderr: bytes(w.next()?)?,
            files: unpack(w)?,
        })
    }
}

// Old submissions can still construct Input with exactly two fields.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FixedInput {
    pub stdin: Vec<u8>,
    pub files: Files,
}
impl FixedInput {
    pub fn frame(&self) -> String {
        format!("input {}{}", hex(&self.stdin), pack(&self.files))
    }
    pub fn parse(s: &str) -> Option<Self> {
        let i = Input::parse(s)?;
        i.argv.is_empty().then_some(Self {
            stdin: i.stdin,
            files: i.files,
        })
    }
}
