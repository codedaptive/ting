// codechi:test zut
//! The Rust framework's Cargo member globs, family by family, for the forms `frameworks_cargo_patterns` does not hold:
//! nested and adjacent extglobs, groups and alternation, a star in a group, regex `+`, capture, backreference,
//! lookaround and word boundary, quotes and escapes, brace ranges, empty braces, a trailing slash, malformed input,
//! UTF-16 (a non-BMP character in a directory name), the static prefix and the dot-walk boundary. A few positive and
//! negative names per family, not a suite.
//!
//! Each expectation is picomatch 4.0.7's answer with `{ dot: false }` (the oracle is
//! the fork's own picomatch in `node_modules/picomatch`, run 2026-11-04 as
//! `pm(member, { dot: false })(path)`; the cited value is beside each case), combined with the fork's walk
//! (`cargo-workspace.ts`: the static prefix, the five-level depth-first walk, `SKIP_DIRS`, dot directories never walked,
//! lines 192–221). A walked path never ends in `/`. The manifest's backslashes are consumed by its string reader
//! (`extractQuotedValues`): `\\x` in the file is `\x` to the matcher.

use crate::frameworks_support::{crate_dir, workspace};

/// The directories among `crates` (each `(directory, package)`) that the `members` line resolves to their own library,
/// in the order of `crates`. Package names are lower-case letters only, the names the module branch reads.
fn found(members: &str, crates: &[(&str, &str)]) -> Vec<String> {
    let ctx = workspace(members, crates);
    crates
        .iter()
        .filter(|(dir, package)| crate_dir(&ctx, package).as_deref() == Some(*dir))
        .map(|(dir, _)| dir.to_string())
        .collect()
}

const FOUR: [(&str, &str); 4] = [
    ("crates/alpha", "alpha"),
    ("crates/beta", "beta"),
    ("crates/gamma", "gamma"),
    ("crates/alphabet", "alphabet"),
];

