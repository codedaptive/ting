mod support;
use shared_model::{
    EdgeKind::{self, Extends, Implements},
    Language,
};
use support::{links, links_under, named};

// tree-sitter.ts:7801-7818: Dart `class A = B with M, N implements I, J;` extends `B`, implements the mixins and the
// interfaces.
#[test]
fn each_grammar_links_the_named_base_types_and_drops_type_arguments() {
    let source = "class A = B with M, N implements I, J;";
    let found = links(
        "dart",
        Language::Dart,
        source,
        "mixin_application_class",
        "A = B with M, N implements I, J;",
    );
    let expected = [
        ("B", Extends),
        ("M", Implements),
        ("N", Implements),
        ("I", Implements),
        ("J", Implements),
    ];
    assert_eq!(found, named(&expected));

    let source = "interface J extends K, L<T> {}";
    let found = links("java", Language::Java, source, "extends_interfaces", "extends K, L<T>");
    assert_eq!(found, named(&[("K", Extends), ("L", Extends)]));

    let source = "interface R<T> extends Base, ns.Shape, Store<T> {}";
    let clause = "extends Base, ns.Shape, Store<T>";
    let found = links("typescript", Language::Typescript, source, "extends_type_clause", clause);
    assert_eq!(found, named(&[("Base", Extends), ("ns.Shape", Extends), ("Store", Extends)]));

    let source = "class D : public Base, private ns::Tpl<int>, Other<T> {};";
    let clause = ": public Base, private ns::Tpl<int>, Other<T>";
    let found = links("cpp", Language::Cpp, source, "base_class_clause", clause);
    assert_eq!(found, named(&[("Base", Extends), ("ns::Tpl", Extends), ("Other", Extends)]));

    let source = "class Flask(Scaffold, m.Mixin, metaclass=M):\n    pass\n";
    let list = "(Scaffold, m.Mixin, metaclass=M)";
    let found = links("python", Language::Python, source, "argument_list", list);
    assert_eq!(found, named(&[("Scaffold", Extends), ("m.Mixin", Extends)]));

    let source = "class Movie : BaseItem, IPlugin, ClientBase<T>, Ns.IThing {}";
    let list = ": BaseItem, IPlugin, ClientBase<T>, Ns.IThing";
    let found = links("csharp", Language::Csharp, source, "base_list", list);
    let expected = [
        ("BaseItem", Extends),
        ("IPlugin", Extends),
        ("ClientBase", Extends),
        ("Ns.IThing", Extends),
    ];
    assert_eq!(found, named(&expected));

    let source = "class A : Bar(), Baz, a.Qux, I by impl\n";
    let kotlin = |text: &str| links("kotlin", Language::Kotlin, source, "delegation_specifier", text);
    assert_eq!(kotlin("Bar()"), named(&[("Bar", Extends)]));
    assert_eq!(kotlin("Baz"), named(&[("Baz", Extends)]));
    assert_eq!(kotlin("a.Qux"), named(&[("a", Extends)]));
    assert!(kotlin("I by impl").is_empty());
}

#[test]
fn go_embeds_unnamed_fields_and_single_named_interface_types() {
    let source = "package x\ntype I interface { IRoutes; ~int; A | B; io.Reader }\n";
    let go = |text: &str| links("go", Language::Go, source, "type_elem", text);
    assert_eq!(go("IRoutes"), named(&[("IRoutes", Extends)]));
    assert_eq!(go("io.Reader"), named(&[("Reader", Extends)]));
    assert!(go("~int").is_empty());
    assert!(go("A | B").is_empty());

    let source = "package x\ntype S struct { Base; *Head; name string }\n";
    let go = |text: &str| links("go", Language::Go, source, "field_declaration", text);
    assert_eq!(go("Base"), named(&[("Base", Extends)]));
    assert_eq!(go("*Head"), named(&[("Head", Extends)]));
    assert!(go("name string").is_empty());
}

#[test]
fn rust_and_swift_anchor_the_link_at_the_type_identifier() {
    let source = "trait A: Super + Deserialize<'de> + for<'de> Visit<'de> + 'static {}";
    let bounds = ": Super + Deserialize<'de> + for<'de> Visit<'de> + 'static";
    let found = links_under("rust", Language::Rust, source, ("trait_bounds", bounds), None);
    let expected: Vec<(String, EdgeKind, String)> = ["Super", "Deserialize", "Visit"]
        .iter()
        .map(|name| (name.to_string(), Extends, "type_identifier".to_string()))
        .collect();
    assert_eq!(found, expected);

    let source = "class A: Kit.Runner<Int>, B {}\n";
    let found = links_under(
        "swift",
        Language::Swift,
        source,
        ("inheritance_specifier", "Kit.Runner<Int>"),
        None,
    );
    assert_eq!(found, [("Kit.Runner".to_string(), Extends, "user_type".to_string())]);
    let plain = links("swift", Language::Swift, source, "inheritance_specifier", "B");
    assert_eq!(plain, named(&[("B", Extends)]));
}
