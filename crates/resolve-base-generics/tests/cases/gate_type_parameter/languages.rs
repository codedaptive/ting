use super::*;

#[test]
fn swift_struct_and_function_parameters() {
    let text = "struct Stack<Element> {\n    func push(_ e: Element) {}\n    func map<U>(_ f: (Element) -> U) -> [U] { [] }\n}\nfunc free(_ x: Element) {}\n";
    let ds = vec![
        decl(
            NodeKind::Struct,
            "Stack",
            "Stack.swift",
            Language::Swift,
            1,
            4,
        ),
        decl(
            NodeKind::Method,
            "push",
            "Stack.swift",
            Language::Swift,
            2,
            2,
        ),
        decl(
            NodeKind::Method,
            "map",
            "Stack.swift",
            Language::Swift,
            3,
            3,
        ),
        decl(
            NodeKind::Function,
            "free",
            "Stack.swift",
            Language::Swift,
            5,
            5,
        ),
    ];
    let ctx = project("Stack.swift", text, ds);
    let swift = |name: &str, line| kept_type(&ctx, "Stack.swift", Language::Swift, name, line);
    assert!(!swift("Element", 2), "the struct's parameter");
    assert!(!swift("U", 3), "the method's own parameter");
    assert!(
        !swift("Element", 3),
        "the struct's parameter, from a method"
    );
    assert!(
        swift("Element", 5),
        "outside the struct it names a project type"
    );
    assert!(swift("Other", 2), "another name stays");
}

#[test]
fn rust_bounds_and_where_the_parameters_end() {
    let text = "fn largest<T: PartialOrd + Copy>(list: &[T]) -> T { list[0] }\nstruct Wrapper<T: Display, const N: usize> { v: T }\ntrait Shape<Item = u8> { fn area(&self) -> Item; }\n";
    let ds = vec![
        decl(
            NodeKind::Function,
            "largest",
            "lib.rs",
            Language::Rust,
            1,
            1,
        ),
        decl(NodeKind::Struct, "Wrapper", "lib.rs", Language::Rust, 2, 2),
        decl(NodeKind::Trait, "Shape", "lib.rs", Language::Rust, 3, 3),
    ];
    let ctx = project("lib.rs", text, ds);
    let rust = |name: &str, line| kept_type(&ctx, "lib.rs", Language::Rust, name, line);
    assert!(!rust("T", 1));
    assert!(!rust("T", 2));
    assert!(!rust("N", 2), "a const parameter is declared too");
    assert!(!rust("Item", 3), "a defaulted parameter");
    assert!(rust("PartialOrd", 1), "a bound is a type, not a parameter");
    assert!(rust("Display", 2));
}

#[test]
fn go_function_and_method_receiver_parameters() {
    let text = "func Map[K comparable, V any](m map[K]V) []V { return nil }\nfunc (p *Pool[T]) Get() T { return p.v }\nfunc (p *Plain) Take() Item { return p.v }\n";
    let ds = vec![
        decl(NodeKind::Function, "Map", "p.go", Language::Go, 1, 1),
        decl(NodeKind::Method, "Get", "p.go", Language::Go, 2, 2),
        decl(NodeKind::Method, "Take", "p.go", Language::Go, 3, 3),
    ];
    let ctx = project("p.go", text, ds);
    let go = |name: &str, line| kept_type(&ctx, "p.go", Language::Go, name, line);
    assert!(!go("V", 1));
    assert!(!go("K", 1));
    assert!(
        !go("T", 2),
        "a method declares its receiver's parameters again"
    );
    assert!(
        go("Item", 3),
        "a receiver without brackets declares nothing"
    );
}

#[test]
fn cpp_template_head_above_the_declaration() {
    let text =
        "template <typename T, class U = Foo, int N = 0>\nclass Box {\n};\nclass Spec<Foo> {};\n";
    let ds = vec![
        decl(NodeKind::Class, "Box", "b.hpp", Language::Cpp, 2, 3),
        decl(NodeKind::Class, "Spec", "b.hpp", Language::Cpp, 4, 4),
    ];
    let ctx = project("b.hpp", text, ds);
    let cpp = |name: &str, line| kept_type(&ctx, "b.hpp", Language::Cpp, name, line);
    assert!(!cpp("T", 2));
    assert!(!cpp("U", 2));
    assert!(!cpp("N", 2));
    assert!(
        cpp("Foo", 4),
        "a specialization's argument is not a parameter"
    );
}

#[test]
fn a_method_sees_its_classes_parameters() {
    let text = "interface Repository<T> {\n  get(id: string): T;\n}\n";
    let ds = vec![
        decl(
            NodeKind::Interface,
            "Repository",
            "r.ts",
            Language::Typescript,
            1,
            3,
        ),
        decl(NodeKind::Method, "get", "r.ts", Language::Typescript, 2, 2),
    ];
    let ctx = project("r.ts", text, ds);
    assert!(!kept_type(&ctx, "r.ts", Language::Typescript, "T", 2));
}
