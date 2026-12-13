//! Which rule 46 reason one reason's words are.
use regex::Regex;

/// Each kind of rule 46's closed list, in its order, with the shape of the words Tessera prints for it
/// (crates/tool-support/src/completeness/reason_details.rs:15-29): the kind's plain words with what it applies to, a
/// leading count for the kinds that count (not-indexed's detail gives a count, rule 46) and the names or the limit for
/// the kinds that name (cut-short's detail names the limit).
const SHAPES: [(&str, &str); 8] = [
    ("unresolved", r"^[1-9][0-9]* unresolved references? named \S.*$"),
    ("name-only", r"^[1-9][0-9]* edges? bound by name only$"),
    ("dynamic", r"^dynamic dispatch can reach \S.*$"),
    ("not-indexed", r"^[1-9][0-9]* files? not in the index$"),
    ("stale", r"^[1-9][0-9]* files? differs? on disk from the index: \S.*$"),
    ("cut-short", r"^cut short by \S.*$"),
    ("incomplete-index", r"^the index's last build or sync did not finish$"),
    ("not-run", r"^query not run: \S.*$"),
];

/// The kind (`unresolved`, `name-only`, ...) whose words `detail` is, with what it applies to; None when it is no
/// reason of the closed list, or a reason's words with nothing they apply to.
pub fn reason_kind_of(detail: &str) -> Option<&'static str> {
    SHAPES
        .iter()
        .find(|(_, shape)| Regex::new(shape).is_ok_and(|re| re.is_match(detail)))
        .map(|(kind, _)| *kind)
}
