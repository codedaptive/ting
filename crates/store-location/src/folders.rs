pub mod create_directory {
    use std::io;
    use std::path::Path;

    use crate::create_directory_in::create_directory_in;

    /// Create the data directory `CCTING_DIR` names (read on every call; a value that is not valid UTF-8 counts as
    /// unset), refusing an initialized index with `AlreadyExists`: `create_directory_in` with that value.
    pub fn create_directory(project_root: &Path) -> io::Result<()> {
        create_directory_in(project_root, std::env::var("CCTING_DIR").ok().as_deref())
    }
}

pub mod remove_directory {
    use std::io;
    use std::path::Path;

    use crate::remove_directory_in::remove_directory_in;

    /// Remove the data-directory entry `CCTING_DIR` names (read on every call; a value that is not valid UTF-8
    /// counts as unset), never following a symlink: `remove_directory_in` with that value.
    pub fn remove_directory(project_root: &Path) -> io::Result<()> {
        remove_directory_in(project_root, std::env::var("CCTING_DIR").ok().as_deref())
    }
}

pub mod subproject_scan_options {
    /// How deep `find_indexed_subproject_roots` scans and how many roots it collects.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct SubprojectScanOptions {
        /// The deepest level below the root whose directories are checked; the root's children are level 1.
        pub max_depth: usize,
        /// The scan stops once this many indexed roots are found.
        pub max: usize,
    }
}

mod subproject_scan_options_default {
    use crate::SubprojectScanOptions;

    impl Default for SubprojectScanOptions {
        fn default() -> Self {
            Self { max_depth: 4, max: 64 }
        }
    }
}

pub(crate) mod gitignore_content {
    /// A bare `*` ignores everything in the data folder, this file included, so the folder never shows in git.
    pub const GITIGNORE_CONTENT: &str = "# Ting data files — local to each machine, not for committing; `*` ignores this folder, this file included.\n*\n";
}

pub mod looks_like_project_root {
    use std::path::Path;

    /// Manifests that mark a directory as a project or workspace root, in the fork's order. The caller gates the
    /// sub-project down-scan on one of these (`find_indexed_subproject_roots` does not), so a non-project working
    /// directory is a cheap no-op, not a deep crawl.
    const WORKSPACE_ROOT_MANIFESTS: [&str; 18] = [
        "package.json",
        "pnpm-workspace.yaml",
        "lerna.json",
        "nx.json",
        "turbo.json",
        "go.work",
        "go.mod",
        "Cargo.toml",
        "pom.xml",
        "build.gradle",
        "build.gradle.kts",
        "settings.gradle",
        "pyproject.toml",
        "composer.json",
        "Gemfile",
        "rush.json",
        "WORKSPACE",
        "WORKSPACE.bazel",
    ];

    /// Whether any workspace manifest exists in `dir`, as a file or a directory (symlinks followed, like
    /// `existsSync`). The fork's helper is private and its caller, `planFrontload`, is the server's; it is
    /// public here so the server crate can call it.
    pub fn looks_like_project_root(dir: &Path) -> bool {
        WORKSPACE_ROOT_MANIFESTS.iter().any(|manifest| dir.join(manifest).exists())
    }
}

pub(crate) mod sidecar_path {
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};

    /// `db_path` with `suffix` appended to its last component: `ccting.db-wal` for `-wal`, `ccting.db-shm` for
    /// `-shm`. SQLite names its write-ahead log and shared-memory index this way.
    pub(crate) fn sidecar_path(db_path: &Path, suffix: &str) -> PathBuf {
        let mut name = OsString::from(db_path.as_os_str());
        name.push(suffix);
        PathBuf::from(name)
    }
}

pub mod admit_error {
    /// Why the store at a path was not admitted.
    #[derive(Debug)]
    pub enum AdmitError {
        /// The path is not valid UTF-8; the Kit takes paths as text.
        NotUtf8,
        /// The Kit's admission refused.
        Kit(persistence_kit::StorageError),
    }
}

pub mod db_file_kind {
    /// What `classify_db_file` found at a database path.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum DbFileKind {
        /// Nothing is at the path, or a directory is.
        NoFile,
        /// A nonempty regular file with no plaintext SQLite header and no readable key to decode it. Foreign bytes and
        /// an encrypted index whose `db.key` is missing, unreadable or wrong answer the same: the Kit cannot tell them
        /// apart.
        NotSqlite,
        /// A SQLite file, possibly empty, with no version recorded for the store.
        NoStoreVersion,
        /// A SQLite file with this version recorded for the store (`STORE_KIT_ID`); never 0.
        StoreVersion(i32),
    }
}

pub mod find_indexed_subproject_roots {
    use std::path::{Path, PathBuf};

    use crate::find_indexed_subproject_roots_in::find_indexed_subproject_roots_in;
    use crate::SubprojectScanOptions;

    /// `find_indexed_subproject_roots_in` with the data folder `CCTING_DIR` names (read on every call; a value
    /// that is not valid UTF-8 counts as unset). The scan rules are on `find_indexed_subproject_roots_in`.
    pub fn find_indexed_subproject_roots(
        root: &Path,
        home: Option<&Path>,
        options: SubprojectScanOptions,
    ) -> Vec<PathBuf> {
        find_indexed_subproject_roots_in(root, home, options, std::env::var("CCTING_DIR").ok().as_deref())
    }
}
