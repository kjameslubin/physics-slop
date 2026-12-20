//! A separate referee. It never passes a target run to the next training job.
#[allow(dead_code)]
#[path = "../../src/api.rs"]
mod api;
#[path = "../../src/color.rs"]
mod color;
mod report;
#[cfg(test)]
mod tests;
mod trials;

use anyhow::{bail, ensure, Context, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::Path,
};
use trials::{Cost, Trial};

const HELP: &str = "Usage: ./curve [plan | check | scores | run] [LEARNER] [--through N] [--target WORLD] [--details]
  ./curve run spindle_iv --through 2 --target tivra
  ./curve scores spindle_iv --details
  ./curve run skeinfin_iv
  ./curve run --loops [LEARNER]     run fixed histories for both learners or one
  ./curve scores --loops [LEARNER] [--details]";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    learners: BTreeMap<String, String>,
    seed: u32,
    seconds: u32,
    training_budget: usize,
    pass_percent: usize,
    checkpoints: Vec<usize>,
    budgets: Vec<usize>,
    targets: Vec<String>,
    histories: BTreeMap<String, Vec<String>>,
    worlds: BTreeMap<String, World>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct World {
    folder: String,
    command: String,
    pin: String,
    #[serde(skip)]
    teacher: String,
    #[serde(skip)]
    starters: String,
    #[serde(skip)]
    exam: String,
    #[serde(skip)]
    cases: usize,
}

fn digest(bytes: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(bytes.as_ref()))
}
fn file_hash(path: &str) -> Result<String> {
    Ok(digest(
        fs::read(path).with_context(|| format!("reading {path}"))?,
    ))
}

impl World {
    fn verify(&mut self) -> Result<String> {
        let dir = Path::new(&self.folder);
        ensure!(
            !dir.is_absolute()
                && dir
                    .components()
                    .all(|c| matches!(c, std::path::Component::Normal(_))),
            "invalid world path"
        );
        let mut bin = fs::read_dir(dir.join("bin"))?;
        let f = bin.next().context("no teacher")??;
        ensure!(
            bin.next().is_none()
                && f.file_name() == self.command.as_str()
                && !dir.join("files").try_exists()?,
            "expected one pinned command and no files directory"
        );
        let exe = digest(fs::read(f.path())?);
        let examples = fs::read(dir.join("starters.json"))?;
        let cases = fs::read(dir.join("exam.json"))?;
        self.starters = digest(&examples);
        self.exam = digest(&cases);
        ensure!(
            digest(format!("{}{}{}", exe, self.starters, self.exam)) == self.pin,
            "teacher or inputs changed"
        );
        self.teacher = digest(serde_json::to_vec(&BTreeMap::from([(
            &self.command,
            &exe,
        )]))?);
        for bytes in [examples, cases] {
            let rows: Vec<serde_json::Value> = serde_json::from_slice(&bytes)?;
            ensure!(
                !rows.is_empty()
                    && rows.iter().all(|r| r.get("steps").is_none()
                        && r["argv"][0].as_str() == Some(&self.command)),
                "expected one command per case"
            );
            self.cases = rows.len();
        }
        Ok(exe)
    }
}

impl Plan {
    fn fixed(&self) -> bool {
        self.checkpoints.is_empty()
    }

    fn load(loops: bool) -> Result<Self> {
        let file = if loops {
            "referee/curve/loops.json"
        } else {
            "referee/curve/plan.json"
        };
        let mut p: Self = serde_json::from_slice(&fs::read(file)?)?;
        ensure!(p.fixed() == loops, "unexpected checkpoint policy");
        ensure!(
            (1..=100).contains(&p.pass_percent) && p.training_budget > 0 && p.seconds > 0,
            "invalid limits"
        );
        let ladder = |v: &[usize]| v.len() >= 2 && v[0] == 0 && v.windows(2).all(|w| w[0] < w[1]);
        ensure!(
            ladder(&p.budgets) && (loops || ladder(&p.checkpoints)),
            "expected increasing ladder from zero"
        );
        let mut binaries = BTreeSet::new();
        for (name, w) in &mut p.worlds {
            let exe = w.verify().with_context(|| format!("checking {name}"))?;
            ensure!(binaries.insert(exe), "duplicate executable at {name}");
        }
        p.validate_split()?;
        Ok(p)
    }

