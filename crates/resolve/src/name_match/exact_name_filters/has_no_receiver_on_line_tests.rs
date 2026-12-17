// codechi:test rit
//! Fork `hasNoReceiverOnLine` / `readNoReceiverOnLine` (`name-matcher.ts:8828-8851`).

use super::has_no_receiver_on_line::has_no_receiver_on_line;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

fn no_receiver(line: &str, name: &str, column: u32) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.cs", &format!("// first\n{line}\n"));
    let mut r = uref("caller", name, EdgeKind::Calls.into(), "a.cs", Language::Csharp, 2);
    r.column = column;
    has_no_receiver_on_line(&r, &ctx, &ExactNameMemo::default())
}

#[test]
fn csharp_name_at_its_column_without_a_dot_has_no_receiver() {
    assert!(no_receiver("    Helper();", "Helper", 4));
    assert!(!no_receiver("    other.Helper();", "Helper", 10));
    assert!(!no_receiver("    other. Helper();", "Helper", 11));
}

#[test]
fn csharp_column_at_the_name_end_or_elsewhere_finds_the_call() {
    // The column after the name (8846).
    assert!(!no_receiver("x.Helper()", "Helper", 8));
    // Neither: the first `name(` not inside a longer name (8847), case aside.
    assert!(no_receiver("var a = MyHelper(); helper ();", "Helper", 0));
    assert!(!no_receiver("var a = b.HELPER(1);", "Helper", 0));
}

#[test]
fn zut_csharp_unicode_lowercase_matches_at_the_column() {
    assert!(no_receiver("äRGER();", "Ärger", 0));
}

#[test]
fn zut_csharp_lowercase_expansion_uses_lowered_index_on_original_line() {
    // The fork finds index 4 in the lowered line, then slices the original at 4.
    assert!(no_receiver("İx.Helper()", "Helper", 3));
}

#[test]
fn zut_csharp_cut_inside_a_surrogate_pair_keeps_the_high_surrogate() {
    // Lowered, the name starts at UTF-16 index 3 in "i̇.\u{10428}()". The fork
    // slices the original there, retaining "İ." and a lone high surrogate, not a trailing dot.
    assert!(no_receiver("İ.\u{10400}()", "\u{10400}", 2));
}

#[test]
fn zut_csharp_call_search_start_is_a_utf16_index() {
    // The call starts at UTF-16 index 2, not byte index 3, leaving `é.` before it.
    assert!(!no_receiver("é.Helper();", "Helper", 0));
}

#[test]
fn zut_csharp_column_after_a_non_ascii_name_steps_back_utf16_units() {
    // Subtracting five UTF-16 units finds the dotted name, not the earlier bare call.
    assert!(!no_receiver("Ärger(); x.Ärger()", "Ärger", 16));
}

#[test]
fn zut_csharp_column_inside_a_surrogate_pair_does_not_match() {
    // Column 3 splits the pair, so searching finds the name after `x.` instead.
    assert!(!no_receiver("x.\u{10400}()", "\u{10400}", 3));
}

#[test]
fn zut_csharp_dot_followed_by_bom_has_a_receiver() {
    assert!(!no_receiver("x.\u{FEFF}Helper();", "Helper", 3));
}

#[test]
fn zut_csharp_dot_followed_by_next_line_has_no_receiver() {
    assert!(no_receiver("x.\u{85}Helper();", "Helper", 3));
}

#[test]
fn zut_csharp_call_search_accepts_bom_before_parenthesis() {
    assert!(no_receiver("a = Helper\u{FEFF}();", "Helper", 0));
}

#[test]
fn zut_csharp_call_search_rejects_next_line_before_parenthesis() {
    assert!(!no_receiver("a = Helper\u{85}();", "Helper", 0));
}

#[test]
fn zut_csharp_lowercase_does_not_case_fold_sharp_s() {
    assert!(!no_receiver("STRASSE();", "Straße", 0));
}

#[test]
fn zut_csharp_unicode_lowercase_match_behind_dot_has_a_receiver() {
    // Column 11 is the dotted `äRGER`; ASCII lowering misses it there and finds the bare `Ärger(` at 0 instead.
    assert!(!no_receiver("Ärger(); x.äRGER();", "Ärger", 11));
}

#[test]
fn csharp_name_missing_from_its_line_is_a_chain_link() {
    assert!(!no_receiver("    .Select(x)", "Helper", 4));
}

#[test]
fn csharp_unreadable_line_counts_as_no_receiver() {
    let r = uref("caller", "Helper", EdgeKind::Calls.into(), "missing.cs", Language::Csharp, 2);
    assert!(has_no_receiver_on_line(&r, &MemoryContext::default(), &ExactNameMemo::default()));
}

#[test]
fn csharp_receiver_answer_is_kept_per_site() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.cs", "other.Helper();\n");
    let mut r = uref("caller", "Helper", EdgeKind::Calls.into(), "a.cs", Language::Csharp, 1);
    r.column = 6;
    let memo = ExactNameMemo::default();
    assert!(!has_no_receiver_on_line(&r, &ctx, &memo));
    memo.files.lock().unwrap().clear();
    ctx.add_file("a.cs", "Helper();\n");
    assert!(!has_no_receiver_on_line(&r, &ctx, &memo));
}
