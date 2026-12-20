// Deliberately tiny protocol fixtures. No learning claims depend on these.
mod support;
use rusqlite::Connection;
use std::{fs, os::unix::fs::PermissionsExt};
use support::cli;
use support::{check, command};
use tempfile::TempDir;

const COPY: &str = r#"fn learn(e:Vec<Input>,ask:&mut dyn FnMut(Input)->Output,mut m:Vec<u8>,_:u64)->Submission{
    for v in e.into_iter().take(1) {let _=ask(v);}
    m.push(1);
    Submission{source:"fn run(i:Input)->Output{Output{stdout:i.stdin,files:i.files,..Output::default()}}".to_string(),memory:m}
}"#;
fn lab() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    for sub in ["learners", "w/bin", "w/files/sub"] {
        fs::create_dir_all(d.join(sub)).unwrap();
    }
    fs::write(d.join("learners/copy.rs"), COPY).unwrap();
    fs::write(d.join("w/files/sub/in"), [0, 255, 10]).unwrap();
    fs::write(
        d.join("w/starters.json"),
        r#"[{"stdin":"old"},{"stdin":"unqueried"}]"#,
    )
    .unwrap();
    fs::write(
        d.join("w/exam.json"),
        r#"[{"stdin":"old"},{"stdin":"unqueried"},{"stdin":"new"}]"#,
    )
    .unwrap();
    let teacher = d.join("w/bin/echoer");
    fs::write(&teacher, "#!/bin/sh\n[ ! -e exam.json ] && [ ! -e starters.json ] && [ -f sub/in ] && [ \"$2\" = 'one argument' ] || exit 9\n/bin/cat\n").unwrap();
    fs::set_permissions(&teacher, fs::Permissions::from_mode(0o700)).unwrap();
    dir
}

