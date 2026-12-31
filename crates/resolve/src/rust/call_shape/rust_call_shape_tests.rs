// codechi:test rit
//! Original-text location, UTF-16 coordinates, continuation bounds, and the Rust-only call-shape gate.

use super::{rust_call_shape, RustCallShapeKind};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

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
fn regex_once_call_shape_neighbours_macros_and_continuations() {
    assert_eq!(shape("$foo()", "foo", 0), None);
    assert_eq!(shape("_foo()", "foo", 0), None);
    assert_eq!(shape("xfoo()", "foo", 0), None);
    assert_eq!(shape("éfoo()", "foo", 0), Some(RustCallShapeKind::Bare));
    assert_eq!(shape(" foo!()", "foo", 0), Some(RustCallShapeKind::Bare));
    assert_eq!(shape(" foo::<T>()", "foo", 0), Some(RustCallShapeKind::Bare));
    assert_eq!(shape("head()\n .foo::<T>()", "foo", 0), Some(RustCallShapeKind::Chained("head".into())));
    assert_eq!(shape("head()\n ._foo()", "foo", 0), None);
}

#[test]
fn u3_original_source_distinguishes_paths_bare_calls_macros_and_tuples() {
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
fn u3_utf16_location_selects_the_written_occurrence_before_regex_fallback() {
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
fn u3_continuation_search_includes_twenty_lines_but_not_twenty_one() {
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
fn u3_call_shape_does_not_activate_go_or_non_call_references() {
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

#[test]
fn u3_review_whitespace_a_spaced_question_mark_chain_names_no_receiver_word() {
    // fork name-matcher.ts:5897 strips only `?\s*\.\s*$` (the `?`, the spaces after it, the dot), leaving `pool() `.
    // rustGoReceiverName (5927-5953) reads backwards from there, stops at the space, and names no receiver: Chained("").
    assert_eq!(
        shape("pool() ? .len()", "len", 10),
        Some(RustCallShapeKind::Chained(String::new()))
    );
}

#[test]
fn u3_review_whitespace_an_unspaced_question_mark_chain_names_its_call_receiver() {
    // Positive control, fork name-matcher.ts:5897: `pool()?.len()` leaves `pool()`, which names `pool`.
    assert_eq!(
        shape("pool()?.len()", "len", 8),
        Some(RustCallShapeKind::Chained("pool".into()))
    );
}

#[test]
fn u3_review_whitespace_a_removed_question_dot_keeps_the_tuple_boundary() {
    assert_eq!(
        shape("(left, right) ? .len()", "len", 0),
        Some(RustCallShapeKind::Chained(String::new()))
    );
    assert_eq!(
        shape("(left, right)?.len()", "len", 0),
        Some(RustCallShapeKind::Chained("()".into()))
    );
}

/// The name at the reference's column decides first; otherwise the call pattern finds it on the line or in a chain link
/// below. A 10,000-byte name's pattern compiles; one past the regex size limit answers `None` even at its column.
#[test]
fn zit_rust_call_shape_on_a_column_hit_and_a_miss() {
    let long = "a".repeat(10_000);
    let past_limit = "a".repeat(1 << 19);
    for (source, name, column, expected) in [
        ("len".to_string(), "len", 0, Some(RustCallShapeKind::Bare)),
        ("pool.len()".to_string(), "len", 5, Some(RustCallShapeKind::Chained("pool".into()))),
        ("x(); pool.len()".to_string(), "len", 0, Some(RustCallShapeKind::Chained("pool".into()))),
        ("head()\n .len()".to_string(), "len", 0, Some(RustCallShapeKind::Chained("head".into()))),
        ("x()".to_string(), "len", 0, None),
        (long.clone(), long.as_str(), 0, Some(RustCallShapeKind::Bare)),
        (format!(" {long}()"), long.as_str(), 0, Some(RustCallShapeKind::Bare)),
        (format!("{past_limit}()"), past_limit.as_str(), 0, None),
    ] {
        assert_eq!(shape(&source, name, column), expected, "{} {:?}", name.len(), source.get(..40));
    }
}
