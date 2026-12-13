//! Fork rust-typed-receivers.test.ts (f2b04c92): a Rust method call on a declared local or parameter is a method of the
//! type that name is declared with where the call is. Fixture copied from the fork's `beforeAll` (one project, same
//! file names and line numbers). Case map (fork `it` number, line):
//! 1 match arm variant (626) · 2 &/Box/Rc/Arc (632) · 3 path type and let value (639) · 4 use-named type (645) ·
//! 5 trait impl in scope (650) · 6 impl/dyn Trait (654) · 7 Self (658) · 8 external type (662) · 9 shadowed binding (666) ·
//! 10 name-strategy fallback (670): ported further down (the `u3_` tests after the note in this file) ·
//! 11 struct variant literal (677) · 12 type alias impl (681) · 13 impl over trait declaration (688) ·
//! 14 one type among path names (692) · 15 trait hands call on (696) · 16 Arc-held Pin-only method (700) ·
//! 17 impl on Arc before held (704) · 18 Rc downcast (708) · 19 use in calling block (712) ·
//! 20 impl for reference (717).

use crate::support::e2e::Graph;

include!("../fixtures/rust/typed_receivers.rs");

// fork :670-675 (case 10): shared method routing covers an unread free-function initializer and an outside trait.
// Both assertion groups below check the targets written by the fork.

