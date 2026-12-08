-- Every scan is a snapshot: stats are never updated in place, so the history
-- chart can replay them. Repositories are identified by path across scans.
CREATE TABLE IF NOT EXISTS scans (
    id         INTEGER PRIMARY KEY,
    scanned_at INTEGER NOT NULL,
    roots      TEXT    NOT NULL,
    -- Folders that could not be read, one per line.
    unreadable TEXT
);

CREATE TABLE IF NOT EXISTS repos (
    id   INTEGER PRIMARY KEY,
    path TEXT NOT NULL UNIQUE
);

CREATE TABLE IF NOT EXISTS repo_stats (
    scan_id           INTEGER NOT NULL REFERENCES scans(id),
    repo_id           INTEGER NOT NULL REFERENCES repos(id),
    last_commit       INTEGER,
    last_activity     INTEGER,
    commits           INTEGER NOT NULL,
    branches          INTEGER NOT NULL,
    uncommitted_files INTEGER NOT NULL,
    unpushed          INTEGER NOT NULL,
    git_bytes         INTEGER NOT NULL,
    source_bytes      INTEGER NOT NULL,
    other_bytes       INTEGER NOT NULL,
    regenerable_bytes INTEGER NOT NULL,
    files             INTEGER NOT NULL,
    lines             INTEGER NOT NULL,
    PRIMARY KEY (scan_id, repo_id)
);

CREATE TABLE IF NOT EXISTS repo_languages (
    scan_id  INTEGER NOT NULL REFERENCES scans(id),
    repo_id  INTEGER NOT NULL REFERENCES repos(id),
    language TEXT    NOT NULL,
    files    INTEGER NOT NULL,
    lines    INTEGER NOT NULL,
    -- NULL in snapshots from before they were counted.
    comments INTEGER,
    blanks   INTEGER,
    PRIMARY KEY (scan_id, repo_id, language)
);

CREATE TABLE IF NOT EXISTS repo_artifacts (
    scan_id    INTEGER NOT NULL REFERENCES scans(id),
    repo_id    INTEGER NOT NULL REFERENCES repos(id),
    path       TEXT    NOT NULL,
    ecosystem  TEXT    NOT NULL,
    bytes      INTEGER NOT NULL,
    PRIMARY KEY (scan_id, repo_id, path)
);

-- The sweep log: what was removed, from where, how much and when.
CREATE TABLE IF NOT EXISTS sweeps (
    id       INTEGER PRIMARY KEY,
    swept_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS sweep_items (
    id         INTEGER PRIMARY KEY,
    sweep_id   INTEGER NOT NULL REFERENCES sweeps(id),
    repo_path  TEXT    NOT NULL,
    path       TEXT    NOT NULL,
    bytes      INTEGER NOT NULL,
    removed_at INTEGER NOT NULL
);

-- What a repository looked like before it was swept, and how to rebuild it.
-- Artifacts and steps are JSON, so the shape can grow (tier 2) without new tables.
CREATE TABLE IF NOT EXISTS manifests (
    id          INTEGER PRIMARY KEY,
    sweep_id    INTEGER NOT NULL REFERENCES sweeps(id),
    repo_path   TEXT    NOT NULL,
    artifacts   TEXT    NOT NULL,
    steps       TEXT    NOT NULL,
    restored_at INTEGER
);

-- The folders chosen to be scanned.
CREATE TABLE IF NOT EXISTS roots (
    path TEXT PRIMARY KEY
);

-- What the user chose, as one JSON document, so settings can be added without new
-- columns. The check keeps it a single row.
CREATE TABLE IF NOT EXISTS settings (
    id    INTEGER PRIMARY KEY CHECK (id = 1),
    value TEXT NOT NULL
);

-- Repositories that are never swept.
CREATE TABLE IF NOT EXISTS pins (
    path TEXT PRIMARY KEY
);
