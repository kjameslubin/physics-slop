// Views never receive exam requests or answers. Examples come from practice.
use crate::{
    api::*,
    color::*,
    grade,
    store::{self, Run},
};
use anyhow::Result;
use rusqlite::Connection;
use std::collections::BTreeSet;

pub fn mode(isolated: bool) {
    if isolated {
        println!("  {}", cyan("Runtime isolated · compilation trusted"))
    } else {
        println!(
            "  {}",
            warn("Local run · no OS sandbox · reviewed code only")
        )
    }
}

fn request(i: &Input, max: usize) -> String {
    if i.argv.is_empty() {
        return preview(&i.stdin, max);
    }
    let cmd = i
        .argv
        .iter()
        .map(|s| {
            if !s.is_empty()
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-._/".contains(c))
            {
                s.clone()
            } else {
                format!("{s:?}")
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    if i.stdin.is_empty() {
        preview(cmd.as_bytes(), max)
    } else {
        format!(
            "{} · stdin {}",
            preview(cmd.as_bytes(), max),
            preview(&i.stdin, max)
        )
    }
}

pub fn prediction(i: &Input, s: &Output, details: bool) {
    println!("  {}  {}", bold("Request  "), request(i, 140));
    println!("  {}  {}", cyan("Program  "), reply(i, s));
    if details {
        fields("Program", i, s);
    }
}

pub fn title(id: i64, name: &str, world: &str) {
    println!(
        "\n  {}   {}  →  {}",
        cyan(format!("RUN {id}")),
        bold(name),
        bold(world)
    );
}

fn bar(label: &str, (n, d): (usize, usize)) {
    if d == 0 {
        println!("  {label:<19} No examples");
        return;
    }
    let filled = if n == 0 {
        0
    } else if n == d {
        16
    } else {
        ((n * 16 + d / 2) / d).clamp(1, 15)
    };
    let blocks = format!("{}{}", "█".repeat(filled), "░".repeat(16 - filled));
    let ratio = format!("{n}/{d}");
    let color = |s: String| {
        if n == 0 {
            bad(s)
        } else if n == d {
            good(s)
        } else {
            warn(s)
        }
    };
    println!("  {label:<19} {}   {} exact", color(blocks), color(ratio));
}
fn training_stats(r: &Run) {
    if let Some(student) = &r.source {
        println!(
            "  {} learner {} bytes  ·  student {} bytes",
            bold(format!("{:<19}", "Source size")),
            r.learner_bytes,
            student.len()
        );
    }
    let label = bold(format!("{:<19}", "Learner runtime"));
    match (r.learner_ms, r.compile_ms) {
        (Some(runtime), Some(compile)) => {
            println!("  {label} {runtime} ms  ·  compilation {compile} ms")
        }
        (None, Some(compile)) => println!("  {label} Did not start  ·  compilation {compile} ms"),
        _ => println!("  {label} Not recorded separately"),
    }
}

pub fn scores(db: &Connection, r: &Run, details: bool) -> Result<bool> {
    let Some(s) = grade::load(db, r.id)? else {
        return Ok(false);
    };
    let (n, d) = s.novel;
    let t = r.target.as_str();
    let result = if d == 0 {
        warn("No new inputs in this test.")
    } else {
        let line = format!("The program matched {t} on {n} of {d} new inputs.");
        if n == d {
            good(line)
        } else if n == 0 {
            bad(line)
        } else {
            warn(line)
        }
    };
    println!("  {result}\n");
    bar("New test inputs", s.novel);
    for (name, score) in &s.by_program {
        bar(&format!("  {name}"), *score);
    }
    if let Some(hits) = s.identity_hits {
        bar("Identity baseline", (hits, d));
    } else {
        println!(
            "  {:<19} Unavailable for this older test",
            "Identity baseline"
        );
    }
    if d > 0 {
        let ports = grade::PORTS
            .into_iter()
            .zip(s.port_hits)
            .map(|(name, hits)| format!("{name} {hits}/{d}"))
            .collect::<Vec<_>>()
            .join("  ·  ");
        println!("  {} {ports}", bold(format!("{:<19}", "Exact by port")));
    } else {
        println!("  {:<19} No new inputs", "Exact by port");
    }
    training_stats(r);
    bar("Practice repeats", s.replay);
    println!("  A match requires the same output, exit status and files.");
    if s.overlap() > 0 {
        println!(
            "  {}",
            warn(format!(
                "{} exam inputs seen in practice or starters (including inherited runs), excluded from the new-input score.",
                s.overlap()
            ))
        );
    }
    if details {
        println!("\n  {}", bold("Test breakdown"));
        for (label, c) in [("Main exam", s.main), ("Boundary case", s.boundary)] {
            if c.cases == 0 {
                continue;
            }
            println!(
                "  {label:<17} {}/{} steps    {}/{} complete sequences",
                c.hits, c.steps, c.complete, c.cases
            );
        }
        println!("  Each step starts with the correct files. Sequences use the\n  program's own files from the previous step.");
        if let Some((case, step, fields)) = s.first_miss {
            println!(
                "  {}   case {case}, step {step} differed in {}",
                bad("First test miss"),
                plain_fields(&fields)
            );
        }
    }
    Ok(true)
}
fn plain_fields(s: &str) -> String {
    s.split(',')
        .map(|x| match x {
            "exit" => "exit status",
            "stdout" => "printed output",
            "stderr" => "error text",
            "files" => "file contents",
            other => other,
        })
        .collect::<Vec<_>>()
        .join(", ")
}

// Some probes are arbitrary bytes. Do not send controls or broken text to a terminal.
fn sweep(b: &[u8]) -> bool {
    b.len() >= 16 && b.windows(2).all(|p| p[0].checked_add(1) == Some(p[1]))
}
fn readable(b: &[u8]) -> Option<&str> {
    std::str::from_utf8(b).ok().filter(|s| {
        !s.chars().any(|c| {
            (c.is_control() && !matches!(c, '\n' | '\t' | '\r'))
                || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
        })
    })
}
fn preview(b: &[u8], max: usize) -> String {
    if b.is_empty() {
        return "empty input".into();
    }
    if sweep(b) {
        return format!(
            "{} consecutive byte values ({}–{})",
            b.len(),
            b[0],
            b[b.len() - 1]
        );
    }
    let Some(s) = readable(b) else {
        return format!("binary data ({} bytes)", b.len());
    };
    let visible = s
        .trim_end_matches(['\n', '\r'])
        .replace("\r\n", "\n")
        .replace('\n', "  /  ")
        .replace(['\t', '\r'], " ");
    if visible.trim().is_empty() {
        return format!("whitespace ({} bytes)", b.len());
    }
    let mut it = visible.chars();
    let mut clip: String = it.by_ref().take(max).collect();
    if it.next().is_some() {
        clip.push('…')
    }
    clip
}
fn changes(i: &Input, o: &Output, details: bool) -> Vec<String> {
    let mut lines = vec![];
    for k in i
        .files
        .keys()
        .chain(o.files.keys())
        .collect::<BTreeSet<_>>()
    {
        let name = preview(k.as_bytes(), 32);
        match (i.files.get(k), o.files.get(k)) {
            (Some(a), Some(b)) if a != b => {
                let mut offsets = Vec::new();
                let mut count = 0;
                for j in 0..a.len().max(b.len()) {
                    if a.get(j) != b.get(j) {
                        count += 1;
                        if details && offsets.len() < 8 {
                            offsets.push(j)
                        }
                    }
                }
                let noun = if count == 1 { "byte" } else { "bytes" };
                lines.push(format!("changed {count} {noun} in {name}"));
                if details {
                    lines.push(format!(
                        "{} → {} bytes, first offsets {offsets:?}",
                        a.len(),
                        b.len()
                    ))
                }
            }
            (None, Some(b)) => lines.push(format!("created {name} ({} bytes)", b.len())),
            (Some(_), None) => lines.push(format!("removed {name}")),
            _ => {}
        }
    }
    lines
}
fn reply(i: &Input, o: &Output) -> String {
    let mut parts = vec![];
    if o.exit_code != 0 {
        parts.push(format!("exit code {}", o.exit_code))
    }
    if !o.stdout.is_empty() {
        parts.push(format!("returned {}", preview(&o.stdout, 56)))
    }
    if !o.stderr.is_empty() {
        parts.push(format!("{} bytes on stderr", o.stderr.len()))
    }
    parts.extend(changes(i, o, false));
    if parts.is_empty() {
        "exit code 0, no output or file changes".into()
    } else {
        parts.join(" · ")
    }
}

pub fn show_request(n: usize, name: &str, world: &str, i: &Input, o: &Output) {
    println!(
        "\n  {}  stdin {} bytes",
        cyan(format!("Request #{n}")),
        i.stdin.len()
    );
    println!("    {name:<11} {}", request(i, 70));
    if o.exit_code == crate::world::REJECTED {
        println!("    {:<11} {}", "Runner", rejection(o));
        return;
    }
    let effect = reply(i, o);
    println!(
        "    {:<11} {}",
        i.argv.first().map(String::as_str).unwrap_or(world),
        if o.exit_code == 0 {
            good(effect)
        } else {
            warn(effect)
        }
    );
}

fn rejection(o: &Output) -> String {
    warn(format!("Rejected · {}", preview(&o.stderr, 160)))
}

pub fn rejections(id: i64, counts: &store::Practice) {
    if let Some(n) = counts.first_rejected {
        println!(
            "  {}   {}",
            warn(format!(
                "{} rejected by the runner · excluded from replay",
                counts.rejected
            )),
            cyan(format!("./induce inspect {id} {n}"))
        );
    }
}

fn command(id: i64, n: usize, i: &Input) {
    if !i.argv.is_empty() {
        if i.stdin.is_empty() {
            let args = serde_json::to_string(&i.argv).unwrap();
            if args.len() <= 160 && readable(args.as_bytes()).is_some() {
                let quote = args.replace('\'', "'\\''");
                println!(
                    "\n  {}",
                    cyan(format!("./induce compare {id} '{quote}' --probe {n}"))
                );
            }
        }
        return;
    }
    let Some(raw) = readable(&i.stdin) else {
        return;
    };
    let raw = raw.strip_suffix('\n').unwrap_or(raw);
    if raw.is_empty() || raw.len() > 160 || raw.chars().any(char::is_control) || sweep(&i.stdin) {
        return;
    }
    let quote = raw.replace('\'', "'\\''");
    println!(
        "\n  {}\n  {}",
        bold("Edit this request to try it on the same starting files"),
        cyan(format!("./induce compare {id} '{quote}' --probe {n}"))
    );
}
fn fields(label: &str, i: &Input, o: &Output) {
    println!(
        "  {label}   exit {}   printed {} bytes   error text {} bytes",
        o.exit_code,
        o.stdout.len(),
        o.stderr.len()
    );
    if !o.stderr.is_empty() {
        println!("    {}", preview(&o.stderr, 100))
    }
    for line in changes(i, o, true) {
        println!("    {line}")
    }
}
pub fn compare(r: &Run, i: &Input, o: &Output, s: Option<&Output>, details: bool) {
    let t = i.argv.first().unwrap_or(&r.target).as_str();
    if let Some(s) = s {
        let why = grade::mismatch(o, s);
        if why.is_empty() {
            println!("  {}", good("✓ Exact match"))
        } else {
            println!("  {}   Different {}", bad("✗ Mismatch"), plain_fields(&why))
        }
    }
    println!("\n  {}  {}", bold("Request  "), request(i, 140));
    println!("  {}  {}", bold(format!("{t:<9}")), reply(i, o));
    if let Some(s) = s {
        let msg = if s == o {
            good(reply(i, s))
        } else {
            bad(reply(i, s))
        };
        println!("  {}  {msg}", bold("Program  "));
    }
    if details {
        println!("\n  {}", bold("Process and file details"));
        fields(t, i, o);
        if let Some(s) = s {
            fields("Program", i, s)
        }
    }
}
pub fn probe(db: &Connection, r: &mut Run, n: usize, details: bool, isolated: bool) -> Result<()> {
    let (i, o) = store::probe(db, r.id, n)?;
    title(r.id, &r.name, &r.target);
    let sender = origin(db, r)?;
    if o.exit_code == crate::world::REJECTED {
        show_request(n, &sender, &r.target, &i, &o);
        println!("  Counted against the request budget. Excluded from replay.");
        return Ok(());
    }
    println!("  Practice #{n}   ·   saved response vs the final program");
    let student = if r.status == "ready" {
        r.prepare_runtime(isolated)?;
        if !r.runtime_isolated {
            mode(false);
        }
        Some(r.compile_student()?.run(&i)?)
    } else {
        None
    };
    compare(r, &i, &o, student.as_ref(), details);
    if student.is_some() {
        command(r.id, n, &i)
    }
    println!();
    Ok(())
}

fn origin(db: &Connection, r: &Run) -> Result<String> {
    let Some(id) = r.observations else {
        return Ok(r.name.clone());
    };
    let (line, control): (Option<usize>, bool) = db.query_row(
        "SELECT adapter_line,control FROM observations WHERE run=?",
        [r.id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    println!(
        "  {}",
        cyan(format!(
            "Observations from run {id}  ·  empty starting memory  ·  no live calls"
        ))
    );
    if let Some(line) = line {
        println!("  Pair adapter   line {line}   ask → observe_pair");
    }
    if control && r.status == "ready" {
        println!(
            "  {}",
            good("Control passed. Program and memory are byte-identical.")
        );
    }
    Ok(format!("Run {id}"))
}

pub fn inspect(db: &Connection, r: &Run, details: bool) -> Result<()> {
    title(r.id, &r.name, &r.target);
    let sender = origin(db, r)?;
    let counts = store::count(db, r.id)?;
    let (p, e, f) = (counts.requests, counts.nonzero, counts.changed);
    let budget = r.budget;
    let available = r.status == "ready";
    if available {
        if !scores(db, r, details)? {
            println!("  {}", warn("Program saved. Accuracy has not been tested."));
            training_stats(r);
            if r.referee != crate::referee_hash()? || r.compiler != crate::compiler()? {
                println!("  The build changed. Start a new run to test this learner.");
            } else {
                println!(
                    "  Test it on new inputs\n  {}",
                    cyan(format!(
                        "~/.local/bin/agent-budget heavy ./induce test {}",
                        r.id
                    ))
                );
            }
        }
        r.student()?;
        if r.observations.is_some() {
            println!("\n  Read {p} saved observations. {e} had nonzero exit codes.");
        } else {
            println!(
                "\n  During practice, {} sent {p} requests. {e} returned nonzero exit codes.",
                r.name
            );
        }
    } else {
        let state = if r.status == "failed" {
            bad("Learning failed")
        } else {
            warn("Learning is incomplete")
        };
        println!("  {state}   ·   {p}/{budget} requests used. No program to test.");
        training_stats(r);
    }
    rejections(r.id, &counts);
    if p > 0 {
        let n = 1;
        let (i, o) = store::probe(db, r.id, n)?;
        println!("\n  {}", bold(format!("Practice example #{n}")));
        println!("  {sender:<11} {}", request(&i, 65));
        if o.exit_code == crate::world::REJECTED {
            println!("  {:<11} {}", "Runner", rejection(&o));
        } else {
            println!(
                "  {:<11} {}",
                i.argv.first().unwrap_or(&r.target),
                reply(&i, &o)
            );
        }
        let task = if available && o.exit_code != crate::world::REJECTED {
            "Compare the program on this example"
        } else {
            "Inspect the recorded request"
        };
        println!(
            "\n  {task}\n  {}",
            cyan(format!("./induce inspect {} {n}", r.id))
        );
    }
    if details {
        println!("\n  {}", bold("Run details"));
        mode(r.trained_isolated());
        if let Some(spec) = &r.spec {
            println!("  World   {}", spec.folder.display());
        }
        println!(
            "  {p}/{budget} requests used   ·   {}s learning limit   ·   {f} changed files   ·   seed {}",
            r.seconds, r.seed
        );
        println!(
            "  Learner {}  ·  {}",
            r.revision.chars().take(12).collect::<String>(),
            r.parent
                .map(|n| format!("started with memory from run {n}"))
                .unwrap_or("started with empty memory".into())
        );
        if r.source.is_some() {
            println!("  {} bytes of saved memory", r.mem_size)
        }
    } else {
        println!(
            "  More detail   {}",
            cyan(format!("./induce inspect {} --details", r.id))
        )
    }
    println!();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_input_is_safe_and_readable() {
        for b in [b"\x1b[31m".as_slice(), b"\x00\x01", b"\xff\xfe"] {
            assert!(preview(b, 50).starts_with("binary data"));
        }
        assert_eq!(
            preview(&(224..=255).collect::<Vec<u8>>(), 50),
            "32 consecutive byte values (224–255)"
        );
        assert_eq!(preview(b"1|5\n3|-1\n", 56), "1|5  /  3|-1");
    }
}
