# Server wire replies

Shared tool results and CLI messages have their wire tests in [tool-protocol](../tool-protocol/CONDITIONS.md).

- error_reply preserves null, numeric and string IDs and the message without data → tests/contracts/request.rs::errors
- error_reply and error_reply_named encode all five JSON-RPC error numbers → tests/contracts/request.rs::errors
- error_reply_named includes the supplied errorName in data → tests/contracts/request.rs::errors
- result_reply preserves null, array and object results and the request ID → tests/contracts/request.rs::replies
- server_info identifies ccting and the package version → tests/contracts/request.rs::identity
- building_note names the root and suggests retrying and using built-in tools → tests/contracts/result.rs::pending
- unbuilt_directory_note treats absent and empty reasons as build failures until restart → tests/contracts/result.rs::failed_or_refused
- A nonempty reason explains the refusal with both paths and setup advice → tests/contracts/result.rs::failed_or_refused
- unseeded_worktree_note names the requested path and worktree with retry and setup advice → tests/contracts/result.rs::unseeded
