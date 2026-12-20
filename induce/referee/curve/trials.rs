use super::{api::Output, color, digest, file_hash, Plan, World};
#[cfg(test)]
#[path = "storage_tests.rs"]
mod storage_tests;
use anyhow::{ensure, Context, Result};
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use std::{
    collections::BTreeSet, env, ops::AddAssign, path::Path, process::Command, time::Duration,
};

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Cost {
    pub calls: usize,
    pub bytes: usize,
    pub ms: usize,
}
impl AddAssign for Cost {
    fn add_assign(&mut self, rhs: Self) {
        self.calls += rhs.calls;
        self.bytes += rhs.bytes;
        self.ms += rhs.ms;
    }
}

#[derive(Debug, PartialEq)]
pub struct Trial {
    pub id: i64,
    pub cap: usize,
    pub cost: Cost,
    // One row per exam input. None means the learner already saw the input.
    pub steps: Vec<Option<bool>>,
}
impl Trial {
    pub fn score(&self, excluded: &BTreeSet<usize>) -> (usize, usize) {
        let mut hits = 0;
        let mut n = 0;
        for (i, v) in self.steps.iter().enumerate() {
            if let Some(exact) = v {
                if !excluded.contains(&i) {
                    hits += usize::from(*exact);
                    n += 1
                }
            }
        }
        (hits, n)
    }
}

// Count decoded replies, including rejection messages and unchanged file snapshots.
fn observation_bytes(frame: &str) -> Result<usize> {
    let o = Output::parse(frame).context("invalid saved reply")?;
    Ok(size_of::<i32>()
        + o.stdout.len()
        + o.stderr.len()
        + o.files
            .iter()
            .map(|(k, v)| k.len() + v.len())
            .sum::<usize>())
}

struct Saved {
    id: i64,
    ms: usize,
    grade: Option<i64>,
}

pub struct Lab<'a> {
    plan: &'a Plan,
    learner: &'a str,
    runner: String,
    compiler: String,
    db: Connection,
    run: bool,
}

fn heavy(args: &[&str]) -> Result<()> {
    let wrapper = Path::new(&env::var_os("HOME").context("missing home directory")?)
        .join(".local/bin/agent-budget");
    let output = Command::new(wrapper)
        .args(["heavy", "./induce"])
        .args(args)
        .output()
        .context("agent-budget unavailable. Job deferred.")?;
    ensure!(output.status.success(),"./induce {} failed. {}\nSaved runs remain available. For a busy slot, check ~/.local/bin/agent-budget status before retrying.",
        args.join(" "),String::from_utf8_lossy(&output.stderr).trim());
    Ok(())
}

impl<'a> Lab<'a> {
    pub fn open(plan: &'a Plan, learner: &'a str, run: bool) -> Result<Self> {
        if run {
            ensure!(
                Command::new("./induce").arg("check").status()?.success(),
                "isolation check failed before training"
            );
        }
        let version = Command::new("rustc").arg("-V").output()?;
        ensure!(version.status.success(), "rustc unavailable");
        let db =
            Connection::open_with_flags("state/induce.sqlite3", OpenFlags::SQLITE_OPEN_READ_ONLY)
                .context("open the existing lab database")?;
        db.busy_timeout(Duration::from_secs(3))?;
        Ok(Self {
            plan,
            learner,
            runner: file_hash("target/debug/induce")?,
            compiler: String::from_utf8(version.stdout)?.trim().to_owned(),
            db,
            run,
        })
    }

    fn lookup(&self, w: &World, parent: Option<i64>, cap: usize) -> Result<Option<Saved>> {
        let p = self.plan;
        let mut stmt = self.db.prepare_cached(
            "SELECT r.id,r.status,r.learner_ms,
          (SELECT min(g.id) FROM grades g WHERE g.run=r.id)
          FROM runs r JOIN commands c ON c.run=r.id
          WHERE r.learner=?1 AND r.revision=?2 AND r.parent IS ?3 AND r.seed=?4
          AND r.referee=?5 AND r.compiler=?6 AND r.target=?7 AND r.teacher=?8
          AND r.starters=?9 AND r.exam=?10 AND json_extract(c.spec,'$.folder')=?11
          AND c.snapshot=?12 AND c.isolated=1 AND c.budget=?13 AND c.seconds=?14
          AND NOT EXISTS(SELECT 1 FROM observations o WHERE o.run=r.id)
          ORDER BY r.id",
        )?;
        let mut rows = stmt.query(params![
            self.learner,
            p.learners[self.learner],
            parent,
            p.seed,
            self.runner,
            self.compiler,
            w.command,
            w.teacher,
            w.starters,
            w.exam,
            w.folder,
            digest("input -"),
            cap,
            p.seconds
        ])?;
        let mut active = None;
        while let Some(row) = rows.next()? {
            let id: i64 = row.get(0)?;
            match row.get_ref(1)?.as_str()? {
                "ready" => {
                    return Ok(Some(Saved {
                        id,
                        ms: row.get(2)?,
                        grade: row.get(3)?,
                    }))
                }
                "learning" => active = Some(id),
                _ => eprintln!(
                    "{}",
                    color::note(format!(
                        "  #{id} failed. Excluded from the cost of successful runs."
                    ))
                ),
            }
        }
        if let Some(id) = active {
            ensure!(
                !self.run,
                "#{id} is marked learning. Check ./induce history before resuming."
            );
            println!("  #{id} still learning");
        }
        Ok(None)
    }

