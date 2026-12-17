# RecordingSearchSink

The [SearchSink contract](../search-sink-api/CONDITIONS.md) applies.

- A fresh recorder satisfies the search sink contract → tests/contract.rs::recorded_transactions
- Writes retain their arguments in order and reads add no calls → tests/contract.rs::recorded_transactions
- A rebuild retains the supplied node order and generates no progress → tests/contract.rs::rebuild_with_progress_defaults_to_one_rebuild_and_never_calls_progress
- Failed writes remain visible and cannot replace the last accepted stamp → tests/contract.rs::refused_writes
- The failure switch also refuses reads until reset → tests/contract.rs::refused_writes
