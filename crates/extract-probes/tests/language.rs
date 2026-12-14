use extract_base_context::contracts::language;
use extract_base_context::ExtractCancel;
use extract_probes::*;
use shared_model::Language::{Cpp as CppLanguage, Tsx as TsxLanguage, Csharp, Java, Nix, Pascal, Python, Rust, Typescript};
use std::{cell::Cell, rc::Rc};

#[test]
fn probe_grammars() {
    language(&RustFunctions, Rust, "a.rs", "fn run() {}", memory_walk);
    language(&Cpp, CppLanguage, "a.cpp", "class A {};", memory_walk);
    language(&Tsx, TsxLanguage, "a.tsx", "const v = <p/>;", memory_walk);
    language(&PascalTestExtractor, Pascal, "a.pas", "program A; begin end.", memory_walk);
    language(&Members(Csharp), Csharp, "a.cs", "class A { int x; }", memory_walk);
    language(&Classes(Python), Python, "a.py", "class A(B): pass\n", memory_walk);
    language(&Namespaces(Csharp), Csharp, "a.cs", "namespace N { class A {} }", memory_walk);
    language(&Imports(Python), Python, "a.py", "import sys\n", memory_walk);
    language(&Probe { language: Java, self_type: None }, Java, "A.java", "class A { int x = Mode.ON; }", memory_walk);
    let ts = |hooks| language(&Ts(hooks), Typescript, "a.ts", "const cfg = outer(inner());", memory_walk);
    ts(Box::new(()));
    ts(Box::new(Consume { walk: true }));
    ts(Box::new(HandleOuter));
    language(&Ts(Box::new(FirstDeclaration)), Typescript, "a.ts", "function one() {} function two() {}", memory_walk);
    ts(Box::new(ReExports { changed: true, as_written: true, verdicts: Rc::default() }));

    language(&Ts(Box::new(OnFile(|ctx, root| {
        assert_eq!(ctx.walk_source().node_text(root), "let a = 1;");
    }))), Typescript, "a.ts", "let a = 1;", memory_walk);

    let visits = Rc::new(Cell::new(0));
    language(&CancelOnFirstVisit(visits.clone()), Rust, "a.rs", "fn run() {}", memory_walk);
    assert_eq!(visits.get(), 1);
    let late = CancelDuringValueFlush {
        cancel: ExtractCancel::new(),
        after_root_visit: Cell::new(false),
        language_calls: Cell::new(0),
    };
    language(&late, Nix, "a.nix", "{}", memory_walk);
    assert!(late.after_root_visit.get());
}

#[test]
fn memory_walker_contract() {
    use extract_base_context::{contracts::{walker, SOURCE}, WalkState};
    use extract_base_positions::{parse_source, ParseEncoding};
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&kernel::langs::grammar_for("typescript").unwrap()).unwrap();
    let (tree, layer) = parse_source(&mut parser, SOURCE, ParseEncoding::Utf16).unwrap();
    let cancel = ExtractCancel::new();
    let state = WalkState {
        file_path: "example.ts",
        source: SOURCE,
        layer: &layer,
        result: Default::default(),
        node_stack: vec!["file:example.ts".into()],
        cancel: &cancel,
    };
    walker(&mut *memory_walk(state, Typescript), tree.root_node());
    assert!(cancel.is_set());
}
