//! `.worktrees/` sits inside the main checkout: without an exclude line, `git status` there
//! shows it untracked, and the merge then refuses to update a "dirty" base (actcdi #14, #15).
//! The line goes in `info/exclude`, local to the clone: no tracked file changes.
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

pub const LINE: &str = "/.worktrees/";

/// Adds [`LINE`] to `<git_common_dir>/info/exclude` unless a line hiding `.worktrees` is there.
pub fn exclude_worktrees(git_common_dir: &Path) -> Result<()> {
    let info = git_common_dir.join("info");
    let file = info.join("exclude");
    let shown = file.display();
    let current = match fs::read_to_string(&file) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e).with_context(|| format!("cannot read {shown}")),
    };
    if current
        .lines()
        .any(|l| l.trim().trim_matches('/') == ".worktrees")
    {
        return Ok(());
    }
    let sep = if current.is_empty() || current.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    fs::create_dir_all(&info).with_context(|| format!("cannot create {}", info.display()))?;
    fs::write(&file, format!("{current}{sep}{LINE}\n"))
        .with_context(|| format!("cannot write {shown}"))
}

#[cfg(test)]
mod tests {
    include!("exclude_tests.rs");
}
