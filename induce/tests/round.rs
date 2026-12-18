// All runs use private copies. Do not open the real exam in these tests.
mod support;
use rusqlite::Connection;
use std::fs;
use support::cli;
use tempfile::TempDir;

fn lab() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    for p in ["learners", "corpus", "worlds/upper"] {
        fs::create_dir_all(d.join(p)).unwrap()
    }
    fs::write(
        d.join("learners/curious.rs"),
        include_str!("../learners/curious.rs"),
    )
    .unwrap();
    fs::write(
        d.join("corpus/starters.json"),
        r#"[{"setup":"CREATE TABLE t(x);\n","stdin":"SELECT 1;\n"}]"#,
    )
    .unwrap();
    fs::write(d.join("corpus/exam.json"),r#"[{"setup":"CREATE TABLE t(x);\n","steps":["INSERT INTO t VALUES(1);\n","SELECT count(*) FROM t;\n"]},{"setup":"","steps":["SELECT 2;\n"]}]"#).unwrap();
    fs::write(
        d.join("worlds/upper/starters.json"),
        r#"[{"setup":"","stdin":"a1\n"},{"setup":"","stdin":"be"}]"#,
    )
    .unwrap();
    fs::write(
        d.join("worlds/upper/exam.json"),
        r#"[{"setup":"","steps":["abc"]},{"setup":"","steps":["zz"]}]"#,
    )
    .unwrap();
    dir
}
#[test]
fn dry_run_memory_and_frozen_inputs() {
    let temp = lab();
    let d = temp.path();
    cli(d, &["learn", "curious", "upper", "--fresh"], true);
    let score = cli(d, &["test", "1", "upper"], true);
    assert_eq!(score.matches("1/1 steps").count(), 2, "{score}");
    let view = cli(d, &["inspect", "1", "1"], true);
    assert!(
        view.contains("--probe 1") && view.contains("Exact match"),
        "{view}"
    );
    assert!(cli(d, &["try", "1", "new!", "--probe", "1"], true).contains("NEW!"));
    let result = cli(d, &["learn", "curious", "upper"], true);
    assert!(result.contains("144 B from run 1"), "{result}");
    cli(d, &["learn", "curious", "upper", "--fresh"], true);
    let db = Connection::open(d.join("state/induce.sqlite3")).unwrap();
    let (equal,parent):(bool,Option<i64>)=db.query_row("SELECT a.memory=b.memory AND a.student=b.student,b.parent FROM runs a,runs b WHERE a.id=1 AND b.id=3",[],|r|Ok((r.get(0)?,r.get(1)?))).unwrap();
    assert!(equal && parent.is_none());
    let (num,): (usize,) = db
        .query_row("SELECT count(*) FROM probes WHERE run=1", [], |r| {
            Ok((r.get(0)?,))
        })
        .unwrap();
    assert!(num <= 64);
    fs::write(d.join("worlds/upper/exam.json"), "[]").unwrap();
    assert!(cli(d, &["test", "1", "upper"], false).contains("corpus changed"));
    db.execute("UPDATE runs SET student='bad' WHERE id=1", [])
        .unwrap();
    assert!(cli(d, &["export", "1"], false).contains("digest mismatch"));
}

#[test]
fn sequential_grading_is_distinct_from_replay() {
    let tmp = lab();
    let d = tmp.path();
    // Deliberately skip the write. Recognize the resulting correct file on read.
    let source = r##"fn learn(e:Vec<Input>,ask:&mut dyn FnMut(Input)->Output,_:Vec<u8>,_:u64)->Submission{
        let mut q=e[0].clone();
        let _=ask(q.clone());
        q.stdin=b"INSERT INTO t VALUES(1);\n".to_vec();
        let b=ask(q).files["main.db"].clone();
        let source=format!(r#"fn run(i:Input)->Output{{
            let stdout=if i.files.get("main.db")==Some(&vec!{:?}) {{b"1\n".to_vec()}}else{{vec![]}};
            Output{{stdout,files:i.files,..Output::default()}}
        }}"#,b);
        Submission{source,memory:vec![]}
    }"##;
    fs::write(d.join("learners/broken.rs"), source).unwrap();
    cli(d, &["learn", "broken", "sqlite"], true);
    let scores = cli(d, &["test", "broken", "sqlite"], true);
    assert!(
        scores.contains("1/2 steps")
            && scores.contains("0/1 complete sequences")
            && scores.contains("1 exam inputs seen"),
        "{scores}"
    );
    let db = Connection::open(d.join("state/induce.sqlite3")).unwrap();
    let difference: bool = db
        .query_row(
            "SELECT mismatch='' AND chain_mismatch='stdout,files' FROM steps WHERE case_no=1 AND step=2",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(difference);
    assert!(cli(d, &["try", "1", ".help"], false).contains("shell commands are disabled"));
}

