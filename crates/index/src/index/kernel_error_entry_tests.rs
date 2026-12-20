// codechi:test rit
use super::kernel_error_entry;
use ::extract_base::KernelError;
use ::shared::Severity;

#[test]
fn a_defer_is_an_error_with_the_kernels_message_and_the_defer_code() {
    let entry = kernel_error_entry("a.rs", &KernelError::Defer("defer: parse tree contains errors".into()));
    assert_eq!(entry.code.as_deref(), Some("kernel_defer"));
    assert_eq!(entry.severity, Severity::Error);
    assert_eq!(entry.message, "defer: parse tree contains errors");
    assert_eq!(entry.file_path.as_deref(), Some("a.rs"));
}
