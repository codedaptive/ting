// codechi:test rit
use super::is_python_name_imported_from_outside;
use std::collections::HashMap;

fn imports() -> HashMap<String, String> {
    HashMap::from([("rel".into(), ".remote".into()), ("own".into(), "pkg.local".into()), ("ext".into(), "external.lib".into())])
}

fn never(_: &str) -> bool {
    unreachable!("only an absolute module is asked about")
}

/// Fork name-matcher.ts:4912-4914: a name no `from` import binds, or one from a relative module, is not outside, and
/// no module is asked about.
#[test]
fn zut_python_outside_import_unimported_and_relative() {
    assert!(!is_python_name_imported_from_outside("red", &imports(), never));
    assert!(!is_python_name_imported_from_outside("rel", &imports(), never));
}

/// Fork name-matcher.ts:4914: an absolute module is outside exactly when it is not a project module, asked by name.
#[test]
fn zut_python_outside_import_absolute_asks_project_module() {
    assert!(!is_python_name_imported_from_outside("own", &imports(), |m| m == "pkg.local"));
    assert!(is_python_name_imported_from_outside("ext", &imports(), |m| m == "pkg.local"));
}

mod integration {
    use super::*;
    use super::super::{is_python_project_module, python_memo_from_imports};
    use crate::name_match::ExactNameMemo;
    use ::resolve_base::context::MemoryContext;
    use ::resolve_base::import_path::build_python_module_index;
    use ::resolve_base::test_support::uref;
    use ::shared::{EdgeKind, Language};

    /// Fork name-matcher.ts:4911-4941: relative and project modules are not outside; a missing project module is.
    #[test]
    fn zit_python_outside_import_relative_project_and_external() {
        for (text, expected) in [
            ("from .remote import red\nred()", false),
            ("from pkg.local import red\nred()", false),
            ("from external.lib import red\nred()", true),
            ("red()", false),
        ] {
            let mut ctx = MemoryContext::default();
            ctx.add_file("a.py", text);
            ctx.add_file("pkg/local.py", "def red(): pass");
            let r = uref("f", "red", EdgeKind::Calls.into(), "a.py", Language::Python, 2);
            let memo = ExactNameMemo::default();
            let imports = python_memo_from_imports(&r.file_path, &ctx, &memo);
            let outside = is_python_name_imported_from_outside(&r.reference_name, &imports, |module| {
                is_python_project_module(module, &r.file_path, &memo, || build_python_module_index(&ctx))
            });
            assert_eq!(outside, expected, "{text}");
        }
    }
}
