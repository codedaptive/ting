// codechi:test rit
use super::super::{
    callable_test_support::CallableFixture, extract_tree_sitter, test_support::named,
};
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

// 4fdda779 tree-sitter.ts:8237-8262: VB.NET's `Inherits` / `Implements` statements in the class body.
#[test]
fn zut_vbnet_inherits_and_implements_statements_link_the_class() {
    let source = "Class C\n    Inherits Ns.Base\n    Implements IFoo, IBar(Of T)\nEnd Class\n";
    let result = super::super::vbnet_test_support::extract_vbnet(source);
    let refs: Vec<_> = result
        .unresolved_references
        .iter()
        .map(|r| (r.reference_kind.as_str(), r.reference_name.as_str(), r.line))
        .collect();
    assert_eq!(refs, [("extends", "Base", 2), ("implements", "IFoo", 3), ("implements", "IBar", 3)]);
}

#[test]
fn interface_generic_bases_preserve_paths_order_and_type_start_positions() {
    let result = extract_tree_sitter(
        "test.ts",
        "interface Child extends ns.Base, Store<Item> {}",
        &CallableFixture {
            interfaces: &["interface_declaration"],
            ..Default::default()
        },
    );
    let refs: Vec<_> = result.unresolved_references.iter().collect();
    assert_eq!(
        refs.iter()
            .map(|r| (r.reference_name.as_str(), r.column))
            .collect::<Vec<_>>(),
        [("ns.Base", 24), ("Store", 33)]
    );
    assert!(refs
        .iter()
        .all(|r| r.from_node_id == named(&result, "Child").id
            && r.reference_kind == ReferenceKind::Edge(EdgeKind::Extends)));
}

// Pinned (f2b04c92 src/extraction/tree-sitter.ts:8208-8245, extractRustImplItem): `impl Trait for Type` links the
// implementing type to the trait's full text. Only the impl's trait field creates the edge.
#[test]
fn recovery_u3_rust_impl_of_a_trait_links_its_type_to_the_trait() {
    let native = native_fixture::Native {
        structs: &["struct_item"],
        ..native_fixture::Native::bound("rust", ::shared::Language::Rust)
    };
    let result = observe::extract_checked(
        "src/test.rs",
        "struct Target { x: u32 }\ntrait Greet {}\nimpl Greet for Target {}\n",
        &native,
    );
    assert_eq!(observe::kinds_named(&result, "Target").len(), 1);
    assert_eq!(
        observe::refs_from(&result, "Target", EdgeKind::Implements),
        ["Greet"]
    );
}

// Pinned (tree-sitter.ts:8264-8276, findTypeInScope): an impl finds a type declared in its enclosing fn body,
// searching the innermost scope first; the type is not a module item, so the lookup is lexical.
#[test]
fn recovery_u3_rust_impl_finds_a_type_declared_in_its_enclosing_fn() {
    let native = native_fixture::Native {
        functions: &["function_item"],
        structs: &["struct_item"],
        ..native_fixture::Native::bound("rust", ::shared::Language::Rust)
    };
    let result = observe::extract_checked(
        "src/test.rs",
        "fn outer() {\n    struct Local { x: u32 }\n    impl Greet for Local {}\n}\n",
        &native,
    );
    assert_eq!(observe::kinds_named(&result, "Local").len(), 1);
    assert_eq!(
        observe::refs_from(&result, "Local", EdgeKind::Implements),
        ["Greet"]
    );
}

// Pinned (f2b04c92 src/extraction/tree-sitter.ts:8025-8050, Rust trait_bounds branch): each supertrait links by its
// name, and a generic supertrait by its base name (`Deserialize<T>` → `Deserialize`).
#[test]
fn recovery_u3_rust_supertraits_link_by_base_name() {
    let native = native_fixture::Native {
        interfaces: &["trait_item"],
        ..native_fixture::Native::bound("rust", ::shared::Language::Rust)
    };
    let result = observe::extract_checked(
        "src/test.rs",
        "trait Sub: Super + Display + Deserialize<T> {}\n",
        &native,
    );
    assert_eq!(observe::kinds_named(&result, "Sub").len(), 1);
    assert_eq!(
        observe::refs_from(&result, "Sub", EdgeKind::Extends),
        ["Deserialize", "Display", "Super"]
    );
}

// Pinned (tree-sitter.ts:8025-8050): a lifetime bound is not a type bound and links nothing.
#[test]
fn recovery_u3_rust_lifetime_supertrait_bound_links_nothing() {
    let native = native_fixture::Native {
        interfaces: &["trait_item"],
        ..native_fixture::Native::bound("rust", ::shared::Language::Rust)
    };
    let result = observe::extract_checked("src/test.rs", "trait Sub: Super + 'static {}\n", &native);
    assert_eq!(observe::kinds_named(&result, "Sub").len(), 1);
    assert_eq!(observe::refs_from(&result, "Sub", EdgeKind::Extends), ["Super"]);
}

// Pinned (tree-sitter.ts:7966-7981, Python superclass argument list): identifier and attribute bases each link by
// their text; a keyword argument such as `metaclass=M` is not a base.
#[test]
fn recovery_u3_python_bases_link_names_and_attributes_but_not_keywords() {
    let native = native_fixture::Native {
        classes: &["class_definition"],
        ..native_fixture::Native::bound("python", ::shared::Language::Python)
    };
    let result = observe::extract_checked(
        "src/test.py",
        "class A(B, m.C, metaclass=M):\n    pass\n",
        &native,
    );
    assert_eq!(observe::refs_from(&result, "A", EdgeKind::Extends), ["B", "m.C"]);
}

