//! `kernel_error_entry`: the error or warning a file gets when no extractor gave it a result.

use extract_base_control::KernelError;
use shared_model::ExtractionError;
use shared_model::Severity;

/// The `ExtractionError` recorded for `file_path` when extraction returned `err`, with the code the build's
/// counts and a later sync go by:
/// - `Defer` is `kernel_defer`, an error carrying the kernel's own message (it contains `defer:`). No walker
///   recovered the file: its language has none, or the guarded walk failed. It is stored with this error and no
///   nodes; the fork's recovery path is `4fdda779`, `src/extraction/tree-sitter.ts`:10238-10251.
/// - `Unsupported` is `unsupported_language`, a warning: `extract_file` was asked for a language the kernel does
///   not walk.
/// - `NotMarkup` is `no_extractor`, a warning: neither the kernel nor a hand-written extractor serves the language
///   yet. This is the one a cold build gives a file in such a language.
/// - `Failed` is `parse_error`, the fork's code for an extraction that threw.
/// - `Decode` is `kernel_decode`, an error: the kernel's tables did not match this build.
/// - `Cancelled` is `kernel_cancelled`, an error carrying its Display (`extraction cancelled`): the run's cancel
///   token was set while the file was extracted.
pub fn kernel_error_entry(file_path: &str, err: &KernelError) -> ExtractionError {
    let (code, severity, message) = match err {
        KernelError::Defer(message) => ("kernel_defer", Severity::Error, message.clone()),
        KernelError::Unsupported(language) => (
            "unsupported_language",
            Severity::Warning,
            format!("The kernel does not extract {language}; the file is recorded without nodes"),
        ),
        KernelError::NotMarkup(language) => (
            "no_extractor",
            Severity::Warning,
            format!("No extractor serves {language} yet; the file is recorded without nodes"),
        ),
        KernelError::Failed(_) => ("parse_error", Severity::Error, err.to_string()),
        KernelError::Decode(_) => ("kernel_decode", Severity::Error, err.to_string()),
        KernelError::Cancelled => ("kernel_cancelled", Severity::Error, err.to_string()),
    };
    ExtractionError {
        message,
        file_path: Some(file_path.to_string()),
        line: None,
        column: None,
        severity,
        code: Some(code.to_string()),
    }
}
