mod support;
use rusqlite::Connection;
use std::{fs, os::unix::fs::symlink};
use support::cli;
use tempfile::TempDir;

fn lab() -> TempDir {
    let t = tempfile::tempdir().unwrap();
    let d = t.path();
    fs::create_dir_all(d.join("learners")).unwrap();
    fs::write(
        d.join("learners/recall.rs"),
        include_str!("../learners/recall.rs"),
    )
    .unwrap();
    let w = d.join("unix");
    fs::create_dir_all(w.join("bin")).unwrap();
    for name in ["ls", "cat"] {
        symlink(format!("/bin/{name}"), w.join("bin").join(name)).unwrap();
    }
    fs::create_dir(w.join("files")).unwrap();
    for name in ["files/a.txt", "files/b.txt", "starters.json", "exam.json"] {
        fs::copy(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("worlds/unix")
                .join(name),
            w.join(name),
        )
        .unwrap();
    }
    t
}

#[test]
fn one_submission_can_predict_both_without_the_world() {
    let t = lab();
    let d = t.path();
    let trace = cli(d, &["learn", "--trace", "recall", "unix"], true);
    let ls = cli(d, &["compare", "1", "ls"], true);
    let cat = cli(d, &["compare", "1", "cat a.txt"], true);
    let other = cli(d, &["compare", "1", "cat", "b.txt"], true);
    let probe = cli(d, &["inspect", "1", "4"], true);
    let test = cli(d, &["test", "1"], true);
    println!("{trace}{ls}{cat}{other}{probe}{test}");
    assert!(trace.contains("cat a.txt") && trace.contains("cat + ls"));
    assert!(ls.contains("Exact match") && ls.contains("a.txt") && ls.contains("b.txt"));
    assert!(cat.contains("Exact match") && cat.contains("returned hello"));
    assert!(other.contains("Exact match") && other.contains("returned world"));
    assert!(probe.contains("a line of text"));
    assert!(
        test.contains("4/4 exact")
            && test.contains("0/5 exact")
            && test.contains("0/3 exact")
            && test.contains("0/2 exact")
    );
    assert!(cli(d, &["compare", "1", "cat", "--stdin", "different"], true).contains("Mismatch"));
    assert!(cli(d, &["compare", "1", "ls; cat"], false).contains("choose an executable"));
    assert!(cli(d, &["compare", "1", "/bin/cat a.txt"], false).contains("choose an executable"));
    assert!(cli(d, &["compare", "1", "tr"], false).contains("choose an executable"));
    assert!(cli(d, &["export", "1"], true).contains("use api::Input as GuestInput"));
    fs::remove_file(d.join("unix/bin/cat")).unwrap();
    assert!(cli(d, &["test", "1"], false).contains("teacher executable changed"));
    fs::remove_dir_all(d.join("unix")).unwrap();
    for (name, reply) in [("ls", "a.txt"), ("cat a.txt", "hello")] {
        assert!(cli(d, &["predict", "1", name], true).contains(reply));
    }
}

