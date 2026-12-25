use persistence_kit::StorageError;

const ADMISSION_KEY_REFUSAL: &str = "cannot be read for the admission open";

pub(crate) fn kit_key_refusal(error: &StorageError) -> bool {
    match error {
        StorageError::BackendError { underlying } => {
            underlying.contains("install key") || underlying.contains("estate key")
        }
        StorageError::BackendUnavailable { reason } => reason.contains(ADMISSION_KEY_REFUSAL),
        _ => false,
    }
}
