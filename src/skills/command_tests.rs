#![allow(clippy::unwrap_used)]
use super::command::{link_into, skills_dirs};
use crate::registry::file::Entry;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn repo(root: &Path, name: &str, skill: &str) -> Entry {
    let path = root.join(name);
    let dir = path.join(".claude/skills").join(skill);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("SKILL.md"), "---\nname: x\n---\n").unwrap();
    Entry {
        name: name.into(),
        path,
    }
}

#[test]
fn every_agent_folder_is_a_target() {
    let home = Path::new("/h");
    assert_eq!(
        skills_dirs(home),
        [home.join(".claude/skills"), home.join(".agents/skills")]
    );
}

#[test]
fn a_skill_is_linked_into_every_folder() {
    let t = TempDir::new().unwrap();
    let e = repo(t.path(), "actqueue", "actqueue");
    let dirs = [t.path().join("claude"), t.path().join("agents")];
    let mut out = Vec::new();
    link_into(&[e], &dirs, &["actqueue".into()], false, &mut out).unwrap();
    let target = t.path().join("actqueue/.claude/skills/actqueue");
    for d in &dirs {
        assert_eq!(fs::read_link(d.join("actqueue")).unwrap(), target);
    }
    let out = String::from_utf8(out).unwrap();
    assert_eq!(out.matches("link     actqueue").count(), 2, "{out}");
}

#[test]
fn a_conflict_in_one_folder_does_not_stop_the_other_and_fails_after() {
    let t = TempDir::new().unwrap();
    let e = repo(t.path(), "actqueue", "actqueue");
    let dirs = [t.path().join("claude"), t.path().join("agents")];
    fs::create_dir_all(dirs[0].join("actqueue")).unwrap();
    let mut out = Vec::new();
    let err = link_into(&[e], &dirs, &["actqueue".into()], false, &mut out).unwrap_err();
    assert!(err.to_string().contains("is not a link"), "{err}");
    assert!(fs::read_link(dirs[1].join("actqueue")).is_ok());
}

#[test]
fn a_dry_run_links_nothing() {
    let t = TempDir::new().unwrap();
    let e = repo(t.path(), "actqueue", "actqueue");
    let dirs = [t.path().join("claude"), t.path().join("agents")];
    let mut out = Vec::new();
    link_into(&[e], &dirs, &["actqueue".into()], true, &mut out).unwrap();
    assert!(!dirs[0].join("actqueue").exists() && !dirs[1].join("actqueue").exists());
}
