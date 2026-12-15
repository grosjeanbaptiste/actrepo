//! `actrepo skills link` end to end on a temp HOME: every agent folder gets the link.
use std::fs;
use std::process::Command;

fn ok<T, E: std::fmt::Display>(r: Result<T, E>) -> T {
    r.unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn link_makes_the_skill_visible_to_claude_code_codex_and_opencode() {
    let home = ok(tempfile::tempdir());
    let repo = home.path().join("src/actqueue");
    let skill = repo.join(".claude/skills/actqueue");
    ok(fs::create_dir_all(&skill));
    ok(fs::write(
        skill.join("SKILL.md"),
        "---\nname: actqueue\n---\n",
    ));
    ok(fs::create_dir_all(home.path().join("machine")));
    ok(fs::write(
        home.path().join("machine/projects.txt"),
        format!("actqueue|{}\n", repo.display()),
    ));
    let o = ok(Command::new(env!("CARGO_BIN_EXE_actrepo"))
        .args(["skills", "link", "actqueue"])
        .env("HOME", home.path())
        .env_remove("ACTCONF_STATE_ROOT")
        .env_remove("DOTFILES_STATE_ROOT")
        .output());
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    for dir in [".claude/skills", ".agents/skills"] {
        assert_eq!(
            ok(fs::read_link(home.path().join(dir).join("actqueue"))),
            skill
        );
    }
}
