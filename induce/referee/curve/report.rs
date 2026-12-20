use super::{color, Checkpoint, Cost, Experiment, Trial};
use std::collections::BTreeSet;

pub(super) fn common_mask(rows: &[Checkpoint], target: &str) -> BTreeSet<usize> {
    let mut excluded = BTreeSet::new();
    for row in rows {
        for t in &row.targets[target] {
            for (i, s) in t.steps.iter().enumerate() {
                if s.is_none() {
                    excluded.insert(i);
                }
            }
        }
    }
    excluded
}

#[derive(Debug, PartialEq)]
pub(super) enum ResultAt<'a> {
    Pending(usize),
    Empty,
    Miss,
    Hit(&'a Trial, bool),
}

pub(super) fn result<'a>(
    trials: &'a [Trial],
    excluded: &BTreeSet<usize>,
    budgets: &[usize],
    threshold: usize,
) -> ResultAt<'a> {
    if !trials.iter().map(|t| t.cap).eq(budgets.iter().copied()) {
        return ResultAt::Pending(trials.len());
    }
    let mut best: Option<&Trial> = None;
    let mut regression = false;
    for t in trials {
        let (hits, n) = t.score(excluded);
        if n == 0 {
            return ResultAt::Empty;
        }
        if 100 * hits >= threshold * n {
            if best.is_none_or(|b| t.cost.calls < b.cost.calls) {
                best = Some(t)
            }
        } else if best.is_some() {
            regression = true
        }
    }
    best.map_or(ResultAt::Miss, |t| ResultAt::Hit(t, regression))
}

pub fn print(exp: &Experiment, rows: &[Checkpoint]) {
    let p = exp.plan;
    let masks: Vec<_> = exp.targets.iter().map(|w| common_mask(rows, w)).collect();
    if p.fixed() {
        let mut regressed = false;
        for (w, mask) in exp.targets.iter().zip(&masks) {
            let n = p.worlds[*w].cases - mask.len();
            println!("  {w}   ·   matches out of {n} common new inputs at each call limit");
            let limits = p
                .budgets
                .iter()
                .map(|b| format!("{b:>5}"))
                .collect::<String>();
            println!(
                "{}",
                color::cyan(format!(
                    "  History   {limits}    Calls   Saved   Prior calls"
                ))
            );
            let mut baseline = None;
            for row in rows {
                print!("  {:<10}", row.history);
                for cap in &p.budgets {
                    let cell = match row.targets[*w].iter().find(|t| t.cap == *cap) {
                        Some(t) if n > 0 => {
                            let (hits, _) = t.score(mask);
                            let count = format!("{hits:>5}");
                            if 100 * hits >= n * p.pass_percent {
                                color::good(count)
                            } else {
                                count
                            }
                        }
                        _ => "    –".to_string(),
                    };
                    print!("{cell}");
                }
                let (calls, saved) =
                    match result(&row.targets[*w], mask, &p.budgets, p.pass_percent) {
                        ResultAt::Hit(t, drop) => {
                            regressed |= drop;
                            let calls = t.cost.calls as i64;
                            let saved = baseline.map(|base: i64| format!("{:+}", base - calls));
                            if row.parent.is_none() {
                                baseline = Some(calls);
                            }
                            (format!("{calls}{}", if drop { "*" } else { "" }), saved)
                        }
                        ResultAt::Pending(_) => ("pending".to_owned(), None),
                        ResultAt::Miss => ("miss".to_owned(), None),
                        ResultAt::Empty => ("none".to_owned(), None),
                    };
                println!(
                    "  {calls:>7}{:>8}{:>14}",
                    saved.as_deref().unwrap_or("–"),
                    row.cost.calls
                );
            }
            println!(
                "  Each limit restarts from that row's memory. Calls = fewest actual calls to pass."
            );
        }
        println!("  Saved = fresh calls minus current calls. Prior calls cover earlier tasks.");
        if regressed {
            println!("  * A higher limit failed after a pass.");
        }
        if !exp.details {
            println!("  Add --details for training grades and run IDs.");
            return;
        }
    } else {
        cumulative(exp, rows, &masks);
        if !exp.details {
            return;
        }
    }
    details(exp, rows, &masks);
}

