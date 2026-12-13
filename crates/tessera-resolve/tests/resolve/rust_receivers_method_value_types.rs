//! Fork rust-method-value-types.test.ts (f2b04c92): a Rust local bound to a method call's value has the type the method it
//! reaches returns, read from that method's signature, so a call on the local reaches that type's method. `?` takes
//! the `Ok` type out of a returned `Result`; `.await` hands out an `async fn`'s return type or an `impl Future`'s
//! `Output`; a turbofish gives the method's own type parameter; a trait's provided method returning `Self` is the
//! receiver's own type. Fixture as in the fork's `beforeAll`. The fork's `callsFrom` is `Graph::calls_at`. All ten fork
//! cases are ported.

use crate::support::e2e::Graph;

include!("../fixtures/rust/method_value_types.rs");

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_local_has_the_type_a_builder_chains_last_method_returns", || {
        // fork :290-297: `server.run()` is `Server::run` (net.rs:20), not `Decoy::run` (app.rs:29) or `Other::run` (other.rs:4).
        let g = Graph::index(FILES);
        let calls = g.calls_at("src/app.rs", "start");
        assert!(calls.contains(&"src/net.rs@20".to_string()), "{calls:?}");
        assert!(!calls.contains(&"src/app.rs@29".to_string()), "{calls:?}");
        assert!(!calls.contains(&"src/other.rs@4".to_string()), "{calls:?}");
    }),
    // fork :299-301: `let s = cfg.load()?;` gives `Settings`, so `s.apply()` is `Settings::apply` (net.rs:47).
    graph_case!("rit_a_local_has_the_type_that_takes_out_of_a_returned_result", FILES;
        calls_at("src/app.rs", "setup") => ["src/net.rs@39", "src/net.rs@47"],
    ),
    // fork :303-305: `c.connect().await` is `Conn`, so `conn.send()` is `Conn::send` (net.rs:64).
    graph_case!("rit_a_local_has_the_type_an_awaited_async_fn_returns", FILES;
        calls_at("src/app.rs", "talk") => ["src/net.rs@53", "src/net.rs@64"],
    ),
    // fork :307-309: `c.fetch().await` on `impl Future<Output = Conn>` is `Conn`.
    graph_case!("rit_a_local_has_the_output_of_an_awaited_impl_future", FILES;
        calls_at("src/app.rs", "fetched") => ["src/net.rs@56", "src/net.rs@64"],
    ),
    // fork :311-313: `let st = self.state();` (`fn state(&self) -> State`), so `st.advance()` is `State::advance`.
    graph_case!("rit_a_local_has_the_type_a_self_method_returns", FILES;
        calls_at("src/net.rs", "tick") => ["src/net.rs@21", "src/net.rs@33"],
    ),
    ("rit_a_local_has_the_type_the_calls_turbofish_gives_the_methods_own_type_parameter", || {
        // fork :315-322: `arg.get::<Completer>()` gives `Option<&Completer>`, so `completer.complete_at()` is
        // `Completer::complete_at` (ext.rs:8), not `Decoy::complete_at` (app.rs:32). The extractor writes the turbofish
        // call's `refName` as `arg.get::<crate::ext::Completer>`, which the strategy reads.
        let g = Graph::index(FILES);
        let calls = g.calls_at("src/app.rs", "complete");
        assert!(calls.contains(&"src/ext.rs@8".to_string()), "{calls:?}");
        assert!(!calls.contains(&"src/app.rs@32".to_string()), "{calls:?}");
    }),
    // fork :324-327: `build<W: WriteColor>(..) -> Standard<W>`, so `printer.sink()` is `Standard::sink` (printer.rs:8).
    graph_case!("rit_a_local_has_the_type_the_return_types_head_names_whatever_generic_it_carries", FILES;
        calls_at("src/app.rs", "print") => ["src/printer.rs@14", "src/printer.rs@8"],
    ),
    // fork :329-331: `w.configured()` (a provided `-> Self` method of `Configure`) is a `Widget`, so `w2.draw()` is
    // `Widget::draw` (widget.rs:15).
    graph_case!("rit_a_local_has_the_receivers_own_type_where_a_trait_provided_method_returns_self", FILES;
        calls_at("src/app.rs", "show") => ["src/widget.rs@15", "src/widget.rs@2"],
    ),
    // fork :334-337: `codec.encode(Frame)` is the `Encoder<Frame>` impl (codec.rs:9); `encode(String::new())` the
    // `Encoder<String>` one (codec.rs:13).
    graph_case!("rit_a_call_on_a_type_with_two_impls_of_one_trait_is_the_impl_whose_trait_argument_is_the_arguments_type", FILES;
        calls_at("src/app.rs", "encode_frame") => ["src/codec.rs@13", "src/codec.rs@9"],
    ),
];
