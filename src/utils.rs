use anyhow::{Context, Result, anyhow};

use std::fs::{File, create_dir_all};
use std::path::{Path, PathBuf};

/// Validates whether a directory contains any dir
pub fn dir_has_files(path: &Path) -> Result<bool> {
    if !path.exists() || !path.is_dir() {
        return Ok(false);
    }

    let mut read_dir = path
        .read_dir()
        .with_context(|| format!("cannot read dir {}", path.display()))?;
    Ok(read_dir.next().is_none())
}

/// Validates a directory path and creates the directory, if necessary
pub fn validate_dir(path: PathBuf, mkdir: bool) -> Result<PathBuf> {
    if path.exists() {
        if path.is_dir() {
            Ok(path)
        } else {
            Err(anyhow!("not a directory `{}`", path.display()))
        }
    } else if mkdir {
        create_dir_all(&path)?;
        Ok(path)
    } else {
        Err(anyhow!("path not found `{}`", path.display()))
    }
}

/// Validates a file path and creates a file
pub fn validate_file(path: &PathBuf, mkdir: bool) -> Result<File> {
    let parent = path.parent().ok_or(anyhow!(format!(
        "file with path `{}` has not parent",
        path.display()
    )))?;
    validate_dir(parent.to_path_buf(), mkdir)?;

    if path.exists() {
        if path.is_file() {
            let file = File::open(path)?;
            Ok(file)
        } else {
            Err(anyhow!("not a file `{}`", path.display()))
        }
    } else if mkdir {
        let file = File::create_new(path)?;
        Ok(file)
    } else {
        Err(anyhow!("path not found `{}`", path.display()))
    }
}
