// codechi:test rit
//! The receiver-name guesses after a member call's typed step, with the fork's JS and Python gates.

use crate::name_match::ExactNameMemo;
use super::receiver_name_guesses::receiver_name_guesses;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn owner(ctx: &mut MemoryContext, owner: &str, name: &str, file: &str, language: Language) {
    let mut class = node(owner, NodeKind::Class, owner, owner, file, language, 1);
    class.end_line = 3;
    ctx.add_node(class);
    let id = format!("{owner}::{name}");
    let mut method = node(&id, NodeKind::Method, name, &id, file, language, 2);
    method.end_line = 2;
    ctx.add_node(method);
}

fn guess_kind(
    ctx: &MemoryContext,
    file: &str,
    language: Language,
    reference: &str,
    kind: ReferenceKind,
) -> Option<(String, ResolvedBy, f64)> {
    let (receiver, method) = reference.rsplit_once('.').unwrap();
    let r = uref("caller", reference, kind, file, language, 2);
    receiver_name_guesses(receiver, method, true, &r, ctx, &ExactNameMemo::default(), &JsImportResolver::new())
        .map(|m| (m.target_node_id, m.resolved_by, m.confidence))
}

fn guess(ctx: &MemoryContext, file: &str, language: Language, reference: &str) -> Option<(String, ResolvedBy, f64)> {
    guess_kind(ctx, file, language, reference, EdgeKind::Calls.into())
}

fn js_with_one(file_text: &str, owner_name: &str, method: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("app.js", file_text);
    owner(&mut ctx, owner_name, method, "lib.js", Language::Javascript);
    ctx
}

#[test]
fn zut_a_python_built_in_dropped_call_takes_no_guess_and_another_is_guessed() {
    // index.ts:1774-1777, :3780-3818: `items.append` with no class `Items` is dropped; `a.to_wire` is not.
    let mut ctx = MemoryContext::default();
    ctx.add_file("app.py", "items.append(x)\n");
    owner(&mut ctx, "Ledger", "append", "log.py", Language::Python);
    owner(&mut ctx, "ArtifactRef", "to_wire", "job.py", Language::Python);
    assert_eq!(guess(&ctx, "app.py", Language::Python, "items.append"), None);
    assert_eq!(
        guess(&ctx, "app.py", Language::Python, "a.to_wire"),
        Some(("ArtifactRef::to_wire".into(), ResolvedBy::InstanceMethod, 0.7))
    );
}

#[test]
fn zut_the_js_gates_leave_swift_alone() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Sources/U.swift", "list.push(x)\n");
    owner(&mut ctx, "Stack", "push", "Sources/S.swift", Language::Swift);
    assert_eq!(
        guess(&ctx, "Sources/U.swift", Language::Swift, "list.push"),
        Some(("Stack::push".into(), ResolvedBy::InstanceMethod, 0.7))
    );
}

mod integration {
    use super::*;

    #[test]
    fn zit_a_lone_js_method_and_a_capitalized_receiver_are_guessed() {
        // name-matcher.ts:25415-25444 (0.7) and :25242-25294 (0.8).
        let ctx = js_with_one("topoExpansion.cancel();\n", "SemanticExpansionController", "cancel");
        assert_eq!(
            guess(&ctx, "app.js", Language::Javascript, "topoExpansion.cancel"),
            Some(("SemanticExpansionController::cancel".into(), ResolvedBy::InstanceMethod, 0.7))
        );
        let ctx = js_with_one("store.save();\n", "Store", "save");
        assert_eq!(
            guess(&ctx, "app.js", Language::Javascript, "store.save"),
            Some(("Store::save".into(), ResolvedBy::InstanceMethod, 0.8))
        );
    }

    #[test]
    fn zit_a_js_runtime_method_is_guessed_only_on_this_or_super_or_for_a_non_call() {
        // name-matcher.ts:25187-25189: `calls` only, and not on `this` / `super`.
        let ctx = js_with_one("list.push(x);\n", "Stack", "push");
        assert_eq!(guess(&ctx, "app.js", Language::Javascript, "list.push"), None);
        assert_eq!(
            guess(&ctx, "app.js", Language::Javascript, "this.push"),
            Some(("Stack::push".into(), ResolvedBy::InstanceMethod, 0.7))
        );
        assert_eq!(
            guess_kind(&ctx, "app.js", Language::Javascript, "list.push", EdgeKind::References.into()),
            Some(("Stack::push".into(), ResolvedBy::InstanceMethod, 0.7))
        );
    }

    #[test]
    fn zit_a_namespace_import_receiver_takes_no_guess() {
        // name-matcher.ts:25197-25199 with isImportedModuleReceiver (:25553-25558).
        let ctx = js_with_one("import * as z from './zod';\nz.string();\n", "Schema", "string");
        assert_eq!(guess(&ctx, "app.js", Language::Javascript, "z.string"), None);
    }

    #[test]
    fn zit_an_outside_type_name_stops_the_guesses() {
        // name-matcher.ts:25211-25220: `Foo` names no project node.
        let ctx = js_with_one("Foo.bar();\n", "Svc", "bar");
        assert_eq!(guess(&ctx, "app.js", Language::Javascript, "Foo.bar"), None);
    }
}
