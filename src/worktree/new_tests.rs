use super::*;
use crate::scaffold::native::Process;
use std::fs;
use std::process::Command;

fn ok<T, E: std::fmt::Display>(r: std::result::Result<T, E>) -> T {
    r.unwrap_or_else(|e| panic!("{e}"))
}

fn bad<T, E>(r: std::result::Result<T, E>) -> E {
    match r {
        Ok(_) => panic!("expected an error"),
        Err(e) => e,
    }
}

fn git_out(dir: &Path, args: &[&str]) -> std::process::Output {
    ok(Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .current_dir(dir)
        .output())
}

fn git(dir: &Path, args: &[&str]) -> String {
    let o = git_out(dir, args);
    assert!(o.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

/// `work` is on main with one commit pushed to the bare `remote`.
fn world() -> (tempfile::TempDir, PathBuf) {
    let d = ok(tempfile::tempdir());
    let base = ok(d.path().canonicalize());
    let (work, remote) = (base.join("work"), base.join("remote.git"));
    for p in [&work, &remote] {
        ok(fs::create_dir_all(p));
    }
    git(&remote, &["init", "-q", "--bare", "-b", "main"]);
    git(&work, &["init", "-q", "-b", "main"]);
    ok(fs::write(work.join("one"), "one"));
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "-q", "-m", "one"]);
    git(&work, &["remote", "add", "origin", &remote.display().to_string()]);
    git(&work, &["push", "-q", "-u", "origin", "main"]);
    (d, work)
}

#[test]
fn the_worktree_goes_under_dot_worktrees_named_after_the_branch() {
    let (_d, work) = world();
    let path = ok(create(&Process, &work, "feat/x", "main"));
    assert_eq!(path, work.join(".worktrees/feat-x"));
    assert_eq!(git(&path, &["branch", "--show-current"]), "feat/x");
    assert_eq!(git(&path, &["rev-parse", "HEAD"]), git(&work, &["rev-parse", "origin/main"]));
}

#[test]
fn the_new_branch_tracks_its_own_remote_branch_never_the_base() {
    let (_d, work) = world();
    let path = ok(create(&Process, &work, "feat/x", "main"));
    assert_eq!(git(&path, &["config", "--get", "branch.feat/x.merge"]), "refs/heads/feat/x");
    assert_eq!(git(&path, &["config", "--get", "branch.feat/x.remote"]), "origin");
}

#[test]
fn the_remote_branch_exists_at_the_base_commit_once_created() {
    let (_d, work) = world();
    ok(create(&Process, &work, "feat/x", "main"));
    let listed = git(&work, &["ls-remote", "--heads", "origin", "feat/x"]);
    let base = git(&work, &["rev-parse", "origin/main"]);
    assert_eq!(listed, format!("{base}\trefs/heads/feat/x"));
}

#[test]
fn a_failed_push_is_an_error_naming_the_branch_and_the_worktree_is_kept() {
    let (d, work) = world();
    ok(fs::remove_dir_all(d.path().join("remote.git")));
    let e = format!("{:#}", bad(create(&Process, &work, "feat/x", "main")));
    assert!(e.contains("feat/x") && e.contains("push"), "{e}");
    assert!(work.join(".worktrees/feat-x").exists());
}

#[test]
fn it_starts_from_the_remote_base_not_the_local_one() {
    let (_d, work) = world();
    ok(fs::write(work.join("local"), "x"));
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "-q", "-m", "local only"]);
    let path = ok(create(&Process, &work, "feat/y", "main"));
    assert!(!path.join("local").exists());
}

#[test]
fn called_from_a_linked_worktree_it_still_lands_in_the_main_one() {
    let (_d, work) = world();
    let first = ok(create(&Process, &work, "feat/a", "main"));
    let second = ok(create(&Process, &first, "feat/b", "main"));
    assert_eq!(second, work.join(".worktrees/feat-b"));
}

#[test]
fn an_existing_branch_is_an_error_naming_it_and_changes_nothing() {
    let (_d, work) = world();
    git(&work, &["branch", "taken"]);
    let e = bad(create(&Process, &work, "taken", "main")).to_string();
    assert!(e.contains("taken"), "{e}");
    assert!(!work.join(".worktrees/taken").exists());
}

#[test]
fn an_unknown_base_is_an_error_naming_it() {
    let (_d, work) = world();
    let e = bad(create(&Process, &work, "feat/z", "nope")).to_string();
    assert!(e.contains("origin/nope"), "{e}");
}

#[test]
fn a_folder_that_is_not_a_repository_is_an_error() {
    let d = ok(tempfile::tempdir());
    let e = bad(create(&Process, d.path(), "feat/z", "main")).to_string();
    assert!(e.contains("git"), "{e}");
}

#[test]
fn the_main_checkout_stays_clean_with_a_worktree_inside_it() {
    let (_d, work) = world();
    ok(create(&Process, &work, "feat/x", "main"));
    assert_eq!(git(&work, &["status", "--porcelain"]), "");
}

/// Like git-crypt, the smudge filter reads its key under `git rev-parse --git-dir`, which in a
/// linked worktree is `<common>/worktrees/<name>`, not the shared folder that holds the key.
fn crypt_world() -> (tempfile::TempDir, PathBuf) {
    let (d, work) = world();
    let smudge = "sh -c 'test -f \"$(git rev-parse --git-dir)/git-crypt/keys/default\" && cat'";
    git(&work, &["config", "filter.crypt.smudge", smudge]);
    git(&work, &["config", "filter.crypt.clean", "cat"]);
    git(&work, &["config", "filter.crypt.required", "true"]);
    ok(fs::write(work.join(".gitattributes"), "secret filter=crypt\n"));
    ok(fs::write(work.join("secret"), "s"));
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "-q", "-m", "secret"]);
    git(&work, &["push", "-q", "origin", "main"]);
    let keys = work.join(".git/git-crypt/keys");
    ok(fs::create_dir_all(&keys));
    ok(fs::write(keys.join("default"), "k"));
    (d, work)
}

#[test]
fn a_git_crypt_repository_gets_a_worktree_with_its_files_decrypted() {
    let (_d, work) = crypt_world();
    let path = ok(create(&Process, &work, "feat/x", "main"));
    assert_eq!(ok(fs::read_to_string(path.join("secret"))), "s");
    assert_eq!(ok(fs::read_to_string(path.join("one"))), "one");
    assert_eq!(git(&path, &["status", "--porcelain"]), "");
}

#[test]
fn the_worktree_reads_the_one_shared_git_crypt_key() {
    let (_d, work) = crypt_world();
    let path = ok(create(&Process, &work, "feat/x", "main"));
    let own = PathBuf::from(git(&path, &["rev-parse", "--path-format=absolute", "--git-dir"]));
    let linked = ok(fs::canonicalize(own.join("git-crypt")));
    assert_eq!(linked, ok(fs::canonicalize(work.join(".git/git-crypt"))));
}

#[test]
fn a_repository_without_git_crypt_gets_no_key_link() {
    let (_d, work) = world();
    let path = ok(create(&Process, &work, "feat/x", "main"));
    let own = PathBuf::from(git(&path, &["rev-parse", "--path-format=absolute", "--git-dir"]));
    assert!(fs::symlink_metadata(own.join("git-crypt")).is_err());
}
