/// Where a repository's disk usage goes, in allocated bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SizeBreakdown {
    /// The `.git` directory: history.
    pub git: u64,
    /// Tracked files.
    pub source: u64,
    /// Everything else in the working tree that no allowlist recognises,
    /// ignored or not. It is never touched.
    pub other: u64,
    /// Recognised build output that could be rebuilt.
    pub regenerable: u64,
}

impl SizeBreakdown {
    pub fn total(&self) -> u64 {
        self.git + self.source + self.other + self.regenerable
    }
}