    fn validate_split(&self) -> Result<()> {
        let valid = |s: &String| {
            !s.is_empty()
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
        };
        ensure!(
            self.learners.keys().all(valid) && self.worlds.keys().all(valid),
            "invalid name"
        );
        let targets: BTreeSet<_> = self.targets.iter().collect();
        ensure!(
            !targets.is_empty()
                && targets.len() == self.targets.len()
                && targets.iter().all(|w| self.worlds.contains_key(*w)),
            "invalid targets"
        );
        ensure!(self.histories.len() >= 2, "need independent histories");
        let mut starts = BTreeSet::new();
        let mut paths = BTreeSet::new();
        for (name, h) in &self.histories {
            let mut unique = BTreeSet::new();
            let enough = h.len() >= self.checkpoints.last().copied().unwrap_or(1);
            let separate = paths.insert(h) && (self.fixed() || starts.insert(h.first()));
            let legal = h
                .iter()
                .all(|w| unique.insert(w) && self.worlds.contains_key(w) && !targets.contains(w));
            ensure!(enough && separate && legal, "invalid history {name}. Check its length, starting world, repeats and target overlap");
        }
        Ok(())
    }

    fn describe(&self) {
        println!(
            "{}\n  Learners   {}\n  Targets    {}",
            color::bold(if self.fixed() {
                "Fixed training histories"
            } else {
                "Cumulative transfer"
            }),
            self.learners.keys().cloned().collect::<Vec<_>>().join("  "),
            self.targets.join("  ")
        );
        if self.fixed() {
            println!(
                "  Test after each full history, including misses. Pass at {}% exact.",
                self.pass_percent
            );
            println!("  fresh      empty memory");
        } else {
            println!(
                "  Checkpoints {:?} worlds passed at {}% exact",
                self.checkpoints, self.pass_percent
            );
        }
        println!(
            "  Target query limits {:?}   ·   training limit {}",
            self.budgets, self.training_budget
        );
        for (name, h) in &self.histories {
            println!("  {name:<8}   {}", h.join(" → "));
        }
        println!("\n{HELP}");
    }
}

struct Checkpoint {
    history: String,
    passed: usize,
    attempts: usize,
    parent: Option<i64>,
    cost: Cost,
    targets: BTreeMap<String, Vec<Trial>>,
}

struct Experiment<'a> {
    plan: &'a Plan,
    targets: Vec<&'a String>,
    through: usize,
    details: bool,
}

impl Experiment<'_> {
    fn evaluate(
        &self,
        row: &mut Checkpoint,
        get: &mut impl FnMut(&str, Option<i64>, usize) -> Result<Option<Trial>>,
    ) -> Result<()> {
        for w in &self.targets {
            let mut trials = Vec::new();
            for &budget in &self.plan.budgets {
                if let Some(t) = get(w, row.parent, budget)? {
                    trials.push(t)
                }
            }
            row.targets.insert(w.to_string(), trials);
        }
        Ok(())
    }

    fn collect(
        &self,
        mut get: impl FnMut(&str, Option<i64>, usize) -> Result<Option<Trial>>,
    ) -> Result<Vec<Checkpoint>> {
        let p = self.plan;
        let mut rows = Vec::new();
        let mut base = Checkpoint {
            history: "fresh".into(),
            passed: 0,
            attempts: 0,
            parent: None,
            cost: Cost::default(),
            targets: BTreeMap::new(),
        };
        self.evaluate(&mut base, &mut get)?;
        rows.push(base);
        for (name, history) in &p.histories {
            let (mut passed, mut parent, mut cost) = (0, None, Cost::default());
            for (i, w) in history.iter().enumerate() {
                if !p.fixed() && passed >= self.through {
                    break;
                }
                let Some(t) = get(w, parent, p.training_budget)? else {
                    println!("  {name:<8} tried {i}   passed {passed}   next {w}");
                    break;
                };
                let (hits, n) = t.score(&BTreeSet::new());
                let acquired = n > 0 && 100 * hits >= p.pass_percent * n;
                if self.details {
                    println!(
                        "  {name} #{:<5} {w:<9} {hits}/{n}   {}",
                        t.id,
                        if acquired { "pass" } else { "miss" }
                    );
                }
                // Misses also stay in memory. Selection of the next world never depends on the exam.
                parent = Some(t.id);
                cost += t.cost;
                passed += usize::from(acquired);
                let checkpoint = if p.fixed() {
                    i + 1 == history.len()
                } else {
                    acquired && p.checkpoints.contains(&passed)
                };
                if checkpoint {
                    let mut row = Checkpoint {
                        history: name.clone(),
                        passed,
                        attempts: i + 1,
                        parent,
                        cost,
                        targets: BTreeMap::new(),
                    };
                    self.evaluate(&mut row, &mut get)?;
                    rows.push(row);
                }
                if !p.fixed() && i + 1 == history.len() && passed < self.through {
                    println!("  {name} ended after {} attempts with {passed} passes. Higher checkpoints unreached.",i+1);
                }
            }
        }
        rows.sort_by_key(|r| if p.fixed() { r.attempts } else { r.passed });
        Ok(rows)
    }
}

