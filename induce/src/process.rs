use crate::{api::*, isolation::command};
use anyhow::{bail, ensure, Context, Result};
use proc_macro2::{TokenStream, TokenTree};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    os::unix::process::CommandExt,
    process::{ChildStdin, ChildStdout, Command, Stdio},
    sync::mpsc,
    thread,
    time::Duration,
};
use tempfile::TempDir;

const MAX_FRAME: u64 = 16 * 1024 * 1024;
pub const MAX_STDERR: usize = 1_048_576;
const API: &str = include_str!("api.rs");
const GUEST: &str = include_str!("guest.rs");

// This catches mistakes in reviewed submissions. It is not a native code sandbox.
fn check(tokens: TokenStream) -> Result<()> {
    for t in tokens {
        match t {
            TokenTree::Group(g) => check(g.stream())?,
            TokenTree::Ident(i) => {
                let word = i.to_string();
                let word = word.trim_start_matches("r#");
                if matches!(
                    word,
                    "extern"
                        | "unsafe"
                        | "std"
                        | "core"
                        | "alloc"
                        | "HashMap"
                        | "mod"
                        | "super"
                        | "crate"
                        | "include"
                        | "include_str"
                        | "include_bytes"
                        | "env"
                        | "option_env"
                        | "macro_rules"
                        | "println"
                        | "eprintln"
                        | "print"
                        | "eprint"
                        | "dbg"
                        | "asm"
                        | "global_asm"
                        | "api"
                ) {
                    bail!("unsupported identifier {word:?} in submission (use the pure Rust interface)");
                }
            }
            TokenTree::Punct(p) if p.as_char() == '#' => {
                bail!("attributes are disabled in submissions")
            }
            _ => {}
        }
    }
    Ok(())
}
pub fn wrap(src: &str, learning: bool, multi: bool) -> Result<String> {
    ensure!(src.len() <= 2 * 1024 * 1024, "source exceeds 2 MiB");
    check(
        src.parse()
            .map_err(|_| anyhow::anyhow!("submission is not valid Rust tokens"))?,
    )?;
    let input = if multi { "Input" } else { "FixedInput" };
    let bridge = if learning {
        "use crate::{query_budget, observe_pair};
         pub fn entry(x:Vec<Input>,a:&mut dyn FnMut(Input)->Output,m:Vec<u8>,s:u64)->Submission { learn(x,a,m,s) }"
    } else {
        "pub fn entry(i:Input)->Output { run(i) }"
    };
    Ok(format!("#![forbid(unsafe_code)]\n#![allow(dead_code,unused_imports)]\nmod api {{\n{API}\n}}\nuse api::{input} as GuestInput;\nmod submission {{\nuse crate::api::{{{input} as Input,Output,Files,Submission}};\npub use std::collections::{{BTreeMap, BTreeSet, VecDeque, BinaryHeap}};\n{src}\n{bridge}\n}}\n{GUEST}"))
}

#[test]
fn collection_imports_do_not_open_module_paths_or_hash_maps() {
    for learning in [true, false] {
        for name in ["std", "core", "alloc", "HashMap", "r#HashMap"] {
            let err = wrap(
                &format!("fn example() {{ let _ = {name}::new(); }}"),
                learning,
                true,
            )
            .unwrap_err();
            assert!(err.to_string().contains("unsupported identifier"), "{err}");
        }
    }
}

