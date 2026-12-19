use crate::{
    api::*,
    digest, files, legacy,
    world::{Spec, World, REJECTED},
};
use anyhow::{ensure, Context, Result};
use rusqlite::{params, Connection, OptionalExtension};

pub fn open() -> Result<Connection> {
    std::fs::create_dir_all("state")?;
    let db = Connection::open("state/induce.sqlite3")?;
    db.busy_timeout(std::time::Duration::from_secs(3))?;
    db.execute_batch("
      PRAGMA foreign_keys=ON;
      CREATE TABLE IF NOT EXISTS runs(
        id INTEGER PRIMARY KEY, started TEXT DEFAULT CURRENT_TIMESTAMP,
        learner TEXT NOT NULL, target TEXT NOT NULL, revision TEXT NOT NULL, code TEXT NOT NULL,
        referee TEXT NOT NULL, compiler TEXT NOT NULL, teacher TEXT NOT NULL,
        starters TEXT NOT NULL, exam TEXT NOT NULL, seed INTEGER NOT NULL, parent INTEGER REFERENCES runs,
        status TEXT DEFAULT 'learning', student TEXT, student_sha TEXT, memory BLOB, elapsed_ms INTEGER,
        learner_ms INTEGER, compile_ms INTEGER);
      CREATE TABLE IF NOT EXISTS commands(
        run INTEGER PRIMARY KEY REFERENCES runs, spec TEXT NOT NULL,
        identity TEXT NOT NULL, snapshot TEXT NOT NULL, budget INTEGER NOT NULL,
        isolated INTEGER NOT NULL, seconds INTEGER NOT NULL DEFAULT 90);
      CREATE TABLE IF NOT EXISTS observations(
        run INTEGER PRIMARY KEY REFERENCES runs, source INTEGER NOT NULL REFERENCES runs,
        adapter_line INTEGER, control INTEGER NOT NULL);
      CREATE TABLE IF NOT EXISTS examples(
        run INTEGER REFERENCES runs, n INTEGER, request TEXT NOT NULL, PRIMARY KEY(run,n));
      CREATE TABLE IF NOT EXISTS probes(
        run INTEGER REFERENCES runs, n INTEGER, request TEXT, answer TEXT,
        exit_code INTEGER, changed INTEGER, PRIMARY KEY(run,n));
      CREATE TABLE IF NOT EXISTS grades(
        id INTEGER PRIMARY KEY, run INTEGER REFERENCES runs, graded TEXT DEFAULT CURRENT_TIMESTAMP,
        replay_ok INTEGER, replay_total INTEGER, identity_ok INTEGER);
      CREATE TABLE IF NOT EXISTS step_program(
        grade INTEGER REFERENCES grades, case_no INTEGER, step INTEGER,
        name TEXT NOT NULL, PRIMARY KEY(grade,case_no,step));
      CREATE TABLE IF NOT EXISTS steps(
        grade INTEGER REFERENCES grades, case_no INTEGER, step INTEGER, boundary INTEGER,
        mismatch TEXT, chain_mismatch TEXT, seen INTEGER, PRIMARY KEY(grade,case_no,step));
    ")?;
    // Older grades have no identity counts. Older runs only timed the whole job.
    for (table, column, migration) in [
        (
            "commands",
            "seconds",
            "ALTER TABLE commands ADD COLUMN seconds INTEGER NOT NULL DEFAULT 90",
        ),
        (
            "grades",
            "identity_ok",
            "ALTER TABLE grades ADD COLUMN identity_ok INTEGER",
        ),
        (
            "runs",
            "learner_ms",
            "ALTER TABLE runs ADD COLUMN learner_ms INTEGER",
        ),
        (
            "runs",
            "compile_ms",
            "ALTER TABLE runs ADD COLUMN compile_ms INTEGER",
        ),
    ] {
        let has_column = |db: &Connection| -> rusqlite::Result<bool> {
            db.query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_table_info(?1) WHERE name=?2)",
                [table, column],
                |row| row.get(0),
            )
        };
        if !has_column(&db)? {
            let tx = rusqlite::Transaction::new_unchecked(
                &db,
                rusqlite::TransactionBehavior::Immediate,
            )?;
            if !has_column(&tx)? {
                tx.execute(migration, [])?;
            }
            tx.commit()?;
        }
    }
    Ok(db)
}
pub struct Run {
    pub id: i64,
    pub name: String,
    pub target: String,
    pub revision: String,
    pub seed: i64,
    pub parent: Option<i64>,
    pub observations: Option<i64>,
    pub status: String,
    pub source: Option<String>,
    pub student_sha: Option<String>,
    pub mem_size: usize,
    pub learner_bytes: usize,
    pub learner_ms: Option<i64>,
    pub compile_ms: Option<i64>,
    pub referee: String,
    pub compiler: String,
    pub teacher: String,
    pub starters: String,
    pub exam: String,
    pub spec: Option<Spec>,
    pub snapshot: Option<String>,
    pub budget: usize,
    pub seconds: u32,
    pub runtime_isolated: bool,
}
impl Run {
    pub fn get(db: &Connection, who: &str, target: Option<&str>) -> Result<Self> {
        let r = db
            .query_row(
                "SELECT id,learner,target,revision,seed,parent,status,student,student_sha,
            coalesce(length(memory),0),referee,compiler,teacher,starters,exam,spec,snapshot,coalesce(budget,64),coalesce(seconds,90),observations.source,length(CAST(code AS BLOB)),learner_ms,compile_ms
            FROM runs LEFT JOIN commands ON commands.run=runs.id LEFT JOIN observations ON observations.run=runs.id
            WHERE (id=?1 OR learner=?2) AND (?3 IS NULL OR target=?3) ORDER BY id DESC LIMIT 1",
                params![who.parse::<i64>().ok(), who, target],
                |r| {
                    Ok(Self {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        target: r.get(2)?,
                        revision: r.get(3)?,
                        seed: r.get(4)?,
                        parent: r.get(5)?,
                        status: r.get(6)?,
                        source: r.get(7)?,
                        student_sha: r.get(8)?,
                        mem_size: r.get(9)?,
                        referee: r.get(10)?,
                        compiler: r.get(11)?,
                        teacher: r.get(12)?,
                        starters: r.get(13)?,
                        exam: r.get(14)?,
                        spec: r.get::<_,Option<String>>(15)?.map(|s|serde_json::from_str(&s)).transpose().map_err(|e| rusqlite::Error::FromSqlConversionFailure(15,rusqlite::types::Type::Text,Box::new(e)))?,
                        snapshot: r.get(16)?,
                        budget: r.get(17)?,
                        seconds: r.get(18)?,
                        observations: r.get(19)?,
                        learner_bytes: r.get(20)?,
                        learner_ms: r.get(21)?,
                        compile_ms: r.get(22)?,
                        runtime_isolated: true,
                    })
                },
            )
            .optional()?
            .with_context(|| {
                format!("no run for {who:?}. Start with ./induce learn curious sqlite")
            })?;
        Ok(r)
    }
    pub fn student(&self) -> Result<&str> {
        let s = self
            .source
            .as_deref()
            .context("run did not produce a student")?;
        ensure!(
            self.status == "ready" && self.student_sha.as_ref() == Some(&digest(s.as_bytes())),
            "student digest mismatch"
        );
        Ok(s)
    }
    // A historical mode describes training. It cannot turn off the sandbox
    // for a subsequent invocation, including runs predating the commands table.
    pub fn prepare_runtime(&mut self, isolated: bool) -> Result<()> {
        ensure!(
            isolated || !self.trained_isolated(),
            "this run requires isolation"
        );
        if isolated {
            crate::isolation::verify()?;
        }
        self.runtime_isolated = isolated;
        Ok(())
    }
    pub fn multi(&self) -> bool {
        self.spec.as_ref().is_some_and(Spec::multi)
    }
    pub fn compile_student(&self) -> Result<crate::process::Program> {
        crate::process::Program::compile(
            self.student()?,
            false,
            self.runtime_isolated,
            self.multi(),
        )
    }
    pub fn trained_isolated(&self) -> bool {
        self.spec.as_ref().is_some_and(|s| s.isolated)
    }
    pub fn world(&self, scoring: bool) -> Result<World> {
        let mut spec = match self.spec.clone() {
            Some(s) => s,
            None => legacy::spec(&self.target)?,
        };
        spec.isolated = self.runtime_isolated;
        let w = World::open(spec)?;
        if let Some(hash) = &self.snapshot {
            ensure!(
                hash == &files::hash(&w.initial),
                "world files changed since training"
            );
        }
        ensure!(
            self.starters == digest(w.starters.as_bytes())
                && self.exam == digest(w.exam.as_bytes()),
            "corpus changed since training. Start a new run."
        );
        ensure!(
            self.teacher == w.teacher_hash,
            "teacher executable changed since training"
        );
        if self.referee != crate::referee_hash()? || self.compiler != crate::compiler()? {
            ensure!(
                !scoring,
                "The test runner or compiler changed. Start a new run to get a comparable score."
            );
            eprintln!(
                "{}",
                crate::color::note(
                    "This comparison uses a newer test runner or compiler.\nIt does not change the saved score."
                )
            );
        }
        Ok(w)
    }
}

