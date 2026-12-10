use super::*;
use std::fs;

fn ok<T, E: std::fmt::Display>(r: std::result::Result<T, E>) -> T {
    r.unwrap_or_else(|e| panic!("{e}"))
}

fn env(pairs: &'static [(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    move |k| pairs.iter().find(|(n, _)| *n == k).map(|(_, v)| v.to_string())
}

fn e(name: &str, path: &str) -> Entry {
    Entry { name: name.into(), path: path.into() }
}

#[test]
fn path_follows_the_state_root_then_home() {
    assert_eq!(ok(path(env(&[("DOTFILES_STATE_ROOT", "/s"), ("HOME", "/h")]))), PathBuf::from("/s/projects.txt"));
    assert_eq!(ok(path(env(&[("HOME", "/h")]))), PathBuf::from("/h/machine/projects.txt"));
}

#[test]
fn actconf_state_root_is_read_first_and_wins_over_the_old_name() {
    assert_eq!(ok(path(env(&[("ACTCONF_STATE_ROOT", "/a"), ("HOME", "/h")]))), PathBuf::from("/a/projects.txt"));
    assert_eq!(
        ok(path(env(&[("ACTCONF_STATE_ROOT", "/a"), ("DOTFILES_STATE_ROOT", "/s"), ("HOME", "/h")]))),
        PathBuf::from("/a/projects.txt")
    );
}

#[test]
fn an_empty_actconf_state_root_falls_back_to_the_old_name() {
    assert_eq!(
        ok(path(env(&[("ACTCONF_STATE_ROOT", ""), ("DOTFILES_STATE_ROOT", "/s"), ("HOME", "/h")]))),
        PathBuf::from("/s/projects.txt")
    );
}

#[test]
fn an_empty_state_root_falls_back_to_home() {
    assert_eq!(ok(path(env(&[("DOTFILES_STATE_ROOT", ""), ("HOME", "/h")]))), PathBuf::from("/h/machine/projects.txt"));
}

#[test]
fn no_state_root_and_no_home_fails_loudly() {
    let r = path(env(&[]));
    assert_eq!(r.err().map(|e| e.to_string()).as_deref(), Some("HOME is not set"));
}

#[test]
fn parse_drops_comments_and_blank_lines() {
    let text = "# header\n\na|/x\n   # indented comment\n  \nb|/y z\n";
    assert_eq!(ok(parse(text)), [e("a", "/x"), e("b", "/y z")]);
}

#[test]
fn a_malformed_row_fails_loudly_naming_its_line() {
    for bad in ["nopipe", "|/nameless", "c|", " | "] {
        let r = parse(&format!("a|/x\n{bad}\n"));
        let msg = r.err().map(|e| e.to_string()).unwrap_or_default();
        assert!(msg.contains("line 2") && msg.contains("name|path"), "{bad:?}: {msg}");
    }
}

#[test]
fn parse_keeps_pipes_inside_the_path() {
    assert_eq!(ok(parse("a|/x|y\n")), [e("a", "/x|y")]);
}

#[test]
fn parse_handles_crlf_and_a_missing_final_newline() {
    assert_eq!(ok(parse("a|/x\r\nb|/y")), [e("a", "/x"), e("b", "/y")]);
}

#[test]
fn read_of_a_missing_file_is_an_empty_registry() {
    assert_eq!(ok(read(Path::new("/nonexistent/projects.txt"))), []);
}

#[test]
fn read_of_an_unreadable_file_fails_loudly() {
    let d = ok(tempfile::tempdir());
    ok(fs::create_dir(d.path().join("projects.txt"))); // a directory is not a registry
    let r = read(&d.path().join("projects.txt"));
    assert!(r.err().is_some_and(|e| format!("{e:#}").contains("projects.txt")));
}

#[test]
fn read_parses_the_file() {
    let d = ok(tempfile::tempdir());
    ok(fs::write(d.path().join("p"), "a|/x\n"));
    assert_eq!(ok(read(&d.path().join("p"))), [e("a", "/x")]);
}

