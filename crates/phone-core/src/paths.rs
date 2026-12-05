//! Where Dolphone keeps the owner's data, for everything that needs to find it
//! (the apps read contacts from here without opening the store).

use std::path::{Path, PathBuf};

/// Where the store lives for the current user.
pub fn default_path() -> PathBuf {
    data_dir().join("dolphone.db")
}

/// `$XDG_DATA_HOME/dolphone`, or `~/.local/share/dolphone`.
pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    base.join("dolphone")
}

/// Contacts sit beside the store.
pub fn contacts_dir() -> PathBuf {
    data_dir().join("contacts")
}

/// An app bundle on a Flipper One: `~/Apps/<stem>*.AppImage`, or one folder down
/// (the Apps list groups by folder). The first in name order wins.
pub fn find_bundle(stem: &str) -> Option<PathBuf> {
    let apps = std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Apps"))?;
    search(&apps, stem, 1)
}

fn search(dir: &Path, stem: &str, depth: u32) -> Option<PathBuf> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir).ok()?.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for p in &entries {
        let name = p.file_name()?.to_string_lossy();
        if p.is_file() && name.starts_with(stem) && name.ends_with(".AppImage") {
            return Some(p.clone());
        }
    }
    if depth > 0 {
        for p in entries.iter().filter(|p| p.is_dir()) {
            if let Some(found) = search(p, stem, depth - 1) {
                return Some(found);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn finds_a_bundle_in_a_folder() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("Phone")).unwrap();
        std::fs::write(dir.path().join("Phone/dolphone-dialer-aarch64.fap.AppImage"), b"").unwrap();
        let found = super::search(dir.path(), "dolphone-dialer", 1).unwrap();
        assert!(found.ends_with("Phone/dolphone-dialer-aarch64.fap.AppImage"));
        assert!(super::search(dir.path(), "dolphone-dialer", 0).is_none());
    }
}
