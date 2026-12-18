// Fail-closed runtime confinement. Compilation is still trusted.
use anyhow::{ensure, Context, Result};
use std::{fs, path::Path, process::Command};

// dyld starts before the program can write to stderr. Use Apple's bootstrap
// rules for the shared cache and its mount points. Do not import system.sb.
const PROFILE: &str = r#"(version 1)
(deny default)
(import "/System/Library/Sandbox/Profiles/dyld-support.sb")
(allow sysctl-read)
(allow process-exec (literal (param "JOB")) (literal (param "INTERPRETER")))
(allow file-read* file-map-executable
    (literal (param "JOB")) (literal (param "INTERPRETER"))
    (subpath "/usr/lib") (subpath "/System/Library"))
(allow file-read* (subpath "/usr/share") (literal "/dev/null") (literal "/dev/urandom"))
(allow file-read* file-write* (subpath (param "WORK")))
"#;

pub fn command(exe: &Path, work: &Path, isolated: bool, teacher: bool) -> Result<Command> {
    let mut cmd = if isolated {
        let job = exe.canonicalize()?;
        let job = job.to_str().context("non-UTF8 executable path")?;
        let mut interpreter = job.to_owned();
        if teacher {
            use std::io::Read;
            let mut start = [0u8; 512];
            let n = fs::File::open(exe)?.read(&mut start)?;
            if let Some(line) = start[..n].strip_prefix(b"#!") {
                let line = line.split(|b| *b == b'\n').next().unwrap();
                let first = std::str::from_utf8(line)?
                    .split_whitespace()
                    .next()
                    .context("empty interpreter")?;
                interpreter = fs::canonicalize(first)?
                    .to_str()
                    .context("non-UTF8 interpreter")?
                    .to_owned();
            }
        }
        let mut cmd = Command::new("/usr/bin/sandbox-exec");
        cmd.arg("-D")
            .arg(format!("JOB={job}"))
            .arg("-D")
            .arg(format!("INTERPRETER={interpreter}"))
            .arg("-D")
            .arg(format!("WORK={}", work.canonicalize()?.display()))
            .args(["-p", PROFILE, job]);
        cmd
    } else {
        Command::new(exe)
    };
    cmd.current_dir(work);
    Ok(cmd)
}

// A failed launch is never evidence that file access was denied. Read an
// allowed sentinel first and require an explicit refusal for its sibling.
pub fn verify() -> Result<()> {
    let root = tempfile::tempdir()?;
    let base = root.path().canonicalize()?;
    let work = base.join("work");
    fs::create_dir(&work)?;
    let public = work.join("in");
    let private = base.join("out");
    fs::write(&public, b"public")?;
    fs::write(&private, b"private")?;
    let read = |path: &Path| -> Result<_> {
        command(Path::new("/bin/cat"), &work, true, false)?
            .env_clear()
            .env("LC_ALL", "C")
            .arg(path)
            .output()
            .context("cannot start macOS sandbox. Isolation required, stopped")
    };
    check_public(&read(&public)?)?;
    check_private(&read(&private)?)
}

fn check_public(out: &std::process::Output) -> Result<()> {
    if out.status.success() && out.stdout == b"public" {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    if stderr.contains("sandbox_apply: Operation not permitted") {
        anyhow::bail!("runtime isolation unavailable. macOS refused to start the sandbox (sandbox_apply: Operation not permitted). Run ./induce check from a regular Terminal session.");
    }
    let reason = if out.status.success() {
        "unexpected file contents".to_string()
    } else if stderr.trim().is_empty() {
        format!("{} (no diagnostic output)", out.status)
    } else {
        format!("{}. {}", out.status, stderr.trim())
    };
    anyhow::bail!("sandbox self-check failed. /bin/cat could not read its own test file. {reason}")
}

fn check_private(out: &std::process::Output) -> Result<()> {
    let err = String::from_utf8_lossy(&out.stderr);
    ensure!(
        out.status.code() == Some(1)
            && out.stdout.is_empty()
            && err.starts_with("cat:")
            && (err.contains("Operation not permitted") || err.contains("Permission denied")),
        "sandbox self-check failed. Could not confirm a denied read outside the working directory ({}).", out.status
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        os::unix::process::ExitStatusExt,
        process::{ExitStatus, Output},
    };

    fn result(raw: i32, msg: &[u8]) -> Output {
        Output {
            status: ExitStatus::from_raw(raw),
            stdout: Vec::new(),
            stderr: msg.to_vec(),
        }
    }

    #[test]
    fn signal_during_loader_startup_is_a_failure_with_a_diagnostic() {
        let abort = result(libc::SIGABRT, b"");
        let message = check_public(&abort).unwrap_err().to_string();
        assert!(
            message.contains("cat") && message.contains("signal"),
            "{message}"
        );
        assert!(check_private(&abort).is_err());
    }

    #[test]
    fn only_a_denied_read_counts_as_a_denied_read() {
        let blocked = result(
            71 << 8,
            b"sandbox-exec: sandbox_apply: Operation not permitted",
        );
        assert!(check_private(&blocked).is_err());
        assert!(check_public(&blocked)
            .unwrap_err()
            .to_string()
            .contains("sandbox_apply"));
        let mut denied = result(1 << 8, b"cat: out: Operation not permitted");
        assert!(check_private(&denied).is_ok());
        denied.stdout = b"private".to_vec();
        assert!(check_private(&denied).is_err());
    }
}
