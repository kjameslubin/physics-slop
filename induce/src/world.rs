use crate::{api::*, digest, files, isolation, legacy, process};
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
};

// A process exit status cannot be negative. Only the training callback
// translates these validation errors. No OS or sandbox diagnostics cross it.
pub const REJECTED: i32 = -1;
#[derive(Debug)]
pub struct Rejection(pub &'static str);
impl std::fmt::Display for Rejection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for Rejection {}

#[derive(Clone, Serialize, Deserialize)]
pub struct Spec {
    pub folder: PathBuf,
    pub argv: Vec<String>,
    #[serde(default)]
    pub programs: BTreeMap<String, String>,
    pub alias: Option<String>,
    #[serde(default)]
    pub external: Option<PathBuf>,
    pub isolated: bool,
}

// The launcher keeps the database and submissions next to itself. Resolve
// world paths at the caller, then store them relative to the lab.
fn relative(path: &Path) -> Result<PathBuf> {
    let base = env::current_dir()?;
    let common = base
        .ancestors()
        .find(|p| path.starts_with(p))
        .context("invalid path")?;
    let mut rel = PathBuf::new();
    for _ in base.strip_prefix(common)?.components() {
        rel.push("..");
    }
    rel.push(path.strip_prefix(common)?);
    if rel.as_os_str().is_empty() {
        rel.push(".");
    }
    Ok(rel)
}

impl Spec {
    pub fn new(folder: &str, argv: &[String]) -> Result<Self> {
        let caller = env::var_os("INDUCE_CALLER")
            .map(PathBuf::from)
            .unwrap_or(env::current_dir()?);
        let folder = relative(
            &caller
                .join(folder)
                .canonicalize()
                .context("cannot open world directory")?,
        )?;
        ensure!(argv.first().is_none_or(|v| !v.is_empty()), "empty command");
        ensure!(
            argv.iter().all(|a| !a.chars().any(char::is_control)),
            "control characters in command"
        );
        // Explicit paths may name an executable supplied separately from the world.
        let mut argv = argv.to_vec();
        let external =
            if argv.first().is_some_and(|s| s.contains('/')) && caller.join(&argv[0]).is_file() {
                let exe = relative(&caller.join(&argv[0]).canonicalize()?)?;
                if Path::new(&argv[0]).is_absolute() {
                    argv[0] = exe.to_string_lossy().into_owned();
                }
                Some(exe)
            } else {
                None
            };
        Ok(Self {
            folder,
            external,
            programs: BTreeMap::new(),
            argv,
            alias: None,
            isolated: true,
        })
    }
    pub fn multi(&self) -> bool {
        self.argv.is_empty()
    }
    pub fn validate(&self, argv: &[String]) -> Result<()> {
        if !self.multi() {
            ensure!(
                argv.is_empty(),
                Rejection("fixed command does not take a second command")
            );
            return Ok(());
        }
        if !argv
            .first()
            .is_some_and(|name| self.programs.contains_key(name))
        {
            return Err(Rejection("choose an executable in world/bin"))
                .with_context(|| format!("available commands: {}", self.label()));
        }
        ensure!(
            argv.len() <= 256
                && argv.iter().map(String::len).sum::<usize>() <= 65536
                && argv.iter().all(|v| !v.contains('\0')),
            Rejection("invalid or oversized argument list")
        );
        Ok(())
    }
    pub fn newline(&self) -> bool {
        self.alias.as_deref().is_some_and(|a| a != "upper")
    }
    pub fn label(&self) -> String {
        if self.multi() {
            return self
                .programs
                .keys()
                .cloned()
                .collect::<Vec<_>>()
                .join(" + ");
        }
        self.alias.clone().unwrap_or_else(|| {
            self.argv
                .iter()
                .map(|a| {
                    if a.is_empty() || a.contains(char::is_whitespace) {
                        format!("{a:?}")
                    } else {
                        a.clone()
                    }
                })
                .collect::<Vec<_>>()
                .join(" ")
        })
    }
    // Only the world author chooses executables. Learner requests never
    // resolve paths, invoke a shell or search the host PATH.
    fn executables(&self) -> Result<BTreeMap<String, PathBuf>> {
        if !self.multi() {
            return Ok(BTreeMap::from([(String::new(), self.resolve()?)]));
        }
        use std::os::unix::fs::PermissionsExt;
        let mut paths = BTreeMap::new();
        let dir = self.folder.join("bin");
        for entry in
            fs::read_dir(&dir).context("supply a command or create a world/bin directory")?
        {
            let entry = entry?;
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| anyhow::anyhow!("invalid executable name"))?;
            ensure!(
                !name.chars().any(char::is_control),
                "invalid executable name"
            );
            let path = entry.path().canonicalize()?;
            let meta = fs::metadata(&path)?;
            if meta.is_file() && meta.permissions().mode() & 0o111 != 0 {
                paths.insert(name, path);
            }
        }
        ensure!(!paths.is_empty(), "no executables in world/bin");
        Ok(paths)
    }
    fn resolve(&self) -> Result<PathBuf> {
        let name = &self.argv[0];
        let bin = self.folder.join("bin").join(name);
        let path = if let Some(path) = &self.external {
            path.clone()
        } else if bin.is_file() {
            bin
        } else if name.contains('/') {
            self.folder.join(name)
        } else {
            env::split_paths(&env::var_os("PATH").unwrap_or_default())
                .map(|p| p.join(name))
                .find(|p| p.is_file())
                .with_context(|| format!("missing executable {name:?} in world/bin or PATH"))?
        };
        ensure!(path.is_file(), "expected a regular executable");
        path.canonicalize().context("cannot resolve executable")
    }
    pub fn request_key(&self, teacher: &str, mut input: Input) -> Result<String> {
        self.validate(&input.argv)?;
        let (file, argv) = if self.multi() {
            (self.programs[&input.argv[0]].as_str(), &input.argv)
        } else {
            (teacher, &self.argv)
        };
        let key = serde_json::to_string(&(file, argv))?;
        input.argv.clear();
        Ok(digest(format!("{key} {}", input.frame()).as_bytes()))
    }
    pub fn identity(&self, teacher_hash: &str) -> String {
        // A and B can have identical stdin and files, but different fixed arguments.
        digest(
            serde_json::to_string(&(teacher_hash, &self.argv))
                .unwrap()
                .as_bytes(),
        )
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    #[serde(default)]
    setup: String,
    #[serde(default)]
    files: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    argv: Vec<String>,
    stdin: Option<String>,
    steps: Option<Vec<Step>>,
    #[serde(default)]
    boundary: bool,
}
#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Step {
    Text(String),
    Command {
        argv: Vec<String>,
        #[serde(default)]
        stdin: String,
    },
}
pub struct Case {
    pub initial: Files,
    pub steps: Vec<Input>,
    pub boundary: bool,
}
pub struct World {
    pub spec: Spec,
    pub starters: String,
    pub exam: String,
    pub teacher_hash: String,
    pub initial: Files,
    executables: BTreeMap<String, PathBuf>,
}

