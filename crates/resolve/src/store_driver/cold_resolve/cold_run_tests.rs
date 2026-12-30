use super::ColdRun;
use ::resolve_base::{context::ColdContext, import_resolver::JsImportResolver, test_support::node};
use ::shared::{EdgeKind, FileRecord, Language, NodeKind, UnresolvedReference};
use std::path::Path;
pub(super) fn file(path: &str) -> FileRecord {
    FileRecord {
        path: path.into(),
        test_level: None,
        language: Language::Typescript,
        content_hash: String::new(),
        size: 0,
        modified_at: 0,
        indexed_at: 0,
        node_count: 0,
        errors: None,
        generated: None,
        reads_env: None,
    }
}
pub(super) fn reference(row: i64, name: &str, kind: EdgeKind) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: "child".into(),
        reference_name: name.into(),
        reference_kind: kind.into(),
        row_id: Some(row),
        line: u32::try_from(row).unwrap(),
        column: 0,
        file_path: Some("a.ts".into()),
        language: Some(Language::Typescript),
        candidates: None,
        ..Default::default()
    }
}
pub(super) fn context(refs: &[UnresolvedReference]) -> ColdContext {
    let nodes = [
        ("child", NodeKind::Class, "Child", "a.ts"),
        ("base", NodeKind::Class, "Base", "b.ts"),
        ("helper", NodeKind::Function, "helper", "b.ts"),
    ]
    .map(|(id, kind, name, path)| {
        node(
            id,
            kind,
            name,
            &format!("{path}::{name}"),
            path,
            Language::Typescript,
            1,
        )
    });
    ColdContext::new(
        Path::new("."),
        &nodes,
        &[file("a.ts"), file("b.ts")],
        &[],
        refs,
    )
}
pub(super) fn run(ctx: &ColdContext) -> ColdRun<'_> {
    ColdRun {
        ctx,
        project: None,
        prereqs: vec![],
        dependents: vec![],
        batch_size: 1,
    }
}
#[test]
fn resolver_uses_project_memo() {
    let ctx = context(&[]);
    let mut run = run(&ctx);
    run.project = Some(super::shared_rust_project_tests::project());
    let imports = JsImportResolver::new();
    let resolver = run.resolver(&imports);
    assert!(resolver
        .rust_memo()
        .crate_names
        .get("project")
        .unwrap()
        .contains("local"));
}
