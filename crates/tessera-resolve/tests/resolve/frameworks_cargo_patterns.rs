//! The Cargo workspace crate map shared by Rust scope and framework resolution (fork `cargo-workspace.ts` at 4fdda779): member
//! globs matched by a subset of picomatch with `dot: false` and expanded by a 5-level depth-first walk, dot directories and the
//! `target`, `node_modules`, `.git`, `dist` and `build` folders never walked, members de-duplicated after matching,
//! aliases for the hyphen and underscore spellings, and a later crate of the same name replacing an earlier one.
//! Ported from `frameworks.test.ts` 1556–1858 (the four Cargo cases), and the source's own policy branches. The
//! picomatch behaviour is read from the pinned test suite (`micromatch-picomatch`, tag 4.0.7) and its parser at
//! `lib/parse.js`: the cases below are the grammar the workspace members use, each one checked against that source,
//! not the whole suite (no suite-wide parity claim).
//!
//! Each case builds a workspace on disk-equivalent memory, asks the Rust framework for each crate's name through its
//! public `resolve`, and reads back the directories that resolve to their own library. Rust scope uses the same map;
//! `rust_crate_roots` and `workspace_nested` cover crate roots and nested workspaces.
//!
//! Leading `!` (picomatch's whole-pattern negation, `lib/parse.js 457–470, 1056–1062`) is covered below. For such a member the fork's
//! `expandGlobMember` has an empty static prefix, so the walk starts at the root and the negated pattern is matched
//! against every walked path. The fork's Cargo tests do not pin this case; the expectations are the source's answer.
//!
//! Oversize glob members (a fork bug): picomatch 4.0.7 `lib/parse.js` 364–369 throws for input longer
//! than `MAX_LENGTH` (65536 UTF-16 units). Such a glob expands to nothing; other members and resolution continue.
//! Literal members bypass the matcher; supported glob forms within the limit follow the implemented picomatch subset.

use ::resolve_base::context::MemoryContext;
use ::resolve_frameworks::FrameworkRegistry;
use ::resolve_rust_context::RustMemo;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

use crate::frameworks_support::{crate_dir, hand_node, reference, workspace};

/// The confidence the Rust framework gives the crate `name` resolves to, read through its public `resolve`.
fn answer_confidence(ctx: &MemoryContext, name: &str) -> Option<f64> {
    let registry = FrameworkRegistry::default();
    let rust = registry.get("rust")?;
    let r = reference(
        "fn:src/main.rs:main:1",
        name,
        ReferenceKind::Edge(EdgeKind::References),
        Language::Rust,
        "src/main.rs",
        1,
    );
    rust.resolve(&r, ctx, &RustMemo::default()).map(|a| a.confidence)
}

/// `crates/` followed by `n` letters `a` and then `tail`: a member pattern or a directory name under `crates`.
fn a_run(n: usize, tail: &str) -> String {
    format!("crates/{}{tail}", "a".repeat(n))
}

/// The directories among `crates` (each `(directory, package)`) that the workspace's `members` line resolves to their
/// own library, in the order of `crates`.
fn found(members: &str, crates: &[(&str, &str)]) -> Vec<String> {
    let ctx = workspace(members, crates);
    crates
        .iter()
        .filter(|(dir, package)| crate_dir(&ctx, &package.replace('-', "_")).as_deref() == Some(*dir))
        .map(|(dir, _)| dir.to_string())
        .collect()
}

const ALPHABET: [(&str, &str); 4] = [
    ("crates/alpha", "alpha"),
    ("crates/beta", "beta"),
    ("crates/gamma", "gamma"),
    ("crates/alphabet", "alphabet"),
];

