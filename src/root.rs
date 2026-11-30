//! `--root` handling: `~` expansion without surprises.
use anyhow::{Result, bail};
use std::path::PathBuf;

/// `~` and `~/…` use `home`; `~user` is refused; anything else is kept as is.
pub fn expand(root: &str, home: Option<String>) -> Result<PathBuf> {
    let Some(rest) = root.strip_prefix('~') else {
        return Ok(PathBuf::from(root));
    };
    if !rest.is_empty() && !rest.starts_with('/') {
        let user = rest.split('/').next().unwrap_or("");
        bail!("cannot expand ~{user} in --root: only ~ and ~/… are supported");
    }
    let Some(home) = home else {
        bail!("HOME is not set: cannot expand ~ in --root (pass an absolute --root)");
    };
    Ok(PathBuf::from(home).join(rest.trim_start_matches('/')))
}

/// Where a repository goes when `--root` is not given: the owner's rule is that every `act*`
/// repository lives in `~/Source/Acteble/openacte`. It applies only when every name starts with `act`.
pub fn default_for(names: &[&str]) -> &'static str {
    let all_act = !names.is_empty()
        && names
            .iter()
            .all(|n| n.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("act")));
    if all_act {
        "~/Source/Acteble/openacte"
    } else {
        "~/Source"
    }
}

#[cfg(test)]
mod tests {
    include!("root_tests.rs");
}
