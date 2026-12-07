/// Where a repository's disk usage goes, in allocated bytes.
///
/// The four parts do not overlap, so they add up to the total. The split mirrors
/// the "where the space goes" bar of the dashboard, and it answers the question
/// the app exists for: how much of this could come back?
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SizeBreakdown {
    /// The `.git` directory: history.
    pub git: u64,
    /// Tracked files.
    pub source: u64,
    /// Everything else in the working tree that no allowlist recognises, ignored
    /// or not (think `.env` or local data). It is never touched.
    pub other: u64,
    /// Recognised build output that could be rebuilt.
    pub regenerable: u64,
}

impl SizeBreakdown {
    pub fn total(&self) -> u64 {
        self.git + self.source + self.other + self.regenerable
    }
}
