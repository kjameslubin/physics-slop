// Only training frames cross the learner boundary. We do not open the world,
// recover the recorded learner's memory or use its submitted program here.
use crate::{api::*, store, world::Spec};
use anyhow::{ensure, Context, Result};
use rusqlite::{params, Connection, OptionalExtension};
use std::{fs, io::ErrorKind};

pub struct Recording {
    pub id: i64,
    pub spec: Spec,
    pub seed: i64,
    pub seconds: u32,
    pub budget: usize,
    pub count: usize,
    pub control: bool,
    pub adapter: Option<usize>,
}

impl Recording {
    pub fn load(
        db: &Connection,
        id: i64,
        isolated: bool,
        revision: &str,
        adapter: Option<usize>,
    ) -> Result<Self> {
        let (spec, seed, seconds, budget, control): (String, i64, u32, usize, bool) = db
            .query_row(
                "SELECT spec, seed, seconds, budget, revision=?2 FROM runs JOIN commands ON run=id
             WHERE id=?1 AND status='ready' AND parent IS NULL
             AND NOT EXISTS(SELECT 1 FROM observations WHERE run=?1)",
                params![id, revision],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .optional()?
            .context("--observations requires a ready, fresh live run with saved starters")?;
        let mut spec: Spec = serde_json::from_str(&spec)?;
        ensure!(isolated || !spec.isolated, "this run requires isolation");
        spec.isolated = isolated;
        let count = store::count(db, id)?.requests;
        ensure!(count > 0, "run {id} has no observations");
        Ok(Self {
            id,
            spec,
            seed,
            seconds,
            budget,
            count,
            control,
            adapter,
        })
    }

    pub fn starters(&self, db: &Connection) -> Result<Vec<Input>> {
        let mut stmt = db.prepare("SELECT n,request FROM examples WHERE run=? ORDER BY n")?;
        let mut rows = stmt.query([self.id])?;
        let mut starters = vec![];
        while let Some(r) = rows.next()? {
            ensure!(
                r.get::<_, usize>(0)? == starters.len() + 1,
                "gap in saved starters"
            );
            starters.push(Input::parse(r.get_ref(1)?.as_str()?).context("corrupt saved starter")?);
        }
        Ok(starters)
    }

    pub fn next(
        &self,
        db: &Connection,
        n: usize,
        proposed: Input,
        paired: bool,
    ) -> Result<(Input, Output)> {
        ensure!(
            n <= self.count,
            "run {} contains only {} observations",
            self.id,
            self.count
        );
        let (actual, answer) = store::probe(db, self.id, n)?;
        // Older learners may already have selected a per-command model.
        // Never silently attach evidence to the wrong one.
        if self.adapter.is_some() {
            ensure!(actual.argv.first() == proposed.argv.first(),
                "observation {n} is for a different executable. Use observe_pair before choosing a model");
        }
        ensure!(paired || actual == proposed,
            "ask differs from observation {n}. Use observe_pair to receive the recorded input and output");
        Ok((actual, answer))
    }

    pub fn check(&self, db: &Connection, n: usize, student: &Submission) -> Result<()> {
        ensure!(
            n == self.count,
            "consumed {n} of {} observations",
            self.count
        );
        if self.control {
            let (program, memory): (bool, bool) = db.query_row(
                "SELECT student=?2, memory=?3 FROM runs WHERE id=?1",
                params![self.id, student.source, student.memory],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            let label = |same| if same { "identical" } else { "different" };
            ensure!(
                program && memory,
                "control failed against run {}. Program {}, memory {}",
                self.id,
                label(program),
                label(memory)
            );
        }
        Ok(())
    }
}

// Explicit compatibility for old, frozen submissions. The sidecar pins the
// original digest and the one call site. No general source patches are allowed.
pub fn adapt(name: &str, revision: &str, code: &mut String) -> Result<Option<usize>> {
    let pin = match fs::read_to_string(format!("learners/{name}.pair")) {
        Ok(s) => s,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let (hash, number) = pin
        .trim()
        .split_once(' ')
        .context("expected SHA256 and line number in .pair")?;
    ensure!(
        hash == revision,
        "{name}.pair is for a different learner revision"
    );
    let n: usize = number.parse()?;
    let start = code
        .split_inclusive('\n')
        .take(n.checked_sub(1).context("line numbers start at 1")?)
        .map(str::len)
        .sum::<usize>();
    let line = code[start..]
        .lines()
        .next()
        .context("missing adapter line")?;
    let (output, input) = line
        .trim()
        .strip_prefix("let ")
        .and_then(|s| s.strip_suffix(".clone());"))
        .and_then(|s| s.split_once(" = ask("))
        .with_context(|| format!("unexpected adapter line {n} in {name}"))?;
    for ident in [input, output] {
        ensure!(
            !ident.is_empty() && ident.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
            "expected a simple variable on adapter line {n}"
        );
    }
    let replacement = format!("let ({input}, {output}) = observe_pair({input});");
    let pos = start + line.len() - line.trim_start().len();
    code.replace_range(pos..pos + line.trim().len(), &replacement);
    Ok(Some(n))
}
