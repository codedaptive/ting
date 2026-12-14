//! Map kernel errors to file outcomes.

use crate::file_outcome::FileOutcome;
use extract_base_control::KernelError;

pub(super) fn kernel_error_outcome(err: &KernelError) -> FileOutcome {
    match err {
        KernelError::Defer(_) => FileOutcome::Deferred,
        KernelError::Unsupported(_) | KernelError::NotMarkup(_) => FileOutcome::Unsupported,
        // A cancelled extraction is a failed file, the outcome the fork's `parse_error` for a cancelled parse maps
        // to; its error code stays `kernel_cancelled` (`kernel_error_entry`).
        KernelError::Failed(_) | KernelError::Decode(_) | KernelError::Cancelled => FileOutcome::Failed,
    }
}
