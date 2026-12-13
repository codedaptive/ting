//! `kernel_message_error`: a kernel walk's error message as a typed `KernelError`.

use ::extract_base::KernelError;

/// Classify a message the kernel's guarded walk returned. A message starting `cancel:` is `Cancelled`: that is the
/// prefix the planned upstream kernel hook returns (`cancel: parse stopped` / `cancel: walk stopped`); today's
/// kernel never produces it. Otherwise a message containing `defer:` (parse errors, nesting deeper than the stack
/// allows) is `Defer`, and any other is `Failed`; both keep the message.
pub fn kernel_message_error(message: String) -> KernelError {
    if message.starts_with("cancel:") {
        KernelError::Cancelled
    } else if message.contains("defer:") {
        KernelError::Defer(message)
    } else {
        KernelError::Failed(message)
    }
}
