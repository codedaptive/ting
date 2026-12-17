// codechi:test rit
//! Kernel-oracle drift tests for Rust call names and positions.

mod integration {
    use super::super::read_rust_macro_calls;
    use ::shared::{EdgeKind, Language, ReferenceKind};

    fn assert_r2_oracle_with_omissions(source: &str, omitted: &[&str]) {
        let macro_source = format!("fn f() {{ m!({source}); }}");
        let kernel_source = format!("fn f() {{    {source}; }}");
        let mut actual: Vec<_> = read_rust_macro_calls(&macro_source)
            .into_iter()
            .map(|call| (call.name, call.line, call.column))
            .collect();
        let mut expected: Vec<_> = crate::extract_file("t.rs", &kernel_source, Language::Rust)
            .unwrap_or_else(|error| panic!("kernel could not parse {source}: {error}"))
            .unresolved_references
            .into_iter()
            .filter(|reference| reference.reference_kind == ReferenceKind::Edge(EdgeKind::Calls))
            .map(|reference| (reference.reference_name, reference.line, reference.column))
            .collect();
        actual.sort();
        expected.sort();
        let removed: Vec<_> = expected
            .iter()
            .filter(|(name, _, _)| omitted.contains(&name.as_str()))
            .map(|(name, _, _)| name.as_str())
            .collect();
        assert_eq!(removed, omitted, "kernel names: {source}");
        expected.retain(|(name, _, _)| !omitted.contains(&name.as_str()));
        assert_eq!(actual, expected, "source: {source}");
    }

    fn assert_r2_oracle(source: &str) {
        assert_r2_oracle_with_omissions(source, &[]);
    }

    #[test]
    fn pattern_bindings_regression_oracle() {
        let failures: Vec<_> = [
            "for P(x) in v() { g(x) }",
            "v.map(|Wrap(x)| x)",
            "fn g(Wrap(x): Wrap) {}",
        ]
        .into_iter()
        .filter(|source| std::panic::catch_unwind(|| assert_r2_oracle(source)).is_err())
        .collect();
        assert!(failures.is_empty(), "oracle mismatches: {failures:?}");
    }

    #[test]
    fn macro_calls_match_kernel_r2_fn_statements() {
        for (source, omitted) in [
            // The kernel names bare Fn calls; the reader omits them.
            (
                "Fn(u8); FnMut(u8); FnOnce(u8)",
                &["Fn", "FnMut", "FnOnce"][..],
            ),
            ("x + custom::Fn(1)", &[]),
            ("&custom::Fn(1)", &[]),
            ("S { f: custom::Fn(1) }", &[]),
        ] {
            assert_r2_oracle_with_omissions(source, omitted);
        }
    }

    #[test]
    fn macro_calls_match_kernel_r2_box_dyn_fn() {
        assert_r2_oracle("Box::new(x) as Box<dyn Fn(u8)>");
    }

    #[test]
    fn macro_calls_match_kernel_r2_dyn_fnmut_reference() {
        assert_r2_oracle("where_(f) as &dyn FnMut(u8)");
    }

    #[test]
    fn macro_calls_match_kernel_r2_qualified_match_pattern() {
        assert_r2_oracle("match v { Self::V(x) => f(x), _ => g() }");
    }

    #[test]
    fn macro_calls_match_kernel_r2_qualified_if_let_pattern() {
        assert_r2_oracle("if let Self::V(x) = e() { l(x) }");
    }

    #[test]
    fn macro_calls_match_kernel_r2_block_arm_without_comma() {
        assert_r2_oracle("match v { A => {} B(x) => f(x) }");
    }

    #[test]
    fn macro_calls_match_kernel_names_and_positions_for_clean_expressions() {
        for expression in [
            "f()",
            "::f()",
            "::std::f()",
            "x.0.1.m()",
            "f::<{ g() }>()",
            "custom::Fn()",
            "Self::V(x) == y",
            "Some(x) | y",
            "a::b::f()",
            "Vec::<u8>::with_capacity(1)",
            "a::<u8>::b::<u16>()",
            "Self::f()",
            "super::f()",
            "crate::f()",
            "x.m()",
            "x.m::<u8>()",
            "self.m()",
            "self.f.m()",
            "x.a.b.m()",
            "x.0.m()",
            "x.a.b().m()",
            "self.store().put().get()",
            "Foo::new().add(p).build().unwrap()",
            "f().m()",
            "x[0].m()",
            "(a).m()",
            "x?.m()",
            "x.await.m()",
            "A::B.m()",
            "f(g(h()))",
            "Some(1)",
            "\"literal\".len()",
            "r#\"literal\"#.len()",
            "b\"literal\".len()",
            "'x'.is_ascii()",
            "42.to_string()",
            "true.then()",
            "false.then()",
            "x.a.b.c.d.e.f.g.h.i.j.k.l.m.n.o.p.last()",
            "x.a.b.c.d.e.f.g.h.i.j.k.l.m.n.o.p.q.last()",
        ] {
            let macro_source = format!("fn f() {{ m!({expression}); }}");
            let kernel_source = format!("fn f() {{    {expression}; }}");
            let mut actual: Vec<_> = read_rust_macro_calls(&macro_source)
                .into_iter()
                .map(|call| (call.name, call.line, call.column))
                .collect();
            let mut expected: Vec<_> = crate::extract_file("t.rs", &kernel_source, Language::Rust)
                .unwrap_or_else(|error| panic!("kernel could not parse {expression}: {error}"))
                .unresolved_references
                .into_iter()
                .filter(|reference| {
                    reference.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
                })
                .map(|reference| (reference.reference_name, reference.line, reference.column))
                .collect();
            actual.sort();
            expected.sort();
            assert_eq!(actual, expected, "expression: {expression}");
        }
    }
}
