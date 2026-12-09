use super::*;

const STABLE: &str = "cask \"acteble\" do\n  version \"0.0.0\"\n  desc \"Desktop client for the Acteble platform\"\n  app \"Acteble.app\"\nend\n";

#[test]
fn the_beta_version_is_the_base_version_plus_the_build() {
    assert_eq!(beta_version("1.2.3", 42), "1.2.3-beta.42");
}

#[test]
fn a_pubspec_build_suffix_is_dropped() {
    assert_eq!(beta_version("1.2.3+9", 42), "1.2.3-beta.42");
}

#[test]
fn each_beta_build_is_a_distinct_tag() {
    assert_ne!(tag(&beta_version("1.0.0", 1)), tag(&beta_version("1.0.0", 2)));
    assert_eq!(tag("1.2.3-beta.42"), "v1.2.3-beta.42");
}

#[test]
fn the_asset_is_named_as_the_cask_url_expects() {
    assert_eq!(asset_name("Acteble", "1.2.3-beta.42"), "Acteble-1.2.3-beta.42.dmg");
}

#[test]
fn the_beta_cask_is_named_and_conflicts_with_the_stable_one() {
    let beta = beta_cask(STABLE).unwrap_or_else(|e| panic!("{e}"));
    assert!(beta.starts_with("cask \"acteble@beta\" do\n  conflicts_with cask: \"acteble\"\n"));
}

#[test]
fn the_beta_cask_says_it_is_a_beta() {
    let beta = beta_cask(STABLE).unwrap_or_else(|e| panic!("{e}"));
    assert!(beta.contains("desc \"Desktop client for the Acteble platform (beta)\""));
}

#[test]
fn the_rest_of_the_cask_is_untouched() {
    let beta = beta_cask(STABLE).unwrap_or_else(|e| panic!("{e}"));
    assert!(beta.contains("  version \"0.0.0\"\n"));
    assert!(beta.ends_with("end\n"));
}

// TDD (2026-11-30): the beta is told apart where the person sees it — installed as
// `Acteble Beta.app`, named `Acteble Beta` — not only by its cask token. Red before: the
// `app` and `name` lines were copied unchanged from the stable cask.

#[test]
fn the_beta_app_is_installed_under_a_beta_name() {
    let beta = beta_cask(STABLE).unwrap_or_else(|e| panic!("{e}"));
    assert!(beta.contains("  app \"Acteble.app\", target: \"Acteble Beta.app\"\n"));
}

#[test]
fn the_beta_cask_name_says_beta() {
    let stable = "cask \"acteble\" do\n  name \"Acteble\"\n  app \"Acteble.app\"\nend\n";
    let beta = beta_cask(stable).unwrap_or_else(|e| panic!("{e}"));
    assert!(beta.contains("  name \"Acteble Beta\"\n"));
}

#[test]
fn an_app_line_with_options_is_left_as_it_is() {
    let stable = "cask \"acteble\" do\n  app \"Acteble.app\", target: \"X.app\"\nend\n";
    let beta = beta_cask(stable).unwrap_or_else(|e| panic!("{e}"));
    assert!(beta.contains("  app \"Acteble.app\", target: \"X.app\"\n"));
}

#[test]
fn a_text_that_is_not_a_cask_is_refused_by_name() {
    let e = beta_cask("formula \"x\" do\nend\n").err().map(|e| e.to_string());
    assert_eq!(e.as_deref(), Some("not a stable cask: no `cask \"<name>\" do` line."));
}

#[test]
fn a_beta_cask_is_not_made_into_a_beta_again() {
    let e = beta_cask("cask \"acteble@beta\" do\nend\n").err().map(|e| e.to_string());
    assert_eq!(e.as_deref(), Some("already a beta cask: acteble@beta."));
}

#[test]
fn a_desc_that_is_not_a_plain_quoted_string_is_left_as_it_is() {
    let stable = "cask \"acteble\" do\n  desc \"D\" # why\nend\n";
    let beta = beta_cask(stable).unwrap_or_else(|e| panic!("{e}"));
    assert!(beta.contains("  desc \"D\" # why\n"));
}

fn rel(tag: &str, prerelease: bool, assets: &[&str]) -> actautoma::forge::Release {
    actautoma::forge::Release {
        tag: tag.into(),
        prerelease,
        assets: assets.iter().map(|a| a.to_string()).collect(),
    }
}

#[test]
fn an_older_beta_whose_files_a_newer_beta_carries_is_stale() {
    let releases = [
        rel("v1.0.0-beta.42", true, &["A-1.0.0-beta.42.dmg"]),
        rel("v1.0.0-beta.41", true, &["A-1.0.0-beta.41.dmg"]),
        rel("v1.0.0-beta.40", true, &["A-1.0.0-beta.40.dmg"]),
    ];
    assert_eq!(stale_betas(&releases), ["v1.0.0-beta.41", "v1.0.0-beta.40"]);
}

#[test]
fn an_older_beta_is_kept_while_it_carries_a_file_no_newer_beta_has() {
    // A macOS-only beta must not take away the Windows and Linux betas' files.
    let releases = [
        rel("v1.0.0-beta.42", true, &["A-1.0.0-beta.42.dmg"]),
        rel("v1.0.0-beta.41", true, &["A-1.0.0-beta.41.dmg", "A-1.0.0-beta.41.msix", "a-linux-x86_64.tar.gz"]),
        rel("v1.0.0-beta.40", true, &["A-1.0.0-beta.40.msix"]),
    ];
    assert_eq!(stale_betas(&releases), ["v1.0.0-beta.40"]);
}

#[test]
fn a_stable_release_is_never_stale() {
    let releases = [
        rel("v1.0.0-beta.42", true, &["A-1.0.0-beta.42.dmg"]),
        rel("v1.0.0", false, &["A-1.0.0.dmg"]),
        rel("v0.9.0", true, &["A-0.9.0.dmg"]),
    ];
    assert!(stale_betas(&releases).is_empty(), "{:?}", stale_betas(&releases));
}

#[test]
fn betas_are_ordered_by_build_not_by_listing() {
    // Listed oldest first, and build 100 sorts after 99 only as a number.
    let releases = [
        rel("v1.0.0-beta.99", true, &["A-1.0.0-beta.99.dmg"]),
        rel("v1.0.0-beta.100", true, &["A-1.0.0-beta.100.dmg"]),
    ];
    assert_eq!(stale_betas(&releases), ["v1.0.0-beta.99"]);
}

#[test]
fn an_older_beta_with_no_file_is_stale() {
    let releases = [
        rel("v1.0.0-beta.42", true, &["A-1.0.0-beta.42.dmg"]),
        rel("v1.0.0-beta.41", true, &[]),
    ];
    assert_eq!(stale_betas(&releases), ["v1.0.0-beta.41"]);
}

#[test]
fn the_newest_beta_is_never_stale() {
    assert!(stale_betas(&[rel("v1.0.0-beta.42", true, &[])]).is_empty());
}
