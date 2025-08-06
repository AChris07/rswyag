#[path = "../utils.rs"]
mod utils;

use anyhow::{Context, Result, anyhow};
use configparser::ini::Ini;

use std::collections::HashMap;
use std::fs::create_dir_all;
use std::io::Write;
use std::path::{Path, PathBuf};

/// A git repository
pub struct GitRepository {
    worktree: PathBuf,
    gitdir: PathBuf,
    conf: HashMap<String, HashMap<String, Option<String>>>,
}

impl GitRepository {
    fn new(path: PathBuf, force: bool) -> Result<Self> {
        if !path.exists() {
            create_dir_all(&path)
                .with_context(|| format!("could not create worktree `{}`", path.display()))?;
        }

        if !path.is_dir() {
            return Err(anyhow!("worktree is not a directory `{}`", path.display()));
        }

        let gitdir = path.join(".git");

        if !(force || gitdir.is_dir()) {
            return Err(anyhow!("not a git repository `{}`", gitdir.display()));
        }

        if utils::dir_has_files(&gitdir)? {
            return Err(anyhow!("git directory is not empty `{}`", gitdir.display()));
        }

        let config_path = gitdir.join(Path::new("config"));
        utils::validate_file(&config_path, force).with_context(|| "configuration file missing")?;

        let mut config = Ini::new();
        let conf = config
            .load(config_path.into_os_string().into_string().unwrap())
            .unwrap();

        if !force {
            let vers = conf
                .get("core")
                .and_then(|inner| inner.get("repositoryformatversion"))
                .and_then(|val| val.as_ref())
                .map(|s| s.as_str())
                .unwrap_or("");
            if vers != "0" {
                return Err(anyhow!("Unsupported repositoryformatversion: {vers}"));
            }
        }

        Ok(GitRepository {
            worktree: path,
            gitdir,
            conf,
        })
    }

    fn repo_path(&self, path_str: &str) -> PathBuf {
        self.gitdir.join(Path::new(path_str))
    }

    fn repo_default_config() -> Ini {
        let mut config = Ini::new();

        config.set("core", "repositoryformatversion", Some("0".to_string()));
        config.set("core", "filemode", Some("false".to_string()));
        config.set("core", "bare", Some("false".to_string()));

        config
    }

    fn repo_find(path: &Path) -> Option<GitRepository> {
        if path.join(".git").is_dir() {
            return GitRepository::new(path.to_path_buf(), false).ok();
        }

        match path.parent() {
            Some(parent_path) => GitRepository::repo_find(parent_path),
            None => None,
        }
    }
}

/// Create a new repository at path.
pub fn repository_create(path: PathBuf) -> Result<GitRepository> {
    let force = true;
    let repo = GitRepository::new(path, force)?;

    utils::validate_dir(repo.repo_path("branches"), force).with_context(|| "branches missing")?;
    utils::validate_dir(repo.repo_path("objects"), force).with_context(|| "objects missing")?;
    utils::validate_dir(repo.repo_path("refs/tags"), force).with_context(|| "tags missing")?;
    utils::validate_dir(repo.repo_path("refs/heads"), force).with_context(|| "heads missing")?;
    utils::validate_file(&repo.repo_path("description"), force)
        .with_context(|| "description missing")?
        .write_all(b"Unnamed repository; edit this file 'description' to name the repository.\n")?;
    utils::validate_file(&repo.repo_path("HEAD"), force)
        .with_context(|| "HEAD missing")?
        .write_all(b"ref: refs/heads/master\n")?;
    let config_path = repo.repo_path("config");
    utils::validate_file(&config_path, force)
        .with_context(|| "config missing")
        .and_then(|_file| {
            GitRepository::repo_default_config()
                .write(&config_path)
                .with_context(|| "error writing config file")
        })?;

    Ok(repo)
}
