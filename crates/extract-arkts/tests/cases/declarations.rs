use crate::*;

const TS: &str = "import { A, B as C } from './a'
export async function load(x: number): Promise<void> {}
export class Svc {
  private n: number = 1
  static make() {}
  handler = () => {}
}
";

// TypeScript's import hook: the module, then each binding under its local name.
#[test]
fn typescripts_import_hook_comes_through() {
    let imports = refs(&run(TS), EdgeKind::Imports);
    let expected =
        [("./a", 1, 0), ("A", 1, 9), ("C", 1, 17)].map(|(n, l, c)| (n.to_string(), l, c, "Index.ets".to_string()));
    assert_eq!(imports, expected);
}

// TypeScript's class-member classification: a value field is a property, an arrow-function field a method.
#[test]
fn typescripts_member_classification_comes_through() {
    let result = run(TS);
    let kinds: Vec<_> =
        result.nodes.iter().filter(|n| n.qualified_name.starts_with("Svc::")).map(|n| (n.name.as_str(), n.kind)).collect();
    assert_eq!(kinds, [("n", NodeKind::Property), ("make", NodeKind::Method), ("handler", NodeKind::Method)]);
}

const DECORATED: &str = "@Entry
@Component
struct Screen {
  @State count: number = 0
  @Prop @Watch('x') v: string = ''
  @Builder renderItem() {}
  plain() {}
}
@Component export struct Exported {}
@Builder function makeItem() {}
class C { @Deco m() {} }
";

fn owned(names: &[&str]) -> Option<Vec<String>> {
    Some(names.iter().map(|name| name.to_string()).collect())
}

// structs, fields, methods and functions carry their decorator names; an undecorated method carries none.
#[test]
fn decorated_declarations_carry_their_decorator_names() {
    let result = run(DECORATED);
    assert!(result
        .nodes
        .iter()
        .any(|n| n.kind == NodeKind::Struct && n.name == "Screen" && n.language == shared_model::Language::Arkts));
    for (name, expected) in [
        ("Screen", owned(&["Entry", "Component"])),
        ("count", owned(&["State"])),
        ("v", owned(&["Prop", "Watch"])),
        ("renderItem", owned(&["Builder"])),
        ("plain", None),
        ("Exported", owned(&["Component"])),
        ("makeItem", owned(&["Builder"])),
        ("m", owned(&["Deco"])),
    ] {
        assert_eq!(decorators(&result, name), expected, "{name}");
    }
}

// TypeScript's metadata hooks: signature, export, async, static and visibility.
#[test]
fn typescripts_metadata_comes_through() {
    let source = "export async function load(x: number): Promise<void> {}\nclass Svc {\n  private n: number = 1\n  static make() {}\n}\n";
    let result = run(source);
    let node = |name: &str| result.nodes.iter().find(|n| n.name == name).unwrap();
    let load = node("load");
    assert_eq!(
        (load.signature.as_deref(), load.is_exported, load.is_async, load.is_static),
        (Some("(x: number): Promise<void>"), Some(true), Some(true), Some(false))
    );
    assert_eq!(node("make").is_static, Some(true));
    assert_eq!(node("n").visibility, Some(::shared_model::Visibility::Private));
}

// TypeScript's `decorates` references still come through, and a struct gets none.
#[test]
fn typescripts_decorates_references_are_kept() {
    let decorates: Vec<_> = refs(&run(DECORATED), EdgeKind::Decorates)
        .into_iter()
        .map(|(name, line, column, from)| format!("{name}@{line}:{column}<{from}"))
        .collect();
    assert_eq!(
        decorates,
        ["State@4:2<count", "Prop@5:2<v", "Watch@5:8<v", "Builder@6:2<renderItem", "Builder@10:0<makeItem", "Deco@11:10<m"]
    );
}

#[test]
fn typescript_types_and_inheritance_survive_the_arkts_walk() {
    let result = run("interface Item { key: string }\ntype Key = string\nenum Mode { Ready }\nclass Page extends Base implements Item { key: Key = 'x' }\n");
    for (name, kind) in [
        ("Item", NodeKind::Interface),
        ("Key", NodeKind::TypeAlias),
        ("Mode", NodeKind::Enum),
        ("Ready", NodeKind::EnumMember),
        ("Page", NodeKind::Class),
    ] {
        assert!(result.nodes.iter().any(|n| n.name == name && n.kind == kind), "{name}: {:?}", result.nodes);
    }
    for (kind, target) in [(EdgeKind::Extends, "Base"), (EdgeKind::Implements, "Item")] {
        assert!(refs(&result, kind).iter().any(|(name, _, _, from)| name == target && from == "Page"));
    }
}
