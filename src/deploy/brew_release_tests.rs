use super::*;
use crate::deploy::ctx::Ctx;
use crate::deploy::fake::{Fake, forge, message};
use crate::deploy::vars::Vars;
use crate::fakes::FakeForge;
use crate::deploy::target::Env;
use std::fs;

const STABLE: &str = "cask \"acteble\" do\n  version \"0.0.0\"\n  desc \"D\"\nend\n";

fn ok<T, E: std::fmt::Display>(r: std::result::Result<T, E>) -> T {
    r.unwrap_or_else(|e| panic!("{e}"))
}

struct Case {
    proj: tempfile::TempDir,
    tap: tempfile::TempDir,
}

fn case(stable: bool) -> Case {
    let (proj, tap) = (ok(tempfile::tempdir()), ok(tempfile::tempdir()));
    ok(fs::write(proj.path().join("pubspec.yaml"), "name: a\nversion: 1.2.3+9\n"));
    ok(fs::write(proj.path().join("a.dmg"), "dmg"));
    ok(fs::create_dir_all(tap.path().join("Casks")));
    if stable {
        ok(fs::write(tap.path().join("Casks/acteble.rb"), STABLE));
    }
    Case { proj, tap }
}

fn fake() -> Fake {
    Fake { captures: vec![("git".into(), "rev-list".into(), Some("42".into()))], ..Fake::default() }
}

/// Where the launch test mounts the dmg of a case: next to it.
fn mount(c: &Case) -> std::path::PathBuf {
    c.proj.path().join("a.mount")
}

/// The runs of the release itself, without the launch test (hdiutil, perl).
fn release_runs(t: &Fake) -> Vec<crate::deploy::fake::Rec> {
    t.runs().into_iter().filter(|r| r.prog != "hdiutil" && r.prog != "perl").collect()
}

fn release_lines(t: &Fake) -> Vec<String> {
    release_runs(t).iter().map(|r| format!("{} {}", r.prog, r.args.join(" ")).trim().to_string()).collect()
}

/// The captures of the release itself, without the launch test's plutil.
fn release_captures(t: &Fake) -> Vec<crate::deploy::fake::Rec> {
    t.captured.borrow().iter().filter(|r| r.prog != "plutil").cloned().collect()
}

fn go(c: &Case, extra: &[(&str, &str)], tool: Fake) -> (Result<()>, Fake) {
    let (r, t, _) = go_forge(c, extra, tool, forge());
    (r, t)
}

fn go_forge(c: &Case, extra: &[(&str, &str)], tool: Fake, forge: FakeForge) -> (Result<()>, Fake, FakeForge) {
    go_env(Env::Test, c, extra, tool, forge)
}

fn go_env(env: Env, c: &Case, extra: &[(&str, &str)], mut tool: Fake, forge: FakeForge) -> (Result<()>, Fake, FakeForge) {
    // Unless the test says otherwise, the dmg holds an app that passes its launch test.
    if tool.on_run.is_empty() {
        tool.on_run.push(("hdiutil".into(), "attach".into(), mount(c).join("Acteble.app/Contents/Info.plist")));
    }
    if !tool.captures.iter().any(|(p, ..)| p == "plutil") {
        tool.captures.push(("plutil".into(), "-extract".into(), Some("acteble".into())));
    }
    let (dmg, tap) = (c.proj.path().join("a.dmg"), c.tap.path().to_path_buf());
    let base = [
        ("BREW_DMG", dmg.to_str().unwrap_or_default()),
        ("BREW_TAP_DIR", tap.to_str().unwrap_or_default()),
        ("STORES_PYTHON", "/py"),
        ("STORES_SCRIPTS_DIR", "/s"),
    ];
    let home = c.proj.path().join("home");
    let vars = Vars::of(&[&base[..], extra].concat(), &home);
    let (mut out, mut err) = (vec![], vec![]);
    let result = {
        let mut ctx = Ctx { env, root: c.proj.path(), vars: &vars, tool: &tool, forge: &forge, out: &mut out, err: &mut err };
        publish(&mut ctx)
    };
    (result, tool, forge)
}

