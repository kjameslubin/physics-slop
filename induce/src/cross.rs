// Freeze all four submissions before the first exam. Each column has
// exactly the same ordered observations, and each row uses one revision.
use crate::{
    color::*,
    grade, learn,
    store::{self, Run},
    view,
};
use anyhow::{ensure, Result};
use rusqlite::{params, Connection};

pub fn run(db: &mut Connection, a: i64, b: i64, isolated: bool) -> Result<()> {
    let left = Run::get(db, &a.to_string(), None)?;
    let right = Run::get(db, &b.to_string(), None)?;
    ensure!(
        left.id == a && right.id == b && left.revision != right.revision,
        "select two run numbers with different learner revisions"
    );
    let n = store::count(db, a)?.requests;
    ensure!(
        left.spec.is_some()
            && left.teacher == right.teacher
            && left.target == right.target
            && left.snapshot == right.snapshot
            && left.exam == right.exam
            && left.starters == right.starters
            && left.compiler == right.compiler
            && left.referee == right.referee
            && left.trained_isolated() == right.trained_isolated()
            && left.seed == right.seed
            && left.seconds == right.seconds
            && left.budget == right.budget
            && n == store::count(db, b)?.requests,
        "select runs with the same world, build, isolation, seed, limits and observation count"
    );
    let matched: bool = db.query_row(
        "SELECT (SELECT spec FROM commands WHERE run=?1)=(SELECT spec FROM commands WHERE run=?2)
         AND NOT EXISTS (SELECT n,request FROM examples WHERE run=?1 EXCEPT SELECT n,request FROM examples WHERE run=?2)
         AND NOT EXISTS (SELECT n,request FROM examples WHERE run=?2 EXCEPT SELECT n,request FROM examples WHERE run=?1)",
        [a, b], |r| r.get(0),
    )?;
    ensure!(matched, "different commands or starters");
    for r in [&left, &right] {
        ensure!(
            r.parent.is_none() && r.observations.is_none() && r.status == "ready",
            "select two fresh, completed live runs"
        );
        ensure!(
            isolated || !r.trained_isolated(),
            "this run requires isolation"
        );
    }
    println!(
        "\n  {}    Observations per run  {}  ·  empty memory  ·  seed {}",
        bold(&left.target),
        n,
        left.seed
    );
    view::mode(isolated);
    println!(
        "  Run {a} from {}   ·   Run {b} from {}\n",
        left.name, right.name
    );
    let mut ids = [0; 4];
    for (id, (learner, source)) in
        ids.iter_mut()
            .zip([(&left, a), (&right, b), (&left, b), (&right, a)])
    {
        *id = learn(
            db,
            &[
                "--observations".into(),
                source.to_string(),
                learner.name.clone(),
            ],
            isolated,
            Some(&learner.revision),
        )?;
    }
    println!("\n  Testing the four saved programs…");
    let mut grades = [0; 4];
    for (g, id) in grades.iter_mut().zip(ids) {
        let mut r = Run::get(db, &id.to_string(), None)?;
        r.prepare_runtime(isolated)?;
        *g = grade::test(db, &r)?;
    }
    // Per-run scores can have different denominators. Show the intersection.
    let cell = |i: usize| -> Result<String> {
        let (hits, total): (usize, usize) = db.query_row(
            "SELECT count(*) FILTER (WHERE mismatch=''),count(*) FROM steps
             WHERE grade=?1 AND (case_no,step) IN (
               SELECT case_no,step FROM steps WHERE grade IN (?2,?3,?4,?5)
               GROUP BY case_no,step HAVING count(*)=4 AND max(seen)=0)",
            params![grades[i], grades[0], grades[1], grades[2], grades[3]],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let score = if total == 0 {
            "no data".into()
        } else {
            format!("{hits}/{total}")
        };
        Ok(format!("{score:<9} #{}", ids[i]))
    };
    println!(
        "\n  {}\n",
        bold("Exact matches on inputs new to all four programs")
    );
    let first = format!("From {} (#{a})", left.name);
    let second = format!("From {} (#{b})", right.name);
    let width = first.len().max(21);
    println!("  {:<18} {first:<width$} {second}", "Learner");
    for (name, i, j) in [(&left.name, 0, 2), (&right.name, 3, 1)] {
        println!(
            "  {name:<18} {} {}",
            cyan(format!("{:<width$}", cell(i)?)),
            cyan(cell(j)?)
        );
    }
    println!(
        "\n  Inspect a saved run with {}\n",
        cyan(format!("./induce inspect {}", ids[2]))
    );
    Ok(())
}
