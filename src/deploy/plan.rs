//! What a publish of an app will do, settled before anything is built (port of melos_apps
//! `scripts/lib/acteble_publish_plan.sh` and `acteble_publish_targets`).
//!
//! `publish test ios android prod homebrew`: an environment opens a group and the platforms
//! named after it are published there; platforms named before any environment belong to the
//! first one; an environment with no platform covers every channel.
use super::target::{Env, Target};
use anyhow::{Result, bail};

/// Every channel of an app, in the order a full publish goes through them: homebrew follows
/// macos so the `.dmg` that leg built is the one released.
const EVERY: [Target; 5] = [
    Target::Ios,
    Target::Android,
    Target::Mas,
    Target::Homebrew,
    Target::Web,
];

const WORDS: &str = "ios, android, macos, homebrew, web, both, all";

fn channels(word: &str) -> Result<&'static [Target]> {
    Ok(match word {
        "ios" => &[Target::Ios],
        "android" => &[Target::Android],
        "macos" => &[Target::Mas],
        "homebrew" => &[Target::Homebrew],
        "web" => &[Target::Web],
        "both" => &[Target::Ios, Target::Android],
        "all" => &EVERY,
        other => bail!("unknown platform '{other}' (expected one of: {WORDS})"),
    })
}

/// One environment and its platform words: its channels, each once; every TestFlight publish
/// (ios or macos, in test) also feeds the Homebrew beta, last (owner's rule, 2026-11-28).
fn group(env: Option<Env>, words: &[&str], out: &mut Vec<(Env, Target)>) -> Result<()> {
    let Some(env) = env else {
        bail!(
            "a publish needs its environment, test or prod: e.g. 'publish test ios prod homebrew'"
        );
    };
    let mut targets: Vec<Target> = vec![];
    let named = if words.is_empty() {
        vec!["all"]
    } else {
        words.to_vec()
    };
    for word in named {
        for t in channels(word)? {
            if !targets.contains(t) {
                targets.push(*t);
            }
        }
    }
    let testflight = targets
        .iter()
        .any(|t| matches!(t, Target::Ios | Target::Mas));
    if env == Env::Test && testflight && !targets.contains(&Target::Homebrew) {
        targets.push(Target::Homebrew);
    }
    out.extend(targets.into_iter().map(|t| (env, t)));
    Ok(())
}

/// Every `(environment, channel)` the words name, in the order they will run.
pub fn plan(words: &[String]) -> Result<Vec<(Env, Target)>> {
    let mut out = vec![];
    let (mut env, mut platforms): (Option<Env>, Vec<&str>) = (None, vec![]);
    for word in words {
        match word.as_str() {
            "test" | "prod" => {
                if env.is_some() {
                    group(env, &platforms, &mut out)?;
                    platforms.clear();
                }
                env = Some(Env::parse(word)?);
            }
            w => platforms.push(w),
        }
    }
    group(env, &platforms, &mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Env::{Prod, Test};
    use Target::{Android, Homebrew, Ios, Mas, Web};

    fn of(s: &str) -> Result<Vec<(Env, Target)>> {
        plan(&s.split_whitespace().map(String::from).collect::<Vec<_>>())
    }

    fn ok(s: &str) -> Vec<(Env, Target)> {
        of(s).unwrap_or_else(|e| panic!("{s}: {e}"))
    }

    fn err(s: &str) -> String {
        of(s).err().map(|e| e.to_string()).unwrap_or_default()
    }

    #[test]
    fn an_environment_alone_publishes_every_channel_in_order() {
        assert_eq!(
            ok("prod"),
            [
                (Prod, Ios),
                (Prod, Android),
                (Prod, Mas),
                (Prod, Homebrew),
                (Prod, Web)
            ]
        );
    }

    #[test]
    fn each_platform_goes_to_the_environment_named_before_it() {
        assert_eq!(
            ok("test ios android prod homebrew"),
            [
                (Test, Ios),
                (Test, Android),
                (Test, Homebrew),
                (Prod, Homebrew)
            ]
        );
    }

    #[test]
    fn platforms_named_first_belong_to_the_first_environment() {
        assert_eq!(ok("android test"), [(Test, Android)]);
    }

    #[test]
    fn macos_is_the_mac_app_store_and_both_is_ios_and_android() {
        assert_eq!(ok("prod macos"), [(Prod, Mas)]);
        assert_eq!(
            ok("prod both web"),
            [(Prod, Ios), (Prod, Android), (Prod, Web)]
        );
    }

    #[test]
    fn a_channel_named_twice_runs_once() {
        assert_eq!(
            ok("prod web all ios"),
            [
                (Prod, Web),
                (Prod, Ios),
                (Prod, Android),
                (Prod, Mas),
                (Prod, Homebrew)
            ]
        );
    }

    #[test]
    fn a_testflight_publish_feeds_the_homebrew_beta_last() {
        assert_eq!(ok("test ios"), [(Test, Ios), (Test, Homebrew)]);
        assert_eq!(
            ok("test macos web"),
            [(Test, Mas), (Test, Web), (Test, Homebrew)]
        );
        assert_eq!(ok("test android"), [(Test, Android)]);
        assert_eq!(ok("prod ios"), [(Prod, Ios)]);
    }

    #[test]
    fn a_publish_without_an_environment_is_refused() {
        assert!(err("ios").contains("test or prod"), "{}", err("ios"));
        assert!(err("").contains("test or prod"));
    }

    #[test]
    fn an_unknown_platform_is_refused_by_name_before_anything_runs() {
        let e = err("test ios gibs_mini");
        assert!(e.contains("gibs_mini") && e.contains("homebrew"), "{e}");
    }
}
