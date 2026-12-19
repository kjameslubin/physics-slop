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
