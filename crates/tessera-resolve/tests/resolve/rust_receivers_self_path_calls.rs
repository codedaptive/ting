//! Fork rust-self-path-calls.test.ts (f2b04c92): a Rust `Self::x(...)` call is `x` of the type `Self` is where it is
//! written: `Self::new(..)` in `impl Error` is `Error::new`, `Self::Text(..)` in `impl Message` its variant, and in a
//! trait's own body the trait's method. `Self` as `Box<T>` names no project type, and a trait impl's `local_addr`
//! reaches the type's own inherent `local_addr`, never the outside type's std method. Fixture as in the fork's
//! `beforeAll`; the fork's `callsFrom(file, fn, line?)` is `Graph::calls_at` or `Graph::calls_at_start`.

use crate::support::e2e::Graph;

include!("../fixtures/rust/self_path_calls.rs");

pub(crate) const CASES: &[crate::Case] = &[
    // fork :184-189: `Self::new(1)` in `Error::io` (error.rs:6); `Self::current()` in `reload` (workspace.rs:4);
    // the recursion `Self::depth(n - 1)` in the type's own impl (workspace.rs:12).
    graph_case!("rit_a_self_path_call_is_the_impl_types_own_function_whatever_else_shares_its_name", FILES;
        calls_at("src/error.rs", "io") => ["src/error.rs@6"],
        calls_at("src/workspace.rs", "reload") => ["src/workspace.rs@4"],
        calls_at("src/workspace.rs", "depth") => ["src/workspace.rs@12"],
    ),
    // fork :191-193: `Self::Text(s.to_string())` in `Message::text` (message.rs:2).
    graph_case!("rit_a_self_path_call_is_its_variant_for_a_tuple_variant_built_through_self", FILES;
        calls_at("src/message.rs", "text") => ["src/message.rs@2"],
    ),
    // fork :195-198: `Self::new()` in `impl Store for Config` is `Config::new` (config.rs:6); `Self::open()` in the
    // trait's provided `open_default` is the trait's own `open` (store.rs:2).
    graph_case!("rit_a_self_path_call_is_the_types_own_in_a_trait_impl_and_the_traits_in_the_traits_own_body", FILES;
        calls_at("src/config.rs", "open") => ["src/config.rs@6"],
        calls_at("src/store.rs", "open_default") => ["src/store.rs@2"],
    ),
    ("rit_a_self_path_call_is_never_another_types_that_shares_the_traits_name", || {
        // fork :200-202: `Self::new(T::parse())` on `Box<T>` names Box's `new`, not `parser.rs`'s `Parser::new`.
        let g = Graph::index(FILES);
        let in_parser: Vec<String> = g
            .calls_at("src/parse.rs", "parse")
            .into_iter()
            .filter(|t| t.starts_with("src/parser.rs"))
            .collect();
        assert_eq!(in_parser, Vec::<String>::new());
    }),
    // fork :204-208: the trait impl's `local_addr` (listener.rs:14) calls the type's own `local_addr` (line 8), and
    // `bound.rs`'s impl (line 8) names std's, so nothing.
    graph_case!("rit_a_self_path_call_is_the_types_own_function_first_never_the_trait_method_it_is_written_in", FILES;
        calls_at_start("src/listener.rs", "local_addr", 14) => ["src/listener.rs@8"],
        calls_at_start("src/bound.rs", "local_addr", 8) => [],
    ),
];
