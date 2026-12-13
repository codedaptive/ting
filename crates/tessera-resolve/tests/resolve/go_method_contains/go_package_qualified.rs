//! Imported Go package members resolve across package directories.

use super::Indexed;
use shared_model::EdgeKind;

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_go_package_qualified_resolves_through_the_import", || {
        let index = Indexed::new(
            "go-package-qualified",
            &[
                ("go.mod", "module github.com/go-chi/chi/v5\n"),
                ("chi.go", "package chi\nfunc NewRouter() *Mux { return &Mux{} }\n"),
                ("mux.go", "package chi\ntype Mux struct{}\n"),
                (
                    "_examples/versions/data/article.go",
                    "package data\ntype Article struct { ID string }\n",
                ),
                (
                    "_examples/versions/presenter/v1/article.go",
                    r#"package v1
import "github.com/go-chi/chi/v5/_examples/versions/data"
type Article struct { *data.Article; Data map[string]bool }
func NewArticleResponse(article *data.Article) *Article { return &Article{Article: article} }
"#,
                ),
                (
                    "_examples/versions/main.go",
                    r#"package main
import (
    "github.com/go-chi/chi/v5"
    "github.com/go-chi/chi/v5/_examples/versions/data"
)
func main() { chi.NewRouter() }
func listArticles() { _ = &data.Article{ID: "1"} }
"#,
                ),
            ],
        );

        let main = "_examples/versions/main.go";
        let presenter = "_examples/versions/presenter/v1/article.go";
        let data = "_examples/versions/data/article.go";
        let cases = [
            ("calls", main, "main", EdgeKind::Calls, "chi.go", "NewRouter", "chi.NewRouter"),
            ("instantiates", main, "listArticles", EdgeKind::Instantiates, data, "Article", "data.Article"),
            ("references", presenter, "NewArticleResponse", EdgeKind::References, data, "Article", "Article"),
            ("extends", presenter, "Article", EdgeKind::Extends, data, "Article", "Article"),
        ];
        let mut report = Vec::new();
        let mut failures = 0;
        for (row, source_file, source, kind, target_file, target, ref_name) in cases {
            let target = index.named(target_file, target);
            let edges = index.outgoing(source_file, source, kind);
            let found = edges.iter().any(|(edge, node)| {
                node.id == target.id
                    && edge.metadata.as_ref().is_some_and(|metadata| {
                        metadata.get("resolvedBy") == Some(&serde_json::json!("import"))
                            && metadata.get("confidence") == Some(&serde_json::json!(0.9))
                            && metadata.get("refName") == Some(&serde_json::json!(ref_name))
                    })
            });
            if found {
                report.push(format!("PASS {row}"));
            } else {
                failures += 1;
                report.push(format!("FAIL {row}: expected target {} with import, 0.9, {ref_name}; edges: {edges:?}", target.id));
            }
        }
        assert_eq!(failures, 0, "{}", report.join("\n"));
    }),
];
