//! Background media library: list images and videos inside the folders the user added.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::model::{Media, MediaKind};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaFile {
    pub path: String,
    pub name: String,
    pub kind: MediaKind,
    pub folder: String,
}

const MAX_DEPTH: usize = 4;

/// Scan folders (and up to 4 levels of subfolders) for supported images and videos.
/// Hidden files and folders are skipped. Stops after `limit` files.
pub fn scan(folders: &[String], limit: usize) -> Vec<MediaFile> {
    let mut out = Vec::new();
    for f in folders {
        walk(Path::new(f), f, 0, limit, &mut out);
        if out.len() >= limit {
            break;
        }
    }
    out.sort_by_key(|m| (m.folder.clone(), m.name.to_lowercase()));
    out
}

fn walk(dir: &Path, root: &str, depth: usize, limit: usize, out: &mut Vec<MediaFile>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        if out.len() >= limit {
            return;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let path = e.path();
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_dir() {
            if depth < MAX_DEPTH {
                walk(&path, root, depth + 1, limit, out);
            }
        } else if let Some(m) = Media::from_path(&path.to_string_lossy()) {
            out.push(MediaFile { path: m.path, name, kind: m.kind, folder: root.to_string() });
        }
    }
}
