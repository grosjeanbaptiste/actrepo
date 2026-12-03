//! `actrepo <repo> <app> run|install|gen ...`: an app of a repository that carries an
//! `actdevice.toml` (port of melos_apps `scripts/acteble.sh` run/install/gen).
use actdevice::build::Build;
use actdevice::plan::Mode;
use anyhow::{Result, bail};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verb {
    Run,
    Install,
    /// Every generator of the app, then stop: no device, no build.
    Gen,
    /// Store builds and uploads, per environment (`deploy` is the same word).
    Publish,
}

#[derive(Debug, PartialEq, Eq)]
pub struct AppRequest {
    pub repo: String,
    pub app: String,
    pub verb: Verb,
    /// None: `install` reaches every device in reach, `run` lists them.
    pub device: Option<String>,
    pub mode: Mode,
    /// The codegen set (`--regen[=SET]`, `--no-regen`); the manifest's default when absent.
    pub codegen: Option<String>,
    /// The environments and platforms of a publish, in the order typed.
    pub publish: Vec<String>,
    /// Publish without asking first.
    pub yes: bool,
}

impl AppRequest {
    /// What the build takes from the request; the manifest fills the rest.
    pub fn build(&self) -> Build {
        Build {
            mode: self.mode,
            codegen: self.codegen.clone(),
            ..Build::default()
        }
    }
}

/// The folder of `app` in `repo`: `apps/<app>` or `<app>`, whichever holds an `actdevice.toml`.
pub fn app_dir(repo: &Path, app: &str) -> Option<PathBuf> {
    [repo.join("apps").join(app), repo.join(app)]
        .into_iter()
        .find(|dir| dir.join("actdevice.toml").is_file())
}

const USAGE: &str = "usage: actrepo <repo> <app> run|install|gen [debug|release] [DEVICE|all] [--device=ID] [--regen[=SET]|--no-regen]";

