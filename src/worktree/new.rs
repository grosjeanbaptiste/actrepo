//! `actrepo worktree new BRANCH`: a linked worktree on a new branch cut from `origin/<base>`.
//! The branch is added with `--no-track` (git would otherwise track `origin/<base>`, and a `git
//! pull` would merge the base into the work), then pushed with `-u`: it tracks its own remote copy.
use crate::scaffold::setup::Exec;
use crate::worktree::gitcrypt;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// The shared git folder and the folder of the main worktree, found from `dir` even inside a
/// linked worktree.
fn main_root(act: &impl Exec, dir: &Path) -> Result<(PathBuf, PathBuf)> {
    let common = act.run(
        "git",
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        Some(dir),
    )?;
    let common = PathBuf::from(common.trim());
    let root = common
        .parent()
        .map(Path::to_path_buf)
        .with_context(|| format!("no repository folder above {}", common.display()))?;
    Ok((common, root))
}

/// `git worktree add`. In a git-crypt repository the files are checked out only once the
/// worktree's git folder links the shared key (see [`crate::worktree::gitcrypt`]).
fn add(
    act: &impl Exec,
    dir: &Path,
    common: &Path,
    path: &Path,
    branch: &str,
    base: &str,
) -> Result<()> {
    let from = format!("origin/{base}");
    let crypt = gitcrypt::unlocked(common);
    let shown = path.display().to_string();
    let mut args = vec!["worktree", "add", "--no-track", "-b", branch, &shown, &from];
    if crypt {
        args.insert(2, "--no-checkout");
    }
    act.run("git", &args, Some(dir))
        .with_context(|| format!("cannot create branch {branch} from {from}"))?;
    if !crypt {
        return Ok(());
    }
    let own = act.run(
        "git",
        &["rev-parse", "--path-format=absolute", "--git-dir"],
        Some(path),
    )?;
    gitcrypt::share_key(common, Path::new(own.trim()))?;
    act.run("git", &["read-tree", "-m", "-u", "HEAD"], Some(path))
        .with_context(|| format!("cannot check out the files of {shown}"))?;
    Ok(())
}

pub fn create(act: &impl Exec, dir: &Path, branch: &str, base: &str) -> Result<PathBuf> {
    let (common, root) = main_root(act, dir)?;
    // before the worktree exists: a failure here leaves nothing half-made
    crate::worktree::exclude::exclude_worktrees(&common)?;
    let path = root.join(".worktrees").join(branch.replace('/', "-"));
    add(act, dir, &common, &path, branch, base)?;
    // The branch exists on the remote from its first second, and tracks that copy: a bare
    // `git push` or `git pull` in the worktree then acts on the branch, never on the base.
    act.run("git", &["push", "-u", "origin", branch], Some(&path))
        .with_context(|| {
            format!(
                "worktree {} created but cannot push branch {branch} to origin",
                path.display()
            )
        })?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    include!("new_tests.rs");
}
