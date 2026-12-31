// codechi:test rit
use super::exported_local::exported_local;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// 4fdda779 frameworks/react.ts:554-590.

/// The answer, and every `(source, exported name)` the lookup forwarded, each answered `fwd:<source>#<name>`.
fn local(ctx: &MemoryContext, file: &str, name: &str, local: &str, code: &str) -> (Option<String>, Vec<(String, String)>) {
    let mut asked = Vec::new();
    let id = exported_local(file, name, local, code, ctx, &mut |source, exported| {
        asked.push((source.to_string(), exported.to_string()));
        Some(format!("fwd:{source}#{exported}"))
    });
    (id, asked)
}

fn with_file(file: &str, code: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(file, code);
    ctx
}

#[test]
fn declared_function_is_the_export() {
    let code = "export function Page() {}";
    let mut ctx = with_file("src/a.tsx", code);
    ctx.add_node(node("page", NodeKind::Function, "Page", "Page", "src/a.tsx", Language::Tsx, 1));
    assert_eq!(local(&ctx, "src/a.tsx", "Page", "Page", code), (Some("page".into()), Vec::new()));
}

#[test]
fn named_import_exported_again_is_forwarded() {
    let code = "import { Page } from './page';\nexport { Page };";
    let ctx = with_file("src/a.tsx", code);
    let (id, asked) = local(&ctx, "src/a.tsx", "Page", "Page", code);
    assert_eq!(id.as_deref(), Some("fwd:./page#Page"));
    assert_eq!(asked, vec![("./page".to_string(), "Page".to_string())]);
}

#[test]
fn default_import_exported_as_default_is_forwarded_as_default() {
    let code = "import Page from './Page';\nexport default Page;";
    let ctx = with_file("src/a.tsx", code);
    assert_eq!(local(&ctx, "src/a.tsx", "default", "Page", code).0.as_deref(), Some("fwd:./Page#default"));
}

#[test]
fn wrapper_of_an_import_hands_over_no_binding() {
    let code = "import Page from './Page';\nexport default withAuth(Page);";
    let ctx = with_file("src/a.tsx", code);
    assert_eq!(local(&ctx, "src/a.tsx", "default", "Page", code), (None, Vec::new()));
}

#[test]
fn namespace_import_is_not_forwarded() {
    let code = "import * as Page from './page';\nexport { Page };";
    let ctx = with_file("src/a.tsx", code);
    assert_eq!(local(&ctx, "src/a.tsx", "Page", "Page", code), (None, Vec::new()));
}
