// Compatibility with the two original exercises and existing run IDs.
use crate::{
    api::*,
    world::{Rejection, Spec, World},
};
use anyhow::{ensure, Result};
use std::path::PathBuf;

pub fn spec(name: &str) -> Result<Spec> {
    let (folder, argv) = if name == "upper" {
        (
            PathBuf::from("worlds/upper"),
            vec!["/usr/bin/tr", "a-z", "A-Z"],
        )
    } else {
        let mut folder = PathBuf::from("corpus");
        if name != "sqlite" {
            let sub = name
                .strip_prefix("sqlite/")
                .ok_or_else(|| anyhow::anyhow!("supply a command after the world directory"))?;
            ensure!(
                !sub.is_empty()
                    && sub
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_')),
                "expected one folder name under corpus, e.g. sqlite/round2"
            );
            folder.push(sub);
        }
        (
            folder,
            vec![
                "/usr/bin/sqlite3",
                "-safe",
                "-batch",
                "-init",
                "/dev/null",
                "main.db",
            ],
        )
    };
    Ok(Spec {
        folder,
        argv: argv.into_iter().map(String::from).collect(),
        alias: Some(name.to_string()),
        external: None,
        programs: Default::default(),
        isolated: true,
    })
}

pub fn setup(world: &World, sql: &str) -> Result<Files> {
    ensure!(
        world.spec.newline(),
        "only the original SQLite corpora support SQL setup"
    );
    let result = world.ask(&Input {
        stdin: sql.as_bytes().to_vec(),
        ..Input::default()
    })?;
    ensure!(
        result.exit_code == 0 && result.stderr.is_empty() && result.stdout.is_empty(),
        "setup failed or produced output"
    );
    Ok(result.files)
}

pub fn check(alias: &str, input: &Input) -> Result<()> {
    if alias == "upper" {
        ensure!(input.files.is_empty(), Rejection("upper cannot use files"));
    } else {
        ensure!(
            input.files.keys().all(|k| k == "main.db"),
            Rejection("SQLite accepts only main.db")
        );
        ensure!(
            !input
                .stdin
                .split(|&b| b == b'\n' || b == b'\r')
                .any(|line| line.iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'.')),
            Rejection("SQLite shell commands are disabled")
        );
    }
    Ok(())
}

pub fn check_output(alias: &str, files: &Files) -> Result<()> {
    ensure!(
        files.keys().all(|k| alias != "upper" && k == "main.db"),
        Rejection("target created an unsupported file")
    );
    Ok(())
}