#[test]
fn rejects_invalid_submissions() {
    let tmp = lab();
    let d = tmp.path();
    fs::write(
        d.join("learners/bad.rs"),
        "fn learn(){include_str!(\"no-such-file\");}",
    )
    .unwrap();
    assert!(cli(d, &["learn", "bad", "upper"], false).contains("unsupported identifier"));
    fs::write(d.join("learners/bad.rs"),"fn learn(e:Vec<Input>,ask:&mut dyn FnMut(Input)->Output,_:Vec<u8>,_:u64)->Submission{for _ in 0..65{ask(e[0].clone());} unreachable!()}").unwrap();
    assert!(cli(d, &["learn", "bad", "upper"], false).contains("Limit is 64"));
    let result = cli(d, &["inspect", "2"], true);
    assert!(result.contains("failed") && result.contains("64/64"));
}

// Verify that online updates influence the *choice of probes*. This test
// intentionally makes no assertion that those choices improve exam scores.
#[test]
fn neural_updates_affect_probe_choice() {
    let tmp = lab();
    let d = tmp.path();
    let original = include_str!("../learners/curious.rs");
    let frozen = original.replace("net.train(&best.2, useful);", "let _ = useful;");
    assert_ne!(original, frozen);
    fs::write(d.join("learners/frozen.rs"), frozen).unwrap();
    // Use the real development starters but keep the temporary exam untouched.
    fs::write(
        d.join("corpus/starters.json"),
        include_str!("../corpus/starters.json"),
    )
    .unwrap();
    for learner in ["curious", "frozen"] {
        cli(
            d,
            &["learn", learner, "sqlite", "--fresh", "--seed", "1"],
            true,
        );
    }
    let db = Connection::open(d.join("state/induce.sqlite3")).unwrap();
    let (n,changed,first):(i64,i64,Option<i64>)=db.query_row(
        "SELECT count(*),sum(a.request<>b.request),min(CASE WHEN a.request<>b.request THEN a.n END)
         FROM probes a JOIN probes b USING(n) WHERE a.run=1 AND b.run=2",[],
        |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).unwrap();
    println!("Freezing updates changed {changed} of {n} probe positions. First change {first:?}");
    assert_eq!(n, 64);
    assert!(changed > 0 && first.unwrap() > 5);
}

#[test]
fn readable_trace_and_terminal_colors() {
    let tmp = lab();
    let d = tmp.path();
    let out = cli(d, &["learn", "curious", "upper", "--trace"], true);
    assert!(out.contains("replies below come from") && out.contains("Untested."));
    assert!(out.contains("32 consecutive byte values"));
    assert!(!out.contains('\u{fffd}') && !out.contains('\x1b') && !out.contains("\\u{"));
    let view = cli(d, &["inspect"], true);
    assert!(view.contains("Accuracy has not been tested") && !view.contains("0/0"));
    for line in out
        .lines()
        .filter(|s| s.trim_start().starts_with("Request #"))
    {
        assert!(line.ends_with(" bytes"), "{line}");
    }
    for text in [&out, &view] {
        for label in [
            "neural network",
            "learned table",
            "saved answers",
            "starting example",
            "reversed input",
            "changed capitalization",
        ] {
            assert!(!text.contains(label), "{text}");
        }
    }
    assert!(out.contains("Request #1 ") && out.contains("Request #4 "));
    cli(d, &["test", "curious", "upper"], true);
    let colored = cli(d, &["--color=always", "inspect", "1"], true);
    assert!(
        colored.contains("\x1b[1;32m")
            && colored.contains("Practice repeats")
            && colored.contains("New test inputs")
    );
    assert!(colored.contains("Practice example") && !colored.contains("offsets"));
    let details = cli(d, &["--color=never", "inspect", "1", "--details"], true);
    assert!(details.contains("Test breakdown") && details.contains("Run details"));
    assert!(!details.contains('\x1b'));
    let source = cli(d, &["--color=always", "export", "1"], true);
    assert!(!source.contains('\x1b') && source.starts_with("#![forbid("));
}

#[test]
fn named_sqlite_corpus_stays_with_run() {
    let tmp = lab();
    let d = tmp.path();
    let sub = d.join("corpus/round2");
    fs::create_dir(&sub).unwrap();
    fs::write(sub.join("starters.json"),r#"[{"setup":"CREATE TABLE a(x);\nINSERT INTO a VALUES(42);\n","stdin":"SELECT x FROM a;\n"}]"#).unwrap();
    fs::write(
        sub.join("exam.json"),
        r#"[{"setup":"","steps":["SELECT 123;\n"]},{"setup":"","steps":["SELECT 456;\n"]}]"#,
    )
    .unwrap();
    let out = cli(d, &["learn", "curious", "sqlite/round2", "--fresh"], true);
    assert!(
        out.contains("returned 42") && out.contains("test 1 sqlite/round2"),
        "{out}"
    );
    fs::write(d.join("corpus/exam.json"), "[]").unwrap();
    assert!(cli(d, &["try", "1", "SELECT x FROM a;"], true).contains("Exact match"));
    cli(d, &["test", "curious", "sqlite"], false);
    cli(d, &["test", "curious", "sqlite/round2"], true);
    fs::write(sub.join("exam.json"), "[]").unwrap();
    assert!(cli(d, &["test", "1", "sqlite/round2"], false).contains("corpus changed"));
    assert!(cli(d, &["learn", "curious", "sqlite/../upper"], false).contains("expected one folder"));
}
