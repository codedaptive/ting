# Conditions

- `parse_check` — clean native files parse with their indexing grammar: tests/contracts/parse_check.rs::parse_check_clean_and_unsupported_sources
- `parse_check` — preprocessing runs before checking syntax: tests/contracts/parse_check.rs::parse_check_clean_and_unsupported_sources
- `parse_check` — extension overrides select the requested grammar: tests/contracts/parse_check.rs::parse_check_clean_and_unsupported_sources
- `parse_check` — embedded or multi-tree sources return SeveralTrees: tests/contracts/parse_check.rs::parse_check_clean_and_unsupported_sources
- `parse_check` — nonparsed sources return NotParsed: tests/contracts/parse_check.rs::parse_check_clean_and_unsupported_sources
- `parse_check` — syntax errors report the first line and zero-based column: tests/contracts/parse_check.rs::parse_check_broken_sources
- `parse_check` — broken JSX and TypeScript sources report at least one error: tests/contracts/parse_check.rs::parse_check_broken_sources
- `parse_check` — missing tokens name the expected token: tests/contracts/parse_check.rs::parse_check_missing_and_document_order
- `parse_check` — columns count UTF-16 code units after non-ASCII text: tests/contracts/parse_check.rs::parse_check_missing_and_document_order
- `parse_check` — nested errors keep document order: tests/contracts/parse_check.rs::parse_check_missing_and_document_order
- `parse_check` — separate errors keep document order: tests/contracts/parse_check.rs::parse_check_missing_and_document_order
