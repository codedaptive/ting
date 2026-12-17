// codechi:test zut
use super::KernelError;
use ::shared::Language;

#[test]
fn cancelled_display_is_extraction_cancelled() {
    assert_eq!(KernelError::Cancelled.to_string(), "extraction cancelled");
}

#[test]
fn display_says_which_failure_it_is() {
    let defer = KernelError::Defer("defer: parse tree contains errors".into());
    assert_eq!(defer.to_string(), "defer: parse tree contains errors");
    assert_eq!(KernelError::Unsupported(Language::Vue).to_string(), "the kernel does not extract vue");
    assert_eq!(KernelError::NotMarkup(Language::Typescript).to_string(), "no markup extractor for typescript");
    assert_eq!(KernelError::Failed("no csharp grammar".into()).to_string(), "kernel extraction failed: no csharp grammar");
    assert_eq!(KernelError::Decode("bad row".into()).to_string(), "kernel tables did not decode: bad row");
}

#[test]
fn is_a_std_error() {
    let error: Box<dyn std::error::Error> = Box::new(KernelError::Failed("x".into()));
    assert!(error.source().is_none());
}
