// codechi:test rit
use super::kernel_message_error::kernel_message_error;
use ::extract_base::KernelError;

#[test]
fn cancel_parse_message_is_cancelled() {
    assert_eq!(kernel_message_error("cancel: parse stopped".into()), KernelError::Cancelled);
}

#[test]
fn cancel_walk_message_is_cancelled() {
    assert_eq!(kernel_message_error("cancel: walk stopped".into()), KernelError::Cancelled);
}

#[test]
fn cancel_prefix_wins_over_defer() {
    assert_eq!(kernel_message_error("cancel: defer: x".into()), KernelError::Cancelled);
}

#[test]
fn defer_prefix_preserves_message() {
    assert_eq!(kernel_message_error("defer: parse tree contains errors".into()), KernelError::Defer("defer: parse tree contains errors".into()));
}

#[test]
fn embedded_defer_preserves_message() {
    assert_eq!(kernel_message_error("kernel: defer: nesting too deep".into()), KernelError::Defer("kernel: defer: nesting too deep".into()));
}

#[test]
fn ordinary_message_is_failed() {
    assert_eq!(kernel_message_error("no tree".into()), KernelError::Failed("no tree".into()));
}

#[test]
fn embedded_cancel_is_failed() {
    assert_eq!(kernel_message_error("grammar failed: cancel: x".into()), KernelError::Failed("grammar failed: cancel: x".into()));
}