pub fn previous(
    db: &Connection,
    name: &str,
    revision: &str,
    fresh: bool,
    from: Option<i64>,
    isolated: bool,
) -> Result<(Option<i64>, Vec<u8>)> {
    if fresh {
        return Ok((None, vec![]));
    }
    let found = db
        .query_row(
            "SELECT id,memory FROM runs LEFT JOIN commands ON commands.run=runs.id
         WHERE learner=?1 AND revision=?2 AND status='ready' AND (?3 IS NULL OR id=?3)
           AND (?3 IS NOT NULL OR (coalesce(budget,64)>0 AND NOT EXISTS(SELECT 1 FROM observations WHERE run=runs.id)))
           AND (?4=0 OR isolated=1) ORDER BY id DESC LIMIT 1",
            params![name, revision, from, isolated],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Vec<u8>>(1)?)),
        )
        .optional()?;
    if let Some((id, memory)) = found {
        return Ok((Some(id), memory));
    }
    ensure!(
        from.is_none(),
        "--from requires a ready run of the same learner revision and compatible isolation"
    );
    Ok((None, vec![]))
}

pub fn example(db: &Connection, r: &Run, n: usize) -> Result<Input> {
    if r.spec.is_none() {
        return r
            .world(false)?
            .examples()?
            .into_iter()
            .nth(n.checked_sub(1).context("examples start at 1")?)
            .context("no such starter");
    }
    let frame: String = db
        .query_row(
            "SELECT request FROM examples WHERE run=? AND n=?",
            params![r.id, n],
            |row| row.get(0),
        )
        .optional()?
        .context("no such starter")?;
    Input::parse(&frame).context("corrupt saved starter")
}

