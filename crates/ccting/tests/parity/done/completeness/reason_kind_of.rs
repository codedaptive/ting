//! Which rule 46 reason one reason's words are.
use regex::Regex;

const SHAPES: [(&str, &str); 8] = [
    ("unresolved", r"^[1-9][0-9]* unresolved references? named \S.*$"),
    ("name-only", r"^[1-9][0-9]* edges? bound by name only$"),
    ("dynamic", r"^dynamic dispatch can reach \S.*$"),
    ("not-indexed", r"^[1-9][0-9]* files? not in the index$"),
    ("stale", r"^[1-9][0-9]* files? differs? on disk from the index: \S.*$"),
    ("cut-short", r"^cut short by \S.*$"),
    ("incomplete-index", r"^the index's last build or sync did not finish( in [^,+: ](?:[^,:]|:[^, :])*:?((, [^,+: ](?:[^,:]|:[^, :])*:?){0,4}|(, [^,+: ](?:[^,:]|:[^, :])*:?){4}, \+[1-9][0-9]* more))?, and a sync is finishing it(: (1 reference waits|([2-9]|[1-9][0-9]{1,2}|[1-9][0-9]{0,2}(,[0-9]{3})+) references wait) for resolution)?$"),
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
