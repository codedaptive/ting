// codechi:test rit
//! The fork's JS built-in and external-name gate (index.ts:3743-3771).

use super::is_js_built_in_or_external::is_js_built_in_or_external;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

fn gated_kind(name: &str, language: Language, kind: ReferenceKind, source: &str) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/main.js", source);
    let r = uref("caller", name, kind, "src/main.js", language, 2);
    is_js_built_in_or_external(&r, &ctx, &JsImportResolver::new())
}

fn gated(name: &str, language: Language) -> bool {
    gated_kind(name, language, EdgeKind::Calls.into(), "\ncall();\n")
}

#[test]
fn zut_console_math_and_json_calls_are_gated_in_the_js_family_and_arkts() {
    // index.ts:3764-3767.
    assert!(gated("console.log", Language::Javascript));
    assert!(gated("Math.max", Language::Typescript));
    assert!(gated("JSON.parse", Language::Tsx));
    assert!(gated("console.warn", Language::Arkts));
}

#[test]
fn zut_react_hooks_are_gated_and_a_user_hook_is_not() {
    // index.ts:138-141, :3768-3771.
    assert!(gated("useState", Language::Jsx));
    assert!(gated("useEffect", Language::Svelte));
    assert!(!gated("useMyHook", Language::Jsx));
}

#[test]
fn zut_arkts_resource_calls_are_gated_only_in_arkts() {
    // index.ts:3755-3761.
    assert!(gated("$r", Language::Arkts));
    assert!(gated("$rawfile", Language::Arkts));
    assert!(!gated("$r", Language::Typescript));
}

#[test]
fn zut_other_languages_are_never_gated() {
    assert!(!gated("console.log", Language::Python));
    assert!(!gated("useState", Language::Swift));
    assert!(!gated("Map", Language::Java));
}

#[test]
fn zut_names_that_are_no_built_in_are_kept() {
    assert!(!gated("log", Language::Javascript));
    assert!(!gated("myConsole.log", Language::Javascript));
    assert!(!gated("Map.get", Language::Javascript));
}

mod integration {
    use super::*;

    #[test]
    fn zit_an_unimported_runtime_global_is_gated_for_every_kind() {
        // index.ts:3748-3753: the bare name with no import mapping binding it.
        assert!(gated("Map", Language::Javascript));
        assert!(gated("Promise", Language::Vue));
        assert!(gated_kind("Error", Language::Javascript, EdgeKind::Extends.into(), "\nclass Mine extends Error {}\n"));
    }

    #[test]
    fn zit_a_runtime_global_the_file_imports_is_kept() {
        assert!(!gated_kind("Map", Language::Javascript, EdgeKind::Calls.into(), "import Map from './Map';\nnew Map();\n"));
        assert!(!gated_kind(
            "Error",
            Language::Typescript,
            EdgeKind::Extends.into(),
            "import { Error } from './errors';\nclass Mine extends Error {}\n",
        ));
    }
}
