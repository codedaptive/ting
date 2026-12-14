# Conditions

- pending → neither check nor write: tests/synthesis.rs::synthesis_becomes_pending_only_after_a_successful_mark
- clean → no write: tests/synthesis.rs::synthesis_becomes_pending_only_after_a_successful_mark
- due → mark before setting pending: tests/synthesis.rs::synthesis_becomes_pending_only_after_a_successful_mark
- check failure → no write and propagate: tests/synthesis.rs::synthesis_becomes_pending_only_after_a_successful_mark
- mark failure → leave unset and propagate: tests/synthesis.rs::synthesis_becomes_pending_only_after_a_successful_mark
- clean removal → no metadata: tests/synthesis.rs::file_changes_reach_the_marker_once
- prior synthesis input → mark pending: tests/synthesis.rs::file_changes_reach_the_marker_once
- already pending → skip metadata: tests/synthesis.rs::file_changes_reach_the_marker_once
- overlay → always due: tests/synthesis.rs::initial_synthesis_and_cancellation
- empty graph → no synthesis: tests/synthesis.rs::initial_synthesis_and_cancellation
- pending flag → due: tests/synthesis.rs::initial_synthesis_and_cancellation
- absent or clear cancellation flag → continue: tests/synthesis.rs::initial_synthesis_and_cancellation
- flag raised during run → cancel: tests/synthesis.rs::initial_synthesis_and_cancellation
