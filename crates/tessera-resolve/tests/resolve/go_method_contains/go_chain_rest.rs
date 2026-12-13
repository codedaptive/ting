use super::Indexed;
use shared_model::EdgeKind;

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_go_chain_rest", || {
        let cases = [
            // fork name-matcher.ts:20972-20977,32891-32906
            (
                "typed factory return",
                "package pkg\ntype HeaderRouter map[string][]int\nfunc RouteHeaders() HeaderRouter { return nil }\nfunc (hr HeaderRouter) Route(h string) HeaderRouter { return hr }\ntype Other struct{}\nfunc (o Other) Route(h string) {}\nfunc Use() { RouteHeaders().Route(\"x\") }\n",
                7, "Route", Some(("HeaderRouter::Route", Some(0.85))), false,
            ),
            // fork name-matcher.ts:20972-20977,32891-32906
            (
                "variadic factory",
                "package pkg\ntype Middlewares []func(int) int\nfunc Chain(ms ...func(int) int) Middlewares { return ms }\nfunc (m Middlewares) Handler(h int) int { return h }\ntype Other struct{}\nfunc (o Other) Handler(h int) int { return h }\nfunc Use(f func(int) int) { Chain(f).Handler(1) }\n",
                7, "Handler", Some(("Middlewares::Handler", Some(0.85))), false,
            ),
            // fork name-matcher.ts:20972-20977,32891-32906
            (
                "pointer factory return",
                "package pkg\ntype Mux struct{}\nfunc NewRouter() *Mux { return &Mux{} }\nfunc (mx *Mux) With(f int) *Mux { return mx }\ntype Other struct{}\nfunc (o Other) With(f int) {}\nfunc Use() { NewRouter().With(1) }\n",
                7, "With", Some(("Mux::With", Some(0.85))), false,
            ),
            // fork name-matcher.ts:20978-20994
            (
                "function value fallback",
                "package pkg\ntype Engine struct{}\nfunc (e *Engine) Serve() {}\nvar engine = func() *Engine { return &Engine{} }\nfunc Use() { engine().Serve() }\n",
                5, "Serve", Some(("Engine::Serve", None)), false,
            ),
            // fork name-matcher.ts:26063-26068,26627-26641
            (
                "asserted first link",
                "package pkg\ntype T struct{ y any }\nfunc (t *T) Get() *T { return t }\ntype U struct{}\nfunc (u *U) Get() {}\nfunc Use(x any) { x.(*T).Get().y.(*U).Get() }\n",
                6, "Get", Some(("T::Get", Some(0.9))), true,
            ),
            // fork name-matcher.ts:26063-26068
            (
                "outside asserted type",
                "package pkg\nimport \"net/http\"\ntype Local struct{}\nfunc (l *Local) Flush() {}\nfunc Use(x any) { x.(http.Flusher).Flush() }\n",
                5, "Flush", None, false,
            ),
            // fork name-matcher.ts:26888-26917
            (
                "indexed first link",
                "package pkg\ntype T struct{ ys []*U }\nfunc (t *T) Get() *T { return t }\ntype U struct{}\nfunc (u *U) Get() {}\nfunc Use(xs []*T) { xs[0].Get().ys[1].Get() }\n",
                6, "Get", Some(("T::Get", Some(0.9))), true,
            ),
            // fork name-matcher.ts:26888-26917
            (
                "indexed simple",
                "package pkg\ntype Store struct{}\nfunc (s *Store) Exec() {}\ntype Local struct{}\nfunc (l *Local) Exec() {}\nfunc Use(xs []*Store) { xs[0].Exec() }\n",
                6, "Exec", Some(("Store::Exec", Some(0.9))), false,
            ),
        ];
        let mut report = Vec::new();
        let mut failures = 0;
        for (row, source, line, method, expected, repeated) in cases {
            let index = Indexed::new(row, &[("go.mod", "module example.com/pkg\n"), ("pkg.go", source)]);
            let edges = index.outgoing("pkg.go", "Use", EdgeKind::Calls);
            let actual: Vec<_> = edges
                .iter()
                .filter(|(edge, node)| edge.line == Some(line) && node.name == method)
                .map(|(edge, node)| {
                    (
                        node.qualified_name.clone(),
                        edge.metadata.as_ref().and_then(|m| m.get("confidence")).cloned(),
                        edge.metadata.as_ref().and_then(|m| m.get("resolvedBy")).cloned(),
                    )
                })
                .collect();
            let matches = match expected {
                None => actual.is_empty(),
                Some((target, confidence)) => {
                    !actual.is_empty()
                        && (repeated || actual.len() == 1)
                        && actual.iter().all(|(name, found_confidence, resolved_by)| {
                            name == target
                                && confidence.map_or(true, |value| {
                                    *found_confidence == Some(serde_json::json!(value))
                                        && *resolved_by == Some(serde_json::json!("instance-method"))
                                })
                        })
                }
            };
            if matches {
                report.push(format!("PASS {row}"));
            } else {
                failures += 1;
                report.push(format!("FAIL {row}: expected {expected:?} (repeated: {repeated}), got {actual:?}"));
            }
        }
        assert_eq!(failures, 0, "{}", report.join("\n"));
    }),
];
