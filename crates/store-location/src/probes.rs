pub mod has_foreign_db_file {
    use std::path::Path;

    use crate::has_foreign_db_file_in::has_foreign_db_file_in;

    /// Whether the database file in the data folder `CCTING_DIR` names (read on every call; a value that is not
    /// valid UTF-8 counts as unset) is one SQLite refuses as NOTADB: `has_foreign_db_file_in` with that value.
    pub fn has_foreign_db_file(project_root: &Path) -> bool {
        has_foreign_db_file_in(project_root, std::env::var("CCTING_DIR").ok().as_deref())
    }
}

pub mod has_foreign_db_file_in {
    use std::path::Path;

    use crate::database_path_in::database_path_in;
    use crate::probe_schema::probe_schema;
    use crate::schema_probe_result::SchemaProbeResult;

    /// True only when the Kit reports SQLite's NOTADB for a nonempty regular database file in the data folder
    /// `folder` names (as `CCTING_DIR` would carry it; see `database_path_in`). Unknown inspection failures do not
    /// classify the file as foreign. The probe may switch a SQLite file to WAL, but never deletes it.
    pub fn has_foreign_db_file_in(project_root: &Path, folder: Option<&str>) -> bool {
        let path = database_path_in(project_root, folder);
        std::fs::metadata(&path).is_ok_and(|metadata| {
            metadata.is_file() && metadata.len() > 0 && probe_schema(&path) == SchemaProbeResult::NotSqlite
        })
    }
}

pub mod has_key_refused_db_file {
    use std::path::Path;

    use crate::has_key_refused_db_file_in::has_key_refused_db_file_in;

    /// Whether the database file in the data folder `CCTING_DIR` names (read on every call; a value that is not
    /// valid UTF-8 counts as unset) is one the Kit refuses to open over an estate key: `has_key_refused_db_file_in`
    /// with that value.
    pub fn has_key_refused_db_file(project_root: &Path) -> bool {
        has_key_refused_db_file_in(project_root, std::env::var("CCTING_DIR").ok().as_deref())
    }
}

pub mod has_schemaless_db {
    use std::path::Path;

    use crate::has_schemaless_db_in::has_schemaless_db_in;

    /// Whether the data folder `CCTING_DIR` names (read on every call; a value that is not valid UTF-8 counts as
    /// unset) holds an empty or schemaless database and no index: `has_schemaless_db_in` with that value.
    pub fn has_schemaless_db(project_root: &Path) -> bool {
        has_schemaless_db_in(project_root, std::env::var("CCTING_DIR").ok().as_deref())
    }
}

pub mod has_schemaless_db_in {
    use std::path::Path;

    use crate::database_path_in::database_path_in;
    use crate::is_initialized_in::is_initialized_in;
    use crate::probe_schema::probe_schema;
    use crate::schema_probe_result::SchemaProbeResult;

    /// True for an empty database file or a SQLite file whose store version the Kit reads as 0, in the data folder
    /// `folder` names (as `CCTING_DIR` would carry it; see `database_path_in`), provided that folder is not
    /// initialized. The probe may switch a SQLite file to WAL; never deletes or repairs the schema.
    pub fn has_schemaless_db_in(project_root: &Path, folder: Option<&str>) -> bool {
        let path = database_path_in(project_root, folder);
        let Ok(metadata) = std::fs::metadata(&path) else {
            return false;
        };
        if !metadata.is_file() || is_initialized_in(project_root, folder) {
            return false;
        }
        metadata.len() == 0 || probe_schema(&path) == SchemaProbeResult::NoSchema
    }
}

pub mod is_initialized {
    use std::path::Path;

    use crate::is_initialized_in::is_initialized_in;

    /// Whether this project has an index in the data folder `CCTING_DIR` names (read on every call; a value that
    /// is not valid UTF-8 counts as unset): `is_initialized_in` with that value.
    pub fn is_initialized(project_root: &Path) -> bool {
        is_initialized_in(project_root, std::env::var("CCTING_DIR").ok().as_deref())
    }
}

pub mod is_initialized_in {
    use std::path::Path;

    use crate::database_path_in::database_path_in;
    use crate::has_index_schema::has_index_schema;

    /// Whether the data folder `folder` names (as `CCTING_DIR` would carry it; see `database_path_in`) is a
    /// directory and its database is a file of at least 100 bytes with a nonzero store version or an unknown
    /// inspection result. NOTADB or version 0 (including a failed read) is false. The probe may switch a SQLite file
    /// to WAL; never deletes it. The answer is memoized by database path, mtime and size, without an owned file
    /// descriptor.
    pub fn is_initialized_in(project_root: &Path, folder: Option<&str>) -> bool {
        let path = database_path_in(project_root, folder);
        if !path.parent().is_some_and(Path::is_dir) {
            return false;
        }
        std::fs::metadata(&path).is_ok_and(|metadata| has_index_schema(&path, &metadata))
    }
}

pub(crate) mod schema_probe_result {
    /// No store version read (including a failed read) or SQLite's NOTADB counts as uninitialized; never deletes.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum SchemaProbeResult {
        Schema,
        NoSchema,
        NotSqlite,
        /// Busy, locked, inaccessible, corrupt, or otherwise impossible to inspect conservatively.
        Unknown,
    }
}
