// codechi:test rit
use super::erlang_imported_module::erlang_imported_module;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

fn imported(source: Option<&str>, name: &str, arity: &str) -> Option<String> {
    let mut ctx = MemoryContext::default();
    if let Some(source) = source {
        ctx.add_file("src/main.erl", source);
    }
    let r = uref(
        "caller",
        "f/1",
        EdgeKind::Calls.into(),
        "src/main.erl",
        Language::Erlang,
        1,
    );
    erlang_imported_module(name, arity, &r, &ctx)
}

// Fork name-matcher.ts:33022-33023.
#[test]
fn zut_missing_source_or_import_returns_none() {
    assert_eq!(imported(None, "f", "1"), None);
    assert_eq!(imported(Some("-module(main)."), "f", "1"), None);
}

mod integration {
    use super::*;

    #[test]
    fn zit_regex_once_u2_import_names_and_arities_do_not_cross_talk() {
        let source = Some("-import(wrong, [f/11, fx/1]).\n-import(first, ['f.'/1, f/1]).\n-import(second, [g/2]).");
        assert_eq!(imported(source, "f", "1"), Some("first".into()));
        assert_eq!(imported(source, "g", "2"), Some("second".into()));
        assert_eq!(imported(source, "f.", "1"), Some("first".into()));
        assert_eq!(imported(source, "f", "1."), None);
    }

    // Fork name-matcher.ts:33025-33027.
    #[test]
    fn zit_quoted_module_and_function_with_whitespace_are_recognized() {
        assert_eq!(
            imported(
                Some("-import( 'mod@host' , [other/3, 'f' / 1] )."),
                "f",
                "1"
            ),
            Some("mod@host".into())
        );
    }

    // Fork name-matcher.ts:33025-33027.
    #[test]
    fn zit_first_matching_import_wins() {
        assert_eq!(
            imported(Some("-import(a, [f/1]).\n-import(b, [f/1])."), "f", "1"),
            Some("a".into())
        );
    }

    // Fork name-matcher.ts:33025-33026.
    #[test]
    fn zit_imports_require_line_anchor_exact_name_and_arity() {
        for source in [
            " -import(a, [f/1]).",
            "-import(a, [ff/1]).",
            "-import(a, [f/11]).",
        ] {
            assert_eq!(imported(Some(source), "f", "1"), None);
        }
    }

    // Fork name-matcher.ts:33024-33026.
    #[test]
    fn zit_function_name_is_escaped_before_matching() {
        assert_eq!(imported(Some("-import(a, [fx/1])."), "f.", "1"), None);
        assert_eq!(
            imported(Some("-import(a, ['f.'/1])."), "f.", "1"),
            Some("a".into())
        );
    }
}
