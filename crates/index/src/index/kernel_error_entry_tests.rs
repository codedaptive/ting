// codechi:test rit
use super::kernel_error_entry;
use ::extract_base::KernelError;
use ::shared::Language;
use ::shared::Severity;

#[test]
fn a_cancelled_extraction_is_an_error_with_the_cancelled_code() {
    let entry = kernel_error_entry("a.rs", &KernelError::Cancelled);
    assert_eq!(entry.code.as_deref(), Some("kernel_cancelled"));
    assert_eq!(entry.severity, Severity::Error);
    assert_eq!(entry.message, "extraction cancelled");
    assert_eq!(entry.file_path.as_deref(), Some("a.rs"));
    assert_eq!(entry.line, None);
    assert_eq!(entry.column, None);
}

#[test]
fn a_defer_is_an_error_with_the_kernels_message_and_the_defer_code() {
    let entry = kernel_error_entry("a.rs", &KernelError::Defer("defer: parse tree contains errors".into()));
    assert_eq!(entry.code.as_deref(), Some("kernel_defer"));
    assert_eq!(entry.severity, Severity::Error);
    assert_eq!(entry.message, "defer: parse tree contains errors");
    assert_eq!(entry.file_path.as_deref(), Some("a.rs"));
}

#[test]
fn a_language_the_kernel_does_not_walk_is_a_warning_naming_it() {
    let entry = kernel_error_entry("a.svelte", &KernelError::Unsupported(Language::Svelte));
    assert_eq!(entry.code.as_deref(), Some("unsupported_language"));
    assert_eq!(entry.severity, Severity::Warning);
    assert!(entry.message.contains("svelte"), "{}", entry.message);
}

#[test]
fn no_markup_extractor_is_a_warning_with_its_own_code_naming_the_language() {
    let entry = kernel_error_entry("a.sol", &KernelError::NotMarkup(Language::Solidity));
    assert_eq!(entry.code.as_deref(), Some("no_extractor"));
    assert_eq!(entry.severity, Severity::Warning);
    assert!(entry.message.contains("solidity"), "{}", entry.message);
    assert_eq!(entry.file_path.as_deref(), Some("a.sol"));
}

#[test]
fn a_failure_and_a_decode_error_are_errors_with_their_own_codes() {
    let failed = kernel_error_entry("a.go", &KernelError::Failed("no tree".into()));
    assert_eq!(
        (failed.code.as_deref(), failed.severity),
        (Some("parse_error"), Severity::Error)
    );
    assert!(failed.message.contains("no tree"));
    let decode = kernel_error_entry("a.go", &KernelError::Decode("short table".into()));
    assert_eq!(
        (decode.code.as_deref(), decode.severity),
        (Some("kernel_decode"), Severity::Error)
    );
    assert!(decode.message.contains("short table"));
}