    pub fn get(&mut self, name: &str, parent: Option<i64>, cap: usize) -> Result<Option<Trial>> {
        let w = &self.plan.worlds[name];
        let mut saved = self.lookup(w, parent, cap)?;
        if self.run && saved.is_none() {
            ensure!(
                file_hash(&format!("learners/{}.rs", self.learner))?
                    == self.plan.learners[self.learner]
                    && file_hash("target/debug/induce")? == self.runner,
                "learner or runner changed"
            );
            let (seed, budget, seconds) = (
                self.plan.seed.to_string(),
                cap.to_string(),
                self.plan.seconds.to_string(),
            );
            let from = parent.map(|n| n.to_string());
            let mut args = vec!["learn"];
            if let Some(id) = &from {
                args.extend(["--from", id.as_str()])
            } else {
                args.push("--fresh")
            }
            args.extend([
                "--seed",
                &seed,
                "--budget",
                &budget,
                "--seconds",
                &seconds,
                self.learner,
                &w.folder,
            ]);
            println!(
                "  {} {name}   limit {cap}   memory {}",
                color::cyan("Learn"),
                from.as_deref().unwrap_or("fresh")
            );
            heavy(&args)?;
            saved = Some(
                self.lookup(w, parent, cap)?
                    .context("new run does not match the pinned job")?,
            );
        }
        let Some(r) = saved else { return Ok(None) };
        let grade = match r.grade {
            Some(g) => g,
            None if self.run => {
                println!("  {} #{}   {name}", color::cyan("Test"), r.id);
                heavy(&["test", &r.id.to_string()])?;
                self.db
                    .query_row(
                        "SELECT id FROM grades WHERE run=? ORDER BY id LIMIT 1",
                        [r.id],
                        |row| row.get(0),
                    )
                    .optional()?
                    .context("test did not save a grade")?
            }
            None => {
                println!("  #{} awaiting test", r.id);
                return Ok(None);
            }
        };
        Ok(Some(read_trial(&self.db, r.id, grade, cap, r.ms, w.cases)?))
    }
}

fn read_trial(
    db: &Connection,
    id: i64,
    grade: i64,
    cap: usize,
    ms: usize,
    cases: usize,
) -> Result<Trial> {
    let mut cost = Cost {
        ms,
        ..Cost::default()
    };
    let mut replies = db.prepare_cached("SELECT n,answer FROM probes WHERE run=? ORDER BY n")?;
    let mut rows = replies.query([id])?;
    while let Some(row) = rows.next()? {
        cost.calls += 1;
        ensure!(
            row.get::<_, usize>(0)? == cost.calls && cost.calls <= cap,
            "invalid probe count in #{id}"
        );
        cost.bytes += observation_bytes(row.get_ref(1)?.as_str()?)?;
    }
    let mut stmt = db.prepare_cached(
        "SELECT case_no,step,seen,mismatch='' FROM steps WHERE grade=? ORDER BY case_no,step",
    )?;
    let mut rows = stmt.query([grade])?;
    let mut steps = Vec::new();
    while let Some(row) = rows.next()? {
        ensure!(
            row.get::<_, usize>(0)? == steps.len() + 1 && row.get::<_, usize>(1)? == 1,
            "unexpected grade rows in #{id}"
        );
        steps.push(if row.get::<_, bool>(2)? {
            None
        } else {
            Some(row.get(3)?)
        });
    }
    ensure!(steps.len() == cases, "incomplete grade in #{id}");
    Ok(Trial {
        id,
        cap,
        cost,
        steps,
    })
}
