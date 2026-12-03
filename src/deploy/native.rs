//! Build with flutter, then publish to the platform's store (port of `project_deploy_native`).
use super::ctx::Ctx;
use super::target::{Env, Target};
use super::tool::{Call, plain};
use super::{asc, brew, brew_linux, find, msstore, play, snap, windows_beta};
use actdevice::build::{Build, shown};
use actdevice::defines::World;
use actdevice::device::Platform;
use actdevice::manifest::load;
use anyhow::{Context, Result, anyhow, bail};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

fn flutter_target(target: Target) -> Option<&'static str> {
    match target {
        Target::Ios => Some("ipa"),
        Target::Android => Some("appbundle"),
        Target::Mas | Target::Homebrew => Some("macos"),
        Target::Windows => Some("windows"),
        Target::Linux => Some("linux"),
        Target::Web => None,
    }
}

/// iOS picks the project's `ios/ExportOptions.plist` so the archive is store-signed, not a dev export.
fn flutter_extra(target: Target, root: &Path) -> Vec<String> {
    if target == Target::Ios && root.join("ios/ExportOptions.plist").is_file() {
        return vec![
            "--export-options-plist".into(),
            "ios/ExportOptions.plist".into(),
        ];
    }
    vec![]
}

pub(super) fn in_root(c: &Ctx, prog: &str, args: &[&str]) -> Result<()> {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    c.tool
        .run(&Call {
            cwd: Some(c.root),
            ..plain(prog, &args)
        })
        // a `--dart-define=` value may be a secret: never in a message
        .with_context(|| format!("{prog} {} failed", shown(&args).join(" ")))
}

/// The machine as an app manifest reads it: the snapshotted variables and the files.
pub(super) struct Machine<'a>(pub(super) &'a super::vars::Vars);

impl World for Machine<'_> {
    fn var(&self, name: &str) -> Option<String> {
        if name == "HOME" {
            return Some(self.0.home.display().to_string());
        }
        self.0.var(name)
    }
    fn read(&self, path: &Path) -> Option<String> {
        fs::read_to_string(path).ok()
    }
}

fn platform(target: Target) -> Platform {
    match target {
        Target::Ios => Platform::Ios,
        Target::Android => Platform::Android,
        Target::Mas | Target::Homebrew => Platform::Macos,
        Target::Windows => Platform::Windows,
        Target::Linux => Platform::Linux,
        Target::Web => Platform::Web,
    }
}

/// What an app with an `actdevice.toml` adds to its store build: the publish flavor, the
/// marketing version of `pubspec.yaml`, the commit count as build number (Play and App Store
/// Connect refuse a number already used), and every define but the devices-only ones.
/// Nothing for a project without one.
pub(super) fn store_args(c: &mut Ctx, target: Target) -> Result<Vec<String>> {
    let world = Machine(c.vars);
    let Some(manifest) = load(c.root, &world).map_err(|e| anyhow!("{e}"))? else {
        return Ok(vec![]);
    };
    let (build, warnings) = manifest
        .publish_build(platform(target), &world)
        .map_err(|e| anyhow!("{e}"))?;
    for w in warnings {
        writeln!(c.err, "warn: {w}").context("writing a warning")?;
    }
    let pubspec = c.root.join("pubspec.yaml");
    let text =
        fs::read_to_string(&pubspec).with_context(|| format!("reading {}", pubspec.display()))?;
    let Some(version) = text
        .lines()
        .find_map(|l| l.strip_prefix("version:"))
        .and_then(|v| v.trim().split('+').next())
        .filter(|v| !v.is_empty())
    else {
        bail!("no version in {}", pubspec.display());
    };
    let count = ["rev-list", "--count", "HEAD"].map(String::from);
    let Some(number) = c.tool.capture(&Call {
        cwd: Some(c.root),
        ..plain("git", &count)
    })?
    else {
        bail!(
            "cannot count the commits of {}: the build number is that count",
            c.root.display()
        );
    };
    let mut args = vec![];
    if let Some(flavor) = &build.flavor {
        args.extend(["--flavor".to_string(), flavor.clone()]);
    }
    args.extend([
        "--build-name".to_string(),
        version.to_string(),
        "--build-number".to_string(),
        number.trim().to_string(),
    ]);
    args.extend(
        Build {
            flavor: None,
            ..build
        }
        .flutter_args(),
    );
    Ok(args)
}

fn clear(dir: &Path) -> Result<()> {
    match fs::remove_dir_all(dir) {
        Err(e) if e.kind() != ErrorKind::NotFound => {
            Err(e).with_context(|| format!("clearing {}", dir.display()))
        }
        _ => Ok(()), // nothing left over from an earlier build
    }
}

