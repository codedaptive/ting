// codechi:test rit
use super::js_code_binds_name;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

fn binds(source: &str, line: u32) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/app.tsx", source);
    let function = node("f", NodeKind::Function, "f", "f", "src/app.tsx", Language::Tsx, 1);
    js_code_binds_name("Card", &function, "src/app.tsx", line, &ctx)
}

#[test]
fn const_declaration_binds_name() {
    // 4fdda779 name-matcher.ts:13730-13737
    assert!(binds("function f() {\nconst Card = make();\n}", 2));
}

#[test]
fn let_declaration_binds_name() {
    // 4fdda779 name-matcher.ts:13730-13737
    assert!(binds("function f() {\nlet Card = make();\n}", 2));
}

#[test]
fn var_declaration_binds_name() {
    // 4fdda779 name-matcher.ts:13730-13737
    assert!(binds("function f() {\nvar Card = make();\n}", 2));
}

#[test]
fn arrow_parameter_binds_name() {
    // 4fdda779 name-matcher.ts:13792-13796,14062-14067
    assert!(binds("const f = (Card) => <Card />;", 1));
}

#[test]
fn later_function_parameter_binds_name() {
    // 4fdda779 name-matcher.ts:13792-13796,14062-14067
    assert!(binds("function f(a, Card) {\nreturn Card;\n}", 2));
}

#[test]
fn if_head_does_not_bind_name() {
    // 4fdda779 name-matcher.ts:13777-13795
    assert!(!binds("function f() {\nif (Card) { return 1; }\n}", 2));
}

#[test]
fn destructured_name_is_not_a_plain_declaration() {
    // 4fdda779 name-matcher.ts:13732-13737
    assert!(!binds("function f() {\nconst { Card } = x;\n}", 2));
}

#[test]
fn declaration_after_reference_line_does_not_bind() {
    // 4fdda779 name-matcher.ts:13965-13974
    assert!(!binds("function f() {\nuse(Card);\nconst Card = make();\n}", 2));
}

mod integration {
    use super::js_code_binds_name;
    use ::resolve_base::store_context::StoreContext;
    use ::resolve_base::test_support::{node, TempStore};
    use ::shared::{Language, NodeKind};

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_remembered_answer_is_used_only_for_the_same_lines() {
        let declared_store = TempStore::new("js-binds-declared");
        declared_store.write("src/app.tsx", "function f() {\nconst Card = make();\nuse(Card);\n}");
        let declared = StoreContext::new(&declared_store.store, declared_store.root());
        let changed_store = TempStore::new("js-binds-changed");
        changed_store.write("src/app.tsx", "function f() {\nconst Other = make();\nuse(Card);\n}");
        let changed = StoreContext::new(&changed_store.store, changed_store.root());
        let mut function = node("f", NodeKind::Function, "f", "f", "src/app.tsx", Language::Tsx, 1);
        function.end_line = 4;
        // (context, expected): a cold call, a repeat that the memo answers, then the file changed under the same path,
        // function, line and name.
        let rows: [(&StoreContext, bool); 3] =
            [(&declared, true), (&declared, true), (&changed, false)];
        for (row, (ctx, expected)) in rows.into_iter().enumerate() {
            assert_eq!(js_code_binds_name("Card", &function, "src/app.tsx", 3, ctx), expected, "row {row}");
        }
    }
}
