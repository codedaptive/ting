// codechi:test rit
//! Rust inherent narrowing is only a mixed-pool ordering rule, not a new owner or discovery-order policy.

use super::rust_inherent_methods::rust_inherent_methods;
use ::resolve_base::context::ResolutionContext;
use crate::test_support::rust_project;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_unmixed_inherent_candidates_keep_discovery_order() {
    let ctx = rust_project(&[(
        "src/lib.rs",
        "struct Pool;\nimpl Pool { fn len(&self) {} }\nimpl Pool { fn len(&self) {} }\n",
    )]);
    let methods: Vec<_> = ctx
        .get_nodes_by_name("len")
        .into_iter()
        .filter(|n| n.kind == NodeKind::Method)
        .collect();
    let before: Vec<_> = methods.iter().map(|n| n.id.clone()).collect();
    assert_eq!(
        rust_inherent_methods(methods, "Pool", Language::Rust, &ctx)
            .iter()
            .map(|n| n.id.clone())
            .collect::<Vec<_>>(),
        before
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_declared_trait_names_count_towards_duplicate_type_names() {
    let ctx = rust_project(&[("src/lib.rs", "trait T { fn len(&self); }\nstruct Pool;\nimpl T for Pool { fn len(&self) {} }\nimpl Pool { fn len(&self) {} }\nmod other { trait Pool {} }\n")]);
    let methods: Vec<_> = ctx
        .get_nodes_by_name("len")
        .into_iter()
        .filter(|n| n.qualified_name == "Pool::len")
        .collect();
    assert_eq!(methods.len(), 2);
    assert_eq!(
        rust_inherent_methods(methods, "Pool", Language::Rust, &ctx).len(),
        2
    );
}
