use ::resolve_base_model::context::MemoryContext;
use ::resolve_base_model::test_support::node;
use ::shared_model::{Language, NodeKind};
use resolve_js_code_binds_name::js_code_binds_name;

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
fn arrow_parameter_binds_name() {
    // 4fdda779 name-matcher.ts:13792-13796,14062-14067
    assert!(binds("const f = (Card) => <Card />;", 1));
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
