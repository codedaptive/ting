//! Receiver examples cut from go-chi at commit 9f8adb1.
//! Calls: mux.go:179-181,526; _examples/fileserver/main.go:28-35,48-55;
//! mux_test.go:16,99-100; context_test.go:27-38,92-95;
//! middleware/recoverer.go:61-65,73-78. Declarations are from the same files,
//! chi.go:62-64,68,101, mux.go:21-48,100-105,155-157,430,455,
//! and context.go:45-79,147-158, trimmed to the needed shapes.
//! The multiple-result case, the two outside-type cases and their `Tree` decoys are hand-written.

use super::Indexed;
use shared_model::EdgeKind;

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_go_local_receivers", || {
        let index = Indexed::new(
            "go-local-receivers",
            &[
                ("go.mod", "module github.com/go-chi/chi/v5\n"),
                ("chi.go", r#"package chi
import "net/http"
func NewRouter() *Mux {
	return NewMux()
}
type Router interface {
	Get(pattern string, h http.HandlerFunc)
}
"#),
                ("mux.go", r#"package chi
import "net/http"
type Mux struct {
	handler http.Handler
	middlewares []func(http.Handler) http.Handler
}
func (mx *Mux) Use(middlewares ...func(http.Handler) http.Handler) {
	if mx.handler != nil {
		panic("chi: all middlewares must be defined before routes on a mux")
	}
	mx.middlewares = append(mx.middlewares, middlewares...)
}
func (mx *Mux) Get(pattern string, handlerFn http.HandlerFunc) {
	mx.handle(mGET, pattern, handlerFn)
}
func (mx *Mux) Post(pattern string, handlerFn http.HandlerFunc) {
	mx.handle(mPOST, pattern, handlerFn)
}
func (mx *Mux) handle(method methodTyp, pattern string, handler http.Handler) *node {
	return mx.tree.InsertRoute(method, pattern, h)
}
func (mx *Mux) routeHTTP(w http.ResponseWriter, r *http.Request) {
}
func (mx *Mux) updateRouteHandler() {
	mx.handler = chain(mx.middlewares, http.HandlerFunc(mx.routeHTTP))
}
"#),
                ("context.go", r#"package chi
import "strings"
type Context struct {
	RoutePatterns []string
}
func (x *Context) RoutePattern() string {
	if x == nil {
		return ""
	}
	routePattern := strings.Join(x.RoutePatterns, "")
	routePattern = replaceWildcards(routePattern)
	if routePattern != "/" {
		routePattern = strings.TrimSuffix(routePattern, "//")
		routePattern = strings.TrimSuffix(routePattern, "/")
	}
	return routePattern
}
"#),
                ("context_test.go", r#"package chi
import "testing"
func TestRoutePattern(t *testing.T) {
	routePatterns := []string{
		"/v1/*",
		"/resources/*",
		"/{resource_id}",
	}
	x := &Context{
		RoutePatterns: routePatterns,
	}
	if p := x.RoutePattern(); p != "/v1/resources/{resource_id}" {
		t.Fatal("unexpected route pattern: " + p)
	}
	var nilContext *Context
	if p := nilContext.RoutePattern(); p != "" {
		t.Fatalf("unexpected non-empty route pattern for nil context: %q", p)
	}
}
"#),
                ("mux_test.go", r#"package chi
import "testing"
func TestMuxBasic(t *testing.T) {
	m := NewRouter()
	m.Use(countermw)
}
"#),
                ("middleware/recoverer.go", r#"package middleware
import "runtime/debug"
func printPrettyStack(rvr any, useColor bool) {
	debugStack := debug.Stack()
	s := prettyStack{}
	out, err := s.parse(debugStack, rvr, useColor)
	if err == nil {
		recovererErrorWriter.Write(out)
	}
}
type prettyStack struct {
}
func (s prettyStack) parse(debugStack []byte, rvr any, useColor bool) ([]byte, error) {
	var err error
	buf := &bytes.Buffer{}
}
"#),
                ("_examples/fileserver/main.go", r#"package main
import (
	"context"
	"net/http"
	"strings"
	"github.com/go-chi/chi/v5"
)
func main() {
	r := chi.NewRouter()
	r.Get("/", func(w http.ResponseWriter, r *http.Request) {
		w.Write([]byte("hi"))
	})
}
func FileServer(r chi.Router, path string, root http.FileSystem) {
	if path != "/" && path[len(path)-1] != '/' {
		r.Get(path, http.RedirectHandler(path+"/", 301).ServeHTTP)
		path += "/"
	}
}
func serve(w http.ResponseWriter) { w.Write(nil) }
func outsideContext() {
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	ctx.Done()
}
"#),
                ("local.go", r#"package chi
func newPair() (*Mux, error) { return &Mux{}, nil }
func pair() {
    m, err := newPair()
    _ = err
    m.Get("/", nil)
}
"#),
                ("other/tree.go", "package other\ntype Tree struct{}\nfunc (t *Tree) Write(p []byte) (int, error) { return 0, nil }\nfunc (t *Tree) Done() <-chan struct{} { return nil }\n"),
                ("another/tree.go", "package another\ntype Tree struct{}\nfunc (t *Tree) Write(p []byte) (int, error) { return 0, nil }\nfunc (t *Tree) Done() <-chan struct{} { return nil }\n"),
            ],
        );

        let main = "_examples/fileserver/main.go";
        let cases = [
            ("method receiver", "mux.go", "Post", EdgeKind::Calls, Some("mux.go"), "handle", "mx.handle", "instance-method"),
            ("imported constructor", main, "main", EdgeKind::Calls, Some("mux.go"), "Get", "r.Get", "instance-method"),
            ("same-package constructor", "mux_test.go", "TestMuxBasic", EdgeKind::Calls, Some("mux.go"), "Use", "m.Use", "instance-method"),
            ("composite literal", "context_test.go", "TestRoutePattern", EdgeKind::Calls, Some("context.go"), "RoutePattern", "x.RoutePattern", "instance-method"),
            ("value composite literal", "middleware/recoverer.go", "printPrettyStack", EdgeKind::Calls, Some("middleware/recoverer.go"), "parse", "s.parse", "instance-method"),
            ("var pointer", "context_test.go", "TestRoutePattern", EdgeKind::Calls, Some("context.go"), "RoutePattern", "nilContext.RoutePattern", "instance-method"),
            ("interface parameter", main, "FileServer", EdgeKind::Calls, Some("chi.go"), "Get", "r.Get", "instance-method"),
            ("multiple results", "local.go", "pair", EdgeKind::Calls, Some("mux.go"), "Get", "m.Get", "instance-method"),
            ("method value", "mux.go", "updateRouteHandler", EdgeKind::References, Some("mux.go"), "routeHTTP", "mx.routeHTTP", "function-ref"),
            ("outside type", main, "serve", EdgeKind::Calls, None, "Write", "w.Write", ""),
            ("outside standard method", main, "outsideContext", EdgeKind::Calls, None, "Done", "ctx.Done", ""),
        ];
        let mut report = Vec::new();
        let mut failures = 0;
        for (row, file, source, kind, target_file, name, ref_name, resolved_by) in cases {
            let edges = index.outgoing(file, source, kind);
            let passed = match target_file {
                Some(target_file) => {
                    let target = index.named(target_file, name);
                    edges.iter().any(|(edge, node)| {
                        node.id == target.id
                            && edge.metadata.as_ref().is_some_and(|metadata| {
                                metadata.get("resolvedBy") == Some(&serde_json::json!(resolved_by))
                                    && metadata.get("confidence") == Some(&serde_json::json!(0.9))
                                    && metadata.get("refName") == Some(&serde_json::json!(ref_name))
                                    && (kind != EdgeKind::References
                                        || (metadata.get("refKind") == Some(&serde_json::json!("function_ref"))
                                            && metadata.get("fnRef") == Some(&serde_json::json!(true))))
                            })
                    })
                }
                None => edges.iter().all(|(_, node)| node.name != name),
            };
            if passed {
                report.push(format!("PASS {row}"));
            } else {
                failures += 1;
                report.push(format!("FAIL {row}: expected {target_file:?} {name}, {resolved_by}, 0.9, {ref_name}; edges: {edges:?}"));
            }
        }
        assert_eq!(failures, 0, "{}", report.join("\n"));
    }),
];
