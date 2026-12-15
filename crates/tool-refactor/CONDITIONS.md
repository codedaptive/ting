# answer
- Missing options use the first page → tests/call.rs::selection_and_errors
- Unit selection and all reach the project index → tests/call.rs::selection_and_errors
- A non-list selection is refused → tests/call.rs::selection_and_errors
- A blank unit is refused → tests/call.rs::selection_and_errors
- A non-boolean all is refused → tests/call.rs::selection_and_errors
- A failed unit read stops before the graph read → tests/call.rs::read_errors
- A graph error reaches the caller → tests/call.rs::read_errors

# render
- Print sites, wrapper names and fixes in plain text → tests/render.rs::evidence_is_text
- Show truncation details → tests/render.rs::evidence_is_text
- Print unsupported language messages → tests/render.rs::evidence_is_text
- Explain an empty answer → tests/render.rs::evidence_is_text
- Clone groups show their test classification and size → tests/render.rs::evidence_is_text
- Site text includes an indexed column and omits an unknown one → tests/render.rs::evidence_is_text
