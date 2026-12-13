# Builder messages

The shared path reply and refusal reasons are covered in [tool-protocol](../tool-protocol/CONDITIONS.md#pathssync).

- BuilderRequest::from_line accepts each root operation with a named folder → tests/wire.rs::every_root_operation_keeps_a_named_folder_and_omits_a_default_folder
- A null or missing folder is omitted when sent → tests/wire.rs::every_root_operation_keeps_a_named_folder_and_omits_a_default_folder
- BuilderRequest::id returns the supplied ID for every root operation → tests/wire.rs::every_root_operation_keeps_a_named_folder_and_omits_a_default_folder
- Cleanup and maintenance accept surrounding whitespace and preserve zero and maximum IDs → tests/wire.rs::rootless_requests
- Invalid JSON fails to parse → tests/wire.rs::malformed_requests_fail_but_a_non_string_anchor_is_ignored
- Unknown operations fail to parse → tests/wire.rs::malformed_requests_fail_but_a_non_string_anchor_is_ignored
- Missing required fields fail to parse → tests/wire.rs::malformed_requests_fail_but_a_non_string_anchor_is_ignored
- A non-string anchor is ignored → tests/wire.rs::malformed_requests_fail_but_a_non_string_anchor_is_ignored
- BuilderToServer::to_line writes a progress push as one line with request and no reply ID → tests/wire.rs::a_progress_push_identifies_its_request_without_becoming_a_reply
- An unknown progress phase is rejected → tests/wire.rs::a_progress_push_identifies_its_request_without_becoming_a_reply
- Success replies with and without results preserve the ID and omit errors → tests/wire.rs::reply_lines
- Error replies preserve the message and error name with embedded newlines escaped → tests/wire.rs::reply_lines

The [index values](../index-data/CONDITIONS.md) own the result and progress wire formats.
