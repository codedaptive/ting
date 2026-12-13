//! Original-text location, UTF-16 coordinates, continuation bounds, and the Rust-only call-shape gate.

use ::resolve_base_model::context::MemoryContext;
use resolve_language_fake::call;
use ::shared_model::{EdgeKind, Language};
use resolve_rust_call_shape::{RustCallShapeKind, rust_call_shape};

fn shape(source: &str, name: &str, column: u32) -> Option<RustCallShapeKind> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/lib.rs", source);
    let mut r = call(name, Language::Rust);
    r.file_path = "src/lib.rs".into();
    r.column = column;
    rust_call_shape(&r, &ctx)
}

#[test]
fn original_source_distinguishes_paths_bare_calls_macros_and_tuples() {
    assert_eq!(
        shape("module::helper(1)", "helper", 0),
        Some(RustCallShapeKind::Path)
    );
    assert_eq!(
        shape("helper::<T>(1)", "helper", 0),
        Some(RustCallShapeKind::Bare)
    );
    assert_eq!(
        shape("helper!(1)", "helper", 0),
        Some(RustCallShapeKind::Bare)
    );
    assert_eq!(
        shape("arg!(nested(a, b)).short('f')", "short", 0),
        Some(RustCallShapeKind::Chained("arg".into()))
    );
    assert_eq!(
        shape("(a, b).short()", "short", 0),
        Some(RustCallShapeKind::Chained("()".into()))
    );
    assert_eq!(
        shape("list?.len()", "len", 0),
        Some(RustCallShapeKind::Chained("list".into()))
    );
}

#[test]
fn utf16_location_selects_the_written_occurrence_before_regex_fallback() {
    let source = "wrong.len(); let text = \"\u{1f980}Я\"; pool.len()";
    let start = source.rfind("len").unwrap();
    let column = u32::try_from(source[..start].encode_utf16().count()).unwrap();
    assert_eq!(
        shape(source, "len", column),
        Some(RustCallShapeKind::Chained("pool".into()))
    );
    assert_eq!(
        shape("not_len(); pool.len()", "len", 0),
        Some(RustCallShapeKind::Chained("pool".into()))
    );
    assert_eq!(shape("not_len()", "len", 0), None);
}

#[test]
fn continuation_search_includes_twenty_lines_but_not_twenty_one() {
    for (distance, found) in [(20, true), (21, false)] {
        let source = format!(
            "Command::new(\"true\");{}    .stdout()",
            "\n".repeat(distance)
        );
        assert_eq!(
            shape(&source, "stdout", 0),
            found.then(|| RustCallShapeKind::Chained("Command::new".into()))
        );
    }
    assert_eq!(
        shape("head()\n  .first().short()", "short", 0),
        Some(RustCallShapeKind::Chained("first".into()))
    );
}

#[test]
fn call_shape_does_not_activate_go_or_non_call_references() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/lib.rs", "pool.len()");
    let mut r = call("len", Language::Go);
    r.file_path = "src/lib.rs".into();
    assert_eq!(rust_call_shape(&r, &ctx), None);
    r.language = Language::Rust;
    r.reference_kind = EdgeKind::References.into();
    assert_eq!(rust_call_shape(&r, &ctx), None);
}

#[test]
fn chains_keep_their_receiver_under_the_normalized_key() {
    use resolve_rust_call_shape::rust_chained_call_by_name;
    let memo = resolve_scope_data::RustMemo::default();
    let original = call("a.b().0.run", Language::Rust);
    let bare = rust_chained_call_by_name(&original, &memo).unwrap();
    assert_eq!(bare, call("run", Language::Rust));
    let key = resolve_rust_members::rust_scoped_key(&bare);
    assert_eq!(memo.chains.get(&key).unwrap(), ["a", "b()", "0"]);
    for name in ["self.field.run", "a.run", "run", ""] {
        assert!(rust_chained_call_by_name(&call(name, Language::Rust), &memo).is_none());
    }
    let mut other = call("a.b.run", Language::Go);
    assert!(rust_chained_call_by_name(&other, &memo).is_none());
    other.language = Language::Rust;
    other.reference_kind = EdgeKind::References.into();
    assert!(rust_chained_call_by_name(&other, &memo).is_none());
}

#[test]
fn targets_obey_call_shape_and_explicit_wrappers() {
    use resolve_rust_call_shape::{is_rust_call_target, rust_self_wrapper};
    use RustCallShapeKind::{Bare, Chained, Path};
    let mut node = resolve_language_fake::graph_node("run", "src/lib.rs", Language::Rust);
    assert!(is_rust_call_target(&node, None, true));
    assert!(is_rust_call_target(&node, Some(&Path), true));
    assert!(!is_rust_call_target(&node, Some(&Bare), false));
    assert!(!is_rust_call_target(&node, Some(&Chained("()".into())), false));
    assert!(is_rust_call_target(&node, Some(&Chained("self".into())), true));
    assert!(!is_rust_call_target(&node, Some(&Chained("unrelated".into())), true));
    assert_eq!(rust_self_wrapper(&node), None);
    node.signature = Some("(self: &std::sync::Arc<Self>)".into());
    assert_eq!(rust_self_wrapper(&node).as_deref(), Some("Arc"));
    node.signature = Some("(&self)".into());
    assert_eq!(rust_self_wrapper(&node), None);
    node.kind = shared_model::NodeKind::Function;
    assert!(!is_rust_call_target(&node, Some(&Chained("self".into())), false));
}
