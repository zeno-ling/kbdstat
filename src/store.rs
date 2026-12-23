//! Persistence: keycode -> press count, JSON on disk, merge on load.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
pub struct Store {
    pub counts: HashMap<u16, u64>,
    pub updated: u64,
}

impl Store {
    pub fn load(path: &Path) -> Result<Store> {
        if !path.exists() {
            return Ok(Store::default());
        }
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        serde_json::from_str(&raw).with_context(|| format!("bad json in {}", path.display()))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string(self)?)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    pub fn merge(&mut self, delta: &HashMap<u16, u64>) {
        for (code, n) in delta {
            *self.counts.entry(*code).or_insert(0) += *n;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmpdir() -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("kbdstat-test-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn load_missing_is_empty() {
        let s = Store::load(&tmpdir().join("nonexistent.json")).unwrap();
        assert!(s.counts.is_empty());
    }

    #[test]
    fn save_load_roundtrip_and_merge() {
        let path = tmpdir().join("rt.json");
        let s = Store {
            counts: [(30u16, 5u64)].into(),
            updated: 1,
        };
        s.save(&path).unwrap();
        let mut loaded = Store::load(&path).unwrap();
        assert_eq!(loaded.counts.get(&30), Some(&5));
        loaded.merge(&[(30u16, 2u64), (1u16, 7u64)].into());
        assert_eq!(loaded.counts.get(&30), Some(&7));
        assert_eq!(loaded.counts.get(&1), Some(&7));
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn save_is_atomic_no_tmp_left() {
        let path = tmpdir().join("atomic.json");
        Store {
            counts: [(1u16, 1u64)].into(),
            updated: 0,
        }
        .save(&path)
        .unwrap();
        assert!(path.exists());
        assert!(!path.with_extension("json.tmp").exists());
    }
}
