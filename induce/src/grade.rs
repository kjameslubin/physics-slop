use crate::{
    api::*,
    store::{self, Run},
};
use anyhow::{Context, Result};
use rusqlite::{params, Connection, OptionalExtension};

pub fn mismatch(expected: &Output, actual: &Output) -> String {
    let mut fields = vec![];
    if expected.exit_code != actual.exit_code {
        fields.push("exit")
    }
    if expected.stdout != actual.stdout {
        fields.push("stdout")
    }
    if expected.stderr != actual.stderr {
        fields.push("stderr")
    }
    if expected.files != actual.files {
        fields.push("files")
    }
    fields.join(",")
}

pub fn test(db: &mut Connection, r: &Run) -> Result<()> {
    let world = r.world(true)?;
    let student = r.compile_student()?;
    let cases = world.cases()?;
    let practice = store::count(db, r.id)?;
    let total = practice.requests - practice.rejected;
    let seen = store::exposures(db, r)?;
    let mut hits = 0;
    for n in 1..=practice.requests {
        let (i, o) = store::probe(db, r.id, n)?;
        if o.exit_code == crate::world::REJECTED {
            continue;
        }
        if student.run(&i)? == o {
            hits += 1
        }
    }
    let tx = db.transaction()?;
    tx.execute(
        "INSERT INTO grades(run,replay_ok,replay_total) VALUES(?,?,?)",
        params![r.id, hits, total],
    )?;
    let g = tx.last_insert_rowid();
    for (j, case) in cases.iter().enumerate() {
        let mut truth = case.initial.clone();
        let mut chain = truth.clone();
        for (k, request) in case.steps.iter().enumerate() {
            let i = Input {
                files: truth,
                ..request.clone()
            };
            let overlap = seen.contains(&world.spec.request_key(&r.teacher, i.clone())?);
            let guess = student
                .run(&i)
                .with_context(|| format!("case {} step {} failed", j + 1, k + 1))?;
            let rolled = if chain == i.files {
                guess.clone()
            } else {
                student.run(&Input {
                    files: chain,
                    ..request.clone()
                })?
            };
            let expected = world.ask(&i)?;
            tx.execute(
                "INSERT INTO steps VALUES(?,?,?,?,?,?,?)",
                params![
                    g,
                    j + 1,
                    k + 1,
                    case.boundary,
                    mismatch(&expected, &guess),
                    mismatch(&expected, &rolled),
                    overlap
                ],
            )?;
            if let Some(name) = i.argv.first() {
                tx.execute(
                    "INSERT INTO step_program VALUES(?,?,?,?)",
                    params![g, j + 1, k + 1, name],
                )?;
            }
            truth = expected.files;
            chain = rolled.files;
        }
    }
    r.world(true)?;
    tx.commit()?;
    crate::view::scores(db, r, true)?;
    Ok(())
}

#[derive(Default)]
pub struct Counts {
    pub steps: usize,
    pub hits: usize,
    pub cases: usize,
    pub complete: usize,
}
#[derive(Default)]
pub struct Scores {
    pub replay: (usize, usize),
    pub main: Counts,
    pub boundary: Counts,
    pub novel: (usize, usize),
    pub by_program: std::collections::BTreeMap<String, (usize, usize)>,
    pub first_miss: Option<(usize, usize, String)>,
}
impl Scores {
    pub fn overlap(&self) -> usize {
        self.main.steps + self.boundary.steps - self.novel.1
    }
}
pub fn load(db: &Connection, run: i64) -> Result<Option<Scores>> {
    let grade = db
        .query_row(
            "SELECT id,replay_ok,replay_total FROM grades WHERE run=? ORDER BY id DESC LIMIT 1",
            [run],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    (r.get::<_, usize>(1)?, r.get::<_, usize>(2)?),
                ))
            },
        )
        .optional()?;
    let Some((id, replay)) = grade else {
        return Ok(None);
    };
    let mut s = Scores {
        replay,
        ..Scores::default()
    };
    let mut stmt=db.prepare("SELECT case_no,step,boundary,mismatch,chain_mismatch,seen,name FROM steps LEFT JOIN step_program USING(grade,case_no,step) WHERE grade=? ORDER BY case_no,step")?;
    let mut rows = stmt.query([id])?;
    let mut chain = true;
    while let Some(row) = rows.next()? {
        let case = row.get(0)?;
        let step = row.get(1)?;
        let c = if row.get::<_, bool>(2)? {
            &mut s.boundary
        } else {
            &mut s.main
        };
        let miss: String = row.get(3)?;
        let ok = miss.is_empty();
        c.hits += usize::from(ok);
        c.steps += 1;
        let fresh = !row.get::<_, bool>(5)?;
        if let Some(name) = row.get::<_, Option<String>>(6)? {
            let counts = s.by_program.entry(name).or_default();
            counts.0 += usize::from(fresh && ok);
            counts.1 += usize::from(fresh);
        }
        if fresh {
            s.novel.1 += 1;
            s.novel.0 += usize::from(ok);
        }
        if step == 1 {
            c.cases += 1;
            c.complete += 1;
            chain = true
        }
        if chain && !row.get::<_, String>(4)?.is_empty() {
            c.complete -= 1;
            chain = false
        }
        if !ok && s.first_miss.is_none() {
            s.first_miss = Some((case, step, miss))
        }
    }
    Ok(Some(s))
}
