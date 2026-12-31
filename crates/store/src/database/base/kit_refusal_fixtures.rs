use persistence_kit::StorageError;

pub(super) const EE_KEY_REFUSAL: &str = "the estate key at /x/db.key cannot be read and no usable backup was found at /h/b (missing). MOOTx01 will not make a new key: a new key cannot open estates encrypted with the old one. Restore db.key (32 bytes, owner-only) to /x/db.key from your own copy, or restore the backup to /h/b, then start again.";

pub(super) const ADMISSION_REFUSAL: &str = "the install key at /x/db.key cannot be read for the admission open: missing. The admission open never restores or mints a key; the ordinary open or `mootx01 upgrade` restores it from the backup record.";

pub(super) fn backend(text: &str) -> StorageError {
    StorageError::BackendError {
        underlying: text.into(),
    }
}

pub(super) fn unavailable(text: &str) -> StorageError {
    StorageError::BackendUnavailable {
        reason: text.into(),
    }
}
