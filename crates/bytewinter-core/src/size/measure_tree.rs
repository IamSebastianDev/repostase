use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use walkdir::WalkDir;

/// Disk usage of a file or directory tree.
pub struct TreeMeasure {
    /// Allocated bytes, not logical size: APFS clones and sparse files make the
    /// logical size misleading, while `st_blocks` is what freeing would give back.
    pub bytes: u64,
    /// Unix time of the newest modified file in the tree. Directories are left
    /// out: their mtime changes when entries come and go, so it would say "work
    /// happened" for a folder that merely sat there since the last build.
    pub newest_mtime: Option<i64>,
}

/// `st_blocks` always counts 512-byte units, whatever the filesystem block size.
const BLOCK_BYTES: u64 = 512;

/// Measures `path`, never following symlinks and pruning every path in
/// `excluded`. Unreadable entries count as zero; a partial measure beats none.
pub fn measure_tree(path: &Path, excluded: &[PathBuf]) -> TreeMeasure {
    WalkDir::new(path)
        .into_iter()
        .filter_entry(|entry| !excluded.iter().any(|skipped| skipped == entry.path()))
        .filter_map(Result::ok)
        .filter_map(|entry| entry.metadata().ok())
        .fold(
            TreeMeasure {
                bytes: 0,
                newest_mtime: None,
            },
            |total, metadata| TreeMeasure {
                bytes: total.bytes + metadata.blocks() * BLOCK_BYTES,
                newest_mtime: total
                    .newest_mtime
                    .max((!metadata.is_dir()).then_some(metadata.mtime())),
            },
        )
}
