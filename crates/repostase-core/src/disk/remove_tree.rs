use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

// Finder and indexers can drop a file into a folder while it is being emptied.
const ATTEMPTS: u32 = 3;

/// Removes a folder, trying again if something was added while it ran.
pub fn remove_tree(folder: &Path) -> io::Result<()> {
    // `remove_dir_all` removes symlinks it meets without following them.
    for _ in 1..ATTEMPTS {
        match fs::remove_dir_all(folder) {
            Err(error) if error.kind() == ErrorKind::DirectoryNotEmpty => continue,
            result => return result,
        }
    }

    fs::remove_dir_all(folder)
}
