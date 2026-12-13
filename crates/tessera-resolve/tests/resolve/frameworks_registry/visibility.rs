use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_framework_answer_to_a_swift_extension_is_never_the_extension_node", || {
        // Fork index.ts 1474–1481: a Swift type reference never lands on an `extension X {}` node. The extension is on line 2;
        // the answer for the reference from another file is the declared struct on line 1.
        const EXTENDED: &str = "struct Outer {}\nextension Outer {}\n";
        let probe = Project::new().src("App/Outer.swift", EXTENDED).build();
        let declared = probe.named("Outer").into_iter().find(|n| n.start_line == 1).expect("the struct").id.clone();
        let extension = probe.named("Outer").into_iter().find(|n| n.start_line == 2).expect("the extension").id.clone();
        let built = Project::new()
            .src("App/Outer.swift", EXTENDED)
            .src("App/Caller.swift", "func caller() { Outer() }\n")
            .build_with(claimer(Language::Swift, "Outer", &extension, 0.8, Default::default()));
        let answer = built
            .resolved()
            .iter()
            .find(|r| r.original.file_path == "App/Caller.swift")
            .map(|r| r.target_node_id.clone());
        assert_ne!(answer.as_deref(), Some(extension.as_str()));
        assert_eq!(answer, Some(declared));
    }),
    ("rit_a_framework_answer_to_a_rust_call_outside_scope_is_dropped_and_the_same_call_in_scope_is_kept", || {
        // The Rust scope gate (`gate_rust_scope`): a bare name reaches only what is in scope. Without the `use` the
        // framework's answer is dropped; with it, the same answer is kept.
        let probe = Project::new().src("src/handlers.rs", "pub fn render() {}\n").build();
        let render = probe.named("render").first().expect("the function").id.clone();
        let outside = Project::new()
            .src("src/handlers.rs", "pub fn render() {}\n")
            .src("src/main.rs", "fn main() { render(); }\n")
            .build_with(claimer(Language::Rust, "render", &render, 0.8, Default::default()));
        assert!(outside.targets("main", EdgeKind::Calls).is_empty());
        let in_scope = Project::new()
            .src("src/handlers.rs", "pub fn render() {}\n")
            .src("src/main.rs", "use crate::handlers::render;\nfn main() { render(); }\n")
            .build_with(claimer(Language::Rust, "render", &render, 0.8, Default::default()));
        assert_eq!(in_scope.targets("main", EdgeKind::Calls), ["src/handlers.rs:render"]);
    }),
    ("rit_a_framework_answer_to_a_generic_parameter_is_dropped_inside_the_generic_and_kept_outside_it", || {
        // gate_type_parameter (fork index.ts 1474–1484): a name a declaration around the reference declares as a type parameter
        // is that parameter. `Item` is `Box`'s parameter inside `Box`, and the struct `Item` outside it.
        const BOX: &str = "struct Box<Item> {\n    func f(x: Item) {}\n}\n";
        let probe = Project::new().src("App/Box.swift", BOX).build();
        let f = probe.named("f").first().expect("the method").id.clone();
        let item = hand_node(NodeKind::Struct, "Item", "Item", "App/Item.swift", Language::Swift, 1);
        let user = hand_node(NodeKind::Function, "use", "use", "App/Use.swift", Language::Swift, 1);
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("generic")
                .languages(&[Language::Swift])
                .claims("Item")
                .answers("Item", &item.id, 0.8)
                .extracts_reference(reference(&f, "Item", ReferenceKind::Edge(EdgeKind::References), Language::Swift, "App/Box.swift", 2))
                .extracts_reference(reference(&user.id, "Item", ReferenceKind::Edge(EdgeKind::References), Language::Swift, "App/Use.swift", 1)),
        ));
        let built = Project::new()
            .src("App/Box.swift", BOX)
            .indexed("App/Use.swift", "func use(x: Item) {}\n")
            .node(item.clone())
            .node(user.clone())
            .build_with(registry);
        assert!(built.resolved().iter().all(|r| r.original.from_node_id != f));
        let outside = built
            .resolved()
            .iter()
            .find(|r| r.original.from_node_id == user.id)
            .map(|r| r.target_node_id.clone());
        assert_eq!(outside, Some(item.id.clone()));
    }),
    ("rit_a_swift_member_of_a_native_base_resolves_through_a_subclass_recorded_before_the_call", || {
        // The supertype edge (`Derived: Base`) is a prerequisite: `Project` records it in the context before the call
        // through `Derived`'s typed parameter is resolved, so `run` is found on the base it inherits from.
        let built = Project::new()
            .src("App/Base.swift", "class Base {\n    func run() {}\n}\n")
            .src("App/Derived.swift", "class Derived: Base {}\n")
            .src("App/Use.swift", "func use(d: Derived) {\n    d.run()\n}\n")
            .build();
        assert_eq!(built.targets("use", EdgeKind::Calls), ["App/Base.swift:Base::run"]);
    }),
];
