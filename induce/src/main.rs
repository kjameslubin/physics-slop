#[allow(dead_code)]
mod api;
mod color;
mod cross;
mod view;
use color::{bad, bold, cyan, good, warn};
mod files;
mod grade;
mod isolation;
mod legacy;
mod observations;
mod process;
mod store;
mod world;

use anyhow::{bail, ensure, Context, Result};
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};
use std::{env, fs, process::Command, time::Instant};
use store::Run;
use world::{Spec, World};

const HELP: &str = "induce   ·   Learn a command from its behavior

  ./induce check          verify macOS isolation without running a learner
  ./induce learn [options] LEARNER WORLD [COMMAND [ARG ...]]
  ./induce learn --observations RUN LEARNER
  ./induce cross RUN_A RUN_B   check both learners, swap observations, then test
  ~/.local/bin/agent-budget heavy ./induce learn --fresh branchloom worlds/loops loops c
  ./induce compare RUN 'cat note.txt' [--stdin TEXT]
  ./induce test RUN
  ./induce predict RUN '8 4 2' [--starter N | --probe N] [--details]
  ./induce compare RUN '8 4 2' [--starter N | --probe N] [--details]
  ./induce inspect [RUN] [PROBE] [--details]
  ./induce export RUN
  ./induce history

Options before LEARNER
  --budget N          maximum requests including rejections, default 64. Use 0 for starters only
  --seconds N         learner time limit including requests, default 90
  --fresh | --from N  start empty or inherit one run of this learner revision
  --observations N    use run N's saved inputs and replies with empty memory
  --seed N            repeat a search with the same seed, default 1
  --trace             show every request
  --isolated          require the macOS runtime sandbox (default)

Omit COMMAND to learn all executables in WORLD/bin, using argv in each starter.
Execution stops if isolation is unavailable. Compilation is trusted.
For reviewed local code only, --no-isolation after the verb opts out for that call.
An isolated training run always requires isolation on replay.
predict runs the student alone. compare also calls the original command.
Older commands remain available, including learn curious sqlite, try and list.
Use --color=always or --color=never before the command to override color.";

struct Options {
    trace: bool,
    fresh: bool,
    from: Option<i64>,
    seed: Option<i64>,
    budget: Option<usize>,
    seconds: Option<u32>,
}

enum Training {
    Live(Spec),
    Saved(i64),
}

enum Practice {
    Live(World),
    Saved(observations::Recording),
}

fn options(args: &[String], isolated: bool) -> Result<(&str, Training, Options)> {
    let mut opts = Options {
        trace: false,
        fresh: false,
        from: None,
        seed: None,
        budget: None,
        seconds: None,
    };
    let mut saved = None;
    let mut it = args.iter().map(String::as_str);
    let mut pos = vec![];
    while let Some(arg) = it.next() {
        match arg {
            "--fresh" => opts.fresh = true,
            "--trace" => opts.trace = true,
            "--isolated" => ensure!(isolated, "conflicting isolation options"),
            "--seed" => opts.seed = Some(it.next().context("missing seed")?.parse()?),
            "--budget" => opts.budget = Some(it.next().context("missing budget")?.parse()?),
            "--observations" => {
                ensure!(saved.is_none(), "choose one observation run");
                saved = Some(it.next().context("missing observation run")?.parse()?);
            }
            "--seconds" => {
                let seconds = it
                    .next()
                    .context("missing seconds")?
                    .parse()
                    .context("--seconds requires a positive whole number")?;
                ensure!(seconds > 0, "--seconds must be positive");
                opts.seconds = Some(seconds);
            }
            "--from" => opts.from = Some(it.next().context("missing parent run")?.parse()?),
            flag if flag.starts_with('-') => bail!("unknown option {flag}"),
            other => {
                pos.push(other);
                if pos.len() == 3 {
                    break;
                }
            }
        }
    }
    if let Some(id) = saved {
        ensure!(
            pos.len() == 1 && opts.from.is_none() && opts.seed.is_none() && opts.budget.is_none(),
            "use learn --observations RUN LEARNER without a world, --from, --seed or --budget"
        );
        opts.fresh = true;
        return Ok((pos[0], Training::Saved(id), opts));
    }
    ensure!(
        opts.budget.is_none_or(|n| n <= i64::MAX as usize),
        "budget is too large"
    );
    // A zero-query control must not silently inherit prior training.
    if opts.budget == Some(0) && opts.from.is_none() {
        opts.fresh = true;
    }
    ensure!(opts.seed.is_none_or(|n| n >= 0), "use a nonnegative seed");
    ensure!(
        !opts.fresh || opts.from.is_none(),
        "choose --fresh or --from"
    );
    let (name, spec) = match pos.as_slice() {
        [name, alias] if matches!(*alias, "sqlite" | "upper") || alias.starts_with("sqlite/") => {
            (*name, legacy::spec(alias)?)
        }
        [name, folder] => (*name, Spec::new(folder, &[])?),
        [name, folder, command] => {
            let mut argv = vec![command.to_string()];
            argv.extend(it.map(String::from));
            (*name, Spec::new(folder, &argv)?)
        }
        _ => bail!("{HELP}"),
    };
    Ok((name, Training::Live(spec), opts))
}