impl World {
    pub fn open(mut spec: Spec) -> Result<Self> {
        let executables = spec.executables()?;
        let teacher_hash = if spec.multi() {
            spec.programs = executables
                .iter()
                .map(|(key, path)| Ok((key.clone(), digest(&fs::read(path)?))))
                .collect::<Result<_>>()?;
            digest(serde_json::to_string(&spec.programs)?.as_bytes())
        } else {
            digest(&fs::read(&executables[""])?)
        };
        let read = |name: &str| {
            let p = spec.folder.join(name);
            ensure!(
                fs::symlink_metadata(&p)
                    .with_context(|| format!("missing {name} in world"))?
                    .is_file(),
                "expected a regular {name}"
            );
            fs::read_to_string(p).with_context(|| format!("cannot read {name}"))
        };
        let dir = spec.folder.join("files");
        let initial = if spec.alias.is_none() && dir.try_exists()? {
            files::read(&dir)?
        } else {
            Files::new()
        };
        Ok(Self {
            starters: read("starters.json")?,
            exam: read("exam.json")?,
            teacher_hash,
            initial,
            executables,
            spec,
        })
    }
    fn initial(&self, row: &Row) -> Result<Files> {
        let mut initial = if row.setup.is_empty() {
            self.initial.clone()
        } else {
            legacy::setup(self, &row.setup)?
        };
        initial.extend(
            row.files
                .iter()
                .map(|(k, v)| (k.clone(), v.as_bytes().to_vec())),
        );
        files::check(&initial)?;
        Ok(initial)
    }
    pub fn examples(&self) -> Result<Vec<Input>> {
        let rows: Vec<Row> =
            serde_json::from_str(&self.starters).context("invalid starters.json")?;
        ensure!((1..=1024).contains(&rows.len()), "need 1–1024 starters");
        let mut size = 0;
        let examples = rows
            .into_iter()
            .map(|row| {
                ensure!(
                    row.steps.is_none() && !row.boundary,
                    "each starter takes one stdin"
                );
                let files = self.initial(&row)?;
                self.spec.validate(&row.argv)?;
                ensure!(
                    self.spec.multi() || row.stdin.is_some(),
                    "missing starter stdin"
                );
                let stdin = row.stdin.unwrap_or_default().into_bytes();
                size += files.values().map(Vec::len).sum::<usize>() + stdin.len();
                ensure!(
                    stdin.len() <= 65536 && size <= 32 * 1024 * 1024,
                    "starter exceeds 64 KiB of stdin or 32 MiB total across all starters"
                );
                Ok(Input {
                    argv: row.argv,
                    files,
                    stdin,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        for name in self.spec.programs.keys() {
            ensure!(
                examples.iter().any(|i| i.argv.first() == Some(name)),
                "add a starter for {name}"
            );
        }
        Ok(examples)
    }
    pub fn cases(&self) -> Result<Vec<Case>> {
        let rows: Vec<Row> = serde_json::from_str(&self.exam).context("invalid exam.json")?;
        let count = rows.len();
        ensure!(count > 0, "exam.json must include at least one case");
        let mut size = 0;
        rows.into_iter()
            .enumerate()
            .map(|(i, row)| {
                let initial = self.initial(&row)?;
                let steps = match (row.stdin, row.steps) {
                    (stdin, None) if stdin.is_some() || !row.argv.is_empty() => {
                        vec![Step::Command {
                            argv: row.argv,
                            stdin: stdin.unwrap_or_default(),
                        }]
                    }
                    (None, Some(v)) if !v.is_empty() && row.argv.is_empty() => v,
                    _ => anyhow::bail!("case {} needs stdin or a nonempty list of steps", i + 1),
                };
                let steps = steps
                    .into_iter()
                    .map(|step| {
                        let (argv, stdin) = match step {
                            Step::Text(s) => (Vec::new(), s),
                            Step::Command { argv, stdin } => (argv, stdin),
                        };
                        self.spec.validate(&argv)?;
                        Ok(Input {
                            argv,
                            stdin: stdin.into_bytes(),
                            files: Files::new(),
                        })
                    })
                    .collect::<Result<Vec<_>>>()?;
                size += initial.values().map(Vec::len).sum::<usize>();
                ensure!(
                    size <= 128 * 1024 * 1024,
                    "exam exceeds 128 MiB of starting files"
                );
                Ok(Case {
                    initial,
                    steps,
                    boundary: row.boundary || (self.spec.alias.is_some() && i + 1 == count),
                })
            })
            .collect()
    }
    pub fn practice(&self, input: &Input) -> Result<Output> {
        self.ask(input).or_else(|error| {
            let Some(reason) = error.downcast_ref::<Rejection>() else {
                return Err(error);
            };
            Ok(Output {
                exit_code: REJECTED,
                stderr: reason.0.as_bytes().to_vec(),
                files: input.files.clone(),
                ..Output::default()
            })
        })
    }
    pub fn ask(&self, input: &Input) -> Result<Output> {
        ensure!(
            input.stdin.len() <= 65536,
            Rejection("input exceeds 64 KiB")
        );
        if let Some(alias) = &self.spec.alias {
            legacy::check(alias, input)?;
        }
        self.spec.validate(&input.argv)?;
        let (name, args) = match input.argv.split_first() {
            Some((name, args)) => (name.as_str(), args),
            None => ("", &self.spec.argv[1..]),
        };
        let scratch = tempfile::tempdir()?;
        files::write(scratch.path(), &input.files)?;
        let executable = &self.executables[name];
        let mut cmd = isolation::command(executable, scratch.path(), self.spec.isolated, true)?;
        cmd.args(args);
        let (exit_code, stdout, stderr) = process::oracle(&mut cmd, &input.stdin)?;
        let public = self.spec.argv.first().map_or(name, String::as_str);
        let stderr = public_stderr(executable, public, stderr)?;
        let files = files::read(scratch.path())?;
        if let Some(alias) = &self.spec.alias {
            legacy::check_output(alias, &files)?;
        }
        Ok(Output {
            exit_code,
            stdout,
            stderr,
            files,
        })
    }
}

// A symlink target can print its own name or the resolved path. Match whole
// names in the original bytes so a replacement cannot rewrite itself.
fn public_stderr(executable: &Path, public: &str, raw: Vec<u8>) -> Result<Vec<u8>> {
    let real = executable.file_name().context("missing executable name")?;
    let alias = Path::new(public)
        .file_name()
        .context("missing public name")?;
    if raw.is_empty() || real == alias {
        return Ok(raw);
    }
    let names = [
        executable.as_os_str().as_encoded_bytes(),
        real.as_encoded_bytes(),
    ];
    let part = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'/');
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        let found = names.iter().find(|name| {
            (i == 0 || !part(raw[i - 1]))
                && raw[i..].starts_with(name)
                && !raw.get(i + name.len()).is_some_and(|&b| part(b))
        });
        if let Some(name) = found {
            out.extend_from_slice(alias.as_encoded_bytes());
            i += name.len();
        } else {
            out.push(raw[i]);
            i += 1;
        }
        ensure!(
            out.len() <= process::MAX_STDERR,
            "teacher stderr exceeds 1 MiB"
        );
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stderr_alias_preserves_bytes_and_other_names() {
        let exe = Path::new("/bin/tool");
        let raw = b"/bin/tool: \xff\nusage: tool tool.log my-tool toolkit dir/tool\n";
        assert_eq!(
            public_stderr(exe, "tool-v2", raw.to_vec()).unwrap(),
            b"tool-v2: \xff\nusage: tool-v2 tool.log my-tool toolkit dir/tool\n"
        );
        assert_eq!(public_stderr(exe, "tool", raw.to_vec()).unwrap(), raw);
    }

    #[test]
    fn stderr_alias_respects_the_output_limit() {
        let raw = b"x ".repeat(process::MAX_STDERR / 4);
        assert!(public_stderr(Path::new("/bin/x"), "longer", raw).is_err());
    }
}
