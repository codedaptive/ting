//! `jvm_request_calls`: the request calls of a Spring test in Java or Kotlin (fork 4fdda779,
//! tier-synthesizer.ts:922-929, 1160-1176).

use std::sync::OnceLock;

use regex::{Captures, Regex};

use crate::arguments_at::arguments_at;
use crate::captures_not_after::captures_not_after;
use crate::request_call::RequestCall;
use crate::test_request_path::TEST_VERBS;

/// The request calls in comment-stripped Java or Kotlin `safe`, in the fork's pass order: MockMvc's builders
/// (`get(…)`, `multipart(…)` as POST, `request(HttpMethod.X, …)`, only where the file names
/// `MockMvcRequestBuilders`), Kotlin's `mockMvc.get(…)`, WebTestClient's `.get().uri(…)`, RestAssured, then
/// RestTemplate's `getForEntity(…)` family and `exchange(…, HttpMethod.X, …)` (4fdda779 :1160-1176).
pub(crate) fn jvm_request_calls(safe: &str) -> Vec<RequestCall> {
    let re = patterns();
    let call = |caps: &Captures, method: &str, callee: String| RequestCall {
        index: caps.get_match().start(),
        arg_at: caps.get_match().end(),
        method: method.to_string(),
        callee,
    };
    let mut out = Vec::new();
    if re.builders.is_match(safe) {
        for caps in captures_not_after(&re.builder, safe, b"$.") {
            let verb = &caps[1];
            out.push(call(
                &caps,
                if verb == "multipart" { "post" } else { verb },
                verb.to_string(),
            ));
        }
        for caps in captures_not_after(&re.request, safe, b"$.") {
            out.push(call(&caps, &caps[1], "request".to_string()));
        }
    }
    for caps in re.kotlin.captures_iter(safe) {
        out.push(call(&caps, &caps[1], format!("mockMvc.{}", &caps[1])));
    }
    for caps in re.web_test_client.captures_iter(safe) {
        out.push(call(&caps, &caps[1], format!("{}().uri", &caps[1])));
    }
    for caps in re.rest_assured.captures_iter(safe) {
        out.push(call(&caps, &caps[1], caps[1].to_string()));
    }
    for caps in re.rest_template.captures_iter(safe) {
        let name = &caps[1];
        if let Some(method) = rest_template_method(safe, name, caps.get_match().end()) {
            out.push(call(&caps, method, format!("restTemplate.{name}")));
        }
    }
    out
}

/// The method a RestTemplate call names: by its prefix, or `exchange`'s second argument `HttpMethod.X`
/// (4fdda779 :1168-1174). `arg_at` is just past the call's `(`.
fn rest_template_method<'s>(safe: &'s str, name: &str, arg_at: usize) -> Option<&'s str> {
    match name {
        "exchange" => {
            let args = arguments_at(safe, arg_at - 1)?;
            patterns()
                .http_method
                .captures(args.get(1)?)?
                .get(1)
                .map(|m| m.as_str())
        }
        _ if name.starts_with("get") => Some("GET"),
        _ if name.starts_with("post") => Some("POST"),
        "put" => Some("PUT"),
        "delete" => Some("DELETE"),
        _ if name.starts_with("patch") => Some("PATCH"),
        _ => None,
    }
}

struct Patterns {
    builders: Regex,
    builder: Regex,
    request: Regex,
    kotlin: Regex,
    web_test_client: Regex,
    rest_template: Regex,
    rest_assured: Regex,
    http_method: Regex,
}

/// The fork's JVM patterns (4fdda779 :922-929, and the `exchange` method's :1173) with JavaScript's ASCII `\w` and
/// `\b`; the look-behinds of MOCKMVC_BUILDER and MOCKMVC_REQUEST (applied at :1161-1162) are checked by
/// `captures_not_after`.
fn patterns() -> &'static Patterns {
    static PATTERNS: OnceLock<Patterns> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        let re = |pattern: String| Regex::new(&pattern).expect("literal regex");
        let rest_calls = "getForEntity|getForObject|postForEntity|postForObject|postForLocation|put|delete|patchForObject|exchange";
        Patterns {
            builders: re(r"(?-u:\b)MockMvcRequestBuilders(?-u:\b)".to_string()),
            builder: re(format!(r"(?:MockMvcRequestBuilders\s*\.\s*)?({TEST_VERBS}|multipart)\s*\(")),
            request: re(r"(?:MockMvcRequestBuilders\s*\.\s*)?request\s*\(\s*HttpMethod\s*\.\s*([A-Z]+)\s*,".to_string()),
            kotlin: re(format!(r"(?-u:\b)[0-9A-Za-z_]*[mM]ockMvc\s*\.\s*({TEST_VERBS})\s*\(")),
            web_test_client: re(format!(r"\.\s*({TEST_VERBS})\s*\(\s*\)\s*\.\s*uri\s*\(")),
            rest_template: re(format!(r"(?-u:\b)[0-9A-Za-z_]*[Rr]estTemplate\s*\.\s*({rest_calls})\s*\(")),
            rest_assured: re(format!(r"(?:\.\s*when\s*\(\s*\)\s*|(?-u:\b)RestAssured\s*)\.\s*({TEST_VERBS})\s*\(")),
            http_method: re(r"HttpMethod\s*\.\s*([A-Z]+)".to_string()),
        }
    })
}