pub(crate) const CASES: &[crate::Case] = &[
    ("a_member_of_exactly_the_utf16_limit_resolves_its_matching_crate_at_point_nine_five", || {
        // 7 + 65528 + 1 = 65536 UTF-16 units: at the limit, so the member expands and the directory matches it.
        let member = a_run(65528, "*");
        assert_eq!(member.encode_utf16().count(), 65536);
        let dir = a_run(65528, "b");
        let ctx = workspace(&format!("members = [\"{member}\"]"), &[(dir.as_str(), "limit_crate")]);
        assert_eq!(crate_dir(&ctx, "limit_crate").as_deref(), Some(dir.as_str()));
        assert_eq!(answer_confidence(&ctx, "limit_crate"), Some(0.95));
    }),
    ("a_member_one_unit_over_the_utf16_limit_expands_nothing_and_adds_no_alias", || {
        // 7 + 65529 + 1 = 65537 UTF-16 units: over the limit. The matching directory exists but no alias is made for it.
        let member = a_run(65529, "*");
        assert_eq!(member.encode_utf16().count(), 65537);
        let dir = a_run(65529, "b");
        let ctx = workspace(&format!("members = [\"{member}\"]"), &[(dir.as_str(), "over_crate")]);
        assert_eq!(crate_dir(&ctx, "over_crate"), None);
    }),
    ("an_astral_character_counts_two_utf16_units_so_a_member_of_65536_units_resolves_despite_more_utf8_bytes", || {
        // 7 + 65526 + 2 (the astral `🙂`) + 1 = 65536 UTF-16 units, though its UTF-8 length is longer.
        let member = format!("crates/{}🙂*", "a".repeat(65526));
        assert_eq!(member.encode_utf16().count(), 65536);
        let dir = format!("crates/{}🙂b", "a".repeat(65526));
        let ctx = workspace(&format!("members = [\"{member}\"]"), &[(dir.as_str(), "astral_crate")]);
        assert_eq!(crate_dir(&ctx, "astral_crate").as_deref(), Some(dir.as_str()));
    }),
    ("an_astral_member_with_65537_utf16_units_adds_no_alias_though_it_has_65536_scalars", || {
        // 7 + 65527 + 2 + 1 = 65537 UTF-16 units; the scalar count is 65536, so the limit is the UTF-16 count, not scalars.
        let member = format!("crates/{}🙂*", "a".repeat(65527));
        assert_eq!(member.encode_utf16().count(), 65537);
        assert_eq!(member.chars().count(), 65536);
        let dir = format!("crates/{}🙂b", "a".repeat(65527));
        let ctx = workspace(&format!("members = [\"{member}\"]"), &[(dir.as_str(), "astral_over")]);
        assert_eq!(crate_dir(&ctx, "astral_over"), None);
    }),
    ("valid_oversize_and_valid_members_in_one_workspace_leave_the_valid_ones_resolving", || {
        let over = a_run(65529, "*");
        let over_dir = a_run(65529, "b");
        let ctx = workspace(
            &format!("members = [\"crates/alpha\", \"{over}\", \"crates/beta\"]"),
            &[("crates/alpha", "alpha"), (over_dir.as_str(), "over_crate"), ("crates/beta", "beta")],
        );
        assert_eq!(crate_dir(&ctx, "alpha").as_deref(), Some("crates/alpha"));
        assert_eq!(crate_dir(&ctx, "beta").as_deref(), Some("crates/beta"));
        assert_eq!(crate_dir(&ctx, "over_crate"), None);
    }),
    ("resolution_goes_on_as_usual_after_an_oversize_member_in_the_same_context", || {
        // A fork bug: picomatch 4.0.7 `lib/parse.js` 364–369 throws for a member over `MAX_LENGTH`, and the fork's
        // `expandGlobMember` lets it crash the whole crate map. Tessera skips that member only: the aliases before and after
        // it answer 0.95, it gets none, and the other name branches answer as ever in the same context (rust.ts: a local
        // `src/<name>.rs` module 0.6, a `_handler` function 0.8).
        let over = a_run(65529, "*");
        let over_dir = a_run(65529, "b");
        let mut ctx = workspace(
            &format!("members = [\"crates/alpha\", \"{over}\", \"crates/beta\"]"),
            &[("crates/alpha", "alpha"), (over_dir.as_str(), "over_crate"), ("crates/beta", "beta")],
        );
        ctx.add_disk_file("src/net.rs", "pub fn x() {}\n");
        ctx.add_node(hand_node(NodeKind::Module, "net", "net", "src/net.rs", Language::Rust, 1));
        ctx.add_file("src/handlers/mod.rs", "pub fn user_handler() {}\n");
        ctx.add_node(hand_node(NodeKind::Function, "user_handler", "user_handler", "src/handlers/mod.rs", Language::Rust, 1));
        assert_eq!(answer_confidence(&ctx, "alpha"), Some(0.95));
        assert_eq!(answer_confidence(&ctx, "beta"), Some(0.95));
        assert_eq!(crate_dir(&ctx, "over_crate"), None);
        assert_eq!(answer_confidence(&ctx, "net"), Some(0.6));
        let rust = FrameworkRegistry::default().get("rust").expect("the rust resolver");
        let handler = reference(
            "fn:src/handlers/mod.rs:caller:1",
            "user_handler",
            ReferenceKind::Edge(EdgeKind::References),
            Language::Rust,
            "src/handlers/mod.rs",
            1,
        );
        assert_eq!(rust.resolve(&handler, &ctx, &RustMemo::default()).map(|a| a.confidence), Some(0.8));
    }),
    // `deep/**` walks the sixth level below `deep` and no deeper: the crate at level six is found, level seven is not.
    answers!("a_member_directory_deeper_than_the_walk_bound_is_not_a_crate";
        found(r#"members = ["deep/**"]"#, &[("deep/l1/l2/l3/l4/l5/l6", "deep_six"), ("deep/l1/l2/l3/l4/l5/l6/l7", "deep_seven")]) => ["deep/l1/l2/l3/l4/l5/l6"],
    ),
    ("the_walk_is_depth_first_so_a_nested_crate_is_read_before_a_later_sibling", || {
        // Depth-first: crates/a, crates/a/x, then crates/b. Both `x` and `b` are named `dupe`, so the later one (`b`) wins.
        let crates = [("crates/a/x", "dupe"), ("crates/b", "dupe")];
        let ctx = workspace(r#"members = ["crates/**"]"#, &crates);
        assert_eq!(crate_dir(&ctx, "dupe").as_deref(), Some("crates/b"));
    }),
    ("a_repeated_member_is_expanded_once_in_its_first_position", || {
        // `crates/alpha`, `crates/beta`, then `crates/alpha/` again: the repeat is dropped, so `beta` is the last `dupe`.
        let crates = [("crates/alpha", "dupe"), ("crates/beta", "dupe")];
        let ctx = workspace(r#"members = ["crates/alpha", "crates/beta", "crates/alpha/"]"#, &crates);
        assert_eq!(crate_dir(&ctx, "dupe").as_deref(), Some("crates/beta"));
    }),
    answers!("a_hyphenated_package_is_also_found_by_its_underscore_spelling";
        found(r#"members = ["crates/my-tool"]"#, &[("crates/my-tool", "my-tool")]) => ["crates/my-tool"],
    ),
    answers!("a_dot_directory_is_never_walked_into";
        found(r#"members = ["crates/**"]"#, &[("crates/.cache/inner", "hidden")]) => [],
    ),
    answers!("the_target_node_modules_dist_build_and_git_folders_are_never_members";
        found(r#"members = ["*"]"#, &[("target", "target_crate"), ("node_modules", "node_crate"), ("dist", "dist_crate"), ("build", "build_crate"), (".git", "git_crate"), ("real", "real_crate")]) => ["real"],
    ),
    answers!("a_literal_member_without_a_glob_character_is_itself_and_no_more";
        found(r#"members = ["crates/fixed"]"#, &[("crates/fixed", "fixed_crate"), ("crates/fixed2", "fixed2_crate")]) => ["crates/fixed"],
    ),
    answers!("an_extglob_without_another_glob_character_is_a_literal_member";
        found(r#"members = ["crates/@(alpha|beta)"]"#, &ALPHABET) => [],
    ),
    answers!("a_star_after_an_extglob_makes_it_a_glob";
        found(r#"members = ["crates/@(alpha|beta)*"]"#, &ALPHABET) => ["crates/alpha", "crates/beta", "crates/alphabet"],
    ),
    answers!("a_plus_extglob_followed_by_a_star_is_a_glob";
        found(r#"members = ["crates/+(alpha|beta)*"]"#, &ALPHABET) => ["crates/alpha", "crates/beta", "crates/alphabet"],
    ),
    answers!("a_negated_extglob_excludes_exactly_the_listed_name";
        found(r#"members = ["crates/!(alpha)"]"#, &ALPHABET) => ["crates/beta", "crates/gamma", "crates/alphabet"],
    ),
    answers!("a_star_matches_one_path_segment_only";
        found(r#"members = ["crates/*"]"#, &[("crates/alpha", "alpha"), ("crates/alpha/inner", "alpha_inner")]) => ["crates/alpha"],
    ),
    answers!("a_question_mark_matches_exactly_one_character";
        found(r#"members = ["crates/?eta"]"#, &[("crates/beta", "beta"), ("crates/zeta", "zeta"), ("crates/eta", "eta")]) => ["crates/beta", "crates/zeta"],
    ),
    answers!("a_bracket_set_matches_one_character_of_the_set";
        found(r#"members = ["crates/[ab]*"]"#, &ALPHABET) => ["crates/alpha", "crates/beta", "crates/alphabet"],
    ),
    answers!("a_bracket_range_matches_a_span_of_characters";
        found(r#"members = ["crates/[a-c]*"]"#, &ALPHABET) => ["crates/alpha", "crates/beta", "crates/alphabet"],
    ),
    answers!("a_caret_bracket_is_a_negated_class";
        found(r#"members = ["crates/[^a]*"]"#, &ALPHABET) => ["crates/beta", "crates/gamma"],
    ),
    // picomatch's default for `[!a]` is the class {`!`, `a`} or the literal text `[!a]` (`lib/parse.js` 847–878); only
    // `^` negates a bracket unless the `posix` option is set, and Cargo members set only `dot`.
    answers!("a_bang_inside_a_bracket_is_a_class_member_under_the_defaults_not_a_negation";
        found(r#"members = ["crates/[!a]*"]"#, &ALPHABET) => ["crates/alpha", "crates/alphabet"],
    ),
    // `!crates/alpha` matches every walked path but `crates/alpha` (lib/parse.js 457–470, 1056–1062: `!abc` does not match `abc`), and the
    // walk starts at the root because the member has no static prefix (`expandGlobMember`).
    answers!("a_leading_bang_negates_the_whole_member_and_the_walk_starts_at_the_root";
        found(r#"members = ["!crates/alpha"]"#, &ALPHABET) => ["crates/beta", "crates/gamma", "crates/alphabet"],
    ),
    // lib/parse.js 457–470, 1056–1062: `!!abc` matches `abc`, so `!!crates/alpha` names `crates/alpha` alone.
    answers!("two_leading_bangs_toggle_the_negation_back_to_a_match";
        found(r#"members = ["!!crates/alpha"]"#, &ALPHABET) => ["crates/alpha"],
    ),
    // lib/parse.js 457–470, 1056–1062: `!!!abc` does not match `abc`.
    answers!("three_leading_bangs_negate_again";
        found(r#"members = ["!!!crates/alpha"]"#, &ALPHABET) => ["crates/beta", "crates/gamma", "crates/alphabet"],
    ),
    // lib/parse.js 1056–1062: a non-leading `!` not opening an extglob is literal (`a!!b` matches only `a!!b`).
    // The static prefix stops at the `!`, so the walk starts at `crates`.
    answers!("a_bang_after_the_first_character_is_a_literal_character";
        found(r#"members = ["crates/a!b"]"#, &[("crates/a!b", "bang"), ("crates/alpha", "alpha")]) => ["crates/a!b"],
    ),
    // extglobs.js 35–39 (`!(a)` is every name but `a`) and 120–127 (an extglob with no slash never matches one).
    answers!("a_negated_extglob_as_the_whole_member_matches_every_name_but_its_own_and_not_across_a_slash";
        found(r#"members = ["!(crates)"]"#, &[("crates/alpha", "alpha"), ("other", "other")]) => ["other"],
    ),
    // extglobs.js 50–54: `a!(.)c` does not match `a.c` and matches `abc`.
    answers!("a_negated_extglob_with_a_dot_in_its_body_excludes_the_dotted_name";
        found(r#"members = ["crates/a!(.)c"]"#, &[("crates/a.c", "dotted"), ("crates/abc", "plain")]) => ["crates/abc"],
    ),
    // extglobs.js 59–69 (under `/`, with the crates prefix): `!(*.d).ts` excludes `file.d.ts` and keeps the others.
    answers!("a_negated_extglob_with_a_star_in_its_body_excludes_only_the_body_match";
        found(r#"members = ["crates/!(*.d).ts"]"#, &[("crates/file.ts", "a"), ("crates/file.d.ts", "b"), ("crates/file.dhello.ts", "c"), ("crates/file.d.something.ts", "d")]) => ["crates/file.ts", "crates/file.dhello.ts", "crates/file.d.something.ts"],
    ),
    // extglobs.js 96–97: `c/!(z)/v` does not match `c/z/v` and matches `c/a/v`.
    answers!("a_negated_extglob_inside_a_segmented_member_is_matched_one_segment_at_a_time";
        found(r#"members = ["crates/c/!(z)/v"]"#, &[("crates/c/z/v", "zv"), ("crates/c/a/v", "av")]) => ["crates/c/a/v"],
    ),
    // extglobs.js 99–104: `!(b/a)` matches `a/a` and not `b/a`.
    answers!("a_negated_extglob_whose_body_has_a_slash_matches_across_it";
        found(r#"members = ["crates/!(b/a)"]"#, &[("crates/a/a", "aa"), ("crates/b/a", "ba")]) => ["crates/a/a"],
    ),
    // cargo-workspace.ts 13 (`GLOB_CHARS = /[*?[\]{}!]/`): `@`, `+`, `(` and `|` are not glob characters, so the member
    // is the path itself, as written.
    answers!("a_member_whose_only_special_characters_are_extglob_operators_is_a_literal_directory";
        found(r#"members = ["crates/@(alpha|beta)"]"#, &[("crates/@(alpha|beta)", "literal"), ("crates/alpha", "alpha")]) => ["crates/@(alpha|beta)"],
    ),
    // extglobs.js 18–21: `c!(*)z` matches nothing, and `c!(b*)z` matches `cccz`; by the negation `cbz` (whose middle
    // `b` matches `b*`) is excluded.
    answers!("a_special_character_right_after_an_opening_paren_is_escaped_in_a_negated_extglob";
        found(r#"members = ["crates/c!(*)z"]"#, &[("crates/cbz", "cbz"), ("crates/cccz", "cccz")]) => [],
        found(r#"members = ["crates/c!(b*)z"]"#, &[("crates/cbz", "cbz"), ("crates/cccz", "cccz")]) => ["crates/cccz"],
    ),
    answers!("a_posix_class_is_enabled_by_default";
        found(r#"members = ["crates/[[:lower:]]*"]"#, &[("crates/alpha", "alpha"), ("crates/_x", "_x")]) => ["crates/alpha"],
    ),
    answers!("a_star_run_after_a_letter_is_one_star_not_a_globstar";
        found(r#"members = ["crates/a**"]"#, &[("crates/alpha", "alpha"), ("crates/alpha/inner", "alpha_inner")]) => ["crates/alpha"],
    ),
    answers!("a_globstar_between_segments_matches_zero_or_more_directories";
        found(r#"members = ["crates/**/inner"]"#, &[("crates/inner", "inner_zero"), ("crates/a/inner", "inner_one"), ("crates/a/b/inner", "inner_two")]) => ["crates/inner", "crates/a/inner", "crates/a/b/inner"],
    ),
    answers!("a_brace_list_expands_to_each_name";
        found(r#"members = ["crates/{alpha,beta}"]"#, &ALPHABET) => ["crates/alpha", "crates/beta"],
    ),
    answers!("a_nested_brace_list_expands_recursively";
        found(r#"members = ["crates/{alpha,{beta,gamma}}"]"#, &[("crates/alpha", "alpha"), ("crates/beta", "beta"), ("crates/gamma", "gamma"), ("crates/delta", "delta")]) => ["crates/alpha", "crates/beta", "crates/gamma"],
    ),
    // picomatch treats `{alpha}` with no comma as the literal text (`lib/parse.js` 925).
    answers!("a_single_item_brace_is_literal";
        found(r#"members = ["crates/{alpha}"]"#, &ALPHABET) => [],
    ),
    answers!("an_unbalanced_brace_is_literal";
        found(r#"members = ["crates/{alpha"]"#, &ALPHABET) => [],
    ),
    // Default options: a bracket is the regex class or the literal text, whichever matches (`lib/parse.js` 870–878).
    answers!("an_unescaped_bracket_matches_its_class_and_its_literal_text_by_default";
        found(r#"members = ["crates/[x]"]"#, &[("crates/x", "xonly"), ("crates/[x]", "bracketed")]) => ["crates/x", "crates/[x]"],
    ),
    // The manifest's backslashes are consumed by the TOML string reader: `\\[` in the file is `\[` to the matcher.
    answers!("an_escaped_bracket_is_the_literal_character";
        found(r#"members = ["crates/\\[x\\]"]"#, &[("crates/x", "xonly"), ("crates/[x]", "bracketed")]) => ["crates/[x]"],
    ),
    ("a_member_whose_crate_is_declared_later_overwrites_the_earlier_alias", || {
        let crates = [("crates/first", "shared"), ("crates/second", "shared")];
        let ctx = workspace(r#"members = ["crates/first", "crates/second"]"#, &crates);
        assert_eq!(crate_dir(&ctx, "shared").as_deref(), Some("crates/second"));
    }),
];