#[test]
fn find_is_an_exact_name_match_and_first_wins() {
    let v = [e("app", "/1"), e("app2", "/2"), e("app", "/3")];
    assert_eq!(find(&v, "app"), Some(PathBuf::from("/1")));
    assert_eq!(find(&v, "ap"), None);
    assert_eq!(find(&v, "APP"), None);
    assert_eq!(find(&[], "app"), None);
}

#[test]
fn list_is_sorted_padded_to_30_and_flags_missing_paths() {
    let d = ok(tempfile::tempdir());
    let here = d.path().display().to_string();
    let v = [e("zeta", "/nonexistent/z"), e("alpha", &here)];
    assert_eq!(list(&v), format!("{:<30} {here}\n{:<30} /nonexistent/z (missing)\n", "alpha", "zeta"));
}

#[test]
fn list_of_nothing_is_empty_text() {
    assert_eq!(list(&[]), "");
}

#[test]
fn a_name_longer_than_30_is_not_truncated() {
    let long = "n".repeat(35);
    assert_eq!(list(&[e(&long, "/nonexistent")]), format!("{long} /nonexistent (missing)\n"));
}

#[test]
fn list_sorts_case_insensitively_with_the_exact_name_as_tie_break() {
    let v = [e("beta", "/1"), e("Gamma", "/2"), e("alpha", "/3"), e("Alpha", "/4")];
    let names: Vec<String> = list(&v).lines().map(|l| l.split_whitespace().next().unwrap_or("").to_string()).collect();
    assert_eq!(names, ["Alpha", "alpha", "beta", "Gamma"]);
}

fn reg(text: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = ok(tempfile::tempdir());
    let file = dir.path().join("projects.txt");
    ok(fs::write(&file, text));
    (dir, file)
}

#[test]
fn add_appends_a_row_and_keeps_the_others() {
    let (_d, file) = reg("a|/x/a\n");
    assert_eq!(ok(add(&file, "b", Path::new("/x/b"))), Added::New);
    assert_eq!(ok(fs::read_to_string(&file)), "a|/x/a\nb|/x/b\n");
}

#[test]
fn add_to_a_file_without_final_newline_does_not_glue_two_rows() {
    let (_d, file) = reg("a|/x/a");
    ok(add(&file, "b", Path::new("/x/b")));
    assert_eq!(ok(fs::read_to_string(&file)), "a|/x/a\nb|/x/b\n");
}

#[test]
fn add_of_a_row_already_there_changes_nothing_and_says_so() {
    let (_d, file) = reg("a|/x/a\n");
    assert_eq!(ok(add(&file, "a", Path::new("/x/a"))), Added::AlreadyListed);
    assert_eq!(ok(fs::read_to_string(&file)), "a|/x/a\n");
}

#[test]
fn add_refuses_a_name_listed_at_another_path() {
    let (_d, file) = reg("a|/x/a\n");
    let err = add(&file, "a", Path::new("/y/a")).err().map(|e| e.to_string()).unwrap_or_default();
    assert!(err.contains("a") && err.contains("/x/a") && err.contains("/y/a"), "{err}");
    assert_eq!(ok(fs::read_to_string(&file)), "a|/x/a\n");
}

#[test]
fn add_refuses_a_row_a_name_or_path_could_corrupt() {
    let (_d, file) = reg("");
    assert!(add(&file, "a|b", Path::new("/x")).is_err());
    assert!(add(&file, "a", Path::new("/x\ny")).is_err());
    assert!(add(&file, "", Path::new("/x")).is_err());
    assert_eq!(ok(fs::read_to_string(&file)), "");
}

#[test]
fn add_to_a_missing_registry_is_an_error_not_a_new_file() {
    let dir = ok(tempfile::tempdir());
    let file = dir.path().join("none").join("projects.txt");
    assert!(add(&file, "a", Path::new("/x/a")).is_err());
}
