//! `actrepo skills link [--dry-run]`, wired to the registry and to the skill
//! folder of every agent: `~/.claude/skills` (Claude Code, opencode) and
//! `~/.agents/skills` (Codex, opencode).
use super::plan::{Step, apply, only, plan};
use crate::registry::file::{self, Entry};
use anyhow::{Context, Result, bail};
use std::io::Write;
use std::path::{Path, PathBuf};

/// The skill folders the agents read, in the order they are linked.
pub fn skills_dirs(home: &Path) -> [PathBuf; 2] {
    [home.join(".claude/skills"), home.join(".agents/skills")]
}

/// Link the named skills into every folder; a conflict in one folder does not
/// stop the others, and every conflict is reported together at the end.
pub fn link_into(
    entries: &[Entry],
    dirs: &[PathBuf],
    names: &[String],
    dry_run: bool,
    out: &mut dyn Write,
) -> Result<()> {
    let mut failed = Vec::new();
    for dir in dirs {
        let steps = only(plan(entries, dir)?, names)?;
        for s in &steps {
            let line = match s {
                Step::Link { name, link, .. } => format!("link     {name} -> {}", link.display()),
                Step::Linked { name } => format!("linked   {name} in {}", dir.display()),
                Step::Conflict { name, reason } => format!("conflict {name}: {reason}"),
            };
            writeln!(out, "{line}").context("cannot write the report")?;
        }
        if !dry_run && let Err(e) = apply(&steps) {
            failed.push(format!("{e:#}"));
        }
    }
    if !failed.is_empty() {
        bail!("{}", failed.join("\n"));
    }
    Ok(())
}

pub fn run_link(names: &[String], dry_run: bool) -> Result<()> {
    let entries = file::read(&file::path(|k| std::env::var(k).ok())?)?;
    let home = std::env::var("HOME").context("HOME is not set")?;
    let dirs = skills_dirs(Path::new(&home));
    link_into(
        &entries,
        &dirs,
        names,
        dry_run,
        &mut std::io::stdout().lock(),
    )
}