// Only the selected ancestry can have contributed memory. Include even
// starters that were shown but never queried. Keep requests with other argv
// distinct, so that, for example, loops a does not leak answers to loops b.
pub fn exposures(db: &Connection, r: &Run) -> Result<std::collections::HashSet<String>> {
    let mut ids=db.prepare("WITH RECURSIVE ancestry(id) AS (
        SELECT ?1 UNION SELECT parent FROM runs JOIN ancestry ON runs.id=ancestry.id WHERE parent IS NOT NULL)
        SELECT runs.id,target,teacher,spec FROM runs JOIN ancestry ON runs.id=ancestry.id
        LEFT JOIN commands ON commands.run=runs.id")?;
    let mut seen = std::collections::HashSet::new();
    let mut requests=db.prepare("SELECT request FROM probes WHERE run=?1 AND exit_code!=?2 UNION ALL SELECT request FROM examples WHERE run=?1")?;
    let mut rows = ids.query([r.id])?;
    while let Some(row) = rows.next()? {
        let teacher: String = row.get(2)?;
        let spec: Spec = match row.get::<_, Option<String>>(3)? {
            Some(json) => serde_json::from_str(&json)?,
            None => legacy::spec(&row.get::<_, String>(1)?)?,
        };
        let mut frames = requests.query(params![row.get::<_, i64>(0)?, REJECTED])?;
        while let Some(frame) = frames.next()? {
            let input =
                Input::parse(frame.get_ref(0)?.as_str()?).context("corrupt saved request")?;
            seen.insert(spec.request_key(&teacher, input)?);
        }
    }
    Ok(seen)
}
pub fn record(db: &Connection, run: i64, n: usize, i: &Input, o: &Output) -> Result<()> {
    db.execute(
        "INSERT INTO probes VALUES(?,?,?,?,?,?)",
        params![
            run,
            n,
            i.frame(),
            o.frame(),
            o.exit_code,
            i.files != o.files
        ],
    )?;
    Ok(())
}
pub fn probe(db: &Connection, run: i64, n: usize) -> Result<(Input, Output)> {
    let (q, a): (String, String) = db
        .query_row(
            "SELECT request,answer FROM probes WHERE run=? AND n=?",
            params![run, n],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?
        .context("no such probe")?;
    Ok((
        Input::parse(&q).context("corrupt request")?,
        Output::parse(&a).context("corrupt response")?,
    ))
}
pub struct Practice {
    pub requests: usize,
    pub nonzero: usize,
    pub changed: usize,
    pub rejected: usize,
    pub first_rejected: Option<usize>,
}
pub fn count(db: &Connection, id: i64) -> Result<Practice> {
    Ok(db.query_row(
        "SELECT count(*), count(*) FILTER (WHERE exit_code>0), coalesce(sum(changed),0),
         count(*) FILTER (WHERE exit_code=?2), min(n) FILTER (WHERE exit_code=?2)
         FROM probes WHERE run=?1",
        params![id, REJECTED],
        |r| {
            Ok(Practice {
                requests: r.get(0)?,
                nonzero: r.get(1)?,
                changed: r.get(2)?,
                rejected: r.get(3)?,
                first_rejected: r.get(4)?,
            })
        },
    )?)
}
