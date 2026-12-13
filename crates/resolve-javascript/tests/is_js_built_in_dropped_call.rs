//! JS-family library calls the fork's driver drops before matching.

use ::resolve_base_model::test_support::uref;
use ::shared_model::{EdgeKind, Language};
use resolve_javascript::is_js_built_in_dropped_call;

fn dropped(name: &str, language: Language) -> bool {
    is_js_built_in_dropped_call(&uref("c", name, EdgeKind::Calls.into(), "a.js", language, 1))
}

#[test]
fn console_math_and_json_calls_are_dropped_in_the_js_family() {
    // index.ts:3764-3767.
    assert!(dropped("console.log", Language::Javascript));
    assert!(dropped("Math.floor", Language::Typescript));
    assert!(dropped("JSON.parse", Language::Tsx));
    assert!(dropped("console.error", Language::Vue));
    assert!(dropped("Math.max", Language::Arkts));
}

#[test]
fn other_names_and_other_languages_are_kept() {
    assert!(!dropped("logger.log", Language::Javascript));
    assert!(!dropped("console", Language::Javascript));
    assert!(!dropped("myconsole.log", Language::Javascript));
    assert!(!dropped("console.log", Language::Python));
    assert!(!dropped("Math.floor", Language::Swift));
}
