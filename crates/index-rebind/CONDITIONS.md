# Conditions

- moved, added and removed definitions → sorted unique names: tests/definitions.rs::the_delta_names_changed_file_bindings_once_in_sorted_order
- unchanged binding → omit: tests/definitions.rs::the_delta_names_changed_file_bindings_once_in_sorted_order
- empty graph → no definition pairs: tests/steps.rs::empty_and_changed
- empty delta or no matching nodes → synthesis stays closed: tests/steps.rs::empty_and_changed
- disabled resolution → no module reads or writes: tests/steps.rs::empty_and_changed
- cancelled, skipped, or empty delta → no rebind: tests/steps.rs::empty_and_changed
- changed files → pass current edge watermark and ceiling: tests/steps.rs::empty_and_changed
- edge read error → propagate before requeue: tests/steps.rs::empty_and_changed
- no pending references → no sweep: tests/steps.rs::sweep_and_refresh
- cancelled or skipped resolution → no refresh: tests/steps.rs::sweep_and_refresh
- refresh failure → propagate: tests/steps.rs::sweep_and_refresh
- pending references → add both runs’ counts and elapsed times: tests/steps.rs::sweep_and_refresh
- no changed files → no row watermark: tests/edges.rs::reopen
- changed source or missing reference stamp → never replace the edge: tests/edges.rs::reopen
- multiple eligible edges → replace once in row order with original qualified names and sites: tests/edges.rs::reopen
- failed replacement → return error before marking synthesis: tests/edges.rs::reopen
- newly pending rows → failures from the sweep replace the first outcome: tests/steps.rs::sweep_failure
- skipped or cancelled first pass → leave pending rows for another run: tests/steps.rs::sweep_failure
