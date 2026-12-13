//! `JSON_EVIDENCE_CAP`: evidence items of each kind per guessed entry in the JSON report.

use tool_orphans_report::EVIDENCE_KEPT;

/// The fork's `JSON_EVIDENCE_CAP`. For unresolved references and mentions this is what `find_orphans` keeps
/// (`EVIDENCE_KEPT`), so the cap changes nothing for them; `find_orphans` keeps every edge, so for edges this cap is
/// the only one. Twenty is enough for a tool to judge; the counts carry the rest.
pub const JSON_EVIDENCE_CAP: usize = EVIDENCE_KEPT;
