//! `php_request_calls`: the request calls of a Laravel or Pest test (fork 4fdda779, tier-synthesizer.ts:930-939,
//! 1145-1157).

use std::collections::HashMap;
use std::sync::OnceLock;

use regex::Regex;

use crate::captures_not_after::captures_not_after;
use crate::is_request_helper::is_request_helper;
use crate::this_rooted_calls::this_rooted_calls;
use crate::request_call::RequestCall;
use crate::test_request_path::TEST_VERBS;
use ::resolve_base_model::context::ResolutionContext;

/// The request calls in comment-stripped PHP `safe`, in the fork's pass order: `$this->getJson(…)`-style requests,
/// `$this->json('GET', …)` and `->call(…)`, the project's own verb-named helpers (`$this->getAs(…)`, checked with
/// `is_request_helper` through `helpers`), then Pest's bare `get(…)` where the file names `Pest\Laravel`. Each
/// `$this` call must end a chain of calls rooted at `$this` (4fdda779 :1145-1157).
pub(crate) fn php_request_calls(
    ctx: &dyn ResolutionContext,
    safe: &str,
    helpers: &mut HashMap<String, bool>,
) -> Vec<RequestCall> {
    let re = patterns();
    let call = |m: regex::Match, method: &str, callee: String| RequestCall {
        index: m.start(),
        arg_at: m.end(),
        method: method.to_string(),
        callee,
    };
    let mut out = Vec::new();
    for caps in re.request.captures_iter(safe) {
        let whole = caps.get_match();
        let json = caps.get(2).map_or("", |m| m.as_str());
        if this_rooted_calls(safe, whole.start()) {
            out.push(call(whole, &caps[1], format!("$this->{}{json}", &caps[1])));
        }
    }
    for caps in re.json_call.captures_iter(safe) {
        let whole = caps.get_match();
        let method = caps.get(1).or(caps.get(2)).map_or("", |m| m.as_str());
        if this_rooted_calls(safe, whole.start()) {
            out.push(call(whole, method, "$this->json".to_string()));
        }
    }
    for caps in re.helper.captures_iter(safe) {
        let whole = caps.get_match();
        let name = &caps[1];
        // getJson / postJson are read by the first pass.
        let builtin_json = name
            .strip_suffix("Json")
            .is_some_and(|verb| TEST_VERBS.split('|').any(|v| v == verb));
        if !builtin_json
            && this_rooted_calls(safe, whole.start())
            && is_request_helper(ctx, name, helpers, 0)
        {
            out.push(call(whole, &caps[2], format!("$this->{name}")));
        }
    }
    if safe.contains("Pest\\Laravel") {
        for caps in captures_not_after(&re.pest, safe, b"$>:\\") {
            let json = caps.get(2).map_or("", |m| m.as_str());
            out.push(call(
                caps.get_match(),
                &caps[1],
                format!("{}{json}", &caps[1]),
            ));
        }
    }
    out
}

struct Patterns {
    request: Regex,
    json_call: Regex,
    helper: Regex,
    pest: Regex,
}

/// The fork's PHP patterns, `\w` as JavaScript's ASCII class; the quote back-reference of LARAVEL_JSON_CALL is
/// spelled as two alternatives, the method in group 1 or 2 (4fdda779 :930-939).
fn patterns() -> &'static Patterns {
    static PATTERNS: OnceLock<Patterns> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        let re = |pattern: String| Regex::new(&pattern).expect("literal regex");
        Patterns {
            request: re(format!(r"->\s*({TEST_VERBS})(Json)?\s*\(")),
            json_call: re(
                r#"->\s*(?:json|call)\s*\(\s*(?:'([A-Za-z]+)'|"([A-Za-z]+)")\s*,"#.to_string(),
            ),
            helper: re(format!(r"->\s*(({TEST_VERBS})[A-Z][0-9A-Za-z_]*)\s*\(")),
            pest: re(format!(r"({TEST_VERBS})(Json)?\s*\(")),
        }
    })
}
