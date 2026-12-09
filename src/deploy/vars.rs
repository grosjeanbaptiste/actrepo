//! Environment variables and the home folder, snapshotted so tests never read the real ones.
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::PathBuf;

pub struct Vars {
    map: HashMap<String, String>,
    pub home: PathBuf,
}

impl Vars {
    #[cfg(test)]
    pub fn of(pairs: &[(&str, &str)], home: &std::path::Path) -> Vars {
        let map = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        Vars {
            map,
            home: home.to_path_buf(),
        }
    }

    /// The process environment; `HOME` must be set.
    pub fn from_process() -> Result<Vars> {
        let home = std::env::var("HOME")
            .ok()
            .filter(|h| !h.is_empty())
            .context("HOME is not set")?;
        Ok(Vars {
            map: std::env::vars().collect(),
            home: PathBuf::from(home),
        })
    }

    /// These variables, with `defaults` for the ones unset or empty.
    pub fn with_defaults(&self, defaults: impl IntoIterator<Item = (String, String)>) -> Vars {
        let mut map = self.map.clone();
        for (k, v) in defaults {
            if self.var(&k).is_none() {
                map.insert(k, v);
            }
        }
        Vars {
            map,
            home: self.home.clone(),
        }
    }

    /// Like the shell's `${NAME:-}`: an empty value counts as unset.
    pub fn var(&self, name: &str) -> Option<String> {
        self.map.get(name).cloned().filter(|v| !v.is_empty())
    }

    /// A variable holding a path, or `default` under the home folder.
    pub fn path_or(&self, name: &str, default: &str) -> PathBuf {
        self.var(name)
            .map(PathBuf::from)
            .unwrap_or_else(|| self.home.join(default))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_counts_as_unset_and_path_or_falls_back_under_home() {
        let v = Vars::of(&[("A", "x"), ("E", "")], std::path::Path::new("/h"));
        assert_eq!(v.var("A").as_deref(), Some("x"));
        assert_eq!((v.var("E"), v.var("Z")), (None, None));
        assert_eq!(v.path_or("A", "d"), PathBuf::from("x"));
        assert_eq!(v.path_or("E", "d/e"), PathBuf::from("/h/d/e"));
    }

    #[test]
    fn a_default_fills_only_what_the_environment_leaves_unset() {
        let v = Vars::of(&[("A", "env"), ("E", "")], std::path::Path::new("/h"));
        let d = [("A", "d"), ("E", "d"), ("Z", "d")].map(|(k, v)| (k.to_string(), v.to_string()));
        let w = v.with_defaults(d);
        assert_eq!(
            (w.var("A"), w.var("E"), w.var("Z"), w.home.clone()),
            (
                Some("env".into()),
                Some("d".into()),
                Some("d".into()),
                PathBuf::from("/h")
            )
        );
    }
}
