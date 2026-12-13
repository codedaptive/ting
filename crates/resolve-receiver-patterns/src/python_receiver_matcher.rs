//! `python_receiver_matcher`: reads a Python receiver's type off a line that declares it.

use resolve_base_cache::cached_regex::cached_regex;

/// The Django manager calls that hand back one instance of the model (`filter` and `all` hand back a QuerySet).
const MANAGER_CALLS: &str = "create|get|first|last|latest|earliest|get_by_natural_key";

/// The raw types a Python line declares `receiver` with, one per fork pattern that matches, in the fork's order
/// (`buildLocalReceiverTypePatterns`, name-matcher.ts:22783-22797): `receiver = Model.objects.create(…)` (:22787),
/// `receiver = Type(…)` (:22790), `receiver: "Type"` (:22796) and `receiver: Type` (:22797). The two assignments are
/// statements of their own: they start the line or follow a `;` (the fork's `(?:^|`, read as line start by
/// `anyReceiverPatterns`, :22740-22748). JavaScript's `\w` and `\b` are ASCII. `None` when the receiver cannot form a
/// pattern. Each capture is the written type (`Pkg.Logger`), not yet normalized.
pub fn python_receiver_matcher(receiver: &str) -> Option<impl Fn(&str) -> Vec<String>> {
    let r = regex::escape(receiver);
    let b = r"(?-u:\b)";
    // The fork's `=(?!=)` needs no look-ahead here: the `\s*[A-Z]` after the `=` already refuses `==`.
    let assigned = format!(r"(?:^|;)\s*{r}\s*=\s*");
    let manager = cached_regex(&format!(
        r"{assigned}([A-Z][A-Za-z0-9_]*)\.objects\.(?:{MANAGER_CALLS})\s*\("
    ))?;
    let constructed = cached_regex(&format!(r"{assigned}([A-Z][A-Za-z0-9_.]*)\s*\("))?;
    let quoted = cached_regex(&format!(r#"{b}{r}{b}\s*:\s*["']([A-Z][A-Za-z0-9_.]*)["']"#))?;
    let annotated = cached_regex(&format!(r"{b}{r}{b}\s*:\s*([A-Z][A-Za-z0-9_.]*)"))?;
    Some(move |line: &str| {
        let mut found = Vec::new();
        if let Some(c) = manager.captures(line) {
            found.push(c[1].to_string());
        }
        // The fork's look-ahead `(?![^\n]*,\s*$)`, which Rust's regex lacks: a call whose line ends with `,` is a
        // keyword argument inside another call's arguments (`prefix=IPNetwork(…),`), not a binding.
        if let Some(c) = constructed.captures_iter(line).find(|c| {
            c.get(0)
                .is_some_and(|m| !line[m.end()..].trim_end().ends_with(','))
        }) {
            found.push(c[1].to_string());
        }
        for pattern in [&quoted, &annotated] {
            if let Some(c) = pattern.captures(line) {
                found.push(c[1].to_string());
            }
        }
        found
    })
}
