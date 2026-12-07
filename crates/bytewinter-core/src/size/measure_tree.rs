use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use walkdir::WalkDir;

/// Disk usage of a file or directory tree.
///
/// `Default` gives the empty measurement (zero bytes, no file seen), which is the
/// starting point whenever measurements are added up.
#[derive(Default)]
pub struct TreeMeasure {
    /// Allocated bytes, not logical size: APFS clones and sparse files make the
    /// logical size misleading, while allocated blocks are what deleting would
    /// actually give back.
    pub bytes: u64,
    /// Unix time of the newest modified file in the tree. Directories are left
    /// out: their mtime changes when entries come and go, so it would say "work
    /// happened" for a folder that merely sat there since the last build.
    pub newest_mtime: Option<i64>,
}

/// `st_blocks` always counts 512-byte units, whatever the filesystem block size.
const BLOCK_BYTES: u64 = 512;

/// Measures `path`, never following symlinks and pruning every path in `excluded`.
///
/// Size and newest mtime are collected in the same walk, because walking is the
/// expensive part and we would otherwise do it twice.
pub fn measure_tree(path: &Path, excluded: &[PathBuf]) -> TreeMeasure {
    let walk = WalkDir::new(path).into_iter().filter_entry(|entry| !is_excluded(entry.path(), excluded));

    // Unreadable entries count as zero. A slightly low number is more useful than
    // no number at all.
    let readable = walk.filter_map(Result::ok).filter_map(|entry| entry.metadata().ok());

    let mut total = TreeMeasure::default();
    for metadata in readable {
        total.bytes += metadata.blocks() * BLOCK_BYTES;

        if !metadata.is_dir() {
            total.newest_mtime = total.newest_mtime.max(Some(metadata.mtime()));
        }
    }

    total
}

fn is_excluded(path: &Path, excluded: &[PathBuf]) -> bool {
    excluded.iter().any(|skipped| skipped == path)
}
