//! Git actions for the firmware repo: status, diff, explicit commit, push.
//! Never resets, never checks out, never stages anything not named.

use serde::Serialize;
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum GitError {
    #[error("git: {0}")]
    Git(#[from] git2::Error),
    #[error("{0}")]
    Other(String),
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FileStatus {
    pub path: String,
    pub state: String,
}

pub fn status(repo: &Path) -> Result<Vec<FileStatus>, GitError> {
    let repo = git2::Repository::open(repo)?;
    let mut opts = git2::StatusOptions::new();
    opts.include_untracked(true).recurse_untracked_dirs(true);
    let statuses = repo.statuses(Some(&mut opts))?;
    let mut out = Vec::new();
    for entry in statuses.iter() {
        let s = entry.status();
        let state = if s.intersects(git2::Status::WT_NEW | git2::Status::INDEX_NEW) {
            "new"
        } else if s.intersects(git2::Status::WT_DELETED | git2::Status::INDEX_DELETED) {
            "deleted"
        } else if s.intersects(
            git2::Status::WT_MODIFIED | git2::Status::INDEX_MODIFIED | git2::Status::WT_RENAMED,
        ) {
            "modified"
        } else {
            continue;
        };
        if let Some(path) = entry.path() {
            out.push(FileStatus { path: path.to_string(), state: state.to_string() });
        }
    }
    Ok(out)
}

pub fn diff_workdir(repo: &Path) -> Result<String, GitError> {
    let repo = git2::Repository::open(repo)?;
    let head_tree = repo.head().ok().and_then(|h| h.peel_to_tree().ok());
    let mut opts = git2::DiffOptions::new();
    opts.include_untracked(true).show_untracked_content(true);
    let diff = repo.diff_tree_to_workdir_with_index(head_tree.as_ref(), Some(&mut opts))?;
    let mut text = String::new();
    diff.print(git2::DiffFormat::Patch, |_d, _h, line| {
        let origin = line.origin();
        if matches!(origin, '+' | '-' | ' ') {
            text.push(origin);
        }
        text.push_str(std::str::from_utf8(line.content()).unwrap_or("<non-utf8>"));
        true
    })?;
    Ok(text)
}

pub fn commit_paths(repo_path: &Path, paths: &[String], message: &str) -> Result<String, GitError> {
    if paths.is_empty() {
        return Err(GitError::Other("no files chosen for the commit".into()));
    }
    let repo = git2::Repository::open(repo_path)?;
    let mut index = repo.index()?;
    for p in paths {
        let rel = Path::new(p);
        if repo_path.join(rel).exists() {
            index.add_path(rel)?;
        } else {
            index.remove_path(rel)?;
        }
    }
    index.write()?;
    let tree = repo.find_tree(index.write_tree()?)?;
    let sig = repo.signature()?;
    let parent = repo.head()?.peel_to_commit()?;
    let oid = repo.commit(Some("HEAD"), &sig, &sig, message, &tree, &[&parent])?;
    Ok(oid.to_string()[..7].to_string())
}

/// Push HEAD through system git: credential helpers and ssh agents just work.
pub fn push_head(repo: &Path) -> Result<String, GitError> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["push", "origin", "HEAD"])
        .output()
        .map_err(|e| GitError::Other(format!("cannot run git: {e}")))?;
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    if out.status.success() {
        Ok(stderr)
    } else {
        Err(GitError::Other(stderr))
    }
}
