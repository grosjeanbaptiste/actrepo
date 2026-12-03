//! Free disk before a store build (port of melos_apps `scripts/lib/disk_headroom.sh`).
//!
//! A build that runs out of disk does not say so: build 2813 (2026-10-07) archived for seven
//! minutes, then codesign failed on "No space left on device", reported by xcodebuild as
//! "exportArchive codesign command failed".
use anyhow::{Result, anyhow, bail};

/// The room a store build needs, in GB: `ACTEBLE_MIN_FREE_GB` when set, else 10 (an iOS
/// archive and its export copies, or a macOS build tree).
pub fn needed(var: Option<&str>) -> Result<u64> {
    let Some(v) = var else { return Ok(10) };
    v.parse()
        .map_err(|_| anyhow!("ACTEBLE_MIN_FREE_GB must be a whole number of GB, not '{v}'"))
}

/// The free GB in `df -Pk DIR`'s answer, or an error when it is below `needed`.
pub fn check(df: &str, needed: u64) -> Result<u64> {
    let free_kb: u64 = df
        .lines()
        .nth(1)
        .and_then(|line| line.split_whitespace().nth(3))
        .and_then(|kb| kb.parse().ok())
        .ok_or_else(|| anyhow!("could not measure the free space (df answered: {df})"))?;
    let free = free_kb / 1024 / 1024;
    if free < needed {
        bail!(
            "only {free} GB free on the disk: the build needs {needed} GB (ACTEBLE_MIN_FREE_GB). Free some space, then run this again."
        );
    }
    Ok(free)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn df(free_kb: u64) -> String {
        format!(
            "Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/disk3s1 971350180 1 {free_kb} 1% /\n"
        )
    }

    fn err<T: std::fmt::Debug>(r: Result<T>) -> String {
        r.err().map(|e| e.to_string()).unwrap_or_default()
    }

    #[test]
    fn ten_gb_unless_told_otherwise() {
        assert_eq!(needed(None).ok(), Some(10));
        assert_eq!(needed(Some("25")).ok(), Some(25));
    }

    #[test]
    fn a_needed_room_that_is_no_whole_number_is_refused() {
        assert!(err(needed(Some("10GB"))).contains("ACTEBLE_MIN_FREE_GB"));
    }

    #[test]
    fn enough_room_gives_the_free_gb() {
        assert_eq!(check(&df(12 * 1024 * 1024), 10).ok(), Some(12));
        assert_eq!(check(&df(10 * 1024 * 1024), 10).ok(), Some(10));
    }

    #[test]
    fn too_little_room_says_how_much_there_is_and_is_needed() {
        let e = err(check(&df(9 * 1024 * 1024 + 1023 * 1024), 10));
        assert!(
            e.contains("only 9 GB free") && e.contains("needs 10 GB"),
            "{e}"
        );
    }

    #[test]
    fn an_answer_df_did_not_give_is_an_error_not_a_pass() {
        assert!(err(check("garbage", 0)).contains("garbage"));
        assert!(err(check("header only\n", 0)).contains("header only"));
    }
}