// Pinned (tree-sitter.ts:8087-8104, C# base_list): each base in the colon list links as `extends`.
#[test]
fn recovery_u3_csharp_base_list_links_each_base() {
    let native = native_fixture::Native {
        classes: &["class_declaration"],
        ..native_fixture::Native::bound("csharp", ::shared::Language::Csharp)
    };
    let result = observe::extract_checked("src/test.cs", "class Movie : BaseItem, IPlugin {}\n", &native);
    assert_eq!(observe::kinds_named(&result, "Movie").len(), 1);
    assert_eq!(
        observe::refs_from(&result, "Movie", EdgeKind::Extends),
        ["BaseItem", "IPlugin"]
    );
}

// Pinned (extractRustImplItem 8208-8245, `if (!traitNode) return;`): an inherent impl names no trait, so it links
// no implements edge.
#[test]
fn recovery_u3_rust_inherent_impl_links_no_trait() {
    let native = native_fixture::Native {
        structs: &["struct_item"],
        ..native_fixture::Native::bound("rust", ::shared::Language::Rust)
    };
    let result = observe::extract_checked("src/test.rs", "struct Target { x: u32 }\nimpl Target {}\n", &native);
    assert!(observe::node_named(&result, "Target").is_some());
    assert_eq!(
        observe::refs_from(&result, "Target", EdgeKind::Implements),
        Vec::<&str>::new()
    );
}

// Pinned (extractRustImplItem 8208-8245): the trait is the grammar's full text, so a generic trait keeps its
// arguments.
#[test]
fn recovery_u3_rust_generic_trait_impl_keeps_the_trait_arguments() {
    let native = native_fixture::Native {
        structs: &["struct_item"],
        ..native_fixture::Native::bound("rust", ::shared::Language::Rust)
    };
    let result = observe::extract_checked(
        "src/test.rs",
        "struct Target { x: u32 }\nimpl From<u32> for Target {}\n",
        &native,
    );
    assert_eq!(observe::kinds_named(&result, "Target").len(), 1);
    assert_eq!(
        observe::refs_from(&result, "Target", EdgeKind::Implements),
        ["From<u32>"]
    );
}

// Pinned (findTypeInScope 8264-8276, isPath: the file scope): a path-written implementing type finds the module item
// at file scope, and the trait keeps its path text.
#[test]
fn recovery_u3_rust_path_impl_finds_the_file_scope_type() {
    let native = native_fixture::Native {
        structs: &["struct_item"],
        ..native_fixture::Native::bound("rust", ::shared::Language::Rust)
    };
    let result = observe::extract_checked(
        "src/test.rs",
        "struct Target { x: u32 }\nimpl crate::Greet for crate::Target {}\n",
        &native,
    );
    assert_eq!(observe::kinds_named(&result, "Target").len(), 1);
    assert_eq!(
        observe::refs_from(&result, "Target", EdgeKind::Implements),
        ["crate::Greet"]
    );
}

// Pinned (findTypeInScope 8264-8276): a path names a module item only, so a type declared in a fn body is not found
// by a path-written impl.
#[test]
fn recovery_u3_rust_path_impl_does_not_find_a_fn_local_type() {
    let native = native_fixture::Native {
        functions: &["function_item"],
        structs: &["struct_item"],
        ..native_fixture::Native::bound("rust", ::shared::Language::Rust)
    };
    let result = observe::extract_checked(
        "src/test.rs",
        "fn outer() {\n    struct Local { x: u32 }\n}\nimpl crate::Greet for crate::Local {}\n",
        &native,
    );
    assert_eq!(observe::kinds_named(&result, "Local").len(), 1);
    assert_eq!(
        observe::refs_from(&result, "Local", EdgeKind::Implements),
        Vec::<&str>::new()
    );
}

// Pinned (findTypeInScope 8264-8276): the innermost scope is searched first, so the impl in `b` links the `Local`
// declared in `b`, not the same-named `Local` declared in `a`.
#[test]
fn recovery_u3_rust_impl_links_the_type_in_its_own_fn_scope() {
    let native = native_fixture::Native {
        functions: &["function_item"],
        structs: &["struct_item"],
        ..native_fixture::Native::bound("rust", ::shared::Language::Rust)
    };
    let result = observe::extract_checked(
        "src/test.rs",
        "fn a() {\n    struct Local { x: u32 }\n}\nfn b() {\n    struct Local { x: u32 }\n    impl Greet for Local {}\n}\n",
        &native,
    );
    let locals: Vec<&str> = result
        .nodes
        .iter()
        .filter(|n| n.name == "Local")
        .map(|n| n.id.as_str())
        .collect();
    assert_eq!(locals.len(), 2);
    let implementors: Vec<&str> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Implements))
        .map(|r| r.from_node_id.as_str())
        .collect();
    assert_eq!(implementors, [locals[1]]);
}

use crate::tree_sitter::members_types::native_fixture;
use crate::tree_sitter::members_types::observe;