#[test]
fn a_beta_is_a_prerelease_then_a_bump_then_a_commit() {
    let c = case(true);
    let (r, t, f) = go_forge(&c, &[], fake(), forge());
    assert!(r.is_ok(), "{}", message(&r));
    let rel = f.calls.borrow().clone();
    assert_eq!(rel.len(), 2, "{rel:?}");
    assert!(rel[0].starts_with("create_release acteble/homebrew-acteble v1.2.3-beta.42 prerelease "));
    // No other beta listed: nothing to delete.
    assert_eq!(rel[1], "releases acteble/homebrew-acteble");
    assert!(rel[0].ends_with("Acteble-1.2.3-beta.42.dmg"));
    let l = release_lines(&t);
    assert_eq!(l.len(), 3, "{l:?}");
    assert!(l[0].starts_with("/py /s/update_brew.py --version 1.2.3-beta.42 --app-url https://github.com/acteble/homebrew-acteble/releases/download/v1.2.3-beta.42/Acteble-1.2.3-beta.42.dmg"));
    assert!(l[0].ends_with("--channel beta"));
    assert_eq!(l[1], "git add Casks");
    assert_eq!(l[2], "git commit -m chore: Acteble beta 1.2.3-beta.42");
}

#[test]
fn the_git_calls_run_in_the_tap() {
    let c = case(true);
    let (_, t) = go(&c, &[], fake());
    let runs = release_runs(&t);
    assert_eq!(runs[1].cwd.as_deref(), Some(c.tap.path()));
    assert_eq!(runs[2].cwd.as_deref(), Some(c.tap.path()));
}

#[test]
fn the_build_number_counts_the_commits_of_the_project() {
    let c = case(true);
    let (_, t) = go(&c, &[], fake());
    assert_eq!(release_captures(&t)[0].cwd.as_deref(), Some(c.proj.path()));
}

#[test]
fn the_beta_cask_is_made_from_the_stable_one_when_absent() {
    let c = case(true);
    assert!(go(&c, &[], fake()).0.is_ok());
    let beta = ok(fs::read_to_string(c.tap.path().join("Casks/acteble@beta.rb")));
    assert!(beta.starts_with("cask \"acteble@beta\" do\n  conflicts_with cask: \"acteble\"\n"));
}

#[test]
fn an_existing_beta_cask_is_left_as_it_is() {
    let c = case(true);
    ok(fs::write(c.tap.path().join("Casks/acteble@beta.rb"), "mine"));
    assert!(go(&c, &[], fake()).0.is_ok());
    assert_eq!(ok(fs::read_to_string(c.tap.path().join("Casks/acteble@beta.rb"))), "mine");
}

#[test]
fn without_a_stable_cask_the_beta_cask_cannot_be_made() {
    let c = case(false);
    let (r, t) = go(&c, &[], fake());
    assert_eq!(message(&r), format!("no stable cask {} to make the beta cask from.", c.tap.path().join("Casks/acteble.rb").display()));
    assert!(t.runs().is_empty());
}

#[test]
fn a_missing_dmg_is_named_before_anything() {
    let c = case(true);
    ok(fs::remove_file(c.proj.path().join("a.dmg")));
    let (r, t) = go(&c, &[], fake());
    assert_eq!(message(&r), format!("BREW_DMG not found: {} (unset BREW_DMG to build it).", c.proj.path().join("a.dmg").display()));
    assert!(t.runs().is_empty());
}

#[test]
fn an_unreadable_commit_count_is_named() {
    let c = case(true);
    let (r, t) = go(&c, &[], Fake::default());
    assert_eq!(message(&r), "cannot count the commits (set BREW_BUILD).");
    assert!(t.runs().is_empty());
}

#[test]
fn the_build_number_can_be_given() {
    let c = case(true);
    let (_, _, f) = go_forge(&c, &[("BREW_BUILD", "7")], Fake::default(), forge());
    assert!(f.calls.borrow()[0].starts_with("create_release acteble/homebrew-acteble v1.2.3-beta.7 "));
}

#[test]
fn a_build_number_that_is_not_a_number_is_refused() {
    let c = case(true);
    let (r, _) = go(&c, &[("BREW_BUILD", "x")], Fake::default());
    assert_eq!(message(&r), "BREW_BUILD is not a number: x.");
}

#[test]
fn a_failing_release_stops_before_the_bump_and_the_commit() {
    let c = case(true);
    let (r, t, _) = go_forge(&c, &[], fake(), forge().failing("create_release"));
    assert_eq!(message(&r), "creating the GitHub prerelease");
    assert!(release_runs(&t).is_empty());
}

