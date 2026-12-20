// Exercise the actual reporting command with an isolated, disposable ledger.
use rusqlite::{params, Connection};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{fs, process::Command};

fn digest(bytes: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(bytes.as_ref()))
}

#[test]
fn cumulative_report_uses_matched_fresh_costs_in_both_directions() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    for d in ["learners", "state", "referee/curve", "target/debug"] {
        fs::create_dir_all(root.join(d)).unwrap();
    }
    fs::write(root.join("learners/demo.rs"), "fixture").unwrap();
    fs::write(root.join("target/debug/induce"), "unused").unwrap();
    let revision = digest("fixture");
    let compiler =
        String::from_utf8(Command::new("rustc").arg("-V").output().unwrap().stdout).unwrap();
    let mut worlds = json!({});
    let examples = r#"[{"argv":["x"],"stdin":"seed"}]"#;
    let cases = r#"[{"argv":["x"],"stdin":"left"},{"argv":["x"],"stdin":"right"}]"#;
    for name in ["a", "b", "c", "d", "test"] {
        let dir = root.join(name);
        fs::create_dir_all(dir.join("bin")).unwrap();
        fs::write(dir.join("bin/x"), name).unwrap();
        fs::write(dir.join("starters.json"), examples).unwrap();
        fs::write(dir.join("exam.json"), cases).unwrap();
        let pin = digest(format!(
            "{}{}{}",
            digest(name),
            digest(examples),
            digest(cases)
        ));
        worlds[name] = json!({"command":"x","folder":name,"pin":pin});
    }
    let plan = json!({"learners":{"demo":revision},"targets":["test"],"worlds":worlds,
      "histories":{"early":["a","b"],"late":["c","d"]},"seed":1,"seconds":300,
      "pass_percent":90,"checkpoints":[0,2],"training_budget":8,"budgets":[0,4,8]});
    fs::write(root.join("referee/curve/plan.json"), plan.to_string()).unwrap();
    let db = Connection::open(root.join("state/induce.sqlite3")).unwrap();
    db.execute_batch("
      CREATE TABLE runs(id INTEGER PRIMARY KEY,status,learner,revision,parent,seed,referee,compiler,target,teacher,starters,exam,learner_ms);
      CREATE TABLE commands(run,spec,snapshot,isolated,budget,seconds);
      CREATE TABLE grades(id INTEGER PRIMARY KEY,run);
      CREATE TABLE probes(run,n,answer);
      CREATE TABLE steps(grade,case_no,step,seen,mismatch);
      CREATE TABLE observations(run);
    ").unwrap();
    let add = |id: i64, name: &str, parent: Option<i64>, limit: usize, asks: usize, hit: bool| {
        let teacher = digest(json!({"x":digest(name)}).to_string());
        db.execute(
            "INSERT INTO runs VALUES(?1,'ready','demo',?2,?3,1,?4,?5,'x',?6,?7,?8,?9)",
            params![
                id,
                revision,
                parent,
                digest("unused"),
                compiler.trim(),
                teacher,
                digest(examples),
                digest(cases),
                asks * 10
            ],
        )
        .unwrap();
        db.execute(
            "INSERT INTO commands VALUES(?1,?2,?3,1,?4,300)",
            params![
                id,
                json!({"folder":name}).to_string(),
                digest("input -"),
                limit
            ],
        )
        .unwrap();
        db.execute("INSERT INTO grades VALUES(?1,?1)", [id])
            .unwrap();
        for n in 1..=asks {
            db.execute(
                "INSERT INTO probes VALUES(?1,?2,'output 0 00 -')",
                params![id, n],
            )
            .unwrap();
        }
        db.execute(
            "INSERT INTO steps VALUES(?1,1,1,?2,?3),(?1,2,1,0,?4)",
            params![
                id,
                id == 11,
                if name == "test" { "stdout" } else { "" },
                if hit { "" } else { "stdout" }
            ],
        )
        .unwrap();
    };
    add(1, "a", None, 8, 4, true);
    add(2, "b", Some(1), 8, 4, true);
    add(3, "c", None, 8, 4, true);
    add(4, "d", Some(3), 8, 4, true);
    for (id, parent, need) in [(10, None, 4), (20, Some(2), 2), (30, Some(4), 6)] {
        for (offset, b) in [0, 4, 8].into_iter().enumerate() {
            add(
                id + offset as i64,
                "test",
                parent,
                b,
                b.min(need),
                b >= need,
            );
        }
    }
    let report = Command::new(env!("CARGO_BIN_EXE_curve"))
        .current_dir(root)
        .args(["--color=never", "scores", "demo", "--details"])
        .output()
        .unwrap();
    assert!(
        report.status.success(),
        "{}",
        String::from_utf8_lossy(&report.stderr)
    );
    let table = String::from_utf8(report.stdout).unwrap();
    println!("{table}");
    let words = table.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(words.contains("early 2 2 2 2 +2 10 20"));
    assert!(words.contains("late 2 2 6 6 -2 30 60"));
    assert!(words.contains("test #21 4 2 1/1 10 20 selected"));

    // Fixed histories must still be tested when every training grade misses.
    // A failed training arm must never replace the empty-memory baseline.
    let mut fixed = plan;
    fixed["checkpoints"] = json!([]);
    fs::write(root.join("referee/curve/loops.json"), fixed.to_string()).unwrap();
    db.execute("UPDATE steps SET mismatch='stdout' WHERE grade <= 4", [])
        .unwrap();
    let report = Command::new(env!("CARGO_BIN_EXE_curve"))
        .current_dir(root)
        .args(["--color=never", "scores", "--loops", "demo", "--details"])
        .output()
        .unwrap();
    assert!(
        report.status.success(),
        "{}",
        String::from_utf8_lossy(&report.stderr)
    );
    let table = String::from_utf8(report.stdout).unwrap();
    println!("{table}");
    let words = table.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(words.contains("early 0 1 1 2 +2 8"));
    assert!(words.contains("late 0 0 1 6 -2 8"));
    assert!(words.contains("early · 0 passed memory #2"));
    assert!(words.contains("test #21 4 2 1/1 10 20 selected"));
}
