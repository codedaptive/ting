use std::path::Path;

use persistence_kit::estate_migration::MigrationError;
use persistence_kit::load_install_key;
use persistence_kit::EstateConfiguration;
use persistence_kit::EstateEncryptionConfig;
use persistence_kit::InstallKeyBackup;
use persistence_kit::SqliteStorage;
use persistence_kit::StorageError;
use persistence_kit::StorageResult;

const ADMISSION_KEY_REFUSAL: &str = "cannot be read for the admission open";

pub(crate) fn admit_restoring_key(
    config: EstateConfiguration,
    path: &Path,
) -> StorageResult<Option<SqliteStorage>> {
    match SqliteStorage::admit(config.clone()) {
        Err(StorageError::BackendUnavailable { reason }) if reason.contains(ADMISSION_KEY_REFUSAL) => {
            let key = loaded_install_key(path, config.install_key_backup.as_ref())?;
            let mut keyed = config;
            keyed.encryption_config = EstateEncryptionConfig::full_database_with_key(key);
            SqliteStorage::admit(keyed)
        }
        admitted => admitted,
    }
}

fn loaded_install_key(path: &Path, backup: Option<&InstallKeyBackup>) -> StorageResult<Vec<u8>> {
    let directory = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let default;
    let backup = match backup {
        Some(backup) => backup,
        None => {
            default = InstallKeyBackup::platform_default().map_err(storage_error)?;
            &default
        }
    };
    load_install_key(directory, backup)
        .map(|loaded| loaded.key)
        .map_err(storage_error)
}

fn storage_error(error: MigrationError) -> StorageError {
    match error {
        MigrationError::SqliteInitializeFailed { rc } => StorageError::SqliteInitializeFailed { rc },
        other => StorageError::BackendError {
            underlying: other.to_string(),
        },
    }
}
