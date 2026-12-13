use super::*;

#[test]
fn only_a_type_reference_to_a_capitalised_name_is_gated() {
    let text = "function wrap<T>(x: T): T { return x; }\n";
    let ctx = project(
        "w.ts",
        text,
        vec![decl(
            NodeKind::Function,
            "wrap",
            "w.ts",
            Language::Typescript,
            1,
            1,
        )],
    );
    let ts = |kind, name: &str, line| kept(&ctx, "w.ts", Language::Typescript, kind, name, line);
    for kind in [
        EdgeKind::References,
        EdgeKind::TypeOf,
        EdgeKind::Returns,
        EdgeKind::Instantiates,
    ] {
        assert!(!ts(kind, "T", 1), "{kind:?}");
    }
    assert!(
        ts(EdgeKind::Calls, "T", 1),
        "a call is not a type reference"
    );
    assert!(
        ts(EdgeKind::References, "t", 1),
        "a lowercase name is not a type parameter's"
    );
    assert!(
        ts(EdgeKind::References, "T", 5),
        "a line outside every declaration"
    );
}

#[test]
fn a_language_without_generics_is_not_gated() {
    let text = "def wrap(x): pass\n";
    let ctx = project(
        "w.py",
        text,
        vec![decl(
            NodeKind::Function,
            "wrap",
            "w.py",
            Language::Python,
            1,
            1,
        )],
    );
    assert!(kept_type(&ctx, "w.py", Language::Python, "T", 1));
}

#[test]
fn a_declaration_head_past_its_end_is_not_read() {
    let text = "fn a() {}\nfn b<T>() {}\n";
    let ctx = project(
        "x.rs",
        text,
        vec![decl(NodeKind::Function, "a", "x.rs", Language::Rust, 1, 1)],
    );
    assert!(kept_type(&ctx, "x.rs", Language::Rust, "T", 1));
}

#[test]
fn an_unreadable_file_gates_nothing() {
    let ctx = MemoryContext::default();
    let mut ctx = ctx;
    ctx.add_node(decl(
        NodeKind::Function,
        "f",
        "gone.rs",
        Language::Rust,
        1,
        1,
    ));
    assert!(kept_type(&ctx, "gone.rs", Language::Rust, "T", 1));
}

#[test]
fn clearing_the_memo_changes_no_answer() {
    let text = "fn f<T>() {}\n";
    let ctx = project(
        "m.rs",
        text,
        vec![decl(NodeKind::Function, "f", "m.rs", Language::Rust, 1, 1)],
    );
    let memo = TypeParameterMemo::default();
    let r = uref(
        "f",
        "T",
        ReferenceKind::Edge(EdgeKind::References),
        "m.rs",
        Language::Rust,
        1,
    );
    let resolved = || {
        Some(ResolvedRef::new(
            &r,
            "elsewhere",
            0.8,
            ResolvedBy::ExactMatch,
        ))
    };
    assert!(gate_type_parameter(resolved(), &r, &ctx, &memo).is_none());
    memo.clear();
    assert!(gate_type_parameter(resolved(), &r, &ctx, &memo).is_none());
}
