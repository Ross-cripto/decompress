// src/sanitize.rs
use std::path::{Component, PathBuf};

/// Sanitize a path coming from an archive entry.
/// Keeps only `Component::Normal` pieces, discarding RootDir, Prefix, CurDir, ParentDir.
/// Returns a relative PathBuf (may be empty).
pub fn sanitize_path(name: &str) -> PathBuf {
    let mut buf = PathBuf::new();

    // Use PathBuf + components to properly handle separators on all platforms
    let p = PathBuf::from(name);

    for comp in p.components() {
        match comp {
            Component::Normal(os_str) => {
                // Skip empty segments (shouldn't happen) and push normal components
                if !os_str.is_empty() {
                    buf.push(os_str);
                }
            }
            // Drop all other components (Prefix, RootDir, CurDir, ParentDir)
            _ => {}
        }
    }

    buf
}
