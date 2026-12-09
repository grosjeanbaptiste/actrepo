//! `actrepo <repo> <app> run|install|gen`: the request carried out on this machine.
use super::app::{Verb, app_dir, parse};
use crate::deploy::command::{Args, command_line};
use crate::deploy::headroom::{check, needed};
use crate::deploy::plan::plan;
use crate::deploy::target::{Env, Target};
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
pub fn generate(runner: &impl Runner, dir: &Path, set: Option<&str>) -> Result<()> {
    let Some(manifest) = load(dir, runner).map_err(|e| anyhow!("{e}"))? else {
        bail!("no actdevice.toml in {}", dir.display());
    };
    for command in commands(&manifest.codegen, set, dir).map_err(|e| anyhow!("{e}"))? {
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

/// What a publish needs of the machine: the question, the disk, the deploy of one channel.
pub struct Publisher<'a> {
    pub confirm: &'a mut dyn FnMut(&str) -> Result<bool>,
    pub headroom: &'a mut dyn FnMut() -> Result<u64>,
    pub deploy: &'a mut dyn FnMut(Env, Target) -> Result<()>,
    pub say: &'a mut dyn FnMut(&str),
}

/// Says the plan, asks once (unless `yes`), checks the disk before a store build, then deploys
/// each channel; a failure is said and counted, the others still run.
pub fn publish(steps: &[(Env, Target)], yes: bool, p: &mut Publisher) -> Result<()> {
    let label = |(env, t): &(Env, Target)| format!("{} ({})", t.name(), env.name());
    for (env, t) in steps {
        (p.say)(&format!("{}: {}", env.name(), t.name()));
    }
    if !yes && !(p.confirm)("Publish the channels above?")? {
        bail!("Aborted.");
    }
    let apple = |(_, t): &&(Env, Target)| matches!(t, Target::Ios | Target::Mas | Target::Homebrew);
    if steps.iter().any(|s| apple(&s)) {
        let free = (p.headroom)()?;
        (p.say)(&format!("disk: {free} GB free"));
    }
    let mut failed = vec![];
    for step in steps {
        (p.say)(&format!("publishing {}", label(step)));
        if let Err(e) = (p.deploy)(step.0, step.1) {
            (p.say)(&format!("publish {} failed: {e:#}", label(step)));
            failed.push(label(step));
        }
    }
    if !failed.is_empty() {
        bail!(
            "publish failed on {} of {}: {}",
            failed.len(),
            steps.len(),
            failed.join(", ")
        );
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
        (Verb::Publish, _) => {
            let steps = plan(&req.publish)?;
            generate(&System, dir, req.codegen.as_deref())?;
            publish(
                &steps,
                req.yes,
                &mut Publisher {
                    confirm: &mut |q| {
                        eprint!("{q} [y/N] ");
                        let mut reply = String::new();
                        std::io::stdin().read_line(&mut reply)?;
                        Ok(matches!(reply.trim(), "y" | "Y" | "yes" | "YES"))
                    },
                    headroom: &mut || {
                        let df = std::process::Command::new("df")
                            .arg("-Pk")
                            .arg(dir)
                            .output()?;
                        let needed = needed(std::env::var("ACTEBLE_MIN_FREE_GB").ok().as_deref())?;
                        check(&String::from_utf8_lossy(&df.stdout), needed)
                    },
                    deploy: &mut |env, t| {
                        command_line(Args {
                            env: env.name().into(),
                            target: t.name().into(),
                            path: dir.display().to_string(),
                            project: None,
                            yes: true,
                            dry_run: false,
                            store_page: false,
                        })
                    },
                    say: &mut |s| eprintln!("{s}"),
                },
            )
        }
        (Verb::Gen, _) => generate(&System, dir, Some(req.codegen.as_deref().unwrap_or("full"))),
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
        generate(&System, &dir, Some("full")).unwrap_or_else(|e| panic!("{e}"));
        assert!(dir.join("full-ran").exists() && dir.join("slang-ran").exists());
    }

    #[test]
    fn gen_of_a_smaller_set_leaves_the_other_steps_alone() {
        let dir = app("slang", STEPS);
        generate(&System, &dir, Some("slang")).unwrap_or_else(|e| panic!("{e}"));
        assert!(!dir.join("full-ran").exists() && dir.join("slang-ran").exists());
    }

    #[test]
    fn gen_of_an_unknown_set_names_the_known_ones() {
        let dir = app("unknown", STEPS);
        let e = generate(&System, &dir, Some("ful"))
            .err()
            .unwrap_or_else(|| panic!("expected an error"))
            .to_string();
        assert!(e.contains("full, slang, off"), "{e}");
    }

    #[test]
    fn gen_without_a_manifest_is_an_error() {
        let dir = app("none", "");
        std::fs::remove_file(dir.join("actdevice.toml")).unwrap_or_else(|e| panic!("{e}"));
        assert!(generate(&System, &dir, Some("full")).is_err());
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

    struct Machine {
        answer: bool,
        free: Result<u64, &'static str>,
        failing: Option<Target>,
        asked: Vec<String>,
        measured: usize,
        deployed: Vec<String>,
        said: Vec<String>,
    }

    fn machine() -> Machine {
        Machine {
            answer: true,
            free: Ok(50),
            failing: None,
            asked: vec![],
            measured: 0,
            deployed: vec![],
            said: vec![],
        }
    }

    fn publish_on(m: &mut Machine, steps: &[(Env, Target)], yes: bool) -> Result<()> {
        let (answer, free, failing) = (m.answer, m.free, m.failing);
        let (asked, measured, deployed, said) =
            (&mut m.asked, &mut m.measured, &mut m.deployed, &mut m.said);
        publish(
            steps,
            yes,
            &mut Publisher {
                confirm: &mut |q| {
                    asked.push(q.to_owned());
                    Ok(answer)
                },
                headroom: &mut || {
                    *measured += 1;
                    free.map_err(|e| anyhow::anyhow!(e))
                },
                deploy: &mut |env, t| {
                    deployed.push(format!("{}:{}", env.name(), t.name()));
                    anyhow::ensure!(Some(t) != failing, "{} upload refused", t.name());
                    Ok(())
                },
                say: &mut |s| said.push(s.to_owned()),
            },
        )
    }

    use Env::{Prod, Test};
    use Target::{Android, Homebrew, Ios, Web};

    #[test]
    fn the_plan_is_said_and_asked_once_then_run_in_order() {
        let mut m = machine();
        publish_on(&mut m, &[(Test, Ios), (Test, Homebrew), (Prod, Web)], false)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(m.asked.len(), 1);
        assert!(
            m.said.iter().any(|s| s.contains("prod: web")),
            "{:?}",
            m.said
        );
        assert_eq!(m.deployed, ["test:ios", "test:homebrew", "prod:web"]);
    }

    #[test]
    fn a_no_publishes_nothing() {
        let mut m = Machine {
            answer: false,
            ..machine()
        };
        let e = publish_on(&mut m, &[(Prod, Ios)], false)
            .err()
            .map(|e| e.to_string());
        assert_eq!(e.as_deref(), Some("Aborted."));
        assert!(m.deployed.is_empty() && m.measured == 0);
    }

    #[test]
    fn yes_does_not_ask() {
        let mut m = machine();
        publish_on(&mut m, &[(Prod, Android)], true).unwrap_or_else(|e| panic!("{e}"));
        assert!(m.asked.is_empty());
        assert_eq!(m.deployed, ["prod:android"]);
    }

    #[test]
    fn the_disk_is_measured_once_before_an_apple_build_and_a_full_one_stops_all() {
        let mut m = machine();
        publish_on(&mut m, &[(Test, Ios), (Test, Homebrew)], true)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(m.measured, 1);
        let mut m = Machine {
            free: Err("only 3 GB free"),
            ..machine()
        };
        let e = publish_on(&mut m, &[(Prod, Android), (Prod, Ios)], true)
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        assert!(e.contains("only 3 GB free"), "{e}");
        assert!(m.deployed.is_empty());
    }

    #[test]
    fn web_and_android_alone_do_not_measure_the_disk() {
        let mut m = Machine {
            free: Err("df broke"),
            ..machine()
        };
        publish_on(&mut m, &[(Prod, Android), (Prod, Web)], true).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(m.measured, 0);
    }

    #[test]
    fn a_failing_channel_is_named_and_the_others_still_run() {
        let mut m = Machine {
            failing: Some(Android),
            ..machine()
        };
        let e = publish_on(&mut m, &[(Test, Android), (Test, Web)], true)
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        assert_eq!(m.deployed, ["test:android", "test:web"]);
        assert!(e.contains("1 of 2") && e.contains("android (test)"), "{e}");
        assert!(
            m.said.iter().any(|s| s.contains("upload refused")),
            "{:?}",
            m.said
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
