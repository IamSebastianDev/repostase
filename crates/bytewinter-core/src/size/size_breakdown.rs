use serde::Serialize;

// The four parts do not overlap, so they add up to the total. They mirror the
// "where the space goes" bar of the dashboard and answer the question the app
// exists for: how much of this could come back?
/// Where a repository's disk usage goes, in allocated bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct SizeBreakdown {
    /// The `.git` directory.
    pub git: u64,
    /// Tracked files.
    pub source: u64,
    /// Everything else in the working tree, such as `.env`. Never touched.
    pub other: u64,
    /// Build output that can be rebuilt.
    pub regenerable: u64,
}

impl SizeBreakdown {
    /// Sum of all four parts.
    pub fn total(&self) -> u64 {
        self.git + self.source + self.other + self.regenerable
    }
}
