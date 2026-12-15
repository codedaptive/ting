use super::*;

#[test]
fn walker_fallback_ts_in_body_annotation_reference_owners() {
    let source = "\nimport { Foo } from './types';\n\nexport function build(): void {\n  const items: Foo[] = [];\n  void items;\n}\n\nexport class K {\n  run(): void {\n    const a: Foo = { x: 1 };\n    void a;\n  }\n}\n\nexport const handler = {\n  handle(): void {\n    const b: Foo = { x: 1 };\n    void b;\n  },\n};\n";
    let r = walk("inbody.ts", source, Language::Typescript);
    let refs: Vec<_> = r.unresolved_references.iter().filter(|x| x.reference_kind == ReferenceKind::Edge(::shared_model::EdgeKind::References) && x.reference_name == "Foo").collect();
    assert!(refs.len() >= 3);
    for reference in refs {
        let owner = r.nodes.iter().find(|n| n.id == reference.from_node_id);
        assert!(owner.is_some());
        assert!(matches!(owner.unwrap().kind, NodeKind::Function | NodeKind::Method));
    }
    assert!(!r.nodes.iter().any(|n| ["items", "a", "b"].contains(&n.name.as_str())));
}

// extraction.test.ts:768
#[test]
fn walker_fallback_ts_awaited_generic_call_names_and_columns() {
    let source = concat!(
        "export async function awaited() { return await fetchApi<User>(\"/me\"); }\n",
        "export async function assigned() { const u = await fetchApi<User>(\"/me\"); return u; }\n",
        "export async function viaNamespace() { return await api.fetchApi<User>(\"/me\"); }\n",
        "export async function viaThis() { return await this.load<User>(\"/me\"); }\n",
    );
    for (path, language) in [("user.ts", Language::Typescript), ("user.tsx", Language::Tsx)] {
        let r = walk(path, source, language);
        let calls: Vec<_> = r.unresolved_references.iter().filter(|x| x.reference_kind == ReferenceKind::Edge(::shared_model::EdgeKind::Calls)).collect();
        for (name, expected) in [("awaited", "fetchApi"), ("assigned", "fetchApi"), ("viaNamespace", "api.fetchApi"), ("viaThis", "load")] {
            let f = node(&r, NodeKind::Function, name);
            let names: Vec<_> = calls.iter().filter(|x| x.from_node_id == f.id).map(|x| x.reference_name.as_str()).collect();
            assert_eq!(names, [expected]);
        }
        assert!(!calls.iter().any(|x| x.reference_name.starts_with("await")));
        let awaited = node(&r, NodeKind::Function, "awaited");
        let namespace = node(&r, NodeKind::Function, "viaNamespace");
        assert_eq!(calls.iter().find(|x| x.from_node_id == awaited.id).unwrap().column, 47);
        assert_eq!(calls.iter().find(|x| x.from_node_id == namespace.id).unwrap().column, 52);
    }
}

// extraction.test.ts:822
#[test]
fn walker_fallback_ts_awaited_generic_call_chains_and_comments() {
    let source = concat!(
        "export async function chainedParen() { return (await fetchApi<User>(\"/me\")).json(); }\n",
        "export async function chainedThen() { return await api.get<User>(\"/me\").then(r => r); }\n",
        "export async function commented() { return await /* typed */ fetchApi<User>(\"/me\"); }\n",
        "export async function lineCommented() { return await // typed\n fetchApi<User>(\"/me\"); }\n",
        "export async function doubled() { return await await fetchApi<User>(\"/me\"); }\n",
    );
    for (path, language) in [("user.ts", Language::Typescript), ("user.tsx", Language::Tsx)] {
        let r = walk(path, source, language);
        let calls: Vec<_> = r.unresolved_references.iter().filter(|x| x.reference_kind == ReferenceKind::Edge(::shared_model::EdgeKind::Calls)).collect();
        for (name, expected) in [("commented", &["fetchApi"][..]), ("lineCommented", &["fetchApi"][..]), ("doubled", &["fetchApi"][..]), ("chainedParen", &["fetchApi", "fetchApi().json"][..]), ("chainedThen", &["api.get", "api.get().then"][..])] {
            let f = node(&r, NodeKind::Function, name);
            let mut names: Vec<_> = calls.iter().filter(|x| x.from_node_id == f.id).map(|x| x.reference_name.as_str()).collect();
            names.sort();
            assert_eq!(names, expected);
        }
        assert!(!calls.iter().any(|x| x.reference_name.starts_with("await") || x.reference_name.starts_with("/*") || x.reference_name.starts_with("//")));
    }
}

