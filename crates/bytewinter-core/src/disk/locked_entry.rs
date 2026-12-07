use std::os::macos::fs::MetadataExt;
use std::path::{Path, PathBuf};

use rustix::fs::{Access, access};
use walkdir::WalkDir;

// `UF_IMMUTABLE`, `UF_APPEND`, `SF_IMMUTABLE` and `SF_APPEND` from `sys/stat.h`.
const LOCKED_FLAGS: u32 = 0x0000_0002 | 0x0000_0004 | 0x0002_0000 | 0x0004_0000;

/// Returns the first thing that removing `folder` would get stuck on.
pub fn locked_entry(folder: &Path) -> Option<PathBuf> {
    // A removal that stops halfway leaves something broken behind, so this is
    // checked up front. Removing something takes write access to its folder.
    let parent = folder.parent()?;
    if !is_writable(parent) {
        return Some(parent.to_path_buf());
    }

    for entry in WalkDir::new(folder) {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => return Some(error.path().unwrap_or(folder).to_path_buf()),
        };
        let locked = entry.metadata().is_ok_and(|metadata| metadata.st_flags() & LOCKED_FLAGS != 0);
        let closed = entry.file_type().is_dir() && !is_writable(entry.path());

        if locked || closed {
            return Some(entry.into_path());
        }
    }

    None
}

fn is_writable(folder: &Path) -> bool {
    access(folder, Access::WRITE_OK | Access::EXEC_OK).is_ok()
}
