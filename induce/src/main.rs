#[allow(dead_code)]
mod api;
mod color;
mod view;
use color::{bad, bold, cyan, good, warn};
mod files;
mod grade;
mod isolation;
mod legacy;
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
  ~/.local/bin/agent-budget heavy ./induce learn --fresh branchloom worlds/loops loops c
  ./induce compare RUN 'cat note.txt' [--stdin TEXT]
  ./induce test RUN
  ./induce predict RUN '8 4 2' [--starter N | --probe N] [--details]
  ./induce compare RUN '8 4 2' [--starter N | --probe N] [--details]
  ./induce inspect [RUN] [PROBE] [--details]
  ./induce export RUN
  ./induce history

Options before LEARNER
  --budget N          maximum requests including rejections, default 64
  --seconds N         learner time limit including requests, default 90
  --fresh | --from N  start empty or inherit one run of this learner revision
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
    seed: i64,
    budget: usize,
    seconds: u32,
}

fn options(args: &[String], isolated: bool) -> Result<(&str, Spec, Options)> {
    let mut opts = Options {
        trace: false,
        fresh: false,
        from: None,
        seed: 1,
        budget: 64,
        seconds: 90,
    };
    let mut it = args.iter().map(String::as_str);
    let mut pos = vec![];
    while let Some(arg) = it.next() {
        match arg {
            "--fresh" => opts.fresh = true,
            "--trace" => opts.trace = true,
            "--isolated" => ensure!(isolated, "conflicting isolation options"),
            "--seed" => opts.seed = it.next().context("missing seed")?.parse()?,
            "--budget" => opts.budget = it.next().context("missing budget")?.parse()?,
            "--seconds" => {
                opts.seconds = it
                    .next()
                    .context("missing seconds")?
                    .parse()
                    .context("--seconds requires a positive whole number")?;
                ensure!(opts.seconds > 0, "--seconds must be positive");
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
    ensure!(
        opts.budget > 0 && opts.budget <= i64::MAX as usize,
        "budget must be positive"
    );
    ensure!(opts.seed >= 0, "use a nonnegative seed");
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
    Ok((name, spec, opts))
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
fn learn(db: &mut Connection, args: &[String], isolated: bool) -> Result<()> {
    let (name, mut spec, opts) = options(args, isolated)?;
    spec.isolated = isolated;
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
    let world = World::open(spec)?;
    let label = world.spec.label();
    let target = label.as_str();
    let multi = world.spec.multi();
    let (parent, memory) = store::previous(db, name, &revision, fresh, from, isolated)?;
    let teacher = world.teacher_hash.clone();
    let referee = referee_hash()?;
    let compiler = compiler()?;
    let starters = world.examples()?;
    let tx = db.transaction()?;
    tx.execute("INSERT INTO runs(learner,target,revision,code,referee,compiler,teacher,starters,exam,seed,parent) VALUES(?,?,?,?,?,?,?,?,?,?,?)",
        params![name,target,revision,code,referee,compiler,teacher,digest(world.starters.as_bytes()),digest(world.exam.as_bytes()),seed,parent])?;
    let id = tx.last_insert_rowid();
    tx.execute(
        "INSERT INTO commands(run,spec,identity,snapshot,budget,isolated,seconds) VALUES(?,?,?,?,?,?,?)",
        params![
            id,
            serde_json::to_string(&world.spec)?,
            world.spec.identity(&teacher),
            files::hash(&world.initial),
            budget,
            isolated,
            seconds
        ],
    )?;
    for (n, i) in starters.iter().enumerate() {
        tx.execute(
            "INSERT INTO examples(run,n,request) VALUES(?,?,?)",
            params![id, n + 1, i.frame()],
        )?;
    }
    tx.commit()?;
    let origin = parent
        .map(|p| format!("{} B from run {p}", memory.len()))
        .unwrap_or("fresh".into());
    view::title(id, name, target);
    view::mode(isolated);
    println!("  {name} is building a program to imitate {target}.");
    println!("  Limits   up to {budget} requests  ·  {seconds}s of learning time.");
    println!("  The replies below come from {target}. The runner marks rejected requests.");
    if parent.is_some() {
        println!("  Starting memory   {origin}")
    }
    println!(
        "\n  {}",
        bold(if trace {
            "All practice requests"
        } else {
            "First three requests   ·   use --trace to see every request"
        })
    );
    let start = Instant::now();
    let attempt = (|| -> Result<()> {
        let learner = process::Program::compile(&code, true, isolated, multi)?;
        let mut n = 0usize;
        let student = learner.learn(&starters, seed as u64, &memory, budget, seconds, |i| {
            ensure!(
                n < budget,
                "learner requested probe {}. Limit is {budget}.",
                n + 1
            );
            n += 1;
            let o = world.practice(&i).with_context(|| format!("probe {n}"))?;
            store::record(db, id, n, &i, &o)?;
            if trace || n <= 3 {
                view::show_request(n, name, target, &i, &o);
            }
            Ok(o)
        })?;
        ensure!(
            world.teacher_hash == World::open(world.spec.clone())?.teacher_hash,
            "teacher changed during training"
        );
        let hash = digest(student.source.as_bytes());
        db.execute(
            "UPDATE runs SET student=?,student_sha=?,memory=? WHERE id=?",
            params![student.source, hash, student.memory, id],
        )?;
        let _compiled = process::Program::compile(&student.source, false, isolated, multi)?;
        db.execute(
            "UPDATE runs SET status='ready',elapsed_ms=? WHERE id=?",
            params![start.elapsed().as_millis() as i64, id],
        )?;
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
            cyan(if world.spec.alias.is_some() {
                format!("~/.local/bin/agent-budget heavy ./induce test {id} {target}")
            } else {
                format!("~/.local/bin/agent-budget heavy ./induce test {id}")
            })
        );
        Ok(())
    })();
    if attempt.is_err() {
        db.execute(
            "UPDATE runs SET status='failed', elapsed_ms=? WHERE id=?",
            params![start.elapsed().as_millis() as i64, id],
        )?;
    }
    attempt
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
                "learn" | "test" | "predict" | "compare" | "try" | "inspect"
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
                "SELECT id,learner,target,status,substr(started,1,16),coalesce(cast(parent AS TEXT),'–') FROM runs ORDER BY id DESC LIMIT 20",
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
                    "{}   {:<5} {:<13} {} {:<17} {}",
                    cyan(format!("{id:>4}")),
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(1)?,
                    score,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(2)?
                )
            }
        }
        "learn" if args.len() >= 3 => learn(&mut db, &args[1..], isolated)?,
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
