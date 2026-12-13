pub(crate) mod database_filename {
    /// The name of Ting's index file, `ccting.db`, inside a project's data directory. It is not the fork's
    /// `codegraph.db`: the formats differ, and both tools can index the same project side by side, so neither opens
    /// the other's file.
    pub const DATABASE_FILENAME: &str = "ccting.db";
}

pub mod database_path {
    use std::path::{Path, PathBuf};

    use crate::database_path_in::database_path_in;

    /// The index file of the project at `project_root`, in the data folder `CCTING_DIR` names (read on every call;
    /// a value that is not valid UTF-8 counts as unset): `database_path_in` with that value.
    pub fn database_path(project_root: &Path) -> PathBuf {
        database_path_in(project_root, std::env::var("CCTING_DIR").ok().as_deref())
    }
}

pub mod database_path_in {
    use std::path::{Path, PathBuf};

    use crate::database_filename::DATABASE_FILENAME;
    use crate::index_dir_name_for::index_dir_name_for;
    use store_kit::wsl::is_wsl_windows_drive;

    /// The index file of the project at `project_root`: `<root>/<data dir>/ccting.db`. `folder` is the data-folder
    /// name as `CCTING_DIR` would carry it. None or blank gives `.ccting`, or `.ccting-wsl` for a fresh
    /// project on a Windows drive under WSL; an invalid name falls back to `.ccting` with the one warning.
    pub fn database_path_in(project_root: &Path, folder: Option<&str>) -> PathBuf {
        project_root
            .join(index_dir_name_for(project_root, folder, || is_wsl_windows_drive(project_root)))
            .join(DATABASE_FILENAME)
    }
}

pub mod index_dir {
    use std::path::{Path, PathBuf};

    use crate::index_dir_in::index_dir_in;

    /// The project's index directory for the folder `CCTING_DIR` names (read on every call; a value that is not
    /// valid UTF-8 counts as unset): `index_dir_in` with that value. Resolving the path creates nothing.
    pub fn index_dir(project_root: &Path) -> PathBuf {
        index_dir_in(project_root, std::env::var("CCTING_DIR").ok().as_deref())
    }
}

pub mod index_dir_in {
    use std::path::{Path, PathBuf};

    use crate::database_path_in::database_path_in;

    /// The project's index directory for `folder` (the name as `CCTING_DIR` would carry it, under the naming
    /// policy of `database_path_in`). Resolving the path creates nothing.
    pub fn index_dir_in(project_root: &Path, folder: Option<&str>) -> PathBuf {
        // database_path_in owns the naming policy and always appends the database filename.
        let mut path = database_path_in(project_root, folder);
        path.pop();
        path
    }
}

pub mod index_dir_name {
    use crate::configured_index_dir_name::configured_index_dir_name;

    /// The configured default directory name, reading `CCTING_DIR` on every call. Unset or non-UTF-8 values
    /// count as unset; empty or blank values use `.ccting`. Invalid folder names use the same default and
    /// warn once per process on stderr. This does not apply the per-project WSL directory selection.
    pub fn index_dir_name() -> String {
        let configured = std::env::var("CCTING_DIR").ok();
        configured_index_dir_name(configured.as_deref())
    }
}
