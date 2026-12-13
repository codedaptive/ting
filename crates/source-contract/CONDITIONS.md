# Generic checks

Both implementations run these functions. The individual trait conditions live in source-api.

- read_files supplies empty, binary, limit and oversize inputs to reads → tests/contract.rs::reads
- reads checks metadata, raw bytes, both size boundaries and distinct errors → tests/contract.rs::reads
- discovery checks the plain and instrumented scans against the same tree → tests/contract.rs::discovery
- languages checks the marked and unmarked trees and fallback detection → tests/contract.rs::languages
- settings checks valid, missing, malformed and non-object projects independently → tests/contract.rs::settings
- scope compares scan membership and every rejection category → tests/contract.rs::scope
- ignores checks exclusion precedence and embedded boundaries → tests/contract.rs::ignores
- repositories checks visibility before and after opting in → tests/contract.rs::repositories
- edit_settings checks persistence, preservation, duplicate counts and failed writes → tests/contract.rs::edit_settings
- suggestion_limit checks the upper bound and uniqueness → tests/contract.rs::suggestion_limit
- edit_settings checks exact string preservation and a trailing newline → tests/contract.rs::edit_settings
