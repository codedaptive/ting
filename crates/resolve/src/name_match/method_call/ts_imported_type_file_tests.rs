// codechi:test rit
use super::ts_imported_type_file::ts_imported_type_file;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

fn fixture(source: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/use.ts", source);
    ctx.add_file("src/logger.ts", "export class Logger {}\n");
    let mut logger = node("logger", NodeKind::Class, "Logger", "Logger", "src/logger.ts", Language::Typescript, 1);
    logger.is_exported = Some(true);
    ctx.add_node(logger);
    ctx
}

// Fork name-matcher.ts:21301-21318: an absent binding or invalid head provides no pin.
#[test]
fn zut_import_pin_imported_type_file_requires_a_binding() {
    let ctx = fixture("import { Logger } from './logger';\n");
    let r = uref("caller", "x.info", EdgeKind::Calls.into(), "src/use.ts", Language::Typescript, 2);
    assert_eq!(ts_imported_type_file("Other", &r, &ctx, &JsImportResolver::new()), None);
    assert_eq!(ts_imported_type_file("[]Logger", &r, &ctx, &JsImportResolver::new()), None);
}

mod integration {
    use super::*;

    // Fork name-matcher.ts:21300-21318: the leading imported identifier resolves to its declaring file.
    #[test]
    fn zit_import_pin_imported_type_file_strips_trailing_type_syntax() {
        let ctx = fixture("import { Logger } from './logger';\n");
        let r = uref("caller", "x.info", EdgeKind::Calls.into(), "src/use.ts", Language::Typescript, 2);
        assert_eq!(ts_imported_type_file("  Logger<string>", &r, &ctx, &JsImportResolver::new()), Some("src/logger.ts".into()));
    }

    // Fork name-matcher.ts:21301-21314: a namespace member is resolved with its complete dotted name.
    #[test]
    fn zit_import_pin_imported_type_file_resolves_namespace_member() {
        let ctx = fixture("import * as m from './logger';\n");
        let r = uref("caller", "x.info", EdgeKind::Calls.into(), "src/use.ts", Language::Typescript, 2);
        assert_eq!(ts_imported_type_file("m.Logger", &r, &ctx, &JsImportResolver::new()), Some("src/logger.ts".into()));
    }

    // Fork name-matcher.ts:21315-21318: an import resolving to a file node is not a type pin.
    #[test]
    fn zit_import_pin_imported_type_file_rejects_file_node() {
        let mut ctx = fixture("import * as m from './logger';\n");
        let mut module = node("module", NodeKind::File, "m", "m", "src/logger.ts", Language::Typescript, 1);
        module.is_exported = Some(true);
        ctx.add_node(module);
        let r = uref("caller", "m", EdgeKind::References.into(), "src/use.ts", Language::Typescript, 2);
        let imported = ::resolve_base::import_resolver::JsImportResolver::new().resolve_via_import(&r, &ctx);
        assert_eq!(imported.map(|m| m.target_node_id), Some("module".into()));
        assert_eq!(ts_imported_type_file("m", &r, &ctx, &JsImportResolver::new()), None);
    }

    // Fork name-matcher.ts:21315-21318: the caller's own file cannot be a pin.
    #[test]
    fn zit_import_pin_imported_type_file_rejects_caller_file() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/use.ts", "import { Logger } from './use';\nexport class Logger {}\n");
        let mut logger = node("logger", NodeKind::Class, "Logger", "Logger", "src/use.ts", Language::Typescript, 2);
        logger.is_exported = Some(true);
        ctx.add_node(logger);
        let r = uref("caller", "x.info", EdgeKind::Calls.into(), "src/use.ts", Language::Typescript, 3);
        assert_eq!(ts_imported_type_file("Logger", &r, &ctx, &JsImportResolver::new()), None);
    }
}
