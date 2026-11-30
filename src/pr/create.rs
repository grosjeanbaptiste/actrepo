//! `actrepo pr create [--base B] [--title T] [--body D]` (port of dotfiles `project pr create`,
//! with flags in place of the fzf base picker; title and description are asked when not given).
use crate::scaffold::setup::Exec;
use actautoma::forge::{Forge, NewPullRequest};
use anyhow::{Result, bail};
use std::collections::BTreeSet;
use std::io::{BufRead, Write};
use std::path::Path;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Opts {
    pub base: Option<String>,
    pub title: Option<String>,
    pub body: Option<String>,
}

/// Base branches a PR may target: `master|main|develop|dev|staging|release/…`, sorted, unique.
pub fn candidates(remote_branches: &str) -> Vec<String> {
    const BASES: [&str; 6] = ["master", "main", "develop", "dev", "staging", "release/"];
    let found: BTreeSet<String> = remote_branches
        .lines()
        .map(|l| l.strip_prefix("origin/").unwrap_or(l))
        .filter(|l| BASES.iter().any(|b| l.starts_with(b)))
        .map(String::from)
        .collect();
    found.into_iter().collect()
}

fn base_branch(opts: &Opts, probe: &impl Exec, dir: &Path, out: &mut impl Write) -> Result<String> {
    if let Some(b) = &opts.base {
        return Ok(b.clone());
    }
    let raw = probe.run(
        "git",
        &["branch", "-r", "--format=%(refname:short)"],
        Some(dir),
    )?;
    let found = candidates(&raw);
    let [only] = &found[..] else {
        if found.is_empty() {
            bail!(
                "no base branch found (master, main, develop, dev, staging, release/…): pass --base"
            );
        }
        bail!("several base branches: {}: pass --base", found.join(", "));
    };
    writeln!(out, "Selected base branch: {only}\n")?;
    Ok(only.clone())
}

fn title(
    opts: &Opts,
    probe: &impl Exec,
    dir: &Path,
    input: &mut impl BufRead,
    out: &mut impl Write,
) -> Result<String> {
    if let Some(t) = &opts.title {
        return Ok(t.clone());
    }
    write!(
        out,
        "PR title (leave empty to use the last commit message): "
    )?;
    out.flush()?;
    let mut line = String::new();
    input.read_line(&mut line)?;
    let typed = line.trim_end_matches(['\n', '\r']);
    if !typed.is_empty() {
        return Ok(typed.to_string());
    }
    let log = probe.run("git", &["log", "-1", "--pretty=%B"], Some(dir))?;
    let subject = log.lines().next().unwrap_or_default().to_string();
    writeln!(out, "Using commit message: {subject}")?;
    Ok(subject)
}

fn body(opts: &Opts, input: &mut impl BufRead, out: &mut impl Write) -> Result<String> {
    if let Some(b) = &opts.body {
        return Ok(b.clone());
    }
    writeln!(
        out,
        "PR description (press Ctrl-D to finish, empty allowed):"
    )?;
    let mut text = String::new();
    for line in input.lines() {
        text.push_str(&line?);
        text.push('\n');
    }
    Ok(text)
}

/// The PR head: `<owner>:<branch>` in a fork clone (an `upstream` remote beside `origin`), whose PR
/// opens on the forked repository; the bare branch otherwise.
fn head_ref(probe: &impl Exec, dir: &Path, branch: &str) -> String {
    let url = |name: &str| {
        probe
            .run("git", &["remote", "get-url", name], Some(dir))
            .map(|u| u.trim().to_string())
            .unwrap_or_default()
    };
    if url("upstream").is_empty() {
        return branch.to_string();
    }
    match owner(&url("origin")) {
        Some(o) => format!("{o}:{branch}"),
        None => branch.to_string(),
    }
}

/// `me` in `git@github.com:me/r.git` or `https://github.com/me/r(.git)`.
fn owner(url: &str) -> Option<&str> {
    let path = url
        .split_once("://")
        .map(|(_, rest)| rest.split_once('/').map_or("", |(_, p)| p))
        .or_else(|| url.split_once(':').map(|(_, p)| p))?;
    path.split('/').next().filter(|o| !o.is_empty())
}

pub fn run(
    opts: &Opts,
    probe: &impl Exec,
    forge: &impl Forge,
    dir: &Path,
    input: &mut impl BufRead,
    out: &mut impl Write,
) -> Result<()> {
    let head = probe.run("git", &["branch", "--show-current"], Some(dir))?;
    let head = head.trim();
    if head.is_empty() {
        bail!("Could not determine current branch.");
    }
    if head == "main" || head == "master" {
        bail!("You are already on {head}. Create a feature branch first.");
    }
    writeln!(out, "Current branch: {head}\n")?;
    let base = base_branch(opts, probe, dir, out)?;
    let title = title(opts, probe, dir, input, out)?;
    let body = body(opts, input, out)?;
    writeln!(out, "\nDiff against {base}:")?;
    let range = format!("{base}...{head}");
    let stat = probe.run("git", &["diff", "--stat", &range], Some(dir))?;
    if stat.trim().is_empty() {
        bail!("No changes detected between {base} and {head}.");
    }
    write!(out, "{stat}")?;
    writeln!(out, "\nCreating pull request...")?;
    let url = forge.create_pr(&NewPullRequest {
        base,
        head: head_ref(probe, dir, head),
        title,
        body,
    })?;
    writeln!(out, "{url}")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    include!("create_tests.rs");
}