#[test]
fn public_name_applies_only_to_teacher_stderr_in_learn_test_and_compare() {
    let t = lab();
    let d = t.path();
    let teacher = d.join("echoer");
    fs::rename(d.join("w/bin/echoer"), &teacher).unwrap();
    fs::write(
        &teacher,
        r#"#!/bin/sh
printf '%s: error\nusage: echoer X\n' "$0" >&2
printf echoer
printf echoer > result
exit 7
"#,
    )
    .unwrap();
    std::os::unix::fs::symlink(&teacher, d.join("w/bin/mask")).unwrap();
    fs::write(d.join("w/starters.json"), r#"[{"argv":["mask","old"]}]"#).unwrap();
    fs::write(d.join("w/exam.json"), r#"[{"argv":["mask","new"]}]"#).unwrap();
    fs::write(
        d.join("learners/probe.rs"),
        r#"
    fn learn(e:Vec<Input>,ask:&mut dyn FnMut(Input)->Output,_:Vec<u8>,_:u64)->Submission{
        let o = ask(e[0].clone());
        assert_eq!(o.stderr, b"mask: error\nusage: mask X\n");
        assert_eq!(o.stdout, b"echoer");
        assert_eq!(o.files["result"], b"echoer");
        assert_eq!(o.exit_code, 7);
        let source = format!("fn run(_:Input)->Output{{Output::parse({:?}).unwrap()}}", o.frame());
        Submission{source,memory:Vec::new()}
    }
    "#,
    )
    .unwrap();
    cli(d, &["learn", "probe", "w"], true);
    let score = cli(d, &["test", "1"], true);
    assert!(score.contains("1/1 exact"), "{score}");
    let comparison = cli(d, &["compare", "1", "mask other"], true);
    assert!(comparison.contains("Exact match"), "{comparison}");
}

#[test]
fn ancestral_overlap_is_specific_to_the_command_and_branch() {
    let temp = lab();
    let d = temp.path();
    let learn = |opts: &[&str], arg: &str| {
        let mut a = vec!["learn"];
        a.extend_from_slice(opts);
        a.extend(["copy", "w", "echoer", arg, "one argument"]);
        cli(d, &a, true)
    };
    let r = learn(&["--budget", "3", "--fresh"], "--details");
    assert!(r.contains("up to 3") && r.contains("test 1"), "{r}");
    fs::write(d.join("w/starters.json"), r#"[{"stdin":"different"}]"#).unwrap();
    learn(&["--fresh"], "--details");
    let r = learn(&["--from", "1"], "--details");
    assert!(r.contains("1 B from run 1"), "{r}");
    let scores = cli(d, &["test", "3"], true);
    assert!(
        scores.contains("1/1 exact") && scores.contains("2 exam inputs seen"),
        "{scores}"
    );
    let other = learn(&["--from", "3"], "--another");
    assert!(other.contains("2 B from run 3"));
    for run in ["2", "4"] {
        let scores = cli(d, &["test", run], true);
        assert!(scores.contains("3/3 exact"), "{scores}");
    }
    assert!(cli(d, &["history"], true).contains("echoer --details"));
    let info = cli(d, &["inspect", "1", "--details"], true);
    assert!(info.contains("1/3 requests used"), "{info}");
    assert!(
        cli(d, &["learn", "--from", "123", "copy", "w", "cat"], false)
            .contains("same learner revision")
    );
    assert!(cli(
        d,
        &["learn", "--from", "1", "--fresh", "copy", "w", "cat"],
        false
    )
    .contains("choose"));
}
#[test]
fn prediction_needs_no_original_files_or_teacher() {
    let temp = lab();
    let d = temp.path();
    cli(
        d,
        &["learn", "copy", "w", "echoer", "a", "one argument"],
        true,
    );
    assert!(cli(d, &["compare", "1", "try me"], true).contains("Exact match"));
    fs::write(d.join("w/files/sub/in"), b"changed").unwrap();
    assert!(cli(d, &["test", "1"], false).contains("world files changed"));
    fs::write(d.join("w/files/sub/in"), [0, 255, 10]).unwrap();
    fs::write(d.join("w/bin/echoer"), "#!/bin/sh\nexit 0\n").unwrap();
    assert!(cli(d, &["test", "1"], false).contains("executable changed"));
    fs::rename(d.join("w"), d.join("gone")).unwrap();
    let s = cli(d, &["predict", "1", "try me"], true);
    assert!(
        s.contains("returned try me") && !s.contains("Exact match"),
        "{s}"
    );
    cli(d, &["compare", "1", "try me"], false);
}

#[test]
fn general_file_snapshots_and_limits() {
    let temp = lab();
    let d = temp.path();
    fs::write(
        d.join("w/bin/echoer"),
        "#!/bin/sh\n/bin/cat sub/in\n/bin/mkdir -p out\n/bin/cat > out/a\n/bin/rm sub/in\n",
    )
    .unwrap();
    cli(d, &["learn", "copy", "w", "echoer"], true);
    let s = cli(d, &["compare", "1", "hello"], true);
    assert!(
        s.contains("created out/a (5 bytes)") && s.contains("removed sub/in"),
        "{s}"
    );
    assert_eq!(fs::read(d.join("w/files/sub/in")).unwrap(), [0, 255, 10]);
    assert!(!d.join("w/files/out").exists());
    fs::write(
        d.join("w/starters.json"),
        r#"[{"stdin":"a","files":{"../out":"bad"}}]"#,
    )
    .unwrap();
    assert!(cli(d, &["learn", "copy", "w", "cat"], false).contains("traversal"));
    fs::write(d.join("w/starters.json"), r#"[{"stdin":"a"}]"#).unwrap();
    std::os::unix::fs::symlink("../../exam.json", d.join("w/files/sub/bad")).unwrap();
    assert!(cli(d, &["learn", "copy", "w", "cat"], false).contains("links"));
}
#[test]
fn invalid_result_file_is_rejected_only_in_practice() {
    let t = lab();
    let d = t.path();
    fs::write(
        d.join("w/bin/echoer"),
        "#!/bin/sh\nif [ \"$(/bin/cat)\" = old ]; then printf x > 'bad\nname'; else exit 7; fi\n",
    )
    .unwrap();
    fs::write(d.join("learners/observe.rs"),r#"
    fn learn(x:Vec<Input>,ask:&mut dyn FnMut(Input)->Output,_:Vec<u8>,_:u64)->Submission{
        let a=ask(x[0].clone());
        assert_eq!(a.exit_code,-1);
        assert_eq!(a.files,x[0].files);
        assert!(String::from_utf8(a.stderr).unwrap().contains("control"));
        assert_eq!(ask(x[1].clone()).exit_code,7);
        Submission{memory:vec![],source:"fn run(i:Input)->Output{Output{exit_code:7,files:i.files,..Output::default()}}".into()}
    }
    "#).unwrap();
    let trace = cli(
        d,
        &["learn", "--budget", "2", "observe", "w", "echoer"],
        true,
    );
    assert!(
        trace.contains("1 rejected") && trace.contains("1 nonzero"),
        "{trace}"
    );
    assert!(cli(d, &["inspect", "1", "2"], true).contains("Exact match"));
    assert!(cli(d, &["compare", "1", "old"], false).contains("control characters"));
    assert!(cli(d, &["test", "1"], false).contains("control characters"));
}

#[test]
fn learner_seconds_are_enforced_and_saved_for_existing_databases() {
    let t = lab();
    let d = t.path();
    fs::create_dir(d.join("state")).unwrap();
    let db = Connection::open(d.join("state/induce.sqlite3")).unwrap();
    db.execute_batch("CREATE TABLE commands(run INTEGER PRIMARY KEY, spec TEXT NOT NULL,
        identity TEXT NOT NULL, snapshot TEXT NOT NULL, budget INTEGER NOT NULL, isolated INTEGER NOT NULL);
        INSERT INTO commands VALUES(99,'{}','','',64,1);").unwrap();
    for value in ["0", "-1", "2.5"] {
        assert!(
            cli(d, &["learn", "--seconds", value, "copy", "w", "cat"], false).contains("--seconds")
        );
    }
    fs::write(d.join("learners/spin.rs"),"fn learn(_:Vec<Input>,_:&mut dyn FnMut(Input)->Output,_:Vec<u8>,_:u64)->Submission{loop{}}").unwrap();
    let failure = cli(d, &["learn", "--seconds", "1", "spin", "w", "cat"], false);
    assert!(failure.contains("worker exceeded 1s"), "{failure}");
    assert!(cli(d, &["inspect", "1", "--details"], true).contains("1s learning limit"));
    cli(d, &["learn", "copy", "w", "cat"], true);
    let seconds: Vec<u32> = db
        .prepare("SELECT seconds FROM commands ORDER BY run")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(seconds, [1, 90, 90]);
}

#[test]
fn configured_budget_is_enforced_by_the_harness() {
    let temp = lab();
    let d = temp.path();
    fs::write(
        d.join("learners/double.rs"),
        COPY.replace("take(1)", "take(2)"),
    )
    .unwrap();
    let s = cli(d, &["learn", "--budget", "1", "double", "w", "cat"], false);
    assert!(s.contains("Limit is 1."), "{s}");
    assert!(cli(d, &["inspect", "1"], true).contains("1/1 requests used"));
    let s = cli(d, &["learn", "--budget", "2", "double", "w", "cat"], true);
    assert!(s.contains("2 requests, 0 nonzero"), "{s}");
}

#[test]
fn runtime_is_isolated_by_default_or_stops_before_learning() {
    let temp = lab();
    let d = temp.path();
    let r = command(d, &["learn", "copy", "w", "cat"]);
    let db = Connection::open(d.join("state/induce.sqlite3")).unwrap();
    if r.status.success() {
        let flag: bool = db
            .query_row("SELECT isolated FROM commands WHERE run=1", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert!(flag);
        let test = ["test", "1"];
        assert!(check(command(d, &test), &test, true).contains("1/1 exact"));
        let exam = d.join("w/exam.json");
        let ask = [
            "learn",
            "--isolated",
            "copy",
            "w",
            "cat",
            exam.to_str().unwrap(),
        ];
        assert!(check(command(d, &ask), &ask, true).contains("1 nonzero exit"));
    } else {
        let err = String::from_utf8_lossy(&r.stderr);
        assert!(
            err.contains("isolation unavailable") || err.contains("cannot start macOS sandbox"),
            "{err}"
        );
        assert_eq!(
            db.query_row("SELECT count(*) FROM runs", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            0
        );
        for args in [
            &["learn", "copy", "upper"][..],
            &["learn", "--isolated", "copy", "w", "cat"],
        ] {
            let s = check(command(d, args), args, false);
            assert!(
                s.contains("sandbox") || s.contains("isolation unavailable"),
                "{s}"
            );
        }
        assert_eq!(
            db.query_row("SELECT count(*) FROM runs", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            0
        );
    }
}

#[test]
fn isolation_does_not_depend_on_an_older_runs_mode() {
    let temp = lab();
    let d = temp.path();
    let s = cli(d, &["learn", "copy", "w", "cat"], true);
    assert!(s.contains("no OS sandbox"), "{s}");
    for args in [
        &["predict", "1", "new"][..],
        &["compare", "1", "new"],
        &["inspect", "1", "1"],
        &["test", "1"],
    ] {
        let r = command(d, args);
        if r.status.success() {
            assert!(!String::from_utf8_lossy(&r.stdout).contains("no OS sandbox"));
        } else {
            let s = String::from_utf8_lossy(&r.stderr);
            assert!(
                s.contains("isolation unavailable") || s.contains("cannot start macOS sandbox"),
                "{s}"
            );
        }
    }
    // Simulate the stored policy to check downgrade rejection even on hosts
    // that do not permit starting a nested sandbox.
    let db = Connection::open(d.join("state/induce.sqlite3")).unwrap();
    db.execute(
        r#"UPDATE commands SET isolated=1,spec=replace(spec,'"isolated":false','"isolated":true')"#,
        [],
    )
    .unwrap();
    for args in [
        &["test", "1"][..],
        &["predict", "1", "new"],
        &["compare", "1", "new"],
        &["inspect", "1", "1"],
    ] {
        let s = cli(d, args, false);
        assert!(s.contains("this run requires isolation"), "{s}");
    }
    assert!(cli(d, &["learn", "--isolated", "copy", "w", "cat"], false)
        .contains("conflicting isolation options"));
}

#[test]
fn loop_teacher_is_an_ordinary_executable() {
    let temp = lab();
    let d = temp.path();
    let teacher = d.join("w/bin/loops");
    fs::write(&teacher, include_bytes!("../worlds/loops/bin/loops")).unwrap();
    fs::set_permissions(&teacher, fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(
        d.join("w/starters.json"),
        include_bytes!("../worlds/loops/starters.json"),
    )
    .unwrap();
    for (mode, answer) in [("a", "4 4 4"), ("b", "4 6 8"), ("c", "4 6 9")] {
        cli(d, &["learn", "--fresh", "copy", "w", "loops", mode], true);
        let check = cli(d, &["compare", "copy", "3 4 2"], true);
        assert!(check.contains(&format!("returned {answer}")), "{check}");
    }
    let db = Connection::open(d.join("state/induce.sqlite3")).unwrap();
    let count: usize = db
        .query_row("SELECT count(*) FROM examples WHERE run=3", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(count, 6);
}

#[test]
fn old_predictions_use_the_saved_probe_only() {
    let temp = lab();
    let d = temp.path();
    fs::create_dir_all(d.join("worlds/upper")).unwrap();
    for name in ["starters.json", "exam.json"] {
        fs::copy(d.join("w").join(name), d.join("worlds/upper").join(name)).unwrap();
    }
    cli(d, &["learn", "copy", "upper"], true);
    let db = Connection::open(d.join("state/induce.sqlite3")).unwrap();
    db.execute_batch("DROP TABLE commands; DROP TABLE examples;")
        .unwrap();
    fs::rename(d.join("worlds"), d.join("gone")).unwrap();
    let result = cli(d, &["predict", "1", "new"], true);
    assert!(
        result.contains("practice #1") && result.contains("returned new"),
        "{result}"
    );
    cli(d, &["predict", "1", "new", "--starter", "1"], false);
}

#[test]
fn independent_executable_path_and_budget_above_64() {
    let temp = lab();
    let d = temp.path();
    fs::rename(d.join("w/bin/echoer"), d.join("external")).unwrap();
    fs::write(
        d.join("learners/many.rs"),
        COPY.replace(
            "e.into_iter().take(1)",
            "e.into_iter().cycle().take(query_budget())",
        ),
    )
    .unwrap();
    let out = cli(
        d,
        &[
            "learn",
            "--budget",
            "65",
            "many",
            "w",
            "./external",
            "--flag",
            "one argument",
        ],
        true,
    );
    assert!(out.contains("65 requests, 0 nonzero"), "{out}");
    let history = cli(d, &["inspect", "many", "--details"], true);
    assert!(history.contains("65/65 requests used"), "{history}");
}

#[test]
fn live_exam_and_answer_reads_are_outside_the_submission_api() {
    let temp = lab();
    let d = temp.path();
    fs::write(
        d.join("learners/read.rs"),
        r#"fn learn(){ let _=std::fs::read("exam.json"); }"#,
    )
    .unwrap();
    let out = cli(d, &["learn", "read", "w", "cat"], false);
    assert!(out.contains("unsupported identifier"), "{out}");
    fs::write(
        d.join("learners/badstudent.rs"),
        COPY.replace(
            "Output{stdout:i.stdin",
            "let _=std::process::Command::new(\\\"cat\\\"); Output{stdout:i.stdin",
        ),
    )
    .unwrap();
    let out = cli(d, &["learn", "badstudent", "w", "cat"], false);
    assert!(out.contains("unsupported identifier"), "{out}");
}

#[test]
fn check_has_no_learner_world_or_database() {
    let temp = tempfile::tempdir().unwrap();
    let out = command(temp.path(), &["check"]);
    assert!(!temp.path().join("state").exists());
    if out.status.success() {
        let message = String::from_utf8_lossy(&out.stdout);
        assert!(message.contains("Outside read denied"), "{message}");
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        // Only the host refusing nested activation (or lacking sandbox-exec)
        // may prevent the check. A malformed profile or dyld crash must fail.
        assert!(
            err.contains("sandbox_apply: Operation not permitted")
                || (!std::path::Path::new("/usr/bin/sandbox-exec").exists()
                    && err.contains("cannot start macOS sandbox")),
            "{err}"
        );
    }
}

#[test]
fn zero_budget_gives_starters_without_queries_or_implicit_memory() {
    let temp = lab();
    let d = temp.path();
    fs::write(
        d.join("learners/control.rs"),
        COPY.replace(
            "for v in e.into_iter().take(1)",
            r#"assert_eq!(e.len(),2);
           if query_budget()==0 {assert!(m.is_empty()); assert_eq!(e[1].stdin,b"unqueried");}
           for v in e.into_iter().take(query_budget())"#,
        ),
    )
    .unwrap();
    cli(d, &["learn", "--budget", "1", "control", "w", "cat"], true);
    let zero = cli(d, &["learn", "--budget", "0", "control", "w", "cat"], true);
    assert!(
        zero.contains("0 requests") && !zero.contains("First three"),
        "{zero}"
    );
    let db = Connection::open(d.join("state/induce.sqlite3")).unwrap();
    let stored:(usize,bool,usize,usize)=db.query_row(
        "SELECT budget,parent IS NULL,(SELECT count(*) FROM examples WHERE run=2),(SELECT count(*) FROM probes WHERE run=2)
        FROM commands JOIN runs ON id=run WHERE id=2",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).unwrap();
    assert_eq!(stored, (0, true, 2, 0));
    assert!(cli(d, &["test", "2"], true).contains("2 exam inputs seen"));
    assert!(cli(d, &["learn", "control", "w", "cat"], true).contains("from run 1"));
    for args in [
        ["learn", "--observations", "1", "--budget", "0", "control"],
        ["learn", "--budget", "0", "--observations", "1", "control"],
    ] {
        assert!(cli(d, &args, false).contains("without a world"));
    }
    for (name, call) in [("copy", "ask(v)"), ("pair", "observe_pair(v)")] {
        fs::write(
            d.join(format!("learners/{name}.rs")),
            COPY.replace("ask(v)", call),
        )
        .unwrap();
        let failure = cli(d, &["learn", "--budget", "0", name, "w", "cat"], false);
        assert!(failure.contains("Limit is 0."), "{failure}");
    }
    assert_eq!(
        db.query_row("SELECT count(*) FROM probes WHERE run>3", [], |r| r
            .get::<_, usize>(0))
            .unwrap(),
        0
    );
}

#[test]
fn collections_are_in_scope_for_both_submissions_without_queries() {
    let temp = lab();
    let d = temp.path();
    // Both compilations must resolve the same bare names and produce the same order.
    let helper = r#"
        fn ordered() -> Vec<u8> {
            let map = BTreeMap::from([(2, 20u8), (1, 10u8)]);
            let keys: BTreeSet<_> = map.keys().copied().collect();
            let mut queue: VecDeque<_> = keys.into_iter().collect();
            let mut heap: BinaryHeap<_> = map.values().copied().collect();
            vec![map[&queue.pop_front().unwrap()], heap.pop().unwrap()]
        }
    "#;
    let student = format!(
        "{helper} fn run(i:Input)->Output {{
        assert_eq!(ordered(),vec![10,20]);
        Output{{stdout:i.stdin,files:i.files,..Output::default()}}
    }}"
    );
    let learner = format!("{helper} fn learn(e:Vec<Input>,_:&mut dyn FnMut(Input)->Output,m:Vec<u8>,_:u64)->Submission{{
        assert_eq!(query_budget(),0);
        assert_eq!(e.len(),2);
        assert!(m.is_empty());
        assert_eq!(ordered(),vec![10,20]);
        Submission{{source:{student:?}.into(),memory:ordered()}}
    }}");
    fs::write(d.join("learners/ordered.rs"), learner).unwrap();
    let out = cli(d, &["learn", "--budget", "0", "ordered", "w", "cat"], true);
    assert!(out.contains("0 requests"), "{out}");
    let score = cli(d, &["test", "1"], true);
    assert!(score.contains("on 1 of 1 new inputs"), "{score}");
}

#[test]
fn diagnostics_use_the_same_novel_steps_and_saved_source_bytes() {
    let temp = lab();
    let d = temp.path();
    let student = r#"fn run(i:Input)->Output { assert!(!cfg!(debug_assertions)); /* λ */ Output{stdout:b"fixed".to_vec(),files:i.files,..Output::default()} }"#;
    let learner = format!(
        r#"fn learn(_:Vec<Input>,_:&mut dyn FnMut(Input)->Output,_:Vec<u8>,_:u64)->Submission{{
        assert!(!cfg!(debug_assertions));
        Submission{{source:{student:?}.into(),memory:vec![]}}
    }}"#
    );
    fs::write(d.join("learners/constant.rs"), &learner).unwrap();
    fs::write(
        d.join("w/bin/echoer"),
        r#"#!/bin/sh
v=$(/bin/cat)
case "$v" in
  write) printf x > extra ;;
  read) test -f extra || exit 7 ;;
  exit) printf exit; exit 9 ;;
  warn) printf w >&2 ;;
  both) printf w >&2; printf y > extra; v=fixed ;;
  change) printf z > extra; v=other ;;
esac
printf '%s' "$v"
"#,
    )
    .unwrap();
    fs::write(
        d.join("w/exam.json"),
        r#"[{"stdin":"old"},{"steps":["write","read"]},
        {"stdin":"warn"},{"stdin":"exit"},{"stdin":"fixed"},{"stdin":"both"},
        {"stdin":"change","boundary":true}]"#,
    )
    .unwrap();
    cli(
        d,
        &[
            "learn", "--fresh", "--budget", "0", "constant", "w", "echoer",
        ],
        true,
    );
    let sizes = format!(
        "learner {} bytes  ·  student {} bytes",
        learner.len(),
        student.len()
    );
    fs::remove_file(d.join("learners/constant.rs")).unwrap();
    let db = Connection::open(d.join("state/induce.sqlite3")).unwrap();
    let (total, runtime, compile): (i64, i64, i64) = db
        .query_row(
            "SELECT elapsed_ms,learner_ms,compile_ms FROM runs WHERE id=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert!(runtime >= 0 && compile > 0 && runtime + compile <= total);
    let timing = format!("{runtime} ms  ·  compilation {compile} ms");
    let untested = cli(d, &["inspect", "1"], true);
    assert!(
        untested.contains(&sizes) && untested.contains(&timing),
        "{untested}"
    );
    let result = cli(d, &["test", "1"], true);
    fs::rename(d.join("w"), d.join("gone")).unwrap();
    let saved = cli(d, &["inspect", "1"], true);
    println!("{result}{saved}");
    for text in [&result, &saved] {
        assert!(text.contains("on 1 of 7 new inputs"), "{text}");
        assert!(
            text.contains("exit 6/7  ·  stdout 2/7  ·  stderr 5/7  ·  files 4/7"),
            "{text}"
        );
        assert!(
            text.lines()
                .any(|l| l.contains("Identity baseline") && l.contains("2/7 exact")),
            "{text}"
        );
        assert!(text.contains(&sizes), "{text}");
        assert!(
            text.lines()
                .any(|line| line.contains("Learner runtime") && line.contains(&timing)),
            "{text}"
        );
    }
    // Simulate an older database. The saved mismatch fields are sufficient
    // for per-port counts, but the identity result cannot be reconstructed.
    db.execute_batch(
        "ALTER TABLE grades DROP COLUMN identity_ok;
        ALTER TABLE runs DROP COLUMN learner_ms;
        ALTER TABLE runs DROP COLUMN compile_ms;",
    )
    .unwrap();
    let legacy = cli(d, &["inspect", "1"], true);
    assert!(
        legacy.contains("Not recorded separately") && !legacy.contains(&timing),
        "{legacy}"
    );
    assert!(
        legacy.contains("stdout 2/7") && legacy.contains("Unavailable for this older test"),
        "{legacy}"
    );
}
