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

pub(crate) const CASES: &[crate::Case] = &[
    // oracle `crates/!(+(a)lpha)`: alpha=false aalpha=false beta=true alphabet=true
    answers!("a_nested_extglob_inside_a_negation_excludes_what_the_inner_one_matches";
        found(r#"members = ["crates/!(+(a)lpha)"]"#, &[("crates/alpha", "alpha"), ("crates/aalpha", "aalpha"), ("crates/beta", "beta"), ("crates/alphabet", "alphabet")]) => ["crates/beta", "crates/alphabet"],
    ),
    // oracle `crates/@(al@(pha|phabet))*`: alpha=true alphabet=true beta=false alp=false
    answers!("a_nested_extglob_alternation_matches_each_inner_branch";
        found(r#"members = ["crates/@(al@(pha|phabet))*"]"#, &[("crates/alpha", "alpha"), ("crates/alphabet", "alphabet"), ("crates/beta", "beta"), ("crates/alp", "alp")]) => ["crates/alpha", "crates/alphabet"],
    ),
    // oracle `crates/@(alp|bet)@(ha|a)*`: alpha=true beta=true alpa=true betha=true gamma=false alphabet=true
    answers!("adjacent_extglobs_each_match_their_own_part";
        found(r#"members = ["crates/@(alp|bet)@(ha|a)*"]"#, &[("crates/alpha", "alpha"), ("crates/beta", "beta"), ("crates/alpa", "alpa"), ("crates/betha", "betha"), ("crates/gamma", "gamma")]) => ["crates/alpha", "crates/beta", "crates/alpa", "crates/betha"],
    ),
    // oracle `crates/!(alpha)!(beta)`: alpha=false beta=true gamma=true alphabeta=false
    answers!("adjacent_negated_extglobs_are_isolated_from_each_other";
        found(r#"members = ["crates/!(alpha)!(beta)"]"#, &[("crates/alpha", "alpha"), ("crates/beta", "beta"), ("crates/gamma", "gamma"), ("crates/alphabeta", "alphabeta")]) => ["crates/beta", "crates/gamma"],
    ),
    ("a_plain_group_is_an_alternation_and_never_its_literal_text", || {
        // oracle `crates/(alpha|beta)*`: alpha=true beta=true gamma=false alphabet=true "(alpha|beta)"=false
        let mut crates = FOUR.to_vec();
        crates.push(("crates/(alpha|beta)", "literal"));
        assert_eq!(
            found(r#"members = ["crates/(alpha|beta)*"]"#, &crates),
            ["crates/alpha", "crates/beta", "crates/alphabet"]
        );
    }),
    // oracle `crates/@(al*|ga*)`: alpha=true gamma=true beta=false alphabet=true
    answers!("a_star_inside_a_group_matches_within_its_branch";
        found(r#"members = ["crates/@(al*|ga*)"]"#, &FOUR) => ["crates/alpha", "crates/gamma", "crates/alphabet"],
    ),
    // oracle `crates/a+*`: "a+"=true "a+b"=true aa=false alpha=false
    answers!("a_regex_plus_after_a_letter_is_a_literal_plus";
        found(r#"members = ["crates/a+*"]"#, &[("crates/a+", "aplus"), ("crates/a+b", "aplusb"), ("crates/aa", "aa"), ("crates/alpha", "alpha")]) => ["crates/a+", "crates/a+b"],
    ),
    // oracle `crates/(a)\1*`: aa=true aab=true a1=false a=false
    answers!("a_capture_group_and_its_backreference_match_the_repeat";
        found(r#"members = ["crates/(a)\\1*"]"#, &[("crates/aa", "aa"), ("crates/aab", "aab"), ("crates/a1", "aone"), ("crates/a", "single")]) => ["crates/aa", "crates/aab"],
    ),
    // oracle `crates/(?=alpha)*`: alpha=true alphabet=true beta=false; `crates/(?!alpha)*`: alpha=false beta=true
    answers!("a_lookahead_group_gates_the_rest_of_the_segment";
        found(r#"members = ["crates/(?=alpha)*"]"#, &FOUR) => ["crates/alpha", "crates/alphabet"],
        found(r#"members = ["crates/(?!alpha)*"]"#, &[("crates/alpha", "alpha"), ("crates/beta", "beta")]) => ["crates/beta"],
    ),
    // oracle `crates/\balpha*`: alpha=true balpha=false
    answers!("an_escaped_b_is_a_word_boundary";
        found(r#"members = ["crates/\\balpha*"]"#, &[("crates/alpha", "alpha"), ("crates/balpha", "balpha")]) => ["crates/alpha"],
    ),
    // oracle `crates/'alpha'*`: alpha=false "'alpha'"=true "'alpha'x"=true
    answers!("single_quotes_in_a_member_are_literal_characters";
        found(r#"members = ["crates/'alpha'*"]"#, &[("crates/alpha", "alpha"), ("crates/'alpha'", "quoted"), ("crates/'alpha'x", "quotedx")]) => ["crates/'alpha'", "crates/'alpha'x"],
    ),
    // oracle `crates/"alpha"*` (regex `crates\/alpha(?!\.)(?=.)[^/]*?`): alpha=false alphabet=true
    answers!("double_quotes_in_a_member_are_dropped_and_the_star_then_needs_a_character";
        found(r#"members = ["crates/\"alpha\"*"]"#, &[("crates/alpha", "alpha"), ("crates/alphabet", "alphabet")]) => ["crates/alphabet"],
    ),
    // oracle `crates/\*`: "*"=true alpha=false; `crates/al\pha*`: alpha=true alphabet=true beta=false gamma=false
    answers!("an_escaped_star_is_a_literal_star_and_an_escaped_letter_is_the_letter";
        found(r#"members = ["crates/\\*"]"#, &[("crates/*", "star"), ("crates/alpha", "alpha")]) => ["crates/*"],
        found(r#"members = ["crates/al\\pha*"]"#, &FOUR) => ["crates/alpha", "crates/alphabet"],
    ),
    ("a_brace_range_is_a_character_range_and_never_its_literal_text", || {
        // oracle `crates/{a..c}*` (regex `crates\/[a-c][^/]*?`): alpha=true beta=true gamma=false alphabet=true "{a..c}"=false
        let mut crates = FOUR.to_vec();
        crates.push(("crates/{a..c}", "literal"));
        assert_eq!(
            found(r#"members = ["crates/{a..c}*"]"#, &crates),
            ["crates/alpha", "crates/beta", "crates/alphabet"]
        );
    }),
    // oracle `crates/alpha{}`: alpha=false "alpha{}"=true
    answers!("empty_braces_are_their_literal_text";
        found(r#"members = ["crates/alpha{}"]"#, &[("crates/alpha", "alpha"), ("crates/alpha{}", "braced")]) => ["crates/alpha{}"],
    ),
    // oracle `crates/*/`: alpha=false "alpha/"=true; a walked path never ends in `/` (cargo-workspace.ts 210). The same
    // workspace without the slash (`crates/*`: alpha=true) is the control.
    answers!("a_trailing_slash_after_a_glob_matches_no_walked_directory";
        found(r#"members = ["crates/*/"]"#, &FOUR) => [],
        found(r#"members = ["crates/*"]"#, &FOUR) => ["crates/alpha", "crates/beta", "crates/gamma", "crates/alphabet"],
    ),
    // oracle `crates/[alpha`: "[alpha"=true alpha=false a=false
    answers!("an_unclosed_bracket_is_its_literal_text";
        found(r#"members = ["crates/[alpha"]"#, &[("crates/[alpha", "bracket"), ("crates/alpha", "alpha"), ("crates/a", "single")]) => ["crates/[alpha"],
    ),
    // oracle `crates/(alpha*`: "(alpha"=true "(alphabet"=true alpha=false; `crates/@(alpha*` drops the `@`:
    // "(alpha"=true "@(alphax"=false alpha=false
    answers!("an_unclosed_paren_is_a_literal_paren_before_the_star";
        found(r#"members = ["crates/(alpha*"]"#, &[("crates/(alpha", "paren"), ("crates/(alphabet", "parenb"), ("crates/alpha", "alpha")]) => ["crates/(alpha", "crates/(alphabet"],
        found(r#"members = ["crates/@(alpha*"]"#, &[("crates/(alpha", "paren"), ("crates/@(alphax", "atparen"), ("crates/alpha", "alpha")]) => ["crates/(alpha"],
    ),
    // oracle `crates/{alpha*` (regex `$^`, so only picomatch's whole-input equality): "{alpha*"=true "{alphax"=false
    // alpha=false
    answers!("an_unclosed_brace_matches_only_the_member_written_as_a_path";
        found(r#"members = ["crates/{alpha*"]"#, &[("crates/{alpha*", "literal"), ("crates/{alphax", "bracex"), ("crates/alpha", "alpha")]) => ["crates/{alpha*"],
    ),
    // oracle `crates/??x`: "🙂x"=true ax=false; `crates/?x`: "🙂x"=false ax=true
    answers!("a_question_mark_is_one_utf16_unit_so_a_non_bmp_character_takes_two";
        found(r#"members = ["crates/??x"]"#, &[("crates/🙂x", "smile"), ("crates/ax", "ax")]) => ["crates/🙂x"],
        found(r#"members = ["crates/?x"]"#, &[("crates/🙂x", "smile"), ("crates/ax", "ax")]) => ["crates/ax"],
    ),
    // oracle `crates/[🙂]x`: "🙂x"=false; `crates/🙂*`: "🙂x"=true x=false
    answers!("a_bracket_holding_a_non_bmp_character_does_not_match_it_and_a_star_does";
        found(r#"members = ["crates/[🙂]x"]"#, &[("crates/🙂x", "smile"), ("crates/x", "plain")]) => [],
        found(r#"members = ["crates/🙂*"]"#, &[("crates/🙂x", "smile"), ("crates/x", "plain")]) => ["crates/🙂x"],
    ),
    // oracle `crates/al*/inner`: "alpha/inner"=true alpha=false "beta/inner"=false
    answers!("a_glob_after_the_static_prefix_reaches_a_nested_member";
        found(r#"members = ["crates/al*/inner"]"#, &[("crates/alpha/inner", "inner"), ("crates/alpha", "alpha"), ("crates/beta/inner", "binner")]) => ["crates/alpha/inner"],
    ),
    // oracle `cr*/alpha`: "crates/alpha"=true "crates/beta"=false; prefix "" walks the root (cargo-workspace.ts 219).
    answers!("a_glob_in_the_first_segment_has_no_static_prefix_and_walks_from_the_root";
        found(r#"members = ["cr*/alpha"]"#, &[("crates/alpha", "alpha"), ("crates/beta", "beta")]) => ["crates/alpha"],
    ),
    // oracle `crates/.*`: ".hidden"=true alpha=false; the walk skips a child starting with `.` (cargo-workspace.ts 209),
    // so it is never matched. `crates/*`: ".hidden"=false "a.b"=true.
    answers!("a_dot_directory_is_never_walked_even_when_the_member_names_it";
        found(r#"members = ["crates/.*"]"#, &[("crates/.hidden", "hidden"), ("crates/a.b", "dotted"), ("crates/alpha", "alpha")]) => [],
        found(r#"members = ["crates/*"]"#, &[("crates/.hidden", "hidden"), ("crates/a.b", "dotted"), ("crates/alpha", "alpha")]) => ["crates/a.b", "crates/alpha"],
    ),
];
