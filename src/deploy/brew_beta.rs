//! Homebrew beta channel, pure part: version, tag, asset name and the `@beta` cask made from the stable one.
//! The beta is a GitHub prerelease `v<version>-beta.<build>`; its cask conflicts with the stable cask.
use actautoma::forge::Release;
use anyhow::{Result, bail};
use std::collections::HashSet;

/// `1.2.3` (a pubspec `+build` suffix is dropped) and a build number: `1.2.3-beta.42`.
pub fn beta_version(version: &str, build: u64) -> String {
    let base = version.split('+').next().unwrap_or(version);
    format!("{base}-beta.{build}")
}

pub fn tag(version: &str) -> String {
    format!("v{version}")
}

/// The cask url is `<App>-<version>.dmg`, so the beta asset carries the beta version.
pub fn asset_name(app: &str, version: &str) -> String {
    format!("{app}-{version}.dmg")
}

/// The `<name>` of a `cask "<name>" do` line.
fn cask_name(line: &str) -> Option<&str> {
    line.strip_prefix("cask \"")?.strip_suffix("\" do")
}

/// The `@beta` cask of a stable cask: renamed, in conflict with the stable one, `desc` marked.
pub fn beta_cask(stable: &str) -> Result<String> {
    let Some(name) = stable.lines().find_map(cask_name) else {
        bail!("not a stable cask: no `cask \"<name>\" do` line.");
    };
    if name.ends_with("@beta") {
        bail!("already a beta cask: {name}.");
    }
    let mut out = String::new();
    for line in stable.lines() {
        out.push_str(&beta_line(line, name));
        out.push('\n');
    }
    Ok(out)
}

fn beta_line(line: &str, name: &str) -> String {
    if cask_name(line).is_some() {
        return format!("cask \"{name}@beta\" do\n  conflicts_with cask: \"{name}\"");
    }
    let trimmed = line.trim_start();
    if let Some(d) = plain_quoted(trimmed, "desc") {
        return format!("  desc \"{d} (beta)\"");
    }
    if let Some(n) = plain_quoted(trimmed, "name") {
        return format!("  name \"{n} Beta\"");
    }
    // The beta is told apart where the person sees it: installed as `<App> Beta.app`.
    if let Some(stem) = plain_quoted(trimmed, "app").and_then(|a| a.strip_suffix(".app")) {
        return format!("  app \"{stem}.app\", target: \"{stem} Beta.app\"");
    }
    line.to_string()
}

/// The `<value>` of a `<key> "<value>"` line, only when nothing follows the closing quote.
fn plain_quoted<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let value = line
        .strip_prefix(key)?
        .strip_prefix(" \"")?
        .strip_suffix('"')?;
    (!value.contains('"')).then_some(value)
}

/// The beta prereleases nobody needs: walked newest build first, a beta is stale when every
/// file it carries (named without its version) is already on a newer beta. A beta holding the
/// only `.msix` or Linux tarball stays, whatever platforms the newer betas were published for.
pub fn stale_betas(releases: &[Release]) -> Vec<String> {
    let mut betas: Vec<(u64, &Release)> = releases
        .iter()
        .filter(|r| r.prerelease)
        .filter_map(|r| Some((r.tag.rsplit_once("-beta.")?.1.parse().ok()?, r)))
        .collect();
    betas.sort_by_key(|b| std::cmp::Reverse(b.0));
    let mut carried = HashSet::new();
    let mut stale = vec![];
    for (i, (_, beta)) in betas.into_iter().enumerate() {
        let version = beta.tag.strip_prefix('v').unwrap_or(&beta.tag);
        let kinds: Vec<String> = beta.assets.iter().map(|a| a.replace(version, "")).collect();
        if i > 0 && kinds.iter().all(|k| carried.contains(k)) {
            stale.push(beta.tag.clone());
        }
        carried.extend(kinds);
    }
    stale
}

#[cfg(test)]
mod tests {
    include!("brew_beta_tests.rs");
}
