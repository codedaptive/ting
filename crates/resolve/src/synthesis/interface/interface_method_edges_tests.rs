// codechi:test rit
//! Overloads, static splits and cap accounting (4fdda779, callback-synthesizer.ts:1851-1880).

use std::collections::HashSet;

use super::interface_fixture_tests::n;
use super::interface_method_edges::interface_method_edges;
use ::resolve_base::context::MemoryContext;
use ::shared::{Language, Node, NodeKind};

/// The name key a base that is no Go interface pairs by.
fn name(method: &Node) -> String {
    method.name.clone()
}

#[test]
fn swift_overloads_pair_every_base_with_every_same_named_impl() {
    let bases = [
        n("a", NodeKind::Method, "f", 2),
        n("b", NodeKind::Method, "f", 3),
    ];
    let methods = [
        n("x", NodeKind::Method, "f", 5),
        n("y", NodeKind::Method, "f", 6),
    ];
    let result = interface_method_edges(
        &bases,
        &methods,
        name,
        &MemoryContext::default(),
        &mut HashSet::new(),
    );
    assert_eq!(
        result
            .iter()
            .map(|edge| (edge.source.as_str(), edge.target.as_str()))
            .collect::<Vec<_>>(),
        [("a", "x"), ("a", "y"), ("b", "x"), ("b", "y")]
    );
    assert_eq!(
        interface_method_edges(
            &bases,
            &methods[..1],
            name,
            &MemoryContext::default(),
            &mut HashSet::new()
        )
        .len(),
        2
    );
}

#[test]
fn only_js_family_implementation_methods_require_matching_staticness() {
    for language in [
        Language::Typescript,
        Language::Tsx,
        Language::Javascript,
        Language::Jsx,
        Language::Swift,
        Language::Rust,
        Language::Arkts,
    ] {
        for base_static in [None, Some(false), Some(true)] {
            for impl_static in [None, Some(false), Some(true)] {
                let mut base = n("a", NodeKind::Method, "f", 2);
                base.is_static = base_static;
                let mut method = n("b", NodeKind::Method, "f", 3);
                method.language = language;
                method.is_static = impl_static;
                let split = matches!(
                    language,
                    Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx
                );
                let expected = !split || (base_static == Some(true)) == (impl_static == Some(true));
                assert_eq!(
                    interface_method_edges(
                        &[base],
                        &[method],
                        name,
                        &MemoryContext::default(),
                        &mut HashSet::new()
                    )
                    .len(),
                    usize::from(expected)
                );
            }
        }
    }
}

#[test]
fn self_pairs_and_seen_pairs_do_not_spend_the_forty_edge_budget() {
    let base = n("a", NodeKind::Method, "f", 2);
    let mut methods = vec![base.clone(), n("seen", NodeKind::Method, "f", 3)];
    for i in 0..41 {
        methods.push(n(&format!("m{i}"), NodeKind::Method, "f", i + 4));
    }
    let mut seen = HashSet::from(["a>seen".into()]);
    let result = interface_method_edges(
        &[base],
        &methods,
        name,
        &MemoryContext::default(),
        &mut seen,
    );
    assert_eq!(result.len(), 40);
    assert_eq!(result[0].target, "m0");
    assert_eq!(result[39].target, "m39");
    assert!(!seen.contains("a>a"));
    assert!(!seen.contains("a>m40"));
}

#[test]
fn csharp_overloads_pair_each_base_with_the_impl_repeating_its_parameters() {
    let source = "public interface IToast
{
    void Show(string m);
    void Show(RenderFragment m);
}
public class Toast : IToast
{
    public void Show(string m) { }
    public void Show(RenderFragment m) { }
}";
    let mut ctx = MemoryContext::default();
    ctx.add_file("Toast.cs", source);
    let show = |id: &str, line| Node {
        file_path: "Toast.cs".into(),
        language: Language::Csharp,
        end_line: line,
        ..n(id, NodeKind::Method, "Show", line)
    };
    let result = interface_method_edges(
        &[show("a", 3), show("b", 4)],
        &[show("x", 8), show("y", 9)],
        name,
        &ctx,
        &mut HashSet::new(),
    );
    assert_eq!(
        result
            .iter()
            .map(|edge| (edge.source.as_str(), edge.target.as_str()))
            .collect::<Vec<_>>(),
        [("a", "x"), ("b", "y")]
    );
}
