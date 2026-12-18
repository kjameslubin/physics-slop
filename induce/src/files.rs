// Only the contents of ordinary files cross the learner boundary.
use crate::{api::Files, digest};
use anyhow::{ensure, Context, Result};
use std::{fs, path::Path};

const MAX_BYTES: usize = 4 * 1024 * 1024;
const MAX_FILES: usize = 512;

fn valid(name: &str) -> Result<()> {
    ensure!(
        name.len() <= 1024
            && name.split('/').count() <= 32
            && name.split('/').all(|s| !matches!(s, "" | "." | ".."))
            && !name.chars().any(char::is_control),
        "expected a relative file name without traversal"
    );
    Ok(())
}

pub fn check(files: &Files) -> Result<()> {
    ensure!(
        files.len() <= MAX_FILES && files.values().map(Vec::len).sum::<usize>() <= MAX_BYTES,
        "snapshot exceeds 512 files or 4 MiB"
    );
    for key in files.keys() {
        valid(key)?;
    }
    Ok(())
}

pub fn write(root: &Path, files: &Files) -> Result<()> {
    check(files)?;
    for (name, data) in files {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap())?;
        // A fresh directory, no symlinks and no case-folding collisions.
        let mut file = fs::File::create_new(path)?;
        std::io::Write::write_all(&mut file, data)?;
    }
    Ok(())
}

pub fn read(root: &Path) -> Result<Files> {
    fn walk(
        root: &Path,
        dir: &Path,
        files: &mut Files,
        left: &mut usize,
        entries: &mut usize,
    ) -> Result<()> {
        for item in fs::read_dir(dir)? {
            *entries += 1;
            ensure!(*entries <= 1024, "too many file system entries");
            let item = item?;
            let path = item.path();
            let key = path
                .strip_prefix(root)?
                .to_str()
                .context("file names must be UTF-8")?;
            valid(key)?;
            let ty = item.file_type()?;
            if ty.is_dir() {
                walk(root, &path, files, left, entries)?;
            } else {
                ensure!(ty.is_file(), "links and special files are unsupported");
                use std::os::unix::fs::MetadataExt;
                let meta = item.metadata()?;
                ensure!(meta.nlink() == 1, "hard links are unsupported");
                ensure!(
                    meta.len() <= *left as u64 && files.len() < MAX_FILES,
                    "snapshot exceeds 512 files or 4 MiB"
                );
                let data = fs::read(&path)?;
                *left = left.checked_sub(data.len()).context("oversize snapshot")?;
                files.insert(key.to_string(), data);
            }
        }
        Ok(())
    }
    ensure!(
        fs::symlink_metadata(root)?.is_dir(),
        "expected a plain directory"
    );
    let mut files = Files::new();
    let mut left = MAX_BYTES;
    walk(root, root, &mut files, &mut left, &mut 0)?;
    Ok(files)
}

pub fn hash(files: &Files) -> String {
    digest(
        crate::api::Input {
            argv: Vec::new(),
            stdin: Vec::new(),
            files: files.clone(),
        }
        .frame()
        .as_bytes(),
    )
}
