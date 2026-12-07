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
}

/// Size of the units `st_blocks` counts in, whatever the filesystem block size.
const BLOCK_BYTES: u64 = 512;

/// Measures `path` without following symlinks, leaving out the `excluded` paths.
pub fn measure_tree(path: &Path, excluded: &[PathBuf]) -> TreeMeasure {
    // Unreadable entries count as zero: a slightly low number is more useful than
    // no number at all.
    let walk = WalkDir::new(path).into_iter().filter_entry(|entry| !is_excluded(entry.path(), excluded));
    let readable = walk.filter_map(Result::ok).filter_map(|entry| entry.metadata().ok());

    // Walking is the expensive part, so size and newest mtime are collected
    // together.
    let mut total = TreeMeasure::default();
    for metadata in readable {
        // Allocated blocks rather than logical size: APFS clones and sparse files
        // make the logical size misleading, and blocks are what deleting gives back.
        total.bytes += metadata.blocks() * BLOCK_BYTES;

        // Directories are left out of the mtime. Theirs changes when entries come
        // and go, which would report work where a folder merely sat around.
        if !metadata.is_dir() {
            total.newest_mtime = total.newest_mtime.max(Some(metadata.mtime()));
        }
    }

    total
}

/// Returns whether `path` is one of the excluded ones.
fn is_excluded(path: &Path, excluded: &[PathBuf]) -> bool {
    excluded.iter().any(|skipped| skipped == path)
}
