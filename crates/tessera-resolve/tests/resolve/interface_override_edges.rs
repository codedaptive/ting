//! Store-backed pass coverage (4fdda779, callback-synthesizer.ts:1798-1921).

use crate::interface_fixture::{e, n, run};
use ::resolve_synthesis::{synth_passes, synthesize_callback_edges};
use ::resolve_synthesis_graph::StoreSynthesisGraph;
use ::resolve_base::store_context::StoreContext;
use ::resolve_base::test_support::TempStore;
use ::shared_model::{EdgeKind, FileRecord, Language, NodeKind, Provenance};
use ::store::StoreBatch;
use std::collections::BTreeSet;

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_go_structural_implements_and_interface_dispatch", || {
        let temp = TempStore::new("go-structural-interface");
        let files = ["chi.go", "mux.go", "middleware/wrap_writer.go"].map(|path| FileRecord {
            path: path.into(),
            content_hash: "fixture".into(),
            language: Language::Go,
            size: 0,
            modified_at: 0,
            indexed_at: 0,
            node_count: 0,
            errors: None,
            generated: None,
        });
        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        for (id, kind, file, line) in [
            ("Router", NodeKind::Interface, "chi.go", 68),
            ("Routes", NodeKind::Interface, "chi.go", 121),
            ("Mux", NodeKind::Struct, "mux.go", 21),
            ("WrapResponseWriter", NodeKind::Interface, "middleware/wrap_writer.go", 48),
            ("basicWriter", NodeKind::Struct, "middleware/wrap_writer.go", 74),
            ("flushWriter", NodeKind::Struct, "middleware/wrap_writer.go", 151),
        ] {
            let mut node = n(id, kind, id, line);
            node.language = Language::Go;
            node.file_path = file.into();
            node.qualified_name = id.into();
            nodes.push(node);
        }
        for (owner, name, file, line, signature) in [
            ("Router", "Use", "chi.go", 73, "(middlewares ...func(http.Handler) http.Handler)"),
            ("Router", "Get", "chi.go", 101, "(pattern string, h http.HandlerFunc)"),
            ("Routes", "Routes", "chi.go", 123, "() []Route"),
            ("Routes", "Middlewares", "chi.go", 126, "() Middlewares"),
            ("Routes", "Match", "chi.go", 131, "(rctx *Context, method, path string) bool"),
            ("Routes", "Find", "chi.go", 135, "(rctx *Context, method, path string) string"),
            ("Mux", "Use", "mux.go", 100, "(middlewares ...func(http.Handler) http.Handler)"),
            ("Mux", "Get", "mux.go", 155, "(pattern string, handlerFn http.HandlerFunc)"),
            ("Mux", "Routes", "mux.go", 358, "() []Route"),
            ("Mux", "Middlewares", "mux.go", 363, "() Middlewares"),
            ("Mux", "Match", "mux.go", 373, "(rctx *Context, method, path string) bool"),
            ("Mux", "Find", "mux.go", 382, "(rctx *Context, method, path string) string"),
            ("WrapResponseWriter", "Status", "middleware/wrap_writer.go", 52, "() int"),
            ("WrapResponseWriter", "BytesWritten", "middleware/wrap_writer.go", 54, "() int"),
            ("basicWriter", "Status", "middleware/wrap_writer.go", 130, "() int"),
            ("basicWriter", "BytesWritten", "middleware/wrap_writer.go", 134, "() int"),
            ("basicWriter", "Flush", "middleware/wrap_writer.go", 150, "()"),
            ("flushWriter", "Flush", "middleware/wrap_writer.go", 155, "()"),
        ] {
            let id = format!("{owner}::{name}");
            let mut method = n(&id, NodeKind::Method, name, line);
            method.language = Language::Go;
            method.file_path = file.into();
            method.qualified_name = id.clone();
            method.signature = Some(signature.into());
            nodes.push(method);
            edges.push(e(owner, &id, EdgeKind::Contains));
        }
        edges.extend([
            e("Router", "Routes", EdgeKind::Extends),
            e("flushWriter", "basicWriter", EdgeKind::Extends),
        ]);
        for (file, declarations) in [
            ("chi.go", vec![(1, "package chi"), (2, "import \"net/http\""), (68, "type Router interface {"), (70, "Routes"), (117, "}"), (121, "type Routes interface {"), (136, "}")]),
            ("mux.go", vec![(1, "package chi"), (2, "import \"net/http\""), (21, "type Mux struct {}")]),
            ("middleware/wrap_writer.go", vec![(1, "package middleware"), (48, "type WrapResponseWriter interface {"), (55, "}"), (74, "type basicWriter struct {}"), (151, "type flushWriter struct {"), (152, "basicWriter"), (153, "}")]),
        ] {
            let mut lines = vec![String::new(); 400];
            for (line, text) in declarations {
                lines[line - 1] = text.into();
            }
            for method in nodes.iter().filter(|node| node.kind == NodeKind::Method && node.file_path == file) {
                let (owner, name) = method.qualified_name.split_once("::").unwrap();
                let signature = method.signature.as_ref().unwrap();
                lines[usize::try_from(method.start_line).unwrap() - 1] = if matches!(owner, "Router" | "Routes" | "WrapResponseWriter") {
                    format!("{name}{signature}")
                } else {
                    format!("func (r *{owner}) {name}{signature} {{ panic(\"fixture\") }}")
                };
            }
            temp.write(file, &lines.join("\n"));
        }
        temp.store.write_batch(&StoreBatch { nodes: &nodes, edges: &edges, files: &files, ..StoreBatch::default() }).unwrap();
        let graph = StoreSynthesisGraph::new(&temp.store);
        let ctx = StoreContext::new(&temp.store, &temp.root());
        let result = synthesize_callback_edges(&graph, &ctx, synth_passes());
        assert!(graph.take_error().is_none());

        for (kind, synthesized_by, expected) in [
            (EdgeKind::Implements, "go-implements", BTreeSet::from([
                ("Mux", "Router"), ("Mux", "Routes"),
                ("basicWriter", "WrapResponseWriter"), ("flushWriter", "WrapResponseWriter"),
            ])),
            (EdgeKind::Calls, "interface-impl", BTreeSet::from([
                ("Router::Use", "Mux::Use"), ("Router::Get", "Mux::Get"),
                ("Routes::Routes", "Mux::Routes"), ("Routes::Middlewares", "Mux::Middlewares"),
                ("Routes::Match", "Mux::Match"), ("Routes::Find", "Mux::Find"),
                ("WrapResponseWriter::Status", "basicWriter::Status"),
                ("WrapResponseWriter::BytesWritten", "basicWriter::BytesWritten"),
            ])),
        ] {
            let actual: BTreeSet<_> = result.iter().filter(|edge| {
                edge.kind == kind && edge.metadata.as_ref().and_then(|m| m.get("synthesizedBy")).and_then(|v| v.as_str()) == Some(synthesized_by)
            }).map(|edge| (edge.source.as_str(), edge.target.as_str())).collect();
            assert_eq!(actual, expected, "{synthesized_by} pairs");
        }
        for (source, target, line, metadata) in [
            ("Mux", "Router", 21, r#"{"synthesizedBy":"go-implements","via":"Router","registeredAt":"mux.go:21"}"#),
            ("Routes::Match", "Mux::Match", 131, r#"{"synthesizedBy":"interface-impl","via":"Match","registeredAt":"mux.go:373"}"#),
        ] {
            let edge = result.iter().find(|edge| edge.source == source && edge.target == target).unwrap();
            assert_eq!(edge.line, Some(line));
            assert_eq!(edge.provenance, Some(Provenance::Heuristic));
            assert_eq!(serde_json::to_string(edge.metadata.as_ref().unwrap()).unwrap(), metadata);
        }
    }),
    ("rit_class_struct_and_union_walk_in_that_order_and_use_base_to_impl_edges", || {
        let mut nodes = vec![
            n("base", NodeKind::Interface, "Base", 1),
            n("bm", NodeKind::Method, "go", 3),
        ];
        let mut edges = vec![e("base", "bm", EdgeKind::Contains)];
        for (id, method, kind) in [
            ("z", "zm", NodeKind::Class),
            ("y", "ym", NodeKind::Struct),
            ("x", "xm", NodeKind::Union),
        ] {
            nodes.extend([n(id, kind, id, 1), n(method, NodeKind::Method, "go", 8)]);
            edges.extend([
                e(id, "base", EdgeKind::Implements),
                e(id, method, EdgeKind::Contains),
            ]);
        }
        for node in &mut nodes {
            node.language = Language::Rust;
        }
        let result = run(&nodes, &edges);
        assert_eq!(
            result
                .iter()
                .map(|edge| (edge.source.as_str(), edge.target.as_str()))
                .collect::<Vec<_>>(),
            [("bm", "zm"), ("bm", "ym"), ("bm", "xm")]
        );
        assert_eq!(result[0].kind, EdgeKind::Calls);
        assert_eq!(result[0].line, Some(3));
        assert_eq!(result[0].column, None);
        assert_eq!(result[0].provenance, Some(Provenance::Heuristic));
        assert_eq!(
            serde_json::to_string(result[0].metadata.as_ref().unwrap()).unwrap(),
            r#"{"synthesizedBy":"interface-impl","via":"go","registeredAt":"zm.swift:8"}"#
        );
    }),
    ("rit_swift_protocol_extensions_link_to_class_and_struct_implementors", || {
        let nodes = [
            n("p", NodeKind::Interface, "Drawable", 1),
            n("ext", NodeKind::Class, "Drawable", 4),
            n("default", NodeKind::Method, "draw", 6),
            n("circle", NodeKind::Class, "Circle", 1),
            n("cm", NodeKind::Method, "draw", 2),
            n("square", NodeKind::Struct, "Square", 1),
            n("sm", NodeKind::Method, "draw", 2),
        ];
        let edges = [
            e("ext", "default", EdgeKind::Contains),
            e("circle", "cm", EdgeKind::Contains),
            e("square", "sm", EdgeKind::Contains),
            e("circle", "p", EdgeKind::Implements),
            e("square", "p", EdgeKind::Implements),
        ];
        let result = run(&nodes, &edges);
        assert_eq!(
            result
                .iter()
                .map(|edge| (edge.source.as_str(), edge.target.as_str()))
                .collect::<Vec<_>>(),
            [("default", "cm"), ("default", "sm")]
        );
    }),
];