#[test]
fn learner_sees_the_total_budget_across_commands() {
    let t = lab();
    let d = t.path();
    fs::write(d.join("learners/meter.rs"), r#"
    fn learn(e:Vec<Input>,ask:&mut dyn FnMut(Input)->Output,_:Vec<u8>,_:u64)->Submission{
        let limit=query_budget();
        for x in e { ask(x); }
        assert_eq!(query_budget(),limit);
        Submission{memory:limit.to_string().into_bytes(),source:"fn run(_:Input)->Output{Output::default()}".into()}
    }
    "#).unwrap();
    cli(d, &["learn", "--fresh", "meter", "unix"], true);
    cli(
        d,
        &["learn", "--fresh", "--budget", "256", "meter", "unix"],
        true,
    );
    let db = Connection::open(d.join("state/induce.sqlite3")).unwrap();
    let limits: Vec<Vec<u8>> = db
        .prepare("SELECT memory FROM runs ORDER BY id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(limits, [b"64".to_vec(), b"256".to_vec()]);
}

#[test]
fn feedback_can_choose_a_new_argument_and_reuse_files() {
    let t = lab();
    let d = t.path();
    fs::write(d.join("learners/probe.rs"),r#"
    fn learn(examples:Vec<Input>,ask:&mut dyn FnMut(Input)->Output,_:Vec<u8>,_:u64)->Submission{
        let mut a=examples[0].clone();
        a.files.insert("00 new file".to_string(),vec![0,255]);
        let o=ask(a);
        let name=String::from_utf8(o.stdout).unwrap().lines().next().unwrap().to_string();
        let mut b=examples[1].clone();
        b.argv[1]=name;
        b.files=o.files;
        let response=ask(b);
        assert_eq!(response.stdout,vec![0,255]);
        Submission{memory:response.stdout,source:"fn run(i:Input)->Output{ Output{files:i.files,..Output::default()} }".to_string()}
    }
    "#).unwrap();
    cli(d, &["learn", "--budget", "2", "probe", "unix"], true);
    let check = cli(
        d,
        &["compare", "1", r#"["cat","00 new file"]"#, "--probe", "2"],
        true,
    );
    assert!(check.contains("binary data (2 bytes)"), "{check}");
    assert!(cli(d, &["learn", "--budget", "1", "probe", "unix"], false).contains("Limit is 1."));
}

#[test]
fn rejected_requests_spend_budget_and_leave_the_world_unchanged() {
    let t = lab();
    let d = t.path();
    fs::write(
        d.join("learners/invalid.rs"),
        r#"
    fn learn(x:Vec<Input>,ask:&mut dyn FnMut(Input)->Output,_:Vec<u8>,_:u64)->Submission{
        let mut bad=x[0].clone();
        bad.argv[0]="../cat".to_string();
        let denied=ask(bad);
        assert_eq!(denied.exit_code,-1);
        assert!(denied.stdout.is_empty() && !denied.stderr.is_empty());
        assert_eq!(denied.files,x[0].files);
        let mut bad=x[1].clone();
        bad.files.insert("../out".into(),vec![1]);
        let denied=ask(bad.clone());
        assert_eq!(denied.exit_code,-1);
        assert_eq!(denied.files,bad.files);
        let mut valid=x[1].clone();
        valid.argv=vec!["cat".into()];
        valid.stdin=b"ok".to_vec();
        let reply=ask(valid);
        assert_eq!(reply.exit_code,0);
        assert_eq!(reply.stdout,b"ok");
        Submission{memory:vec![],source:"fn run(i:Input)->Output{Output{stdout:i.stdin,files:i.files,..Output::default()}}".into()}
    }
    "#,
    )
    .unwrap();
    let trace = cli(
        d,
        &[
            "learn",
            "--trace",
            "--budget",
            "3",
            "--seconds",
            "300",
            "invalid",
            "unix",
        ],
        true,
    );
    assert!(
        trace.contains("choose an executable") && trace.contains("traversal"),
        "{trace}"
    );
    assert!(
        trace.contains("3 requests, 0 nonzero") && trace.contains("2 rejected"),
        "{trace}"
    );
    let detail = cli(d, &["inspect", "1", "--details"], true);
    assert!(detail.contains("300s learning limit") && detail.contains("3/3 requests used"));
    let args = ["inspect", "1", "1"];
    let saved = support::check(support::command(d, &args), &args, true);
    assert!(
        saved.contains("Rejected") && !saved.contains("Mismatch"),
        "{saved}"
    );
    let score = cli(d, &["test", "1"], true);
    assert!(score.contains("1/1 exact"), "{score}");
    let db = Connection::open(d.join("state/induce.sqlite3")).unwrap();
    let replay: i64 = db
        .query_row("SELECT replay_total FROM grades WHERE run=1", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(replay, 1);
    assert!(cli(d, &["learn", "--budget", "2", "invalid", "unix"], false).contains("Limit is 2."));
}

#[test]
fn overlap_tracks_command_and_arguments_across_worlds() {
    let t = lab();
    let d = t.path();
    let starter = d.join("unix/starters.json");
    fs::write(&starter, r#"[{"stdin":""}]"#).unwrap();
    cli(d, &["learn", "recall", "unix", "cat", "a.txt"], true);
    fs::write(&starter, r#"[{"argv":["ls"]},{"argv":["cat","b.txt"]}]"#).unwrap();
    fs::write(d.join("unix/exam.json"),r#"[{"argv":["cat","a.txt"]},{"argv":["ls","a.txt"]},{"argv":["cat","b.txt"]},{"argv":["cat","a.txt"],"stdin":"new"}]"#).unwrap();
    cli(d, &["learn", "--from", "1", "recall", "unix"], true);
    let score = cli(d, &["test", "2"], true);
    assert!(score.contains("2 exam inputs seen"), "{score}");
    let db = Connection::open(d.join("state/induce.sqlite3")).unwrap();
    let seen: Vec<bool> = db
        .prepare("SELECT seen FROM steps ORDER BY case_no")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(seen, [true, false, true, false]);
}

#[test]
fn multi_keeps_default_isolation() {
    let t = lab();
    let d = t.path();
    let result = support::command(d, &["learn", "--fresh", "recall", "unix"]);
    if result.status.success() {
        let s = support::check(
            support::command(d, &["compare", "1", "cat a.txt"]),
            &["compare"],
            true,
        );
        assert!(
            s.contains("Exact match") && s.contains("returned hello"),
            "{s}"
        );
        let s = support::check(
            support::command(d, &["compare", "1", "ls"]),
            &["compare"],
            true,
        );
        assert!(
            s.contains("Exact match") && s.contains("a.txt") && s.contains("b.txt"),
            "{s}"
        );
    } else {
        let s = String::from_utf8_lossy(&result.stderr);
        assert!(
            s.contains("sandbox_apply: Operation not permitted")
                || s.contains("cannot start macOS sandbox"),
            "{s}"
        );
        let db = Connection::open(d.join("state/induce.sqlite3")).unwrap();
        assert_eq!(
            db.query_row("SELECT COUNT(*) FROM runs", [], |r| r.get::<_, usize>(0))
                .unwrap(),
            0
        );
    }
}

// The learner stores what it saw, including arguments, binary stdin and
// changed files. A reply paired with the wrong input changes the memory.
const RECORDER: &str = r#"
fn learn(e:Vec<Input>,ask:&mut dyn FnMut(Input)->Output,m:Vec<u8>,s:u64)->Submission{
    let mut memory = format!("{s}:{}:{}:",query_budget(),m.len()).into_bytes();
    for mut x in e.into_iter().take(query_budget()){
        x.stdin.push(255);
        x.files.insert("binary".into(),vec![0,255]);
        let y = ask(x.clone());
        memory.extend(x.frame().bytes());
        memory.extend(y.frame().bytes());
    }
    Submission{memory,source:"fn run(_:Input)->Output{Output::default()}".into()}
}
"#;

fn pinned(d: &std::path::Path, name: &str, src: &str) {
    use sha2::{Digest, Sha256};
    let line = src
        .lines()
        .position(|s| s.trim() == "let y = ask(x.clone());")
        .unwrap()
        + 1;
    let hash = Sha256::digest(src.as_bytes());
    fs::write(d.join(format!("learners/{name}.rs")), src).unwrap();
    fs::write(
        d.join(format!("learners/{name}.pair")),
        format!("{hash:x} {line}\n"),
    )
    .unwrap();
}

#[test]
fn recorded_pairs_travel_without_teacher_exam_or_memory() {
    let t = lab();
    let d = t.path();
    pinned(d, "sender", RECORDER);
    pinned(d, "other", &RECORDER.replace("push(255)", "push(42)"));
    let train = [
        "learn",
        "--fresh",
        "--seed",
        "17",
        "--budget",
        "4",
        "--seconds",
        "101",
    ];
    for name in ["sender", "other"] {
        cli(d, &[&train[..], &[name, "unix"]].concat(), true);
    }
    let db = Connection::open(d.join("state/induce.sqlite3")).unwrap();
    let memory = |id: i64| {
        db.query_row("SELECT memory FROM runs WHERE id=?", [id], |row| {
            row.get::<_, Vec<u8>>(0)
        })
        .unwrap()
    };
    assert_ne!(memory(1), memory(2));
    fs::rename(d.join("unix"), d.join("away")).unwrap();
    // An upgrade of the harness does not change the saved observations.
    db.execute("UPDATE runs SET referee='older' WHERE id=1", [])
        .unwrap();
    let control = cli(d, &["learn", "--observations", "1", "sender"], true);
    let crossed = cli(
        d,
        &["learn", "--observations", "1", "--trace", "other"],
        true,
    );
    println!("{control}{crossed}");
    assert!(control.contains("byte-identical") && control.contains("Pair adapter"));
    assert!(!crossed.contains("Control") && crossed.contains("101s"));
    assert_eq!(memory(1), memory(3));
    assert_eq!(memory(1), memory(4));
    assert_eq!(db.query_row("SELECT count(*) FROM probes a JOIN probes b USING(n,request,answer) WHERE a.run=1 AND b.run=4",[],|r|r.get::<_,usize>(0)).unwrap(),4);
    assert_eq!(db.query_row("SELECT count(*) FROM examples a JOIN examples b USING(n,request) WHERE a.run=1 AND b.run=4",[],|r|r.get::<_,usize>(0)).unwrap(),4);
    let inspection = cli(d, &["inspect", "4", "--details"], true);
    println!("{inspection}");
    assert!(
        inspection.contains("Observations from run 1")
            && inspection.contains("empty memory")
            && inspection.contains("seed 17")
    );
    assert!(cli(d, &["history"], true).contains("observations from run 1"));
    assert!(cli(d, &["inspect", "3"], true).contains("Control passed"));
    fs::rename(d.join("away"), d.join("unix")).unwrap();
    assert!(cli(d, &["test", "4"], true).contains("0/5 exact"));
    cli(d, &["learn", "other", "unix"], true);
    assert_eq!(
        db.query_row("SELECT parent FROM runs WHERE id=5", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        2
    );
    fs::write(d.join("unix/exam.json"), "[]").unwrap();
    assert!(cli(d, &["test", "4"], false).contains("corpus changed"));
    assert_eq!(
        fs::read_to_string(d.join("learners/sender.rs")).unwrap(),
        RECORDER
    );
}

#[test]
fn controls_and_adapter_fail_closed() {
    let t = lab();
    let d = t.path();
    pinned(d, "sender", RECORDER);
    cli(d, &["learn", "--budget", "4", "sender", "unix"], true);
    let db = Connection::open(d.join("state/induce.sqlite3")).unwrap();
    let replay = ["learn", "--observations", "1", "sender"];
    for option in ["--seed", "--budget", "--from"] {
        assert!(cli(
            d,
            &["learn", "--observations", "1", option, "1", "sender"],
            false
        )
        .contains("without a world"));
    }
    assert!(cli(
        d,
        &["learn", "--observations", "1", "sender", "unix"],
        false
    )
    .contains("without a world"));
    db.execute("UPDATE runs SET memory=x'00' WHERE id=1", [])
        .unwrap();
    let failed = cli(d, &replay, false);
    assert!(
        failed.contains("Program identical, memory different"),
        "{failed}"
    );
    assert_eq!(
        db.query_row("SELECT status FROM runs WHERE id=2", [], |r| r
            .get::<_, String>(0))
            .unwrap(),
        "failed"
    );
    db.execute("UPDATE runs SET student='changed' WHERE id=1", [])
        .unwrap();
    assert!(cli(d, &replay, false).contains("Program different"));
    fs::write(d.join("learners/sender.rs"), format!("{RECORDER}\n")).unwrap();
    assert!(cli(d, &replay, false).contains("different learner revision"));
    let alternate = RECORDER.replace("push(255)", "push(42)");
    fs::write(d.join("learners/plain.rs"), &alternate).unwrap();
    assert!(cli(d, &["learn", "--observations", "1", "plain"], false).contains("ask differs"));
    pinned(
        d,
        "early",
        &alternate.replace("take(query_budget())", "take(1)"),
    );
    assert!(cli(d, &["learn", "--observations", "1", "early"], false).contains("consumed 1 of 4"));
    pinned(
        d,
        "swapped",
        &alternate.replace("e.into_iter()", "e.into_iter().rev()"),
    );
    assert!(cli(d, &["learn", "--observations", "1", "swapped"], false)
        .contains("different executable"));
}

#[test]
fn native_pairs_include_rejections_and_use_recorded_command() {
    let t = lab();
    let d = t.path();
    let src = RECORDER.replace(
        "let y = ask(x.clone());",
        "if x.argv[0]==\"ls\" { x.argv[0]=\"missing\".into(); } let (x,y) = observe_pair(x);",
    );
    fs::write(d.join("learners/native.rs"), &src).unwrap();
    fs::write(
        d.join("learners/reverse.rs"),
        src.replace("e.into_iter()", "e.into_iter().rev()"),
    )
    .unwrap();
    cli(d, &["learn", "--budget", "4", "native", "unix"], true);
    let output = cli(d, &["learn", "--observations", "1", "reverse"], true);
    assert!(output.contains("1 rejected"), "{output}");
    let db = Connection::open(d.join("state/induce.sqlite3")).unwrap();
    assert!(db
        .query_row(
            "SELECT a.memory=b.memory FROM runs a,runs b WHERE a.id=1 AND b.id=2",
            [],
            |r| r.get::<_, bool>(0)
        )
        .unwrap());
    db.execute(
        "UPDATE commands SET spec=json_set(spec,'$.isolated',json('true')), isolated=1 WHERE run=1",
        [],
    )
    .unwrap();
    assert!(
        cli(d, &["learn", "--observations", "1", "native"], false).contains("requires isolation")
    );
}

#[test]
fn cross_controls_precede_swaps_and_grade_only_common_inputs() {
    let t = lab();
    let d = t.path();
    // Only the left learner sees the first exam input during training.
    fs::write(
        d.join("unix/exam.json"),
        r#"[{"argv":["cat"],"stdin":"one"},{"argv":["cat"],"stdin":"three"}]"#,
    )
    .unwrap();
    for (name, word) in [("left", "one"), ("right", "two")] {
        let src = RECORDER
            .replace(
                "x.stdin.push(255);",
                &format!("x.argv=vec![\"cat\".into()]; x.stdin=b\"{word}\".to_vec();"),
            )
            .replace("x.files.insert(\"binary\".into(),vec![0,255]);", "")
            .replace(
                "fn run(_:Input)->Output{Output::default()}",
                "fn run(i:Input)->Output{Output{stdout:i.stdin,files:i.files,..Output::default()}}",
            );
        pinned(d, name, &src);
        cli(
            d,
            &["learn", "--fresh", "--budget", "1", name, "unix"],
            true,
        );
    }
    let output = cli(d, &["cross", "1", "2"], true);
    println!("{output}");
    assert_eq!(output.matches("Control passed").count(), 2);
    assert_eq!(output.matches("1/1").count(), 4);
    assert!(cli(d, &["inspect", "4"], true).contains("2/2 exact"));
    let db = Connection::open(d.join("state/induce.sqlite3")).unwrap();
    db.execute("UPDATE runs SET memory=x'00' WHERE id=2", [])
        .unwrap();
    assert!(cli(d, &["cross", "1", "2"], false).contains("memory different"));
    assert_eq!(
        db.query_row("SELECT count(*) FROM grades", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        4
    );
    assert_eq!(
        db.query_row(
            "SELECT count(*) FROM observations WHERE NOT control",
            [],
            |row| row.get::<_, i64>(0)
        )
        .unwrap(),
        2
    );
}

#[test]
fn a_control_retains_the_original_budget_when_training_stopped_early() {
    let t = lab();
    let d = t.path();
    pinned(
        d,
        "early",
        &RECORDER.replace("take(query_budget())", "take(1)"),
    );
    cli(d, &["learn", "--fresh", "early", "unix"], true);
    let output = cli(d, &["learn", "--observations", "1", "early"], true);
    assert!(output.contains("byte-identical"), "{output}");
    assert!(cli(d, &["inspect", "2", "--details"], true).contains("1/64 requests used"));
    pinned(d, "longer", RECORDER);
    assert!(cli(d, &["learn", "--observations", "1", "longer"], false)
        .contains("run 1 contains only 1 observation"));
}
