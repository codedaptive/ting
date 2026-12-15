//! The fallback preserves errors it cannot handle.

use extract_recovery::walker_fallback;
use extract_base_context::ExtractCancel;
use extract_base::KernelError;
use ::shared_model::Language;

#[test]
fn defer_fallback_non_defer_errors_are_returned_unchanged() {
    for error in [KernelError::Failed("grammar failed".into()), KernelError::Decode("bad tables".into()), KernelError::Unsupported(Language::Swift), KernelError::NotMarkup(Language::Swift)] {
        assert_eq!(walker_fallback("a.swift", "class A {}", Language::Swift, error.clone(), &ExtractCancel::new()), Err(error));
    }
}

#[test]
fn defer_fallback_without_an_extractor_returns_the_original_defer() {
    let error = KernelError::Defer("original defer".into());
    assert_eq!(walker_fallback("a.go", "package a\nfunc f( {\n", Language::Go, error.clone(), &ExtractCancel::new()), Err(error));
}

#[test]
fn set_token_propagates_cancelled_from_swift_fallback() {
    let cancel = ExtractCancel::new();
    cancel.set();
    assert_eq!(
        walker_fallback("Sources/App/routes.swift", "app.get(\"todos\", use: index)\nfunc f( {\n", Language::Swift, KernelError::Defer("defer: parse tree contains errors".into()), &cancel),
        Err(KernelError::Cancelled)
    );
}

#[test]
fn set_token_preserves_non_defer_error() {
    let cancel = ExtractCancel::new();
    cancel.set();
    let error = KernelError::Failed("grammar failed".into());
    assert_eq!(walker_fallback("a.swift", "class A {}", Language::Swift, error.clone(), &cancel), Err(error));
}
