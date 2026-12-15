# Extraction fixture comparisons

## matches
- Empty results match four empty collections → tests/compare.rs::empty
- Missing or extra collections and malformed rows fail → tests/compare.rs::empty
- Node timestamps and emission order do not affect equality → tests/compare.rs::order_and_clock
- Every other node field must match → tests/compare.rs::order_and_clock
- Duplicate rows retain their multiplicity → tests/compare.rs::multiplicity
- Errors, references and edges are compared independently → tests/compare.rs::collections

## ordered
- Empty results have exactly four empty arrays → tests/compare.rs::empty
- Row order and duplicate rows survive comparison → tests/compare.rs::multiplicity
- Runtime stamps are excluded and node order is preserved → tests/compare.rs::order_and_clock

## named
- Empty results and different spellings give no node → tests/compare.rs::node_lookup
- Skip other kinds and return the first exact match in emission order → tests/compare.rs::node_lookup