// extraction.test.ts:1061
#[test]
fn walker_fallback_ts_generic_tuple_contract_names() {
    let source = "\ninterface Service<Name extends string, Req, Resp> { name: Name; }\nexport type MyServiceList = [\n  Service<'query_apply_record', { pageNo: number }, { ok: boolean }>,\n  Service<'apply_confirm', { code: string }, { ok: boolean }>\n];\n";
    let r = walk("services/api.ts", source, Language::Typescript);
    let mut names: Vec<_> = r.nodes.iter().filter(|n| n.kind == NodeKind::Method && n.qualified_name.starts_with("MyServiceList::")).map(|n| n.name.as_str()).collect();
    names.sort();
    assert_eq!(names, ["apply_confirm", "query_apply_record"]);
    let query = node(&r, NodeKind::Method, "query_apply_record");
    assert_eq!(query.qualified_name, "MyServiceList::query_apply_record");
    assert!(query.signature.as_deref().unwrap_or("").contains("Service<'query_apply_record'"));
    let alias = node(&r, NodeKind::TypeAlias, "MyServiceList");
    assert!(r.edges.iter().any(|e| e.kind == ::shared_model::EdgeKind::Contains && e.source == alias.id && e.target == query.id));
}

// extraction.test.ts:1089
#[test]
fn walker_fallback_ts_generic_type_literal_noise_is_not_indexed() {
    let source = "\ninterface User { id: string; name: string; }\ninterface Service<Name extends string, Req, Resp> { name: Name; }\nexport type Picked = Pick<User, 'id' | 'name'>;\nexport type Rec = Record<'foo' | 'bar', number>;\nexport type Routes = [Service<'/api/users', Pick<User, 'id'>, {}>];\nexport type Names = ['alpha', 'beta'];\n";
    let r = walk("noise.ts", source, Language::Typescript);
    let iface_ids: Vec<_> = r.nodes.iter().filter(|n| n.kind == NodeKind::Interface).map(|n| n.id.as_str()).collect();
    let declared: Vec<_> = r.edges.iter().filter(|e| e.kind == ::shared_model::EdgeKind::Contains && iface_ids.contains(&e.source.as_str())).map(|e| e.target.as_str()).collect();
    let leaked: Vec<_> = r.nodes.iter().filter(|n| matches!(n.kind, NodeKind::Method | NodeKind::Property) && ["id", "name", "foo", "bar", "alpha", "beta"].contains(&n.name.as_str()) && !declared.contains(&n.id.as_str())).collect();
    assert!(leaked.is_empty(), "unexpected nodes: {leaked:?}");
}

// extraction.test.ts:1273
#[test]
fn walker_fallback_ts_object_initializer_call_owners() {
    let source = "\nconst eager = load();\nconst obj = { handler: () => target(), plain: target() };\nconst list = [() => target()];\nexport const exported = { handler: () => target() };\n";
    let r = walk("app.ts", source, Language::Typescript);
    let mut owners: Vec<_> = r.unresolved_references.iter().filter(|x| x.reference_kind == ReferenceKind::Edge(::shared_model::EdgeKind::Calls) && x.reference_name == "target").map(|x| {
        let owner = r.nodes.iter().find(|n| n.id == x.from_node_id);
        assert!(owner.is_some());
        let owner = owner.unwrap();
        format!("{}:{}", owner.kind.as_str(), owner.qualified_name)
    }).collect();
    owners.sort();
    assert_eq!(owners, ["constant:list", "constant:obj", "function:exported::handler", "function:obj::handler"]);
}

// extraction.test.ts:1289
fn destructuring_calls(path: &str, language: Language) {
    let source = concat!(
        "const { a } = useFoo(1)\n",
        "let [b, c] = pair()\n",
        "var { d: { e } } = nested()\n",
        "const { f = fallback() } = withDefault()\n",
        "const [g = other(), ...rest] = list()\n",
        "export const { h } = exported()\n",
        "const { i } = await load(() => inArrow())\n",
        "export function probe() { const { j } = inner(); return j }\n",
    );
    let r = walk(path, source, language);
    let mut calls: Vec<_> = r.unresolved_references.iter().filter(|x| x.reference_kind == ReferenceKind::Edge(::shared_model::EdgeKind::Calls)).map(|x| {
        let owner = r.nodes.iter().find(|n| n.id == x.from_node_id);
        assert!(owner.is_some());
        format!("{}:{}@{}", owner.unwrap().kind.as_str(), x.reference_name, x.line)
    }).collect();
    calls.sort();
    assert_eq!(calls, ["file:exported@6", "file:fallback@4", "file:inArrow@7", "file:list@5", "file:load@7", "file:nested@3", "file:other@5", "file:pair@2", "file:useFoo@1", "file:withDefault@4", "function:inner@8"]);
    assert!(!r.nodes.iter().any(|n| matches!(n.kind, NodeKind::Constant | NodeKind::Variable)));
}

// extraction.test.ts:1289
#[test]
fn destructuring_calls_in_each_script_grammar() {
    for (path, language) in [
        ("app.ts", Language::Typescript), ("app.tsx", Language::Tsx),
        ("app.js", Language::Javascript), ("app.jsx", Language::Jsx),
    ] {
        destructuring_calls(path, language);
    }
}

#[test]
fn walker_fallback_ts_file_contains_top_level_declarations() {
    let r = walk("fns.ts", "\nexport function foo() {}\nexport function bar() {}\n", Language::Typescript);
    let file = node(&r, NodeKind::File, "fns.ts");
    assert!(r.edges.iter().filter(|e| e.kind == ::shared_model::EdgeKind::Contains && e.source == file.id).count() >= 2);
}

// Fork 4fdda779 database, src/vanilla.ts.
