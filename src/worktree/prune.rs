//! `actrepo worktree prune`: the work is `actautoma clean`; this adapts the repository's command
//! runner to it and prints each step.
use crate::scaffold::setup::Exec;
use actautoma::forge::{Error, Runner};
use anyhow::{Context, Result};
use std::io::Write;
use std::path::Path;

/// Runs `actautoma`'s git calls through the command runner of this crate.
struct ExecRunner<'a, E: Exec>(&'a E);

impl<E: Exec> Runner for ExecRunner<'_, E> {
    fn run(&self, program: &str, args: &[&str], dir: Option<&Path>) -> Result<String, Error> {
        self.0
            .run(program, args, dir)
            .map_err(|e| Error::Run(format!("{e:#}")))
    }
}

/// Returns how many worktrees and branches were (or, with `dry_run`, would be) removed.
pub fn prune(
    act: &impl Exec,
    dir: &Path,
    base: &str,
    dry_run: bool,
    out: &mut impl Write,
) -> Result<usize> {
    let steps = actautoma::clean::clean(&ExecRunner(act), dir, base, !dry_run)
        .context("actautoma clean")?;
    let verb = if dry_run { "would remove" } else { "removed" };
    let mut removed = 0;
    for step in steps {
        match step {
            actautoma::clean::Step::Removed { branch, tip } => {
                writeln!(out, "{verb} {branch} {tip}")?;
                removed += 1;
            }
            actautoma::clean::Step::Kept { branch, reason } => {
                writeln!(out, "kept {branch}: {reason}")?;
            }
        }
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    include!("prune_tests.rs");
}
