//! `REQUEST_PARSE_BUDGET_MS`: how long a parse that answers a request may run.

/// Three seconds, the fork's `REQUEST_PARSE_BUDGET_MS` (`src/extraction/parse-budget.ts`): far past any file that
/// parses at all. A request-time parse runs on the server's request path, so one that never finishes would hold
/// every request behind it; past this budget it is given up instead.
pub const REQUEST_PARSE_BUDGET_MS: u64 = 3000;
