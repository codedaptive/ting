# extract-kernel-errors

## kernel_message_error
- A leading cancel marker wins over any defer marker → tests/contracts/main.rs::cancellation_requires_a_prefix_and_takes_precedence_over_deferral
- A defer marker anywhere else retains the entire message → tests/contracts/main.rs::cancellation_requires_a_prefix_and_takes_precedence_over_deferral
- Other failures retain the message, including embedded cancel markers → tests/contracts/main.rs::cancellation_requires_a_prefix_and_takes_precedence_over_deferral
