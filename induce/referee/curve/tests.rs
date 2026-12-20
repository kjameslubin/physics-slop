use super::*;
use report::{common_mask, result, ResultAt::*};

fn plan() -> Plan {
    serde_json::from_str(include_str!("plan.json")).unwrap()
}
fn trial(id: i64, cap: usize, calls: usize, hits: usize) -> Trial {
    Trial {
        id,
        cap,
        cost: Cost {
            calls,
            bytes: calls * 5,
            ms: 5,
        },
        steps: (0..10).map(|i| Some(i < hits)).collect(),
    }
}

#[test]
fn no_training_on_targets_or_repeated_skills() {
    let mut p = plan();
    p.validate_split().unwrap();
    p.histories.get_mut("early").unwrap()[1] = p.targets[0].clone();
    assert!(p.validate_split().is_err());
    let mut p = plan();
    p.histories.get_mut("late").unwrap()[3] = p.histories["late"][0].clone();
    assert!(p.validate_split().is_err());
}

#[test]
fn failed_skills_stay_in_history_but_only_passes_unlock_targets() {
    let mut p = plan();
    p.budgets = vec![0, 4];
    p.checkpoints = vec![0, 2, 4];
    let exp = Experiment {
        plan: &p,
        targets: p.targets.iter().collect(),
        through: 4,
        details: false,
    };
    let mut parents = Vec::new();
    let mut next = 0;
    let mut target_id = 1000;
    let rows = exp
        .collect(|w, parent, b| {
            if p.targets.iter().any(|t| t == w) {
                target_id += 1;
                parents.push(parent);
                return Ok(Some(trial(target_id, b, b, 10)));
            }
            next += 1;
            let within = (next - 1) % 5;
            assert_eq!(parent, if within == 0 { None } else { Some(next - 1) });
            assert_eq!(b, p.training_budget);
            Ok(Some(trial(next, b, 3, if within == 1 { 8 } else { 9 })))
        })
        .unwrap();
    assert_eq!(rows.len(), 5);
    assert_eq!(
        parents,
        [None, Some(3), Some(5), Some(8), Some(10)]
            .into_iter()
            .flat_map(|id| [id; 6])
            .collect::<Vec<_>>()
    );
    assert_eq!((rows[1].passed, rows[1].attempts), (2, 3));
    assert_eq!(
        rows[1].cost,
        Cost {
            calls: 9,
            bytes: 45,
            ms: 15
        }
    );
    assert_eq!(rows[4].cost.calls, 15);
    assert_eq!(next, 10);
}

#[test]
fn no_passes_never_fabricate_a_checkpoint() {
    let p = plan();
    let exp = Experiment {
        plan: &p,
        targets: vec![&p.targets[0]],
        through: 2,
        details: false,
    };
    let mut id = 0;
    let rows = exp
        .collect(|w, _, b| {
            if w == p.targets[0] {
                return Ok(None);
            }
            id += 1;
            let mut t = trial(id, b, 0, 10);
            t.steps.fill(None);
            Ok(Some(t))
        })
        .unwrap();
    assert_eq!(id, 32);
    assert_eq!(rows.len(), 1);
}

#[test]
fn shared_mask_spans_histories_and_budgets() {
    let mut p = plan();
    p.budgets = vec![0, 8];
    let target = &p.targets[0];
    let exp = Experiment {
        plan: &p,
        targets: vec![target],
        through: 2,
        details: false,
    };
    let mut id = 0;
    let rows = exp
        .collect(|w, prev, b| {
            id += 1;
            let mut t = trial(id, b, b, 10);
            if w == target {
                t.steps[usize::from(prev.is_some()) + usize::from(b == 8) * 2] = None;
            }
            Ok(Some(t))
        })
        .unwrap();
    let mask = common_mask(&rows, target);
    assert_eq!(mask, BTreeSet::from([0, 1, 2, 3]));
    for row in rows {
        for t in &row.targets[target] {
            assert_eq!(t.score(&mask), (6, 6));
        }
    }
}

#[test]
fn use_observed_calls_flag_regressions_and_keep_zero_query_passes() {
    let mut ts = vec![
        trial(1, 0, 0, 0),
        trial(2, 4, 4, 9),
        trial(3, 8, 2, 10),
        trial(4, 16, 12, 8),
    ];
    let budgets = [0, 4, 8, 16];
    let mask = BTreeSet::new();
    assert_eq!(result(&ts, &mask, &budgets, 90), Hit(&ts[2], true));
    ts[0] = trial(1, 0, 0, 10);
    assert_eq!(result(&ts, &mask, &budgets, 90), Hit(&ts[0], true));
}

#[test]
fn incomplete_missing_and_no_common_cases_are_different() {
    let ts = [trial(1, 0, 0, 0), trial(2, 4, 4, 8)];
    let budgets = [0, 4];
    let mask = BTreeSet::new();
    assert_eq!(result(&ts[..1], &mask, &budgets, 90), Pending(1));
    assert_eq!(result(&ts, &mask, &budgets, 90), Miss);
    assert_eq!(result(&ts, &(0..10).collect(), &budgets, 90), Empty);
}

