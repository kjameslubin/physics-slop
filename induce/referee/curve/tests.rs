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