fn main() {
    // Use the normal Unix exit signal when a reader such as head closes the pipe.
    // SAFETY: this sets the default disposition before starting any other threads.
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
    if let Err(e) = cli() {
        eprintln!("{} {e:#}", color::err("curve"));
        std::process::exit(1);
    }
}
fn cli() -> Result<()> {
    let mut args: Vec<_> = env::args().skip(1).collect();
    color::init(&mut args)?;
    let loops = args.iter().any(|s| s == "--loops");
    args.retain(|s| s != "--loops");
    let mut it = args.into_iter();
    let mode = it.next().unwrap_or_else(|| "plan".into());
    if mode == "--help" {
        println!("{HELP}");
        return Ok(());
    }
    let p = Plan::load(loops)?;
    let mut exp = Experiment {
        plan: &p,
        targets: p.targets.iter().collect(),
        through: p.checkpoints.last().copied().unwrap_or_default(),
        details: false,
    };
    let mut selected = None;
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--through" => {
                ensure!(!loops, "fixed histories do not use --through");
                exp.through = it.next().context(HELP)?.parse()?;
                ensure!(p.checkpoints.contains(&exp.through), "unknown checkpoint")
            }
            "--target" => {
                let name = it.next().context(HELP)?;
                exp.targets = vec![p
                    .targets
                    .iter()
                    .find(|w| **w == name)
                    .context("unknown target")?]
            }
            "--details" => exp.details = true,
            _ if selected.is_none() && p.learners.contains_key(&arg) => selected = Some(arg),
            _ => bail!("{HELP}"),
        }
    }
    match mode.as_str() {
        "plan" | "--plan" => {
            p.describe();
            return Ok(());
        }
        "run" => ensure!(loops || selected.is_some(), "select one learner\n{HELP}"),
        "check" | "--check" | "scores" | "--scores" => (),
        _ => bail!("{HELP}"),
    }
    for (learner, revision) in &p.learners {
        if selected.as_ref().is_some_and(|l| l != learner) {
            continue;
        }
        ensure!(
            file_hash(&format!("learners/{learner}.rs"))? == *revision,
            "{learner} revision changed"
        );
        if mode.ends_with("check") {
            println!(
                "  {} {learner} and {} pinned worlds verified",
                color::good("OK"),
                p.worlds.len()
            );
            continue;
        }
        let mut lab = trials::Lab::open(&p, learner, mode == "run")?;
        println!(
            "\n{}   ·   {}% exact   ·   seed {}   ·   isolated",
            color::bold(learner),
            p.pass_percent,
            p.seed
        );
        let rows = exp.collect(|name, parent, cap| lab.get(name, parent, cap))?;
        report::print(&exp, &rows);
    }
    Ok(())
}
