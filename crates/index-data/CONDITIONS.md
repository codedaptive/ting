# Index data

## ProjectKind

- String::from(Index) writes index → tests/names.rs::project_kinds
- String::from(Overlay) writes overlay → tests/names.rs::project_kinds
- try_from accepts both wire names unchanged → tests/names.rs::project_kinds
- Empty, differently cased and unknown names fail with the offending value → tests/names.rs::project_kinds

## IndexPhase and IndexProgress

- label names scanning, parsing, resolving and linking → tests/names.rs::phase_names_and_labels
- label is absent for a storing batch → tests/names.rs::phase_names_and_labels
- progress_name gives the lowercase wire spelling of all five phases → tests/names.rs::phase_names_and_labels
- Unknown phases fail to decode → tests/names.rs::phase_names_and_labels
- Every phase preserves its counts and file → tests/values.rs::progress
- A pulse omits currentFile and reads it as absent → tests/values.rs::progress

## IndexResult and SyncResult

- Builds preserve flags, counts, extraction errors and warnings in camelCase → tests/values.rs::build
- The wire omits discovery tallies and per-step times → tests/values.rs::build
- Only failed resolution supplies an error string → tests/values.rs::resolution_and_timing_on_the_wire
- A reported error restores Failed with the original message → tests/values.rs::resolution_and_timing_on_the_wire
- Missing and null resolutionError indicate unreported resolution → tests/values.rs::resolution_and_timing_on_the_wire
- A non-string error fails to decode → tests/values.rs::resolution_and_timing_on_the_wire
- A decoded result has only total time and no discovery tallies → tests/values.rs::resolution_and_timing_on_the_wire
- A cancelled sync preserves flags, ordered paths, counts and warnings → tests/values.rs::sync
- A sync embeds the same build wire format for extraction → tests/values.rs::sync

## FunctionFacts
- The body and returned call site round trip with their version → tests/values.rs::structural_facts_version
- An unversioned record cannot decode as current → tests/values.rs::structural_facts_version

## IndexResult::new

- IndexResult::new preserves zero, ordinary and maximum discovery counts and their scan times → tests/initial.rs::times_and_initial_counts
- A new result has zero row and outcome counts, no errors, warnings or skip summary and no resolution → tests/initial.rs::times_and_initial_counts