fn digest(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn referee_hash() -> Result<String> {
    Ok(digest(&fs::read(env::current_exe()?)?))
}
fn compiler() -> Result<String> {
    let p = Command::new("rustc").arg("-V").output()?;
    ensure!(p.status.success(), "rustc unavailable");
    Ok(String::from_utf8(p.stdout)?.trim().to_owned())
}
fn learn(
    db: &mut Connection,
    args: &[String],
    isolated: bool,
    cross_revision: Option<&str>,
) -> Result<i64> {
    let (name, training, opts) = options(args, isolated)?;
    ensure!(
        name.starts_with(|c: char| c.is_ascii_alphabetic())
            && name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-'),
        "expected a learner name, e.g. curious"
    );
    let Options {
        trace,
        fresh,
        from,
        seed,
        budget,
        seconds,
    } = opts;
    if isolated {
        isolation::verify()?;
    }
    let code = fs::read_to_string(format!("learners/{name}.rs"))
        .context("cannot read learner in learners/")?;
    let revision = digest(code.as_bytes());
    if let Some(expected) = cross_revision {
        ensure!(
            revision == expected,
            "{name} changed since the selected run"
        );
    }
    let mut compiled = code.clone();
    let practice = match training {
        Training::Live(mut spec) => {
            spec.isolated = isolated;
            Practice::Live(World::open(spec)?)
        }
        Training::Saved(id) => {
            let adapter = observations::adapt(name, &revision, &mut compiled)?;
            Practice::Saved(observations::Recording::load(
                db, id, isolated, &revision, adapter,
            )?)
        }
    };
    let (spec, starters, seed, budget, seconds) = match &practice {
        Practice::Live(w) => (
            &w.spec,
            w.examples()?,
            seed.unwrap_or(1),
            budget.unwrap_or(64),
            seconds.unwrap_or(90),
        ),
        Practice::Saved(r) => (
            &r.spec,
            r.starters(db)?,
            r.seed,
            r.budget,
            seconds.unwrap_or(r.seconds),
        ),
    };
    let label = spec.label();
    let target = label.as_str();
    let multi = spec.multi();
    let (parent, memory) = store::previous(db, name, &revision, fresh, from, isolated)?;
    let referee = referee_hash()?;
    let compiler = compiler()?;
    let (teacher, starters_hash, exam, snapshot) = match &practice {
        Practice::Live(w) => (
            w.teacher_hash.clone(),
            digest(w.starters.as_bytes()),
            digest(w.exam.as_bytes()),
            files::hash(&w.initial),
        ),
        Practice::Saved(r) => db.query_row(
            "SELECT teacher,starters,exam,snapshot FROM runs JOIN commands ON run=id WHERE id=?",
            [r.id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )?,
    };
    let tx = db.transaction()?;
    tx.execute("INSERT INTO runs(learner,target,revision,code,referee,compiler,teacher,starters,exam,seed,parent) VALUES(?,?,?,?,?,?,?,?,?,?,?)",
        params![name,target,revision,code,referee,compiler,teacher,starters_hash,exam,seed,parent])?;
    let id = tx.last_insert_rowid();
    tx.execute(
        "INSERT INTO commands(run,spec,identity,snapshot,budget,isolated,seconds) VALUES(?,?,?,?,?,?,?)",
        params![
            id,
            serde_json::to_string(spec)?,
            spec.identity(&teacher),
            snapshot,
            budget,
            isolated,
            seconds
        ],
    )?;
    if let Practice::Saved(r) = &practice {
        tx.execute(
            "INSERT INTO observations(run,source,adapter_line,control) VALUES(?,?,?,?)",
            params![id, r.id, r.adapter, r.control],
        )?;
    }
    for (n, i) in starters.iter().enumerate() {
        tx.execute(
            "INSERT INTO examples(run,n,request) VALUES(?,?,?)",
            params![id, n + 1, i.frame()],
        )?;
    }
    tx.commit()?;
    let compact = cross_revision.is_some();
    let sender = if compact {
        let Practice::Saved(r) = &practice else {
            bail!("cross requires saved observations")
        };
        let adapter = r
            .adapter
            .map(|n| format!("  ·  pair adapter line {n}"))
            .unwrap_or_default();
        let stage = if r.control { "Control" } else { "Swap" };
        println!(
            "  {}   {stage:<7}  {name:<15}  reading run {}{adapter}",
            cyan(format!("Run {id}")),
            r.id
        );
        String::new()
    } else {
        view::title(id, name, target);
        view::mode(isolated);
        let sender = match &practice {
            Practice::Live(_) if budget == 0 => {
                println!(
                    "  {}   {} starters  ·  no queries  ·  {seconds}s limit",
                    cyan("Budget 0"),
                    starters.len()
                );
                name.to_string()
            }
            Practice::Live(_) => {
                println!("  {name} is building a program to imitate {target}.");
                println!("  Limits   up to {budget} requests  ·  {seconds}s of learning time.");
                println!(
                    "  The replies below come from {target}. The runner marks rejected requests."
                );
                name.to_string()
            }
            Practice::Saved(r) => {
                println!(
                    "  {}   {} observations  ·  empty memory  ·  {seconds}s limit",
                    cyan(format!("Run {}", r.id)),
                    r.count
                );
                println!("  Saved inputs and replies only. No live calls.");
                if let Some(line) = r.adapter {
                    println!("  Pair adapter   line {line}   ask → observe_pair");
                }
                if r.control {
                    println!(
                        "  Control   checking program and memory against run {}.",
                        r.id
                    );
                }
                format!("Run {}", r.id)
            }
        };
        if let Some(p) = parent {
            println!("  Starting memory   {} B from run {p}", memory.len())
        }
        if budget > 0 {
            println!(
                "\n  {}",
                bold(if trace {
                    "All practice requests"
                } else {
                    "First three requests   ·   use --trace to see every request"
                })
            );
        }
        sender
    };
    let start = Instant::now();
    let mut compile_time = std::time::Duration::ZERO;
    let mut learner_ms = None;
    let attempt = (|| -> Result<usize> {
        let mut compile = |source: &str, learning| {
            let before = Instant::now();
            let result = process::Program::compile(source, learning, isolated, multi);
            compile_time += before.elapsed();
            result
        };
        let learner = compile(&compiled, true)?;
        let mut n = 0usize;
        // Time the interaction, including teacher calls, separately from both builds.
        let runtime_start = Instant::now();
        let student = learner.learn(
            &starters,
            seed as u64,
            &memory,
            budget,
            seconds,
            |proposal, paired| {
                ensure!(
                    n < budget,
                    "learner requested probe {}. Limit is {budget}.",
                    n + 1
                );
                n += 1;
                let (i, o) = match &practice {
                    Practice::Live(w) => {
                        let o = w
                            .practice(&proposal)
                            .with_context(|| format!("probe {n}"))?;
                        (proposal, o)
                    }
                    Practice::Saved(r) => r.next(db, n, proposal, paired)?,
                };
                store::record(db, id, n, &i, &o)?;
                if !compact && (trace || n <= 3) {
                    view::show_request(n, &sender, target, &i, &o);
                }
                Ok((i, o))
            },
        );
        learner_ms = Some(runtime_start.elapsed().as_millis() as i64);
        let student = student?;
        match &practice {
            Practice::Live(w) => ensure!(
                w.teacher_hash == World::open(w.spec.clone())?.teacher_hash,
                "teacher changed during training"
            ),
            Practice::Saved(r) => {
                r.check(db, n, &student)?;
                if r.control {
                    println!(
                        "           {}",
                        good("Control passed. Program and memory are byte-identical.")
                    );
                }
            }
        }
        let hash = digest(student.source.as_bytes());
        db.execute(
            "UPDATE runs SET student=?,student_sha=?,memory=? WHERE id=?",
            params![student.source, hash, student.memory, id],
        )?;
        compile(&student.source, false)?;
        Ok(n)
    })();
    let status = if attempt.is_ok() { "ready" } else { "failed" };
    db.execute(
        "UPDATE runs SET status=?,elapsed_ms=?,learner_ms=?,compile_ms=? WHERE id=?",
        params![
            status,
            start.elapsed().as_millis() as i64,
            learner_ms,
            compile_time.as_millis() as i64,
            id
        ],
    )?;
    let n = attempt?;
    if !compact {
        let counts = store::count(db, id)?;
        println!(
            "\n  {}   {n} requests, {} nonzero exit codes.",
            bold(format!("Run {id} saved.")),
            counts.nonzero
        );
        view::rejections(id, &counts);
        println!(
            "\n  {}  Check it on new inputs\n  {}\n",
            warn("Untested."),
            cyan(if spec.alias.is_some() {
                format!("~/.local/bin/agent-budget heavy ./induce test {id} {target}")
            } else {
                format!("~/.local/bin/agent-budget heavy ./induce test {id}")
            })
        );
    }
    Ok(id)
}
fn play(db: &Connection, r: &Run, args: &[String], details: bool, predict: bool) -> Result<()> {
    let (mut n, mut probe) = (1usize, predict && r.spec.is_none());
    let mut stdin = None;
    let mut words = vec![args[0].clone()];
    let mut rest = args[1..].iter();
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--starter" | "--example" | "--probe" => {
                probe = word == "--probe";
                ensure!(
                    probe || !predict || r.spec.is_some(),
                    "this older run saved probes only. Use --probe N"
                );
                n = rest.next().context("expected a number")?.parse()?;
            }
            "--stdin" if r.multi() => {
                stdin = Some(rest.next().context("expected text after --stdin")?)
            }
            _ if r.multi() => words.push(word.clone()),
            _ => bail!("unexpected argument {word:?}"),
        }
    }
    let mut i = if probe {
        store::probe(db, r.id, n)?.0
    } else {
        store::example(db, r, n)?
    };
    if let Some(spec) = r.spec.as_ref().filter(|s| s.multi()) {
        i.argv = if words.len() > 1 {
            words
        } else if args[0].starts_with('[') {
            serde_json::from_str(&args[0]).context("expected a JSON argument list")?
        } else {
            args[0].split_whitespace().map(String::from).collect()
        };
        spec.validate(&i.argv)?;
        i.stdin = stdin.map(|s| s.as_bytes().to_vec()).unwrap_or_default();
    } else {
        let newline = if probe {
            i.stdin.ends_with(b"\n")
        } else {
            match &r.spec {
                Some(spec) => spec.newline(),
                None => legacy::spec(&r.target)?.newline(),
            }
        };
        i.stdin = args[0].as_bytes().to_vec();
        if newline && !i.stdin.ends_with(b"\n") {
            i.stdin.push(10);
        }
    }
    view::title(r.id, &r.name, &r.target);
    if !r.runtime_isolated {
        view::mode(false);
    }
    println!(
        "  Using the starting files from {} #{n}",
        if probe { "practice" } else { "starter" }
    );
    let s = r.compile_student()?.run(&i)?;
    if predict {
        view::prediction(&i, &s, details);
    } else {
        let o = r.world(false)?.ask(&i)?;
        view::compare(r, &i, &o, Some(&s), details);
    }
    println!();
    Ok(())
}
fn cli() -> Result<()> {
    let mut args: Vec<String> = env::args().skip(1).collect();
    color::init(&mut args)?;
    // Parse only the position after the verb. Every argument after the
    // teacher executable belongs to that executable, even if it looks like a flag.
    let isolated = args.get(1).is_none_or(|s| s != "--no-isolation");
    if !isolated {
        ensure!(
            matches!(
                args[0].as_str(),
                "learn" | "cross" | "test" | "predict" | "compare" | "try" | "inspect"
            ),
            "this command does not run submitted code"
        );
        args.remove(1);
    }
    let details = args.last().is_some_and(|a| a == "--details")
        && (args[0] == "inspect"
            || (matches!(args[0].as_str(), "try" | "predict" | "compare") && args.len() > 3));
    if details {
        args.pop();
    }
    let cmd = args.first().map(String::as_str).unwrap_or("help");
    if matches!(cmd, "help" | "-h" | "--help") {
        for line in HELP.lines() {
            if line.starts_with("  ./") {
                println!("{}", cyan(line))
            } else if line.starts_with("induce") {
                println!("{}", bold(line))
            } else {
                println!("{line}")
            }
        }
        return Ok(());
    }
    if cmd == "check" && args.len() == 1 {
        isolation::verify()?;
        println!("{}",good("Isolation verified. Read inside the working directory succeeded. Outside read denied."));
        return Ok(());
    }
    let mut db = store::open()?;
    let get = |n| args.get(n).map(String::as_str).context(HELP);
    match cmd {
        "list" | "history" if args.len() == 1 => {
            let mut s = db.prepare(
                "SELECT id,learner,target,status,substr(started,1,16),coalesce(cast(parent AS TEXT),'–'),source FROM runs LEFT JOIN observations ON observations.run=runs.id ORDER BY id DESC LIMIT 20",
            )?;
            let mut rows = s.query([])?;
            println!(
                "{}",
                bold(" RUN   FROM  LEARNER       NEW INPUTS    STARTED (UTC)     COMMAND")
            );
            while let Some(row) = rows.next()? {
                let id = row.get::<_, i64>(0)?;
                let status = row.get::<_, String>(3)?;
                let score = if let Some(s) = grade::load(&db, id)? {
                    let (n, d) = s.novel;
                    let label = format!("{:<13}", format!("{n}/{d} exact"));
                    if d == 0 {
                        warn(format!("{:<13}", "no new data"))
                    } else if n == d {
                        good(label)
                    } else if n == 0 {
                        bad(label)
                    } else {
                        warn(label)
                    }
                } else if status == "ready" {
                    warn(format!("{:<13}", "untested"))
                } else {
                    bad(format!("{status:<13}"))
                };
                println!(
                    "{}   {:<5} {:<13} {} {:<17} {}{}",
                    cyan(format!("{id:>4}")),
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(1)?,
                    score,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<i64>>(6)?
                        .map(|n| cyan(format!("  ·  observations from run {n}")))
                        .unwrap_or_default()
                )
            }
        }
        "learn" if args.len() >= 3 => {
            learn(&mut db, &args[1..], isolated, None)?;
        }
        "cross" if args.len() == 3 => {
            cross::run(&mut db, get(1)?.parse()?, get(2)?.parse()?, isolated)?
        }
        "inspect" if args.len() <= 3 => {
            let who = if args.len() == 1 {
                db.query_row("SELECT coalesce(max(id),0) FROM runs", [], |r| {
                    r.get::<_, i64>(0)
                })?
                .to_string()
            } else {
                get(1)?.to_owned()
            };
            let mut r = Run::get(&db, &who, None)?;
            if let Some(n) = args.get(2) {
                view::probe(&db, &mut r, n.parse()?, details, isolated)?
            } else {
                view::inspect(&db, &r, details)?
            }
        }
        "test" if matches!(args.len(), 2 | 3) => {
            let mut r = Run::get(&db, get(1)?, args.get(2).map(String::as_str))?;
            r.prepare_runtime(isolated)?;
            view::title(r.id, &r.name, &r.target);
            view::mode(r.runtime_isolated);
            println!("  Checking the submitted program against the exam…");
            grade::test(&mut db, &r)?;
            view::scores(&db, &r, true)?;
        }
        "try" | "compare" | "predict" if args.len() >= 3 => {
            let mut r = Run::get(&db, get(1)?, None)?;
            r.prepare_runtime(isolated)?;
            play(&db, &r, &args[2..], details, cmd == "predict")?
        }
        "export" if args.len() == 2 => {
            let r = Run::get(&db, get(1)?, None)?;
            print!("{}", process::wrap(r.student()?, false, r.multi())?)
        }
        _ => bail!(HELP),
    }
    Ok(())
}
fn main() {
    if let Err(e) = cli() {
        eprintln!("{} {e:#}", color::err("induce"));
        std::process::exit(2)
    }
}
