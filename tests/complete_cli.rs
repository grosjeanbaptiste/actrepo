//! `actrepo __complete`, `actrepo completions` and `repo <dir> run|install` end to end: a real registry, scripted `adb`, `xcrun` and `flutter`.
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn ok<T, E: std::fmt::Display>(r: Result<T, E>) -> T {
    r.unwrap_or_else(|e| panic!("{e}"))
}

struct Fx {
    _d: tempfile::TempDir,
    base: PathBuf,
}

fn script(path: &Path, text: &str) {
    ok(fs::write(path, text));
    ok(fs::set_permissions(path, fs::Permissions::from_mode(0o755)));
}

fn fx() -> Fx {
    let d = ok(tempfile::tempdir());
    let base = ok(d.path().canonicalize());
    for p in ["app", "state", "bin"] {
        ok(fs::create_dir_all(base.join(p)));
    }
    ok(fs::write(base.join("app/pubspec.yaml"), "flutter:\n"));
    ok(fs::write(
        base.join("state/projects.txt"),
        format!("app|{}\nother|/nowhere\n", base.join("app").display()),
    ));
    script(
        &base.join("bin/xcrun"),
        "#!/bin/sh\necho '{\"devices\":{}}'\n",
    );
    script(
        &base.join("bin/adb"),
        "#!/bin/sh\nprintf 'List of devices attached\\nR59X\\tdevice model:Pixel_7\\n'\n",
    );
    script(
        &base.join("bin/flutter"),
        "#!/bin/sh\n[ \"$1\" = devices ] && { echo '[]'; exit 0; }\necho \"flutter $*\" >> \"$STAGE/calls.log\"\n",
    );
    Fx { _d: d, base }
}

fn repo(f: &Fx, args: &[&str]) -> Output {
    ok(Command::new(env!("CARGO_BIN_EXE_actrepo"))
        .args(args)
        .env("DOTFILES_STATE_ROOT", f.base.join("state"))
        .env("STAGE", &f.base)
        .env(
            "PATH",
            format!("{}:/usr/bin:/bin", f.base.join("bin").display()),
        )
        .output())
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn complete_offers_registered_names_then_verbs_then_devices() {
    let f = fx();
    assert_eq!(out(&repo(&f, &["__complete", "a"])), "app\n");
    assert_eq!(out(&repo(&f, &["__complete", "app", ""])), "run\ninstall\n");
    assert!(out(&repo(&f, &["__complete", "app", "run", ""])).contains("R59X\tPixel 7\n"));
    assert!(out(&repo(&f, &["__complete", "app", "run", "pix"])).starts_with("R59X\tPixel 7"));
}

#[test]
fn completions_zsh_calls_complete_and_uses_fzf_when_present() {
    let f = fx();
    let o = repo(&f, &["completions", "zsh"]);
    assert!(o.status.success());
    let s = out(&o);
    assert!(
        s.contains("actrepo __complete") && s.contains("fzf") && s.contains("compdef"),
        "{s}"
    );
}

#[test]
fn an_unknown_shell_is_refused() {
    let f = fx();
    let o = repo(&f, &["completions", "tcsh"]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("unsupported shell tcsh"));
}

#[test]
fn run_on_a_named_device_calls_flutter_with_its_id() {
    let f = fx();
    let o = repo(&f, &["app", "run", "pixel"]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let log = ok(fs::read_to_string(f.base.join("calls.log")));
    assert_eq!(log, "flutter run -d R59X --debug\n");
}

#[test]
fn an_unknown_device_fails_and_lists_the_available_ones() {
    let f = fx();
    let o = repo(&f, &["app", "run", "galaxy"]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("Pixel 7 (R59X)"));
    assert!(!f.base.join("calls.log").exists());
}

#[test]
fn a_project_that_is_not_an_app_is_refused_for_run_naming_its_kind() {
    let f = fx();
    ok(fs::create_dir_all(f.base.join("lib")));
    ok(fs::write(f.base.join("lib/Cargo.toml"), "[package]\n"));
    let mut text = ok(fs::read_to_string(f.base.join("state/projects.txt")));
    text.push_str(&format!("lib|{}\n", f.base.join("lib").display()));
    ok(fs::write(f.base.join("state/projects.txt"), text));
    let o = repo(&f, &["lib", "run", "R59X"]);
    assert!(!o.status.success());
    let e = String::from_utf8_lossy(&o.stderr).into_owned();
    assert!(
        e.contains("lib is a Crate project: it does not run on a device"),
        "{e}"
    );
    assert!(!f.base.join("calls.log").exists());
}

#[test]
fn a_folder_of_no_known_kind_is_refused_for_run_not_guessed() {
    let f = fx();
    ok(fs::create_dir_all(f.base.join("blank")));
    let mut text = ok(fs::read_to_string(f.base.join("state/projects.txt")));
    text.push_str(&format!("blank|{}\n", f.base.join("blank").display()));
    ok(fs::write(f.base.join("state/projects.txt"), text));
    let o = repo(&f, &["blank", "run", "R59X"]);
    assert!(!o.status.success());
    let e = String::from_utf8_lossy(&o.stderr).into_owned();
    assert!(e.contains("cannot tell what kind of project"), "{e}");
}

#[test]
fn an_app_of_a_registered_repo_is_handled_here_not_by_dotfiles() {
    let f = fx();
    let app = f.base.join("mono/apps/acteble");
    ok(fs::create_dir_all(&app));
    ok(fs::write(app.join("pubspec.yaml"), "flutter:\n"));
    ok(fs::write(
        app.join("actdevice.toml"),
        "[[codegen.step]]\nsets = [\"full\"]\ndir = \".\"\nrun = [\"touch\", \"gen-ran\"]\n",
    ));
    ok(fs::write(
        f.base.join("state/projects.txt"),
        format!("mono|{}\n", f.base.join("mono").display()),
    ));
    let o = repo(&f, &["mono", "acteble", "gen"]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(app.join("gen-ran").exists());
}
