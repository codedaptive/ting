//! `cfml_receiver_matcher`: reads a CFML receiver's type off a line that declares it.

use resolve_base_cache::cached_regex::cached_regex;

/// JavaScript's `[\w.]`: its `\w` is ASCII-only.
const TYPE_CHARS: &str = r"[A-Za-z0-9_.]";

/// `text` matched with ASCII case folding only, as a JavaScript `i` pattern without `u` folds (Rust's Unicode `(?i)`
/// would also let `ſ` match `s` and the Kelvin sign `k`).
fn ci(text: &str) -> String {
    format!("(?i-u:{text})")
}

/// The raw types a CFML line declares `receiver` with, one per fork CFML pattern that matches
/// (`buildLocalReceiverTypePatterns`, name-matcher.ts:22919-22945), in the fork's order: `receiver = new Type` (a
/// dotted component path allowed), `receiver = createObject("component", "a.b.Type")`, `receiver =
/// createObject("a.b.Type")`, a typed parameter `Type receiver` followed by `=`, `;`, `,` or `)` (PascalCase only:
/// CFML's built-in types are lowercase), a `cfargument` tag naming it with a `type` in either attribute order, and a
/// `property` or `cfproperty` naming it with a `type` or `inject` in either order. The tag and property patterns
/// ignore case, the receiver's included. `None` when the receiver cannot form a pattern. Each capture is the written
/// type (`model.UserService`), not yet normalized.
pub fn cfml_receiver_matcher(receiver: &str) -> Option<impl Fn(&str) -> Vec<String>> {
    let r = regex::escape(receiver);
    let b = r"(?-u:\b)";
    let q = r#"["']"#;
    let written = format!(r"{q}({TYPE_CHARS}+){q}");
    let named = format!(r"{b}{}\s*=\s*{q}{}{q}", ci("name"), ci(&r));
    let cfargument = format!(r"{b}{}[^>\n]*", ci("cfargument"));
    let arg_type = format!(r"{b}{}\s*=\s*{written}", ci("type"));
    let property = format!(r"{b}{}{b}[^;\n]*", ci("(?:cf)?property"));
    let prop_type = format!(r"{b}{}\s*=\s*{written}", ci("type|inject"));
    let create = format!(r"{b}{r}{b}\s*=\s*[Cc]reate[Oo]bject\s*\(\s*");
    let patterns = [
        format!(r"{b}{r}{b}\s*=\s*new\s+([A-Za-z_]{TYPE_CHARS}*)"),
        format!(r"{create}{q}component{q}\s*,\s*{written}"),
        format!(r"{create}{written}\s*\)"),
        format!(r"{b}([A-Z]{TYPE_CHARS}*)\s+{r}{b}\s*[=;,)]"),
        format!(r"{cfargument}{named}[^>\n]*{arg_type}"),
        format!(r"{cfargument}{arg_type}[^>\n]*{named}"),
        format!(r"{property}{named}[^;\n]*{prop_type}"),
        format!(r"{property}{prop_type}[^;\n]*{named}"),
    ]
    .iter()
    .map(|p| cached_regex(p))
    .collect::<Option<Vec<_>>>()?;
    Some(move |line: &str| {
        patterns
            .iter()
            .filter_map(|p| p.captures(line).map(|c| c[1].to_string()))
            .collect()
    })
}
