use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use walkdir::WalkDir;

/// Disk usage of a file or directory tree.
#[derive(Default)]
pub struct TreeMeasure {
    /// Allocated bytes on disk.
    pub bytes: u64,
    /// Unix time of the newest modified file, `None` without files.
    pub newest_mtime: Option<i64>,
    /// Folders in the tree that contain a `.git` entry, sorted.
    pub repositories: Vec<PathBuf>,
}

/// Size of the units `st_blocks` counts in, whatever the filesystem block size.
const BLOCK_BYTES: u64 = 512;

/// Measures `path` without following symlinks, leaving out the `excluded` paths.
pub fn measure_tree(path: &Path, excluded: &[PathBuf]) -> TreeMeasure {
    // Unreadable entries count as zero: a slightly low number is more useful than
    // no number at all.
    let walk = WalkDir::new(path).into_iter().filter_entry(|entry| !is_excluded(entry.path(), excluded));
    let readable = walk.filter_map(Result::ok);

    // Walking is the expensive part, so everything we want to know about the tree
    // is collected in one go.
    let mut total = TreeMeasure::default();
    for entry in readable {
        if entry.file_name() == ".git" {
            total.repositories.extend(entry.path().parent().map(Path::to_path_buf));
        }

        let Ok(metadata) = entry.metadata() else {
            continue;
        };

        // Allocated blocks rather than logical size: APFS clones and sparse files
        // make the logical size misleading, and blocks are what deleting gives back.
        total.bytes += metadata.blocks() * BLOCK_BYTES;

        // Directories are left out of the mtime. Theirs changes when entries come
        // and go, which would report work where a folder merely sat around.
        if !metadata.is_dir() {
            total.newest_mtime = total.newest_mtime.max(Some(metadata.mtime()));
        }
    }

    total.repositories.sort();
    total
}

/// Returns whether `path` is one of the excluded ones.
fn is_excluded(path: &Path, excluded: &[PathBuf]) -> bool {
    excluded.iter().any(|skipped| skipped == path)
}
