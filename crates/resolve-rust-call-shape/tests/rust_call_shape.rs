//! Original-text location, UTF-16 coordinates, continuation bounds, and the Rust-only call-shape gate.

use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};
use resolve_rust_call_shape::{RustCallShapeKind, rust_call_shape};

fn shape(source: &str, name: &str, column: u32) -> Option<RustCallShapeKind> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/lib.rs", source);
    let mut r = uref(
        "caller",
        name,
        EdgeKind::Calls.into(),
        "src/lib.rs",
        Language::Rust,
        1,
    );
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
    let mut r = uref(
        "caller",
        "len",
        EdgeKind::Calls.into(),
        "src/lib.rs",
        Language::Go,
        1,
    );
    assert_eq!(rust_call_shape(&r, &ctx), None);
    r.language = Language::Rust;
    r.reference_kind = EdgeKind::References.into();
    assert_eq!(rust_call_shape(&r, &ctx), None);
}
