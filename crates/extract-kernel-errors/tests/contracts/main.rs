use extract_base::KernelError::{Cancelled, Defer, Failed};
use extract_kernel_errors::kernel_message_error;

#[test]
fn cancellation_requires_a_prefix_and_takes_precedence_over_deferral() {
    for message in ["cancel: parse stopped", "cancel: walk stopped", "cancel: defer: x"] {
        assert_eq!(kernel_message_error(message.into()), Cancelled);
    }
    for message in ["defer: parse tree contains errors", "kernel: defer: nesting too deep"] {
        assert_eq!(kernel_message_error(message.into()), Defer(message.into()));
    }
    for message in ["no tree", "grammar failed: cancel: x"] {
        assert_eq!(kernel_message_error(message.into()), Failed(message.into()));
    }
}