fn cumulative(exp: &Experiment, rows: &[Checkpoint], masks: &[BTreeSet<usize>]) {
    let p = exp.plan;
    println!("  Minimum observed calls per target. Totals require every target to pass.");
    println!(
        "  Common cases   {}",
        exp.targets
            .iter()
            .zip(masks)
            .map(|(w, m)| format!("{w} {}", p.worlds[*w].cases - m.len()))
            .collect::<Vec<_>>()
            .join("   ")
    );
    let names = exp
        .targets
        .iter()
        .map(|w| format!("{w:>9}"))
        .collect::<String>();
    println!(
        "{}",
        color::cyan(format!(
            "  History  Passed  Tried{names}    Calls   Saved    Reply B   Learn ms"
        ))
    );
    let mut baseline = None;
    let mut regressed = false;
    for row in rows {
        let trials: usize = exp.targets.iter().map(|w| row.targets[*w].len()).sum();
        let mut total = Some(Cost::default());
        print!("  {:<8} {:>6} {:>6}", row.history, row.passed, row.attempts);
        for (w, mask) in exp.targets.iter().zip(masks) {
            let cell = match result(&row.targets[*w], mask, &p.budgets, p.pass_percent) {
                ResultAt::Hit(t, drop) => {
                    if let Some(sum) = &mut total {
                        *sum += t.cost
                    }
                    regressed |= drop;
                    let calls = format!("{}{}", t.cost.calls, if drop { "*" } else { "" });
                    color::good(format!("{calls:>9}"))
                }
                ResultAt::Pending(n) => {
                    total = None;
                    let progress = format!("{n} of {}", p.budgets.len());
                    color::warn(format!("{progress:>9}"))
                }
                ResultAt::Empty => {
                    total = None;
                    color::warn("     none")
                }
                ResultAt::Miss => {
                    total = None;
                    color::bad("     miss")
                }
            };
            print!("{cell}");
        }
        if row.passed == 0 {
            baseline = total
        }
        if let Some(t) = total {
            let saved = match baseline {
                Some(b) if row.passed > 0 => format!("{:+}", b.calls as i64 - t.calls as i64),
                _ => "—".to_owned(),
            };
            println!(" {:>8} {saved:>7} {:>10} {:>10}", t.calls, t.bytes, t.ms);
        } else if trials < exp.targets.len() * p.budgets.len() {
            println!("    pending");
        } else {
            println!("    incomplete")
        }
    }
    println!("  Saved = fresh calls minus current calls. Reply B counts decoded bytes.");
    if rows
        .iter()
        .any(|r| r.targets.values().any(|v| v.len() < p.budgets.len()))
    {
        println!("  Pending cells show how many query limits have been graded.");
    }
    println!("  miss = below threshold at every budget. none = no common novel cases.");
    if regressed {
        println!("  * A higher budget fell below the threshold again.")
    }
    if !exp.details {
        println!("  Add --details for run IDs, prior costs and scores at each budget.");
    }
}

fn details(exp: &Experiment, rows: &[Checkpoint], masks: &[BTreeSet<usize>]) {
    let p = exp.plan;
    for row in rows {
        let parent = row.parent.map_or("empty".to_owned(), |n| format!("#{n}"));
        println!(
            "\n{}   memory {parent}   prior cost {} calls, {} B, {} ms",
            color::bold(format!("{} · {} passed", row.history, row.passed)),
            row.cost.calls,
            row.cost.bytes,
            row.cost.ms
        );
        println!("  Target     Run      Limit   Calls    Exact   Reply B   Learn ms");
        for (w, mask) in exp.targets.iter().zip(masks) {
            let ts = &row.targets[*w];
            let best = result(ts, mask, &p.budgets, p.pass_percent);
            for t in ts {
                let (hits, n) = t.score(mask);
                let marker = if matches!(best,ResultAt::Hit(b,_) if b.id==t.id) {
                    color::good("  selected")
                } else {
                    String::new()
                };
                println!(
                    "  {w:<10} #{:<7} {:>5} {:>7} {:>8} {:>9} {:>10}{marker}",
                    t.id,
                    t.cap,
                    t.cost.calls,
                    format!("{hits}/{n}"),
                    t.cost.bytes,
                    t.cost.ms
                );
            }
        }
    }
}
