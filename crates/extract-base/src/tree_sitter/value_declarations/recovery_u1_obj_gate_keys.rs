// codechi:test zit
//! Recovery U1, ownership gate and member keys: which files own their object literals' functions, which static key
//! kinds name an owned member, and how a quoted key's text is stripped (ownsObjectLiterals, ownedMemberFunction,
//! objectKeyName), asserted through the entry point with each language's own grammar.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, refs_from};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

fn owner(grammar_id: &'static str, language: Language) -> Native {
    let mut native = Native::new(grammar_id, language);
    native.functions = &["function_declaration"];
    native.methods = &["method_definition"];
    native.variables = &["lexical_declaration"];
    native
}

// tree-sitter.ts:3348-3349 with isMinifiedContent (generated-detection.ts:270-271): content is judged minified only
// for a `.js`/`.mjs`/`.cjs` path, so webpack runtime text in a TypeScript file leaves its objects owned.
#[test]
fn guard_recovery_u1_ts_webpack_runtime_text_does_not_gate_a_typescript_file() {
    let padding = "x".repeat(4200);
    let source = format!(
        "function __webpack_require__(m: number) {{ return m; }}\n// {padding}\nconst api = {{ load() {{ return fetch2(); }} }};"
    );
    let result = extract_checked("src/vendor/bundle.ts", &source, &owner("typescript", Language::Typescript));
    assert_eq!(refs_from(&result, "load", EdgeKind::Calls), ["fetch2"]);
}

// tree-sitter.ts:3348 with GENERATED_PATTERNS `.generated.[jt]sx?` (generated-detection.ts:60): a generated TSX path
// owns no members, and the literal's calls stay with the declared symbol.
#[test]
fn guard_recovery_u1_tsx_generated_path_keeps_object_members_unextracted() {
    let result = extract_checked(
        "src/api.generated.tsx",
        "const api = { load() { return fetch2(); } };",
        &owner("tsx", Language::Tsx),
    );
    assert!(kinds_named(&result, "load").is_empty());
    assert_eq!(refs_from(&result, "api", EdgeKind::Calls), ["fetch2"]);
}

// tree-sitter.ts:3349 with isMinifiedContent (generated-detection.ts:270-289): long dense lines holding half the text
// make a `.js` file minified, so its objects own no members.
#[test]
fn guard_recovery_u1_js_dense_long_line_content_keeps_object_members_unextracted() {
    let source = format!(
        "const api = {{ load() {{ return fetch2(); }} }};\nvar blob = [{}0];",
        "0,".repeat(2100)
    );
    let result = extract_checked("src/vendor/app.js", &source, &owner("javascript", Language::Javascript));
    assert!(kinds_named(&result, "load").is_empty());
    assert_eq!(refs_from(&result, "api", EdgeKind::Calls), ["fetch2"]);
}

// tree-sitter.ts:3349 with isMinifiedContent (generated-detection.ts:276-289): one long string literal is under 3%
// punctuation, so the file is not minified and its objects own their members.
#[test]
fn guard_recovery_u1_js_long_string_literal_line_is_not_minified_content() {
    let source = format!(
        "const api = {{ load() {{ return fetch2(); }} }};\nvar blob = \"{}\";",
        "x".repeat(4200)
    );
    let result = extract_checked("src/vendor/app.js", &source, &owner("javascript", Language::Javascript));
    assert_eq!(refs_from(&result, "load", EdgeKind::Calls), ["fetch2"]);
}

// tree-sitter.ts:3359-3361 with STATIC_OBJECT_KEY_TYPES (tree-sitter.ts:488): a numeric method key is static, so the
// method is an owned function named by it.
#[test]
fn guard_recovery_u1_js_numeric_method_key_names_the_owned_function() {
    let result = extract_checked(
        "src/test.js",
        "const o = { 7() { return work(); } };",
        &owner("javascript", Language::Javascript),
    );
    assert_eq!(kinds_named(&result, "7"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "7", EdgeKind::Calls), ["work"]);
}

// tree-sitter.ts:3363-3366, 3399-3401: a computed pair key is not static, so its function is no member and its call
// runs under the declared owner, beside a static member that is owned.
#[test]
fn guard_recovery_u1_js_computed_pair_key_function_runs_under_the_owner() {
    let result = extract_checked(
        "src/test.js",
        "const api = { [k]: () => go(), load() { return fetch2(); } };",
        &owner("javascript", Language::Javascript),
    );
    assert!(kinds_named(&result, "[k]").is_empty());
    assert!(kinds_named(&result, "k").is_empty());
    assert_eq!(refs_from(&result, "api", EdgeKind::Calls), ["go"]);
    assert_eq!(refs_from(&result, "load", EdgeKind::Calls), ["fetch2"]);
}

// tree-sitter.ts:3558-3560: one quote is stripped from each end, so the quotes inside a double-quoted key stay.
#[test]
fn guard_recovery_u1_js_object_key_strips_only_the_outer_quote_at_each_end() {
    let result = extract_checked(
        "src/test.js",
        "const o = { \"'x'\": () => work() };",
        &owner("javascript", Language::Javascript),
    );
    assert_eq!(kinds_named(&result, "'x'"), [NodeKind::Function]);
    assert!(kinds_named(&result, "x").is_empty());
}