#[test]
fn a_nested_extglob_inside_a_negation_excludes_what_the_inner_one_matches() {
    // oracle `crates/!(+(a)lpha)`: alpha=false aalpha=false beta=true alphabet=true
    let crates = [("crates/alpha", "alpha"), ("crates/aalpha", "aalpha"), ("crates/beta", "beta"), ("crates/alphabet", "alphabet")];
    assert_eq!(found(r#"members = ["crates/!(+(a)lpha)"]"#, &crates), ["crates/beta", "crates/alphabet"]);
}

#[test]
fn a_nested_extglob_alternation_matches_each_inner_branch() {
    // oracle `crates/@(al@(pha|phabet))*`: alpha=true alphabet=true beta=false alp=false
    let crates = [("crates/alpha", "alpha"), ("crates/alphabet", "alphabet"), ("crates/beta", "beta"), ("crates/alp", "alp")];
    assert_eq!(found(r#"members = ["crates/@(al@(pha|phabet))*"]"#, &crates), ["crates/alpha", "crates/alphabet"]);
}

#[test]
fn adjacent_extglobs_each_match_their_own_part() {
    // oracle `crates/@(alp|bet)@(ha|a)*`: alpha=true beta=true alpa=true betha=true gamma=false alphabet=true
    let crates = [
        ("crates/alpha", "alpha"),
        ("crates/beta", "beta"),
        ("crates/alpa", "alpa"),
        ("crates/betha", "betha"),
        ("crates/gamma", "gamma"),
    ];
    assert_eq!(
        found(r#"members = ["crates/@(alp|bet)@(ha|a)*"]"#, &crates),
        ["crates/alpha", "crates/beta", "crates/alpa", "crates/betha"]
    );
}

#[test]
fn adjacent_negated_extglobs_are_isolated_from_each_other() {
    // oracle `crates/!(alpha)!(beta)`: alpha=false beta=true gamma=true alphabeta=false
    let crates = [("crates/alpha", "alpha"), ("crates/beta", "beta"), ("crates/gamma", "gamma"), ("crates/alphabeta", "alphabeta")];
    assert_eq!(found(r#"members = ["crates/!(alpha)!(beta)"]"#, &crates), ["crates/beta", "crates/gamma"]);
}

#[test]
fn a_plain_group_is_an_alternation_and_never_its_literal_text() {
    // oracle `crates/(alpha|beta)*`: alpha=true beta=true gamma=false alphabet=true "(alpha|beta)"=false
    let mut crates = FOUR.to_vec();
    crates.push(("crates/(alpha|beta)", "literal"));
    assert_eq!(
        found(r#"members = ["crates/(alpha|beta)*"]"#, &crates),
        ["crates/alpha", "crates/beta", "crates/alphabet"]
    );
}

#[test]
fn a_star_inside_a_group_matches_within_its_branch() {
    // oracle `crates/@(al*|ga*)`: alpha=true gamma=true beta=false alphabet=true
    assert_eq!(found(r#"members = ["crates/@(al*|ga*)"]"#, &FOUR), ["crates/alpha", "crates/gamma", "crates/alphabet"]);
}

#[test]
fn a_regex_plus_after_a_letter_is_a_literal_plus() {
    // oracle `crates/a+*`: "a+"=true "a+b"=true aa=false alpha=false
    let crates = [("crates/a+", "aplus"), ("crates/a+b", "aplusb"), ("crates/aa", "aa"), ("crates/alpha", "alpha")];
    assert_eq!(found(r#"members = ["crates/a+*"]"#, &crates), ["crates/a+", "crates/a+b"]);
}

#[test]
fn a_capture_group_and_its_backreference_match_the_repeat() {
    // oracle `crates/(a)\1*`: aa=true aab=true a1=false a=false
    let crates = [("crates/aa", "aa"), ("crates/aab", "aab"), ("crates/a1", "aone"), ("crates/a", "single")];
    assert_eq!(found(r#"members = ["crates/(a)\\1*"]"#, &crates), ["crates/aa", "crates/aab"]);
}

#[test]
fn a_lookahead_group_gates_the_rest_of_the_segment() {
    // oracle `crates/(?=alpha)*`: alpha=true alphabet=true beta=false; `crates/(?!alpha)*`: alpha=false beta=true
    assert_eq!(found(r#"members = ["crates/(?=alpha)*"]"#, &FOUR), ["crates/alpha", "crates/alphabet"]);
    let pair = [("crates/alpha", "alpha"), ("crates/beta", "beta")];
    assert_eq!(found(r#"members = ["crates/(?!alpha)*"]"#, &pair), ["crates/beta"]);
}

#[test]
fn an_escaped_b_is_a_word_boundary() {
    // oracle `crates/\balpha*`: alpha=true balpha=false
    let crates = [("crates/alpha", "alpha"), ("crates/balpha", "balpha")];
    assert_eq!(found(r#"members = ["crates/\\balpha*"]"#, &crates), ["crates/alpha"]);
}

#[test]
fn single_quotes_in_a_member_are_literal_characters() {
    // oracle `crates/'alpha'*`: alpha=false "'alpha'"=true "'alpha'x"=true
    let crates = [("crates/alpha", "alpha"), ("crates/'alpha'", "quoted"), ("crates/'alpha'x", "quotedx")];
    assert_eq!(found(r#"members = ["crates/'alpha'*"]"#, &crates), ["crates/'alpha'", "crates/'alpha'x"]);
}

#[test]
fn double_quotes_in_a_member_are_dropped_and_the_star_then_needs_a_character() {
    // oracle `crates/"alpha"*` (regex `crates\/alpha(?!\.)(?=.)[^/]*?`): alpha=false alphabet=true
    let crates = [("crates/alpha", "alpha"), ("crates/alphabet", "alphabet")];
    assert_eq!(found(r#"members = ["crates/\"alpha\"*"]"#, &crates), ["crates/alphabet"]);
}

#[test]
fn an_escaped_star_is_a_literal_star_and_an_escaped_letter_is_the_letter() {
    // oracle `crates/\*`: "*"=true alpha=false; `crates/al\pha*`: alpha=true alphabet=true beta=false gamma=false
    let star = [("crates/*", "star"), ("crates/alpha", "alpha")];
    assert_eq!(found(r#"members = ["crates/\\*"]"#, &star), ["crates/*"]);
    assert_eq!(found(r#"members = ["crates/al\\pha*"]"#, &FOUR), ["crates/alpha", "crates/alphabet"]);
}

#[test]
fn a_brace_range_is_a_character_range_and_never_its_literal_text() {
    // oracle `crates/{a..c}*` (regex `crates\/[a-c][^/]*?`): alpha=true beta=true gamma=false alphabet=true "{a..c}"=false
    let mut crates = FOUR.to_vec();
    crates.push(("crates/{a..c}", "literal"));
    assert_eq!(
        found(r#"members = ["crates/{a..c}*"]"#, &crates),
        ["crates/alpha", "crates/beta", "crates/alphabet"]
    );
}

#[test]
fn empty_braces_are_their_literal_text() {
    // oracle `crates/alpha{}`: alpha=false "alpha{}"=true
    let crates = [("crates/alpha", "alpha"), ("crates/alpha{}", "braced")];
    assert_eq!(found(r#"members = ["crates/alpha{}"]"#, &crates), ["crates/alpha{}"]);
}

#[test]
fn a_trailing_slash_after_a_glob_matches_no_walked_directory() {
    // oracle `crates/*/`: alpha=false "alpha/"=true; a walked path never ends in `/` (cargo-workspace.ts 210). The same
    // workspace without the slash (`crates/*`: alpha=true) is the control.
    assert!(found(r#"members = ["crates/*/"]"#, &FOUR).is_empty());
    assert_eq!(found(r#"members = ["crates/*"]"#, &FOUR), ["crates/alpha", "crates/beta", "crates/gamma", "crates/alphabet"]);
}

#[test]
fn an_unclosed_bracket_is_its_literal_text() {
    // oracle `crates/[alpha`: "[alpha"=true alpha=false a=false
    let crates = [("crates/[alpha", "bracket"), ("crates/alpha", "alpha"), ("crates/a", "single")];
    assert_eq!(found(r#"members = ["crates/[alpha"]"#, &crates), ["crates/[alpha"]);
}

#[test]
fn an_unclosed_paren_is_a_literal_paren_before_the_star() {
    // oracle `crates/(alpha*`: "(alpha"=true "(alphabet"=true alpha=false; `crates/@(alpha*` drops the `@`:
    // "(alpha"=true "@(alphax"=false alpha=false
    let crates = [("crates/(alpha", "paren"), ("crates/(alphabet", "parenb"), ("crates/alpha", "alpha")];
    assert_eq!(found(r#"members = ["crates/(alpha*"]"#, &crates), ["crates/(alpha", "crates/(alphabet"]);
    let at = [("crates/(alpha", "paren"), ("crates/@(alphax", "atparen"), ("crates/alpha", "alpha")];
    assert_eq!(found(r#"members = ["crates/@(alpha*"]"#, &at), ["crates/(alpha"]);
}

#[test]
fn an_unclosed_brace_matches_only_the_member_written_as_a_path() {
    // oracle `crates/{alpha*` (regex `$^`, so only picomatch's whole-input equality): "{alpha*"=true "{alphax"=false
    // alpha=false
    let crates = [("crates/{alpha*", "literal"), ("crates/{alphax", "bracex"), ("crates/alpha", "alpha")];
    assert_eq!(found(r#"members = ["crates/{alpha*"]"#, &crates), ["crates/{alpha*"]);
}

#[test]
fn a_question_mark_is_one_utf16_unit_so_a_non_bmp_character_takes_two() {
    // oracle `crates/??x`: "🙂x"=true ax=false; `crates/?x`: "🙂x"=false ax=true
    let crates = [("crates/🙂x", "smile"), ("crates/ax", "ax")];
    assert_eq!(found(r#"members = ["crates/??x"]"#, &crates), ["crates/🙂x"]);
    assert_eq!(found(r#"members = ["crates/?x"]"#, &crates), ["crates/ax"]);
}

#[test]
fn a_bracket_holding_a_non_bmp_character_does_not_match_it_and_a_star_does() {
    // oracle `crates/[🙂]x`: "🙂x"=false; `crates/🙂*`: "🙂x"=true x=false
    let crates = [("crates/🙂x", "smile"), ("crates/x", "plain")];
    assert!(found(r#"members = ["crates/[🙂]x"]"#, &crates).is_empty());
    assert_eq!(found(r#"members = ["crates/🙂*"]"#, &crates), ["crates/🙂x"]);
}

#[test]
fn a_glob_after_the_static_prefix_reaches_a_nested_member() {
    // oracle `crates/al*/inner`: "alpha/inner"=true alpha=false "beta/inner"=false
    let crates = [("crates/alpha/inner", "inner"), ("crates/alpha", "alpha"), ("crates/beta/inner", "binner")];
    assert_eq!(found(r#"members = ["crates/al*/inner"]"#, &crates), ["crates/alpha/inner"]);
}

#[test]
fn a_glob_in_the_first_segment_has_no_static_prefix_and_walks_from_the_root() {
    // oracle `cr*/alpha`: "crates/alpha"=true "crates/beta"=false; prefix "" walks the root (cargo-workspace.ts 219).
    let crates = [("crates/alpha", "alpha"), ("crates/beta", "beta")];
    assert_eq!(found(r#"members = ["cr*/alpha"]"#, &crates), ["crates/alpha"]);
}

#[test]
fn a_dot_directory_is_never_walked_even_when_the_member_names_it() {
    // oracle `crates/.*`: ".hidden"=true alpha=false; the walk skips a child starting with `.` (cargo-workspace.ts 209),
    // so it is never matched. `crates/*`: ".hidden"=false "a.b"=true.
    let crates = [("crates/.hidden", "hidden"), ("crates/a.b", "dotted"), ("crates/alpha", "alpha")];
    assert!(found(r#"members = ["crates/.*"]"#, &crates).is_empty());
    assert_eq!(found(r#"members = ["crates/*"]"#, &crates), ["crates/a.b", "crates/alpha"]);
}