pub struct Program {
    dir: TempDir,
    isolated: bool,
}
impl Program {
    pub fn compile(source: &str, learning: bool, isolated: bool, multi: bool) -> Result<Self> {
        let dir = tempfile::tempdir()?;
        fs::write(dir.path().join("job.rs"), wrap(source, learning, multi)?)?;
        let mut compiler = Command::new("rustc");
        compiler.current_dir(dir.path()).args([
            "--edition=2021",
            "--crate-name",
            "job",
            "-C",
            "opt-level=2",
            "-C",
            "debuginfo=0",
            "-C",
            "codegen-units=1",
            "job.rs",
            "-o",
            "job",
        ]);
        if learning {
            compiler.args(["--cfg", "learning"]);
        }
        let r = compiler.output().context("could not start rustc")?;
        ensure!(
            r.status.success(),
            "{} failed to compile\n{}",
            if learning { "learner" } else { "student" },
            String::from_utf8_lossy(&r.stderr[..r.stderr.len().min(4500)])
        );
        Ok(Self { dir, isolated })
    }
    pub fn learn(
        &self,
        examples: &[Input],
        seed: u64,
        memory: &[u8],
        budget: usize,
        seconds: u32,
        mut ask: impl FnMut(Input, bool) -> Result<(Input, Output)>,
    ) -> Result<Submission> {
        let scratch = tempfile::tempdir()?;
        let mut cmd = command(
            &self.dir.path().join("job"),
            scratch.path(),
            self.isolated,
            false,
        )?;
        cmd.stderr(Stdio::null());
        exchange(&mut cmd, seconds.into(), |mut tx, mut rx| {
            writeln!(
                tx,
                "start {} {} {} {}",
                seed,
                hex(memory),
                examples.len(),
                budget
            )?;
            for e in examples {
                writeln!(tx, "{}", e.frame())?
            }
            loop {
                let mut line = String::new();
                let n = rx.by_ref().take(MAX_FRAME).read_line(&mut line)?;
                ensure!(
                    n > 0 && line.ends_with('\n'),
                    "learner stopped or sent an overlong frame"
                );
                if let Some(s) = line.strip_prefix("submit ") {
                    let (code, m) = s.trim_end().split_once(' ').context("bad submission")?;
                    let source = String::from_utf8(bytes(code).context("bad source")?)?;
                    let memory = bytes(m).context("bad memory")?;
                    ensure!(
                        source.len() <= 2 * 1024 * 1024 && memory.len() <= 1024 * 1024,
                        "oversize submission"
                    );
                    drop(tx);
                    ensure!(rx.fill_buf()?.is_empty(), "trailing learner frames");
                    return Ok(Submission { source, memory });
                }
                let pair = line.strip_prefix("pair ");
                let proposal = Input::parse(pair.unwrap_or(&line)).context("invalid request")?;
                let (actual, result) = ask(proposal, pair.is_some())?;
                if pair.is_some() {
                    writeln!(tx, "{}", actual.frame())?;
                }
                writeln!(tx, "{}", result.frame())?;
            }
        })
    }
    pub fn run(&self, input: &Input) -> Result<Output> {
        let scratch = tempfile::tempdir()?;
        let mut cmd = command(
            &self.dir.path().join("job"),
            scratch.path(),
            self.isolated,
            false,
        )?;
        cmd.stderr(Stdio::null());
        exchange(&mut cmd, 4, |mut tx, rx| {
            writeln!(tx, "{}", input.frame())?;
            drop(tx);
            let mut s = String::new();
            rx.take(MAX_FRAME).read_to_string(&mut s)?;
            ensure!(
                s.len() < MAX_FRAME as usize && s.lines().count() == 1,
                "invalid student frame count"
            );
            Output::parse(&s).context("invalid student output")
        })
    }
}

pub fn oracle(cmd: &mut Command, stdin: &[u8]) -> Result<(i32, Vec<u8>, Vec<u8>)> {
    let err = tempfile::tempfile()?;
    cmd.stderr(err.try_clone()?);
    let (code, out) = with_child(cmd, 4, |mut tx, rx| {
        let mut v = vec![];
        thread::scope(|scope| -> Result<()> {
            let writer = scope.spawn(move || tx.write_all(stdin));
            rx.take(1_048_577).read_to_end(&mut v)?;
            if let Err(e) = writer.join().unwrap() {
                if e.kind() != std::io::ErrorKind::BrokenPipe {
                    return Err(e.into());
                }
            }
            Ok(())
        })?;
        ensure!(v.len() <= 1_048_576, "teacher output exceeds 1 MiB");
        Ok(v)
    })?;
    use std::io::Seek;
    let mut err = err;
    err.rewind()?;
    let mut stderr = vec![];
    err.take(MAX_STDERR as u64 + 1).read_to_end(&mut stderr)?;
    ensure!(stderr.len() <= MAX_STDERR, "teacher stderr exceeds 1 MiB");
    Ok((code, out, stderr))
}
fn exchange<T>(
    cmd: &mut Command,
    secs: u64,
    f: impl FnOnce(ChildStdin, BufReader<ChildStdout>) -> Result<T>,
) -> Result<T> {
    let (code, val) = with_child(cmd, secs, f)?;
    ensure!(code == 0, "worker exited with status {code}");
    Ok(val)
}
fn with_child<T>(
    cmd: &mut Command,
    secs: u64,
    f: impl FnOnce(ChildStdin, BufReader<ChildStdout>) -> Result<T>,
) -> Result<(i32, T)> {
    cmd.process_group(0)
        .env_clear()
        .env("LC_ALL", "C")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    // Limit file growth even when the teacher is experimenting with new files.
    unsafe {
        cmd.pre_exec(|| {
            let lim = libc::rlimit {
                rlim_cur: 8 * 1024 * 1024,
                rlim_max: 8 * 1024 * 1024,
            };
            if libc::setrlimit(libc::RLIMIT_FSIZE, &lim) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = cmd.spawn().context("starting worker")?;
    let pid = child.id() as i32;
    let (tx, rx) = mpsc::channel();
    let timer = thread::spawn(move || {
        if let Err(mpsc::RecvTimeoutError::Timeout) = rx.recv_timeout(Duration::from_secs(secs)) {
            unsafe {
                libc::kill(-pid, libc::SIGKILL);
            }
            return true;
        }
        false
    });
    let result = f(
        child.stdin.take().unwrap(),
        BufReader::new(child.stdout.take().unwrap()),
    );
    if result.is_err() {
        let _ = child.kill();
    }
    let status = child.wait();
    let _ = tx.send(());
    ensure!(!timer.join().unwrap(), "worker exceeded {secs}s");
    let value = result?;
    Ok((
        status?.code().context("worker terminated by signal")?,
        value,
    ))
}
