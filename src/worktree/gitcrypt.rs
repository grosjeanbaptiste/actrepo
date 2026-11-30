//! git-crypt 0.8 reads its key under `git rev-parse --git-dir`, which in a linked worktree is
//! `<common>/worktrees/<name>`, not the shared folder holding the key: the checkout of an
//! encrypted file then fails (AGWA/git-crypt#105, unfixed upstream). The worktree's own git
//! folder gets a `git-crypt` link to the shared one, so every worktree reads the one key.
use anyhow::{Context, Result};
use std::path::Path;

pub const DIR: &str = "git-crypt";

/// True when the repository whose shared git folder is `common` was unlocked by git-crypt.
pub fn unlocked(common: &Path) -> bool {
    common.join(DIR).is_dir()
}

/// Links `<own>/git-crypt` to `<common>/git-crypt`; an entry already there is an error.
pub fn share_key(common: &Path, own: &Path) -> Result<()> {
    let link = own.join(DIR);
    std::os::unix::fs::symlink(common.join(DIR), &link)
        .with_context(|| format!("cannot link the git-crypt key at {}", link.display()))
}

#[cfg(test)]
mod tests {
    include!("gitcrypt_tests.rs");
}
