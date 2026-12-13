use resolve_base_model::context::MemoryContext;
use resolve_language_fake::{call, graph_node};
use resolve_rust_context::RustCx;
use resolve_rust_types::*;
use shared_model::Language;

#[test]
fn type_syntax() {
    let parts = (vec!["net".into()], "Cell".into(), "T".into());
    assert_eq!(rust_path_head("::net::Cell<T>"), Some(parts.clone()));
    for invalid in ["Cell<T", "Cell<T>::Tail"] {
        assert!(rust_path_head(invalid).is_none());
    }
    assert_eq!(rust_impl_self_type("impl<T> View for &'a mut net::Cell<T> where T: Send"),
               Some((parts.0, parts.1, parts.2, true)));
    assert!(rust_impl_self_type("trait X").is_none());
    assert!(rust_impl_self_type("impl<T").is_none());
    assert!(rust_is_std_wrapper_path(&[]));
    for name in ["std", "alloc", "core"] {
        assert!(rust_is_std_wrapper_path(&[name.into()]));
    }
    assert!(!rust_is_std_wrapper_path(&["project".into()]));
    assert!(rust_is_primitive_type("u32"));
    assert!(!rust_is_primitive_type("u3"));
    assert_eq!(rust_name_captures("a.b", "axb a.b", |s| format!("({s})")).unwrap(), ["a.b", "a.b"]);
    assert!(rust_name_captures("x", "", |_| panic!()).is_none());
}

#[test]
fn type_sites() {
    let mut ctx = MemoryContext::default();
    let r = call("run", Language::Rust);
    let node = graph_node("n", "file", r.language);
    let cx = RustCx { ctx: &ctx, memo: &Default::default() };
    assert!(rust_alias_target(&node, cx).is_none());
    assert!(rust_derived_names(&node, cx).is_empty());
    assert!(rust_self_type(&r, cx).is_none());
    assert!(rust_deref_target("Cell", &["file".into()], cx).is_none());
    assert!(rust_generic_bounds("T", &RustWrittenType::default(), cx).is_none());
    let read = |text: &str| rust_read_type(&RustWrittenType {
        text: text.into(), opaque: vec!["Hidden".into()], ..Default::default()
    }, &r, cx);
    let wrapped = read("&Box<net::Cell>");
    assert!(wrapped.by_ref);
    assert_eq!(wrapped.wrappers, ["Box"]);
    assert!(matches!(wrapped.kind, RustTypeKind::Named { name, .. } if name == "Cell"));
    for text in ["_", "Hidden"] {
        assert!(matches!(read(text).kind, RustTypeKind::Unread));
    }
    assert!(matches!(read("dyn View + Send").kind, RustTypeKind::Traits(ts) if ts == ["View"]));
    ctx.add_file("file", "type run = Target;");
    let cx = RustCx { ctx: &ctx, memo: &Default::default() };
    assert_eq!(rust_alias_target(&node, cx).unwrap().text, "Target");
    ctx.add_file("file", "#[derive(Debug)]\nstruct run;");
    let cx = RustCx { ctx: &ctx, memo: &Default::default() };
    assert_eq!(rust_derived_names(&node, cx), ["Debug"]);
}
