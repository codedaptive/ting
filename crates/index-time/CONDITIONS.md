# Conditions

- before the epoch → zero: tests/clock.rs::epoch_boundaries
- at the epoch → zero: tests/clock.rs::epoch_boundaries
- after the epoch → whole milliseconds: tests/clock.rs::epoch_boundaries
- elapsed_ms of zero is zero: tests/clock.rs::durations
- elapsed_ms preserves fractional milliseconds: tests/clock.rs::durations