/// `<repo> <app> run|install|gen [debug|release] [DEVICE] [--device=ID] [--regen[=SET]|--no-regen]`.
pub fn parse(args: &[String]) -> Result<AppRequest> {
    let [repo, app, verb, rest @ ..] = args else {
        bail!("{USAGE} (got: {})", args.join(" "));
    };
    let verb = match verb.as_str() {
        "run" => Verb::Run,
        "install" => Verb::Install,
        "gen" => Verb::Gen,
        "publish" | "deploy" => Verb::Publish,
        other => bail!("unknown command `{repo} {app} {other}`; {USAGE}"),
    };
    let mut mode = None;
    let mut codegen = None;
    let mut device: Option<String> = None;
    let mut publish = vec![];
    let mut yes = false;
    for word in rest {
        let mut set_device = |d: &str| {
            if matches!(verb, Verb::Gen | Verb::Publish) || device.is_some() {
                bail!("unexpected `{word}`: {USAGE}");
            }
            device = Some(d.into());
            Ok(())
        };
        match word.as_str() {
            "debug" | "--type=debug" => mode = Some(Mode::Debug),
            "release" | "--release" | "--type=release" => mode = Some(Mode::Release),
            "--regen" => codegen = Some("full".into()),
            "--no-regen" => codegen = Some("off".into()),
            w if w.starts_with("--regen=") => codegen = Some(w["--regen=".len()..].into()),
            "--yes" if verb == Verb::Publish => yes = true,
            w if w.starts_with("--device=") => set_device(&w["--device=".len()..])?,
            w if w.starts_with('-') => bail!("unknown option {w}; {USAGE}"),
            w if verb == Verb::Publish => publish.push(w.to_owned()),
            w => set_device(w)?,
        }
    }
    let default_mode = if verb == Verb::Run {
        Mode::Debug
    } else {
        Mode::Release
    };
    if verb == Verb::Gen {
        codegen.get_or_insert_with(|| "full".into());
    }
    Ok(AppRequest {
        repo: repo.clone(),
        app: app.clone(),
        verb,
        device: device.filter(|d| d != "all"),
        mode: mode.unwrap_or(default_mode),
        codegen,
        publish,
        yes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    fn req(s: &str) -> AppRequest {
        parse(&words(s)).unwrap_or_else(|e| panic!("{s}: {e}"))
    }

    #[test]
    fn run_is_a_debug_build_and_install_a_release_one() {
        let r = req("melos_apps acteble run gibs_pro");
        assert_eq!(
            r,
            AppRequest {
                repo: "melos_apps".into(),
                app: "acteble".into(),
                verb: Verb::Run,
                device: Some("gibs_pro".into()),
                mode: Mode::Debug,
                codegen: None,
                publish: vec![],
                yes: false,
            }
        );
        let r = req("melos_apps acteble install gibs_mini");
        assert_eq!((r.verb, r.mode), (Verb::Install, Mode::Release));
    }

    #[test]
    fn the_build_type_can_be_named_either_way() {
        assert_eq!(req("r a run release x").mode, Mode::Release);
        assert_eq!(req("r a run --release x").mode, Mode::Release);
        assert_eq!(req("r a install debug x").mode, Mode::Debug);
        assert_eq!(req("r a install --type=debug x").mode, Mode::Debug);
    }

    #[test]
    fn the_device_is_a_bare_word_or_the_device_flag() {
        assert_eq!(
            req("r a run --device=macos").device.as_deref(),
            Some("macos")
        );
        assert_eq!(req("r a install").device, None);
    }

    #[test]
    fn all_means_every_device() {
        assert_eq!(req("r a install all").device, None);
    }

    #[test]
    fn regen_picks_the_codegen_set() {
        assert_eq!(req("r a run x").codegen, None);
        assert_eq!(req("r a run x --regen").codegen.as_deref(), Some("full"));
        assert_eq!(
            req("r a run x --regen=slang").codegen.as_deref(),
            Some("slang")
        );
        assert_eq!(req("r a run x --no-regen").codegen.as_deref(), Some("off"));
    }

    #[test]
    fn gen_runs_the_full_set_unless_told_otherwise() {
        let r = req("r a gen");
        assert_eq!((r.verb, r.codegen.as_deref()), (Verb::Gen, Some("full")));
        assert_eq!(
            req("r a gen --regen=slang").codegen.as_deref(),
            Some("slang")
        );
    }

    #[test]
    fn publish_keeps_its_environments_and_platforms_in_order() {
        let r = req("melos_apps acteble publish test ios prod homebrew");
        assert_eq!(
            (r.verb, r.mode, r.device),
            (Verb::Publish, Mode::Release, None)
        );
        assert_eq!(r.publish, ["test", "ios", "prod", "homebrew"]);
        assert!(!r.yes);
    }

    #[test]
    fn deploy_is_publish_and_yes_skips_the_question() {
        let r = req("r a deploy prod --yes");
        assert_eq!(
            (r.verb, r.publish.as_slice(), r.yes),
            (Verb::Publish, &["prod".to_string()][..], true)
        );
    }

    #[test]
    fn a_publish_has_no_device_and_the_others_no_yes() {
        assert!(parse(&words("r a publish prod --device=x")).is_err());
        assert!(parse(&words("r a install x --yes")).is_err());
    }

    #[test]
    fn what_is_not_understood_is_refused_by_name() {
        let e = |s: &str| {
            parse(&words(s))
                .err()
                .map(|e| e.to_string())
                .unwrap_or_default()
        };
        assert!(e("r a run x y").contains("y"), "{}", e("r a run x y"));
        assert!(e("r a run --fast").contains("--fast"));
        assert!(e("r a gen x").contains("x"));
        assert!(e("r a fly").contains("fly"));
        assert!(e("r a").contains("usage"));
    }

    #[test]
    fn the_build_carries_the_mode_and_the_codegen_set() {
        let b = req("r a install --regen=slang x").build();
        assert_eq!(
            (b.mode, b.codegen.as_deref()),
            (Mode::Release, Some("slang"))
        );
        assert_eq!(
            (b.flavor, b.defines.len()),
            (None, 0),
            "the manifest gives those"
        );
    }

    fn tree(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("actrepo-app-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p); // a leftover of a crashed run
        p
    }

    #[test]
    fn the_app_is_found_under_apps_or_at_the_root() {
        let repo = tree("found");
        for dir in ["apps/acteble", "tool"] {
            std::fs::create_dir_all(repo.join(dir)).unwrap_or_else(|e| panic!("{e}"));
            std::fs::write(repo.join(dir).join("actdevice.toml"), "")
                .unwrap_or_else(|e| panic!("{e}"));
        }
        assert_eq!(app_dir(&repo, "acteble"), Some(repo.join("apps/acteble")));
        assert_eq!(app_dir(&repo, "tool"), Some(repo.join("tool")));
    }

    #[test]
    fn a_folder_without_a_manifest_is_no_app() {
        let repo = tree("bare");
        std::fs::create_dir_all(repo.join("apps/actadmin")).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(app_dir(&repo, "actadmin"), None);
        assert_eq!(app_dir(&repo, "missing"), None);
    }
}
