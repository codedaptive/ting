// codechi:test rit
use super::js_written_receiver_type::js_written_receiver_type;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

fn written(source: &str, receiver: &str, type_name: &str) -> Option<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/use.ts", source);
    let r = uref("caller", "x.info", EdgeKind::Calls.into(), "src/use.ts", Language::Typescript, 3);
    js_written_receiver_type(receiver, type_name, &r, &ctx)
}

mod integration {
    use super::*;

    // Fork name-matcher.ts:24800-24807: the raw constructor spelling retains its namespace.
    #[test]
    fn zit_import_pin_written_receiver_retains_namespace() {
        assert_eq!(written("import * as pino from 'pino';\nconst x = new pino.Logger();\nx.info();", "x", "Logger"), Some("pino.Logger".into()));
    }

    // Fork name-matcher.ts:24800-24807: the raw annotation is available to import lookup.
    #[test]
    fn zit_import_pin_written_receiver_keeps_annotation() {
        assert_eq!(written("import { Logger } from 'pino';\nlet x: Logger;\nx.info();", "x", "Logger"), Some("Logger".into()));
    }

    // Fork name-matcher.ts:24800-24807: the raw spelling belongs to the inferred declaration, not an unrelated requested type.
    #[test]
    fn zit_import_pin_written_receiver_rejects_mismatched_type() {
        assert_eq!(written("import * as pino from 'pino';\nconst x = new pino.Logger();\nx.info();", "x", "Other"), None);
    }

    // Fork name-matcher.ts:24800-24807: only the evidence's inferred type may supply a written name.
    #[test]
    fn zit_import_pin_written_receiver_rejects_later_matching_capture() {
        assert_eq!(written("// declarations on one line\n{ const x = new Other(); } { let x: Logger; }\nx.info();", "x", "Logger"), None);
    }

    // Fork name-matcher.ts:24800-24807: no declaration evidence means no written receiver type.
    #[test]
    fn zit_import_pin_written_receiver_requires_declaration() {
        assert_eq!(written("import { Logger } from 'pino';\nconst y = new Logger();\nx.info();", "x", "Logger"), None);
    }
}
