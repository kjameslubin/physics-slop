// Only these disposable fixtures use the pre-existing local execution mode.
// Isolation tests call command directly, without changing the arguments.
use std::{
    path::Path,
    process::{Command, Output},
};

pub fn command(d: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_induce"))
        .current_dir(d)
        .args(args)
        .output()
        .unwrap()
}

pub fn check(r: Output, args: &[&str], ok: bool) -> String {
    let s = format!(
        "{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    assert_eq!(r.status.success(), ok, "{args:?} {s}");
    s
}

pub fn cli(d: &Path, args: &[&str], ok: bool) -> String {
    let mut args = args.to_vec();
    let cmd = args
        .iter()
        .position(|s| !s.starts_with("--color="))
        .unwrap();
    if matches!(
        args[cmd],
        "learn" | "cross" | "test" | "try" | "predict" | "compare"
    ) || (args[cmd] == "inspect" && args.len() >= cmd + 3 && args[cmd + 2] != "--details")
    {
        args.insert(cmd + 1, "--no-isolation");
    }
    check(command(d, &args), &args, ok)
}