#[test]
fn a_failing_bump_stops_before_the_commit() {
    let c = case(true);
    let (r, t) = go(&c, &[], Fake { failing: vec!["/py".into()], ..fake() });
    assert!(r.is_err());
    assert!(t.lines().iter().all(|l| !l.starts_with("git")));
}

#[test]
fn nothing_is_pushed_unless_asked() {
    let c = case(true);
    let (_, t) = go(&c, &[], fake());
    assert!(t.lines().iter().all(|l| !l.starts_with("git push")));
    let (_, t) = go(&c, &[("BREW_PUSH", "1")], fake());
    assert_eq!(release_lines(&t).last().map(String::as_str), Some("git push"));
}

#[test]
fn the_repository_and_the_app_can_be_overridden() {
    let c = case(true);
    ok(fs::write(c.tap.path().join("Casks/x.rb"), STABLE.replace("acteble", "x")));
    let (_, _, f) = go_forge(&c, &[("BREW_REPO", "o/r"), ("BREW_APP", "X")], fake(), forge());
    let rel = f.calls.borrow()[0].clone();
    assert!(rel.starts_with("create_release o/r v1.2.3-beta.42 "));
    assert!(rel.ends_with("X-1.2.3-beta.42.dmg"));
}

#[test]
fn prod_publishes_the_stable_release_then_bumps_the_stable_cask_then_commits() {
    let c = case(true);
    let (r, t, f) = go_env(Env::Prod, &c, &[], Fake::default(), forge());
    assert!(r.is_ok(), "{}", message(&r));
    let rel = f.calls.borrow().clone();
    assert_eq!(rel.len(), 1, "{rel:?}");
    assert!(rel[0].starts_with("create_release acteble/homebrew-acteble v1.2.3 "), "{}", rel[0]);
    assert!(!rel[0].contains("prerelease"), "{}", rel[0]);
    assert!(rel[0].ends_with("Acteble-1.2.3.dmg"), "{}", rel[0]);
    let l = release_lines(&t);
    assert_eq!(l.len(), 3, "{l:?}");
    assert!(l[0].starts_with("/py /s/update_brew.py --version 1.2.3 --app-url https://github.com/acteble/homebrew-acteble/releases/download/v1.2.3/Acteble-1.2.3.dmg"), "{}", l[0]);
    assert!(l[0].ends_with("--channel stable"), "{}", l[0]);
    assert_eq!(l[2], "git commit -m chore: Acteble 1.2.3");
}

#[test]
fn prod_never_makes_a_beta_cask_and_never_counts_commits() {
    let c = case(true);
    let (r, t, _) = go_env(Env::Prod, &c, &[], Fake::default(), forge());
    assert!(r.is_ok(), "{}", message(&r));
    assert!(!c.tap.path().join("Casks/acteble@beta.rb").exists());
    assert!(release_captures(&t).is_empty(), "no git rev-list for a stable release");
}

#[test]
fn prod_pushes_the_tap_only_when_asked() {
    let c = case(true);
    let (_, t, _) = go_env(Env::Prod, &c, &[], Fake::default(), forge());
    assert!(!release_lines(&t).iter().any(|l| l == "git push"));
    let (_, t, _) = go_env(Env::Prod, &c, &[("BREW_PUSH", "1")], Fake::default(), forge());
    assert_eq!(t.lines().last().map(String::as_str), Some("git push"));
}

#[test]
fn a_failing_stable_release_stops_before_the_bump() {
    let c = case(true);
    let (r, t, _) = go_env(Env::Prod, &c, &[], Fake::default(), forge().failing("create_release"));
    assert!(message(&r).contains("creating the GitHub release"), "{}", message(&r));
    assert!(release_runs(&t).is_empty());
}

// TDD (2026-11-30): no release of an app that cannot start. The beta 0.0.0-beta.3503 shipped
// although it failed at launch ("App Initialization Failed"): nothing ever ran the built app.
// Before any release the dmg is mounted, its app launched with ACT_SMOKE=1 under a timeout
// (perl alarm: a hang dies by SIGALRM), and any non-zero end — boot failure, uncaught error,
// native crash, hang — stops the release. The dmg is detached whatever happened.
// Red before: publish never mounted the dmg nor launched its app.

