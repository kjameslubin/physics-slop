// Keep coloring out of the protocol and exported Rust source.
use std::{
    env,
    fmt::Display,
    io::{self, IsTerminal},
    sync::OnceLock,
};
static STYLE: OnceLock<String> = OnceLock::new();

pub fn init(args: &mut Vec<String>) -> anyhow::Result<()> {
    let mut mode = "auto".to_string();
    if let Some(v) = args.first().and_then(|a| a.strip_prefix("--color=")) {
        mode = v.to_owned();
        args.remove(0);
    }
    anyhow::ensure!(
        matches!(mode.as_str(), "auto" | "always" | "never"),
        "use --color=auto, --color=always or --color=never"
    );
    let _ = STYLE.set(mode);
    Ok(())
}
fn enabled(terminal: bool) -> bool {
    match STYLE.get().map(String::as_str) {
        Some("always") => true,
        Some("never") => false,
        _ => terminal && env::var_os("NO_COLOR").is_none(),
    }
}
fn paint(code: &str, s: impl Display, terminal: bool) -> String {
    if enabled(terminal) {
        format!("\x1b[{code}m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}
pub fn err(s: impl Display) -> String {
    paint("1;31", s, io::stderr().is_terminal())
}
pub fn note(s: impl Display) -> String {
    paint("33", s, io::stderr().is_terminal())
}
pub fn bold(s: impl Display) -> String {
    paint("1", s, io::stdout().is_terminal())
}
pub fn cyan(s: impl Display) -> String {
    paint("1;36", s, io::stdout().is_terminal())
}
pub fn good(s: impl Display) -> String {
    paint("1;32", s, io::stdout().is_terminal())
}
pub fn warn(s: impl Display) -> String {
    paint("1;33", s, io::stdout().is_terminal())
}
pub fn bad(s: impl Display) -> String {
    paint("1;31", s, io::stdout().is_terminal())
}
