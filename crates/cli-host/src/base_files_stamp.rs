use ::host_lock::writer::read_index_identity_at_database;
use ::store::location::{database_path, database_path_in};
use std::path::PathBuf;

pub(super) fn base_files_stamp(bases: &[PathBuf], key: Option<&str>) -> String {
    bases
        .iter()
        .map(|base| {
            let db = match key {
                None => database_path(base),
                Some(_) => database_path_in(base, key),
            };
            let id = read_index_identity_at_database(&db)
                .map(|identity| identity.db_id)
                .unwrap_or_else(|| "-".into());
            format!("{}={id}", base.display())
        })
        .collect::<Vec<_>>()
        .join(";")
}