#[test]
fn the_app_in_the_dmg_is_launched_with_act_smoke_before_the_release() {
    let c = case(true);
    let (r, t, _) = go_forge(&c, &[], fake(), forge());
    assert!(r.is_ok(), "{}", message(&r));
    let runs = t.runs();
    let launch = runs.iter().position(|r| r.prog == "perl").unwrap_or_else(|| panic!("no launch: {:?}", t.lines()));
    let bump = runs.iter().position(|r| r.prog == "/py").unwrap_or(usize::MAX);
    assert!(launch < bump, "launched after the release: {:?}", t.lines());
    let exe = mount(&c).join("Acteble.app/Contents/MacOS/acteble");
    assert_eq!(runs[launch].args.last().map(String::as_str), exe.to_str());
    assert!(runs[launch].env.contains(&("ACT_SMOKE".into(), "1".into())), "{:?}", runs[launch].env);
}

#[test]
fn the_launch_has_a_timeout_so_a_hang_fails() {
    let c = case(true);
    let (_, t) = go(&c, &[("BREW_SMOKE_TIMEOUT", "77")], fake());
    let launch = t.runs().into_iter().find(|r| r.prog == "perl").unwrap_or_else(|| panic!("no launch"));
    assert_eq!(launch.args[..3], ["-e".to_string(), "alarm shift; exec @ARGV".into(), "77".into()]);
}

#[test]
fn an_app_that_fails_its_launch_releases_nothing_and_the_dmg_is_detached() {
    let c = case(true);
    let (r, t, f) = go_forge(&c, &[], Fake { failing: vec!["perl".into()], ..fake() }, forge());
    assert!(message(&r).contains("launch test"), "{}", message(&r));
    assert!(f.calls.borrow().is_empty(), "released: {:?}", f.calls.borrow());
    assert!(release_runs(&t).is_empty(), "{:?}", t.lines());
    assert!(t.lines().last().is_some_and(|l| l.starts_with("hdiutil detach")), "{:?}", t.lines());
}

#[test]
fn a_dmg_without_an_app_releases_nothing_and_says_so() {
    let c = case(true);
    let unrelated = ("hdiutil".to_string(), "none".to_string(), c.proj.path().join("x"));
    let (r, t, f) = go_forge(&c, &[], Fake { on_run: vec![unrelated], ..fake() }, forge());
    assert!(message(&r).contains("no .app"), "{}", message(&r));
    assert!(f.calls.borrow().is_empty());
    assert!(t.lines().last().is_some_and(|l| l.starts_with("hdiutil detach")), "{:?}", t.lines());
}

#[test]
fn a_stable_release_is_launch_tested_too() {
    let c = case(true);
    let (_, t, _) = go_env(Env::Prod, &c, &[], Fake::default(), forge());
    assert!(t.runs().iter().any(|r| r.prog == "perl"), "{:?}", t.lines());
}

fn beta(tag: &str, assets: &[&str]) -> actautoma::forge::Release {
    actautoma::forge::Release { tag: tag.into(), prerelease: true, assets: assets.iter().map(|a| a.to_string()).collect() }
}

#[test]
fn a_beta_deletes_the_older_betas_it_makes_stale_once_the_tap_is_committed() {
    let c = case(true);
    let listed = vec![
        beta("v1.2.3-beta.42", &["Acteble-1.2.3-beta.42.dmg"]),
        beta("v1.2.3-beta.41", &["Acteble-1.2.3-beta.41.dmg"]),
        beta("v1.2.3-beta.40", &["Acteble-1.2.3-beta.40.msix"]),
    ];
    let (r, _, f) = go_forge(&c, &[], fake(), forge().with_releases(listed));
    assert!(r.is_ok(), "{}", message(&r));
    let rel = f.calls.borrow().clone();
    assert_eq!(rel[1..], ["releases acteble/homebrew-acteble", "delete_release acteble/homebrew-acteble v1.2.3-beta.41"]);
}

#[test]
fn a_stable_release_deletes_no_beta() {
    let c = case(true);
    let listed = vec![beta("v1.2.3-beta.41", &["Acteble-1.2.3-beta.41.dmg"])];
    let (r, _, f) = go_env(Env::Prod, &c, &[], fake(), forge().with_releases(listed));
    assert!(r.is_ok(), "{}", message(&r));
    assert!(f.calls.borrow().iter().all(|l| !l.starts_with("releases") && !l.starts_with("delete_release")), "{:?}", f.calls.borrow());
}
