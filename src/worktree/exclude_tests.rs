use super::*;
use std::fs;
use std::path::PathBuf;

fn info(dir: &Path) -> PathBuf {
    let info = dir.join("info");
    fs::create_dir_all(&info).unwrap_or_else(|e| panic!("{e}"));
    info
}

fn lines(git_dir: &Path) -> Vec<String> {
    fs::read_to_string(git_dir.join("info/exclude"))
        .unwrap_or_else(|e| panic!("{e}"))
        .lines()
        .map(str::to_string)
        .collect()
}

#[test]
fn a_missing_exclude_file_gets_the_line() {
    let d = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    exclude_worktrees(d.path()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(lines(d.path()), [LINE]);
}

#[test]
fn the_line_is_written_once_whatever_the_number_of_calls() {
    let d = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    for _ in 0..3 {
        exclude_worktrees(d.path()).unwrap_or_else(|e| panic!("{e}"));
    }
    assert_eq!(lines(d.path()), [LINE]);
}

#[test]
fn existing_lines_are_kept_and_a_missing_final_newline_is_added() {
    let d = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    fs::write(info(d.path()).join("exclude"), "# git\nlocal/").unwrap_or_else(|e| panic!("{e}"));
    exclude_worktrees(d.path()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(lines(d.path()), ["# git", "local/", LINE]);
}

#[test]
fn an_equivalent_line_already_there_is_enough() {
    for same in [".worktrees/", ".worktrees", "/.worktrees"] {
        let d = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        fs::write(info(d.path()).join("exclude"), format!("{same}\n")).unwrap_or_else(|e| panic!("{e}"));
        exclude_worktrees(d.path()).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(lines(d.path()), [same], "{same}");
    }
}

#[test]
fn an_unwritable_exclude_is_an_error_naming_it() {
    let d = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    fs::create_dir_all(info(d.path()).join("exclude")).unwrap_or_else(|e| panic!("{e}"));
    let e = exclude_worktrees(d.path()).err().map(|e| format!("{e:#}"));
    assert!(e.is_some_and(|e| e.contains("cannot read") && e.contains("info/exclude")));
}
