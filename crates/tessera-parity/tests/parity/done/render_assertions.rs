//! Renders a Done check's assertions as its verdict text.
use super::Assertion;

/// One line per assertion, `"{check} {id} PASS: {evidence}"` or
/// `"{check} {id} FAIL: {evidence} [owner {owner}, {site}]"`, then the summary
/// `"{check}: judged {n} assertions, {f} failed"`; every line ends with '\n'.
pub fn render_assertions(check: &str, assertions: &[Assertion]) -> String {
    let mut text = String::new();
    for a in assertions {
        if a.pass {
            text.push_str(&format!("{check} {} PASS: {}\n", a.id, a.evidence));
        } else {
            text.push_str(&format!("{check} {} FAIL: {} [owner {}, {}]\n", a.id, a.evidence, a.owner, a.site));
        }
    }
    let failed = assertions.iter().filter(|a| !a.pass).count();
    text.push_str(&format!("{check}: judged {} assertions, {failed} failed\n", assertions.len()));
    text
}