#[test]
fn fixed_histories_measure_every_arm_even_after_misses() {
    let p = Plan::load(true).unwrap();
    assert_eq!(p.budgets, [0, 1, 2, 4, 6, 8, 16, 32, 64]);
    assert_eq!(p.targets, ["nurva"]);
    let exp = Experiment {
        plan: &p,
        targets: p.targets.iter().collect(),
        through: 0,
        details: false,
    };
    let mut trials = BTreeSet::new();
    let rows = exp
        .collect(|w, parent, cap| {
            if w == "nurva" {
                assert!(trials.insert((parent, cap)));
                return Ok(Some(trial(1000 + trials.len() as i64, cap, cap, 10)));
            }
            assert_eq!(cap, 32);
            let id = match (w, parent) {
                ("zemri", None) => 1,
                ("povek", None) => 2,
                ("povek", Some(1)) => 3,
                ("vustra", None) => 4,
                ("norix", Some(4)) => 5,
                _ => panic!("unexpected teacher or parent"),
            };
            Ok(Some(trial(id, cap, 7, 0)))
        })
        .unwrap();
    let arms: Vec<_> = rows
        .iter()
        .map(|r| (r.history.as_str(), r.parent, r.cost.calls, r.passed))
        .collect();
    assert_eq!(
        arms,
        [
            ("fresh", None, 0, 0),
            ("A", Some(1), 7, 0),
            ("B", Some(2), 7, 0),
            ("A+B", Some(3), 14, 0),
            ("control", Some(5), 14, 0)
        ]
    );
    assert_eq!(trials.len(), 45);
    for row in rows {
        assert!(row.targets["nurva"]
            .iter()
            .map(|t| t.cap)
            .eq(p.budgets.iter().copied()));
    }
}

#[test]
fn fixed_histories_require_complete_distinct_paths_without_target_overlap() {
    let mut p = Plan::load(true).unwrap();
    for path in [vec![], vec!["zemri"], vec!["nurva"], vec!["povek", "povek"]] {
        p.histories.insert(
            "control".to_string(),
            path.into_iter().map(String::from).collect(),
        );
        assert!(p.validate_split().is_err());
    }
}

#[test]
fn masked_teachers_match_a_byte_recurrence_on_disjoint_exams() {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    fn invoke(exe: &str, input: &str, args: &[&str]) -> std::process::Output {
        let mut child = Command::new(exe)
            .args(args)
            .env_clear()
            .env("LC_ALL", "C")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }
    fn read_cases(dir: &str, file: &str) -> Vec<serde_json::Value> {
        serde_json::from_slice(&fs::read(format!("{dir}/{file}.json")).unwrap()).unwrap()
    }
    let p = Plan::load(true).unwrap();
    let starters = read_cases("worlds/loops", "starters");
    let mut used = BTreeSet::new();
    for row in starters
        .iter()
        .chain(read_cases("worlds/loops", "exam").iter())
    {
        used.insert(row["stdin"].as_str().unwrap().to_owned());
    }
    for (mode, world) in ["zemri", "povek", "nurva"].iter().enumerate() {
        let w = &p.worlds[*world];
        let exe = format!("{}/bin/{}", w.folder, w.command);
        let inputs = read_cases(&w.folder, "starters");
        let exam = read_cases(&w.folder, "exam");
        assert_eq!((inputs.len(), exam.len()), (6, 96));
        let mut bins = [0; 4];
        for (i, row) in inputs.iter().chain(&exam).enumerate() {
            assert_eq!(row["argv"], serde_json::json!([world]));
            let s = row["stdin"].as_str().unwrap();
            let [n, mut x, mut d]: [u8; 3] = s
                .split_ascii_whitespace()
                .map(|v| v.parse().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            if i < inputs.len() {
                assert_eq!(starters[i]["stdin"], s);
            } else {
                assert!(used.insert(s.to_owned()));
                bins[match n {
                    0..=5 => 0,
                    6..=16 => 1,
                    17..=64 => 2,
                    _ => 3,
                }] += 1;
            }
            let mut expected = String::new();
            for j in 0..n {
                expected.push_str(&x.to_string());
                expected.push(if j + 1 == n { '\n' } else { ' ' });
                if mode > 0 {
                    x = x.wrapping_add(d);
                }
                if mode == 2 {
                    d = d.wrapping_add(1);
                }
            }
            let out = invoke(&exe, s, &[]);
            assert!(out.status.success() && out.stderr.is_empty());
            assert_eq!(out.stdout, expected.as_bytes(), "{world} {s}");
        }
        assert_eq!(bins, [24; 4]);
        for (input, args) in [
            ("1 2", &[][..]),
            ("3 256 1", &[][..]),
            ("3 2 1", &["a"][..]),
        ] {
            let out = invoke(&exe, input, args);
            assert_eq!(out.status.code(), Some(2));
            assert!(out.stdout.is_empty() && out.stderr.is_empty());
        }
    }
}
