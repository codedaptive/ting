//! `php_property_type`: the type of the PHP property a `$this->prop` receiver names.

use resolve_receiver_patterns::normalize_inferred_type_name;
use crate::php_assigned_property_type::php_assigned_property_type;
use resolve_receiver_patterns::TYPED;
use resolve_receiver_patterns::scannable;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// The normalized type of property `property` of the class around `r` (fork `inferLocalReceiverType` for a
/// `$this->prop` receiver, name-matcher.ts:23503-23521, :23713-23727). The property patterns
/// (`buildPhpPropertyTypePatterns`, :24281-24288) are a modifier-prefixed typed declaration (a typed property
/// `private ?Foo $prop;` or a promoted constructor parameter `private readonly Foo $prop`) and the assignment
/// `$this->prop = new Foo(...)`: a plain `$prop` local or parameter never aliases the property. The scan runs from the
/// call's line back to line one, then on to the end of the file, each line's patterns in order, the first capture
/// that normalizes winning. With none, the type of the variable assigned to it (`php_assigned_property_type`,
/// :24290-24349).
pub fn php_property_type(property: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<String> {
    let p = regex::escape(property);
    let b = r"(?-u:\b)";
    let patterns = [
        format!(r"{b}(?:(?:private|protected|public|readonly|static|final)(?:\(set\))?\s+)+\??{TYPED}\s+&?\${p}{b}"),
        format!(r"\$this->{p}{b}\s*=\s*new\s+{TYPED}"),
    ]
    .iter()
    .map(|s| cached_regex(s))
    .collect::<Option<Vec<_>>>()?;
    let lines = file_lines(ctx, &r.file_path)?;
    let call = usize::try_from(r.line.max(1)).ok()?.saturating_sub(1).min(lines.len().checked_sub(1)?);
    let declared = |line: &String| {
        if !scannable(line) {
            return None;
        }
        patterns
            .iter()
            .filter_map(|re| re.captures(line))
            .find_map(|c| normalize_inferred_type_name(&c[1]))
    };
    lines[..=call]
        .iter()
        .rev()
        .find_map(declared)
        .or_else(|| lines[call + 1..].iter().find_map(declared))
        .or_else(|| php_assigned_property_type(&p, &lines, call))
}
