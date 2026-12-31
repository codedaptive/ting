// codechi:test zut
use super::own_export::own_export;

// 4fdda779 frameworks/react.ts:606-620.

#[test]
fn default_export_names_its_binding() {
    assert_eq!(own_export("export default Page;", "default").as_deref(), Some("Page"));
}

#[test]
fn exported_declaration_is_its_own_name() {
    assert_eq!(own_export("export function Component() {}", "Component").as_deref(), Some("Component"));
    assert_eq!(own_export("export async function Component() {}", "Component").as_deref(), Some("Component"));
}

#[test]
fn longer_declared_name_is_not_the_name() {
    assert_eq!(own_export("export const Components = 1;", "Component"), None);
}

#[test]
fn export_clause_gives_the_local_name() {
    let source = "function Page() {}\nexport { Page as Component };";
    assert_eq!(own_export(source, "Component").as_deref(), Some("Page"));
}

#[test]
fn default_through_an_export_clause() {
    assert_eq!(own_export("function Page() {}\nexport { Page as default };", "default").as_deref(), Some("Page"));
}
