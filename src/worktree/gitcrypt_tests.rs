use super::*;
use std::fs;

fn ok<T, E: std::fmt::Display>(r: std::result::Result<T, E>) -> T {
    r.unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_shared_folder_with_a_git_crypt_folder_is_unlocked() {
    let d = ok(tempfile::tempdir());
    assert!(!unlocked(d.path()));
    ok(fs::create_dir(d.path().join(DIR)));
    assert!(unlocked(d.path()));
}

#[test]
fn a_git_crypt_file_is_not_an_unlocked_repository() {
    let d = ok(tempfile::tempdir());
    ok(fs::write(d.path().join(DIR), ""));
    assert!(!unlocked(d.path()));
}

#[test]
fn the_link_points_at_the_shared_key_folder() {
    let d = ok(tempfile::tempdir());
    let own = d.path().join("own");
    ok(fs::create_dir(&own));
    ok(share_key(d.path(), &own));
    assert_eq!(ok(fs::read_link(own.join(DIR))), d.path().join(DIR));
}

#[test]
fn an_entry_already_there_is_an_error_naming_it() {
    let d = ok(tempfile::tempdir());
    let own = d.path().join("own");
    ok(fs::create_dir_all(own.join(DIR)));
    let e = match share_key(d.path(), &own) {
        Ok(()) => panic!("expected an error"),
        Err(e) => format!("{e:#}"),
    };
    assert!(e.contains(&own.join(DIR).display().to_string()), "{e}");
}
