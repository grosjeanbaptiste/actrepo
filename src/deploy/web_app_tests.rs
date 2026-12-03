use super::*;
use crate::deploy::fake::{Fake, message};
use crate::deploy::target::Env;
use crate::deploy::vars::Vars;
use std::fs;
use std::path::{Path, PathBuf};

fn ok<T, E: std::fmt::Display>(r: std::result::Result<T, E>) -> T {
    r.unwrap_or_else(|e| panic!("{e}"))
}

const MANIFEST: &str = r#"
[[define]]
name = "K"
env = ["K"]

[[prepare]]
platforms = ["web"]
run = ["curl", "-o", "web/sqlite3.wasm", "https://x/sqlite3-{lock:sqlite3}/sqlite3.wasm"]
keeps = "web/sqlite3.wasm"

[[prepare]]
platforms = ["web"]
dir = "rust"
run = ["wasm-pack", "build"]
optional = true

[[prepare]]
platforms = ["ios"]
run = ["pod", "install"]

[web]
project = "acteble-app"
test_branch = "test"
include = ["site/.well-known"]
"#;

struct App {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

fn app() -> App {
    let dir = ok(tempfile::tempdir());
    let root = ok(dir.path().canonicalize());
    ok(fs::write(root.join("pubspec.yaml"), "name: a\nversion: 2.3.4+9\n"));
    ok(fs::write(root.join("pubspec.lock"), "packages:\n  sqlite3:\n    version: \"2.9.0\"\n"));
    ok(fs::write(root.join("actdevice.toml"), MANIFEST));
    ok(fs::create_dir_all(root.join("site/.well-known")));
    App { _dir: dir, root }
}

/// Counts the commits, and leaves a bundle when flutter builds.
fn tool(root: &Path) -> Fake {
    Fake {
        captures: vec![("git".into(), "rev-list".into(), Some("2813".into()))],
        on_run: vec![("flutter".into(), "build".into(), root.join("build/web/index.html"))],
        ..Fake::default()
    }
}

struct Out {
    result: Result<()>,
    tool: Fake,
    out: String,
    err: String,
}

fn go(root: &Path, env: Env, project: Option<&str>, dry_run: bool, tool: Fake) -> Out {
    let vars = Vars::of(&[("K", "k")], &root.join("home"));
    let (mut out, mut err) = (vec![], vec![]);
    let result = {
        let mut c = Ctx { env, root, vars: &vars, tool: &tool, forge: &crate::deploy::fake::forge(), out: &mut out, err: &mut err };
        deploy(&mut c, project, dry_run)
    };
    Out { result, tool, out: String::from_utf8_lossy(&out).into_owned(), err: String::from_utf8_lossy(&err).into_owned() }
}

#[test]
fn a_prod_publish_prepares_builds_includes_and_deploys_to_main() {
    let a = app();
    let r = a.root.display();
    let o = go(&a.root, Env::Prod, None, false, tool(&a.root));
    assert!(o.result.is_ok(), "{}", message(&o.result));
    assert_eq!(
        o.tool.lines(),
        [
            "curl -o web/sqlite3.wasm https://x/sqlite3-2.9.0/sqlite3.wasm".to_string(),
            "wasm-pack build".into(),
            "flutter build web --release --build-name 2.3.4 --build-number 2813 --dart-define=K=k".into(),
            format!("cp -R {r}/site/.well-known {r}/build/web/"),
            format!("wrangler pages deploy {r}/build/web --project-name=acteble-app --branch=main"),
        ]
    );
    let cwds: Vec<_> = o.tool.runs().iter().map(|x| x.cwd.clone()).collect();
    assert_eq!(cwds[..3], [Some(a.root.join(".")), Some(a.root.join("rust")), Some(a.root.clone())]);
}

#[test]
fn a_test_publish_goes_to_the_branch_the_manifest_names() {
    let a = app();
    let o = go(&a.root, Env::Test, None, false, tool(&a.root));
    assert!(o.tool.lines().last().is_some_and(|l| l.ends_with("--branch=test")), "{:?}", o.tool.lines());
}

#[test]
fn the_project_of_the_command_line_wins_over_the_manifest() {
    let a = app();
    let o = go(&a.root, Env::Prod, Some("other"), false, tool(&a.root));
    assert!(o.tool.lines().last().is_some_and(|l| l.contains("--project-name=other")), "{:?}", o.tool.lines());
}

#[test]
fn an_optional_step_that_fails_is_said_and_the_publish_goes_on() {
    let a = app();
    let o = go(&a.root, Env::Prod, None, false, Fake { failing: vec!["wasm-pack".into()], ..tool(&a.root) });
    assert!(o.result.is_ok(), "{}", message(&o.result));
    assert!(o.err.contains("wasm-pack"), "{}", o.err);
    assert!(o.tool.lines().last().is_some_and(|l| l.starts_with("wrangler")));
}

#[test]
fn a_failed_step_whose_file_is_there_from_before_is_said_and_survived() {
    let a = app();
    ok(fs::create_dir_all(a.root.join("web")));
    ok(fs::write(a.root.join("web/sqlite3.wasm"), "old"));
    let o = go(&a.root, Env::Prod, None, false, Fake { failing: vec!["curl".into()], ..tool(&a.root) });
    assert!(o.result.is_ok(), "{}", message(&o.result));
    assert!(o.err.contains("sqlite3.wasm"), "{}", o.err);
}

#[test]
fn a_failed_step_with_nothing_to_fall_back_on_stops_before_the_build() {
    let a = app();
    let o = go(&a.root, Env::Prod, None, false, Fake { failing: vec!["curl".into()], ..tool(&a.root) });
    assert!(message(&o.result).contains("curl"), "{}", message(&o.result));
    assert_eq!(o.tool.lines().len(), 1, "{:?}", o.tool.lines());
}

#[test]
fn a_build_that_left_no_bundle_deploys_nothing() {
    let a = app();
    let o = go(&a.root, Env::Prod, None, false, Fake { on_run: vec![], ..tool(&a.root) });
    assert!(message(&o.result).contains("no web bundle"), "{}", message(&o.result));
    assert!(!o.tool.lines().iter().any(|l| l.starts_with("wrangler") || l.starts_with("cp")));
}

#[test]
fn a_folder_to_include_that_is_missing_deploys_nothing() {
    let a = app();
    ok(fs::remove_dir_all(a.root.join("site")));
    let o = go(&a.root, Env::Prod, None, false, tool(&a.root));
    assert!(message(&o.result).contains("site/.well-known"), "{}", message(&o.result));
    assert!(!o.tool.lines().iter().any(|l| l.starts_with("wrangler")));
}

#[test]
fn without_wrangler_nothing_is_built() {
    let a = app();
    let o = go(&a.root, Env::Prod, None, false, Fake { missing: vec!["wrangler".into()], ..tool(&a.root) });
    assert!(message(&o.result).contains("wrangler"), "{}", message(&o.result));
    assert!(o.tool.runs().is_empty());
}

#[test]
fn a_dry_run_prints_the_steps_and_runs_nothing() {
    let a = app();
    let r = a.root.display();
    let o = go(&a.root, Env::Prod, None, true, tool(&a.root));
    assert!(o.result.is_ok(), "{}", message(&o.result));
    assert!(o.tool.runs().is_empty());
    assert_eq!(
        o.out,
        format!(
            "curl -o web/sqlite3.wasm https://x/sqlite3-2.9.0/sqlite3.wasm\nwasm-pack build\nflutter build web --release (cwd {r})\ncp -R site/.well-known build/web/\nwrangler pages deploy {r}/build/web --project-name=acteble-app --branch=main\n"
        )
    );
}

#[test]
fn without_a_project_anywhere_the_folder_names_it() {
    let a = app();
    ok(fs::write(a.root.join("actdevice.toml"), ""));
    let name = a.root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let o = go(&a.root, Env::Prod, None, false, tool(&a.root));
    assert_eq!(
        o.tool.lines().last().cloned().unwrap_or_default(),
        format!("wrangler pages deploy {}/build/web --project-name={name} --branch=main", a.root.display())
    );
}
