//! `actrepo <repo> <app> run|install|gen`: the request carried out on this machine.
use super::app::{Verb, app_dir, parse};
use crate::registry::file::{path, read};
use crate::run::resolve;
use actdevice::codegen::commands;
use actdevice::device::Device;
use actdevice::exec::{Runner, System};
use actdevice::manifest::load;
use actdevice::plan::Action;
use actdevice::project::Kind;
use actdevice::session::{discover, execute, names};
use anyhow::{Context, Result, anyhow, bail};
use std::path::{Path, PathBuf};

/// The generators of the app in `dir` for the set `set`, in order.
pub fn generate(runner: &impl Runner, dir: &Path, set: &str) -> Result<()> {
    let Some(manifest) = load(dir, runner).map_err(|e| anyhow!("{e}"))? else {
        bail!("no actdevice.toml in {}", dir.display());
    };
    for command in commands(&manifest.codegen, Some(set), dir).map_err(|e| anyhow!("{e}"))? {
        runner.run(&command).map_err(|e| anyhow!("{e}"))?;
    }
    Ok(())
}

/// `install` on every device in reach (no simulator: one is in reach only once booted), each
/// failure said and counted; an error when none is in reach or any failed.
pub fn install_everywhere(
    devices: &[Device],
    install: &mut dyn FnMut(&Device) -> Result<()>,
    say: &mut dyn FnMut(&str),
) -> Result<()> {
    let reach: Vec<_> = devices.iter().filter(|d| !d.simulated).collect();
    if reach.is_empty() {
        bail!("no device in reach to install on: connect one");
    }
    let mut failed = 0;
    for device in &reach {
        say(&format!("install on {} ({})", device.name, device.id));
        if let Err(e) = install(device) {
            say(&format!("install on {} failed: {e:#}", device.name));
            failed += 1;
        }
    }
    if failed > 0 {
        bail!("install failed on {failed} of {} devices", reach.len());
    }
    Ok(())
}

/// `<repo> <app> ...` when `<app>` is an app of the registered `<repo>` (it has an `actdevice.toml`).
pub fn app_of(args: &[String]) -> Option<PathBuf> {
    let (repo, app) = (args.first()?, args.get(1)?);
    let entries = read(&path(|k| std::env::var(k).ok()).ok()?).ok()?;
    app_dir(&resolve(repo, &entries).ok()?, app)
}

/// Carries out `<repo> <app> run|install|gen ...` for the app in `dir`.
pub fn command(args: &[String], dir: &Path) -> Result<()> {
    let req = parse(args)?;
    let warn = &mut |w: &str| eprintln!("warn: {w}");
    let build = req.build();
    let one = |action, device: &str| {
        execute(
            &System,
            Kind::Flutter,
            dir,
            action,
            device,
            &build,
            &mut |w| eprintln!("warn: {w}"),
        )
        .map_err(|e| anyhow!("{e}"))
        .with_context(|| format!("{} on {device}", req.app))
    };
    match (req.verb, req.device.as_deref()) {
        (Verb::Gen, _) => generate(&System, dir, req.codegen.as_deref().unwrap_or("full")),
        (Verb::Run, Some(device)) => one(Action::Run, device),
        (Verb::Install, Some(device)) => one(Action::Install, device),
        (Verb::Run, None) => {
            let found = discover(&System).map_err(|e| anyhow!("{e}"))?;
            found.warnings.iter().for_each(|w| warn(w));
            bail!("name the device to run on:\n{}", names(&found).join("\n"))
        }
        (Verb::Install, None) => {
            let found = discover(&System).map_err(|e| anyhow!("{e}"))?;
            found.warnings.iter().for_each(|w| warn(w));
            // ponytail: each install lists the devices again (~2 s); pass the device through if it matters.
            install_everywhere(
                &found.devices,
                &mut |d| one(Action::Install, &d.id),
                &mut |s| eprintln!("{s}"),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use actdevice::device::Platform;

    fn dev(id: &str, name: &str, simulated: bool) -> Device {
        Device {
            id: id.into(),
            name: name.into(),
            platform: Platform::Ios,
            simulated,
        }
    }

    fn app(tag: &str, manifest: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("actrepo-gen-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p); // a leftover of a crashed run
        std::fs::create_dir_all(&p).unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(p.join("actdevice.toml"), manifest).unwrap_or_else(|e| panic!("{e}"));
        p
    }

    const STEPS: &str = r#"
[codegen]
default = "slang"

[[codegen.step]]
sets = ["full"]
dir = "."
run = ["touch", "full-ran"]

[[codegen.step]]
sets = ["slang", "full"]
dir = "."
run = ["touch", "slang-ran"]
"#;

    #[test]
    fn gen_runs_every_step_of_the_set_in_the_app() {
        let dir = app("full", STEPS);
        generate(&System, &dir, "full").unwrap_or_else(|e| panic!("{e}"));
        assert!(dir.join("full-ran").exists() && dir.join("slang-ran").exists());
    }

    #[test]
    fn gen_of_a_smaller_set_leaves_the_other_steps_alone() {
        let dir = app("slang", STEPS);
        generate(&System, &dir, "slang").unwrap_or_else(|e| panic!("{e}"));
        assert!(!dir.join("full-ran").exists() && dir.join("slang-ran").exists());
    }

    #[test]
    fn gen_of_an_unknown_set_names_the_known_ones() {
        let dir = app("unknown", STEPS);
        let e = generate(&System, &dir, "ful")
            .err()
            .unwrap_or_else(|| panic!("expected an error"))
            .to_string();
        assert!(e.contains("full, slang, off"), "{e}");
    }

    #[test]
    fn gen_without_a_manifest_is_an_error() {
        let dir = app("none", "");
        std::fs::remove_file(dir.join("actdevice.toml")).unwrap_or_else(|e| panic!("{e}"));
        assert!(generate(&System, &dir, "full").is_err());
    }

    #[test]
    fn install_reaches_every_device_but_the_simulators() {
        let devices = [
            dev("host", "GIBS - Pro", false),
            dev("U1", "iPhone 15", true),
            dev("A1", "GIBS Mini", false),
        ];
        let mut done = vec![];
        install_everywhere(
            &devices,
            &mut |d| {
                done.push(d.id.clone());
                Ok(())
            },
            &mut |_| {},
        )
        .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(done, ["host", "A1"]);
    }

    #[test]
    fn one_failure_does_not_stop_the_others_and_fails_the_whole() {
        let devices = [dev("A1", "GIBS Mini", false), dev("A2", "GIBS AIR", false)];
        let (mut done, mut said) = (vec![], vec![]);
        let err = install_everywhere(
            &devices,
            &mut |d| {
                done.push(d.id.clone());
                anyhow::ensure!(d.id != "A1", "devicectl exited with 1");
                Ok(())
            },
            &mut |s| said.push(s.to_owned()),
        )
        .err()
        .unwrap_or_else(|| panic!("expected an error"));
        assert_eq!(done, ["A1", "A2"]);
        assert!(err.to_string().contains("1 of 2"), "{err}");
        assert!(
            said.iter()
                .any(|s| s.contains("GIBS Mini") && s.contains("exited with 1")),
            "{said:?}"
        );
    }

    #[test]
    fn no_device_in_reach_is_an_error() {
        let devices = [dev("U1", "iPhone 15", true)];
        let err = install_everywhere(&devices, &mut |_| Ok(()), &mut |_| {})
            .err()
            .unwrap_or_else(|| panic!("expected an error"));
        assert!(err.to_string().contains("no device"), "{err}");
    }
}
