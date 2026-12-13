//! `ruby_receiver_matcher`: reads a Ruby receiver's type off a line that declares it.

use resolve_base_cache::cached_regex::cached_regex;

/// The raw types a Ruby line declares `receiver` with, one per fork pattern that matches
/// (`buildLocalReceiverTypePatterns`, name-matcher.ts:22868-22871): `receiver = Type.new` (`lg = Logger.new`,
/// `test_server = SSLTestServer.new(…)`), the type a constant path (`Net::HTTP`). JavaScript's `\w` and `\b` are
/// ASCII. `None` when the receiver cannot form a pattern. Each capture is the written type, not yet normalized.
pub fn ruby_receiver_matcher(receiver: &str) -> Option<impl Fn(&str) -> Vec<String>> {
    let r = regex::escape(receiver);
    let b = r"(?-u:\b)";
    let constructed = cached_regex(&format!(r"{b}{r}{b}\s*=\s*([A-Z][A-Za-z0-9_:]*)\.new{b}"))?;
    Some(move |line: &str| constructed.captures(line).map(|c| c[1].to_string()).into_iter().collect())
}
