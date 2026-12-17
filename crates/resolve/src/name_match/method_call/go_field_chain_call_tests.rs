// codechi:test rit
//! A Go call through a field of a typed base (fork `matchGoFieldChainCall`, name-matcher.ts:29209-29289).

use super::go_field_chain_call::go_field_chain_call;
use crate::driver::go::GoMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

const APP: &str = "package app\n\nimport (\n\t\"database/sql\"\n\n\t\"example.com/p/other\"\n)\n\n\
type Target struct {\n\tconn *Store\n\tname string\n\tdb   *sql.DB\n}\n\n\
type Mux struct {\n\t// the tree router\n\ttree *node\n}\n\n\
type Store struct{}\ntype node struct{}\ntype router struct{}\ntype DB struct{}\ntype Box struct {\n\titem *Store\n}\n\n\
func (s *Store) Exec() {}\nfunc (s *Store) Get() {}\nfunc (n *node) Find() {}\nfunc (r *router) Find() {}\n\
func (d *DB) Exec() {}\n\n\nfunc run(t *Target, mx *Mux, o *other.Box) {\n\t_ = t\n}\n";

const OTHER: &str = "package other\n\ntype Box struct {\n\titem *Thing\n}\n\ntype Thing struct{}\n\nfunc (t *Thing) Get() {}\n";

/// The line inside `run`, whose parameters type every base.
const RUN_LINE: u32 = 36;

fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/p\n");
    ctx.add_file("app/app.go", APP);
    ctx.add_file("other/other.go", OTHER);
    use NodeKind::{File, Method, Struct};
    let (a, o) = ("app/app.go", "other/other.go");
    for (id, kind, qualified, file, start, end) in [
        ("app_file", File, "app.go", a, 1, 37),
        ("target", Struct, "Target", a, 9, 13),
        ("mux", Struct, "Mux", a, 15, 18),
        ("store", Struct, "Store", a, 20, 20),
        ("node_type", Struct, "node", a, 21, 21),
        ("router", Struct, "router", a, 22, 22),
        ("db", Struct, "DB", a, 23, 23),
        ("app_box", Struct, "Box", a, 24, 26),
        ("store_exec", Method, "Store::Exec", a, 28, 28),
        ("store_get", Method, "Store::Get", a, 29, 29),
        ("node_find", Method, "node::Find", a, 30, 30),
        ("router_find", Method, "router::Find", a, 31, 31),
        ("db_exec", Method, "DB::Exec", a, 32, 32),
        // A project method on `string`: only the builtin check keeps a `string` field from reaching it.
        ("string_len", Method, "string::Len", a, 33, 33),
        ("other_file", File, "other.go", o, 1, 9),
        ("other_box", Struct, "Box", o, 3, 5),
        ("thing", Struct, "Thing", o, 7, 7),
        ("thing_get", Method, "Thing::Get", o, 9, 9),
    ] {
        let name = qualified.rsplit("::").next().unwrap_or(qualified);
        let mut n = node(id, kind, name, qualified, file, Language::Go, start);
        n.end_line = end;
        ctx.add_node(n);
    }
    ctx
}

#[test]
fn zut_go_field_chain_call() {
    let (ctx, go) = (project(), GoMemo::default());
    // An edge is `resolveMethodOnType` at 0.85 'instance-method' (fork :29287).
    let by = ResolvedBy::InstanceMethod;
    let rows: [(&str, &str, &str, Option<(&str, f64, ResolvedBy)>); 6] = [
        ("the field's project type", "t.conn", "Exec", Some(("store_exec", 0.85, by))),
        ("a comment above the field names no type", "mx.tree", "Find", Some(("node_find", 0.85, by))),
        ("a builtin field type", "t.name", "Len", None),
        ("a field type from an outside package", "t.db", "Exec", None),
        ("a chain of three segments", "t.conn.inner", "Exec", None),
        ("the base's package's struct over the call site's", "o.item", "Get", Some(("thing_get", 0.85, by))),
    ];
    let mut failures = Vec::new();
    for (label, chain, method, want) in rows {
        let name = format!("{chain}.{method}");
        let mut r = uref("caller", &name, EdgeKind::Calls.into(), "app/app.go", Language::Go, RUN_LINE);
        r.column = 1;
        let got = go_field_chain_call(chain, method, &r, &ctx, &go);
        let got = got.as_ref().map(|f| (f.target_node_id.as_str(), f.confidence, f.resolved_by));
        if got != want {
            failures.push(format!("{label}: expected {want:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
