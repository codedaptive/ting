// codechi:test rit
use super::ts_outside_type_declaration::ts_outside_type_declaration;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

fn fixture(source: &str, declared: bool) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/use.ts", source);
    if declared {
        ctx.add_disk_file("package.json", r#"{"dependencies":{"pino":"1.0.0"}}"#);
    }
    ctx
}

mod integration {
    use super::*;

    #[test]
    fn zit_regex_once_u2_scoped_packages_quotes_and_cache_keys() {
        let mut ctx = fixture("import { X } from '@scope/socket.io-client';\nimport { Y } from 'pino';", false);
        ctx.add_disk_file("package.json", r#"{"dependencies":{"@scope/socket.io-client":"1","pino":"1"}}"#);
        ctx.add_file("src/x.d.ts", "declare module '@scope/socketXio-client' {} declare module \"node:@scope/socket.io-client\" {}");
        ctx.add_file("src/y.d.ts", "declare module 'pino' {}");
        ctx.add_node(node("x", NodeKind::Class, "X", "X", "src/x.d.ts", Language::Typescript, 1));
        ctx.add_node(node("y", NodeKind::Class, "Y", "Y", "src/y.d.ts", Language::Typescript, 1));
        let r = uref("caller", "x", EdgeKind::Calls.into(), "src/use.ts", Language::Typescript, 2);
        assert_eq!(ts_outside_type_declaration("X", "X", &r, &ctx, &JsImportResolver::new()), Some(Some("src/x.d.ts".into())));
        assert_eq!(ts_outside_type_declaration("Y", "Y", &r, &ctx, &JsImportResolver::new()), Some(Some("src/y.d.ts".into())));
    }

    // Fork name-matcher.ts:30952-30978: an external binding without an ambient type is an authoritative no-target.
    #[test]
    fn zit_import_pin_outside_without_declaration_is_some_none() {
        let ctx = fixture("import { Logger } from 'pino';", true);
        let r = uref("caller", "x.info", EdgeKind::Calls.into(), "src/use.ts", Language::Typescript, 2);
        assert_eq!(ts_outside_type_declaration("Logger", "Logger", &r, &ctx, &JsImportResolver::new()), Some(None));
    }

    // Fork name-matcher.ts:30953-30956: an undeclared package or absent binding is not an outside classification.
    #[test]
    fn zit_import_pin_outside_requires_external_binding() {
        let ctx = fixture("import { Logger } from 'pino';", false);
        let r = uref("caller", "x.info", EdgeKind::Calls.into(), "src/use.ts", Language::Typescript, 2);
        assert_eq!(ts_outside_type_declaration("Logger", "Logger", &r, &ctx, &JsImportResolver::new()), None);
        assert_eq!(ts_outside_type_declaration("Other", "Logger", &r, &ctx, &JsImportResolver::new()), None);
    }

    // Fork name-matcher.ts:30965-30974: node: and either quote style name the same ambient module.
    #[test]
    fn zit_import_pin_outside_finds_matching_ambient_module() {
        let mut ctx = fixture("import * as pino from 'pino';", true);
        ctx.add_file("src/other.ts", "declare module 'different' { export class Logger {} }");
        ctx.add_node(node("other", NodeKind::Class, "Logger", "Logger", "src/other.ts", Language::Typescript, 1));
        ctx.add_file("src/pino.d.ts", "declare module \"node:pino\" { export class Logger {} }");
        ctx.add_node(node("ambient", NodeKind::Class, "Logger", "Logger", "src/pino.d.ts", Language::Typescript, 1));
        let r = uref("caller", "x.info", EdgeKind::Calls.into(), "src/use.ts", Language::Typescript, 2);
        assert_eq!(ts_outside_type_declaration("pino.Logger", "Logger", &r, &ctx, &JsImportResolver::new()), Some(Some("src/pino.d.ts".into())));
    }

    // Fork name-matcher.ts:30965-30970: metacharacters in the package name match literally.
    #[test]
    fn zit_import_pin_outside_package_name_is_regex_escaped() {
        let mut ctx = fixture("import { X } from 'socket.io';", false);
        ctx.add_disk_file("package.json", r#"{"dependencies":{"socket.io":"1.0.0"}}"#);
        ctx.add_file("src/ambient.d.ts", "declare module 'socketXio' { export class X {} }");
        ctx.add_node(node("x", NodeKind::Class, "X", "X", "src/ambient.d.ts", Language::Typescript, 1));
        let r = uref("caller", "x.info", EdgeKind::Calls.into(), "src/use.ts", Language::Typescript, 2);
        assert_eq!(ts_outside_type_declaration("X", "X", &r, &ctx, &JsImportResolver::new()), Some(None));
    }

    // Fork name-matcher.ts:30968-30970: a declaration in another language family cannot supply the pin.
    #[test]
    fn zit_import_pin_outside_ignores_foreign_language() {
        let mut ctx = fixture("import { Logger } from 'pino';", true);
        ctx.add_file("src/logger.py", "declare module 'pino'");
        ctx.add_node(node("foreign", NodeKind::Class, "Logger", "Logger", "src/logger.py", Language::Python, 1));
        let r = uref("caller", "x.info", EdgeKind::Calls.into(), "src/use.ts", Language::Typescript, 2);
        assert_eq!(ts_outside_type_declaration("Logger", "Logger", &r, &ctx, &JsImportResolver::new()), Some(None));
    }
}
