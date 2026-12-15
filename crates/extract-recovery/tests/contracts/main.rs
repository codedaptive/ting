mod dart;
mod kotlin;
mod luau;
mod typescript;
mod walker_fallback;
mod walker_fallback_js;
mod lua;

use extract_recovery::walker_fallback;
use extract_base_context::ExtractCancel;
use extract_base::KernelError;
use shared_model::{ExtractionResult, Language};

fn walk(path: &str, source: &str, language: Language) -> ExtractionResult {
    let result = walker_fallback(path, source, language, KernelError::Defer("defer: test".into()), &ExtractCancel::new());
    assert!(result.is_ok(), "deferred file must be walked: {result:?}");
    result.unwrap()
}
