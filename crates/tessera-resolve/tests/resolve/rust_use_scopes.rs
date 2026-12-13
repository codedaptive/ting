//! Where a Rust `use` binds its name, and where a local hides it: a `use` in a block binds the name in that block
//! alone, a nested block's own `use` comes before its function's and its module's, and a parameter, a `let` (after its
//! statement) or a closure's parameter is the local a call reaches, unless a `use` in a block inside it is nearer. A
//! `use` written in a comment or a string binds nothing, and one in a macro's braces at the module's level is the
//! module's (fork `rust-use-scopes.test.ts`, cases from PR #2308).

use std::sync::OnceLock;

use ::shared_model::EdgeKind;
use ::shared_model::NodeKind;

use crate::support::e2e::Graph;

const TAKE: &str = "pub fn take() {}\npub fn noop() {}\n";
const LIB: &str = "pub mod a;\npub mod b;\npub mod c;\npub mod other;\npub mod util;\npub mod real;\npub mod wrong;\npub mod blocks;\npub mod params;\npub mod lets;\npub mod literals;\npub mod macros;\npub mod cfgs;\n";
const BLOCKS: &str = "use crate::a::take;
pub fn outer() { take(); }
pub fn inner() { { use crate::b::take; take(); } }
pub fn sibling() { { use crate::b::take; } { take(); } }
pub fn after() { { use crate::b::take; } take(); }
pub fn two() { use crate::c::take; take(); }
pub fn three() { take(); }
";
const PARAMS: &str = "use crate::util::take;
pub fn root(take: fn()) { take(); }
pub fn body(take: fn()) { use crate::other::take; take(); }
pub fn block(take: fn()) { { use crate::other::take; take(); } }
pub fn closure() { let _ = |take: fn()| take(); }
pub fn nested(take: fn()) { fn inner() { take(); } }
";
const LETS: &str = "use crate::util::take;
use crate::util::noop;
pub fn outer_let() { let take = || {}; take(); }
pub fn initializer() { let take: fn() = { take(); noop }; }
pub fn inner_use() { let take = || {}; { use crate::other::take; take(); } }
pub fn inner_let() { { let take = || {}; take(); } }
pub fn if_let(v: Option<fn()>) { if let Some(take) = v { take(); } }
pub fn after_if_let(v: Option<fn()>) { if let Some(take) = v { } take(); }
pub fn holds_fn() { let take = take; take(); }
pub fn holds_generic() { let take = take::<u8>; take(); }
pub fn holds_path() { let take = crate::other::take; take(); }
";
const LITERALS: &str = "use crate::real::take;
// use crate::wrong::take;
/* use crate::wrong::take; */
const NORMAL: &str = \"use crate::wrong::take; { }\";
const RAW: &str = r##\"use crate::wrong::take; mod fake {\"##;
pub fn call() { take(); }
";
const MACROS: &str = "macro_rules! items { ($($i:item)*) => { $($i)* } }
items! {
    use crate::b::take;
}
pub fn call() { take(); }
pub fn local() { use crate::c::take; take(); }
";
// The braces inside a macro's are its input too: `cfg_if!`'s `use`s are the module's.
const CFGS: &str = "cfg_if::cfg_if! {
    if #[cfg(unix)] {
        use crate::b::take;
    } else {
        use crate::b::take;
    }
}
pub fn call() { take(); }
pub fn local() { use crate::c::take; take(); }
";

fn graph() -> &'static Graph {
    static G: OnceLock<Graph> = OnceLock::new();
    G.get_or_init(|| {
        let mut files = vec![
            (
                "Cargo.toml",
                "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            ("src/lib.rs", LIB),
        ];
        for m in ["a", "b", "c", "other", "util", "real", "wrong"] {
            files.push((Box::leak(format!("src/{m}.rs").into_boxed_str()), TAKE));
        }
        files.extend([
            ("src/blocks.rs", BLOCKS),
            ("src/params.rs", PARAMS),
            ("src/lets.rs", LETS),
            ("src/literals.rs", LITERALS),
            ("src/macros.rs", MACROS),
            ("src/cfgs.rs", CFGS),
        ]);
        Graph::index(&files)
    })
}

/// The files of the functions named `take` that the function `name` in `file` calls.
fn takes(file: &str, name: &str) -> Vec<String> {
    let g = graph();
    let caller = g
        .nodes()
        .iter()
        .find(|n| n.file_path == file && n.name == name && n.kind == NodeKind::Function);
    let id = caller.unwrap_or_else(|| panic!("{file}:{name}")).id.clone();
    let mut out: Vec<String> = g
        .out_of(|n| n.id == id, &[EdgeKind::Calls])
        .into_iter()
        .filter(|(_, t)| t.name == "take")
        .map(|(_, t)| t.file_path.clone())
        .collect();
    out.sort();
    out
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_lets_a_blocks_own_use_win_where_it_is_and_no_further", || {
        assert_eq!(takes("src/blocks.rs", "outer"), ["src/a.rs"]);
        assert_eq!(takes("src/blocks.rs", "inner"), ["src/b.rs"]);
        assert_eq!(takes("src/blocks.rs", "sibling"), ["src/a.rs"]);
        assert_eq!(takes("src/blocks.rs", "after"), ["src/a.rs"]);
        assert_eq!(takes("src/blocks.rs", "two"), ["src/c.rs"]);
        assert_eq!(takes("src/blocks.rs", "three"), ["src/a.rs"]);
    }),
    ("rit_calls_a_parameter_unless_a_use_in_the_body_or_a_block_in_it_is_nearer", || {
        assert!(takes("src/params.rs", "root").is_empty());
        assert_eq!(takes("src/params.rs", "body"), ["src/other.rs"]);
        assert_eq!(takes("src/params.rs", "block"), ["src/other.rs"]);
        assert!(takes("src/params.rs", "closure").is_empty());
        // A nested `fn` sees no parameter of the function around it.
        assert_eq!(takes("src/params.rs", "inner"), ["src/util.rs"]);
    }),
    ("rit_calls_a_let_from_its_statement_on_in_its_own_block", || {
        assert!(takes("src/lets.rs", "outer_let").is_empty());
        assert_eq!(takes("src/lets.rs", "initializer"), ["src/util.rs"]);
        assert_eq!(takes("src/lets.rs", "inner_use"), ["src/other.rs"]);
        assert!(takes("src/lets.rs", "inner_let").is_empty());
        assert!(takes("src/lets.rs", "if_let").is_empty());
        assert_eq!(takes("src/lets.rs", "after_if_let"), ["src/util.rs"]);
    }),
    ("rit_calls_the_function_a_let_holds_by_its_path", || {
        // serde's tests: `let test = test::<i8>; test(…)`.
        assert_eq!(takes("src/lets.rs", "holds_fn"), ["src/util.rs"]);
        assert_eq!(takes("src/lets.rs", "holds_generic"), ["src/util.rs"]);
        assert_eq!(takes("src/lets.rs", "holds_path"), ["src/other.rs"]);
    }),
    ("rit_reads_no_use_in_a_comment_or_a_string", || {
        assert_eq!(takes("src/literals.rs", "call"), ["src/real.rs"]);
    }),
    ("rit_counts_a_use_in_a_macros_braces_at_the_modules_level_for_the_module", || {
        assert_eq!(takes("src/macros.rs", "call"), ["src/b.rs"]);
        assert_eq!(takes("src/macros.rs", "local"), ["src/c.rs"]);
        assert_eq!(takes("src/cfgs.rs", "call"), ["src/b.rs"]);
        assert_eq!(takes("src/cfgs.rs", "local"), ["src/c.rs"]);
    }),
];