pub(crate) const CASES: &[crate::Case] = &[
    // slow: a cold index of the whole fork-wide FILES fixture, on purpose: its namesake and trait decoys in other modules
    // are what the match arm must tell apart, so the index is not shared or trimmed.
    // fork :626-630: `Commands::Build(opts)` holds an `Overrides<BuildArgs>`, whatever else has a `build`.
    graph_case!("rit_match_arm_variant_holds_the_method_of_the_type_it_holds", FILES;
        calls_at("src/cli.rs", "dispatch") => ["src/cli.rs@17", "src/overrides.rs@8"],
    ),
    // fork :632-637.
    graph_case!("rit_reaches_what_ref_box_rc_and_arc_hold", FILES;
        calls_at("src/start.rs", "shared") => ["src/server.rs@8"],
        calls_at("src/start.rs", "boxed") => ["src/work.rs@4"],
        calls_at("src/start.rs", "counted") => ["src/work.rs@4"],
        calls_at("src/start.rs", "borrowed") => ["src/server.rs@8"],
    ),
    // fork :639-643.
    graph_case!("rit_reads_a_type_written_through_a_path_or_the_value_a_let_is_built_from", FILES;
        calls_at("src/start.rs", "pathed") => ["src/work.rs@4"],
        calls_at("src/start.rs", "built") => ["src/server.rs@4", "src/server.rs@8"],
        calls_at("src/start.rs", "annotated") => ["src/server.rs@4", "src/server.rs@8"],
    ),
    // fork :645-648.
    graph_case!("rit_is_the_method_of_the_type_the_files_use_names_among_types_sharing_its_name", FILES;
        calls_at("src/use_app.rs", "read") => ["src/app/config.rs@4"],
        calls_at("src/use_net.rs", "read") => ["src/net/config.rs@4"],
    ),
    // fork :650-652.
    graph_case!("rit_is_the_impl_of_the_trait_in_scope_then_the_traits_provided_method", FILES;
        calls_at("src/canvas.rs", "show") => ["src/render.rs@4", "src/widget.rs@11"],
    ),
    // fork :654-656.
    graph_case!("rit_is_the_traits_method_through_impl_trait_dyn_trait_and_box_dyn_trait", FILES;
        calls_at("src/canvas.rs", "paint_all") => ["src/render.rs@4"],
    ),
    // fork :658-660.
    graph_case!("rit_is_the_impls_own_types_method_through_self", FILES;
        calls_at("src/settings.rs", "merge") => ["src/settings.rs@4"],
    ),
    // fork :662-664: `std::fs::File` has no project method, whatever namesake the project declares.
    graph_case!("rit_is_no_project_method_for_a_type_from_outside_the_project", FILES;
        calls_at("src/disk.rs", "persist") => [],
    ),
    ("rit_never_takes_the_type_of_a_declaration_an_inner_binding_shadows", || {
        // fork :666-668: `if let Some(srv) = spare()` shadows the parameter `srv: Server`.
        let g = Graph::index(FILES);
        let calls = g.calls_at("src/shadow.rs", "shadowed");
        assert!(
            !calls.iter().any(|t| t.starts_with("src/server.rs")),
            "{calls:?}"
        );
    }),
    // fork :670-675, first group: `let e = engine(); e.ignite();`; no declaration writes the type.
    graph_case!("rit_u3_a_value_built_by_a_free_function_takes_the_method_its_name_strategy_finds", FILES;
        calls_at("src/fallback.rs", "go") => ["src/fallback.rs@4", "src/fallback.rs@7"],
    ),
    // fork :670-675, second group: a `Box<dyn netlib::Runtime>` is any implementation's, the project's among them.
    graph_case!("rit_u3_a_value_known_only_by_an_outside_trait_takes_the_project_implementation", FILES;
        calls_at("src/complete.rs", "check") => ["src/complete.rs@4", "src/complete.rs@7"],
    ),
    // fork :677-679: `result = Outcome::Ignore { note: None }` then `result.escalate(..)`.
    graph_case!("rit_is_the_enum_method_for_a_value_a_struct_variant_literal_builds", FILES;
        calls_at("src/runner.rs", "decide") => ["src/runner.rs@7"],
    ),
    // fork :681-686: `TypedStatement` is `Statement<u32>`; a generic enum's variant holds `Statement<T>`.
    graph_case!("rit_is_the_method_an_impl_of_a_type_alias_declares_by_the_aliases_name", FILES;
        calls_at("src/ast.rs", "visit") => ["src/ast.rs@9"],
        calls_at("src/ast.rs", "typed") => ["src/ast.rs@21"],
    ),
    // fork :688-690.
    graph_case!("rit_is_the_impls_method_not_the_declaration_of_a_trait_sharing_the_types_name", FILES;
        calls_at("src/http.rs", "fetch") => ["src/http.rs@10", "src/http.rs@4"],
    ),
    ("rit_is_the_method_of_the_one_type_among_those_the_path_may_name_that_has_it", || {
        // fork :692-694: `Arc::new(Semaphore::new())` with `use crate::sync::Semaphore` (the `pub use` of semaphore.rs).
        let g = Graph::index(FILES);
        assert!(
            g.calls_at("src/use_sync.rs", "take")
                .contains(&"src/sync/semaphore.rs@8".to_string()),
            "{:?}",
            g.calls_at("src/use_sync.rs", "take")
        );
    }),
    // fork :696-698: `listener: TcpListener` (external) has no project method.
    graph_case!("rit_is_no_project_traits_method_that_hands_the_call_on_to_the_outside_types_own", FILES;
        calls_at("src/serve.rs", "addr") => [],
    ),
    // fork :700-702: `once.set` on `Arc<SetOnce>` and the `SetOnce::new` the `Arc::new` argument calls.
    graph_case!("rit_reaches_through_an_arc_a_method_only_pin_has_of_its_own", FILES;
        calls_at("src/once.rs", "fill") => ["src/once.rs@10", "src/once.rs@6"],
    ),
    // fork :704-706: `impl Schedule for Arc<Handle>` (line 10) before `Handle::spawn` (line 14).
    graph_case!("rit_is_a_project_impl_on_the_arc_itself_before_what_the_arc_holds", FILES;
        calls_at("src/sched.rs", "run") => ["src/sched.rs@10", "src/sched.rs@14"],
    ),
    // fork :708-710.
    graph_case!("rit_reaches_the_held_types_downcast_through_an_rc", FILES;
        calls_at("src/form.rs", "get") => ["src/form.rs@5"],
    ),
    // fork :712-715: each `use` sits inside its own function body.
    graph_case!("rit_is_the_type_a_use_in_the_calling_block_names", FILES;
        calls_at("src/flags.rs", "context") => ["src/flags.rs@3"],
        calls_at("src/flags.rs", "field") => ["src/flags.rs@7"],
    ),
    // fork :717-720.
    graph_case!("rit_is_the_impl_for_a_reference_on_a_reference_and_for_a_value_on_a_value", FILES;
        calls_at("src/doc_use.rs", "by_ref") => ["src/doc.rs@12"],
        calls_at("src/doc_use.rs", "by_value") => ["src/doc.rs@6"],
    ),
];