/// A plain `flutter build macos` only yields an unsigned `.app`; the App Store needs a signed installer
/// `.pkg` with the sandbox entitlement, so: signed archive, then export through the manual-signing plist.
fn macos_appstore_pkg(c: &mut Ctx) -> Result<()> {
    let options = c.root.join("macos/ExportOptions.plist");
    if !options.is_file() {
        bail!(
            "missing macos/ExportOptions.plist under {} (manual app-store signing).",
            c.root.display()
        );
    }
    let archive = c.root.join("build/macos/archive/Runner.xcarchive");
    let pkgdir = c.root.join("build/macos/pkg");
    let store = store_args(c, Target::Mas)?;
    let mut config = vec!["build", "macos", "--release", "--config-only"];
    config.extend(store.iter().map(String::as_str));
    in_root(c, "flutter", &config)?;
    clear(&archive)?;
    clear(&pkgdir)?;
    let (archive_s, pkgdir_s, options_s) = (
        archive.display().to_string(),
        pkgdir.display().to_string(),
        options.display().to_string(),
    );
    let build = [
        "-workspace",
        "macos/Runner.xcworkspace",
        "-scheme",
        "Runner",
        "-configuration",
        "Release",
        "-archivePath",
        &archive_s,
        "archive",
        "-allowProvisioningUpdates",
        "-quiet",
    ];
    in_root(c, "xcodebuild", &build)?;
    let export = [
        "-exportArchive",
        "-archivePath",
        &archive_s,
        "-exportPath",
        &pkgdir_s,
        "-exportOptionsPlist",
        &options_s,
        "-allowProvisioningUpdates",
    ];
    in_root(c, "xcodebuild", &export)?;
    if find::artifact(Target::Mas, c.root).is_none() {
        bail!("export produced no .pkg under {pkgdir_s}.");
    }
    Ok(())
}

/// Publishes the already-built artifact to its native channel.
fn publish(c: &mut Ctx, target: Target) -> Result<()> {
    match target {
        Target::Ios | Target::Mas => {
            let Some(artifact) = find::artifact(target, c.root) else {
                bail!(
                    "no {} artifact under {}/build.",
                    target.name(),
                    c.root.display()
                );
            };
            let kind = if target == Target::Ios {
                asc::Kind::Ios
            } else {
                asc::Kind::Macos
            };
            asc::upload(c, kind, &artifact)
        }
        Target::Android => play::upload(c),
        Target::Homebrew => brew::update(c),
        // a beta with a tarball is the Homebrew beta; anything else is the Snap Store
        Target::Linux if c.env == Env::Test && c.vars.var("BREW_LINUX_TARBALL").is_some() => {
            brew_linux::publish(c)
        }
        Target::Linux => snap::upload(c),
        // a beta with an .msix is the GitHub beta prerelease; anything else is the Microsoft Store
        Target::Windows if c.env == Env::Test && c.vars.var("BREW_WINDOWS_MSIX").is_some() => {
            windows_beta::publish(c)
        }
        Target::Windows => msstore::upload(c),
        Target::Web => bail!("no build recipe for 'web'"),
    }
}

fn plan(c: &mut Ctx, target: Target, flutter: &str) -> Result<()> {
    let root = c.root.display();
    let env = c.env.name();
    let line = if target == Target::Homebrew && brew::builds_dmg(c) {
        format!(
            "macOS Developer ID: flutter build + xcodebuild archive + export, notarize + staple, dmg (cwd {root}) then publish homebrew to {env}"
        )
    } else if target == Target::Mas {
        format!(
            "macOS App Store: flutter config-only + xcodebuild archive + export signed .pkg (cwd {root}) then upload to {env}"
        )
    } else {
        let extra: String = flutter_extra(target, c.root)
            .iter()
            .map(|a| format!("{a} "))
            .collect();
        format!(
            "flutter build {flutter} --release {extra}(cwd {root}) then publish {} to {env}",
            target.name()
        )
    };
    writeln!(c.out, "{line}").context("writing the plan")
}

/// Builds `target` in the project and publishes it; `dry_run` prints the plan and runs nothing.
pub fn deploy(c: &mut Ctx, target: Target, dry_run: bool) -> Result<()> {
    let Some(flutter) = flutter_target(target) else {
        bail!("no build recipe for '{}'", target.name());
    };
    if dry_run {
        return plan(c, target, flutter);
    }
    if target == Target::Mas {
        macos_appstore_pkg(c)?;
    } else if target == Target::Homebrew && brew::builds_dmg(c) {
        // the dmg pipeline builds with its own version flags
    } else {
        let store = store_args(c, target)?;
        let extra = flutter_extra(target, c.root);
        let mut args = vec!["build", flutter, "--release"];
        args.extend(store.iter().map(String::as_str));
        args.extend(extra.iter().map(String::as_str));
        in_root(c, "flutter", &args)?;
    }
    publish(c, target)
}

#[cfg(test)]
mod tests {
    include!("native_tests.rs");
}
